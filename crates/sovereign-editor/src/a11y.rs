//! The editor's AccessKit tree (guarantee 10): a container holding one text
//! input whose text runs are the document's units, with the caret and the
//! selection as an AccessKit text selection. A password field exposes bullets
//! only.

use accesskit::{Action, Affine, Node, NodeId, Rect, Role, TextPosition, TextSelection, Tree, TreeId, TreeUpdate};
use unicode_segmentation::UnicodeSegmentation;

pub(crate) const ROOT_ID: NodeId = NodeId(1);
pub(crate) const TEXT_ID: NodeId = NodeId(2);
/// The run of an empty document.
pub(crate) const EMPTY_RUN_ID: NodeId = NodeId(3);
/// A document editor's title field (title contract T6), and its one run.
pub(crate) const TITLE_ID: NodeId = NodeId(4);
pub(crate) const TITLE_RUN_ID: NodeId = NodeId(5);
/// What the title field's empty value is announced as (T1).
pub(crate) const TITLE_PLACEHOLDER: &str = "Untitled";
/// Run ids are allocated from here on.
pub(crate) const RUN_BASE: u64 = 16;
/// C-TREE TR7: the lines at the edges of the part of a long text held.
pub(crate) const BEFORE_ID: NodeId = NodeId(6);
pub(crate) const AFTER_ID: NodeId = NodeId(7);
pub(crate) const MORE_BEFORE: &str = "More text comes before: Page Up.";
pub(crate) const MORE_FOLLOWS: &str = "More text follows: Page Down.";
/// The most characters of a piece (C-TREE TR4), its line break aside.
pub(crate) const PIECE_MAX: usize = 1_000;

/// A run's text cut into pieces of at most [`PIECE_MAX`] characters (C-TREE TR4), each cut at its last
/// white space where there is one, as an opened message's long line is drawn: the texts, joined, are
/// the run's. A run's closing line break stays with its last piece, outside the count.
pub(crate) fn pieces(text: &str) -> Vec<String> {
    let (body, nl) = match text.strip_suffix('\n') {
        Some(b) => (b, true),
        None => (text, false),
    };
    let mut out = Vec::new();
    let mut rest = body;
    while rest.chars().count() > PIECE_MAX {
        let end = rest.char_indices().nth(PIECE_MAX).map(|(b, _)| b).unwrap_or(rest.len());
        let cut = rest[..end].char_indices().rev().find(|(_, c)| c.is_whitespace()).map(|(b, c)| b + c.len_utf8()).filter(|b| *b > 0).unwrap_or(end);
        out.push(rest[..cut].to_string());
        rest = &rest[cut..];
    }
    out.push(rest.to_string());
    if nl {
        if let Some(last) = out.last_mut() {
            last.push('\n');
        }
    }
    out
}

/// One text run: the displayed text of a unit (and the line break after it).
pub(crate) struct Run {
    pub text: String,
    /// Length in bytes of each character (grapheme cluster; split when longer
    /// than 255 bytes).
    pub lens: Vec<u8>,
}

impl Run {
    pub(crate) fn new(text: String) -> Run {
        let mut lens = Vec::new();
        for g in text.graphemes(true) {
            if g.len() <= 255 {
                lens.push(g.len() as u8);
            } else {
                let mut acc = 0usize;
                for c in g.chars() {
                    if acc + c.len_utf8() > 255 {
                        lens.push(acc as u8);
                        acc = 0;
                    }
                    acc += c.len_utf8();
                }
                if acc > 0 {
                    lens.push(acc as u8);
                }
            }
        }
        Run { text, lens }
    }

    /// The character index of the boundary at or before byte `d`.
    pub(crate) fn char_index(&self, d: usize) -> usize {
        let mut at = 0usize;
        for (i, &l) in self.lens.iter().enumerate() {
            if at + l as usize > d {
                return i;
            }
            at += l as usize;
        }
        self.lens.len()
    }
}

/// The title field's nodes, when they are sent.
pub(crate) struct TitleNode<'a> {
    /// The title as shown (tokens as their labels).
    pub run: &'a Run,
    /// A field (editable) or, read-only, text (T7).
    pub editable: bool,
    /// (anchor, focus) characters into `run`.
    pub selection: (usize, usize),
}

pub(crate) struct TreeInput<'a> {
    pub tree_id: TreeId,
    pub role: Role,
    pub label: Option<&'a str>,
    pub read_only: bool,
    pub focused: bool,
    /// The text input's children, in order.
    pub children: Vec<NodeId>,
    /// Runs to send (all of them for a full tree; new ones for an update).
    pub runs: Vec<(NodeId, &'a Run)>,
    /// (run node, character) of the anchor and of the focus.
    pub selection: Option<((NodeId, usize), (NodeId, usize))>,
    /// A full tree (initial request) rather than an update.
    pub full: bool,
    /// The editor has a title field (a document editor).
    pub has_title: bool,
    /// The title's nodes to send (always in a full tree).
    pub title: Option<TitleNode<'a>>,
    /// The title field holds the caret.
    pub title_focused: bool,
    /// A document editor's places (ch. 12, C-READ RD2): where its nodes are drawn, so that a screen
    /// reader's highlight follows the reading. `None` for a field, whose host places it.
    pub places: Option<Places>,
    /// C-TREE TR7: while the text is held in part, the sentence that says so (the text node's
    /// description), and where among the children the edge lines go, when text comes before the part
    /// and follows it: a piece held apart from the part (the caret's, a selection's end) is beyond them.
    pub says: Option<String>,
    pub before: Option<usize>,
    pub after: Option<usize>,
}

