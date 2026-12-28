//! What a mail server sends is read within bounds before the IMAP library reads it (CM8b): a line,
//! outside a message's bytes, of at most 4 MiB; a message's bytes (a literal) of at most the size
//! bound (CM8); lists nested at most 100 deep, the answer's own outermost list counting as the
//! first. Past one, nothing more is read: every later read fails, so the library never sees the
//! bytes past the bound, and the session can only end.
//!
//! The reader follows the answer's syntax as far as the bounds need it (RFC 9051, « Formal
//! syntax »): quoted strings, in which a parenthesis is a character; literals `{n}` and `~{n}`,
//! whose `n` bytes are a message's and are not read as syntax; and the line end, which ends an
//! answer unless its line announced a literal.
//!
//! A status answer (`OK`, `NO`, `BAD`, `BYE`, `PREAUTH`, tagged or not, under a tag of any length)
//! and a continuation request (`+`) are the one place where the reader and the library could frame
//! a size in braces at a line's end two ways: as text, or as a literal (a `BADCHARSET` code's
//! astrings may be literals). Such a line is refused, as a bound passed: what follows it is never
//! read, whichever way the library would have framed it.

use std::fmt;
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use crate::mail::MAX_MESSAGE_SIZE;

/// The longest line read outside a message's bytes.
pub(crate) const LINE_BOUND: u64 = 4 * 1024 * 1024;
/// The deepest nesting of lists read, the answer's outermost list counting as the first.
pub(crate) const DEPTH_BOUND: usize = 100;
/// The longest word that can name a status answer (`PREAUTH`).
const STATUS_WORD: usize = 7;

/// What the start of an answer's first line says of it, read byte by byte.
#[derive(Debug)]
enum Head {
    /// In its first word (a tag, `*` or `+`), of any length: the server writes it.
    First { empty: bool },
    /// In its second word, kept up to a status word's length.
    Second(Vec<u8>),
    /// Known: whether the line is a status answer or a continuation request.
    Known(bool),
}

/// Where the reading stands in the server's answers.
#[derive(Debug)]
enum State {
    /// In a line: its length so far, and what is open in it.
    Line,
    /// In a literal's bytes: how many are left.
    Literal(u64),
}

/// A stream whose answers are read within the bounds above (CM8b). Writes go through as they are.
pub(crate) struct Bounded<S> {
    inner: S,
    state: State,
    /// Bytes of the current line, outside literals.
    line: u64,
    /// Lists open in the current answer.
    depth: usize,
    in_quote: bool,
    escaped: bool,
    /// The digits of a literal's length being read after `{`, and whether the line's last
    /// non-space bytes so far are a complete `{n}`.
    digits: Option<u64>,
    literal_ahead: Option<u64>,
    /// What the answer's first line is, as far as it is read.
    head: Head,
    /// The answer is past its first line's end (a literal followed it).
    past_first_line: bool,
    /// A bound was passed: every later read fails.
    passed: Option<&'static str>,
}

impl<S> fmt::Debug for Bounded<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Bounded").field("passed", &self.passed).finish_non_exhaustive()
    }
}

impl<S> Bounded<S> {
    pub(crate) fn new(inner: S) -> Self {
        Bounded {
            inner,
            state: State::Line,
            line: 0,
            depth: 0,
            in_quote: false,
            escaped: false,
            digits: None,
            literal_ahead: None,
            head: Head::First { empty: true },
            past_first_line: false,
            passed: None,
        }
    }

    /// Reads one byte of an answer's first line (not its line end) into what the line is known to be
    /// (RFC 9051: `resp-cond-state`, `resp-cond-bye`, `resp-cond-auth` and `continue-req` end in free
    /// text). The first word is skipped whatever its length; the second is compared case-blind.
    fn read_head(&mut self, b: u8) {
        self.head = match std::mem::replace(&mut self.head, Head::Known(false)) {
            Head::First { empty: true } if b == b'+' => Head::Known(true),
            Head::First { .. } if b == b' ' => Head::Second(Vec::with_capacity(STATUS_WORD)),
            Head::First { .. } => Head::First { empty: false },
            Head::Second(mut word) if b.is_ascii_alphabetic() => {
                if word.len() == STATUS_WORD {
                    Head::Known(false)
                } else {
                    word.push(b);
                    Head::Second(word)
                }
            }
            Head::Second(word) => Head::Known(
                ["OK", "NO", "BAD", "BYE", "PREAUTH"].iter().any(|w| word.eq_ignore_ascii_case(w.as_bytes())),
            ),
            known @ Head::Known(_) => known,
        };
    }

