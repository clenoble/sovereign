//! Only what is needed is read from a header (CM8, v2.0.221 and v2.0.222; the project owner,
//! 2026-11-29: « seulement chercher dans l'en-tête ce dont il a besoins, et juste ignoré le
//! reste »): the fields the code uses and no other, each within its bound, and in a value only the
//! parameters needed, the first occurrence of each, in one pass. A field not listed is skipped to
//! its end and costs no step. A value the bound cuts is never interpreted: only whole items and
//! shown text survive a cut.

use super::words::{decode_words, step};

/// Each of a part's three fields (its type, its transfer encoding, its disposition).
pub(crate) const PART_FIELD_BOUND: usize = 2048;
/// A listed field at a message's top.
pub(crate) const TOP_FIELD_BOUND: usize = 4096;
/// The `Date` field.
pub(crate) const DATE_BOUND: usize = 256;
/// Addresses read from each of `To`, `Cc` and `Bcc`.
pub(crate) const MAX_ADDRESSES: usize = 100;
/// Message ids read from `References`.
pub(crate) const MAX_REFERENCES: usize = 100;

/// The fields read at a message's top; every other is skipped.
const TOP: [&str; 10] = ["From", "To", "Cc", "Bcc", "Subject", "Date", "Message-ID", "In-Reply-To", "References", "Authentication-Results"];

/// A part's three fields; every other is skipped.
pub(crate) const PART: [&str; 3] = ["Content-Type", "Content-Transfer-Encoding", "Content-Disposition"];

/// A listed field's value, unfolded and trimmed: within its bound, or past it with only its first
/// bytes kept (at most the bound).
pub(crate) enum Bounded {
    Within(String),
    Past(Vec<u8>),
}

