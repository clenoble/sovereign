//! Spec ch. 12, C-SAY, **SY10 — A locked screen can be completed at 200 %, and an open window stays inside the
//! view** (WCAG 1.4.4; decision made by Claude Fable 5.2 (2026-11-26), based on principles set by the project owner
//! (2026-11-14)). Written before the code, by another author than the contract's and the code's: whoever implements
//! it makes these pass **without editing this file**; a test that looks wrong is reported on the channel, not worked
//! around.
//!
//! Its test line, as the contract says it: « the join form, the login form and each step of the setup at UI scale 2
//! in a view 400 high, every drawn text reached by Tab and by the wheel and then drawn inside the view; a window open
//! before `Ctrl +` inside the view after it. » Since 2026-11-26 it also names « each field below the view brought
//! into it by a screen reader's Focus action ».
//!
//! **No new seam.** The tests go through the paths a person's input takes: `App::key_pressed` (the whole key path,
//! Tab and the zoom keys), `App::wheel_turned` (the wheel, the pointer at the view's centre) and `App::view_resized`
//! (what `window_event`'s `Resized` arm calls once the window has its new size, which `win_size` gives), and read what
//! a frame draws (`crate::text::take_drawn`, C-SHOW's seam) and the tree's focus (`App::build_a11y_tree`, read through
//! `accesskit_consumer`).
//!
//! **Readings chosen** (reported with the tests):
//! - « A view 400 high »: a window of 1280×800 physical pixels, display scale 1.0, UI scale 2: a view of 640×400
//!   logical pixels, as the contract's own case (« a screen 800 pixels high at UI scale 2 »).
//! - The login form (added 2026-12-04): it is walked in a child process, on a profile that holds an account. In the
//!   test's own process, whose data folder holds none, `App::ensure_wizard` puts the setup back at the first frame, so
//!   the walk was the setup's first step. Before the walk, its first frame must draw « Unlock Sovereign », with no
//!   setup put back, or the test says its precondition failed. The same for the login form's part of the two tests of
//!   a screen reader's Focus: the child writes what it judged and found to a file of its profile, and the parent adds
//!   it to the join form's and the setup's, which stay in the test's own process.
//! - « Everything the screen draws »: every text drawn in any frame of the walk (the first frame, then after each Tab,
//!   or after each turn of the wheel). « Seen »: drawn wholly inside the view, 1 px of rounding allowed. Each must be
//!   seen in at least one frame of the walk: by Tab in one test, by the wheel in another.
//! - « A card taller than the view starts at the view's top margin »: in the first frame, before any key or wheel,
//!   the topmost text the screen draws is inside the view.
//! - « The view follows the field or the button that takes the focus »: after each Tab, the text that names the
//!   focused node (its name, or the drawn label its name begins with, « Password » for « Password, Alt+F8 to show »)
//!   is drawn inside the view. A focused node no drawn text names is not judged here.
//! - The wheel: forty turns of one line down, then forty up, the pointer at the view's centre.
//! - For a window, « the view » is the part above the taskbar and the status bar, which are drawn over the windows
//!   (SY10 as of `68125cac`). No node of the tree names the taskbar, so its top is read from the rectangle the frame
//!   fills for it, `App::taskbar_rect` (what `draw_taskbar` fills; the status bar is below it), in the frame the
//!   window is judged in, not from a constant. The locked screens draw neither, so their view is the whole of it.
//! - A window: the Chat, made small enough to fit the 640×400 view (300×200), so that « a window larger than the view
//!   at a large scale », which the line leaves out, is not what is held. `Ctrl +` is pressed ten times, from UI scale
//!   1.0 to 2.0, each press followed by a frame in the view the new scale leaves, as the shell's window would. Its
//!   bounds are read in the shell's logical coordinates.
//! - « Nothing moves where it already fitted »: a window that fits the view at 2.0 has the same bounds after the ten
//!   presses as before them.
//! - A screen reader's Focus (the test line's addition of 2026-11-26): on the login and the join form, each text or
//!   secret field that advertises Focus in the tree and whose drawn text (as « naming » reads it) is wholly below the
//!   view in the first frame. A Focus action is sent to it through `App::a11y_action`, as the adapter sends one; then
//!   the tree's focus is that field, and its drawn text is inside the view in the next frame. A field already inside
//!   the view is not judged (its Focus moves no view); at least one field of the two forms must be below the view,
//!   or the test says its precondition failed.
//! - A Focus on the field that already holds the focus (a decision of 2026-11-27): on the login form, the join form
//!   and each step of the setup, the field that holds the focus in the first frame, if one does and is drawn inside
//!   the view, is moved out of the view by the wheel (forty turns down, else forty up); then a screen reader's Focus
//!   on that same field brings it back inside the view, the focus still on it. A screen where the wheel cannot move
//!   that field out of the view is not judged; the join form must be judged, or the test says its precondition
//!   failed. The test names the screens it judged.
//! - The resize (the test line of 2026-11-26, `80c76149`): the same window at (900, 480) in a 1280×800 view at UI
//!   scale 1.0; the shell's window made 800×500, its new size given to `win_size` (the test's view) before
//!   `view_resized` is called, as the `Resized` arm has it; then a frame. The window is inside the 800×500 view after,
//!   its size kept.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use accesskit_consumer::Tree;
use vello::kurbo::Rect;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{launch, profile, shut_runtime, CHILD_VAR};
use super::{App, WindowKind};
use crate::onboarding::{OnboardingWizard, WizAction, STEP_CANARY};
use crate::panels::AuthForm;
use crate::text::DrawnText;

