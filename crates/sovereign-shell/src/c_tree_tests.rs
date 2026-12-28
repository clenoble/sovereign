//! **The accessibility tree is built for a screen reader, not at every frame** (spec ch. 12, *The accessibility tree
//! is built for a screen reader, not at every frame — contract (C-TREE)*, TR1 to TR8 and the two edge lines, v0.0.15,
//! spec v2.0.284). Decided by the project owner (2026-12-10): a minimal mend for the shell's whole tree and every
//! window, and a bound on what the tree carries, past a limit the part of a text near the view, a sentence saying so;
//! the same rule for a document as for a message; the edge lines' words, a decision made by Claude Fable 5.2
//! (2026-12-10), based on principles set by the project owner (2026-11-14), validated by her with the clause.
//!
//! This file holds the desktop's documents and the Chat, on a real headless `App` (the lanes' fixture, as C-READ's
//! tests build it). The opened message's part, which needs the mail engine's recording server, is in
//! `c_tree_mail_tests.rs`, each test a child process; it reads the seams and the screen reader of this file.
//! Nothing drives or captures the desktop; every test sets `SOVEREIGN_DATA_DIR` to a temporary folder.
//!
//! **Each guarantee and the tests that hold it** (this file, and the mail file's, marked « mail »):
//! - **TR1**, « without a screen reader, no frame builds the tree »:
//!   `tr1_documents_and_the_chat_without_a_screen_reader_build_no_tree_and_draw_as_before`; mail:
//!   `tr1_tr2_a_hundred_frames_without_a_screen_reader_then_one_that_starts` (the contract's own test, the 6 MB
//!   message opened, the desktop's windows and the Chat below it).
//! - **TR2**, « a screen reader that starts receives the whole tree », « what appeared before it started […] raises
//!   no announcement », « what appears after is announced once », « a screen reader that stops, then starts again,
//!   receives the whole tree again »:
//!   `tr2_a_screen_reader_that_starts_hears_nothing_of_the_reply_received_before_and_the_toast_after_once`,
//!   `tr2_a_stop_then_a_start_sends_the_whole_tree_again_the_documents_editor_included`; mail:
//!   `tr1_tr2_a_hundred_frames_without_a_screen_reader_then_one_that_starts` (the body's node, the focus where the
//!   keys left it, the whole tree again).
//! - **TR3**, « what it receives and every action it sends are unchanged »:
//!   `tr3_while_a_screen_reader_runs_it_receives_what_a_full_build_gives_and_its_actions_do_the_same`; mail: every
//!   message these tests open, they open by a screen reader's Click on the inbox's entry and line, and the « scroll
//!   into view » of TR6.
//! - **TR4**, a long text in pieces: `tr4_a_document_of_300_paragraphs_reaches_the_tree_in_pieces_placed_where_drawn`;
//!   mail: `tr4_tr5_a_message_of_2000_lines_reaches_the_tree_in_pieces_each_built_once`,
//!   `tr4_tr5_heights_that_settle_send_the_near_pieces_again_with_their_place_and_build_none`,
//!   `tr4_tr5_a_message_opened_where_another_of_the_same_length_was_is_in_the_tree_with_its_own_text`.
//! - **TR5**, « a piece is built once »: `tr5_a_document_piece_is_built_once_and_sent_again_only_when_its_text_changes`;
//!   mail: `tr4_tr5_a_message_of_2000_lines_reaches_the_tree_in_pieces_each_built_once`,
//!   `tr4_tr5_heights_that_settle_send_the_near_pieces_again_with_their_place_and_build_none`,
//!   `tr4_tr5_a_message_opened_where_another_of_the_same_length_was_is_in_the_tree_with_its_own_text`.
//! - **TR6** and **TR7**, past the limit, the part near the view, following the reading, and said:
//!   `tr6_tr7_a_document_past_the_limit_holds_the_part_near_the_view_and_follows_the_caret_the_keys_and_the_wheel`;
//!   mail: `tr6_tr7_a_6_mb_message_holds_the_part_near_the_view_and_follows_the_keys_the_wheel_and_scroll_into_view`.
//!   Under the limit, no sentence and no edge line: the TR4 tests, and the TR8 test's text at the limit.
//! - **TR8**, the limit in characters, read where the code holds it:
//!   `tr8_the_limit_is_a_number_of_characters_a_text_at_it_is_whole_and_one_a_piece_past_it_is_held_in_part`.
//!
//! **The seams** (new: the code gives them; nothing else is assumed of it). The contract names its seam: « a frame's
//! work before the graphics card, run by the tests with the screen reader's state given (asked for the tree, or not),
//! returning the updates the adapter would receive, a count of the tree's builds, and a count of the pieces built ».
//!
//! | Seam | Signature | What it does and reports |
//! |---|---|---|
//! | `App::frame_before_gpu` | `pub(crate) fn frame_before_gpu(&mut self, w: f64, h: f64, screen_reader: bool) -> (Vec<TreeUpdate>, usize, usize)` | one frame of `render`'s work before the graphics card, on a view of `w`×`h` logical pixels: the scene, then the accessibility tree's work for the shell and the open document's editor. `screen_reader`: whether an assistive technology has asked the window for its tree (`true` from its request until it stops; the first `true` after a `false`, or the first call, is its start). Returns, in order, the updates the adapter would receive in that frame (empty when it receives none), how many times the frame built the tree or a part of it (the shell's nodes or the editor's; 0 when it built none), and how many pieces of a long text (TR4) it built |
//! | `App::tree_text_limit` | `pub(crate) fn tree_text_limit() -> usize` | TR6's and TR8's limit, in characters, where the code holds it |
//!
//! Until the code gives them, the trait `TreeSeams` below stands in for them: an inherent associated function of the
//! same name on `App` is chosen before a trait's, so once the seams exist they are what these tests call. Until then
//! every test of this file and of the mail file fails at its first use of a seam, saying which is missing, and the
//! shell's other tests compile and run as before.
//!
//! **Readings chosen where the contract leaves room** (the implementer may report one as wrong, not edit it):
//! - **What a screen reader receives** is every update the seam returns while it runs, applied in order, from its
//!   start: the nodes it holds, reachable from the root, the focus the last update names. Its first update at a start
//!   must carry the tree's root (`TreeUpdate::tree`), as an adapter's first tree does; it is also given to
//!   `accesskit_consumer`, which hears what is announced afterwards by the Windows adapter's rule (copied from
//!   `csay_tests.rs`). At a stop the adapter drops what it held; a start begins afresh.
//! - **« Announced »**: heard by that rule (a node added or changed whose live setting is not Off). TR2's « raises no
//!   announcement of its own » is read two ways: nothing heard about it from the start on, and its node at the start
//!   carries no live setting other than Off (a live setting kept on an old reply is an announcement waiting for the
//!   next change). « Announced once »: heard once over ten frames.
//! - **« The whole tree »** at a start (TR2) and **« unchanged »** while a screen reader runs (TR3): compared with
//!   what the shell's full build gives, `App::build_a11y_tree` then `App::a11y_frame_updates` at each frame, as the
//!   shell's accessibility tests read the tree today, on a twin shell built and moved the same way. Compared: every
//!   node reachable from the root, in reading order (depth first), its role, label, value, description, live
//!   setting, number of children, the box a screen reader computes for it, and which is the focus. Node ids are not
//!   compared (a document's or a thread's id differs between twins).
//! - **A piece** (TR4) of a text is a child of the text's node that holds its text; the text's node is the parent of
//!   the nodes without children whose text is the text's. A piece's text is its value, else its label. A sentence (TR7) and the edge
//!   lines are not pieces, wherever they are.
//! - **« No piece holds more than 1,000 characters »**: counted in `char`s, the piece's line break at its end, if any,
//!   not counted. The texts here are ASCII, so `char`s, bytes and graphemes agree.
//! - **« Their texts, joined, are the text as shown »**: the pieces in order, joined, equal the text, white space
//!   aside (a line cut at its last white space may drop that space, as CM27 draws it, and a piece may carry its line
//!   break or not).
//! - **« Placed where they are drawn »**: for a document, the caret placed inside a piece is drawn inside that piece's
//!   box (as C-READ RD2's tests read it); for a message, each line drawn in the view has its centre inside its piece's
//!   box. Boxes are computed as `accesskit_consumer` does: the transforms of the node and its ancestors applied to its
//!   bounds. UI scale 1.0, display scale 1.0: logical and physical pixels are the same.
//! - **« A scroll changes the text's node, not its pieces »** and **« a scroll under the limit builds none »**: no
//!   piece is built by a scroll's frame, read on the first scroll; no piece is sent by it and every piece's node stays
//!   as it was, read after the text was scrolled to its end and back once, so that a height the text estimated before
//!   laying a line out (CM27, the editor) has settled.
//! - **A height that settles** (decision made by Claude Fable 5.2, 2026-12-10, based on principles set by the project
//!   owner, 2026-11-14): « a piece is built once; one whose place changed and whose text did not (an estimated height
//!   that settles) is sent again with its new place when it is in view or near it, not built again; out of view it
//!   keeps its last place until it comes near; a plain scroll moves the text's node and sends no piece. » Read in
//!   `c_tree_mail_tests.rs`, `tr4_tr5_heights_that_settle_send_the_near_pieces_again_with_their_place_and_build_none`:
//!   no frame builds a piece; a piece sent keeps its text, has a new place, and lies within the window's height of the
//!   view; the watched line's piece is sent again as it comes near, and placed where it is drawn.
//! - **TR5's « a character typed in one paragraph rebuilds that paragraph's pieces only »**: every piece the frame
//!   sends holds part of that paragraph (its new text), and the pieces it builds are no more than that paragraph has.
//! - **TR6's « the text in the tree never longer than the limit and one piece »**: the pieces held, their characters
//!   counted without line breaks, at most the limit and 1,000. **« The pieces in view among it »**: for a message,
//!   every body line drawn in the view (the record of drawn text) is held; for a document, the part's pieces are
//!   consecutive paragraphs, the first begins at or above the editor's area unless it is the text's first, the last
//!   ends at or below it unless it is the text's last. **« The view's pieces in its middle »**, while the part
//!   touches neither of the text's ends: the pieces held before the view and after it each hold at least a quarter of
//!   the two together (a part kept centred with some slack passes; one that lets the view reach its edge does not).
//!   **« The caret […] always in a piece held »**: the text node's selection names held pieces.
//! - **The caret's piece and a selection's ends held apart** (decision made by Claude Fable 5.2, 2026-12-10, based on
//!   principles set by the project owner, 2026-11-14): « past the limit the tree holds the part near the view and,
//!   besides it, the caret's piece, and for a selection the pieces of its two ends, when they are away from the part;
//!   nothing between; each in the text's order, beyond the edge line on its side ». Read: in a document, the part is
//!   the pieces between the two edge lines in reading order (from the first piece when there is no « comes before »
//!   line, to the last when there is no « follows » line); it is consecutive paragraphs; every other piece held is the
//!   caret's or a selection end's, at most two, before « More text comes before: Page Up. » when it comes before the
//!   part, after « More text follows: Page Down. » when it comes after; all the pieces held are in the text's order.
//!   The limit, TR7's sentence, the view and the middle are read on the part. A message has no caret: its pieces are
//!   the part.
//! - **TR7's sentence**: the text's node says it, in its label, value or description, or a node under it before its
//!   first piece; its numbers may be written with group separators. For a message, `{first}` and `{last}` are the
//!   message's line numbers, counted from 1, of the first and last line held, `{all}` its count of lines (a last empty
//!   line may count). For a document, the characters, counted from 1, of the first held and the last held, line
//!   breaks counted as characters, and `{all}` the text's characters (the last line break may count). **The edge
//!   lines**: the node next before the first piece in reading order says « More text comes before: Page Up. », the
//!   node next after the last piece says « More text follows: Page Down. ». **« Said once, not at each move »**: heard
//!   at most once over a whole test, and never on a frame after a move; the edge lines never heard.
//! - **TR8**: the limit read through the seam, a number greater than 0; a document of whole paragraphs at most the
//!   limit long is in the tree whole; one a piece longer than the limit and one more piece is held in part.
//!
//! Written before the code, by another author than the implementer; the implementer does not edit this file. A test
//! that looks wrong is reported, not worked around.

