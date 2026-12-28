//! A message's sender, as its headers claim it and as the person's provider judged it (spec ch. 13,
//! C-COMMS, CM14 and CM24).
//!
//! The `From` field is read by the mail address rules (RFC 5322 §3.4): display names, quoted
//! strings, comments and groups. A display name, an encoded word or a comment is never taken for
//! the address, and a field holding more than one address gives none, so that a header cannot
//! smuggle a second address. The address is normalised: the domain in lower case, the local part
//! exactly as written.
//!
//! The verdict is the provider's: the topmost `Authentication-Results` header whose identifier is
//! the one the account's configuration names, matched whole, and in it a DMARC pass for the visible
//! `From` address's domain. Anything else is « not verified ».

/// The provider's verdict on a received message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Verified,
    NotVerified,
}

/// A message's header fields, in order, each name with its value unfolded (raw bytes, read
/// lossily as text: nothing here decodes an encoded word).
pub(crate) fn header_fields(raw: &[u8]) -> Vec<(String, String)> {
    // The header ends at the first empty line.
    let end = find_header_end(raw);
    let head = String::from_utf8_lossy(&raw[..end]);
    let mut out: Vec<(String, String)> = Vec::new();
    for line in head.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.starts_with(' ') || line.starts_with('\t') {
            // A folded continuation: the CRLF goes, the white space stays.
            if let Some((_, v)) = out.last_mut() {
                v.push_str(line);
            }
            continue;
        }
        if let Some((name, value)) = line.split_once(':') {
            out.push((name.trim().to_string(), value.to_string()));
        }
    }
    out
}

pub(crate) fn find_header_end(raw: &[u8]) -> usize {
    let mut i = 0;
    while i < raw.len() {
        if raw[i..].starts_with(b"\r\n\r\n") {
            return i;
        }
        if raw[i..].starts_with(b"\n\n") {
            return i;
        }
        i += 1;
    }
    raw.len()
}

#[derive(Debug, PartialEq)]
enum Tok {
    /// A run of atom characters (dots included), as written.
    Word(String),
    /// A quoted string, as written with its quotes.
    Quoted(String),
    Special(char),
}

