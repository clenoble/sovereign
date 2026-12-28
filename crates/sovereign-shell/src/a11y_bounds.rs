//! Spec ch. 12, C-SAY, SY4: every node the shell draws carries its bounds, the
//! rectangle where it is drawn, so that a screen reader's highlight follows.
//!
//! A frame records where each text is drawn, in the scene's (logical)
//! coordinates. When the tree is built, a node named by a text drawn in that
//! frame takes that text's rectangle; a node that holds others takes the union
//! of its own and theirs; a node whose words are not drawn carries none. The
//! root carries the scale from logical to physical pixels, as the scene does
//! when it is presented, so every bound below it stays in the scene's
//! coordinates.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use accesskit::{Node, NodeId, Rect as AkRect, Role};
use parley::{Layout, PositionedLayoutItem};
use vello::kurbo::{Affine, Rect};

use crate::text::Brush;

/// The texts of the layouts shaped are kept in two generations of at most this
/// many each. A layout shaped once and kept (a form's labels, a panel's title)
/// is drawn every frame without being shaped again, so drawing it brings its
/// text into the new generation: a layout drawn at least once per generation
/// keeps its text however long the session, and memory stays bounded.
const KEEP_SHAPED: usize = 8192;
/// Past this many texts drawn in one frame, the rest are not recorded.
const KEEP_DRAWN: usize = 16_384;

/// The two generations: texts shaped or drawn lately, and those before them.
#[derive(Default)]
struct Shaped {
    new: HashMap<u64, String>,
    old: HashMap<u64, String>,
}

impl Shaped {
    fn keep(&mut self, k: u64, text: String) {
        if self.new.len() >= KEEP_SHAPED {
            self.old = std::mem::take(&mut self.new);
        }
        self.new.insert(k, text);
    }

    /// The text of layout `k`, brought into the new generation if it was in
    /// the old one.
    fn find(&mut self, k: u64) -> Option<String> {
        if let Some(t) = self.new.get(&k) {
            return Some(t.clone());
        }
        let t = self.old.remove(&k)?;
        self.keep(k, t.clone());
        Some(t)
    }
}

thread_local! {
    static SHAPED: RefCell<Shaped> = RefCell::new(Shaped::default());
    static FRAME: RefCell<Vec<(String, Rect)>> = const { RefCell::new(Vec::new()) };
    static FIELDS: RefCell<Vec<(String, Rect)>> = const { RefCell::new(Vec::new()) };
}

/// A text field was drawn in the box `rect`, under the name a screen reader is
/// given for it. A field is drawn where its box is, not where its label is.
pub(crate) fn field(name: &str, rect: Rect) {
    FIELDS.with(|f| {
        let mut f = f.borrow_mut();
        if f.len() < KEEP_DRAWN {
            f.push((flat(name), rect));
        }
    });
}

/// What a layout was shaped into: the width it was broken at, its lines' text
/// ranges, and each run's size and glyphs.
fn key(layout: &Layout<Brush>) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    layout.layout_max_advance().to_bits().hash(&mut h);
    layout.len().hash(&mut h);
    for line in layout.lines() {
        line.text_range().hash(&mut h);
        for item in line.items() {
            if let PositionedLayoutItem::GlyphRun(gr) = item {
                gr.run().font_size().to_bits().hash(&mut h);
                gr.run().text_range().hash(&mut h);
                for g in gr.glyphs() {
                    g.id.hash(&mut h);
                }
            }
        }
    }
    h.finish()
}

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A layout was shaped from `text`.
pub(crate) fn shaped(layout: &Layout<Brush>, text: &str) {
    let k = key(layout);
    SHAPED.with(|m| m.borrow_mut().keep(k, text.to_string()));
}

/// A layout was drawn with `transform`.
pub(crate) fn drew(layout: &Layout<Brush>, transform: Affine) {
    let k = key(layout);
    let Some(text) = SHAPED.with(|m| m.borrow_mut().find(k)) else {
        return;
    };
    let text = flat(&text);
    if text.is_empty() {
        return;
    }
    let rect = transform.transform_rect_bbox(Rect::new(0.0, 0.0, layout.width() as f64, layout.height() as f64));
    FRAME.with(|f| {
        let mut f = f.borrow_mut();
        if f.len() < KEEP_DRAWN {
            f.push((text, rect));
        }
    });
}

/// Where the last frame drew `text` (its white space flattened), in the order drawn: SY4's record.
#[cfg(test)]
pub(crate) fn drawn(text: &str) -> Vec<Rect> {
    let want = flat(text);
    FRAME.with(|f| f.borrow().iter().filter(|(t, _)| *t == want).map(|(_, r)| *r).collect())
}

/// Where the last frame first drew `text` (its white space flattened): a node's place on the locked
/// screens' card, for a screen reader's « scroll into view » (C-READ RD3).
pub(crate) fn first_drawn(text: &str) -> Option<Rect> {
    let want = flat(text);
    FRAME.with(|f| f.borrow().iter().find(|(t, _)| *t == want).map(|(_, r)| *r))
}