#![allow(dead_code)]

use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use accesskit::{Action, ActionRequest, Affine, Live, Node, NodeId, Rect as AkRect, Role, TreeId, TreeUpdate};
use accesskit_consumer::{common_filter, FilterResult, Node as CNode, Tree, TreeChangeHandler};
use sovereign_ai::docs_host::new_user_document;
use vello::kurbo::Rect;
use winit::keyboard::{Key, ModifiersState, NamedKey};

use super::editor_v2;
use super::first_run_tests::shut_runtime;
use super::lanes_tests::{lanes, L, H, W};
use super::{App, WindowContent, WindowKind};
use crate::panels::{ChatMsg, Role as ChatRole};
use crate::text::{take_drawn, DrawnText};

// ======================================================================= the seams

/// Stand-ins for the seams while the code does not give them (see the header): each says which seam is missing.
pub(super) trait TreeSeams {
    fn frame_before_gpu(&mut self, _w: f64, _h: f64, _screen_reader: bool) -> (Vec<TreeUpdate>, usize, usize) {
        panic!(
            "the seam `App::frame_before_gpu(&mut self, w: f64, h: f64, screen_reader: bool) -> (Vec<TreeUpdate>, usize, usize)` \
             is not given yet: one frame's work before the graphics card, the screen reader's state given, returning the updates \
             the adapter would receive, the tree's builds and the pieces built (C-TREE's seam)"
        )
    }
    fn tree_text_limit() -> usize {
        panic!("the seam `App::tree_text_limit() -> usize` is not given yet: TR6's and TR8's limit, in characters, where the code holds it")
    }
}

impl TreeSeams for App {}

/// The limit, read where the code holds it (TR8).
pub(super) fn limit() -> usize {
    App::tree_text_limit()
}

/// One frame, as the seam gives it.
pub(super) struct Frame {
    pub(super) updates: Vec<TreeUpdate>,
    pub(super) builds: usize,
    pub(super) pieces: usize,
}

/// One frame of the seam on the test's view.
pub(super) fn seam_frame(app: &mut App, reader: bool) -> Frame {
    let (w, h) = app.test_view.unwrap_or((W, H));
    let (updates, builds, pieces) = app.frame_before_gpu(w, h, reader);
    Frame { updates, builds, pieces }
}

// ======================================================================= the words of the contract

pub(super) const SENTENCE_START: &str = "Long text: the part near the view is here, ";
pub(super) const SENTENCE_END: &str = ". Page Down and Page Up bring the rest.";
pub(super) const FOLLOWS: &str = "More text follows: Page Down.";
pub(super) const COMES_BEFORE: &str = "More text comes before: Page Up.";
pub(super) const PIECE_MAX: usize = 1_000;

/// The numbers of TR7's sentence, `unit` « lines » or « characters »: (first, last, all).
pub(super) fn sentence_numbers(s: &str, unit: &str) -> Option<(usize, usize, usize)> {
    let rest = s.trim().strip_prefix(SENTENCE_START)?.strip_prefix(unit)?.strip_prefix(' ')?;
    let rest = rest.strip_suffix(SENTENCE_END)?;
    let num = |t: &str| t.chars().filter(|c| !matches!(c, ',' | '\u{202f}' | '\u{a0}' | '\'' | ' ')).collect::<String>().parse::<usize>().ok();
    let (first, rest) = rest.split_once(" to ")?;
    let (last, all) = rest.split_once(" of ")?;
    Some((num(first)?, num(last)?, num(all)?))
}

// ======================================================================= hearing, by the adapter's rule

/// One live-region event, as the Windows adapter would raise it (`csay_tests.rs`).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Said {
    pub(super) name: String,
    pub(super) live: Live,
}

/// The adapter's name for a node (`accesskit_windows` 0.32.1 `node.rs` l. 398-406).
fn adapter_name(n: &CNode) -> Option<String> {
    if n.label_comes_from_value() {
        n.value()
    } else {
        n.label()
    }
}

#[derive(Default)]
struct Events {
    said: Vec<Said>,
}

impl TreeChangeHandler for Events {
    fn node_added(&mut self, node: &CNode) {
        if common_filter(node) != FilterResult::Include {
            return;
        }
        if let Some(name) = adapter_name(node) {
            if node.live() != Live::Off {
                self.said.push(Said { name, live: node.live() });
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
                self.said.push(Said { name, live: new.live() });
            }
        }
    }
    fn focus_moved(&mut self, _old: Option<&CNode>, _new: Option<&CNode>) {}
    fn node_removed(&mut self, _node: &CNode) {}
}

// ======================================================================= what a screen reader receives

/// What a screen reader holds (see the header): the updates it received since its start, applied in order, and
/// what it heard.
#[derive(Default)]
pub(super) struct Reader {
    pub(super) nodes: HashMap<NodeId, Node>,
    pub(super) root: Option<NodeId>,
    pub(super) focus: Option<NodeId>,
    ear: Option<Tree>,
    /// Everything heard since the reader was made.
    pub(super) heard: Vec<Said>,
    running: bool,
    /// Whether to give the updates to the ear (off where a test reads only the tree, to keep it short).
    pub(super) hearing: bool,
}

impl Reader {
    pub(super) fn new() -> Reader {
        Reader { hearing: true, ..Default::default() }
    }

    /// One frame with the screen reader `on` (asking for the tree) or not, through the seam.
    pub(super) fn frame(&mut self, app: &mut App, on: bool) -> Frame {
        let f = seam_frame(app, on);
        if !on {
            self.running = false;
            return f;
        }
        if !self.running {
            // A start: the adapter begins afresh.
            self.nodes.clear();
            self.root = None;
            self.focus = None;
            self.ear = None;
            self.running = true;
        }
        for u in f.updates.clone() {
            self.apply(u);
        }
        f
    }

    /// `n` frames with the screen reader running.
    pub(super) fn frames(&mut self, app: &mut App, n: usize) {
        for _ in 0..n {
            self.frame(app, true);
        }
    }

    /// One frame of the shell's full build, the path the shell's accessibility tests read today (the twin of TR3).
    pub(super) fn full_build_frame(&mut self, app: &mut App) {
        let (w, h) = app.test_view.unwrap_or((W, H));
        app.build_scene(w, h);
        let mut ups = vec![app.build_a11y_tree()];
        ups.extend(app.a11y_frame_updates());
        self.running = true;
        for u in ups {
            self.apply(u);
        }
    }