/// The listed fields of a header (`head`: its bytes up to the empty line), in their order, each by
/// its listed name and its value against `bound(name)`. A field not listed is skipped to its end,
/// whatever its size, and counts no step; a listed one counts the bytes of its value kept. A later
/// occurrence of a listed field is kept only when `again(name)`; otherwise it is skipped as a field
/// not listed: which occurrence is read is decided before any bound (CM8, v2.0.224).
pub(crate) fn listed(head: &[u8], wanted: &[&'static str], bound: impl Fn(&str) -> usize, again: impl Fn(&str) -> bool) -> Vec<(&'static str, Bounded)> {
    listed_marking(head, wanted, bound, again, false)
}

/// The name standing, in [`Top`], for a field that is not read: its place only, no value.
pub(crate) const OTHER: &str = "";

/// As [`listed`]; with `mark_others`, each field not read (not listed, or a later occurrence not
/// kept) leaves its place in the list as [`OTHER`] with no value, so that what stands between two
/// read fields is known (CM24, v2.0.241). Its bytes are still skipped, with no step counted.
fn listed_marking(
    head: &[u8],
    wanted: &[&'static str],
    bound: impl Fn(&str) -> usize,
    again: impl Fn(&str) -> bool,
    mark_others: bool,
) -> Vec<(&'static str, Bounded)> {
    let mut out: Vec<(&'static str, Bounded)> = Vec::new();
    // Which listed names were met already, by their place in `wanted`.
    let mut met = vec![false; wanted.len()];
    let mut i = 0;
    while i < head.len() {
        let line_end = memchr_nl(head, i);
        let line = &head[i..line_end];
        let next = (line_end + 1).min(head.len());
        // A continuation line with no field before it, or a line with no colon: nothing to read.
        let name_end = line.iter().position(|c| *c == b':');
        let listed_name = match name_end {
            Some(n) if !line.is_empty() && line[0] != b' ' && line[0] != b'\t' => {
                let name = String::from_utf8_lossy(&line[..n]);
                let name = name.trim();
                wanted.iter().position(|w| w.eq_ignore_ascii_case(name))
            }
            _ => None,
        };
        let listed_name = listed_name.filter(|k| !met[*k] || again(wanted[*k])).map(|k| {
            met[k] = true;
            wanted[k]
        });
        let Some(name) = listed_name else {
            // One place for a run of fields not read: what matters is that some field stands between
            // two read ones, not how many, so a header of many such fields costs one entry.
            if mark_others && !line.is_empty() && line[0] != b' ' && line[0] != b'\t' && out.last().map_or(true, |(n, _)| *n != OTHER) {
                out.push((OTHER, Bounded::Within(String::new())));
            }
            // Skipped to its end: this line and its continuations, no step counted.
            i = skip_continuations(head, next);
            continue;
        };
        let b = bound(name);
        // Keep at most the bound and a little white space around it; measure the rest.
        let cap = b + 64;
        let mut value: Vec<u8> = Vec::with_capacity(cap.min(line.len() + 16));
        let mut total = 0usize;
        let push = |bytes: &[u8], value: &mut Vec<u8>, total: &mut usize| {
            let bytes = bytes.strip_suffix(b"\r").unwrap_or(bytes);
            *total += bytes.len();
            let room = cap.saturating_sub(value.len());
            let take = room.min(bytes.len());
            value.extend_from_slice(&bytes[..take]);
        };
        push(&line[name_end.unwrap_or(0) + 1..], &mut value, &mut total);
        let mut j = next;
        while j < head.len() && (head[j] == b' ' || head[j] == b'\t') {
            let e = memchr_nl(head, j);
            push(&head[j..e], &mut value, &mut total);
            j = (e + 1).min(head.len());
        }
        i = j;
        step(value.len().min(b + 1));
        let lead = value.iter().take_while(|c| **c == b' ' || **c == b'\t').count();
        let trail = if total > value.len() { 0 } else { value.iter().rev().take_while(|c| **c == b' ' || **c == b'\t' || **c == b'\r').count() };
        let len = total.saturating_sub(lead + trail);
        let start = lead.min(value.len());
        if len > b || total > value.len() {
            let end = (start + b).min(value.len());
            out.push((name, Bounded::Past(value[start..end].to_vec())));
        } else {
            let end = value.len().saturating_sub(trail).max(start);
            out.push((name, Bounded::Within(String::from_utf8_lossy(&value[start..end]).into_owned())));
        }
    }
    out
}

fn memchr_nl(b: &[u8], from: usize) -> usize {
    b[from..].iter().position(|c| *c == b'\n').map(|p| from + p).unwrap_or(b.len())
}

fn skip_continuations(head: &[u8], mut j: usize) -> usize {
    while j < head.len() && (head[j] == b' ' || head[j] == b'\t') {
        j = (memchr_nl(head, j) + 1).min(head.len());
    }
    j
}

/// The first bytes of a value as text, cut on a character: no U+FFFD where the cut fell inside one.
fn cut_on_character(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(e) if e.error_len().is_none() => String::from_utf8_lossy(&bytes[..e.valid_up_to()]).into_owned(),
        Err(_) => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// The small bound within which a provider's line's first item, its identifier, is read (CM8,
/// v2.0.224: « known from the line's first item, read within a small bound of its own »): a host's
/// name is at most 253 bytes. A first item that does not end within it cannot be known to be the
/// provider's. Decision made by Claude Fable 5.2 (2026-11-30), based on principles set by the
/// project owner (2026-11-14).
pub(crate) const PROVIDER_ID_BOUND: usize = 256;

impl Bounded {
    /// The value, when within its bound.
    pub(crate) fn within(&self) -> Option<&str> {
        match self {
            Bounded::Within(s) => Some(s),
            Bounded::Past(_) => None,
        }
    }

    /// The bytes kept: the whole value within its bound, its first bytes past it.
    pub(crate) fn bytes(&self) -> &[u8] {
        match self {
            Bounded::Within(s) => s.as_bytes(),
            Bounded::Past(b) => b,
        }
    }
}

/// A message's top: its listed fields in their order, each occurrence in its place, within its bound
/// or past it. Two steps, in this order (CM8, v2.0.224; the project owner, 2026-11-30): which occurrence
/// is read is decided first, whatever its length (the first; every `From`; for the provider's line,
/// the topmost bearing its identifier); then that occurrence's bound is applied. An occurrence past its
/// bound keeps its place, and no other occurrence of the field ever takes it.
pub(crate) struct Top(Vec<(&'static str, Bounded)>);

/// The fields a message carries at its top, read once. Of a field other than `From` and
/// `Authentication-Results`, only the first occurrence is kept; the others are skipped unread.
pub(crate) fn top(raw: &[u8]) -> Top {
    let head = &raw[..super::address::find_header_end(raw)];
    let bound = |name: &str| if name == "Date" { DATE_BOUND } else { TOP_FIELD_BOUND };
    Top(listed_marking(head, &TOP, bound, |name| name == "From" || name == "Authentication-Results", true))
}

impl Top {
    /// The fields in their order, a field not read standing as [`OTHER`].
    pub(crate) fn in_order(&self) -> &[(&'static str, Bounded)] {
        &self.0
    }

    /// Every occurrence of `name`, the topmost first.
    pub(crate) fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Bounded> + 'a {
        self.0.iter().filter(move |(n, _)| *n == name).map(|(_, v)| v)
    }

    /// The first occurrence of `name`, whatever its length.
    pub(crate) fn first(&self, name: &str) -> Option<&Bounded> {
        self.0.iter().find(|(n, _)| *n == name).map(|(_, v)| v)
    }

    /// The first occurrence's value, when it is within its bound; none when the field is absent or its
    /// first occurrence is past its bound (no address, no id, no date).
    pub(crate) fn within(&self, name: &str) -> Option<&str> {
        self.first(name)?.within()
    }

    /// The first `Subject`, a text only shown: past its bound, cut at it on a character.
    pub(crate) fn subject(&self) -> Option<String> {
        Some(match self.first("Subject")? {
            Bounded::Within(s) => s.clone(),
            Bounded::Past(b) => cut_on_character(b),
        })
    }

    /// The first `References`: past its bound, its first bytes, from which only whole ids are read.
    pub(crate) fn references(&self) -> Option<String> {
        Some(String::from_utf8_lossy(self.first("References")?.bytes()).into_owned())
    }
}

/// A provider's line's first item, its identifier, read within `PROVIDER_ID_BOUND` bytes only, from
/// what the reader kept of the line; none when the item does not end within that bound.
pub(crate) fn provider_line_id(line: &Bounded) -> Option<String> {
    // The item and the byte after it: an item of 256 bytes is known to end there.
    let bytes = line.bytes();
    let whole = bytes.len() <= PROVIDER_ID_BOUND && matches!(line, Bounded::Within(_));
    let head = &bytes[..bytes.len().min(PROVIDER_ID_BOUND + 1)];
    if !whole && !head.contains(&b';') {
        return None;
    }
    super::address::authserv_id(&String::from_utf8_lossy(head)).filter(|id| id.len() <= PROVIDER_ID_BOUND)
}

/// A value read as its main token and the needed parameters, the first occurrence of each, in one
/// pass (`type/subtype; key=value; key="quoted"`). Parameters not needed are passed over.
pub(crate) struct Value {
    pub(crate) main: String,
    pub(crate) params: Vec<(String, String)>,
}

impl Value {
    pub(crate) fn get(&self, key: &str) -> Option<&str> {
        self.params.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
}

/// Reads `v` for the parameters `needed` returns true for (names compared in lower case).
pub(crate) fn parameters(v: &str, needed: impl Fn(&str) -> bool) -> Value {
    step(v.len());
    let b = v.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i] != b';' {
        i += 1;
    }
    let main = v[..i].trim().to_ascii_lowercase();
    let mut params: Vec<(String, String)> = Vec::new();
    while i < b.len() {
        // At a ';'.
        i += 1;
        while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
            i += 1;
        }
        let k0 = i;
        while i < b.len() && b[i] != b'=' && b[i] != b';' {
            i += 1;
        }
        let key = v[k0..i].trim().to_ascii_lowercase();
        if i >= b.len() || b[i] == b';' {
            continue;
        }
        i += 1; // '='
        while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
            i += 1;
        }
        let value = if i < b.len() && b[i] == b'"' {
            i += 1;
            let mut s = Vec::new();
            while i < b.len() && b[i] != b'"' {
                if b[i] == b'\\' && i + 1 < b.len() {
                    i += 1;
                }
                s.push(b[i]);
                i += 1;
            }
            i += 1; // closing quote
            while i < b.len() && b[i] != b';' {
                i += 1;
            }
            String::from_utf8_lossy(&s).into_owned()
        } else {
            let s0 = i;
            while i < b.len() && b[i] != b';' {
                i += 1;
            }
            v[s0..i].trim().to_string()
        };
        if needed(&key) && !params.iter().any(|(k, _)| *k == key) {
            params.push((key, value));
        }
    }
    Value { main, params }
}

/// A file's name from a disposition's (or a type's) parameters: `filename` (or `name`), or written
/// in pieces (RFC 2231: `filename*0=`, `filename*1*=utf-8''…`), read when the pieces are ten or
/// fewer; its encoded words read. None otherwise.
pub(crate) fn file_name(p: &Value, key: &str) -> Option<String> {
    if let Some(v) = p.get(key) {
        return Some(decode_words(v));
    }
    if let Some(v) = p.get(&format!("{key}*")) {
        return extended(v, None);
    }
    let mut pieces: Vec<(usize, bool, &str)> = Vec::new();
    for (k, v) in &p.params {
        let Some(rest) = k.strip_prefix(&format!("{key}*")) else { continue };
        let (num, ext) = match rest.strip_suffix('*') {
            Some(n) => (n, true),
            None => (rest, false),
        };
        let Ok(n) = num.parse::<usize>() else { continue };
        pieces.push((n, ext, v.as_str()));
    }
    if pieces.is_empty() || pieces.len() > 10 {
        return None;
    }
    pieces.sort_by_key(|p| p.0);
    if pieces.iter().enumerate().any(|(i, p)| p.0 != i) {
        return None;
    }
    let mut charset: Option<String> = None;
    let mut bytes: Vec<u8> = Vec::new();
    for (i, (_, ext, v)) in pieces.iter().enumerate() {
        if *ext {
            let raw = if i == 0 {
                let mut parts = v.splitn(3, '\'');
                let cs = parts.next().unwrap_or("");
                let _lang = parts.next();
                charset = Some(cs.to_string());
                parts.next().unwrap_or("")
            } else {
                v
            };
            bytes.extend(percent_decode(raw));
        } else {
            bytes.extend_from_slice(v.as_bytes());
        }
    }
    Some(match charset.as_deref() {
        Some(cs) if !cs.is_empty() => super::words::charset_text(cs, &bytes).unwrap_or_else(|| String::from_utf8_lossy(&bytes).into_owned()),
        _ => decode_words(&String::from_utf8_lossy(&bytes)),
    })
}

/// `charset'lang'%XX…` (RFC 2231), one piece.
fn extended(v: &str, _: Option<&str>) -> Option<String> {
    let mut parts = v.splitn(3, '\'');
    let cs = parts.next()?;
    let _lang = parts.next()?;
    let raw = parts.next()?;
    let bytes = percent_decode(raw);
    Some(super::words::charset_text(cs, &bytes).unwrap_or_else(|| String::from_utf8_lossy(&bytes).into_owned()))
}

fn percent_decode(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let h = |c: u8| (c as char).to_digit(16);
            if let (Some(a), Some(c)) = (h(b[i + 1]), h(b[i + 2])) {
                out.push((a * 16 + c) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}