/// The shell's window, in physical pixels.
const PW: f64 = 1280.0;
const PH: f64 = 800.0;
/// 200 %.
const UI: f64 = 2.0;
const TABS: usize = 24;
const WHEEL_TURNS: usize = 40;

fn ensure_test_data_dir() {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        if let Some(d) = std::env::var_os("SOVEREIGN_DATA_DIR") {
            return d.into();
        }
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let d = std::env::temp_dir().join(format!("sov-sy10-tests-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::env::set_var("SOVEREIGN_DATA_DIR", &d);
        d
    });
}

fn done(mut app: App) {
    shut_runtime(&mut app);
    std::mem::forget(app);
}

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The logical view a window of `PW`×`PH` physical pixels leaves at UI scale `ui` (display scale 1.0).
fn view(ui: f64) -> (f64, f64) {
    (PW / ui, PH / ui)
}

fn inside(r: Rect, (w, h): (f64, f64)) -> bool {
    r.x0 >= -1.0 && r.y0 >= -1.0 && r.x1 <= w + 1.0 && r.y1 <= h + 1.0
}

/// The part of the view a window can be seen in, in the frame just drawn: above the taskbar (and the status bar
/// under it), which are drawn over the windows.
fn window_view(app: &App, (w, h): (f64, f64)) -> (f64, f64) {
    (w, app.taskbar_rect(w, h).y0)
}

fn show(r: Rect) -> String {
    format!("({:.0}, {:.0})-({:.0}, {:.0})", r.x0, r.y0, r.x1, r.y1)
}

/// One frame at UI scale `ui`: what it drew, and the name of the node the tree says has the focus.
fn frame(app: &mut App, ui: f64) -> (Vec<DrawnText>, Option<String>) {
    let (w, h) = view(ui);
    app.scale = 1.0;
    app.ui_scale = ui;
    app.test_view = Some((w, h));
    app.build_scene(w, h);
    crate::text::take_drawn();
    app.build_scene(w, h);
    let drawn = crate::text::take_drawn();
    let tree = Tree::new(app.build_a11y_tree(), true);
    let state = tree.state();
    let focus = state.focus().map(|n| {
        let name = if n.label_comes_from_value() { n.value() } else { n.label() };
        flat(&name.unwrap_or_default())
    });
    (drawn, focus)
}

/// What the walk has seen: each text drawn, and whether it was ever drawn inside the view (with where it was last
/// drawn, for the message).
#[derive(Default)]
struct Seen(BTreeMap<String, (bool, Rect)>);

