//! **A change refused for its counter is said to her** (spec ch. 05, *Rows: signed Lamport
//! last-writer-wins*, v2.0.218):
//!
//! « A change refused for its counter is said to her, once per device and per session, among the
//! alerts on changes from her devices, with nothing applied: « A change from {device} was refused: it
//! was numbered far beyond anything your devices have made. Nothing was applied. » Never for a row
//! applied or refused for another reason. In the accessibility tree as on screen. Decision made by
//! Claude Fable 5.2 (2026-11-29), based on principles set by the project owner (2026-11-14). »
//!
//! **What is held where.** The refusal itself, « nothing applied », « never for a row applied or
//! refused for another reason » and « once per device and per session » at the sync layer are held in
//! `sovereign-p2p`, `tests/counter_bound_refused_said.rs`, through the hook `SyncService::
//! on_rows_refused`. The shell's row sync service is built inside `start_p2p_node`, with a real node
//! listening; no test drives that path headless today (the C-SUP tests say the same of a failing
//! start). So the shell is held in two parts: its source registers the hook on the service it builds,
//! and the App, told by that hook, says the refusal among the alerts, in the tree, once per device.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not
//! edit it):
//! - « {device} »: the device's name as her paired list gives it (the list the alerts name devices
//!   by, ch. 05).
//! - « Among the alerts on changes from her devices »: the first refusal's sentence is a string of
//!   the tree with the App as it is (the status line, while it is the only alert); after the alerts
//!   are read again (`refresh_alerts`), with the Alerts window open, every refusal's sentence is a
//!   string of the tree. With two alerts the status line may count them instead.
//! - « Once per device and per session »: told twice of the same device in one session, the App
//!   shows it once (as many nodes hold the sentence as after the first) and a screen reader hears it
//!   once; another device is said by its own name, in the Alerts window.
//! - « In the tree »: a screen reader hears it once (the Windows adapter's rule, as C-SAY hears it).
//!
//! **The seams** (the code supplies them; nothing else is assumed of it):
//!
//! | Seam | Signature | Guarantee |
//! |---|---|---|
//! | `App::change_refused` | `pub(crate) fn change_refused(&mut self, device: &str)` | what the App does when the hook it registers on its row sync service is called (`RowsRefused::rows_refused`, through the App's event channel, as the alerts' other events come): `device` is the sending device's peer id; the App says the refusal among the alerts, once per device in the session |
//! | the hook registered | `p2p.rs` calls `on_rows_refused(` on the service `start_p2p_node` builds | the App is told |
//! | `P2pHandle::fake`, `PairingManager`, `PairedDevice::with_key` | as the device-name tests use them (exist) | her paired list, with the devices' names |
//!
//! Written before the code, by another author than the implementer; the implementer does not edit
//! this file. A test that looks wrong is reported, not worked around.

use accesskit::Live;
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use sovereign_p2p::pairing::{PairedDevice, PairingManager};

use super::device_names_tests::unlocked;
use super::first_run_tests::{H, W};
use super::App;

const LAPTOP_PEER: &str = "12D3KooWRefusedChangeLaptopTestPeer";
const PHONE_PEER: &str = "12D3KooWRefusedChangePhoneTestPeer";
const LAPTOP: &str = "Her laptop";
const PHONE: &str = "Her phone";

/// The contract's words.
fn refused(device: &str) -> String {
    format!("A change from {device} was refused: it was numbered far beyond anything your devices have made. Nothing was applied.")
}

fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.build_scene(W, H);
    }
}

/// Every string of the tree.
fn strings(app: &mut App) -> Vec<String> {
    frames(app, 1);
    let up = app.build_a11y_tree();
    let mut v = Vec::new();
    for (id, n) in &up.nodes {
        v.push(crate::a11y_spoken::spoken_name(&up.nodes, *id));
        v.extend(n.label().map(str::to_string));
        v.extend(n.value().map(str::to_string));
        v.extend(n.description().map(str::to_string));
    }
    v
}

/// How many nodes of the tree hold `text`.
fn nodes_holding(app: &mut App, text: &str) -> usize {
    frames(app, 1);
    let up = app.build_a11y_tree();
    up.nodes
        .iter()
        .filter(|(id, n)| {
            crate::a11y_spoken::spoken_name(&up.nodes, *id).contains(text)
                || n.label().is_some_and(|l| l.contains(text))
                || n.value().is_some_and(|v| v.contains(text))
                || n.description().is_some_and(|d| d.contains(text))
        })
        .count()
}

fn adapter_name(n: &CNode) -> Option<String> {
    if n.label_comes_from_value() {
        n.value()
    } else {
        n.label()
    }
}

#[derive(Default)]
struct Events {
    said: Vec<String>,
}

impl TreeChangeHandler for Events {
    fn node_added(&mut self, node: &CNode) {
        if common_filter(node) != FilterResult::Include {
            return;
        }
        if let Some(name) = adapter_name(node) {
            if node.live() != Live::Off {
                self.said.push(name);
            }
        }
    }
    fn node_updated(&mut self, old: &CNode, new: &CNode) {
        let old_was_filtered_out = common_filter(old) != FilterResult::Include;
        if common_filter(new) != FilterResult::Include {
            return;
        }
        let new_name = adapter_name(new);
        if let Some(name) = new_name.clone() {
            if new.live() != Live::Off && (new.live() != old.live() || old_was_filtered_out || new_name != adapter_name(old)) {
                self.said.push(name);
            }
        }
    }
    fn focus_moved(&mut self, _old: Option<&CNode>, _new: Option<&CNode>) {}
    fn node_removed(&mut self, _node: &CNode) {}
}

