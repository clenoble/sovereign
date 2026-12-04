//! **The inbox's scrollbar** (spec ch. 13, C-COMMS, CM27 at v2.0.247): « **the wheel** scrolls the
//! rest; **a scrollbar** is drawn when it does not fit, and dragging it scrolls »; and its tests: « a
//! list and an opened message longer than the window: the wheel, the scrollbar, […] reach their last
//! line ». Decision made by Claude Fable 5.2 (2026-12-02), based on principles set by the project owner
//! (2026-11-14).
//!
//! A child module of `c_comms_check2_tests.rs`: its fixture (her long mail fetched from the recording
//! server), its readings of the view and of what is drawn, and its launches.
//!
//! **The seams** (new: the code supplies them; nothing else is assumed of it):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `MailInbox::scrollbar` | `pub(crate) fn scrollbar(&self) -> Option<vello::kurbo::Rect>` | the scrollbar's thumb as the last frame drew it, in the scene's coordinates; `None` when the last frame drew none |
//! | `App::pointer_pressed`, `App::pointer_released` | `pub(crate) fn pointer_pressed(&mut self, x: f64, y: f64)`, `pub(crate) fn pointer_released(&mut self, x: f64, y: f64)` | the left button pressed, or released, with the pointer at `(x, y)`: what the window's event handler does for `WindowEvent::MouseInput` of the left button (it calls them, with `App::cursor`); with `App::pointer_moved` (exists) between them, a drag |
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « Drawn when it does not fit »: with the list or the long message longer than the view, a thumb
//!   is drawn, in the right half of the window and within its body's height, narrower than the body
//!   is high; with a contact's view that fits (its keys line drawn whole at its opening), none.
//! - « Dragging it scrolls »: a press at the thumb's centre, the pointer moved to below the body's
//!   bottom in steps, a release: the view's end is shown (the keys line, the last line, drawn whole);
//!   « Fetch mail » held where it was; dragged back to above the body's top, the first line again. What the press and the release do elsewhere in the shell is not read.
//! - The thumb's rectangle is what the shell says it drew; a thumb said and not drawn is not seen
//!   here (no record of the scene says which shape is the thumb).
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use super::*;

fn scroll_module() -> &'static str {
    module_path!()
}

fn thumb(app: &mut App) -> Option<Rect> {
    frames(app, 1);
    app.windows
        .iter()
        .find_map(|w| match &w.content {
            WindowContent::Inbox(ib) => ib.mail.as_ref(),
            _ => None,
        })
        .expect("the mail inbox")
        .scrollbar()
}

/// A drag of the thumb from its centre to `to_y`, in steps.
fn drag_thumb(app: &mut App, to_y: f64) {
    let t = thumb(app).expect("a thumb to drag");
    let (x, y) = ((t.x0 + t.x1) * 0.5, (t.y0 + t.y1) * 0.5);
    app.cursor = (x, y);
    app.pointer_pressed(x, y);
    frames(app, 1);
    let steps = 12;
    for k in 1..=steps {
        let yy = y + (to_y - y) * k as f64 / steps as f64;
        app.pointer_moved(x, yy);
        frames(app, 1);
    }
    app.pointer_released(x, to_y);
    frames(app, 2);
}

fn assert_thumb_drawn(app: &mut App, what: &str) -> Rect {
    let bounds = inbox_bounds(app);
    let body = window_chrome(bounds).2;
    let t = thumb(app).unwrap_or_else(|| panic!("CM27: a scrollbar is drawn when {what} does not fit"));
    assert!(t.x0 >= (bounds.x0 + bounds.x1) * 0.5 && t.x1 <= bounds.x1 + 0.5, "CM27: the scrollbar of {what} is in the window's right half: {t:?}, window {bounds:?}");
    assert!(t.y0 >= body.y0 - 0.5 && t.y1 <= body.y1 + 0.5 && t.height() < body.height(), "CM27: the scrollbar's thumb of {what} lies within the body's height: {t:?}, body {body:?}");
    t
}

macro_rules! scroll_launched {
    ($($name:ident),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                let p = profile();
                launch(scroll_module(), stringify!($name), p.path());
            }
        )*

        #[test]
        #[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
        fn child_entry() {
            let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
            match scenario.as_str() {
                $(stringify!($name) => scroll_scenarios::$name(),)*
                other => panic!("unknown scenario {other}"),
            }
        }
    };
}

scroll_launched!(
    cm27_a_scrollbar_is_drawn_when_the_list_does_not_fit_and_dragging_it_reaches_both_ends,
    cm27_no_scrollbar_is_drawn_when_a_view_fits,
    cm27_dragging_the_long_messages_scrollbar_reaches_its_last_line,
);

mod scroll_scenarios {
    use super::*;

    fn list(tag: &str) -> Fixture {
        let mut f = with_long_mail(tag, 0);
        open_inbox(&mut f.app);
        frames(&mut f.app, 3);
        f
    }

    pub(super) fn cm27_a_scrollbar_is_drawn_when_the_list_does_not_fit_and_dragging_it_reaches_both_ends() {
        let mut f = list("check2-scrollbar-list");
        let app = &mut f.app;
        assert!(!keys_line_whole(app), "setup: the list is longer than the view");
        assert_thumb_drawn(app, "the list");
        let top = held_rects(app, None);
        let body = window_chrome(inbox_bounds(app)).2;
        drag_thumb(app, body.y1 + 200.0);
        assert!(keys_line_whole(app), "CM27: dragging the scrollbar to the bottom reaches the list's last line, the keys line");
        assert_held_where_it_was(&top, &held_rects(app, None), "the scrollbar dragged to the bottom");
        assert_nothing_outside(app, None, "the scrollbar dragged to the bottom");
        assert_thumb_drawn(app, "the list, at its end");
        drag_thumb(app, body.y0 - 200.0);
        let t = T::of(app);
        let first = flat(&t.spoken(*t.items().first().unwrap()));
        assert!(drawn_whole_holding(app, &first), "CM27: dragging the scrollbar to the top brings back the first entry « {first} »");
        done(f.app);
    }

    pub(super) fn cm27_no_scrollbar_is_drawn_when_a_view_fits() {
        let mut f = list("check2-scrollbar-fits");
        let app = &mut f.app;
        open_entry(app, &contact_name(0));
        assert!(keys_line_whole(app), "setup: a contact's view with one message fits in the window");
        assert!(thumb(app).is_none(), "CM27: no scrollbar is drawn when the view fits: {:?}", thumb(app));
        done(f.app);
    }

    pub(super) fn cm27_dragging_the_long_messages_scrollbar_reaches_its_last_line() {
        let mut f = list("check2-scrollbar-long");
        let app = &mut f.app;
        open_message(app, LONG_READER, S_LONG);
        assert_thumb_drawn(app, "the long message");
        let top = held_rects(app, None);
        let body = window_chrome(inbox_bounds(app)).2;
        drag_thumb(app, body.y1 + 200.0);
        assert!(keys_line_whole(app), "CM27: dragging the scrollbar to the bottom reaches the long message's last line, the keys line");
        assert_held_where_it_was(&top, &held_rects(app, None), "the long message's scrollbar dragged to the bottom");
        drag_thumb(app, body.y0 - 200.0);
        assert!(drawn_whole_holding(app, LONG_FIRST), "CM27: dragging it to the top brings back the message's first line");
        done(f.app);
    }
}