impl Seen {
    fn add(&mut self, drawn: &[DrawnText], v: (f64, f64)) {
        for t in drawn {
            let text = flat(&t.text);
            if text.is_empty() {
                continue;
            }
            let e = self.0.entry(text).or_insert((false, t.rect));
            e.0 |= inside(t.rect, v);
            e.1 = t.rect;
        }
    }

    fn never_inside(&self, screen: &str, by: &str) -> Vec<String> {
        self.0
            .iter()
            .filter(|(_, (seen, _))| !seen)
            .map(|(text, (_, r))| {
                format!("{screen}, by {by}: « {text} » is never drawn inside the 640×400 view (last drawn at {})", show(*r))
            })
            .collect()
    }
}

/// The texts that name the focused node: its name whole, or a drawn label its name begins with (a secret field is
/// named « Password, Alt+F8 to show » under the drawn label « Password », SY8).
fn naming<'a>(drawn: &'a [DrawnText], focus: &str) -> Vec<&'a DrawnText> {
    drawn
        .iter()
        .filter(|t| {
            let text = flat(&t.text);
            !text.is_empty() && (text == focus || focus.strip_prefix(text.as_str()).is_some_and(|rest| rest.starts_with(',')))
        })
        .collect()
}

/// The first frame: the topmost text the screen draws is inside the view (a card taller than the view starts at its
/// top margin).
fn starts_at_top(screen: &str, drawn: &[DrawnText], v: (f64, f64)) -> Vec<String> {
    let Some(top) = drawn.iter().filter(|t| !flat(&t.text).is_empty()).min_by(|a, b| a.rect.y0.total_cmp(&b.rect.y0)) else {
        return vec![format!("{screen}: precondition: the first frame draws no text")];
    };
    if inside(top.rect, v) {
        Vec::new()
    } else {
        vec![format!(
            "{screen}: the first frame's topmost text, « {} », is drawn at {}, outside the 640×400 view: the card does not start at the view's top margin",
            flat(&top.text),
            show(top.rect)
        )]
    }
}

/// SY10 by Tab on `make`'s screen: the first frame starts at the top; after each Tab the focused node's text is inside
/// the view; every text drawn on the way is inside the view in some frame.
fn by_tab(screen: &str, make: impl Fn() -> App) -> Vec<String> {
    let mut app = make();
    let v = view(UI);
    let mut out = Vec::new();
    let mut seen = Seen::default();
    let (drawn, _) = frame(&mut app, UI);
    out.extend(starts_at_top(screen, &drawn, v));
    seen.add(&drawn, v);
    let mut judged = 0;
    for i in 1..=TABS {
        app.key_pressed(&Key::Named(NamedKey::Tab), None, ModifiersState::empty());
        let (drawn, focus) = frame(&mut app, UI);
        seen.add(&drawn, v);
        let Some(focus) = focus.filter(|f| !f.is_empty()) else { continue };
        let names = naming(&drawn, &focus);
        if names.is_empty() {
            continue;
        }
        judged += 1;
        if !names.iter().any(|t| inside(t.rect, v)) {
            let at = names.iter().map(|t| show(t.rect)).collect::<Vec<_>>().join(" or ");
            out.push(format!(
                "{screen}, Tab {i}: the focus is on « {focus} », drawn at {at}, outside the 640×400 view: the view does not follow the focus"
            ));
        }
    }
    if judged == 0 {
        out.push(format!("{screen}: precondition: no Tab put the focus on a node a drawn text names"));
    }
    out.extend(seen.never_inside(screen, "Tab"));
    done(app);
    out
}

/// SY10 by the wheel on `make`'s screen: every text drawn on the way is inside the view in some frame.
fn by_wheel(screen: &str, make: impl Fn() -> App) -> Vec<String> {
    let mut app = make();
    let v = view(UI);
    let mut seen = Seen::default();
    let (drawn, _) = frame(&mut app, UI);
    seen.add(&drawn, v);
    app.cursor = (v.0 / 2.0, v.1 / 2.0);
    for lines in [-1.0, 1.0] {
        for _ in 0..WHEEL_TURNS {
            app.wheel_turned(0.0, lines);
            let (drawn, _) = frame(&mut app, UI);
            seen.add(&drawn, v);
        }
    }
    let out = seen.never_inside(screen, "the wheel");
    done(app);
    out
}

