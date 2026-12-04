//! **The Alerts window acts where it draws** (spec ch. 05, *Rows: signed Lamport last-writer-wins*,
//! and the alerts on changes from her devices; ch. 12, C-SAY SY4; read at v2.0.219).
//!
//! Ch. 05: « A change refused for its counter is said to her, once per device and per session, among
//! the alerts on changes from her devices, with nothing applied […]. » The alerts on changes from her
//! devices are a list she acts on, row by row: « Open the document », « Open the previous version »,
//! « Dismiss » (dismissing changes nothing in the document; it removes the alert, with no undo). A
//! refused change's sentence is drawn above the alerts' rows, so the rows move down when one is
//! said. C-SAY SY4: « Every node the shell draws carries its bounds: the rectangle where it is
//! drawn ». What she sees is where she acts.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « Where it is drawn »: the rectangles the frame records for each text it draws, the record the
//!   tree's bounds are taken from (SY4). An alert's row is found by its notice (« A change from … to
//!   “…” looks suspicious »), drawn at its top; a button drawn below a notice and above the next one
//!   is that row's.
//! - « A click on a drawn button acts on the alert drawn there »: a click at the middle of a drawn
//!   « Dismiss » dismisses that row's alert and no other; at the middle of a drawn « Open the
//!   document », it opens that row's document and no other; a click on a row's drawn notice chooses
//!   that row for the keyboard.
//! - « A click on a refused change's sentence acts on no alert »: anywhere on the drawn sentences, a
//!   click dismisses no alert and opens no document.
//! - « Scrolling resolves against the drawn rows »: the list scrolled as far as the wheel takes it
//!   draws its last alert whole, its buttons inside the window's body, and a click on them acts on it.
//! - The refused changes are three devices' (three sentences, each two lines or more in a window 640
//!   wide), so that they move the rows by more than a row's buttons are high.
//!
//! **Not held here, and why:** the tree's action on an alert's buttons. The tree holds each alert as
//! a label and the window's keys line (« Enter or O opens the document, V opens the previous version,
//! D dismisses »); no node of the tree is an alert's button, so there is no action of the tree to
//! hold against the drawing. Whether the alerts' buttons should be in the tree is a question for the
//! contract's owner, raised with these tests.
//!
//! **The seam** (the code supplies it; nothing else is assumed of it):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `a11y_bounds::drawn` | `#[cfg(test)] pub(crate) fn drawn(text: &str) -> Vec<vello::kurbo::Rect>` | the rectangles, in the scene's coordinates, where the last frame (`App::build_scene`) drew `text`, in the order drawn; texts compared with their white space flattened, as SY4's record keeps them. The same record SY4's bounds are taken from |
//! | `App::change_refused`, `App::refresh_alerts`, `App::handle_click`, `App::wheel_turned`, `App::focus_or_toggle` | as they are | |
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use std::sync::Arc;

use sovereign_ai::docs_host::new_user_document;
use sovereign_docs::{DocumentService, IncomingAlert};
use vello::kurbo::Rect;

use super::device_names_tests::{unlocked, Unlocked};
use super::first_run_tests::{shut_runtime, H, W};
use super::{App, WindowContent, WindowKind};

/// Three devices whose changes were refused: the names as the sentences say them (none is paired
/// here, so each is named as given).
const REFUSED_FROM: [&str; 3] = ["Her laptop in the study", "Her phone with the blue case", "Her tablet in the kitchen"];
const FINDING: &str = "injected instructions in the new content";
const FROM_DEVICE: &str = "peer-phone-c8";
const DISMISS: &str = "Dismiss";
const OPEN: &str = "Open the document";

/// The window's place: 640 wide, 540 high.
const WINDOW: Rect = Rect::new(80.0, 60.0, 720.0, 600.0);

fn refused(device: &str) -> String {
    format!("A change from {device} was refused: it was numbered far beyond anything your devices have made. Nothing was applied.")
}

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

struct Fixture {
    u: Unlocked,
    /// Each alert's document id, by its title.
    alerts: Vec<(String, String)>,
}

impl Fixture {
    fn docs(&self) -> Arc<DocumentService> {
        self.u.app.docs.clone().expect("the workspace is unlocked")
    }