/// Where a document editor's nodes are drawn, in the editor's coordinates (C-READ RD2).
pub(crate) struct Places {
    /// The title field, when its nodes are sent.
    pub title: Rect,
    /// The page's scroll of the body: the text node's transform from the document's coordinates (where
    /// its runs are placed) to the editor's.
    pub body_dy: f64,
    /// The body's part in view, in the document's coordinates.
    pub text: Rect,
    /// Each run sent, by its node: its place in the document's coordinates.
    pub runs: Vec<(NodeId, Rect)>,
}

pub(crate) fn build(input: TreeInput<'_>) -> TreeUpdate {
    let mut nodes = Vec::with_capacity(input.runs.len() + 2);
    if input.full {
        let mut root = Node::new(Role::GenericContainer);
        root.set_children(if input.has_title { vec![TITLE_ID, TEXT_ID] } else { vec![TEXT_ID] });
        nodes.push((ROOT_ID, root));
    }
    if let Some(t) = &input.title {
        let shown = t.run.text.as_str();
        let mut n = if t.editable {
            let mut n = Node::new(Role::TextInput);
            n.set_label("Title");
            n.set_value(shown);
            if shown.is_empty() {
                n.set_placeholder(TITLE_PLACEHOLDER);
            }
            n.add_action(Action::Focus);
            let (a, f) = t.selection;
            n.set_text_selection(TextSelection {
                anchor: TextPosition { node: TITLE_RUN_ID, character_index: a },
                focus: TextPosition { node: TITLE_RUN_ID, character_index: f },
            });
            n
        } else {
            // Read-only: the title is text, not a field (T7).
            let mut n = Node::new(Role::Heading);
            n.set_label(if shown.is_empty() { TITLE_PLACEHOLDER } else { shown });
            n
        };
        n.set_children(vec![TITLE_RUN_ID]);
        let mut r = Node::new(Role::TextRun);
        r.set_value(shown);
        r.set_character_lengths(t.run.lens.clone());
        if let Some(p) = &input.places {
            n.set_bounds(p.title);
            r.set_bounds(p.title);
        }
        nodes.push((TITLE_ID, n));
        nodes.push((TITLE_RUN_ID, r));
    }
    let mut text = Node::new(input.role);
    if let Some(l) = input.label {
        text.set_label(l);
    }
    if input.read_only {
        text.set_read_only();
    }
    text.add_action(Action::Focus);
    if let Some(p) = &input.places {
        // C-READ RD2, RD3: the runs are placed in the document's coordinates, moved by the page's scroll; a
        // run can be brought into view.
        text.set_transform(Affine::translate((0.0, p.body_dy)));
        text.set_bounds(p.text);
    }
    if let Some(says) = &input.says {
        text.set_description(says.clone());
    }
    let mut children = input.children;
    if let Some(at) = input.after {
        children.insert(at.min(children.len()), AFTER_ID);
        let mut n = Node::new(Role::Label);
        n.set_value(MORE_FOLLOWS);
        nodes.push((AFTER_ID, n));
    }
    if let Some(at) = input.before {
        children.insert(at.min(children.len()), BEFORE_ID);
        let mut n = Node::new(Role::Label);
        n.set_value(MORE_BEFORE);
        nodes.push((BEFORE_ID, n));
    }
    text.set_children(children);
    if let Some(((an, ac), (fnode, fc))) = input.selection {
        text.set_text_selection(TextSelection {
            anchor: TextPosition { node: an, character_index: ac },
            focus: TextPosition { node: fnode, character_index: fc },
        });
    }
    nodes.push((TEXT_ID, text));
    for (id, r) in input.runs {
        let mut n = Node::new(Role::TextRun);
        n.set_value(r.text.clone());
        n.set_character_lengths(r.lens.clone());
        if let Some(p) = &input.places {
            if let Some((_, b)) = p.runs.iter().find(|(i, _)| *i == id) {
                n.set_bounds(*b);
            }
            n.add_action(Action::ScrollIntoView);
        }
        nodes.push((id, n));
    }
    TreeUpdate {
        nodes,
        tree: input.full.then(|| Tree::new(ROOT_ID)),
        tree_id: input.tree_id,
        focus: match (input.focused, input.title_focused) {
            (true, true) => TITLE_ID,
            (true, false) => TEXT_ID,
            (false, _) => ROOT_ID,
        },
    }
}
