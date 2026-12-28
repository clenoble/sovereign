//! **CM30 — « Email accounts » closes by an icon** (spec ch. 13, *Email, read-only — contract (C-COMMS)*, spec
//! v2.0.290), the desktop shell's part. Decided by the project owner (2026-12-03, among mail's cosmetic points).
//!
//! The contract's words held here:
//! - « Drawn: a cross in the form's top right corner, its target at least 24 by 24 pixels (WCAG 2.5.8), its lines at
//!   3:1 against what is under them in both themes (WCAG 1.4.11, as RD4 measures), its focus drawn with the outline.
//!   The « Close » button at the foot is gone. »
//! - « Only its drawing moves: in the tree it is a button named « Close » (TK1's name), its bounds the icon's (SY4),
//!   and for Tab and the tree's order it stays where « Close » was, last, so that a stray Enter at the form's opening
//!   closes nothing she typed. A click, Enter or Space on it, a screen reader's Click and Escape all close the form,
//!   keeping nothing typed, as « Close » did. A question open over the form (the authority's, CM29's) is answered
//!   first; the icon does nothing while one is. »
//! - Its tests line: « the icon drawn inside the form's box at its top right, its target's size, its contrast
//!   computed in both themes; no « Close » button at the foot; the tree's « Close » last, its bounds the icon's, Tab
//!   reaching it last; each of the five ways closing the form with nothing typed kept; the icon doing nothing while a
//!   question is open. »
//!
//! **Each guarantee and the tests that hold it:**
//! - the icon drawn inside the form's box at its top right, its target's size, its contrast in both themes, and no
//!   « Close » drawn at the foot:
//!   `cm30_the_icon_is_drawn_at_the_top_right_24_pixels_or_more_at_3_to_1_in_both_themes_and_no_close_at_the_foot`;
//! - the tree's « Close » last, its bounds the icon's, Tab reaching it last:
//!   `cm30_in_the_tree_close_is_last_its_bounds_the_icons_and_tab_reaches_it_last`;
//! - a stray Enter at the opening closes nothing typed: `cm30_a_stray_enter_at_the_opening_closes_nothing_she_typed`;
//! - the five ways: `cm30_a_click_enter_space_a_screen_readers_click_and_escape_each_close_the_form_keeping_nothing_typed`;
//! - nothing while a question is open: `cm30_the_icon_does_nothing_while_a_question_is_open_over_the_form`.
//!
//! **How**: behaviours on a real, headless `App` with mail on and one account written in the persona's mail area, as
//! `cm29_mail_files_tests.rs` writes it (nothing connects: the form connects to nothing by itself, CM26); the form
//! opened by `e`; read and pressed through the accessibility tree and its actions, the keys and the pointer
//! (`App::handle_click`); what is drawn read in the record of drawn text (`text::take_drawn`) and, for the icon,
//! through a seam (below). The two themes by `theme::set_palette`, as the theme's toggle swaps them. Each test is one
//! launch of this binary in a child process, on a temporary profile of its own (`SOVEREIGN_DATA_DIR`). Nothing drives
//! or captures the desktop.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not edit it):
//! - **« The form's box »** is the card the form is drawn on, `AccountForm::plan(..).card`, which `draw_comms_form`
//!   fills. **« At its top right »**: the icon's target is inside the card, its right edge at most 32 pixels from the
//!   card's right edge and its top at most 32 pixels from the card's top (the desktop windows' cross stands 12 pixels
//!   in).
//! - **« Its target at least 24 by 24 »**: the rectangle the icon answers the pointer in, as the seam reports it, is 24
//!   pixels or more on each side; and a click two pixels inside its corner farthest from its centre's start (its
//!   bottom right) closes the form as a click at its centre does, so the whole target answers.
//! - **« Its lines at 3:1 against what is under them »**: the colour its lines are drawn in, seen over the colour
//!   under them (both as the seam reports them, blended in sRGB as RD4's tests blend), reads 3:1 or more against that
//!   colour, in the dark theme and in the light one.
//! - **« The « Close » button at the foot is gone »**: in the three views of the form (its list, adding an account,
//!   changing a password), no text « Close » is drawn inside the card. A cross drawn as a glyph (`×`) is allowed.
//! - **« In the tree it is a button named « Close », [...] last »**: in each of the three views, the last child of
//!   the dialog « Email accounts » is a button named « Close ». **« Its bounds the icon's »**: the node's bounds and
//!   the seam's target are the same rectangle, one pixel allowed on each edge. **« Tab reaching it last »**: from where
//!   the focus starts, Tab moves through every stop once and « Close » is the last before the first comes again.
//! - **« A stray Enter at the form's opening closes nothing she typed »**: at the opening of the form, Enter leaves
//!   it open; adding an account, with an address typed, Enter leaves the form open with the address still typed.
//! - **« Keeping nothing typed »**: after each way, the form is closed (`App::mail_account_form_open` false, no dialog
//!   « Email accounts » in the tree); opened again and « Add an account » pressed, the field « Address » is empty.
//!   Enter and Space are given with the focus on « Close », reached by Tab.
//! - **« A question open over the form »** is the deletion's question (« Delete {address} on this device? », CM26), a
//!   dialog of the kind of SQ1 like the authority's and CM29's, and the one a form with an account can open without a
//!   server or a damaged file. While it is open, a click where the icon was drawn leaves the question open and the
//!   account undeleted; the question answered by « Cancel », the form is still open.
//! - **Not held:** « its focus drawn with the outline » (what is drawn around a focused icon is not in the seam), and
//!   whether the icon is drawn while a question covers the form.
//!
//! **The seam** (new: the code gives it; nothing else is assumed of it):
//!
//! | Seam | Signature | What it reports |
//! |---|---|---|
//! | `AccountForm::close_icon_drawn` | `pub(crate) fn close_icon_drawn(&self) -> Option<(Rect, Color, Color)>` | the close icon as the last frame that drew the form drew it: the rectangle its target answers the pointer in, the colour its lines were drawn in (with its alpha), and the colour under its lines as seen (opaque); `None` when that frame drew no icon |
//!
//! (`Rect` is `vello::kurbo::Rect`, `Color` is `vello::peniko::Color`.) Until the code gives it, the trait
//! `CloseIconSeam` below stands in for it: an inherent method of the same name is called before a trait's, so once
//! the seam exists it is what these tests call, and the trait is no longer used. Until then a test fails at its first
//! reading of the seam, saying so, and the shell's other tests compile and run as before.
//!
//! **Today**: « Close » is drawn at the foot and there is no icon: every test that reads the icon fails at the seam;
//! Space on « Close » does nothing. The stray Enter's test holds today, as the contract says it should go on holding.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use accesskit::{Action, ActionRequest, NodeId, Role as AkRole, TreeId, TreeUpdate};
use sovereign_ai::docs_host::testing;
use sovereign_comms::gate::{ConsentStore, GateConfig, PinnedProvider, Resolver, Roots, Server, Timeouts};
use sovereign_comms::mail::{AccountId, MailAccount, MailAccounts, MailCredentials, PasswordChoice};
use sovereign_comms::EmailAccountConfig;
use sovereign_core::auth::PersonaKind;
use sovereign_db::encrypted::EncryptedGraphDB;
use sovereign_db::GraphDB;
use vello::kurbo::Rect;
use vello::peniko::Color;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::first_run_tests::{is_button, launch, profile, shut_runtime, CHILD_VAR, H, W};
use super::App;
use crate::account_form::AccountForm;
use crate::gate_support::Ca;
use crate::text::take_drawn;
use crate::theme::{set_palette, Palette};

