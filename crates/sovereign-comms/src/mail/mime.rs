//! A message's text, by a MIME walk of its kept original (spec ch. 13, C-COMMS, CM8).
//!
//! The body shown is the first `text/plain` part of the message's tree that is not an attachment,
//! failing one the first such `text/html` part turned into plain text. Attachments are listed by
//! name, type and decoded size. Charsets and transfer encodings are decoded; a part that cannot be
//! decoded is said as such. The walk is bounded for any bytes it is given: the parts' depth, their
//! number and the decoded size; a bound reached is said in the message's place. It never recurses
//! once per level, so a message nested ten thousand deep cannot exhaust a thread's stack.
//!
//! No remote content is loaded: the HTML is read as text, and nothing in it is fetched.


/// The largest message fetched whole, in bytes. A message past it is not fetched, not stored, and
/// its folder shows one line in its place.
pub const MAX_MESSAGE_SIZE: u64 = 32 * 1024 * 1024;
/// The deepest nesting of multipart parts read.
pub const MAX_DEPTH: usize = 32;
/// The most parts read in one message.
pub const MAX_PARTS: usize = 512;
/// The most bytes decoded from one message's parts, all parts together.
pub const MAX_DECODED_SIZE: usize = 32 * 1024 * 1024;

/// What the walk makes of a message.
#[derive(Clone, Debug)]
pub struct MessageText {
    pub body: Body,
    pub attachments: Vec<Attachment>,
}

/// The text shown, or what is said in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    Text(String),
    /// The part chosen cannot be decoded.
    Undecodable,
    /// The message has no text part at all.
    NoText,
    /// A bound was reached: the message shows none of its text.
    BoundReached(Bound),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bound {
    Depth,
    Parts,
    DecodedSize,
    /// One of a part's three fields is past its bound (CM8, v2.0.221).
    HeaderField,
}

/// An attachment: its file name if it gives one, its type, and the size of what it holds once
/// decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    pub name: Option<String>,
    pub content_type: String,
    pub size: u64,
}

/// One part of the tree, as the walk sees it.
struct Part<'a> {
    /// The whole part, its headers included.
    bytes: &'a [u8],
    depth: usize,
}

/// A candidate for the body, in the tree's order: plain or HTML, and its text if it decoded.
struct Candidate {
    html: bool,
    text: Option<String>,
}

/// What the walk found: the message's text and attachments, an attachment's bytes when one was
/// asked for, and the HTML of the body it chose when that body is HTML (the links' only source).
struct Walked {
    text: MessageText,
    kept: Option<Vec<u8>>,
    html: Option<String>,
}

/// Splits an entity into its header and its body, at the first empty line.
fn split_entity(bytes: &[u8]) -> (&[u8], &[u8]) {
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"\r\n\r\n") {
            return (&bytes[..i], &bytes[i + 4..]);
        }
        if bytes[i..].starts_with(b"\n\n") {
            return (&bytes[..i], &bytes[i + 2..]);
        }
        i += 1;
    }
    (bytes, &[])
}

