//! **After the second check on real mail: the shell's text and the inbox's header** (spec ch. 12, at
//! v2.0.247). Decision made by Claude Fable 5.2 (2026-12-02), based on principles set by the project
//! owner (2026-11-14).
//!
//! **What is held here, with the contract's words:**
//! - Ch. 12, *the shell's text*: « **A word wider than its line is broken.** The shell lays out its
//!   text with one shaper, so this holds in every window: a text breaks where it allows, between
//!   words, and a word is broken inside itself only when it alone is wider than its line (a long
//!   address, a link, a name written with no space). Nothing else moves: a line that fits is laid out
//!   as before. » Held at the shaper (`TextShaper::shape`), and through two windows: the chat and the
//!   mail inbox, each drawing a text holding a word wider than the window.
//! - Ch. 12, *Floating multi-window*: « The mail inbox (ch. 13, CM27) draws « Inbox » there [its
//!   header bar], not as the first line of its body, and keeps it there while one of its dialogs is
//!   shown: a window does not lose its name. The dialog's own name stays in the body, larger, as its
//!   first line. » Held with each of the inbox's two message dialogs open (« Make a document from this
//!   message », « File this message into a thread »). The same is held with the dialog opened through
//!   the inbox on real mail in `c_comms_check2_tests.rs`.
//!
//! **The seams** (they exist): `TextShaper::new`, `TextShaper::shape(text, max_width, font_px)`; the
//! record of drawn text (`text::take_drawn`, test builds: each text drawn with its rectangle and its
//! number of lines; `a11y_bounds::drawn`, SY4's record); the mail inbox staged as
//! `frame_balance_tests.rs` stages it (`Inbox::for_mail(MailInbox::new(..))`, `App::mail_switch`), its
//! dialog opened as the host opens it (`MailInbox::open_dialog(Dialog::new(..))`); the chat's
//! messages (`ChatPanel::msgs`), as `csay_tests.rs` adds them.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « Broken »: every line of the layout ends within the width it was given (the right edge of its
//!   last glyph at most that width, half a pixel allowed), and the layout's own width is within it.
//!   Every character of the text is still in one of its lines, in order.
//! - « Only a word that alone exceeds its line »: every place a line ends is either after white space
//!   (a break between words), or inside a word that is, alone, wider than the width given.
//! - « Nothing else moves »: a text whose every word fits is laid out exactly as parley lays it out
//!   when it breaks lines at that width (the shaper's way through v2.0.246): the same lines, each
//!   with the same text range, the same glyphs at the same places. In a text holding a long word, the
//!   lines that end before the long word starts are the same as parley's.
//! - « In every window », through a window: the text that holds the long word, as the window draws
//!   it, lies within the window's right edge (the record of drawn text, which gives the rectangle each
//!   text was laid out in).
//! - « Larger »: the dialog's name is drawn one line high, taller than the dialog's « Cancel », also
//!   one line high (the record of drawn text). « In the body, as its first line »: below the header
//!   bar, above every other text of the dialog.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use parley::{FontContext, Layout, LayoutContext, PositionedLayoutItem, StyleProperty};
use vello::kurbo::Rect;

use super::device_names_tests::{unlocked, Unlocked};
use super::{App, Window, WindowContent, WindowKind};
use crate::mail_inbox::{Dialog, DialogKind, Entry, EntryKey, MailInbox};
use crate::panels::{window_chrome, ChatMsg, Inbox, Role as ChatRole};
use crate::text::{take_drawn, Brush, DrawnText, TextShaper};

const W: f64 = 1280.0;
const H: f64 = 800.0;

const INBOX: &str = "Inbox";
const MAKE_DIALOG: &str = "Make a document from this message";
const FILE_DIALOG: &str = "File this message into a thread";
const CANCEL: &str = "Cancel";

/// A word no window is wide enough for: a link written with no space.
fn long_word(n: usize) -> String {
    let mut s = String::from("https://mail.example.org/a/very/long/path/");
    while s.len() < n {
        s.push_str("abcdefghij");
    }
    s
}

// ======================================================================= at the shaper

/// The right edge of each line, its trailing white space left out (a space may hang past a line's
/// end, as it always has), in the layout's coordinates.
fn line_right_edges(layout: &Layout<Brush>) -> Vec<f32> {
    layout
        .lines()
        .map(|line| {
            let m = line.metrics();
            m.offset + m.advance - m.trailing_whitespace
        })
        .collect()
}

fn line_ranges(layout: &Layout<Brush>) -> Vec<std::ops::Range<usize>> {
    layout.lines().map(|l| l.text_range()).collect()
}