/// The tokens of an address field, comments and white space dropped. `None` when the field is not
/// well formed (an unclosed quote or comment).
fn tokens(s: &str) -> Option<Vec<Tok>> {
    let c: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch == '(' {
            // A comment, nested comments and quoted pairs inside it.
            let mut depth = 0usize;
            loop {
                let x = *c.get(i)?;
                match x {
                    '\\' => i += 1,
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            i += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
        } else if ch == '"' {
            let start = i;
            i += 1;
            loop {
                let x = *c.get(i)?;
                if x == '\\' {
                    i += 2;
                    continue;
                }
                i += 1;
                if x == '"' {
                    break;
                }
            }
            out.push(Tok::Quoted(c[start..i].iter().collect()));
        } else if "<>@,;:[]".contains(ch) {
            out.push(Tok::Special(ch));
            i += 1;
        } else if ch == ')' || ch == '\\' {
            return None;
        } else {
            let start = i;
            while i < c.len() && !c[i].is_whitespace() && !"()<>@,;:[]\"\\".contains(c[i]) {
                i += 1;
            }
            out.push(Tok::Word(c[start..i].iter().collect()));
        }
    }
    Some(out)
}

/// An `addr-spec` from its tokens: a local part (dot-atoms or quoted strings) then `@` and a
/// domain. Normalised: the domain in lower case, the local part as written.
fn addr_spec(toks: &[Tok]) -> Option<String> {
    let at = toks.iter().rposition(|t| *t == Tok::Special('@'))?;
    let (local, domain) = (&toks[..at], &toks[at + 1..]);
    if local.is_empty() || domain.is_empty() {
        return None;
    }
    let mut l = String::new();
    for t in local {
        match t {
            Tok::Word(w) => l.push_str(w),
            Tok::Quoted(q) => l.push_str(q),
            Tok::Special(_) => return None,
        }
    }
    let mut d = String::new();
    for t in domain {
        match t {
            Tok::Word(w) => d.push_str(w),
            Tok::Special(_) | Tok::Quoted(_) => return None,
        }
    }
    if l.starts_with('.') || l.ends_with('.') || d.starts_with('.') || d.ends_with('.') {
        return None;
    }
    // A domain with an empty label (two dots in a row) is no address either (CM14, v2.0.251). The
    // domain only: the local part is read as written.
    if d.contains("..") {
        return None;
    }
    // The domain lowered by ASCII rules only, as mail's own names are compared: no letter outside
    // ASCII becomes one inside it (the Kelvin sign is not a `k`).
    Some(format!("{l}@{}", d.to_ascii_lowercase()))
}

/// The one address of an address field, or none: a field with two mailboxes, a group, or no
/// address at all gives none.
fn single_address(field: &str) -> Option<String> {
    let toks = tokens(field)?;
    // A group, or a second mailbox: never the second address, and here not the first either.
    if toks.iter().any(|t| matches!(t, Tok::Special(',') | Tok::Special(':') | Tok::Special(';'))) {
        return None;
    }
    mailbox(&toks)
}

/// The addresses of one field of a message (`To`, for one), each normalised, as
/// [`recipient_addresses`] reads each of its fields.
pub(crate) fn field_addresses(raw: &[u8], name: &str) -> Vec<String> {
    let top = super::fields::top(raw);
    top.within(name).map(list_addresses).unwrap_or_default()
}

/// The mailboxes of one address field's value, a group's members included; a mailbox that holds no
/// address is left out. At most a hundred (CM8, v2.0.221).
fn list_addresses(value: &str) -> Vec<String> {
    let Some(toks) = tokens(value) else { return Vec::new() };
    let mut field: Vec<String> = Vec::new();
    let mut piece: Vec<Tok> = Vec::new();
    for t in toks {
        match t {
            // A group's name ends at its colon; its members follow, to its semicolon.
            Tok::Special(':') => piece.clear(),
            Tok::Special(',') | Tok::Special(';') => {
                field.extend(mailbox(&piece));
                piece.clear();
            }
            t => piece.push(t),
        }
    }
    field.extend(mailbox(&piece));
    field.truncate(super::fields::MAX_ADDRESSES);
    field
}

/// The addresses of a field she wrote, « To » or « Cc » (ch. 13, C-SEND SN5), read by the same
/// rules as a received message's: one mailbox between two commas (or semicolons, as some programs
/// write them), each read whole or refused. Normalised as CM14 does; a name written with an address
/// is not kept. `Err` names the first mailbox, as she wrote it, that holds no address read whole.
pub(crate) fn written_addresses(field: &str) -> Result<Vec<String>, String> {
    Ok(written_mailboxes(field)?.into_iter().map(|(_, a)| a).collect())
}

/// As [`written_addresses`], each address with the mailbox as she wrote it, its name included.
pub(crate) fn written_mailboxes(field: &str) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    for piece in split_mailboxes(field) {
        let piece = piece.trim();
        if piece.is_empty() {
            continue;
        }
        match tokens(piece).as_deref().and_then(mailbox) {
            Some(a) => out.push((piece.to_string(), a)),
            None => return Err(piece.to_string()),
        }
    }
    Ok(out)
}

