//! **Phone numbers as they are written — contract C-PHONE, the desktop shell's part** (spec ch. 09, *Phone numbers
//! as they are written*, written at v2.0.284, read again at v2.0.285): PH5 and PH6's « question before a send »
//! (ch. 13, C-SEND SN6). The regex stage, the documents, the mail ingest, the sweep and the mask are held in
//! `sovereign-ai` (`tests/c_phone_written_forms.rs`, `tests/c_phone_candidates.rs`, `tests/c_phone_release_check.rs`);
//! the redactor skill in `sovereign-skills` (`tests/c_phone_redactor.rs`).
//!
//! - **PH5** (v2.0.285): « Its tables are built once, off the window's frame, and never skipped. The library builds
//!   its tables once, warmed on a thread of their own when the workspace opens. A detection asked before they are
//!   ready waits for them: it never skips the library, since the question before a send rests on it, and a number
//!   missed for having come early is worse than a frame late. » PH8: « the tables built on a thread other than the
//!   window's, once; a detection asked before then finds the Swiss number all the same ». (At v2.0.284 PH5 said the
//!   first detection on a frame « does not wait »; v2.0.285 settled what such a frame does: it waits, and finds.)
//! - **PH6:** « The same detection serves every place the regex stage serves: […] and the question before a send
//!   (ch. 13, SN6). » PH8: « a Swiss number in […] a message before « Send » […] found ».
//!
//! **Each test is one launch of this binary in a child process, on a temporary profile of its own**
//! (`SOVEREIGN_DATA_DIR`), as the first run's tests are (`first_run_tests.rs`): the library's tables are built once
//! per process, so only a fresh process has a first use to observe. A session is opened as she opens it: the setup
//! wizard, then, in a second launch on the same profile, a login.
//!
//! **The seams** (the code gives them; nothing else is assumed of them):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `App::phone_tables_built_on` | `pub(crate) fn phone_tables_built_on() -> Option<std::thread::ThreadId>` (an associated function; may be `#[cfg(test)]`) | the thread on which this process first used the phone library, the use that builds its tables; `None` while it has not been used. Recorded by the code that calls the library, for every call, wherever it is made |
//! | `App::personal_items_of_a_send` | `pub(crate) fn personal_items_of_a_send(&self, subject: &str, body: &str) -> Vec<String>` (may be `#[cfg(test)]`) | the lines SN6's question names for a message with this subject and this body, computed by the same function « Send » calls (`mail_host`'s personal items, the persona's known values read as « Send » reads them), on the calling thread; nothing recorded |
//!
//! Until the code gives them, the trait [`PhoneSeams`] stands in for them: an inherent function of the same name on
//! `App` is found before a trait's, so once a seam exists it is what these tests call, and the trait is no longer
//! used. Until then each test fails in its child, naming the seam, and the shell's other tests compile and run as
//! before.
//!
//! **Readings of this file's, not the contract's words** (the implementer may report one as wrong, not edit it):
//! - « A frame of the window » is the thread that draws the frames, the one that runs `App::build_scene` here (the
//!   test's thread in the child). A detection « on a frame » is a call of SN6's detection on that thread, between two
//!   frames, as « Send » calls it from a key or a click.
//! - « Built off the window's frame »: once the session is unlocked and a detection has run on the frame's thread,
//!   the tables have been built, and on another thread.
//! - « A detection asked before they are ready waits for them […] finds the Swiss number all the same »: the
//!   detection on the frame's thread is asked at once, the first frame after the unlock settles, with no wait before
//!   it, and must name the Swiss number. Whether the tables were ready at that moment is not controlled (nothing here
//!   holds the warm-up back), so on a fast machine the « before they are ready » case may not arise in a given run;
//!   a detection that skipped the library would miss the number whenever it does. How long the frame waits is not
//!   measured.
//! - **Not held, as readings:** « built once »: the seam names the thread of the first use only, and a second build
//!   would not show; « warmed when the workspace opens »: the tests do not hold when the warm-up starts, only that
//!   the tables are not built on the frame's thread. A warm-up started off the frame at any moment before the first
//!   detection (at the unlock rather than when the workspace opens, say) passes here.
//! - SN6's lines read « {kind}: {her words} », the kind holding « phone » (any case) for a phone number, as the
//!   C-SEND shell tests read them; a number is named when a line holds it whole.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::thread::ThreadId;

use super::first_run_tests::{
    fill_wizard, first_frame, frames_until, launch, login_settled, press_finish, profile, setup_settled, shut_runtime, submit_login, CHILD_VAR,
    DURESS, PRIMARY,
};
use super::App;

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the seams

/// Stands in for the seams while the code does not give them (see the header): each says which seam is missing.
pub(super) trait PhoneSeams {
    fn phone_tables_built_on() -> Option<ThreadId> {
        panic!(
            "the seam `App::phone_tables_built_on() -> Option<std::thread::ThreadId>` is not given yet: the thread on \
             which this process first used the phone library (C-PHONE, the shell's tests' header)"
        )
    }
    fn personal_items_of_a_send(&self, _subject: &str, _body: &str) -> Vec<String> {
        panic!(
            "the seam `App::personal_items_of_a_send(&self, subject: &str, body: &str) -> Vec<String>` is not given yet: \
             the lines SN6's question names, computed by the function « Send » calls (C-PHONE, the shell's tests' header)"
        )
    }
}

impl PhoneSeams for App {}

// ======================================================================= the values

const SWISS: &str = "079 555 01 23";