    fn has_alert(&self, id: &str) -> bool {
        let docs = self.docs();
        self.u.app.rt.block_on(docs.has_alert(id)).expect("the alert reads")
    }

    fn panel(&self) -> &crate::panels::AlertsPanel {
        self.u
            .app
            .windows
            .iter()
            .find_map(|w| match &w.content {
                WindowContent::Alerts(ap) => Some(ap),
                _ => None,
            })
            .expect("the Alerts window is open")
    }

    fn window_bounds(&self) -> Rect {
        self.u.app.windows.iter().find(|w| matches!(w.content, WindowContent::Alerts(_))).expect("the Alerts window is open").bounds
    }

    fn body(&self) -> Rect {
        crate::panels::window_chrome(self.window_bounds()).2
    }

    /// The document windows open, by document id.
    fn open_docs(&self) -> Vec<String> {
        self.u
            .app
            .windows
            .iter()
            .filter_map(|w| match &w.content {
                WindowContent::Doc(d) => Some(d.doc_id.clone()),
                _ => None,
            })
            .collect()
    }

    fn click(&mut self, x: f64, y: f64) {
        self.u.app.cursor = (x, y);
        self.u.app.handle_click(x, y);
        frames(&mut self.u.app, 2);
    }

    fn done(mut self) {
        shut_runtime(&mut self.u.app);
        std::mem::forget(self);
    }
}

/// An unlocked shell with `n` alerts on documents of its store, three refused changes said, and the
/// Alerts window open at `WINDOW`.
fn fixture(tag: &str, n: usize) -> Fixture {
    let mut u = unlocked(tag);
    u.app.test_view = Some((W, H));
    let docs = u.app.docs.clone().expect("the workspace is unlocked");
    let mut alerts = Vec::new();
    for i in 0..n {
        let title = format!("Watched note {i}");
        let id = u.app.rt.block_on(docs.create(new_user_document(&title, &u.thread, "text"))).expect("a document").id;
        u.app
            .rt
            .block_on(docs.raise_alert(IncomingAlert {
                id: id.clone(),
                device: FROM_DEVICE.into(),
                finding: FINDING.into(),
                previous_version: None,
            }))
            .expect("the alert is raised");
        alerts.push((title, id));
    }
    u.app.load_workspace_now();
    u.app.refresh_alerts();
    frames(&mut u.app, 2);
    for d in REFUSED_FROM {
        u.app.change_refused(d);
    }
    u.app.focus_or_toggle(WindowKind::Alerts);
    frames(&mut u.app, 2);
    let wi = u.app.windows.iter().position(|w| matches!(w.content, WindowContent::Alerts(_))).expect("setup: the Alerts window is open");
    u.app.windows[wi].bounds = WINDOW;
    frames(&mut u.app, 3);
    let f = Fixture { u, alerts };
    assert_eq!(f.panel().rows.len(), n, "setup: every alert is listed");
    f
}

/// Where the last frame drew `text`.
fn drawn(text: &str) -> Vec<Rect> {
    crate::a11y_bounds::drawn(text)
}