/// A field cut at its commas and semicolons, those inside a quoted string or a comment kept.
fn split_mailboxes(field: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut start, mut quoted, mut depth, mut escaped) = (0usize, false, 0usize, false);
    for (i, c) in field.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match c {
            '\\' if quoted || depth > 0 => escaped = true,
            '"' if depth == 0 => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted && depth > 0 => depth -= 1,
            ',' | ';' if !quoted && depth == 0 => {
                out.push(&field[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&field[start..]);
    out
}

/// Every address of the message's `To`, `Cc` and `Bcc` fields, each normalised: one per mailbox, a
/// group's members included, a mailbox that holds no address left out. Read only for her own mail,
/// to know whom she addressed (CM18: addressing someone in copy is a deliberate act too).
pub(crate) fn recipient_addresses(raw: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    let top = super::fields::top(raw);
    // The first occurrence of each field, whatever its length; past its bound it gives no address,
    // and no later occurrence takes its place (CM8, v2.0.224).
    // At most a hundred addresses read from each field (CM8, v2.0.221).
    for value in ["To", "Cc", "Bcc"].into_iter().filter_map(|name| top.within(name)) {
        out.extend(list_addresses(value));
    }
    out
}

/// One mailbox's address from its tokens: an `addr-spec`, or a display name of words and quoted
/// strings followed by one angle address.
fn mailbox(toks: &[Tok]) -> Option<String> {
    let open = toks.iter().filter(|t| **t == Tok::Special('<')).count();
    let close = toks.iter().filter(|t| **t == Tok::Special('>')).count();
    match (open, close) {
        (0, 0) => addr_spec(toks),
        (1, 1) => {
            let a = toks.iter().position(|t| *t == Tok::Special('<'))?;
            let b = toks.iter().position(|t| *t == Tok::Special('>'))?;
            // Nothing after the angle address but what was dropped (comments, space).
            if b < a || b != toks.len() - 1 {
                return None;
            }
            // The display name before it is words and quoted strings only.
            if toks[..a].iter().any(|t| matches!(t, Tok::Special(_))) {
                return None;
            }
            addr_spec(&toks[a + 1..b])
        }
        _ => None,
    }
}

/// The visible `From`'s display name, decoded (RFC 2047), as the inbox shows who a message claims
/// to be from (CM27); none when it names none. A sender's claim, shown as such.
pub fn sender_name(raw: &[u8]) -> Option<String> {
    // The bounded reader of the listed fields (CM8); the name is what stands before the address, its
    // quotes and its encoded words read. In steps that grow with the field's length.
    // Who sent the message is decided once: where it gives no sender (more than one `From`, of any
    // length, or one past its bound), no name either (CM14). Decision made by Claude Fable 5.2
    // (2026-11-30), based on principles set by the project owner (2026-11-14).
    sender_address(raw)?;
    let top = super::fields::top(raw);
    let value = top.within("From")?;
    super::words::step(value.len());
    let before = value.split('<').next().unwrap_or("");
    if !value.contains('<') {
        return None;
    }
    let name = super::words::decode_words(before.trim());
    let name = name.trim().trim_matches('"').trim();
    (!name.is_empty()).then(|| name.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// The visible `From`'s address, parsed by the mail address rules and normalised; none when the
/// message has no `From`, more than one, or a `From` that holds no single address.
pub fn sender_address(raw: &[u8]) -> Option<String> {
    // Every `From` counted first, whatever its length; then the one `From`'s bound: past it, no sender
    // (CM8, v2.0.224; CM14).
    let top = super::fields::top(raw);
    let mut from = top.all("From");
    let first = from.next()?;
    if from.next().is_some() {
        return None;
    }
    single_address(first.within()?)
}

/// The provider's verdict on a received message, for an account whose configuration names the
/// provider's identifier (`None`: not known, and nobody is verified).
pub fn verdict(raw: &[u8], provider_identifier: Option<&str>) -> Verdict {
    let provider = provider_identifier.map(|n| ProviderIdentifier::Name(n.to_string()));
    verdict_by(raw, provider.as_ref())
}

/// A provider's identifier as an account's configuration names it (CM24, v2.0.208): one name,
/// matched whole, or, for a provider whose receiving servers each sign their own name, its domain,
/// matched whole or as the last labels after a dot. Never a part of a label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderIdentifier {
    Name(String),
    Domain(String),
}

impl ProviderIdentifier {
    /// Whether a line's identifier is this provider's.
    fn matches(&self, id: &str) -> bool {
        let id = id.trim_end_matches('.').to_ascii_lowercase();
        match self {
            ProviderIdentifier::Name(n) => id == n.trim_end_matches('.').to_ascii_lowercase(),
            ProviderIdentifier::Domain(d) => {
                let d = d.trim_end_matches('.').to_ascii_lowercase();
                id == d || id.strip_suffix(&d).is_some_and(|head| head.ends_with('.') && head.len() > 1)
            }
        }
    }

    /// Whether this provider is known to write its results in several consecutive lines (Fastmail):
    /// then they are read as one run. Every other provider, Gmail's and any an account names, is read
    /// as one line, the topmost bearing its identifier, never one under it (CM24). How a provider
    /// writes is a fact Sovereign knows of it, not something the message says.
    fn writes_several_lines(&self) -> bool {
        matches!(self, ProviderIdentifier::Domain(d) if d.trim_end_matches('.').eq_ignore_ascii_case("messagingengine.com"))
    }

    /// The identifier in words: the name, or the domain.
    pub fn as_str(&self) -> &str {
        match self {
            ProviderIdentifier::Name(s) | ProviderIdentifier::Domain(s) => s,
        }
    }

    /// The provider as a person knows it (CM27, CM11): « Gmail » and « Fastmail » for the providers
    /// Sovereign knows, the identifier itself for another.
    pub fn shown(&self) -> String {
        match self {
            ProviderIdentifier::Name(n) if n.eq_ignore_ascii_case("mx.google.com") => "Gmail".into(),
            ProviderIdentifier::Domain(d) if d.eq_ignore_ascii_case("messagingengine.com") => "Fastmail".into(),
            other => other.as_str().to_string(),
        }
    }
}

/// The providers known in v0.0.14, by their IMAP server read as the gate reads it (LG4: case and a
/// final dot folded): Gmail by the name its receiving servers write, Fastmail by its domain, its
/// receiving servers each signing their own name (CM24, decided 2026-11-28).
pub fn known_provider(imap_server: &str) -> Option<ProviderIdentifier> {
    match imap_server.trim().trim_end_matches('.').to_ascii_lowercase().as_str() {
        "imap.gmail.com" => Some(ProviderIdentifier::Name("mx.google.com".into())),
        "imap.fastmail.com" => Some(ProviderIdentifier::Domain("messagingengine.com".into())),
        _ => None,
    }
}

/// CM24's verdict for an account whose provider is `provider` (`None`: not known, and nobody is
/// verified).
pub fn verdict_by(raw: &[u8], provider: Option<&ProviderIdentifier>) -> Verdict {
    let Some(provider) = provider else { return Verdict::NotVerified };
    let Some(address) = sender_address(raw) else { return Verdict::NotVerified };
    let Some((_, from_domain)) = address.rsplit_once('@') else { return Verdict::NotVerified };
    // First, which lines are the provider's, whatever their length (CM24, v2.0.241, v2.0.296): the
    // topmost `Authentication-Results` field of the whole header, if it bears the provider's identifier
    // (known from the line's first item, read within a small bound), and the lines of that field
    // bearing it that follow with no other field between them. A topmost one of another identifier
    // leaves the message not verified: a line bearing the provider's lower down is a sender's claim,
    // never read. Decided by the project owner (2026-12-11).
    let top = super::fields::top(raw);
    let fields = top.in_order();
    let provider_line = |(name, line): &(&str, super::fields::Bounded)| {
        *name == "Authentication-Results" && super::fields::provider_line_id(line).is_some_and(|id| provider.matches(&id))
    };
    let Some(start) = fields.iter().position(|(name, _)| *name == "Authentication-Results") else { return Verdict::NotVerified };
    if !provider_line(&fields[start]) {
        return Verdict::NotVerified;
    }
    // One line only, whatever stands under it, unless the provider is known to write several.
    let run = if provider.writes_several_lines() { usize::MAX } else { 1 };
    let lines: Vec<&super::fields::Bounded> = fields[start..].iter().take_while(|f| provider_line(f)).take(run).map(|(_, l)| l).collect();
    // More such lines than a provider writes (Fastmail writes four): not verified.
    if lines.len() > MAX_PROVIDER_LINES {
        return Verdict::NotVerified;
    }
    // Then their bound: one past it leaves the message not verified (CM8), nothing read around it.
    let Some(values) = lines.iter().map(|l| l.within()).collect::<Option<Vec<&str>>>() else { return Verdict::NotVerified };
    // Exactly one DMARC result among them, a pass for the visible `From`'s domain or a parent of it.
    // Each line read item by item as the standard writes it (CM24, v2.0.264): a quoted string or a
    // comment never closed in any of them leaves the message not verified, nothing after it read.
    let Some(per_line) = values.iter().map(|v| dmarc_results(v)).collect::<Option<Vec<_>>>() else { return Verdict::NotVerified };
    let results: Vec<Option<String>> = per_line.into_iter().flatten().collect();
    match results.as_slice() {
        [Some(d)] if passes_for(d, from_domain) => Verdict::Verified,
        _ => Verdict::NotVerified,
    }
}

/// Whether a DMARC pass declared for `declared` covers a `From` on `from_domain` (CM24, v2.0.251):
/// the same domain, or a parent of it matched at a label's boundary; never a declared domain of one
/// label. A dot at the declared domain's end is ignored, and only ASCII letters' case: no other
/// character becomes a letter (the Kelvin sign is not a `k`).
fn passes_for(declared: &str, from_domain: &str) -> bool {
    let declared = declared.trim_end_matches('.').to_ascii_lowercase();
    let from = from_domain.to_ascii_lowercase();
    if !declared.contains('.') {
        return false;
    }
    from == declared || from.strip_suffix(declared.as_str()).is_some_and(|rest| rest.ends_with('.'))
}

/// The most lines of the provider's own read as one (CM24, v2.0.241): Fastmail writes four.
const MAX_PROVIDER_LINES: usize = 8;

/// Removes comments from a header value (RFC 8601 allows them anywhere CFWS is).
pub(crate) fn without_comments(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut depth = 0usize;
    let mut in_quote = false;
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if depth == 0 {
                out.push(c);
                if let Some(n) = chars.next() {
                    out.push(n);
                }
            } else {
                chars.next();
            }
            continue;
        }
        if depth == 0 && c == '"' {
            in_quote = !in_quote;
            out.push(c);
            continue;
        }
        if !in_quote && c == '(' {
            depth += 1;
            out.push(' ');
            continue;
        }
        if !in_quote && c == ')' && depth > 0 {
            depth -= 1;
            continue;
        }
        if depth == 0 {
            out.push(c);
        }
    }
    out
}

/// The `authserv-id` at the head of an `Authentication-Results` value: the token before the first
/// `;` (an optional version number after it).
pub(crate) fn authserv_id(value: &str) -> Option<String> {
    let v = without_comments(value);
    let head = v.split(';').next()?;
    let id = head.split_whitespace().next()?;
    Some(id.to_string())
}

/// An item of an `Authentication-Results` value, as RFC 8601 builds on RFC 5322's grammar.
#[derive(Debug, PartialEq)]
enum Item {
    /// A run of characters that are none of white space, `;`, `=`, `(` and `"`.
    Word(String),
    /// A quoted string, its content with its escapes undone: one item, whatever it holds.
    Quoted(String),
    Equals,
    Semicolon,
}

/// The value's items, comments taken out (they end at their own closing parenthesis, comments
/// within them counted, a quote inside them being an ordinary character). `None` when a quoted
/// string or a comment is never closed: then the line is not read (CM24, v2.0.264).
fn items(value: &str) -> Option<Vec<Item>> {
    let mut out = Vec::new();
    let mut word = String::new();
    let mut chars = value.chars();
    let end_word = |word: &mut String, out: &mut Vec<Item>| {
        if !word.is_empty() {
            out.push(Item::Word(std::mem::take(word)));
        }
    };
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                end_word(&mut word, &mut out);
                let mut content = String::new();
                loop {
                    match chars.next()? {
                        '"' => break,
                        '\\' => content.push(chars.next()?),
                        other => content.push(other),
                    }
                }
                out.push(Item::Quoted(content));
            }
            '(' => {
                end_word(&mut word, &mut out);
                let mut depth = 1usize;
                while depth > 0 {
                    match chars.next()? {
                        '\\' => {
                            chars.next()?;
                        }
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                }
            }
            ';' => {
                end_word(&mut word, &mut out);
                out.push(Item::Semicolon);
            }
            '=' => {
                end_word(&mut word, &mut out);
                out.push(Item::Equals);
            }
            w if w.is_whitespace() => end_word(&mut word, &mut out),
            other => word.push(other),
        }
    }
    end_word(&mut word, &mut out);
    Some(out)
}