/// Each line's glyphs, as (id, x) in the layout's coordinates.
fn line_glyphs(layout: &Layout<Brush>) -> Vec<Vec<(u32, i32)>> {
    layout
        .lines()
        .map(|line| {
            let mut v = Vec::new();
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(gr) = item {
                    let mut x = gr.offset();
                    for g in gr.glyphs() {
                        v.push((g.id as u32, ((x + g.x) * 64.0).round() as i32));
                        x += g.advance;
                    }
                }
            }
            v
        })
        .collect()
}

/// The layout parley gives when it breaks lines at `max_width`: the shaper's way through v2.0.246.
fn parley_layout(text: &str, max_width: f32, font_px: f32) -> Layout<Brush> {
    let mut font_cx = FontContext::new();
    let mut layout_cx: LayoutContext<Brush> = LayoutContext::new();
    let mut b = layout_cx.ranged_builder(&mut font_cx, text, 1.0, true);
    b.push_default(StyleProperty::FontSize(font_px));
    let mut layout = b.build(text);
    layout.break_all_lines(Some(max_width));
    layout
}

/// The byte ranges of the words of `text` wider, alone, than `max_width` at `font_px`.
fn too_wide_words(text: &str, max_width: f32, font_px: f32) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut start = None;
    let mut push = |s: usize, e: usize| {
        let w = parley_layout(&text[s..e], 1.0e9, font_px).width();
        if w > max_width {
            out.push(s..e);
        }
    };
    for (i, c) in text.char_indices() {
        if c.is_whitespace() {
            if let Some(s) = start.take() {
                push(s, i);
            }
        } else if start.is_none() {
            start = Some(i);
        }
    }
    if let Some(s) = start {
        push(s, text.len());
    }
    out
}

/// Every line within `max_width`; every character in a line, in order; every line's end after white
/// space or inside a word wider alone than `max_width`.
fn assert_broken_only_where_needed(text: &str, max_width: f32, font_px: f32) {
    let mut shaper = TextShaper::new();
    let layout = shaper.shape(text, max_width, font_px);
    for (i, right) in line_right_edges(&layout).iter().enumerate() {
        assert!(
            *right <= max_width + 0.5,
            "ch. 12: a word wider than its line is broken: line {i} ends at {right:.1}, past the width {max_width} (« {text:.60}… »)"
        );
    }
    assert!(
        layout.width() <= max_width + 0.5,
        "ch. 12: the layout's width {:.1} is within the width {max_width} it was given",
        layout.width()
    );
    let ranges = line_ranges(&layout);
    assert!(!ranges.is_empty(), "the text is laid out in lines");
    assert_eq!(ranges[0].start, 0, "the first line starts at the text's start");
    for w in ranges.windows(2) {
        assert_eq!(w[0].end, w[1].start, "ch. 12: every character is in a line, in order: {ranges:?}");
    }
    assert_eq!(ranges.last().unwrap().end, text.len(), "ch. 12: the last line ends at the text's end");
    let wide = too_wide_words(text, max_width, font_px);
    for r in &ranges[..ranges.len() - 1] {
        let at = r.end;
        let after_space = text[..at].chars().next_back().is_some_and(char::is_whitespace);
        let inside_wide = wide.iter().any(|w| w.start < at && at < w.end);
        assert!(
            after_space || inside_wide,
            "ch. 12: a line ends at byte {at}, neither between words nor inside a word wider than its line ({wide:?}): « {} | {} »",
            &text[at.saturating_sub(20)..at],
            &text[at..(at + 20).min(text.len())]
        );
    }
}

#[test]
fn ch12_the_shaper_breaks_a_word_wider_than_its_line_and_keeps_every_line_within_it() {
    let word = long_word(400);
    assert_broken_only_where_needed(&word, 240.0, 13.0);
    assert_broken_only_where_needed(&format!("Write to {word} before Friday, please."), 240.0, 13.0);
    assert_broken_only_where_needed(&format!("{word} {word}"), 300.0, 16.0);
    // A name written with no space, wider than a narrow line.
    assert_broken_only_where_needed("Bartholomew-Alexandrovich-Montgomery-Featherstonehaugh", 120.0, 13.0);
}

#[test]
fn ch12_a_line_that_fits_is_laid_out_as_before() {
    let texts = [
        "Up and Down move in the list, Enter opens or presses, Backspace goes back, Tab moves to the buttons and the links, Space chooses, Esc closes.",
        "Shall we have lunch on Friday? The usual place, at noon, if that suits you.",
        "Short",
        "Two\nlines with a break, and words that all fit in the width given to them.",
    ];
    for (text, width) in texts.iter().flat_map(|t| [(t, 120.0f32), (t, 260.0), (t, 900.0)]) {
        assert!(too_wide_words(text, width, 13.0).is_empty(), "setup: every word of « {text} » fits in {width}");
        let mut shaper = TextShaper::new();
        let ours = shaper.shape(text, width, 13.0);
        let theirs = parley_layout(text, width, 13.0);
        assert_eq!(line_ranges(&ours), line_ranges(&theirs), "ch. 12: nothing else moves: « {text} » at {width} breaks as before");
        assert_eq!(line_glyphs(&ours), line_glyphs(&theirs), "ch. 12: nothing else moves: « {text} » at {width} places its glyphs as before");
    }
}