/// One alert's row as drawn: its document, its notice's rectangle, and its buttons' rectangles by
/// label.
#[derive(Debug)]
struct DrawnRow {
    doc_id: String,
    notice: Rect,
    buttons: Vec<(&'static str, Rect)>,
}

impl DrawnRow {
    fn button(&self, label: &str) -> Option<Rect> {
        self.buttons.iter().find(|(l, _)| *l == label).map(|(_, r)| *r)
    }
}

/// The rows the last frame drew, top to bottom: each alert whose notice was drawn, with the buttons
/// drawn below its notice and above the next one.
fn drawn_rows(f: &Fixture) -> Vec<DrawnRow> {
    let mut rows: Vec<DrawnRow> = f
        .panel()
        .rows
        .iter()
        .filter_map(|r| drawn(&r.notice()).first().map(|n| DrawnRow { doc_id: r.doc_id.clone(), notice: *n, buttons: Vec::new() }))
        .collect();
    rows.sort_by(|a, b| a.notice.y0.total_cmp(&b.notice.y0));
    for label in [OPEN, DISMISS] {
        for b in drawn(label) {
            if let Some(row) = rows.iter_mut().rev().find(|r| r.notice.y0 <= b.y0) {
                row.buttons.push((label, b));
            }
        }
    }
    rows
}

fn middle(r: Rect) -> (f64, f64) {
    ((r.x0 + r.x1) * 0.5, (r.y0 + r.y1) * 0.5)
}

/// Setup: the refused changes' sentences are drawn, above the first row, and take more height than
/// a row's buttons do.
fn sentences_drawn_above_the_rows(f: &Fixture) -> Vec<Rect> {
    let rects: Vec<Rect> = REFUSED_FROM.iter().flat_map(|d| drawn(&refused(d))).collect();
    assert_eq!(rects.len(), REFUSED_FROM.len(), "setup: each refused change's sentence is drawn once in the Alerts window");
    let rows = drawn_rows(f);
    let first = rows.first().expect("setup: at least one alert's row is drawn");
    let top = rects.iter().map(|r| r.y0).fold(f64::INFINITY, f64::min);
    let bottom = rects.iter().map(|r| r.y1).fold(f64::NEG_INFINITY, f64::max);
    assert!(bottom <= first.notice.y0, "setup: the sentences are drawn above the alerts' rows ({rects:?}, first row {first:?})");
    assert!(bottom - top >= 60.0, "setup: the sentences move the rows by more than a row's buttons are high ({top}..{bottom})");
    rects
}

/// Ch. 05, SY4: a click on a drawn « Dismiss » dismisses the alert drawn there, and no other.
#[test]
fn alerts_a_click_on_a_drawn_dismiss_dismisses_the_alert_drawn_there_and_no_other() {
    let mut f = fixture("alerts-drawn-dismiss", 4);
    sentences_drawn_above_the_rows(&f);
    for round in 0..2 {
        let rows = drawn_rows(&f);
        let row = rows.first().expect("an alert's row is drawn");
        let b = row.button(DISMISS).unwrap_or_else(|| panic!("setup: the first row's « Dismiss » is drawn: {rows:#?}"));
        let target = row.doc_id.clone();
        let open_before: Vec<String> = f.alerts.iter().map(|(_, id)| id.clone()).filter(|id| f.has_alert(id)).collect();
        let (x, y) = middle(b);
        f.click(x, y);
        assert!(!f.has_alert(&target), "round {round}: a click on the drawn « Dismiss » of {target} dismisses that alert (the rows drawn: {rows:#?})");
        for id in open_before.iter().filter(|id| **id != target) {
            assert!(f.has_alert(id), "round {round}: the click dismissed {id}, drawn elsewhere: a click acts on the alert drawn there only");
        }
    }
    f.done();
}

/// Ch. 05, SY4: a click on a drawn « Open the document » opens that row's document, and no other.
#[test]
fn alerts_a_click_on_a_drawn_open_the_document_opens_the_document_drawn_there() {
    let mut f = fixture("alerts-drawn-open", 4);
    sentences_drawn_above_the_rows(&f);
    let rows = drawn_rows(&f);
    let row = rows.get(1).unwrap_or_else(|| panic!("setup: a second alert's row is drawn: {rows:#?}"));
    let b = row.button(OPEN).unwrap_or_else(|| panic!("setup: the second row's « Open the document » is drawn: {rows:#?}"));
    let target = row.doc_id.clone();
    assert!(f.open_docs().is_empty(), "setup: no document window is open");
    let (x, y) = middle(b);
    f.click(x, y);
    assert_eq!(f.open_docs(), vec![target.clone()], "a click on the drawn « Open the document » of {target} opens that document, and no other");
    for (_, id) in &f.alerts {
        assert!(f.has_alert(id), "opening a document dismisses no alert ({id})");
    }
    f.done();
}

/// Ch. 05, SY4: a click on a drawn alert's notice chooses that alert for the keyboard.
#[test]
fn alerts_a_click_on_a_drawn_alert_chooses_that_alert() {
    let mut f = fixture("alerts-drawn-choose", 4);
    sentences_drawn_above_the_rows(&f);
    for k in [2usize, 0, 1] {
        let rows = drawn_rows(&f);
        let row = rows.get(k).unwrap_or_else(|| panic!("setup: alert row {k} is drawn: {rows:#?}"));
        let target = row.doc_id.clone();
        let (x, y) = middle(row.notice);
        f.click(x, y);
        let chosen = f.panel().selected_row().map(|r| r.doc_id.clone());
        assert_eq!(chosen.as_deref(), Some(target.as_str()), "a click on the notice drawn for {target} chooses that alert");
        for (_, id) in &f.alerts {
            assert!(f.has_alert(id), "choosing an alert dismisses none ({id})");
        }
        assert!(f.open_docs().is_empty(), "choosing an alert opens no document");
    }
    f.done();
}

/// Ch. 05: a click anywhere on a refused change's drawn sentence acts on no alert.
#[test]
fn alerts_a_click_on_a_refused_change_s_sentence_acts_on_no_alert() {
    let mut f = fixture("alerts-drawn-refused", 4);
    let rects = sentences_drawn_above_the_rows(&f);
    let body = f.body();
    for r in rects {
        let (x0, x1) = (r.x0.max(body.x0) + 1.0, r.x1.min(body.x1) - 1.0);
        let mut y = r.y0 + 1.0;
        while y < r.y1 {
            for i in 0..=8 {
                let x = x0 + (x1 - x0) * i as f64 / 8.0;
                f.click(x, y);
                for (_, id) in &f.alerts {
                    assert!(f.has_alert(id), "a click at ({x:.0}, {y:.0}), on a refused change's sentence ({r:?}), dismissed the alert on {id}");
                }
                assert!(f.open_docs().is_empty(), "a click at ({x:.0}, {y:.0}), on a refused change's sentence ({r:?}), opened {:?}", f.open_docs());
                assert!(
                    f.u.app.windows.iter().any(|w| matches!(w.content, WindowContent::Alerts(_))),
                    "a click on a refused change's sentence leaves the Alerts window open"
                );
            }
            y += 3.0;
        }
    }
    f.done();
}

/// Ch. 05: the list scrolled as far as the wheel takes it draws its last alert whole, inside the
/// window, and a click on its drawn « Dismiss » dismisses it.
#[test]
fn alerts_scrolled_to_their_end_draw_the_last_alert_whole_and_act_on_it() {
    let mut f = fixture("alerts-drawn-scroll", 8);
    sentences_drawn_above_the_rows(&f);
    let body = f.body();
    let last = f.panel().rows.last().expect("alerts listed").doc_id.clone();
    let before = drawn_rows(&f);
    assert!(
        before.iter().all(|r| r.doc_id != last) || before.iter().any(|r| r.doc_id == last && r.button(DISMISS).is_none_or(|b| b.y1 > body.y1)),
        "setup: before scrolling, the last alert is not drawn whole: the list is longer than the window ({before:#?})"
    );
    // The wheel, over the list, turned far down.
    let (x, y) = ((body.x0 + body.x1) * 0.5, body.y1 - 20.0);
    f.u.app.cursor = (x, y);
    for _ in 0..10 {
        f.u.app.wheel_turned(0.0, -10.0);
        frames(&mut f.u.app, 1);
    }
    frames(&mut f.u.app, 2);
    let rows = drawn_rows(&f);
    let row = rows
        .iter()
        .find(|r| r.doc_id == last)
        .unwrap_or_else(|| panic!("scrolled to its end, the list draws its last alert ({last}): {rows:#?}"));
    let b = row.button(DISMISS).unwrap_or_else(|| panic!("scrolled to its end, the last alert's « Dismiss » is drawn: {row:#?}"));
    assert!(
        b.y1 <= body.y1 && row.notice.y0 >= body.y0,
        "scrolled to its end, the last alert is drawn whole inside the window's body ({body:?}): notice {:?}, « Dismiss » {b:?}",
        row.notice
    );
    let (x, y) = middle(b);
    f.click(x, y);
    assert!(!f.has_alert(&last), "a click on the last alert's drawn « Dismiss », scrolled to the end, dismisses it");
    let left = f.alerts.iter().filter(|(_, id)| f.has_alert(id)).count();
    assert_eq!(left, 7, "one click, one alert dismissed");
    f.done();
}