/// Every DMARC result in an `Authentication-Results` value, in order: the `header.from` domain of
/// a pass, none for any other result (or a pass that names no domain). `None` when the value
/// cannot be read item by item (a quoted string or a comment never closed).
fn dmarc_results(value: &str) -> Option<Vec<Option<String>>> {
    let items = items(value)?;
    let mut out = Vec::new();
    // The first part is the authserv-id (and its version); each part after a `;` is one result.
    for resinfo in items.split(|i| *i == Item::Semicolon).skip(1) {
        // Its properties, `key=value`, white space around the `=` allowed (CFWS); a value may be a
        // quoted string, one item whatever it holds.
        let mut props: Vec<(&str, &str)> = Vec::new();
        for w in resinfo.windows(3) {
            if let [Item::Word(k), Item::Equals, Item::Word(v) | Item::Quoted(v)] = w {
                props.push((k.as_str(), v.as_str()));
            }
        }
        // The method comes first: `dmarc`, with an optional version (`dmarc/1`).
        let Some((m, result)) = props.first().copied() else { continue };
        if !matches!(resinfo.first(), Some(Item::Word(k)) if k == m) {
            continue;
        }
        if !m.split('/').next().unwrap_or("").eq_ignore_ascii_case("dmarc") {
            continue;
        }
        let domain = if result.eq_ignore_ascii_case("pass") {
            props[1..].iter().find(|(k, _)| k.eq_ignore_ascii_case("header.from")).map(|(_, d)| d.to_string())
        } else {
            None
        };
        out.push(domain);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_or_trailing_text_after_the_angle_address_gives_none() {
        assert_eq!(single_address("<a@b.test> trailing"), None);
        assert_eq!(single_address("a@b.test"), Some("a@b.test".into()));
        assert_eq!(single_address("\"unclosed <a@b.test>"), None);
    }
}