/// PH3's written forms (PH8's list), each one SN6 names.
const WRITTEN_FORMS: [&str; 9] = [
    "079 555 01 23",
    "+41 79 555 01 23",
    "0041 79 555 01 23",
    "079/555 01 23",
    "079.555.01.23",
    "+41 (0)79 555 01 23",
    "044 668 18 00",
    "+33 6 12 34 56 78",
    "+39 02 3661 8300",
];

/// Whether SN6's `lines` name `value` as a phone number.
fn names_phone(lines: &[String], value: &str) -> bool {
    lines.iter().any(|l| l.to_lowercase().contains("phone") && l.contains(value))
}

fn end(mut app: App) {
    shut_runtime(&mut app);
    std::mem::forget(app);
}

/// The session's first detection on the frame's thread: SN6's question for a message holding the Swiss number; then
/// where the tables were built.
fn first_detection_on_a_frame_is_off_the_frame(app: &mut App, what: &str) {
    let frame_thread = std::thread::current().id();
    let lines = app.personal_items_of_a_send("Where to reach me", &format!("Call me at {SWISS} after five."));
    assert!(names_phone(&lines, SWISS), "{what}: SN6 names « {SWISS} » as a phone number: {lines:#?}");
    let built_on = App::phone_tables_built_on();
    assert!(built_on.is_some(), "PH5 ({what}): a number was found by the library, and its tables are said not built");
    assert_ne!(
        built_on,
        Some(frame_thread),
        "PH5 ({what}): the library's tables were built on the thread that draws the window's frames"
    );
    // A frame after it still draws.
    frames_until(app, 1, |_| false);
}

mod scenarios {
    use super::*;

    /// PH5, at the setup: the session the wizard opens.
    pub(super) fn ph5_the_first_detection_after_the_setup_is_off_the_frame() {
        let mut app = App::new();
        first_frame(&mut app);
        fill_wizard(&mut app, PRIMARY, DURESS);
        press_finish(&mut app);
        assert!(frames_until(&mut app, 240, setup_settled), "setup: the wizard's setup settles");
        assert!(!app.locked, "setup: the session is unlocked");
        first_detection_on_a_frame_is_off_the_frame(&mut app, "after the setup");
        end(app);
    }

    /// The profile's setup alone, for the login after it.
    pub(super) fn setup_only() {
        let mut app = App::new();
        first_frame(&mut app);
        fill_wizard(&mut app, PRIMARY, DURESS);
        press_finish(&mut app);
        assert!(frames_until(&mut app, 240, setup_settled), "setup: the wizard's setup settles");
        assert!(!app.locked, "setup: the session is unlocked");
        end(app);
    }

    /// PH5, at a login: a session opened again in a new process.
    pub(super) fn ph5_the_first_detection_after_a_login_is_off_the_frame() {
        let mut app = App::new();
        first_frame(&mut app);
        submit_login(&mut app, PRIMARY);
        assert!(frames_until(&mut app, 240, login_settled), "login: the login settles");
        assert!(!app.locked, "login: the session is unlocked");
        first_detection_on_a_frame_is_off_the_frame(&mut app, "after a login");
        end(app);
    }

    /// PH6: SN6's question names each written form of PH3 as a phone number, in the body and in the subject.
    pub(super) fn ph6_the_question_before_a_send_names_the_written_forms() {
        let mut app = App::new();
        first_frame(&mut app);
        fill_wizard(&mut app, PRIMARY, DURESS);
        press_finish(&mut app);
        assert!(frames_until(&mut app, 240, setup_settled), "setup: the wizard's setup settles");
        assert!(!app.locked, "setup: the session is unlocked");
        let body: String = WRITTEN_FORMS.iter().map(|v| format!("Call me at {v} after five.\n")).collect();
        let lines = app.personal_items_of_a_send("Where to reach me", &body);
        let missed: Vec<&str> = WRITTEN_FORMS.iter().copied().filter(|v| !names_phone(&lines, v)).collect();
        assert!(missed.is_empty(), "PH6: SN6's question names each written form as a phone number; missed {missed:?} in {lines:#?}");
        let lines = app.personal_items_of_a_send(&format!("Call {SWISS}"), "See you then.");
        assert!(names_phone(&lines, SWISS), "PH6: SN6's question names the number in the subject: {lines:#?}");
        // PH1 through the same question: what the pattern found before is still named.
        let lines = app.personal_items_of_a_send("Where to reach me", "Call 555-123-4567 after five.");
        assert!(names_phone(&lines, "555-123-4567"), "PH1: SN6's question still names today's form: {lines:#?}");
        end(app);
    }
}

// ======================================================================= the launches

macro_rules! launched {
    ($($name:ident),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                let p = profile();
                launch(module(), stringify!($name), p.path());
            }
        )*
        const LAUNCHED: &[(&str, fn())] = &[$((stringify!($name), scenarios::$name as fn())),*];
    };
}

launched!(ph5_the_first_detection_after_the_setup_is_off_the_frame, ph6_the_question_before_a_send_names_the_written_forms);

/// PH5 at a login: two launches on one profile, the setup then the login.
#[test]
fn ph5_the_first_detection_after_a_login_is_off_the_frame() {
    let p = profile();
    launch(module(), "setup_only", p.path());
    launch(module(), "ph5_the_first_detection_after_a_login_is_off_the_frame", p.path());
}

/// One launch, run by its parent test in a child process on a profile of its own.
#[test]
#[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "setup_only" => scenarios::setup_only(),
        "ph5_the_first_detection_after_a_login_is_off_the_frame" => scenarios::ph5_the_first_detection_after_a_login_is_off_the_frame(),
        other => match LAUNCHED.iter().find(|(n, _)| *n == other) {
            Some((_, run)) => run(),
            None => panic!("unknown scenario {other}"),
        },
    }
}