struct Ear {
    tree: Tree,
    said: Vec<String>,
}

impl Ear {
    fn on(app: &mut App) -> Ear {
        app.build_scene(W, H);
        Ear { tree: Tree::new(app.build_a11y_tree(), true), said: Vec::new() }
    }
    fn frames(&mut self, app: &mut App, n: usize) {
        for _ in 0..n {
            app.build_scene(W, H);
            let up = app.build_a11y_tree();
            let mut ev = Events::default();
            self.tree.update_and_process_changes(up, &mut ev);
            self.said.extend(ev.said);
        }
    }
    fn heard(&self, text: &str) -> usize {
        self.said.iter().filter(|s| s.contains(text)).count()
    }
}

/// A shell unlocked, its node-less handle installed with her two paired devices, named.
fn with_paired_devices(tag: &str) -> App {
    let mut app = unlocked(tag).app;
    let dir = std::env::temp_dir().join(format!(
        "sov-refused-change-{}-{}-{tag}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut pm = PairingManager::new(dir.join("paired_devices.json"));
    pm.add_device(PairedDevice::with_key(LAPTOP_PEER.into(), LAPTOP.into(), [1u8; 32]));
    pm.add_device(PairedDevice::with_key(PHONE_PEER.into(), PHONE.into(), [2u8; 32]));
    let (h, rx) = crate::p2p::P2pHandle::fake("12D3KooWRefusedChangeThisDevice", "This PC", pm, [9u8; 32]);
    std::mem::forget(rx);
    app.p2p = Some(h);
    frames(&mut app, 3);
    app
}

/// Ch. 05: a refusal is said among the alerts, in the contract's words, naming the device as her
/// paired list does; heard once; told again of the same device, it is not said again; another
/// device is said by its own name; it stays among the alerts when they are read again and with the
/// Alerts window open.
#[test]
fn a_refused_change_is_said_once_per_device_among_the_alerts_and_in_the_tree() {
    let mut app = with_paired_devices("said");
    let (laptop, phone) = (refused(LAPTOP), refused(PHONE));
    assert!(!strings(&mut app).iter().any(|s| s.contains(&laptop)), "setup: nothing said before a refusal");

    let mut ear = Ear::on(&mut app);
    app.change_refused(LAPTOP_PEER);
    ear.frames(&mut app, 10);
    assert!(
        strings(&mut app).iter().any(|s| s.contains(&laptop)),
        "ch. 05: a change refused for its counter is said, in the contract's words, naming the device: {:#?}",
        strings(&mut app)
    );
    assert_eq!(ear.heard(&laptop), 1, "ch. 05: in the tree as on screen, heard once: {:#?}", ear.said);
    // Among the alerts: still said when the alerts are read again (a sync round re-reads them).
    app.refresh_alerts();
    frames(&mut app, 3);
    assert!(
        strings(&mut app).iter().any(|s| s.contains(&laptop)),
        "ch. 05: the refusal stays among the alerts when they are read again: {:#?}",
        strings(&mut app)
    );
    let shown = nodes_holding(&mut app, &laptop);

    // Once per device and per session.
    app.change_refused(LAPTOP_PEER);
    ear.frames(&mut app, 10);
    assert_eq!(nodes_holding(&mut app, &laptop), shown, "ch. 05: once per device and per session: told again, it is not shown again");
    assert_eq!(ear.heard(&laptop), 1, "ch. 05: once per device and per session: not heard again: {:#?}", ear.said);

    // Another device, by its own name (with two alerts the status line may count them: the
    // sentence is read in the Alerts window below).
    app.change_refused(PHONE_PEER);
    ear.frames(&mut app, 10);
    assert_eq!(ear.heard(&laptop), 1, "ch. 05: the first refusal is not said again for another device's: {:#?}", ear.said);

    // Among the alerts: still there when they are read again, and with the Alerts window open.
    app.refresh_alerts();
    frames(&mut app, 3);
    app.focus_or_toggle(super::WindowKind::Alerts);
    frames(&mut app, 3);
    assert!(app.windows.iter().any(|w| matches!(w.content, super::WindowContent::Alerts(_))), "setup: the Alerts window is open");
    let s = strings(&mut app);
    assert!(s.iter().any(|x| x.contains(&laptop)) && s.iter().any(|x| x.contains(&phone)), "ch. 05: among the alerts on changes from her devices: {s:#?}");
    super::first_run_tests::shut_runtime(&mut app);
    std::mem::forget(app);
}

/// Ch. 05: the shell registers the hook on the row sync service it builds, so that a refusal reaches
/// the App. (The service is built inside `start_p2p_node`, with a real node; no test drives it
/// headless.)
#[test]
fn the_shell_registers_the_refusal_hook_on_its_sync_service() {
    let src: String = include_str!("p2p.rs").split_whitespace().collect::<Vec<_>>().join(" ");
    let at = src.find("pub(crate) fn start_p2p_node(").expect("p2p.rs builds the node in start_p2p_node");
    assert!(src[at..].contains("on_rows_refused("), "ch. 05: start_p2p_node registers a hook (`on_rows_refused`) on the row sync service it builds");
}