#[test]
fn ch12_the_lines_before_a_long_word_are_laid_out_as_before() {
    let text = format!(
        "Thank you for the minutes of the meeting, they are clear and complete. The next one is on Friday. {}",
        long_word(500)
    );
    let width = 260.0;
    let mut shaper = TextShaper::new();
    let ours = shaper.shape(&text, width, 13.0);
    let theirs = parley_layout(&text, width, 13.0);
    let start = text.find("https://").unwrap();
    let before: Vec<_> = line_ranges(&theirs).into_iter().take_while(|r| r.end <= start).collect();
    assert!(!before.is_empty(), "setup: some lines end before the long word");
    let ours_before: Vec<_> = line_ranges(&ours).into_iter().take(before.len()).collect();
    assert_eq!(ours_before, before, "ch. 12: the lines before the long word are the same lines as before");
    assert_eq!(
        line_glyphs(&ours)[..before.len()],
        line_glyphs(&theirs)[..before.len()],
        "ch. 12: and their glyphs are where they were"
    );
}

// ======================================================================= through a window

struct Shell {
    u: Unlocked,
}

impl Drop for Shell {
    fn drop(&mut self) {
        super::first_run_tests::shut_runtime(&mut self.u.app);
    }
}

fn shell(tag: &str) -> Shell {
    let mut u = unlocked(tag);
    u.app.test_view = Some((W, H));
    frames(&mut u.app, 2);
    u.app.notice = None;
    u.app.delete_notice = None;
    u.app.windows.clear();
    frames(&mut u.app, 1);
    Shell { u }
}

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

/// The texts the next frame draws (the record of drawn text).
fn frame_drawn(app: &mut App) -> Vec<DrawnText> {
    let _ = take_drawn();
    app.build_scene(W, H);
    take_drawn()
}

fn open_mail_inbox(app: &mut App, entries: Vec<Entry>) {
    app.mail_switch = true;
    let bounds = app.next_bounds(WindowKind::Inbox);
    app.windows.push(Window { content: WindowContent::Inbox(Inbox::for_mail(MailInbox::new(entries, 1))), bounds });
    frames(app, 3);
}

fn mail_inbox(app: &mut App) -> &mut MailInbox {
    match app.windows.last_mut().map(|w| &mut w.content) {
        Some(WindowContent::Inbox(ib)) => ib.mail.as_mut().expect("the mail inbox"),
        _ => panic!("the mail inbox is the window on top"),
    }
}

fn entry(name: &str, address: &str) -> Entry {
    Entry { key: EntryKey::Contact(address.into()), name: name.into() }
}

#[test]
fn ch12_a_word_wider_than_the_chat_is_broken_within_its_right_edge() {
    let mut s = shell("check2-long-word-chat");
    s.u.app.focus_or_toggle(WindowKind::Chat);
    frames(&mut s.u.app, 2);
    let word = long_word(600);
    let text = format!("The page is at {word} and nowhere else.");
    let wi = s.u.app.windows.iter().position(|w| matches!(w.content, WindowContent::Chat(_))).expect("setup: the chat is open");
    if let WindowContent::Chat(chat) = &mut s.u.app.windows[wi].content {
        chat.msgs.push(ChatMsg { role: ChatRole::Assistant, text: text.clone() });
    }
    frames(&mut s.u.app, 2);
    let bounds = s.u.app.windows[wi].bounds;
    let drawn = frame_drawn(&mut s.u.app);
    let here: Vec<&DrawnText> = drawn.iter().filter(|d| d.text.contains(&word[..60])).collect();
    assert!(!here.is_empty(), "setup: the chat draws the message holding the long word");
    for d in here {
        assert!(
            d.rect.x1 <= bounds.x1 + 0.5,
            "ch. 12: in the chat, the long word is broken within the window's right edge {:.1}: drawn to {:.1} ({} line(s))",
            bounds.x1,
            d.rect.x1,
            d.lines
        );
    }
}