/// A new frame starts: what the last one drew is forgotten.
pub(crate) fn new_frame() {
    FRAME.with(|f| f.borrow_mut().clear());
    FIELDS.with(|f| f.borrow_mut().clear());
}

/// What this frame drew, by its words, each place in the order drawn.
fn by_name(list: &'static std::thread::LocalKey<RefCell<Vec<(String, Rect)>>>) -> HashMap<String, Vec<Rect>> {
    let mut by_text: HashMap<String, Vec<Rect>> = HashMap::new();
    list.with(|f| {
        for (t, r) in f.borrow().iter() {
            by_text.entry(t.clone()).or_default().push(*r);
        }
    });
    by_text
}

/// The next place drawn under `name`: in order, the last one kept for any
/// further node of that name.
fn next(places: &mut HashMap<String, Vec<Rect>>, name: &str) -> Option<Rect> {
    let p = places.get_mut(name)?;
    match p.len() {
        0 => None,
        1 => Some(p[0]),
        _ => Some(p.remove(0)),
    }
}

fn ak(r: Rect) -> AkRect {
    AkRect { x0: r.x0, y0: r.y0, x1: r.x1, y1: r.y1 }
}

fn union(a: AkRect, b: AkRect) -> AkRect {
    AkRect { x0: a.x0.min(b.x0), y0: a.y0.min(b.y0), x1: a.x1.max(b.x1), y1: a.y1.max(b.y1) }
}

/// The words a screen reader is given for `n`: a label's value, any other
/// node's label.
fn spoken(n: &Node) -> String {
    let s = if n.role() == Role::Label { n.value().or(n.label()) } else { n.label().or(n.value()) };
    flat(s.unwrap_or(""))
}

/// Gives the nodes of `nodes` (the root first) their bounds from what this
/// frame drew, and the root the scale `total` from the scene's coordinates to
/// the window's physical pixels. A node that already carries bounds keeps
/// them.
pub(crate) fn place(nodes: &mut [(NodeId, Node)], total: f64) {
    let mut drawn = by_name(&FRAME);
    let mut fields = by_name(&FIELDS);
    // Where several places draw the same words, the nodes take them in order.
    let mut own: HashMap<NodeId, AkRect> = HashMap::new();
    for (id, n) in nodes.iter() {
        if n.bounds().is_some() {
            continue;
        }
        let name = spoken(n);
        if name.is_empty() {
            continue;
        }
        let is_field = matches!(n.role(), Role::TextInput | Role::PasswordInput | Role::MultilineTextInput);
        let r = if is_field { next(&mut fields, &name) } else { next(&mut drawn, &name) };
        if let Some(r) = r {
            own.insert(*id, ak(r));
        }
    }
    // A node that holds others is drawn where they are: the union, after its
    // children, of its own words and theirs.
    let index: HashMap<NodeId, usize> = nodes.iter().enumerate().map(|(i, (id, _))| (*id, i)).collect();
    let mut done: HashMap<NodeId, Option<AkRect>> = HashMap::new();
    fn bounds_of(
        id: NodeId,
        nodes: &[(NodeId, Node)],
        index: &HashMap<NodeId, usize>,
        own: &HashMap<NodeId, AkRect>,
        done: &mut HashMap<NodeId, Option<AkRect>>,
        depth: usize,
    ) -> Option<AkRect> {
        if let Some(b) = done.get(&id) {
            return *b;
        }
        let Some(&i) = index.get(&id) else { return None };
        let n = &nodes[i].1;
        let mut b = n.bounds().or_else(|| own.get(&id).copied());
        if depth < 64 {
            for c in n.children() {
                if let Some(cb) = bounds_of(*c, nodes, index, own, done, depth + 1) {
                    // A child with a transform (a scrolled text, C-TREE TR4) is placed in its own
                    // coordinates: its box, in the parent's, goes through that transform.
                    let cb = match index.get(c).and_then(|&ci| nodes[ci].1.transform()) {
                        Some(t) => t.transform_rect_bbox(cb),
                        None => cb,
                    };
                    b = Some(match b {
                        Some(a) => union(a, cb),
                        None => cb,
                    });
                }
            }
        }
        done.insert(id, b);
        b
    }
    let ids: Vec<NodeId> = nodes.iter().map(|(id, _)| *id).collect();
    for (k, id) in ids.iter().enumerate() {
        if k == 0 {
            continue; // the root: the window itself
        }
        let b = bounds_of(*id, nodes, &index, &own, &mut done, 0);
        let n = &mut nodes[index[id]].1;
        if n.bounds().is_none() {
            if let Some(b) = b {
                n.set_bounds(b);
            }
        }
    }
    if let Some((_, root)) = nodes.first_mut() {
        root.set_transform(accesskit::Affine::scale(total));
    }
}