/// The parts of a multipart body between its delimiters (RFC 2046 §5.1.1): a delimiter is
/// `--boundary` at the start of a line; the line break before it belongs to it.
fn split_multipart<'a>(body: &'a [u8], boundary: &str) -> Vec<&'a [u8]> {
    let delim = format!("--{boundary}");
    let d = delim.as_bytes();
    // Each delimiter: (start of the line break before it, end of its own line, closing).
    let mut marks: Vec<(usize, usize, bool)> = Vec::new();
    let mut i = 0;
    while i + d.len() <= body.len() {
        let at_line_start = i == 0 || body[i - 1] == b'\n';
        if at_line_start && body[i..].starts_with(d) {
            let after = i + d.len();
            let closing = body[after..].starts_with(b"--");
            let rest = if closing { after + 2 } else { after };
            // A delimiter is followed by optional white space and the end of its line, or the end.
            let mut j = rest;
            while j < body.len() && (body[j] == b' ' || body[j] == b'\t') {
                j += 1;
            }
            let ends_line = j == body.len() || body[j] == b'\n' || body[j..].starts_with(b"\r\n");
            if ends_line {
                let line_end = if j == body.len() {
                    j
                } else if body[j] == b'\n' {
                    j + 1
                } else {
                    j + 2
                };
                let mut before = i;
                if before > 0 && body[before - 1] == b'\n' {
                    before -= 1;
                    if before > 0 && body[before - 1] == b'\r' {
                        before -= 1;
                    }
                }
                marks.push((before, line_end, closing));
                if closing {
                    break;
                }
                i = line_end;
                continue;
            }
        }
        // Next line.
        match body[i..].iter().position(|b| *b == b'\n') {
            Some(p) => i += p + 1,
            None => break,
        }
    }
    let mut parts = Vec::new();
    for w in marks.windows(2) {
        let (start, end) = (w[0].1, w[1].0);
        if w[0].2 {
            break;
        }
        if start <= end {
            parts.push(&body[start..end]);
        }
    }
    // A body that is never closed: its last part runs to the end.
    if let Some(last) = marks.last() {
        if !last.2 && last.1 <= body.len() {
            parts.push(&body[last.1..]);
        }
    }
    parts
}

/// The walk of a message's bytes: its text, or what is said in its place, and its attachments.
pub fn message_text(raw: &[u8]) -> MessageText {
    walk(raw, None).text
}

/// The decoded bytes of the attachment at `place` among those [`message_text`] lists (CM12, CM28: a
/// document made from an attachment), with its description; none when there is no such attachment
/// or its bytes do not decode as its encoding says.
pub fn attachment_bytes(raw: &[u8], place: usize) -> Option<(Attachment, Vec<u8>)> {
    let w = walk(raw, Some(place));
    Some((w.text.attachments.get(place)?.clone(), w.kept?))
}

/// A leaf's body decoded by Sovereign (CM8, v2.0.221): its transfer encoding (base64,
/// quoted-printable, or as written); none when it does not decode as its encoding says.
fn decode_body(transfer: Option<&str>, body: &[u8]) -> Option<Vec<u8>> {
    use base64::Engine;
    match transfer.map(|t| t.trim().to_ascii_lowercase()).as_deref() {
        Some("base64") => {
            let clean: Vec<u8> = body.iter().copied().filter(|c| !c.is_ascii_whitespace()).collect();
            let engine = base64::engine::GeneralPurpose::new(
                &base64::alphabet::STANDARD,
                base64::engine::GeneralPurposeConfig::new()
                    .with_decode_padding_mode(base64::engine::DecodePaddingMode::Indifferent)
                    .with_decode_allow_trailing_bits(true),
            );
            engine.decode(&clean).ok()
        }
        Some("quoted-printable") => Some(quoted_printable(body)),
        _ => Some(body.to_vec()),
    }
}