fn sy10(screen: &str, make: impl Fn() -> App) {
    let mut problems = by_tab(screen, &make);
    problems.extend(by_wheel(screen, &make));
    assert!(problems.is_empty(), "SY10, {screen} at UI scale 2 in a view 400 high:\n{}", problems.join("\n"));
}

// ======================================================================= the locked screens

fn login_form() -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.locked = true;
    app.wizard = None;
    let mut f = AuthForm::login();
    f.fields[0] = "Login!Sy10-77".into();
    app.auth_form = f;
    app.recovery_available = true;
    app
}

fn join_form() -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.locked = true;
    app.wizard = None;
    let mut f = AuthForm::join();
    f.fields[1] = "482913".into();
    f.fields[2] = "Join!Sy10-Pass3".into();
    f.fields[3] = "Join!Sy10-Duress4".into();
    app.auth_form = f;
    app
}

/// The setup brought to `step` by Next, every field it asks for filled.
fn setup_at(step: usize) -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.locked = true;
    let mut w = OnboardingWizard::new("Designation-10".into(), false);
    w.nickname = "Ada".into();
    w.password = "Wz!Sy10-Pass-1x".into();
    w.password_confirm = "Wz!Sy10-Pass-1x".into();
    w.duress = "Wz!Sy10-Duress-2y".into();
    w.duress_confirm = "Wz!Sy10-Duress-2y".into();
    w.canary = "the river in spring".into();
    w.canary_confirm = "the river in spring".into();
    app.wizard = Some(w);
    while app.wizard.as_ref().unwrap().step < step {
        let from = app.wizard.as_ref().unwrap().step;
        app.handle_wiz_action(WizAction::Next);
        assert_eq!(app.wizard.as_ref().unwrap().step, from + 1, "precondition: the setup's Next leaves step {from}");
    }
    app
}

#[test]
fn sy10_the_join_form_can_be_completed_at_200_percent() {
    sy10("the join form", join_form);
}

/// The login form's title (`AuthForm::copy`), which neither the join form nor any step of the setup draws.
const LOGIN_TITLE: &str = "Unlock Sovereign";

fn module() -> &'static str {
    module_path!()
}

/// A profile that holds an account (an empty `crypto/auth.store`), made as `csay_tests` makes it. On a locked frame,
/// `App::ensure_wizard` puts the setup back when no account store exists and the form is not a join; with this
/// profile the shell keeps the login form. Only the file's presence is read before a login is tried.
fn account_profile() -> tempfile::TempDir {
    let p = profile();
    let crypto = p.path().join("crypto");
    std::fs::create_dir_all(&crypto).unwrap();
    std::fs::write(crypto.join("auth.store"), b"").unwrap();
    p
}

/// Runs `scenario` of `child_entry` in a child process, on a profile that holds an account. The other tests of this
/// file keep the process's own data folder, which holds none, so the setup they walk is still the setup.
fn on_the_login_form(scenario: &str) {
    let p = account_profile();
    launch(module(), scenario, p.path());
}

/// The screen `make` builds is the login form: its first frame, drawn as the walks draw theirs, draws the login form's
/// title, and the setup was not put back over it.
fn the_login_form_is_shown(make: impl Fn() -> App) {
    let mut app = make();
    let (drawn, _) = frame(&mut app, UI);
    let setup_put_back = app.wizard.is_some();
    let title_drawn = drawn.iter().any(|t| flat(&t.text) == LOGIN_TITLE);
    let texts: Vec<String> = drawn.iter().map(|t| flat(&t.text)).filter(|t| !t.is_empty()).take(6).collect();
    done(app);
    assert!(
        !setup_put_back && title_drawn,
        "precondition: the screen walked is the login form: its first frame draws « {LOGIN_TITLE} » and no setup was put \
         back over it (setup put back: {setup_put_back}; the first texts drawn: {texts:?})"
    );
}

#[test]
fn sy10_the_login_form_can_be_completed_at_200_percent() {
    on_the_login_form("the login form can be completed at 200 percent");
}