fn module() -> &'static str {
    module_path!()
}

// ======================================================================= the contract's words

/// The icon's name in the tree (TK1's name).
const CLOSE: &str = "Close";
/// The form's name (CM26).
const TITLE: &str = "Email accounts";
const ADD_AN_ACCOUNT: &str = "Add an account";
const CHANGE: &str = "Change password";
const DELETE_HERE: &str = "Delete on this device";
const CANCEL: &str = "Cancel";
const ADDRESS: &str = "Address";

/// The least side of the icon's target (WCAG 2.5.8).
const TARGET_LEAST: f64 = 24.0;
/// The least contrast of its lines against what is under them (WCAG 1.4.11).
const LINES_LEAST: f64 = 3.0;
/// How far from the card's top right corner the target may stand (see the header).
const CORNER_MOST: f64 = 32.0;

// ======================================================================= the seam

/// Stand-in for the seam while the code does not give it (see the header).
trait CloseIconSeam {
    fn close_icon_drawn(&self) -> Option<(Rect, Color, Color)> {
        panic!(
            "the seam `AccountForm::close_icon_drawn(&self) -> Option<(Rect, Color, Color)>` is not given yet: the close icon as \
             the last frame that drew the form drew it (its target, its lines' colour, the colour under its lines)"
        )
    }
}