    pub(super) fn apply(&mut self, u: TreeUpdate) {
        if self.hearing {
            match &mut self.ear {
                None => {
                    assert!(
                        u.tree.is_some(),
                        "TR2: the first update a screen reader receives when it starts carries the tree's root (`TreeUpdate::tree`), as an adapter's first tree does"
                    );
                    self.ear = Some(Tree::new(u.clone(), true));
                }
                Some(t) => {
                    let mut ev = Events::default();
                    t.update_and_process_changes(u.clone(), &mut ev);
                    self.heard.extend(ev.said);
                }
            }
        } else if self.root.is_none() {
            assert!(u.tree.is_some(), "TR2: the first update a screen reader receives when it starts carries the tree's root (`TreeUpdate::tree`)");
        }
        if let Some(t) = &u.tree {
            self.root = Some(t.root);
        }
        for (id, n) in u.nodes {
            self.nodes.insert(id, n);
        }
        self.focus = Some(u.focus);
    }

    /// The nodes reachable from the root, in reading order, with their parents.
    pub(super) fn snap(&self) -> Snap {
        let mut s = Snap::default();
        let Some(root) = self.root else { return s };
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            if s.pos.contains_key(&id) {
                continue;
            }
            let Some(n) = self.nodes.get(&id) else { continue };
            s.pos.insert(id, s.order.len());
            s.order.push(id);
            for c in n.children().iter().rev() {
                if !s.pos.contains_key(c) {
                    s.parent.entry(*c).or_insert(id);
                    stack.push(*c);
                }
            }
        }
        s
    }

    pub(super) fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(&id)
    }

    /// A node's text: its value, else its label.
    pub(super) fn text(&self, id: NodeId) -> String {
        self.nodes.get(&id).map(text_of).unwrap_or_default()
    }

    /// The box a screen reader computes for a node: the transforms of its ancestors and its own, applied to its bounds.
    pub(super) fn screen_box(&self, s: &Snap, id: NodeId) -> Option<AkRect> {
        let b = self.nodes.get(&id)?.bounds()?;
        let mut chain = vec![id];
        let mut at = id;
        while let Some(p) = s.parent.get(&at) {
            chain.push(*p);
            at = *p;
        }
        let mut t = Affine::IDENTITY;
        for n in chain.iter().rev() {
            if let Some(a) = self.nodes.get(n).and_then(|n| n.transform()) {
                t *= *a;
            }
        }
        Some(t.transform_rect_bbox(b))
    }

    /// The tree as compared by TR2 and TR3 (see the header): one line per node in reading order.
    pub(super) fn canonical(&self) -> Vec<String> {
        let s = self.snap();
        s.order
            .iter()
            .map(|id| {
                let n = &self.nodes[id];
                let b = self.screen_box(&s, *id).map(|r| format!("{:.0},{:.0},{:.0},{:.0}", r.x0, r.y0, r.x1, r.y1));
                let short = |o: Option<&str>| o.map(|t| t.chars().take(400).collect::<String>());
                format!(
                    "{:?} label={:?} value={:?} description={:?} live={:?} children={} box={:?}{}",
                    n.role(),
                    short(n.label()),
                    short(n.value()),
                    short(n.description()),
                    n.live(),
                    n.children().len(),
                    b,
                    if Some(*id) == self.focus { " <- focus" } else { "" }
                )
            })
            .collect()
    }

    /// The first node in reading order with `role` (any, when `None`) whose text or label is `name`.
    pub(super) fn find(&self, s: &Snap, role: Option<Role>, name: &str) -> Option<NodeId> {
        s.order.iter().copied().find(|id| {
            let n = &self.nodes[id];
            role.is_none_or(|r| n.role() == r) && (n.label() == Some(name) || n.value() == Some(name))
        })
    }

    pub(super) fn dump(&self) -> String {
        let s = self.snap();
        s.order
            .iter()
            .take(120)
            .map(|id| {
                let n = &self.nodes[id];
                let short = |t: String| t.chars().take(90).collect::<String>();
                format!("{id:?} {:?} {:?} live={:?}{}", n.role(), short(text_of(n)), n.live(), if Some(*id) == self.focus { " <- focus" } else { "" })
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// The nodes reachable from the root, in reading order.
#[derive(Default)]
pub(super) struct Snap {
    pub(super) order: Vec<NodeId>,
    pub(super) pos: HashMap<NodeId, usize>,
    pub(super) parent: HashMap<NodeId, NodeId>,
}

impl Snap {
    pub(super) fn is_under(&self, id: NodeId, ancestor: NodeId) -> bool {
        let mut at = id;
        while let Some(p) = self.parent.get(&at) {
            if *p == ancestor {
                return true;
            }
            at = *p;
        }
        false
    }
}

pub(super) fn text_of(n: &Node) -> String {
    n.value().or(n.label()).unwrap_or_default().to_string()
}

pub(super) fn no_space(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// A piece's characters, its line break at its end not counted.
pub(super) fn piece_len(s: &str) -> usize {
    s.trim_end_matches(['\n', '\r']).chars().count()
}

/// The first difference between two readings of the tree, for a message.
pub(super) fn first_difference(a: &[String], b: &[String]) -> Option<String> {
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (a.get(i), b.get(i));
        if x != y {
            return Some(format!("node {i} in reading order:\n  through the seam: {x:?}\n  full build:       {y:?}"));
        }
    }
    None
}

// ======================================================================= a long text, as held

/// A long text as the tree holds it (see the header): its node, its pieces in order, TR7's sentence, the edge lines.
pub(super) struct Part {
    pub(super) node: NodeId,
    pub(super) pieces: Vec<NodeId>,
    pub(super) texts: Vec<String>,
    /// TR7's sentence, and the node that says it.
    pub(super) sentence: Option<(NodeId, String)>,
    /// How many nodes say a sentence of TR7 anywhere in the tree.
    pub(super) sentences: usize,
    /// The node next before the first piece says « More text comes before: Page Up. ».
    pub(super) before_line: bool,
    /// The node next after the last piece says « More text follows: Page Down. ».
    pub(super) after_line: bool,
    /// How many nodes say an edge line anywhere in the tree (each of the two counted).
    pub(super) edge_lines: usize,
}

impl Part {
    /// The characters held, line breaks not counted.
    pub(super) fn held_chars(&self) -> usize {
        self.texts.iter().map(|t| t.chars().filter(|c| *c != '\n' && *c != '\r').count()).sum()
    }
}

fn is_tree_line(s: &str) -> bool {
    let t = s.trim();
    t.starts_with(SENTENCE_START) || t == FOLLOWS || t == COMES_BEFORE
}

/// The long text whose pieces' texts `mark` recognises, as the reader holds it; `None` when no node holds such a
/// text.
pub(super) fn read_part(r: &Reader, s: &Snap, mark: &dyn Fn(&str) -> bool) -> Option<Part> {
    // A piece is a leaf: the text's node may carry the text too, but it has children.
    let first = s.order.iter().copied().find(|id| mark(&r.text(*id)) && s.parent.contains_key(id) && r.node(*id).is_some_and(|n| n.children().is_empty()))?;
    let node = s.parent[&first];
    let n = r.node(node)?;
    let pieces: Vec<NodeId> = n.children().iter().copied().filter(|c| r.node(*c).is_some() && !is_tree_line(&r.text(*c))).collect();
    let texts: Vec<String> = pieces.iter().map(|c| r.text(*c)).collect();
    let says = |id: NodeId| -> Option<String> {
        let n = r.node(id)?;
        [n.label(), n.value(), n.description()].into_iter().flatten().find(|t| t.trim().starts_with(SENTENCE_START)).map(|t| t.trim().to_string())
    };
    let mut sentences = 0;
    let mut sentence = None;
    let mut edge_lines = 0;
    let first_pos = pieces.first().and_then(|p| s.pos.get(p)).copied();
    for id in &s.order {
        if let Some(t) = says(*id) {
            sentences += 1;
            let placed = *id == node || (s.is_under(*id, node) && first_pos.is_some_and(|f| s.pos[id] < f));
            if placed && sentence.is_none() {
                sentence = Some((*id, t));
            }
        }
        let t = r.text(*id);
        if t.trim() == FOLLOWS || t.trim() == COMES_BEFORE {
            edge_lines += 1;
        }
    }
    let before_line = first_pos.is_some_and(|f| f > 0 && r.text(s.order[f - 1]).trim() == COMES_BEFORE);
    let after_line = pieces.last().is_some_and(|last| {
        let lp = s.pos[last];
        s.order.iter().skip(lp + 1).find(|id| !s.is_under(**id, *last)).is_some_and(|id| r.text(*id).trim() == FOLLOWS)
    });
    Some(Part { node, pieces, texts, sentence, sentences, before_line, after_line, edge_lines })
}

// ======================================================================= the documents

/// A paragraph of exactly 99 characters, numbered `n` (from 1): « P0000123 » and words.
pub(super) fn paragraph(n: usize) -> String {
    let mut s = format!("P{n:07} of the long field notes, written to be read through a screen reader, line after line");
    while s.len() < 99 {
        s.push_str(" more");
    }
    s.truncate(99);
    s
}

/// The number of a document's paragraph at the start of a piece, if the piece starts one.
pub(super) fn par_no(s: &str) -> Option<usize> {
    let t = s.strip_prefix('P')?;
    let d = t.get(0..7)?;
    if !d.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    d.parse().ok()
}

/// `n` paragraphs of 99 characters, joined by line breaks: `n * 100 - 1` characters.
pub(super) fn doc_text(n: usize) -> String {
    (1..=n).map(paragraph).collect::<Vec<_>>().join("\n")
}

/// A shell with one lane, and what must live as long as it.
pub(super) struct Fx {
    pub(super) l: L,
    keep: Vec<Box<dyn Any>>,
}

impl Drop for Fx {
    fn drop(&mut self) {
        shut_runtime(&mut self.l.app);
    }
}

impl Fx {
    pub(super) fn app(&mut self) -> &mut App {
        &mut self.l.app
    }
}

pub(super) const DOC_BOUNDS: Rect = Rect::new(60.0, 30.0, 900.0, 740.0);

fn fx(what: &str) -> Fx {
    static N: AtomicUsize = AtomicUsize::new(0);
    let n = N.fetch_add(1, Ordering::Relaxed);
    let l = lanes(&format!("c-tree-{what}-{n}"), 1);
    Fx { l, keep: Vec::new() }
}

/// A shell with a document of `text` titled `title` open on top at `DOC_BOUNDS`; no frame drawn yet.
fn doc_open(what: &str, title: &str, text: &str) -> Fx {
    let mut f = fx(what);
    let docs = f.l.docs();
    let id = f.l.app.rt.block_on(docs.create(new_user_document(title, &f.l.threads[0], text))).expect("setup: the document is created").id;
    f.l.app.load_workspace_now();
    let ci = f.l.app.cards.iter().position(|c| c.id == id).expect("setup: its card");
    f.l.app.open_doc_window(ci);
    assert!(matches!(f.l.app.windows.last().map(|w| &w.content), Some(WindowContent::Doc(_))), "setup: the document opens on top");
    let i = f.l.app.windows.len() - 1;
    f.l.app.windows[i].bounds = DOC_BOUNDS;
    f.l.app.scale = 1.0;
    f.l.app.ui_scale = 1.0;
    f.l.app.test_view = Some((W, H));
    f
}

pub(super) fn pane(app: &mut App) -> &mut super::editor_v2::EditorPane {
    let i = app.windows.iter().rposition(|w| matches!(w.content, WindowContent::Doc(_))).expect("a document window");
    match &mut app.windows[i].content {
        WindowContent::Doc(d) => d.editor_pane_mut().expect("the document window holds the editor"),
        _ => unreachable!(),
    }
}

/// The document's text as the editor holds it.
fn doc_now(app: &mut App) -> String {
    pane(app).editor.document().blocks().iter().map(|b| b.text_str().to_string()).collect::<Vec<_>>().join("\n")
}

/// Puts the body's caret `at` bytes into the text that starts with `marker`.
fn caret_at_marker(app: &mut App, marker: &str, at: usize) {
    let p = pane(app);
    let (block, offset) = p
        .editor
        .document()
        .blocks()
        .iter()
        .find_map(|b| b.text_str().find(marker).map(|i| (b.id(), i + at)))
        .unwrap_or_else(|| panic!("setup: the document holds « {marker} »"));
    p.editor.set_selection(sovereign_editor::Selection::caret(sovereign_editor::Position { block, offset }));
}

/// Where the editor draws its caret, on the screen: its centre and height.
fn caret_drawn(app: &mut App) -> (f64, f64, f64) {
    let p = pane(app);
    let area = p.editor_rect;
    let c = p.editor.caret_rect().expect("the editor draws a caret");
    (area.x0 + (c.x0 + c.x1) * 0.5, area.y0 + (c.y0 + c.y1) * 0.5, c.y1 - c.y0)
}

fn inside(r: &AkRect, x: f64, y: f64, slack: f64) -> bool {
    x >= r.x0 - slack && x <= r.x1 + slack && y >= r.y0 - slack && y <= r.y1 + slack
}

// ======================================================================= the gestures

/// A key as `window_event` hands it, with its modifiers; no frame after.
pub(super) fn key(app: &mut App, k: Key, mods: ModifiersState) {
    let text: Option<String> = match &k {
        Key::Character(c) if !mods.control_key() => Some(c.to_string()),
        Key::Named(NamedKey::Enter) => Some("\r".to_string()),
        Key::Named(NamedKey::Space) => Some(" ".to_string()),
        _ => None,
    };
    editor_v2::set_modifiers(mods);
    app.mods = mods;
    app.ctrl_down = mods.control_key();
    app.key_pressed(&k, text.as_deref(), mods);
    app.mods = ModifiersState::empty();
    app.ctrl_down = false;
    editor_v2::set_modifiers(ModifiersState::empty());
}

pub(super) fn named(app: &mut App, k: NamedKey) {
    key(app, Key::Named(k), ModifiersState::empty());
}

pub(super) fn ctrl(app: &mut App, k: NamedKey) {
    key(app, Key::Named(k), ModifiersState::CONTROL);
}

/// The wheel turned `lines` lines down (negative: up) at `(x, y)`.
pub(super) fn wheel_at(app: &mut App, x: f64, y: f64, lines: f64) {
    app.cursor = (x, y);
    app.wheel_turned(0.0, -lines);
}

pub(super) fn sr(app: &mut App, id: NodeId, action: Action) {
    app.a11y_action(ActionRequest { action, target_tree: TreeId::ROOT, target_node: id, data: None });
}

fn chat_mut(app: &mut App) -> &mut crate::panels::ChatPanel {
    app.windows
        .iter_mut()
        .find_map(|w| match &mut w.content {
            WindowContent::Chat(c) => Some(c),
            _ => None,
        })
        .expect("the chat is open")
}

const ASKED: &str = "What did I write about the orchard?";
const ANSWERED: &str = "You wrote two notes about the orchard last week.";
const REPLY_BEFORE: &str = "The first one is called Pruning in March.";
const REPLY_AFTER: &str = "The second one is called Apples in October.";

fn open_chat(app: &mut App) {
    app.focus_or_toggle(WindowKind::Chat);
    let c = chat_mut(app);
    c.msgs = vec![ChatMsg { role: ChatRole::User, text: ASKED.into() }, ChatMsg { role: ChatRole::Assistant, text: ANSWERED.into() }];
    c.pending = false;
}

/// The desktop of TR1 to TR3: a document of forty paragraphs open, the Chat on top of it.
fn desk(what: &str) -> Fx {
    let mut f = doc_open(what, "Field notes", &doc_text(40));
    open_chat(f.app());
    let i = f.l.app.windows.len() - 1;
    f.l.app.windows[i].bounds = Rect::new(700.0, 200.0, 1200.0, 700.0);
    f
}

fn top_is_doc(app: &App) -> bool {
    matches!(app.windows.last().map(|w| &w.content), Some(WindowContent::Doc(_)))
}

/// A click (a press and its release) on the document window's header, where the Chat does not cover it.
fn click_doc_header(app: &mut App) {
    let b = DOC_BOUNDS;
    let (x, y) = (b.x0 + 120.0, b.y0 + 10.0);
    app.cursor = (x, y);
    app.pointer_pressed(x, y);
    app.pointer_released(x, y);
}

fn drawn_now(app: &mut App, reader: &mut Reader, on: bool) -> Vec<(String, [i64; 4])> {
    let _ = take_drawn();
    let f = reader.frame(app, on);
    if !on {
        assert!(f.updates.is_empty() && f.builds == 0, "TR1: a frame without a screen reader builds no tree and sends nothing");
    }
    let mut v: Vec<(String, [i64; 4])> = take_drawn()
        .into_iter()
        .map(|d: DrawnText| (d.text, [d.rect.x0, d.rect.y0, d.rect.x1, d.rect.y1].map(|x| (x * 2.0).round() as i64)))
        .collect();
    v.sort();
    v
}

// ======================================================================= TR1

/// TR1, the desktop's documents and the Chat: a hundred frames without a screen reader build the tree zero times,
/// build no piece, and send nothing; between them a reply received, a click and keys typed do what they did (the
/// reply in the Chat and drawn, the document on top, its text changed); what is drawn is the same with a screen
/// reader running as without one.
#[test]
fn tr1_documents_and_the_chat_without_a_screen_reader_build_no_tree_and_draw_as_before() {
    let mut f = desk("tr1");
    let mut r = Reader::new();
    let before = doc_now(f.app());
    let mut builds = 0;
    let mut pieces = 0;
    let mut sent = 0;
    for k in 0..100 {
        match k {
            20 => chat_mut(f.app()).msgs.push(ChatMsg { role: ChatRole::Assistant, text: REPLY_BEFORE.into() }),
            40 => click_doc_header(f.app()),
            60 => {
                caret_at_marker(f.app(), "P0000003", 8);
                for c in ["x", "y", "z"] {
                    key(f.app(), Key::Character(c.into()), ModifiersState::empty());
                }
            }
            _ => {}
        }
        let fr = r.frame(f.app(), false);
        builds += fr.builds;
        pieces += fr.pieces;
        sent += fr.updates.len();
    }
    assert_eq!(builds, 0, "TR1: « while no assistive technology has asked the window for its tree, a frame builds none of it »: 100 frames built it {builds} times");
    assert_eq!(pieces, 0, "TR1: 100 frames without a screen reader built {pieces} pieces of a long text");
    assert_eq!(sent, 0, "TR1: 100 frames without a screen reader gave the adapter {sent} updates");
    assert!(chat_mut(f.app()).msgs.iter().any(|m| m.text == REPLY_BEFORE), "TR1: the reply received is in the Chat");
    assert!(top_is_doc(f.app()), "TR1: « what a click does [is] unchanged »: the click on the document's header brought it on top");
    let after = doc_now(f.app());
    assert!(after.contains("P0000003xyz") || (after != before && after.contains("xyz")), "TR1: the keys typed into the document are in its text");
    // What is drawn: the same frame without, with, then without a screen reader.
    let a = drawn_now(f.app(), &mut r, false);
    let b = drawn_now(f.app(), &mut r, true);
    let c = drawn_now(f.app(), &mut r, false);
    assert!(!a.is_empty(), "setup: the frame draws texts");
    assert_eq!(a, b, "TR1: « what is drawn […] unchanged »: a frame with a screen reader draws what a frame without one draws");
    assert_eq!(a, c, "TR1: « what is drawn […] unchanged »: a frame without a screen reader, after one with it, draws the same");
}

// ======================================================================= TR2

/// TR2, the Chat: a screen reader runs while the Chat is on top, stops; a reply arrives and frames pass without it;
/// it starts again. The first frame after the start gives the whole tree, the reply in it, heard neither then nor in
/// the frames after, and its node carries no live setting; a toast that appears after the start is heard once.
#[test]
fn tr2_a_screen_reader_that_starts_hears_nothing_of_the_reply_received_before_and_the_toast_after_once() {
    let mut f = desk("tr2-chat");
    let mut r = Reader::new();
    r.frames(f.app(), 5);
    assert!(!top_is_doc(f.app()), "setup: the Chat is on top");
    for _ in 0..3 {
        r.frame(f.app(), false);
    }
    chat_mut(f.app()).msgs.push(ChatMsg { role: ChatRole::Assistant, text: REPLY_BEFORE.into() });
    for _ in 0..20 {
        let fr = r.frame(f.app(), false);
        assert!(fr.updates.is_empty() && fr.builds == 0, "TR1: a frame after the screen reader stopped builds no tree and sends nothing");
    }
    let heard_before = r.heard.len();
    let fr = r.frame(f.app(), true);
    assert!(!fr.updates.is_empty(), "TR2: the first frame after a screen reader asks gives it the tree");
    assert!(fr.builds > 0, "TR2: the first frame after a screen reader asks builds the tree (the seam's count of builds is 0)");
    let s = r.snap();
    let reply = format!("Assistant: {REPLY_BEFORE}");
    let node = s
        .order
        .iter()
        .copied()
        .find(|id| r.text(*id).contains(REPLY_BEFORE))
        .unwrap_or_else(|| panic!("TR2: the tree at the start holds the reply received before it:\n{}", r.dump()));
    let live = r.node(node).and_then(|n| n.live()).unwrap_or(Live::Off);
    assert_eq!(
        live,
        Live::Off,
        "TR2: « what appeared before it started is in the tree and raises no announcement of its own »: the reply received while no screen reader ran carries the live setting {live:?} at the start"
    );
    r.frames(f.app(), 10);
    let about: Vec<&Said> = r.heard[heard_before..].iter().filter(|h| h.name.contains(REPLY_BEFORE)).collect();
    assert!(about.is_empty(), "TR2: the reply received before the start is not announced: heard {about:?} (« {reply} »)");
    // A toast after the start: heard once.
    f.app().delete_notice = Some(crate::delete_notice::DeleteNotice::new("document:ctreetoast".into(), std::time::Instant::now()));
    let toast = f.app().delete_notice.as_ref().unwrap().text();
    let at = r.heard.len();
    r.frames(f.app(), 10);
    let hits = r.heard[at..].iter().filter(|h| h.name == toast).count();
    assert_eq!(hits, 1, "TR2: « what appears after is announced once »: the toast « {toast} » heard {hits} times over ten frames: {:?}", &r.heard[at..]);
    // A reply after the start, the Chat on top: heard once (SY1, as before).
    chat_mut(f.app()).msgs.push(ChatMsg { role: ChatRole::Assistant, text: REPLY_AFTER.into() });
    let at = r.heard.len();
    r.frames(f.app(), 10);
    let hits = r.heard[at..].iter().filter(|h| h.name.contains(REPLY_AFTER)).count();
    assert_eq!(hits, 1, "TR2: a reply received after the start is announced once (SY1): heard {hits} times: {:?}", &r.heard[at..]);
}

/// TR2, a stop then a start: the start's first frame gives the whole tree, the document's editor included, as a full
/// build of the same shell gives it; a stop, frames without the screen reader, and a start again give it whole again.
#[test]
fn tr2_a_stop_then_a_start_sends_the_whole_tree_again_the_documents_editor_included() {
    let mut a = doc_open("tr2-again-a", "Field notes", &doc_text(40));
    let mut b = doc_open("tr2-again-b", "Field notes", &doc_text(40));
    let mut ra = Reader::new();
    let mut rb = Reader::new();
    for _ in 0..30 {
        ra.frame(a.app(), false);
        rb.full_build_frame(b.app());
    }
    ra.frame(a.app(), true);
    rb.full_build_frame(b.app());
    let (ca, cb) = (ra.canonical(), rb.canonical());
    assert!(
        ca.iter().any(|l| l.starts_with("TextRun")) && ca.iter().any(|l| l.contains("P0000001")),
        "TR2: the start's first frame gives the document's editor, its text and runs:\n{}",
        ra.dump()
    );
    if let Some(d) = first_difference(&ca, &cb) {
        panic!("TR2: « the first frame after it asks gives it the tree a v0.0.14 frame would give at that moment »: it differs from a full build of the same shell at {d}");
    }
    // Stop, frames without it, start again.
    for _ in 0..10 {
        ra.frame(a.app(), false);
        rb.full_build_frame(b.app());
    }
    let fr = ra.frame(a.app(), true);
    rb.full_build_frame(b.app());
    assert!(fr.updates.first().is_some_and(|u| u.tree.is_some()), "TR2: a start after a stop sends the tree again, from its root");
    let (ca2, cb2) = (ra.canonical(), rb.canonical());
    if let Some(d) = first_difference(&ca2, &cb2) {
        panic!("TR2: « a screen reader that stops, then starts again, receives the whole tree again »: what it receives differs from a full build at {d}");
    }
    assert_eq!(ca, ca2, "TR2: with nothing changed, the tree received at the second start is the tree received at the first");
}

// ======================================================================= TR3

/// The two twins of TR3, moved the same way.
struct Twins {
    a: Fx,
    ra: Reader,
    b: Fx,
    rb: Reader,
}

impl Twins {
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.ra.frame(self.a.app(), true);
            self.rb.full_build_frame(self.b.app());
        }
    }
    fn both(&mut self, g: &dyn Fn(&mut App)) {
        g(self.a.app());
        g(self.b.app());
    }
    fn same(&mut self, step: &str) {
        let (ca, cb) = (self.ra.canonical(), self.rb.canonical());
        if let Some(d) = first_difference(&ca, &cb) {
            panic!("TR3: « TR1 and TR2 change nothing of what a screen reader receives while it runs »: after {step}, the tree received through the seam differs from a full build's at {d}");
        }
        let (ha, hb): (Vec<&str>, Vec<&str>) =
            (self.ra.heard.iter().map(|h| h.name.as_str()).collect(), self.rb.heard.iter().map(|h| h.name.as_str()).collect());
        assert_eq!(ha, hb, "TR3: after {step}, what a screen reader hears through the seam is what it hears from a full build");
    }
    /// A screen reader's action on the `k`-th node in reading order that supports it, in both twins.
    fn act_nth(&mut self, action: Action, k: usize) -> bool {
        let pick = |r: &Reader| {
            let s = r.snap();
            s.order.iter().copied().filter(|id| r.node(*id).is_some_and(|n| n.supports_action(action))).nth(k)
        };
        match (pick(&self.ra), pick(&self.rb)) {
            (Some(x), Some(y)) => {
                sr(self.a.app(), x, action);
                sr(self.b.app(), y, action);
                true
            }
            (None, None) => false,
            (x, y) => panic!("TR3: the two trees differ in their nodes that support {action:?} ({x:?}, {y:?})"),
        }
    }
}

/// TR3: with a screen reader running at every frame, what it receives through the seam is what a full build of a
/// twin shell gives, frame after frame, and what it hears is the same; its actions (Focus on every node that takes
/// it, a « scroll into view » on the document's last run) and the keys, a click, a reply and a toast do the same in
/// both.
#[test]
fn tr3_while_a_screen_reader_runs_it_receives_what_a_full_build_gives_and_its_actions_do_the_same() {
    let mut t = Twins { a: desk("tr3-a"), ra: Reader::new(), b: desk("tr3-b"), rb: Reader::new() };
    t.frames(3);
    t.same("the first frames");
    t.both(&|app| chat_mut(app).msgs.push(ChatMsg { role: ChatRole::Assistant, text: REPLY_AFTER.into() }));
    t.frames(3);
    t.same("a reply received");
    t.both(&|app| app.delete_notice = Some(crate::delete_notice::DeleteNotice::new("document:ctreetwin".into(), std::time::Instant::now())));
    t.frames(3);
    t.same("a toast");
    t.both(&click_doc_header);
    t.frames(3);
    t.same("a click on the document's header");
    t.both(&|app| {
        caret_at_marker(app, "P0000002", 4);
        key(app, Key::Character("q".into()), ModifiersState::empty());
        named(app, NamedKey::ArrowDown);
        named(app, NamedKey::PageDown);
    });
    t.frames(3);
    t.same("keys in the document");
    for k in 0..16 {
        if !t.act_nth(Action::Focus, k) {
            break;
        }
        t.frames(2);
        t.same(&format!("a screen reader's Focus on the node {k} that takes it"));
    }
    let last = |r: &Reader| {
        let s = r.snap();
        s.order.iter().copied().rfind(|id| r.node(*id).is_some_and(|n| n.role() == Role::TextRun && n.supports_action(Action::ScrollIntoView)))
    };
    let (x, y) = (last(&t.ra), last(&t.rb));
    let (x, y) = (x.expect("setup: the document's runs take « scroll into view »"), y.expect("setup: the twin's runs take « scroll into view »"));
    sr(t.a.app(), x, Action::ScrollIntoView);
    sr(t.b.app(), y, Action::ScrollIntoView);
    t.frames(3);
    t.same("a screen reader's « scroll into view » on the document's last run");
}

// ======================================================================= TR4 and TR5, a document

/// The document of TR4 and TR5: 300 paragraphs of 99 characters, the 150th replaced by one of 5,000 characters with
/// no space.
fn doc_300() -> String {
    let long: String = format!("P{:07}", 150) + &"abcdefghij".repeat(500)[..4992];
    (1..=300).map(|n| if n == 150 { long.clone() } else { paragraph(n) }).collect::<Vec<_>>().join("\n")
}

fn doc_mark(s: &str) -> bool {
    par_no(s).is_some()
}

/// The document's text whole in the tree, as TR4 says it: pieces in order, none longer than 1,000 characters, their
/// texts joined the text, no sentence and no edge line under the limit.
fn assert_whole(part: &Part, text: &str, when: &str) {
    let long: Vec<(usize, usize)> = part.texts.iter().enumerate().map(|(i, t)| (i, piece_len(t))).filter(|(_, l)| *l > PIECE_MAX).collect();
    assert!(long.is_empty(), "TR4: « no piece holds more » than 1,000 characters ({when}): pieces (index, characters) {long:?}");
    let joined: String = part.texts.concat();
    assert!(
        no_space(&joined) == no_space(text),
        "TR4: « their texts, joined, are the text as shown » ({when}): {} pieces hold {} characters (white space aside) against the text's {}",
        part.pieces.len(),
        no_space(&joined).len(),
        no_space(text).len()
    );
    assert!(part.sentences == 0 && part.edge_lines == 0, "TR7: « under the limit there is no sentence and no edge line » ({when}): {} sentences, {} edge lines", part.sentences, part.edge_lines);
}

/// TR4, a document under the limit: a text node whose children are its pieces, in order, a paragraph each and the
/// long one cut so that none holds more than 1,000 characters, their texts joined the text; each placed where it is
/// drawn (the caret inside it drawn inside its box); after the text was scrolled once to its end and back, a scroll
/// changes the text's node and none of its pieces.
#[test]
fn tr4_a_document_of_300_paragraphs_reaches_the_tree_in_pieces_placed_where_drawn() {
    let text = doc_300();
    assert!(text.chars().count() <= limit(), "setup: the document of TR4's test is under the limit ({} characters, the limit {})", text.chars().count(), limit());
    let mut f = doc_open("tr4-doc", "Pieces", &text);
    let mut r = Reader::new();
    r.frames(f.app(), 3);
    let s = r.snap();
    let part = read_part(&r, &s, &doc_mark).unwrap_or_else(|| panic!("TR4: the document's text is in the tree:\n{}", r.dump()));
    assert_whole(&part, &text, "the document opened");
    let long_pieces = part.texts.iter().filter(|t| t.starts_with("P0000150") || (!t.trim().is_empty() && par_no(t).is_none())).count();
    assert!(long_pieces >= 5, "TR4: the paragraph of 5,000 characters is cut in pieces of at most 1,000: {long_pieces} pieces hold it");
    // Each placed where it is drawn: the caret in the first paragraph, in the long one's third piece, in the tenth.
    let mut wrong = Vec::new();
    for (marker, at) in [("P0000001", 5), ("P0000150", 2_500), ("P0000010", 40)] {
        caret_at_marker(f.app(), marker, at);
        r.frames(f.app(), 2);
        let (x, y, h) = caret_drawn(f.app());
        let s = r.snap();
        let part = read_part(&r, &s, &doc_mark).expect("the document's text");
        let sel = r.node(part.node).and_then(|n| n.text_selection().map(|t| t.focus.node));
        match sel.filter(|p| part.pieces.contains(p)) {
            None => wrong.push(format!("the caret at « {marker} » + {at}: the text node's selection names no piece ({sel:?})")),
            Some(p) => match r.screen_box(&s, p) {
                None => wrong.push(format!("the caret's piece at « {marker} » + {at} carries no bounds")),
                Some(bx) if !inside(&bx, x, y, 1.0) || bx.y1 - bx.y0 > 40.0 * h => {
                    wrong.push(format!("the caret at « {marker} » + {at} is drawn at ({x:.0}, {y:.0}), outside its piece's box {bx:?}"))
                }
                _ => {}
            },
        }
    }
    assert!(wrong.is_empty(), "TR4: « the pieces are placed where they are drawn »:\n{}", wrong.join("\n"));
    // A scroll changes the text's node, not its pieces: the wheel once to the end and back, then a scroll.
    let area = pane(f.app()).editor_rect;
    let (cx, cy) = ((area.x0 + area.x1) * 0.5, (area.y0 + area.y1) * 0.5);
    // The units' heights settle as they are first laid out, and how many turns that takes follows the platform's
    // fonts: walk to the end and back (each way until the text's node stops moving) until a whole pass sends no
    // piece, at most eight passes, so that the measured scroll below has nothing left to settle (a piece that only moved
    // is sent again with its place, as decided on 2026-12-10).
    let mut settled = false;
    for _pass in 0..8 {
        let ids = {
            let s = r.snap();
            read_part(&r, &s, &doc_mark).map(|p| p.pieces).unwrap_or_default()
        };
        let mut sent_in_pass = 0usize;
        for lines in [20.0, -20.0] {
            let mut last: Option<String> = None;
            let mut still = 0;
            for _ in 0..400 {
                wheel_at(f.app(), cx, cy, lines);
                let fr = r.frame(f.app(), true);
                sent_in_pass += fr.updates.iter().flat_map(|u| u.nodes.iter()).filter(|(id, _)| ids.contains(id)).count();
                let s = r.snap();
                let at = read_part(&r, &s, &doc_mark).and_then(|p| r.node(p.node).and_then(|n| n.transform()).map(|t| format!("{t:?}")));
                if at == last {
                    still += 1;
                    if still >= 3 {
                        break;
                    }
                } else {
                    still = 0;
                    last = at;
                }
            }
        }
        if sent_in_pass == 0 {
            settled = true;
            break;
        }
    }
    assert!(settled, "setup: after eight passes to the document's end and back, a pass still sends pieces (its heights still settle)");
    r.frames(f.app(), 3);
    let s = r.snap();
    let before = read_part(&r, &s, &doc_mark).expect("the document's text");
    let pieces_before: Vec<(NodeId, String)> = before.pieces.iter().map(|p| (*p, format!("{:?}", r.node(*p)))).collect();
    let text_before = format!("{:?}", r.node(before.node).and_then(|n| n.transform()));
    wheel_at(f.app(), cx, cy, 6.0);
    let fr = r.frame(f.app(), true);
    r.frames(f.app(), 2);
    assert_eq!(fr.pieces, 0, "TR5: « a scroll under the limit builds none »: the wheel's frame built {} pieces", fr.pieces);
    let sent: usize = fr.updates.iter().flat_map(|u| u.nodes.iter()).filter(|(id, _)| before.pieces.contains(id)).count();
    assert_eq!(sent, 0, "TR4: « a scroll changes the text's node, not its pieces »: the wheel's frame sent {sent} pieces again");
    let s = r.snap();
    let after = read_part(&r, &s, &doc_mark).expect("the document's text");
    let pieces_after: Vec<(NodeId, String)> = after.pieces.iter().map(|p| (*p, format!("{:?}", r.node(*p)))).collect();
    assert!(pieces_before == pieces_after, "TR4: « a scroll changes the text's node, not its pieces »: the pieces' nodes changed with the wheel");
    let text_after = format!("{:?}", r.node(after.node).and_then(|n| n.transform()));
    assert_ne!(text_before, text_after, "TR4: the pieces are « moved by the text's scroll as a whole »: the wheel changed the text node's transform");
}

/// TR5, a document: after the first frame with a screen reader, ten frames with nothing changed build no piece and
/// send none; a character typed in one paragraph builds and sends that paragraph's pieces only.
#[test]
fn tr5_a_document_piece_is_built_once_and_sent_again_only_when_its_text_changes() {
    let text = doc_300();
    let mut f = doc_open("tr5-doc", "Pieces", &text);
    let mut r = Reader::new();
    let first = r.frame(f.app(), true);
    let s = r.snap();
    let part = read_part(&r, &s, &doc_mark).unwrap_or_else(|| panic!("the document's text is in the tree:\n{}", r.dump()));
    assert!(first.pieces >= part.pieces.len(), "TR5: the first frame builds the pieces it sends ({} built, {} in the tree)", first.pieces, part.pieces.len());
    r.frames(f.app(), 2);
    for k in 0..10 {
        let fr = r.frame(f.app(), true);
        let s = r.snap();
        let part = read_part(&r, &s, &doc_mark).expect("the document's text");
        let sent = fr.updates.iter().flat_map(|u| u.nodes.iter()).filter(|(id, _)| part.pieces.contains(id)).count();
        assert!(
            fr.pieces == 0 && sent == 0,
            "TR5: « a frame that changes nothing in a text builds none of its pieces »: frame {} with nothing changed built {} pieces and sent {sent}",
            k + 1,
            fr.pieces
        );
    }
    // A character typed in paragraph 200.
    caret_at_marker(f.app(), "P0000200", 20);
    r.frames(f.app(), 2);
    key(f.app(), Key::Character("k".into()), ModifiersState::empty());
    let fr = r.frame(f.app(), true);
    let s = r.snap();
    let part = read_part(&r, &s, &doc_mark).expect("the document's text");
    let new_par = doc_now(f.app()).lines().find(|l| l.starts_with("P0000200")).map(str::to_string).expect("paragraph 200");
    assert!(new_par.contains('k'), "setup: the key typed is in paragraph 200");
    let sent: Vec<String> =
        fr.updates.iter().flat_map(|u| u.nodes.iter()).filter(|(id, _)| part.pieces.contains(id)).map(|(_, n)| text_of(n)).collect();
    let foreign: Vec<&String> = sent.iter().filter(|t| !t.trim().is_empty() && !new_par.contains(t.trim_end_matches(['\n', '\r']))).collect();
    assert!(
        !sent.is_empty() && foreign.is_empty(),
        "TR5: « typing in one paragraph sends that piece only »: the frame sent {} pieces, {} of them not of paragraph 200: {:?}",
        sent.len(),
        foreign.len(),
        foreign.iter().map(|t| t.chars().take(30).collect::<String>()).collect::<Vec<_>>()
    );
    assert!(fr.pieces <= 1, "TR5: « the tree's work for a text follows what changed in it »: a character typed in a paragraph of 99 characters built {} pieces", fr.pieces);
}

// ======================================================================= TR6 and TR7, a document past the limit

/// A document held in part, at one step: the part near the view (its first and last paragraph, its last piece's
/// node), and the paragraphs held apart from it (the caret's, a selection's ends).
struct DocHeld {
    p0: usize,
    p1: usize,
    last: NodeId,
    apart: Vec<usize>,
}

/// What TR6 and TR7 ask of a document held in part, at one step (with the decision made by Claude Fable 5.2,
/// 2026-12-10, based on principles set by the project owner, 2026-11-14: past the limit the tree holds the part near
/// the view and, besides it, the caret's piece, and for a selection the pieces of its two ends, when they are away
/// from the part; nothing between; each in the text's order, beyond the edge line on its side).
struct DocWatch {
    all: usize,
    limit: usize,
    sentence_said: usize,
}

impl DocWatch {
    fn check(&mut self, app: &mut App, r: &Reader, why: &str) -> DocHeld {
        let s = r.snap();
        let part = read_part(r, &s, &doc_mark).unwrap_or_else(|| panic!("TR6 ({why}): the document's text node and its pieces are in the tree:\n{}", r.dump()));
        let nums: Vec<usize> = part.texts.iter().map(|t| par_no(t).unwrap_or(0)).collect();
        assert!(!nums.is_empty() && nums.iter().all(|x| *x > 0), "TR6 ({why}): pieces are held, each a paragraph of the text");
        assert!(nums.windows(2).all(|w| w[1] > w[0]), "TR6 ({why}): the pieces held are in the text's order");
        // The part: the pieces between the edge lines, in reading order; the others are held apart from it.
        let line_at = |words: &str| s.order.iter().position(|id| r.text(*id).trim() == words);
        let (before_at, follows_at) = (line_at(COMES_BEFORE), line_at(FOLLOWS));
        let inside = |p: &NodeId| {
            let at = s.pos[p];
            before_at.is_none_or(|b| at > b) && follows_at.is_none_or(|f| at < f)
        };
        let idx: Vec<usize> = (0..part.pieces.len()).filter(|i| inside(&part.pieces[*i])).collect();
        assert!(!idx.is_empty(), "TR6 ({why}): the part near the view holds pieces between its edge lines:\n{}", r.dump());
        let pnums: Vec<usize> = idx.iter().map(|i| nums[*i]).collect();
        assert!(pnums.windows(2).all(|w| w[1] == w[0] + 1), "TR6 ({why}): the part near the view is consecutive paragraphs, nothing missing between them");
        let (p0, p1) = (pnums[0], *pnums.last().unwrap());
        assert!(p1 - p0 + 1 < self.all, "TR6 ({why}): a text longer than the limit is held in part: paragraphs {p0} to {p1} of {}", self.all);
        let held: usize = idx.iter().map(|i| part.texts[*i].chars().filter(|c| *c != '\n' && *c != '\r').count()).sum();
        assert!(held <= self.limit + PIECE_MAX, "TR6 ({why}): « the text in the tree never longer than the limit and one piece »: {held} characters in the part, the limit {}", self.limit);
        // The caret and the selection in pieces held; held apart from the part, only they, nothing between.
        let sel = r.node(part.node).and_then(|n| n.text_selection().cloned()).unwrap_or_else(|| panic!("TR6 ({why}): the text node carries the caret's selection"));
        assert!(
            part.pieces.contains(&sel.focus.node) && part.pieces.contains(&sel.anchor.node),
            "TR6 ({why}): « the caret and the selection, in the editor, are always in a piece held »: the selection names {:?} and {:?}",
            sel.anchor.node,
            sel.focus.node
        );
        let apart_idx: Vec<usize> = (0..part.pieces.len()).filter(|i| !idx.contains(i)).collect();
        for i in &apart_idx {
            let id = part.pieces[*i];
            assert!(
                id == sel.focus.node || id == sel.anchor.node,
                "TR6 ({why}): besides the part near the view, only the caret's piece and a selection's two ends are held (« nothing between »): paragraph {} is held apart",
                nums[*i]
            );
            if nums[*i] < p0 {
                assert!(before_at.is_some_and(|b| s.pos[&id] < b), "TR6 ({why}): paragraph {}, held apart before the part, comes before « {COMES_BEFORE} »", nums[*i]);
            } else {
                assert!(follows_at.is_some_and(|f| s.pos[&id] > f), "TR6 ({why}): paragraph {}, held apart after the part, comes after « {FOLLOWS} »", nums[*i]);
            }
        }
        assert!(apart_idx.len() <= 2, "TR6 ({why}): at most the two ends of a selection are held apart: {}", apart_idx.len());
        let apart: Vec<usize> = apart_idx.iter().map(|i| nums[*i]).collect();
        // The pieces in view held: the part covers the editor's area.
        let area = pane(app).editor_rect;
        let boxes: Vec<AkRect> = idx.iter().filter_map(|i| r.screen_box(&s, part.pieces[*i])).collect();
        assert_eq!(boxes.len(), idx.len(), "TR4 ({why}): every piece of the part carries bounds");
        let (top, bottom) = (boxes.first().unwrap().y0, boxes.last().unwrap().y1);
        assert!(p0 == 1 || top <= area.y0 + 1.0, "TR6 ({why}): « the pieces in view » are held: the part's first (paragraph {p0}) begins at {top:.0}, below the editor's top {:.0}", area.y0);
        assert!(p1 == self.all || bottom >= area.y1 - 1.0, "TR6 ({why}): « the pieces in view » are held: the part's last (paragraph {p1}) ends at {bottom:.0}, above the editor's bottom {:.0}", area.y1);
        // The view in the middle, while the part touches neither end.
        if p0 > 1 && p1 < self.all {
            let in_view: Vec<usize> = boxes.iter().enumerate().filter(|(_, b)| b.y1 > area.y0 && b.y0 < area.y1).map(|(i, _)| i).collect();
            assert!(!in_view.is_empty(), "TR6 ({why}): a piece of the part is in view");
            let before = in_view[0];
            let after = boxes.len() - 1 - in_view[in_view.len() - 1];
            let both = before + after;
            assert!(before * 4 >= both && after * 4 >= both, "TR6 ({why}): « the view's pieces in its middle »: {before} pieces held before the view, {after} after");
        }
        // TR7: the sentence, in characters, of the part; the edge lines at the part's edges.
        let (_, said) = part.sentence.clone().unwrap_or_else(|| panic!("TR7 ({why}): while a text is held in part, its node says so before its pieces:\n{}", r.dump()));
        let (first, last, all) =
            sentence_numbers(&said, "characters").unwrap_or_else(|| panic!("TR7 ({why}): the sentence for a document, in characters, as the contract words it: « {said} »"));
        let total = self.all * 100 - 1;
        assert!(all == total || all == total + 1, "TR7 ({why}): {{all}} is the text's characters, {total}: « {said} »");
        assert_eq!(first, (p0 - 1) * 100 + 1, "TR7 ({why}): {{first}} is the part's first character, paragraph {p0}'s first: « {said} »");
        assert!(last == (p1 * 100).min(all) || last == p1 * 100 - 1, "TR7 ({why}): {{last}} is the part's last character, paragraph {p1}'s last: « {said} »");
        assert_eq!(part.sentences, 1, "TR7 ({why}): one sentence in the tree");
        let first_at = s.pos[&part.pieces[idx[0]]];
        let last_id = part.pieces[*idx.last().unwrap()];
        let next_after_last = s.order.iter().skip(s.pos[&last_id] + 1).position(|id| !s.is_under(*id, last_id)).map(|k| k + s.pos[&last_id] + 1);
        assert_eq!(
            before_at.is_some_and(|b| b + 1 == first_at),
            p0 > 1,
            "TR7 ({why}): « More text comes before: Page Up. » just before the part's first piece when text comes before (paragraph {p0})"
        );
        assert_eq!(
            follows_at.is_some() && follows_at == next_after_last,
            p1 < self.all,
            "TR7 ({why}): « More text follows: Page Down. » just after the part's last piece when text follows (paragraph {p1})"
        );
        assert_eq!(part.edge_lines, usize::from(p0 > 1) + usize::from(p1 < self.all), "TR7 ({why}): the edge lines only at the part's edges");
        DocHeld { p0, p1, last: last_id, apart }
    }

    /// Nothing of TR7 heard on a move; the sentence heard at most once over the test.
    fn after_move(&mut self, r: &Reader, heard_at: usize, why: &str) {
        for h in &r.heard[heard_at..] {
            assert!(h.name != FOLLOWS && h.name != COMES_BEFORE, "TR7 ({why}): the edge lines « are not announced by themselves »: heard « {} »", h.name);
            assert!(!h.name.contains(SENTENCE_START.trim()), "TR7 ({why}): the sentence « is said once when the text opens, not at each move »: heard « {} »", h.name);
        }
    }
}

/// A position `at` bytes into the paragraph numbered `n`.
fn at_paragraph(app: &mut App, n: usize, at: usize) -> sovereign_editor::Position {
    let marker = format!("P{n:07}");
    pane(app)
        .editor
        .document()
        .blocks()
        .iter()
        .find_map(|b| b.text_str().find(&marker).map(|i| sovereign_editor::Position { block: b.id(), offset: i + at }))
        .unwrap_or_else(|| panic!("setup: the document holds « {marker} »"))
}

/// TR6 and TR7, a document past the limit: held near the view, the view in the middle, the caret in a piece held;
/// the part follows Page Down and Page Up, the arrows, Ctrl+End and Ctrl+Home, the wheel, and a screen reader's
/// « scroll into view » on the last piece of the part, which brings it into view and moves the part on. After Ctrl+Home
/// the wheel takes the view more than a limit away from the caret: the caret's piece is still held, apart from the part,
/// before its edge line, nothing between. A selection whose two ends are both away from the view, longer than the part:
/// both ends' pieces held apart, nothing between. Its node says so before the part's pieces, in characters, with the
/// edge lines where text comes before or follows.
#[test]
fn tr6_tr7_a_document_past_the_limit_holds_the_part_near_the_view_and_follows_the_caret_the_keys_and_the_wheel() {
    let lim = limit();
    assert!(lim >= 100, "setup: the limit ({lim}) holds a paragraph of these tests");
    let n = (2 * lim) / 100 + 200;
    let mut f = doc_open("tr6-doc", "A long document", &doc_text(n));
    let mut r = Reader::new();
    let mut w = DocWatch { all: n, limit: lim, sentence_said: 0 };
    r.frames(f.app(), 3);
    let opened = w.check(f.app(), &r, "the document opened at its top");
    assert_eq!(opened.p0, 1, "TR6: opened at its top, the part held starts at the text's start");
    let step = |f: &mut Fx, r: &mut Reader, w: &mut DocWatch, g: &dyn Fn(&mut App), why: &str| -> DocHeld {
        let at = r.heard.len();
        g(f.app());
        r.frames(f.app(), 3);
        w.after_move(r, at, why);
        w.check(f.app(), r, why)
    };
    let mut after_pages = opened.p0;
    for k in 0..30 {
        after_pages = step(&mut f, &mut r, &mut w, &|a| named(a, NamedKey::PageDown), &format!("Page Down {}", k + 1)).p0;
    }
    for k in 0..10 {
        step(&mut f, &mut r, &mut w, &|a| named(a, NamedKey::ArrowDown), &format!("Down {}", k + 1));
    }
    let end = step(&mut f, &mut r, &mut w, &|a| ctrl(a, NamedKey::End), "Ctrl+End");
    assert_eq!(end.p1, n, "TR6: after Ctrl+End the part held reaches the text's end (the caret's piece held)");
    assert!(end.p0 > after_pages, "TR6: the part follows the caret to the end");
    for k in 0..10 {
        step(&mut f, &mut r, &mut w, &|a| named(a, NamedKey::PageUp), &format!("Page Up {} from the end", k + 1));
    }
    step(&mut f, &mut r, &mut w, &|a| named(a, NamedKey::ArrowUp), "Up");
    let home = step(&mut f, &mut r, &mut w, &|a| ctrl(a, NamedKey::Home), "Ctrl+Home");
    assert_eq!(home.p0, 1, "TR6: after Ctrl+Home the part held starts at the text's start");
    // The wheel, far down, the caret left at the text's start: the part follows the view, and once the view is more
    // than a limit away from the caret, the caret's piece is held apart (at most 4,000 turns, each read).
    let area = pane(f.app()).editor_rect;
    let (cx, cy) = ((area.x0 + area.x1) * 0.5, (area.y0 + area.y1) * 0.5);
    let far = lim / 100 + 2;
    let mut by_wheel = home;
    let mut left_start = false;
    for k in 0..4000 {
        by_wheel = step(&mut f, &mut r, &mut w, &|a| wheel_at(a, cx, cy, 200.0), &format!("the wheel, turn {}", k + 1));
        left_start |= by_wheel.p0 > 1;
        if by_wheel.p0 > far {
            break;
        }
    }
    assert!(left_start, "TR6: the part follows the wheel: it never left the text's start");
    assert!(by_wheel.p0 > far, "setup: the wheel took the part more than a limit ({far} paragraphs) away from the caret: it starts at {}", by_wheel.p0);
    assert_eq!(
        by_wheel.apart,
        vec![1],
        "TR6: « the caret […] always in a piece held »: the view more than a limit away, the caret's piece (paragraph 1) is held apart from the part, and nothing else"
    );
    // A selection whose two ends are both away from the view, longer than the part: paragraph 3 to paragraph n - 3.
    {
        let (a, b) = (at_paragraph(f.app(), 3, 10), at_paragraph(f.app(), n - 3, 10));
        pane(f.app()).editor.set_selection(sovereign_editor::Selection { anchor: a, focus: b });
    }
    let sel = step(&mut f, &mut r, &mut w, &|_| {}, "a selection from paragraph 3 to paragraph n - 3");
    // Setting it brings its focus into view; the wheel takes the view back up until neither end is in the part.
    let mut both_apart = sel;
    for k in 0..4000 {
        if both_apart.p0 > 3 && both_apart.p1 < n - 3 {
            break;
        }
        both_apart = step(&mut f, &mut r, &mut w, &|a| wheel_at(a, cx, cy, -200.0), &format!("the wheel up, the selection kept, turn {}", k + 1));
    }
    assert!(both_apart.p0 > 3 && both_apart.p1 < n - 3, "setup: the view between the selection's two ends, away from both: the part {}..{}", both_apart.p0, both_apart.p1);
    assert_eq!(
        both_apart.apart,
        vec![3, n - 3],
        "TR6: « the selection […] always in a piece held »: both ends' pieces held apart from the part (« a selection longer than the part is in the tree by its two ends »), nothing between"
    );
    // A screen reader's « scroll into view » on the last piece of the part.
    let mut lastp = both_apart.last;
    for k in 0..3 {
        let lastn = par_no(&r.text(lastp)).unwrap_or(0);
        let at = r.heard.len();
        sr(f.app(), lastp, Action::ScrollIntoView);
        r.frames(f.app(), 3);
        w.after_move(&r, at, "scroll into view");
        let s = r.snap();
        let bx = r.screen_box(&s, lastp);
        let area = pane(f.app()).editor_rect;
        assert!(
            bx.is_some_and(|b| b.y0 >= area.y0 - 1.0 && b.y1 <= area.y1 + 1.0),
            "TR6: « a screen reader's « scroll into view » on a piece held […] brings that piece into view »: paragraph {lastn}'s box {bx:?}, the editor's area {area:?}"
        );
        let held = w.check(f.app(), &r, &format!("scroll into view {}", k + 1));
        assert!(lastn == n || held.p1 > lastn, "TR6: after « scroll into view » on the part's last piece (paragraph {lastn}) the part moves on: it ends at {}", held.p1);
        lastp = held.last;
    }
    let said = r.heard.iter().filter(|h| h.name.contains(SENTENCE_START.trim())).count();
    assert!(said <= 1, "TR7: the sentence is said once, not at each move: heard {said} times");
}

// ======================================================================= TR8

/// TR8: the limit is read where the code holds it, a number of characters (greater than 0); a document of whole
/// paragraphs no longer than it is in the tree whole, with no sentence and no edge line; one a piece longer than the
/// limit and one more piece is held in part, and says so.
#[test]
fn tr8_the_limit_is_a_number_of_characters_a_text_at_it_is_whole_and_one_a_piece_past_it_is_held_in_part() {
    let lim = limit();
    assert!(lim > 0, "TR8: the limit is a number of characters greater than 0: {lim}");
    assert!(lim >= 100, "setup: the limit ({lim}) holds a paragraph of these tests");
    // At the limit: whole.
    let n = (lim + 1) / 100;
    let text = doc_text(n);
    assert!(text.chars().count() <= lim, "setup: the text at the limit is no longer than it");
    let mut f = doc_open("tr8-at", "At the limit", &text);
    let mut r = Reader::new();
    r.hearing = false;
    r.frames(f.app(), 3);
    let s = r.snap();
    let part = read_part(&r, &s, &doc_mark).unwrap_or_else(|| panic!("TR8: the document at the limit is in the tree:\n{}", r.dump()));
    assert_whole(&part, &text, "a document of whole paragraphs at most the limit long");
    drop(f);
    // A piece past it, and one more: held in part.
    let n = (lim + 2 * PIECE_MAX) / 100 + 2;
    let mut f = doc_open("tr8-past", "Past the limit", &doc_text(n));
    let mut r = Reader::new();
    r.hearing = false;
    r.frames(f.app(), 3);
    let s = r.snap();
    let part = read_part(&r, &s, &doc_mark).unwrap_or_else(|| panic!("TR8: the document past the limit is in the tree:\n{}", r.dump()));
    assert!(part.pieces.len() < n, "TR8: a text one piece past the limit is held in part: {} pieces of {n} paragraphs held", part.pieces.len());
    assert!(part.held_chars() <= lim + PIECE_MAX, "TR6: the part held is at most the limit and one piece: {} characters", part.held_chars());
    assert!(part.sentence.is_some(), "TR7: a text held in part says so before its pieces:\n{}", r.dump());
}