fn the_login_form_can_be_completed_at_200_percent_in_child() {
    the_login_form_is_shown(login_form);
    sy10("the login form", login_form);
}

/// One scenario on the login form, on the profile of `SOVEREIGN_DATA_DIR` (set by the parent, with an account).
/// Ignored in ordinary runs.
#[test]
#[ignore = "a scenario, run by its parent test in a child process on a profile of its own"]
fn child_entry() {
    let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
    match scenario.as_str() {
        "the login form can be completed at 200 percent" => the_login_form_can_be_completed_at_200_percent_in_child(),
        "a screen reader's Focus on the login form" => focus_on_the_login_form_in_child(),
        "a screen reader's Focus on the login form's field that holds the focus" => refocus_on_the_login_form_in_child(),
        other => panic!("unknown scenario {other}"),
    }
}

#[test]
fn sy10_each_step_of_the_setup_can_be_completed_at_200_percent() {
    let mut problems = Vec::new();
    for step in 0..=STEP_CANARY {
        let screen = format!("the setup's step {} of {}", step + 1, STEP_CANARY + 1);
        problems.extend(by_tab(&screen, || setup_at(step)));
        problems.extend(by_wheel(&screen, || setup_at(step)));
    }
    assert!(problems.is_empty(), "SY10, the setup at UI scale 2 in a view 400 high:\n{}", problems.join("\n"));
}

// ======================================================================= a screen reader's Focus

/// The fields of the locked screen a screen reader can focus, as the tree gives them: a text or secret field that
/// advertises Focus, by its name.
fn focusable_fields(app: &mut App) -> Vec<(accesskit::NodeId, String)> {
    app.build_a11y_tree()
        .nodes
        .into_iter()
        .filter(|(_, n)| {
            matches!(n.role(), accesskit::Role::TextInput | accesskit::Role::PasswordInput)
                && n.supports_action(accesskit::Action::Focus)
        })
        .map(|(id, n)| (id, flat(n.label().unwrap_or_default())))
        .filter(|(_, name)| !name.is_empty())
        .collect()
}

/// SY10 by a screen reader's Focus on `make`'s screen: each field whose drawn text is below the view in the first
/// frame takes the focus when a screen reader's Focus action reaches it, and is then drawn inside the view. Returns
/// the problems and how many fields were judged.
fn by_focus(screen: &str, make: impl Fn() -> App) -> (Vec<String>, usize) {
    let v = view(UI);
    let mut app = make();
    frame(&mut app, UI);
    let names: Vec<String> = focusable_fields(&mut app).into_iter().map(|(_, n)| n).collect();
    done(app);
    let mut out = Vec::new();
    let mut judged = 0;
    for name in names {
        let mut app = make();
        let (drawn, _) = frame(&mut app, UI);
        let before = naming(&drawn, &name);
        // Only a field drawn below the view, and not also inside it, is what the line asks for.
        if before.is_empty() || before.iter().any(|t| inside(t.rect, v)) || !before.iter().all(|t| t.rect.y1 > v.1 + 1.0) {
            done(app);
            continue;
        }
        judged += 1;
        let Some((id, _)) = focusable_fields(&mut app).into_iter().find(|(_, n)| *n == name) else {
            out.push(format!("{screen}: precondition: « {name} » is no longer in the tree"));
            done(app);
            continue;
        };
        app.a11y_action(accesskit::ActionRequest {
            action: accesskit::Action::Focus,
            target_tree: accesskit::TreeId::ROOT,
            target_node: id,
            data: None,
        });
        let (drawn, focus) = frame(&mut app, UI);
        if focus.as_deref() != Some(name.as_str()) {
            out.push(format!(
                "{screen}: a screen reader's Focus on « {name} » leaves the focus on « {} »",
                focus.unwrap_or_default()
            ));
        }
        let after = naming(&drawn, &name);
        if !after.iter().any(|t| inside(t.rect, v)) {
            let at = after.iter().map(|t| show(t.rect)).collect::<Vec<_>>().join(" or ");
            out.push(format!(
                "{screen}: after a screen reader's Focus on « {name} », first drawn at {}, it is drawn at {at}, outside the 640×400 view",
                show(before[0].rect)
            ));
        }
        done(app);
    }
    (out, judged)
}