/// Quoted-printable (RFC 2045 §6.7), one pass: `=XX` a byte, `=` at a line's end a soft break.
fn quoted_printable(b: &[u8]) -> Vec<u8> {
    let hex = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'=' {
            if b.get(i + 1) == Some(&b'\r') && b.get(i + 2) == Some(&b'\n') {
                i += 3;
                continue;
            }
            if b.get(i + 1) == Some(&b'\n') {
                i += 2;
                continue;
            }
            if let (Some(h), Some(l)) = (b.get(i + 1).and_then(|c| hex(*c)), b.get(i + 2).and_then(|c| hex(*c))) {
                out.push(h << 4 | l);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

/// A text part's bytes read in its charset (none written: UTF-8); none for a charset no one knows
/// (CM8: said as a part that cannot be read, never guessed).
fn body_text(charset: Option<&str>, bytes: &[u8]) -> Option<String> {
    match charset {
        // A part that names no charset: its bytes, the whole part, read as UTF-8 when they are valid
        // UTF-8, as windows-1252 otherwise; one pass to know (CM8, v2.0.226). A named charset is never
        // overruled. Decision made by Claude Fable 5.2 (2026-11-30), based on principles set by the
        // project owner (2026-11-14).
        None => Some(match std::str::from_utf8(bytes) {
            Ok(s) => s.to_string(),
            Err(_) => encoding_rs::WINDOWS_1252.decode_without_bom_handling(bytes).0.into_owned(),
        }),
        Some(cs) => super::words::charset_text(cs, bytes),
    }
}

fn walk(raw: &[u8], keep: Option<usize>) -> Walked {
    let mut kept: Option<Vec<u8>> = None;
    let mut attachments = Vec::new();
    let mut candidates: Vec<Candidate> = Vec::new();
    let mut decoded_total = 0usize;
    let mut parts_seen = 0usize;
    let mut stack = vec![Part { bytes: raw, depth: 0 }];
    let reached = |b: Bound, attachments: Vec<Attachment>| Walked { text: MessageText { body: Body::BoundReached(b), attachments }, kept: None, html: None };

    while let Some(part) = stack.pop() {
        parts_seen += 1;
        if parts_seen > MAX_PARTS {
            return reached(Bound::Parts, attachments);
        }
        let (head, body) = split_entity(part.bytes);
        // A part's three fields and no other, the first occurrence of each, within its bound (CM8, v2.0.221
        // and v2.0.224).
        let mut fields: Vec<(&str, String)> = Vec::new();
        for (name, v) in super::fields::listed(head, &super::fields::PART, |_| super::fields::PART_FIELD_BOUND, |_| false) {
            match v {
                super::fields::Bounded::Within(s) => fields.push((name, s)),
                super::fields::Bounded::Past(_) => return reached(Bound::HeaderField, attachments),
            }
        }
        let field = |name: &str| fields.iter().find(|(n, _)| *n == name).map(|(_, v)| v.clone());
        let content_type = field("Content-Type").map(|v| super::words::decode_words(&v)).unwrap_or_else(|| "text/plain".into());
        let ctype = super::fields::parameters(&content_type, |k| k == "boundary" || k == "charset" || k == "name" || k.starts_with("name*"));
        let mimetype = if ctype.main.contains('/') { ctype.main.clone() } else { "text/plain".to_string() };

        if let Some(boundary) = mimetype.starts_with("multipart/").then(|| ctype.get("boundary").map(str::to_string)).flatten() {
            if part.depth >= MAX_DEPTH {
                return reached(Bound::Depth, attachments);
            }
            // Children in the tree's order: pushed last first.
            for child in split_multipart(body, &boundary).into_iter().rev() {
                stack.push(Part { bytes: child, depth: part.depth + 1 });
            }
            continue;
        }

        let disposition = field("Content-Disposition").map(|v| super::fields::parameters(&v, |k| k == "filename" || k.starts_with("filename*")));
        let file_name = disposition
            .as_ref()
            .and_then(|d| super::fields::file_name(d, "filename"))
            .or_else(|| super::fields::file_name(&ctype, "name"));
        let is_attachment = file_name.is_some() || disposition.as_ref().is_some_and(|d| d.main == "attachment");
        let is_text = mimetype == "text/plain" || mimetype == "text/html";

        // A part nested as a message, or a multipart without a boundary, is kept whole as it is.
        let decodable = !mimetype.starts_with("multipart/") && !mimetype.starts_with("message/");
        // Decoded by Sovereign: no parser is handed the part (CM8, v2.0.221).
        let raw_body: Option<Result<Vec<u8>, ()>> =
            decodable.then(|| decode_body(field("Content-Transfer-Encoding").as_deref(), body).ok_or(()));

        if is_text && !is_attachment {
            let html = mimetype == "text/html";
            match raw_body {
                Some(Ok(bytes)) => {
                    decoded_total = decoded_total.saturating_add(bytes.len());
                    if decoded_total > MAX_DECODED_SIZE {
                        return reached(Bound::DecodedSize, attachments);
                    }
                    let text = body_text(ctype.get("charset"), &bytes);
                    candidates.push(Candidate { html, text });
                }
                _ => candidates.push(Candidate { html, text: None }),
            }
            continue;
        }

        if keep == Some(attachments.len()) {
            kept = match &raw_body {
                Some(Ok(bytes)) => Some(bytes.clone()),
                _ => None,
            };
        }
        let size = match raw_body {
            Some(Ok(bytes)) => bytes.len(),
            // Not decodable as its encoding says: its size is that of what it holds as written.
            _ => body.len(),
        };
        decoded_total = decoded_total.saturating_add(size);
        if decoded_total > MAX_DECODED_SIZE {
            return reached(Bound::DecodedSize, attachments);
        }
        attachments.push(Attachment { name: file_name, content_type: mimetype, size: size as u64 });
    }

    // The first plain part; failing one, the first HTML part. A chosen part that could not be
    // decoded is said as such.
    let chosen = candidates.iter().find(|c| !c.html).or_else(|| candidates.iter().find(|c| c.html));
    let body = match chosen {
        None => Body::NoText,
        Some(Candidate { text: None, .. }) => Body::Undecodable,
        Some(Candidate { html: false, text: Some(t) }) => Body::Text(t.clone()),
        Some(Candidate { html: true, text: Some(t) }) => Body::Text(html_to_text(t)),
    };
    let html = match chosen {
        Some(Candidate { html: true, text: Some(t) }) => Some(t.clone()),
        _ => None,
    };
    Walked { text: MessageText { body, attachments }, kept, html }
}

/// The links of the body shown (CM13), in order: each anchor's text and the address it names,
/// entities decoded. Only a body shown from HTML has any; a message whose walk shows a plain part
/// has none. Nothing they name is fetched.
pub fn links(raw: &[u8]) -> Vec<(String, String)> {
    // The HTML the bounded walk chose for the body, and nothing else (CM8): no parser is handed the
    // whole original.
    let Some(html) = walk(raw, None).html else { return Vec::new() };
    let mut out = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut from = 0;
    super::words::step(html.len());
    while let Some(at) = find_counted(&lower, from, "<a ") {
        let Some(tag_end) = find_counted(&lower, at, ">") else { break };
        let tag = &html[at..tag_end];
        let Some(close) = find_counted(&lower, tag_end, "</a") else { break };
        super::words::step(tag.len());
        let href = tag.find("href=").and_then(|h| {
            let rest = &tag[h + 5..];
            let q = rest.chars().next()?;
            if q == '"' || q == '\'' {
                rest[1..].find(q).map(|e| rest[1..1 + e].to_string())
            } else {
                Some(rest.split_whitespace().next().unwrap_or("").to_string())
            }
        });
        if let Some(href) = href {
            let text = html_to_text(&html[tag_end + 1..close]).split_whitespace().collect::<Vec<_>>().join(" ");
            out.push((text, html_to_text(&href).trim().to_string()));
        }
        from = close + 3;
    }
    out
}

/// The line Sovereign shows in a message's place when its walk yields no text (CM8), and gives the
/// assistant's tools in its place (CM10, CM11); `None` for a body with text. These words are
/// Sovereign's, never the sender's.
pub fn line_in_place(body: &Body) -> Option<String> {
    let line = match body {
        Body::Text(_) => return None,
        Body::Undecodable => "A part of this message cannot be read.",
        Body::NoText => "This message has no text to show.",
        Body::BoundReached(Bound::Depth) => "This message is nested too deeply to be read.",
        Body::BoundReached(Bound::Parts) => "This message has too many parts to be read.",
        Body::BoundReached(Bound::DecodedSize) => "This message's text is too large to be shown.",
        Body::BoundReached(Bound::HeaderField) => "A part of this message has a header too long to be read.",
    };
    Some(line.to_string())
}

/// HTML read as plain text: its markup dropped, what is not shown (the head, styles, scripts,
/// comments) dropped whole, block elements as line breaks, entities decoded. Nothing it names is
/// fetched.
/// The position of `pat` in `hay` at or after `from`, its search counted as the bytes it passes.
fn find_counted(hay: &str, from: usize, pat: &str) -> Option<usize> {
    let r = hay[from..].find(pat);
    super::words::step(r.map(|p| p + pat.len()).unwrap_or(hay.len() - from));
    r.map(|p| from + p)
}

pub fn html_to_text(html: &str) -> String {
    const HIDDEN: [&str; 5] = ["head", "style", "script", "title", "template"];
    const BLOCKS: [&str; 16] =
        ["br", "p", "div", "li", "tr", "h1", "h2", "h3", "h4", "h5", "h6", "table", "blockquote", "ul", "ol", "hr"];
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len());
    let mut i = 0;
    let b = html.as_bytes();
    while i < b.len() {
        if b[i] == b'<' {
            if lower[i..].starts_with("<!--") {
                i = find_counted(&lower, i, "-->").map(|p| p + 3).unwrap_or(b.len());
                continue;
            }
            let next = b.get(i + 1).copied().unwrap_or(b' ');
            if next.is_ascii_alphabetic() || next == b'/' || next == b'!' || next == b'?' {
                // An unclosed tag runs to the end of the text; every cut falls on an ASCII byte or
                // the end, never inside a character (CM8).
                let close = find_counted(html, i, ">").unwrap_or(b.len());
                let end = (close + 1).min(b.len());
                let tag = &lower[i + 1..close.max(i + 1)];
                let closing = tag.starts_with('/');
                let name: String =
                    tag.trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
                if !closing && HIDDEN.contains(&name.as_str()) {
                    let close = format!("</{name}");
                    i = find_counted(&lower, end, &close).unwrap_or(b.len());
                    i = if i < b.len() { find_counted(&lower, i, ">").map(|p| p + 1).unwrap_or(b.len()) } else { i };
                    continue;
                }
                if BLOCKS.contains(&name.as_str()) {
                    out.push('\n');
                }
                i = end;
                continue;
            }
        }
        if b[i] == b'&' {
            if let Some((ch, len)) = entity(&html[i..]) {
                out.push(ch);
                i += len;
                continue;
            }
        }
        let ch = html[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
        super::words::step(1);
    }
    super::words::step(out.len());
    tidy(&out)
}

/// The character an entity at the start of `s` stands for, and the entity's length.
fn entity(s: &str) -> Option<(char, usize)> {
    // An entity is short: its end is looked for within its first bytes only, never in the whole
    // rest of the text (CM8).
    let window = &s.as_bytes()[..s.len().min(13)];
    super::words::step(window.len());
    let end = window.iter().position(|c| *c == b';')?;
    let name = &s[1..end];
    let ch = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        _ if name.starts_with("#x") || name.starts_with("#X") => char::from_u32(u32::from_str_radix(&name[2..], 16).ok()?)?,
        _ if name.starts_with('#') => char::from_u32(name[1..].parse().ok()?)?,
        _ => return None,
    };
    Some((ch, end + 1))
}

/// White space as a reader expects it: runs of spaces as one, at most one empty line in a row.
fn tidy(s: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for line in s.split('\n') {
        let l = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if l.is_empty() && lines.last().is_none_or(|p| p.is_empty()) {
            continue;
        }
        lines.push(l);
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_markup_and_hidden_parts_are_dropped() {
        let t = html_to_text("<html><head><style>p{}</style></head><body><p>a &amp; b</p><script>x()</script>c</body></html>");
        assert_eq!(t, "a & b\nc");
    }

    #[test]
    fn a_boundary_that_prefixes_another_is_not_taken_for_it() {
        let body = b"--a1\r\nX: y\r\n\r\none\r\n--a1--\r\n";
        assert_eq!(split_multipart(body, "a").len(), 0);
        assert_eq!(split_multipart(body, "a1").len(), 1);
    }
}