impl CloseIconSeam for AccountForm {}

/// The icon as the last frame drew it.
fn icon(app: &App, when: &str) -> (Rect, Color, Color) {
    app.comms_form
        .as_ref()
        .unwrap_or_else(|| panic!("setup ({when}): the form is open"))
        .close_icon_drawn()
        .unwrap_or_else(|| panic!("CM30 ({when}): the form draws its close icon (the seam reads none)"))
}

// ======================================================================= contrast, as RD4's tests read it

/// WCAG's relative luminance of an sRGB colour.
fn luminance(c: Color) -> f64 {
    let p = c.to_rgba8();
    let lin = |v: u8| {
        let s = v as f64 / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(p.r) + 0.7152 * lin(p.g) + 0.0722 * lin(p.b)
}

/// WCAG's contrast ratio.
fn contrast(a: Color, b: Color) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// `fg` drawn with its own alpha over the opaque `bg`, blended in sRGB as the renderer does.
fn seen(fg: Color, bg: Color) -> Color {
    let (f, b) = (fg.to_rgba8(), bg.to_rgba8());
    let a = f.a as f64 / 255.0;
    let mix = |x: u8, y: u8| (x as f64 * a + y as f64 * (1.0 - a)).round() as u8;
    Color::from_rgb8(mix(f.r, b.r), mix(f.g, b.g), mix(f.b, b.b))
}

fn show(c: Color) -> String {
    let p = c.to_rgba8();
    format!("#{:02x}{:02x}{:02x}{:02x}", p.r, p.g, p.b, p.a)
}

// ======================================================================= the fixture (invented)

const HOST_ONE: &str = "imap.one.test";
const USER_ONE: &str = "person@one.test";
const PROVIDER_ONE: &str = "mx.one.test";
const PASSWORD: &str = "app-password-for-the-cm30-tests";
/// What she types in « Address », and what must not be kept.
const TYPED: &str = "kim@typed.test";

struct NoNames;

#[async_trait::async_trait]
impl Resolver for NoNames {
    async fn resolve(&self, _host: &str) -> std::io::Result<Vec<IpAddr>> {
        Err(std::io::Error::new(std::io::ErrorKind::NotFound, "nothing connects in the CM30 tests"))
    }
}

fn gate_config(ca_der: Vec<u8>) -> GateConfig {
    GateConfig {
        normal_roots: Roots::Only(vec![ca_der.clone()]),
        pinned: vec![PinnedProvider { hosts: vec![HOST_ONE.to_string()], roots: vec![ca_der] }],
        resolver: Arc::new(NoNames),
        timeouts: Timeouts { resolve: Duration::from_secs(2), connect: Duration::from_secs(10), read: Duration::from_secs(60) },
        allow_loopback_for_tests: true,
        ..GateConfig::builtin()
    }
}

fn done(mut app: App) {
    shut_runtime(&mut app);
    std::mem::forget(app);
}

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

fn area() -> std::path::PathBuf {
    crate::comms::mail_area(PersonaKind::Primary).expect("the persona's mail area")
}

/// An account written in the persona's mail area, with her password and her consent, as the form leaves them.
fn write_account(app: &App) {
    let key = app.account_key.as_ref().expect("an account key").derive_mail_store_key();
    let db = app.db.clone().expect("a store");
    let config = EmailAccountConfig {
        imap_host: HOST_ONE.to_string(),
        imap_port: 993,
        smtp_host: String::new(),
        smtp_port: 0,
        username: USER_ONE.to_string(),
        display_name: None,
    };
    let id = AccountId::of(&config);
    MailAccounts::open(&area(), PersonaKind::Primary, key)
        .expect("setup: the accounts' configuration opens")
        .add(MailAccount { config, provider_identifier: Some(PROVIDER_ONE.to_string()), password: PasswordChoice::PerDevice })
        .expect("setup: the account is added");
    let creds = MailCredentials::open(&area(), PersonaKind::Primary, key, db).expect("setup: the passwords open");
    app.rt.block_on(creds.keep(&id, PASSWORD, PasswordChoice::PerDevice)).expect("setup: her password is kept");
    let consent_key = app.account_key.as_ref().unwrap().derive_mail_consent_key();
    let consents = ConsentStore::open(&area(), PersonaKind::Primary, consent_key).expect("setup: the consents open");
    consents.add_account(Server { host: HOST_ONE.to_string(), port: 993 }).expect("setup: her consent is kept");
}

/// A persona unlocked, mail on, one account; the form not open; the dark theme.
fn with_account(tag: &str) -> App {
    set_palette(Palette::dark());
    let mut app = App::new();
    app.test_view = Some((W, H));
    let store: Arc<EncryptedGraphDB> = app.rt.block_on(testing::encrypted_memory_store(tag));
    app.account_key = Some(testing::account_key());
    app.db = Some(store.clone() as Arc<dyn GraphDB>);
    app.persona = Some(PersonaKind::Primary);
    app.install_document_service(store);
    if let Some(task) = app.migration_task.take() {
        let _ = app.rt.block_on(task);
    }
    app.wizard = None;
    app.locked = false;
    app.load_workspace_now();
    frames(&mut app, 3);
    app.notice = None;
    app.delete_notice = None;
    app.windows.clear();
    write_account(&app);
    let der = Ca::root("C-COMMS CM30 Test Root", "C-COMMS CM30 Test Authority").der();
    app.mail_gate_config = Arc::new(move || gate_config(der.clone()));
    app.mail_switch = true;
    app.install_mail_host();
    assert!(app.mail_host_installed(), "setup: mail is on, the persona's mail host is installed");
    frames(&mut app, 3);
    app.notice = None;
    app
}

// ======================================================================= the tree, as read

struct T {
    up: TreeUpdate,
}

impl T {
    fn of(app: &mut App) -> T {
        frames(app, 1);
        T { up: app.build_a11y_tree() }
    }
    fn node(&self, id: NodeId) -> Option<&accesskit::Node> {
        self.up.nodes.iter().find(|(i, _)| *i == id).map(|(_, n)| n)
    }
    fn spoken(&self, id: NodeId) -> String {
        crate::a11y_spoken::spoken_name(&self.up.nodes, id)
    }
    fn root(&self) -> NodeId {
        self.up.tree.as_ref().map(|t| t.root).unwrap_or(NodeId(0))
    }
    fn under(&self, from: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = vec![from];
        while let Some(id) = stack.pop() {
            if out.contains(&id) {
                continue;
            }
            if let Some(n) = self.node(id) {
                out.push(id);
                for c in n.children().iter().rev() {
                    stack.push(*c);
                }
            }
        }
        out
    }
    fn reachable(&self) -> Vec<NodeId> {
        self.under(self.root())
    }
    fn role(&self, id: NodeId) -> AkRole {
        self.node(id).map(|n| n.role()).unwrap_or(AkRole::Unknown)
    }
    fn is_dialog(&self, id: NodeId) -> bool {
        matches!(self.role(id), AkRole::Dialog | AkRole::AlertDialog) && self.node(id).is_some_and(|n| n.is_modal())
    }
    /// The form: the dialog « Email accounts ».
    fn form(&self) -> Option<NodeId> {
        self.reachable().into_iter().find(|id| self.is_dialog(*id) && self.spoken(*id) == TITLE)
    }
    /// A modal dialog other than the form: a question over it.
    fn question(&self) -> Option<NodeId> {
        self.reachable().into_iter().filter(|id| self.is_dialog(*id) && self.spoken(*id) != TITLE).last()
    }
    fn button_in(&self, scope: NodeId, name: &str) -> Option<NodeId> {
        self.under(scope).into_iter().find(|id| is_button(self.role(*id)) && self.spoken(*id) == name)
    }
    fn button(&self, name: &str) -> Option<NodeId> {
        self.button_in(self.root(), name)
    }
    /// The value of the text field labelled `label`.
    fn field_value(&self, label: &str) -> Option<String> {
        self.reachable()
            .into_iter()
            .find(|id| self.role(*id) == AkRole::TextInput && self.node(*id).and_then(|n| n.label()) == Some(label))
            .map(|id| self.node(id).and_then(|n| n.value()).unwrap_or("").to_string())
    }
    fn focused_name(&self) -> String {
        self.spoken(self.up.focus)
    }
    fn dump(&self) -> String {
        self.reachable()
            .iter()
            .map(|id| {
                let n = self.node(*id).unwrap();
                let short = |s: &str| s.chars().take(160).collect::<String>();
                format!("{id:?} {:?} {:?} value={:?} bounds={:?}", n.role(), short(&self.spoken(*id)), n.value().map(short), n.bounds())
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

// ======================================================================= pressing, as she does

fn key_char(app: &mut App, c: &str) {
    app.mods = ModifiersState::empty();
    app.key_pressed(&Key::Character(c.into()), Some(c), ModifiersState::empty());
    frames(app, 2);
}

fn press(app: &mut App, k: NamedKey) {
    let text = match k {
        NamedKey::Space => Some(" "),
        NamedKey::Enter => Some("\r"),
        _ => None,
    };
    app.mods = ModifiersState::empty();
    app.key_pressed(&Key::Named(k), text, ModifiersState::empty());
    frames(app, 3);
}

fn type_text(app: &mut App, s: &str) {
    for c in s.chars() {
        key_char(app, &c.to_string());
    }
}

/// A screen reader's Click on the button `name`.
fn click(app: &mut App, name: &str, what: &str) {
    let t = T::of(app);
    let id = t.button(name).unwrap_or_else(|| panic!("{what}: « {name} » is a button in the tree:\n{}", t.dump()));
    app.a11y_action(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None });
    frames(app, 3);
}

fn point(app: &mut App, x: f64, y: f64) {
    app.handle_click(x, y);
    frames(app, 3);
}

/// `e` on the canvas: the form open, on its list.
fn open_form(app: &mut App, when: &str) {
    key_char(app, "e");
    frames(app, 2);
    let t = T::of(app);
    assert!(app.mail_account_form_open() && t.form().is_some(), "setup ({when}): `e` opens the form « {TITLE} »:\n{}", t.dump());
}

/// The form open, adding an account, with an address typed.
fn adding_with_typed(app: &mut App, when: &str) {
    open_form(app, when);
    click(app, ADD_AN_ACCOUNT, when);
    let t = T::of(app);
    assert_eq!(t.focused_name(), ADDRESS, "setup ({when}): adding an account starts on « {ADDRESS} »:\n{}", t.dump());
    type_text(app, TYPED);
    let t = T::of(app);
    assert_eq!(t.field_value(ADDRESS).as_deref(), Some(TYPED), "setup ({when}): what she typed is in « {ADDRESS} »:\n{}", t.dump());
}

/// Tab until the focus is on `name` (at most 40 times).
fn tab_to(app: &mut App, name: &str, what: &str) {
    for _ in 0..40 {
        let t = T::of(app);
        if is_button(t.role(t.up.focus)) && t.focused_name() == name {
            return;
        }
        press(app, NamedKey::Tab);
    }
    panic!("{what}: Tab reaches « {name} »:\n{}", T::of(app).dump());
}

/// The form closed, then opened again and « Add an account » pressed: what is in « Address ».
fn closed_and_nothing_kept(app: &mut App, way: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    let t = T::of(app);
    if app.mail_account_form_open() || t.form().is_some() {
        wrong.push(format!("CM30, {way}: the form closes:\n{}", t.dump()));
        // Closed by Escape, so the next way starts from a closed form.
        for _ in 0..3 {
            if !app.mail_account_form_open() {
                break;
            }
            press(app, NamedKey::Escape);
        }
        return wrong;
    }
    open_form(app, way);
    click(app, ADD_AN_ACCOUNT, way);
    let t = T::of(app);
    let kept = t.field_value(ADDRESS).unwrap_or_default();
    if !kept.is_empty() {
        wrong.push(format!("CM30, {way}: the form closes keeping nothing typed; opened again, « {ADDRESS} » holds « {kept} »"));
    }
    press(app, NamedKey::Escape);
    assert!(!app.mail_account_form_open(), "setup ({way}): Escape closes the form opened again");
    wrong
}

// ======================================================================= the three views

#[derive(Clone, Copy, Debug)]
enum View {
    List,
    Adding,
    Password,
}

/// The form opened on `view`.
fn open_on(app: &mut App, view: View) {
    let when = format!("{view:?}");
    open_form(app, &when);
    match view {
        View::List => {}
        View::Adding => click(app, ADD_AN_ACCOUNT, &when),
        View::Password => click(app, CHANGE, &when),
    }
}

fn close_form(app: &mut App) {
    for _ in 0..3 {
        if !app.mail_account_form_open() {
            break;
        }
        press(app, NamedKey::Escape);
    }
    assert!(!app.mail_account_form_open(), "setup: Escape closes the form");
}

/// The card the form is drawn on, as `draw_comms_form` fills it.
fn card(app: &mut App) -> Rect {
    let form = app.comms_form.as_mut().expect("setup: the form is open");
    form.plan(&mut app.shaper, W, H).card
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

        /// One launch, run by its parent test in a child process on a profile of its own.
        #[test]
        #[ignore = "a launch, run by its parent test in a child process on a profile of its own"]
        fn child_entry() {
            let Ok(scenario) = std::env::var(CHILD_VAR) else { return };
            match scenario.as_str() {
                $(stringify!($name) => scenarios::$name(),)*
                other => panic!("unknown scenario {other}"),
            }
        }
    };
}

launched!(
    cm30_the_icon_is_drawn_at_the_top_right_24_pixels_or_more_at_3_to_1_in_both_themes_and_no_close_at_the_foot,
    cm30_in_the_tree_close_is_last_its_bounds_the_icons_and_tab_reaches_it_last,
    cm30_a_stray_enter_at_the_opening_closes_nothing_she_typed,
    cm30_a_click_enter_space_a_screen_readers_click_and_escape_each_close_the_form_keeping_nothing_typed,
    cm30_the_icon_does_nothing_while_a_question_is_open_over_the_form,
);

mod scenarios {
    use super::*;

    /// The tests' item « the icon drawn inside the form's box at its top right, its target's size, its contrast
    /// computed in both themes; no « Close » button at the foot ».
    pub(super) fn cm30_the_icon_is_drawn_at_the_top_right_24_pixels_or_more_at_3_to_1_in_both_themes_and_no_close_at_the_foot() {
        let mut app = with_account("cm30-drawn");
        let app_ = &mut app;
        // What is drawn as text first: no « Close » at the foot, in each view.
        let mut wrong = Vec::new();
        for view in [View::List, View::Adding, View::Password] {
            open_on(app_, view);
            let c = card(app_);
            let _ = take_drawn();
            app_.build_scene(W, H);
            let in_card: Vec<String> = take_drawn()
                .into_iter()
                .filter(|d| {
                    let (cx, cy) = ((d.rect.x0 + d.rect.x1) * 0.5, (d.rect.y0 + d.rect.y1) * 0.5);
                    c.contains((cx, cy))
                })
                .map(|d| d.text.split_whitespace().collect::<Vec<_>>().join(" "))
                .collect();
            if in_card.iter().any(|t| t == CLOSE) {
                wrong.push(format!("CM30 ({view:?}): the « {CLOSE} » button at the foot is gone from what is drawn; drawn in the form: {in_card:?}"));
            }
            close_form(app_);
        }
        // Printed before the seam is read, so that a missing seam does not hide them.
        if !wrong.is_empty() {
            eprintln!("{}", wrong.join("\n"));
        }
        for (theme, p) in [("dark", Palette::dark()), ("light", Palette::light())] {
            set_palette(p);
            for view in [View::List, View::Adding, View::Password] {
                open_on(app_, view);
                frames(app_, 2);
                let c = card(app_);
                let when = format!("{theme} theme, {view:?}");
                let (target, lines, under) = icon(app_, &when);
                if target.width() < TARGET_LEAST || target.height() < TARGET_LEAST {
                    wrong.push(format!(
                        "CM30 ({when}): the icon's target is at least {TARGET_LEAST} by {TARGET_LEAST} pixels (WCAG 2.5.8); it is {:.1} by {:.1}",
                        target.width(),
                        target.height()
                    ));
                }
                let inside = target.x0 >= c.x0 - 0.5 && target.x1 <= c.x1 + 0.5 && target.y0 >= c.y0 - 0.5 && target.y1 <= c.y1 + 0.5;
                let corner = c.x1 - target.x1 <= CORNER_MOST && target.y0 - c.y0 <= CORNER_MOST;
                if !inside || !corner {
                    wrong.push(format!(
                        "CM30 ({when}): the icon is drawn inside the form's box at its top right (within {CORNER_MOST} px of its corner); the box {c:?}, the target {target:?}"
                    ));
                }
                let under_rgba = under.to_rgba8();
                if under_rgba.a != 255 {
                    wrong.push(format!("CM30 ({when}): the seam gives the colour under the lines as seen, opaque; it gives {}", show(under)));
                }
                let ratio = contrast(seen(lines, under), under);
                if ratio < LINES_LEAST {
                    wrong.push(format!(
                        "CM30 ({when}): the cross's lines {} over {} read {ratio:.2}:1, below {LINES_LEAST}:1 (WCAG 1.4.11)",
                        show(lines),
                        show(under)
                    ));
                }
                close_form(app_);
            }
        }
        set_palette(Palette::dark());
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        done(app);
    }

    /// The tests' item « the tree's « Close » last, its bounds the icon's, Tab reaching it last ».
    pub(super) fn cm30_in_the_tree_close_is_last_its_bounds_the_icons_and_tab_reaches_it_last() {
        let mut app = with_account("cm30-tree");
        let app_ = &mut app;
        let mut wrong = Vec::new();
        let mut views = Vec::new();
        for view in [View::List, View::Adding, View::Password] {
            open_on(app_, view);
            let t = T::of(app_);
            let form = t.form().unwrap_or_else(|| panic!("setup ({view:?}): the form is in the tree:\n{}", t.dump()));
            let last = t.node(form).and_then(|n| n.children().last().copied());
            match last {
                Some(id) if is_button(t.role(id)) && t.spoken(id) == CLOSE => views.push(view),
                other => wrong.push(format!(
                    "CM30 ({view:?}): in the tree « {CLOSE} » stays where it was, last: the form's last child is a button named « {CLOSE} »; it is {other:?} ({:?}, « {} »):\n{}",
                    other.map(|id| t.role(id)),
                    other.map(|id| t.spoken(id)).unwrap_or_default(),
                    t.dump()
                )),
            }
            // Tab from where the focus starts, once round.
            let start = t.up.focus;
            let mut order = vec![t.focused_name()];
            for _ in 0..40 {
                press(app_, NamedKey::Tab);
                let t = T::of(app_);
                if t.up.focus == start {
                    break;
                }
                order.push(t.focused_name());
            }
            // The focus starts on the form's first stop in each view (CM26, « Where the focus starts »): « Close » is
            // the last reached before it comes again, and is reached once.
            let once = order.iter().filter(|n| *n == CLOSE).count() == 1;
            if !(once && order.last().map(String::as_str) == Some(CLOSE)) {
                wrong.push(format!("CM30 ({view:?}): Tab reaches « {CLOSE} » last, once, before the focus comes back to where it started; Tab's order: {order:?}"));
            }
            close_form(app_);
        }
        if !wrong.is_empty() {
            eprintln!("{}", wrong.join("\n"));
        }
        for view in views {
            open_on(app_, view);
            frames(app_, 2);
            let when = format!("{view:?}");
            let (target, _, _) = icon(app_, &when);
            let t = T::of(app_);
            let b2 = t.form().and_then(|f| t.node(f).and_then(|n| n.children().last().copied())).and_then(|id| t.node(id).and_then(|n| n.bounds()));
            let same = |b: accesskit::Rect| {
                (b.x0 - target.x0).abs() <= 1.0 && (b.y0 - target.y0).abs() <= 1.0 && (b.x1 - target.x1).abs() <= 1.0 && (b.y1 - target.y1).abs() <= 1.0
            };
            if !b2.is_some_and(same) {
                wrong.push(format!("CM30 ({when}): the tree's « {CLOSE} » carries the icon's bounds (SY4): the icon's target {target:?}, the node's bounds {b2:?}"));
            }
            close_form(app_);
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        done(app);
    }

    /// « So that a stray Enter at the form's opening closes nothing she typed. »
    pub(super) fn cm30_a_stray_enter_at_the_opening_closes_nothing_she_typed() {
        let mut app = with_account("cm30-stray-enter");
        let app_ = &mut app;
        open_form(app_, "the opening");
        press(app_, NamedKey::Enter);
        let t = T::of(app_);
        assert!(app_.mail_account_form_open() && t.form().is_some(), "CM30: Enter at the form's opening does not close it:\n{}", t.dump());
        close_form(app_);
        adding_with_typed(app_, "adding an account");
        press(app_, NamedKey::Enter);
        let t = T::of(app_);
        assert!(
            app_.mail_account_form_open() && t.form().is_some(),
            "CM30: Enter in a field of the form, an address typed, does not close it:\n{}",
            t.dump()
        );
        assert_eq!(t.field_value(ADDRESS).as_deref(), Some(TYPED), "CM30: Enter in a field closes nothing she typed:\n{}", t.dump());
        close_form(app_);
        done(app);
    }

    /// The tests' item « each of the five ways closing the form with nothing typed kept ». The pointer's way is given
    /// at the target's centre and two pixels inside its bottom right corner.
    pub(super) fn cm30_a_click_enter_space_a_screen_readers_click_and_escape_each_close_the_form_keeping_nothing_typed() {
        let mut app = with_account("cm30-five-ways");
        let app_ = &mut app;
        let mut wrong = Vec::new();

        adding_with_typed(app_, "Escape");
        press(app_, NamedKey::Escape);
        wrong.extend(closed_and_nothing_kept(app_, "Escape"));

        adding_with_typed(app_, "a screen reader's Click");
        click(app_, CLOSE, "a screen reader's Click on « Close »");
        wrong.extend(closed_and_nothing_kept(app_, "a screen reader's Click"));

        adding_with_typed(app_, "Enter");
        tab_to(app_, CLOSE, "Enter on « Close »");
        press(app_, NamedKey::Enter);
        wrong.extend(closed_and_nothing_kept(app_, "Enter on it"));

        adding_with_typed(app_, "Space");
        tab_to(app_, CLOSE, "Space on « Close »");
        press(app_, NamedKey::Space);
        wrong.extend(closed_and_nothing_kept(app_, "Space on it"));

        // Printed before the seam is read, so that a missing seam does not hide them.
        if !wrong.is_empty() {
            eprintln!("{}", wrong.join("\n"));
        }
        for (where_, at) in [("its centre", 0usize), ("two pixels inside its bottom right corner", 1)] {
            let way = format!("a click at {where_}");
            adding_with_typed(app_, &way);
            frames(app_, 2);
            let (target, _, _) = icon(app_, &way);
            let (x, y) = if at == 0 { ((target.x0 + target.x1) * 0.5, (target.y0 + target.y1) * 0.5) } else { (target.x1 - 2.0, target.y1 - 2.0) };
            point(app_, x, y);
            wrong.extend(closed_and_nothing_kept(app_, &way));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        done(app);
    }

    /// The tests' item « the icon doing nothing while a question is open ».
    pub(super) fn cm30_the_icon_does_nothing_while_a_question_is_open_over_the_form() {
        let mut app = with_account("cm30-question");
        let app_ = &mut app;
        open_form(app_, "the list");
        frames(app_, 2);
        let (target, _, _) = icon(app_, "the list, before the question");
        click(app_, DELETE_HERE, "the account's « Delete on this device »");
        let t = T::of(app_);
        let q = t.question().unwrap_or_else(|| panic!("setup: « {DELETE_HERE} » asks first, a question over the form:\n{}", t.dump()));
        let asked = t.spoken(q);
        point(app_, (target.x0 + target.x1) * 0.5, (target.y0 + target.y1) * 0.5);
        let t = T::of(app_);
        assert!(
            t.question().is_some_and(|q2| t.spoken(q2) == asked) && app_.mail_account_form_open(),
            "CM30: while a question is open over the form, the icon does nothing: a click where it was drawn leaves « {asked} » open:\n{}",
            t.dump()
        );
        click(app_, CANCEL, "the question's « Cancel »");
        let t = T::of(app_);
        assert!(
            app_.mail_account_form_open() && t.form().is_some() && t.question().is_none(),
            "CM30: the question answered, the form is still open:\n{}",
            t.dump()
        );
        assert!(
            t.reachable().iter().any(|id| t.spoken(*id).contains(USER_ONE)),
            "CM30: the click on the icon while the question was open deleted nothing: the account is still listed:\n{}",
            t.dump()
        );
        close_form(app_);
        done(app);
    }
}