/// The file a child scenario writes what it found to, in its profile: a first line (what was judged), then one problem
/// per line. The parent reads it, so that the test's own assertions, and their messages, stay whole.
const CHILD_RESULT: &str = "sy10-child-result.txt";

fn write_child_result(head: &str, problems: &[String]) {
    let dir = PathBuf::from(std::env::var_os("SOVEREIGN_DATA_DIR").expect("the child's profile is in SOVEREIGN_DATA_DIR"));
    let mut s = head.to_string();
    for p in problems {
        s.push('\n');
        s.push_str(p);
    }
    std::fs::write(dir.join(CHILD_RESULT), s).unwrap();
}

/// Runs `scenario` of `child_entry` on the login form, in a child process on a profile that holds an account, and
/// returns what it found: its first line, and its problems.
fn on_the_login_form_found(scenario: &str) -> (String, Vec<String>) {
    let p = account_profile();
    launch(module(), scenario, p.path());
    let s = std::fs::read_to_string(p.path().join(CHILD_RESULT))
        .unwrap_or_else(|e| panic!("precondition: the child scenario `{scenario}` wrote what it found: {e}"));
    let mut lines = s.lines().map(str::to_string);
    let head = lines.next().unwrap_or_default();
    (head, lines.collect())
}

/// `by_focus` on the login form, in the child: how many fields it judged, then its problems.
fn focus_on_the_login_form_in_child() {
    the_login_form_is_shown(login_form);
    let (problems, judged) = by_focus("the login form", login_form);
    write_child_result(&judged.to_string(), &problems);
}

/// `refocus` on the login form, in the child: « judged » or « not judged », then its problems.
fn refocus_on_the_login_form_in_child() {
    the_login_form_is_shown(login_form);
    match refocus("the login form", login_form) {
        Some(problems) => write_child_result("judged", &problems),
        None => write_child_result("not judged", &[]),
    }
}

#[test]
fn sy10_a_screen_readers_focus_brings_a_field_of_a_locked_form_into_the_view() {
    let mut problems = Vec::new();
    let mut judged = Vec::new();
    // The login form in a child process, on a profile that holds an account; the join form here.
    let (n, p) = on_the_login_form_found("a screen reader's Focus on the login form");
    problems.extend(p);
    judged.push(format!("the login form: {n}"));
    let (p, n) = by_focus("the join form", join_form);
    problems.extend(p);
    judged.push(format!("the join form: {n}"));
    assert!(
        judged.iter().any(|j| !j.ends_with(": 0")),
        "precondition: no field of the login or join form is drawn below the 640×400 view in the first frame ({})",
        judged.join("; ")
    );
    assert!(problems.is_empty(), "SY10, a screen reader's Focus at UI scale 2 in a view 400 high:\n{}", problems.join("\n"));
}