    /// Reads `bytes` as the next of the server's answers; returns how many of them are within the
    /// bounds. Fewer than all means a bound is passed at the first one not counted.
    fn scan(&mut self, bytes: &[u8]) -> usize {
        let mut i = 0;
        while i < bytes.len() {
            if let State::Literal(left) = self.state {
                // A message's bytes: counted, not read as syntax.
                let take = (left.min((bytes.len() - i) as u64)) as usize;
                i += take;
                let left = left - take as u64;
                self.state = if left == 0 { State::Line } else { State::Literal(left) };
                continue;
            }
            let b = bytes[i];
            if b == b'\n' {
                // A line ends: the answer goes on with a literal's bytes, or it is over.
                self.line = 0;
                self.in_quote = false;
                self.escaped = false;
                self.digits = None;
                let status = !self.past_first_line && matches!(self.head, Head::Known(true));
                if status && self.literal_ahead.is_some() {
                    self.passed = Some("a status answer of the server's ends with a size in braces");
                    return i;
                }
                match self.literal_ahead.take() {
                    Some(n) => {
                        self.past_first_line = true;
                        self.state = if n == 0 { State::Line } else { State::Literal(n) };
                    }
                    _ => {
                        self.depth = 0;
                        self.head = Head::First { empty: true };
                        self.past_first_line = false;
                    }
                }
                i += 1;
                continue;
            }
            self.line += 1;
            if self.line > LINE_BOUND {
                self.passed = Some("a line of the server's answer is past its bound");
                return i;
            }
            if b == b'\r' {
                i += 1;
                continue;
            }
            if !self.past_first_line {
                self.read_head(b);
            }
            // Any byte after a complete `{n}` but the line end means it was no literal.
            self.literal_ahead = None;
            if self.in_quote {
                if self.escaped {
                    self.escaped = false;
                } else if b == b'\\' {
                    self.escaped = true;
                } else if b == b'"' {
                    self.in_quote = false;
                }
                i += 1;
                continue;
            }
            match (b, self.digits) {
                (b'{', _) => self.digits = Some(0),
                (b'0'..=b'9', Some(d)) => {
                    let d = d.saturating_mul(10).saturating_add(u64::from(b - b'0'));
                    if d > MAX_MESSAGE_SIZE {
                        self.passed = Some("a message's bytes in the server's answer are past the size bound");
                        return i;
                    }
                    self.digits = Some(d);
                }
                // A non-synchronizing literal's `+` is a client's; a server's answer has none.
                (b'}', Some(d)) => {
                    self.digits = None;
                    self.literal_ahead = Some(d);
                }
                _ => {
                    self.digits = None;
                    match b {
                        b'"' => self.in_quote = true,
                        b'(' => {
                            self.depth += 1;
                            if self.depth > DEPTH_BOUND {
                                self.passed = Some("the server's answer is nested past its bound");
                                return i;
                            }
                        }
                        b')' => self.depth = self.depth.saturating_sub(1),
                        _ => {}
                    }
                }
            }
            i += 1;
        }
        bytes.len()
    }
}

fn passed_error(why: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}

impl<S: AsyncRead + Unpin> AsyncRead for Bounded<S> {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        let this = &mut *self;
        if let Some(why) = this.passed {
            return Poll::Ready(Err(passed_error(why)));
        }
        let start = buf.filled().len();
        match Pin::new(&mut this.inner).poll_read(cx, buf) {
            Poll::Ready(Ok(())) => {
                let within = this.scan(&buf.filled()[start..]);
                if this.passed.is_some() {
                    // Only the bytes within the bounds are given; the rest is never read.
                    buf.set_filled(start + within);
                    if within == 0 {
                        return Poll::Ready(Err(passed_error(this.passed.unwrap_or("a bound is passed"))));
                    }
                }
                Poll::Ready(Ok(()))
            }
            other => other,
        }
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Bounded<S> {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

/// The stream a mail session reads: the gate's, within the bounds above.
pub(crate) type MailStream = Bounded<crate::gate::GateStream>;

#[cfg(test)]
mod tests {
    use super::*;

    fn read_all(bytes: &[u8]) -> (usize, Option<&'static str>) {
        let mut b = Bounded::new(());
        let n = b.scan(bytes);
        (n, b.passed)
    }

    #[test]
    fn depth_counts_the_outermost_list_and_stops_at_101() {
        let mut ok = String::from("* 1 FETCH ");
        ok.push_str(&"(".repeat(100));
        ok.push_str(&")".repeat(100));
        ok.push_str("\r\n");
        assert_eq!(read_all(ok.as_bytes()).1, None);
        let mut deep = String::from("* 1 FETCH ");
        deep.push_str(&"(".repeat(101));
        assert!(read_all(deep.as_bytes()).1.is_some());
    }

    #[test]
    fn a_parenthesis_in_a_quoted_string_or_a_literal_is_not_a_list() {
        let quoted = format!("* OK \"{}\"\r\n", "(".repeat(200));
        assert_eq!(read_all(quoted.as_bytes()).1, None);
        let literal = format!("* 1 FETCH (BODY[] {{200}}\r\n{})\r\n", "(".repeat(200));
        assert_eq!(read_all(literal.as_bytes()).1, None);
    }

    #[test]
    fn a_literal_past_the_size_bound_is_refused_at_its_length() {
        let s = format!("* 1 FETCH (BODY[] {{{}}}\r\n", MAX_MESSAGE_SIZE + 1);
        let (n, passed) = read_all(s.as_bytes());
        assert!(passed.is_some());
        assert!(n < s.len());
    }

    #[test]
    fn depth_starts_again_at_each_answer() {
        let mut s = String::new();
        for _ in 0..3 {
            s.push_str("* 1 FETCH ");
            s.push_str(&"(".repeat(60));
            s.push_str("\r\n");
        }
        assert_eq!(read_all(s.as_bytes()).1, None);
    }
}
