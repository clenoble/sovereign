//! Reading a header field's value (CM8): RFC 2047 encoded words decoded, adjacent ones joined, in
//! one pass whose work grows with the value's length, never faster; and the count of the steps the
//! readings of mail text take, so that a test sees the work done.
//!
//! A header is read the same way by the walk and by anything after it: the walk, the subject and
//! the sender's name all read through here, and no parser is handed a sender's raw header value.

use std::cell::Cell;

thread_local! {
    static STEPS: Cell<u64> = const { Cell::new(0) };
}

/// The steps the readings of mail text have taken on the calling thread so far: one byte examined
/// a step, a search counting every byte it passes. It never decreases.
pub fn reading_steps() -> u64 {
    STEPS.with(|s| s.get())
}

/// `n` more steps taken by a reading on this thread.
pub(crate) fn step(n: usize) {
    STEPS.with(|s| s.set(s.get().saturating_add(n as u64)));
}

/// The longest encoded word decoded (CM8): RFC 2047 sets 75, and some senders write longer ones,
/// so up to 1,024 bytes are read as one word; a longer one stays as written. It only bounds how far
/// a word's end is looked for, so the reading stays linear.
const MAX_WORD: usize = 1024;

/// A header field's value with its encoded words decoded (Q and B; UTF-8, ISO-8859-1 and
/// US-ASCII, any case; another charset read as UTF-8 where it can be), adjacent encoded words
/// joined across the white space between them. Text that only looks like the start or the end of
/// an encoded word stays as written. Linear in the value's length.
pub(crate) fn decode_words(value: &str) -> String {
    step(value.len());
    let b = value.as_bytes();
    let mut out = String::with_capacity(value.len());
    let mut i = 0;
    // Where the white space after the last decoded word began, kept until it is known whether
    // another word follows (then it is dropped) or not (then it is written).
    let mut pending_space: Option<usize> = None;
    let mut last_was_word = false;
    while i < b.len() {
        if b[i] == b'=' && b.get(i + 1) == Some(&b'?') {
            if let Some((text, end)) = encoded_word(&value[i..]) {
                pending_space = None;
                out.push_str(&text);
                i += end;
                last_was_word = true;
                continue;
            }
        }
        if last_was_word && (b[i] == b' ' || b[i] == b'\t') {
            let start = pending_space.unwrap_or(i);
            pending_space = Some(start);
            i += 1;
            continue;
        }
        if let Some(start) = pending_space.take() {
            out.push_str(&value[start..i]);
        }
        last_was_word = false;
        let ch = value[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    if let Some(start) = pending_space {
        out.push_str(&value[start..]);
    }
    out
}

/// The encoded word at the start of `s` (`=?charset?Q|B?text?=`), decoded, and its length; none
/// when it is not one. Looks at most `MAX_WORD` bytes ahead, and stops at the first byte that
/// cannot continue the word: a charset ends at its first `?`, and a word's text holds no `?` and no
/// white space, so its end is the first `?` after it. A byte is so looked at by the few tries that
/// begin at most three `?` before it, whatever the bound: the reading stays linear.
fn encoded_word(s: &str) -> Option<(String, usize)> {
    let b = s.as_bytes();
    let limit = b.len().min(MAX_WORD);
    let mut k = 2;
    let found = loop {
        if k >= limit {
            break None;
        }
        let c = b[k];
        if c == b'?' {
            break Some(k);
        }
        if !(c.is_ascii_alphanumeric() || c == b'-' || c == b'_' || c == b'*') {
            break None;
        }
        k += 1;
    };
    step(k.min(limit));
    let q1 = found?;
    if q1 == 2 {
        return None;
    }
    let charset = &s[2..q1];
    let enc = *b.get(q1 + 1).filter(|_| q1 + 1 < limit)?;
    if q1 + 2 >= limit || b[q1 + 2] != b'?' {
        return None;
    }
    let text_start = q1 + 3;
    let mut k = text_start;
    let end = loop {
        if k >= limit {
            break None;
        }
        match b[k] {
            b'?' => break (k + 1 < limit && b[k + 1] == b'=').then_some(k),
            b' ' | b'\t' => break None,
            _ => k += 1,
        }
    };
    step(k.min(limit) - text_start);
    let end = end?;
    let text = &s[text_start..end];
    let bytes = match enc {
        b'Q' | b'q' => q_decode(text)?,
        b'B' | b'b' => b64_decode(text)?,
        _ => return None,
    };
    Some((charset_decode(charset, &bytes), end + 2))
}

fn hex(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

fn q_decode(text: &str) -> Option<Vec<u8>> {
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'_' => out.push(b' '),
            b'=' => {
                let v = hex(*b.get(i + 1)?)? << 4 | hex(*b.get(i + 2)?)?;
                out.push(v);
                i += 2;
            }
            c => out.push(c),
        }
        i += 1;
    }
    Some(out)
}

fn b64_decode(text: &str) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => (c - b'A') as u32,
            b'a'..=b'z' => (c - b'a' + 26) as u32,
            b'0'..=b'9' => (c - b'0' + 52) as u32,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        })
    };
    let clean: Vec<u8> = text.bytes().filter(|c| *c != b'=').collect();
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    for chunk in clean.chunks(4) {
        let mut n = 0u32;
        for (k, c) in chunk.iter().enumerate() {
            n |= val(*c)? << (18 - 6 * k);
        }
        out.push((n >> 16) as u8);
        if chunk.len() > 2 {
            out.push((n >> 8) as u8);
        }
        if chunk.len() > 3 {
            out.push(n as u8);
        }
    }
    Some(out)
}

fn charset_decode(label: &str, bytes: &[u8]) -> String {
    charset_text(label, bytes).unwrap_or_else(|| String::from_utf8_lossy(bytes).into_owned())
}

/// `bytes` read in the charset `label` names (its language suffix dropped); none for a label no
/// one knows. A text in ISO-8859-1 is read as such (the library reads it as windows-1252, its
/// superset for text).
pub(crate) fn charset_text(label: &str, bytes: &[u8]) -> Option<String> {
    let label = label.split('*').next().unwrap_or(label).trim();
    let enc = encoding_rs::Encoding::for_label(label.as_bytes())?;
    Some(enc.decode_without_bom_handling(bytes).0.into_owned())
}