/// SY10 when the field a screen reader focuses already holds the focus: on `make`'s screen, the field that holds the
/// focus in the first frame is moved out of the view by the wheel (forty turns down, else forty up), then a screen
/// reader's Focus is sent to that same field; it is then drawn inside the view. Returns the problems, or `None` when
/// the screen has no such case (its focus is on no field, or the wheel cannot move that field out of the view).
fn refocus(screen: &str, make: impl Fn() -> App) -> Option<Vec<String>> {
    let v = view(UI);
    let mut app = make();
    let (drawn, focus) = frame(&mut app, UI);
    let fields = focusable_fields(&mut app);
    let held = focus.filter(|f| fields.iter().any(|(_, n)| n == f));
    let Some(name) = held.filter(|f| naming(&drawn, f).iter().any(|t| inside(t.rect, v))) else {
        done(app);
        return None;
    };
    app.cursor = (v.0 / 2.0, v.1 / 2.0);
    let mut out_of_view = None;
    'wheel: for lines in [-1.0, 1.0] {
        for _ in 0..WHEEL_TURNS {
            app.wheel_turned(0.0, lines);
            let (drawn, _) = frame(&mut app, UI);
            let names = naming(&drawn, &name);
            if !names.is_empty() && !names.iter().any(|t| inside(t.rect, v)) {
                out_of_view = Some(names[0].rect);
                break 'wheel;
            }
        }
    }
    let Some(away) = out_of_view else {
        done(app);
        return None;
    };
    let mut out = Vec::new();
    match focusable_fields(&mut app).into_iter().find(|(_, n)| *n == name) {
        None => out.push(format!("{screen}: precondition: « {name} » is no longer in the tree after the wheel")),
        Some((id, _)) => {
            app.a11y_action(accesskit::ActionRequest {
                action: accesskit::Action::Focus,
                target_tree: accesskit::TreeId::ROOT,
                target_node: id,
                data: None,
            });
            let (drawn, focus) = frame(&mut app, UI);
            if focus.as_deref() != Some(name.as_str()) {
                out.push(format!(
                    "{screen}: a screen reader's Focus on « {name} », which held the focus, leaves it on « {} »",
                    focus.unwrap_or_default()
                ));
            }
            let after = naming(&drawn, &name);
            if !after.iter().any(|t| inside(t.rect, v)) {
                let at = after.iter().map(|t| show(t.rect)).collect::<Vec<_>>().join(" or ");
                out.push(format!(
                    "{screen}: « {name} » held the focus and the wheel moved it to {}; after a screen reader's Focus on it, it is drawn at {at}, outside the 640×400 view",
                    show(away)
                ));
            }
        }
    }
    done(app);
    Some(out)
}

#[test]
fn sy10_a_screen_readers_focus_brings_back_a_field_that_already_held_the_focus() {
    let mut problems = Vec::new();
    let mut judged = Vec::new();
    // The login form in a child process, on a profile that holds an account; the join form and the setup here.
    let (verdict, p) = on_the_login_form_found("a screen reader's Focus on the login form's field that holds the focus");
    match verdict.as_str() {
        "judged" => {
            judged.push("the login form".to_string());
            problems.extend(p);
        }
        "not judged" => {}
        other => panic!("precondition: the login form's child scenario says « judged » or « not judged », not « {other} »"),
    }
    let mut screens: Vec<(String, Box<dyn Fn() -> App>)> = vec![("the join form".into(), Box::new(join_form))];
    for step in 0..=STEP_CANARY {
        screens.push((format!("the setup's step {} of {}", step + 1, STEP_CANARY + 1), Box::new(move || setup_at(step))));
    }
    for (screen, make) in &screens {
        if let Some(p) = refocus(screen, make) {
            judged.push(screen.clone());
            problems.extend(p);
        }
    }
    assert!(
        judged.iter().any(|s| s == "the join form"),
        "precondition: on the join form, the wheel moves the field that holds the focus out of the 640×400 view (judged: {})",
        judged.join(", ")
    );
    assert!(
        problems.is_empty(),
        "SY10, a screen reader's Focus on the field that already holds the focus, at UI scale 2 in a view 400 high (judged: {}):\n{}",
        judged.join(", "),
        problems.join("\n")
    );
}

// ======================================================================= an open window

fn unlocked() -> App {
    ensure_test_data_dir();
    let mut app = App::new();
    app.wizard = None;
    app.locked = false;
    app.windows.clear();
    app
}

/// The Chat open at UI scale 1.0 with the bounds given, then `Ctrl +` pressed ten times, a frame after each in the
/// view the new scale leaves. Returns its bounds before and after, the UI scale reached, and the part of the view a
/// window is seen in, before and after.
fn zoom_with_chat_at(bounds: Rect) -> (Rect, Rect, f64, (f64, f64), (f64, f64)) {
    let mut app = unlocked();
    let (w, h) = view(1.0);
    app.scale = 1.0;
    app.ui_scale = 1.0;
    app.test_view = Some((w, h));
    app.focus_or_toggle(WindowKind::Chat);
    let i = app.window_index_of(WindowKind::Chat).expect("precondition: the Chat is open");
    app.windows[i].bounds = bounds;
    app.build_scene(w, h);
    let i = app.window_index_of(WindowKind::Chat).expect("the Chat is open");
    let before = app.windows[i].bounds;
    let seen_before = window_view(&app, (w, h));
    for _ in 0..10 {
        app.key_pressed(&Key::Character("+".into()), Some("+"), ModifiersState::CONTROL);
        let (w, h) = view(app.ui_scale);
        app.test_view = Some((w, h));
        app.build_scene(w, h);
    }
    let reached = app.ui_scale;
    let i = app.window_index_of(WindowKind::Chat).expect("the Chat is still open");
    let after = app.windows[i].bounds;
    let seen_after = window_view(&app, view(reached));
    done(app);
    (before, after, reached, seen_before, seen_after)
}

