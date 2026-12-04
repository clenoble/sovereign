//! Text shaping (parley) + glyph drawing into a vello Scene.

use parley::{FontContext, Layout, LayoutContext, OverflowWrap, PositionedLayoutItem, StyleProperty};
use vello::kurbo::Affine;
use vello::peniko::{Color, Fill};
use vello::{Glyph, Scene};

/// parley's brush must be `Default`; we set the real color at draw time, so a
/// plain RGBA array suffices (peniko::Color lacks a Default impl).
pub(crate) type Brush = [u8; 4];

// ---- Text shaping -------------------------------------------------------

pub(crate) struct TextShaper {
    font_cx: FontContext,
    layout_cx: LayoutContext<Brush>,
    /// Every text shaped since the last `take_shaped`, in order.
    #[cfg(test)]
    shaped: Vec<String>,
}
impl TextShaper {
    pub(crate) fn new() -> Self {
        Self {
            font_cx: FontContext::new(),
            layout_cx: LayoutContext::new(),
            #[cfg(test)]
            shaped: Vec::new(),
        }
    }

    /// Every text shaped since the last call, in order: what was drawn, as
    /// the shaper received it.
    #[cfg(test)]
    pub(crate) fn take_shaped(&mut self) -> Vec<String> {
        std::mem::take(&mut self.shaped)
    }

    pub(crate) fn shape(&mut self, text: &str, max_width: f32, font_px: f32) -> Layout<Brush> {
        // DOS-001: cap shaped input. parley's break_all_lines over a multi-MB
        // body (attacker-influenced via P2P sync / import / saved web page) would
        // pin the single UI thread (OOM/hang). Truncate at a char boundary; this
        // is the one chokepoint all text passes through, so it also bounds the
        // canvas, inbox, and chat. Normal titles/messages are far under the cap.
        const MAX_SHAPE_BYTES: usize = 256 * 1024;
        let text: &str = if text.len() > MAX_SHAPE_BYTES {
            let mut end = MAX_SHAPE_BYTES;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            &text[..end]
        } else {
            text
        };
        #[cfg(test)]
        self.shaped.push(text.to_string());
        let mut b = self.layout_cx.ranged_builder(&mut self.font_cx, text, 1.0, true);
        b.push_default(StyleProperty::FontSize(font_px));
        // Ch. 12: a word wider than its line is broken inside itself, and only such a word: a
        // break where the text allows one comes first, and the text's measured widths stay as
        // they were (unlike `Anywhere`, `BreakWord` leaves the min-content width alone).
        b.push_default(StyleProperty::OverflowWrap(OverflowWrap::BreakWord));
        let mut layout = b.build(text);
        layout.break_all_lines(Some(max_width));
        #[cfg(test)]
        drawn::shaped(&layout, text);
        crate::a11y_bounds::shaped(&layout, text);
        layout
    }
}

/// Pixel position of a caret at the very end of `layout`, in the layout's own
/// coordinate space: `(x, baseline)`. Matches the rest of the UI, where the
/// caret is pinned to the end of the text (no mid-text cursor yet). Returns
/// `(0.0, font_px)` for empty/blank layouts so the caret still renders.
pub(crate) fn end_caret(layout: &Layout<Brush>, font_px: f32) -> (f64, f64) {
    let mut caret: Option<(f64, f64)> = None;
    for line in layout.lines() {
        for item in line.items() {
            if let PositionedLayoutItem::GlyphRun(gr) = item {
                let mut x = gr.offset() as f64;
                for g in gr.glyphs() {
                    x += g.advance as f64;
                }
                caret = Some((x, gr.baseline() as f64));
            }
        }
    }
    caret.unwrap_or((0.0, font_px as f64))
}

pub(crate) fn draw_text(scene: &mut Scene, layout: &Layout<Brush>, transform: Affine, color: Color) {
    #[cfg(test)]
    drawn::drew(layout, transform);
    crate::a11y_bounds::drew(layout, transform);
    for line in layout.lines() {
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(gr) = item else {
                continue;
            };
            let run = gr.run();
            let font = run.font();
            let font_size = run.font_size();
            let coords = run.normalized_coords();
            let mut gx = gr.offset();
            let gy = gr.baseline();
            scene
                .draw_glyphs(font)
                .font_size(font_size)
                .brush(color)
                .transform(transform)
                .normalized_coords(coords)
                .draw(
                    Fill::NonZero,
                    gr.glyphs().map(|g| {
                        let x = gx + g.x;
                        let y = gy - g.y;
                        gx += g.advance;
                        Glyph { id: g.id as u32, x, y }
                    }),
                );
        }
    }
}

#[cfg(test)]
pub(crate) use drawn::{take_drawn, DrawnText};

/// Test builds only: what [`draw_text`] drew on this thread, read by the
/// tests through [`take_drawn`] (spec ch. 12, C-SHOW). A layout does not keep
/// its text, so each shaped layout's text is kept by what it was shaped into,
/// and found again when the layout is drawn.
#[cfg(test)]
mod drawn {
    use super::Brush;
    use parley::{Layout, PositionedLayoutItem};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::hash::{Hash, Hasher};
    use vello::kurbo::{Affine, Rect};

    /// One text drawn: the text its layout was shaped from (after the
    /// shaper's size cap), its rectangle in the scene's coordinates, and its
    /// number of lines.
    #[derive(Clone, Debug)]
    pub(crate) struct DrawnText {
        pub(crate) text: String,
        pub(crate) rect: Rect,
        pub(crate) lines: usize,
    }

    /// Past this many texts drawn without a reader, the oldest are dropped, so
    /// a test that never reads does not grow without bound.
    const KEEP: usize = 100_000;

    thread_local! {
        static SHAPED: RefCell<HashMap<u64, String>> = RefCell::new(HashMap::new());
        static DRAWN: RefCell<Vec<DrawnText>> = const { RefCell::new(Vec::new()) };
    }

    /// What a layout was shaped into: the width it was broken at, its lines'
    /// text ranges, and each run's size and glyphs. Not where it is aligned,
    /// which may change after shaping.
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

    pub(super) fn shaped(layout: &Layout<Brush>, text: &str) {
        let k = key(layout);
        SHAPED.with(|m| {
            m.borrow_mut().insert(k, text.to_string());
        });
    }

    pub(super) fn drew(layout: &Layout<Brush>, transform: Affine) {
        let k = key(layout);
        let text = SHAPED.with(|m| m.borrow().get(&k).cloned()).unwrap_or_default();
        let rect = transform.transform_rect_bbox(Rect::new(0.0, 0.0, layout.width() as f64, layout.height() as f64));
        DRAWN.with(|d| {
            let mut d = d.borrow_mut();
            if d.len() >= KEEP {
                d.drain(..KEEP / 2);
            }
            d.push(DrawnText { text, rect, lines: layout.len() });
        });
    }

    /// What [`super::draw_text`] drew on this thread since the last call, in
    /// order.
    pub(crate) fn take_drawn() -> Vec<DrawnText> {
        DRAWN.with(|d| std::mem::take(&mut *d.borrow_mut()))
    }
}