#[test]
fn ch12_a_word_wider_than_the_inbox_is_broken_within_its_right_edge() {
    let mut s = shell("check2-long-word-inbox");
    let name = long_word(500);
    open_mail_inbox(&mut s.u.app, vec![entry("Alice Martin", "alice@example.org"), entry(&name, "long@example.org")]);
    let bounds = s.u.app.windows.last().unwrap().bounds;
    let drawn = frame_drawn(&mut s.u.app);
    let here: Vec<&DrawnText> = drawn.iter().filter(|d| d.text.contains(&name[..60])).collect();
    assert!(!here.is_empty(), "setup: the inbox draws the entry with the long name");
    for d in here {
        assert!(
            d.rect.x1 <= bounds.x1 + 0.5,
            "ch. 12: in the inbox, the long name is broken within the window's right edge {:.1}: drawn to {:.1}",
            bounds.x1,
            d.rect.x1
        );
    }
}

// ======================================================================= « Inbox » kept in the header

fn inside(r: &Rect, outer: &Rect) -> bool {
    r.x0 >= outer.x0 - 0.5 && r.y0 >= outer.y0 - 0.5 && r.x1 <= outer.x1 + 0.5 && r.y1 <= outer.y1 + 0.5
}

fn assert_inbox_in_header_and_dialog_named_in_body(app: &mut App, dialog_name: &str) {
    let bounds = app.windows.last().unwrap().bounds;
    let (header, _close, body) = window_chrome(bounds);
    let drawn = frame_drawn(app);
    let titles: Vec<Rect> = crate::a11y_bounds::drawn(INBOX).into_iter().filter(|r| inside(r, &header)).collect();
    assert_eq!(
        titles.len(),
        1,
        "ch. 12: « {INBOX} » stays in the inbox's header bar {header:?} while « {dialog_name} » is shown (drawn at {:?})",
        crate::a11y_bounds::drawn(INBOX)
    );
    let name: Vec<&DrawnText> = drawn.iter().filter(|d| d.text == dialog_name && d.rect.y0 >= header.y1 - 0.5).collect();
    assert_eq!(name.len(), 1, "ch. 12: the dialog's name « {dialog_name} » is drawn once, below the header bar");
    let name = name[0];
    assert!(inside(&name.rect, &body), "ch. 12: the dialog's name is drawn in the body {body:?}: {:?}", name.rect);
    let cancel: Vec<&DrawnText> = drawn.iter().filter(|d| d.text == CANCEL && inside(&d.rect, &bounds)).collect();
    assert_eq!(cancel.len(), 1, "setup: the dialog's « {CANCEL} » is drawn once");
    assert_eq!(name.lines, 1, "setup: the dialog's name is one line");
    assert_eq!(cancel[0].lines, 1, "setup: « {CANCEL} » is one line");
    assert!(
        name.rect.height() > cancel[0].rect.height() + 0.5,
        "ch. 12: the dialog's name is larger: {:.1} high, « {CANCEL} » {:.1}",
        name.rect.height(),
        cancel[0].rect.height()
    );
    for d in drawn.iter().filter(|d| inside(&d.rect, &body) && d.text != dialog_name && !d.text.trim().is_empty()) {
        assert!(d.rect.y0 >= name.rect.y0 - 0.5, "ch. 12: the dialog's name is its first line; « {} » is drawn above it ({:?} vs {:?})", d.text, d.rect, name.rect);
    }
}

#[test]
fn ch12_inbox_stays_in_the_header_while_make_a_document_is_shown() {
    let mut s = shell("check2-header-make");
    open_mail_inbox(&mut s.u.app, vec![entry("Alice Martin", "alice@example.org")]);
    let threads = vec![("thread:a".to_string(), "Projects".to_string()), ("thread:b".to_string(), "Garden".to_string())];
    mail_inbox(&mut s.u.app).open_dialog(Dialog::new(DialogKind::Make, vec!["The message's text".into()], threads));
    frames(&mut s.u.app, 2);
    assert!(mail_inbox(&mut s.u.app).dialog_open(), "setup: the dialog is open");
    assert_inbox_in_header_and_dialog_named_in_body(&mut s.u.app, MAKE_DIALOG);
}

#[test]
fn ch12_inbox_stays_in_the_header_while_file_into_a_thread_is_shown() {
    let mut s = shell("check2-header-file");
    open_mail_inbox(&mut s.u.app, vec![entry("Alice Martin", "alice@example.org")]);
    let threads = vec![("thread:a".to_string(), "Projects".to_string()), ("thread:b".to_string(), "Garden".to_string())];
    mail_inbox(&mut s.u.app).open_dialog(Dialog::new(DialogKind::FileMessage, Vec::new(), threads));
    frames(&mut s.u.app, 2);
    assert!(mail_inbox(&mut s.u.app).dialog_open(), "setup: the dialog is open");
    assert_inbox_in_header_and_dialog_named_in_body(&mut s.u.app, FILE_DIALOG);
}