#[test]
fn sy10_a_window_open_before_ctrl_plus_is_inside_the_view_after_it() {
    // Inside the 1280×800 view at 1.0; outside the 640×400 view at 2.0 unless it is brought back.
    let (before, after, ui, seen_before, v) = zoom_with_chat_at(Rect::new(900.0, 480.0, 1200.0, 680.0));
    assert!((ui - UI).abs() < 0.05, "precondition: ten presses of Ctrl + reach UI scale 2, not {ui}");
    assert!(inside(before, seen_before), "precondition: the window is inside the view before Ctrl +: {}", show(before));
    assert!(
        inside(after, v),
        "after Ctrl + to UI scale {ui:.1}, the window at {} is not inside the {:.0}×{:.0} view above the taskbar: it was at {} before",
        show(after),
        v.0,
        v.1,
        show(before)
    );
    assert!(
        ((after.width() - before.width()).abs() < 1.0) && ((after.height() - before.height()).abs() < 1.0),
        "the window was resized, not brought back: {} before, {} after",
        show(before),
        show(after)
    );
}

#[test]
fn sy10_a_window_that_still_fits_does_not_move() {
    let (before, after, ui, _, v) = zoom_with_chat_at(Rect::new(40.0, 40.0, 340.0, 240.0));
    assert!((ui - UI).abs() < 0.05, "precondition: ten presses of Ctrl + reach UI scale 2, not {ui}");
    assert!(inside(after, v), "precondition: the window fits the view at 2.0: {}", show(after));
    assert_eq!(
        (before.x0, before.y0, before.x1, before.y1),
        (after.x0, after.y0, after.x1, after.y1),
        "a window that fitted the view at every step moved: {} before, {} after",
        show(before),
        show(after)
    );
}

#[test]
fn sy10_a_window_is_inside_the_view_after_the_shells_window_is_made_smaller() {
    let mut app = unlocked();
    app.scale = 1.0;
    app.ui_scale = 1.0;
    app.test_view = Some(view(1.0));
    app.focus_or_toggle(WindowKind::Chat);
    let i = app.window_index_of(WindowKind::Chat).expect("precondition: the Chat is open");
    app.windows[i].bounds = Rect::new(900.0, 480.0, 1200.0, 680.0);
    app.build_scene(PW, PH);
    let i = app.window_index_of(WindowKind::Chat).expect("the Chat is open");
    let before = app.windows[i].bounds;
    assert!(
        inside(before, window_view(&app, view(1.0))),
        "precondition: the window is inside the view before the resize: {}",
        show(before)
    );

    // The shell's window made 800×500: its new size first, then the arm's call, then a frame.
    let smaller = (800.0, 500.0);
    app.test_view = Some(smaller);
    app.view_resized();
    app.build_scene(smaller.0, smaller.1);
    let i = app.window_index_of(WindowKind::Chat).expect("the Chat is still open");
    let after = app.windows[i].bounds;
    let v = window_view(&app, smaller);
    done(app);
    assert!(
        inside(after, v),
        "after the shell's window was made 800×500, the window at {} is not inside the view above the taskbar: it was at {} before",
        show(after),
        show(before)
    );
    assert!(
        ((after.width() - before.width()).abs() < 1.0) && ((after.height() - before.height()).abs() < 1.0),
        "the window was resized, not brought back: {} before, {} after",
        show(before),
        show(after)
    );
}
