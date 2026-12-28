//! Central UI palette. Every structural color (backgrounds, borders, text)
//! flows from here; the light/dark toggle swaps the live palette
//! (`set_palette`). Values: spec ch. 12, *The palette* (C-PAL, PL1), decided
//! by the project owner (2026-11-25; the dark theme made stronger on
//! 2026-11-26).
//!
//! Colours that carry meaning are not in the palette: they live in one named
//! table below, [`meaning`] (C-PAL, PL10): lane hues, action gravity, states
//! such as success and error, the bubble's styles, the windows' category
//! accents, and the setup's preview of each theme. They stay the same in both
//! themes, except those drawn as text, which take one value per theme through
//! [`meaning_text`] (PL11). No colour literal is written anywhere else in the
//! shell.

use std::sync::{OnceLock, RwLock};

use vello::peniko::Color;

/// The set of theme-able chrome + text colors. `Copy` so `pal()` hands back a
/// cheap value; callers read fields directly (`pal().text`).
#[derive(Clone, Copy)]
pub(crate) struct Palette {
    /// Whether this is the dark theme: some drawings differ between the two
    /// (the lane bands, PL4; a card's outline, PL5; the state marks, PL7).
    pub(crate) dark: bool,
    // Backgrounds, lightest-sits-on-top order.
    pub(crate) base: Color,          // window/render base behind the canvas
    pub(crate) lane_even: Color,     // alternating lane band
    pub(crate) lane_odd: Color,
    pub(crate) card: Color,          // owned card fill
    pub(crate) card_ext: Color,      // external card fill
    pub(crate) minimap_bg: Color,    // minimap panel
    pub(crate) taskbar: Color,       // bottom dock
    pub(crate) input: Color,         // text-input / status-bar bg
    pub(crate) panel: Color,         // floating-window body
    pub(crate) modal: Color,         // prompts, menus, notices, the setup's card
    pub(crate) header: Color,        // window title bar
    pub(crate) popup: Color,         // context menu / notice bg
    pub(crate) surface: Color,       // rows / buttons
    pub(crate) surface_alt: Color,   // close button / lighter button
    pub(crate) surface_hover: Color, // hovered row / button
    pub(crate) backdrop: Color,      // behind the setup's card and the login card (PL8)
    // Borders + separators.
    pub(crate) border: Color,        // panel / popup outline
    pub(crate) border_soft: Color,   // minimap outline
    pub(crate) input_border: Color,  // text-input outline without the keyboard (TC5)
    pub(crate) card_edge: Color,     // the setup card's edge (dark), a card's outline (light)
    pub(crate) divider: Color,       // row separators
    pub(crate) divider_strong: Color,// chrome separators (taskbar/bar tops)
    pub(crate) scrollbar: Color,
    // Text.
    pub(crate) text: Color,          // primary
    pub(crate) text_body: Color,     // body / secondary
    pub(crate) text_dim: Color,      // metadata
    pub(crate) text_faint: Color,    // hints
    pub(crate) on_accent: Color,     // TC4's drawings only: text on a coloured badge
    // Brand + provenance signals.
    pub(crate) accent: Color,        // the brand orange (PL6): fills and marks, never text
    pub(crate) owned: Color,         // owned provenance (blue)
    pub(crate) accent_warm: Color,   // external provenance (warm red)
    pub(crate) caret: Color,         // text caret
    // Document text (the document editor and, through `editor_palette`,
    // the new-thread prompt's field; both in every build). Contrast
    // checked in editor_v2's tests.
    pub(crate) link: Color,          // link text in documents
    pub(crate) selection: Color,     // text selection highlight (opaque)
    pub(crate) selection_text: Color,// text drawn on the selection
    pub(crate) pin: Color,           // pinned-card marker
    pub(crate) now_line: Color,      // "now" time line
    pub(crate) scrim: Color,         // modal dim (used with .with_alpha)
}

/// `#rrggbb` as a colour; the palette's own notation, as the spec writes it.
const fn hex(v: u32) -> Color {
    Color::from_rgb8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// The brand orange (PL6): the same in both themes, read from this one place.
const BRAND_ORANGE: Color = hex(0xF59E0B);

impl Palette {
    /// Dark theme (PL1). The entries PL1 leaves to the builder (minimap,
    /// lighter button, dividers, scroll bar, selection, scrim) are slightly
    /// blue, like the others, and every text level reaches its PL2 floor on
    /// `surface_alt` and `minimap_bg`.
    pub(crate) fn dark() -> Self {
        Self {
            dark: true,
            base: hex(0x121419),
            lane_even: hex(0x191c22),
            lane_odd: hex(0x16181e),
            card: hex(0x304b61),
            card_ext: hex(0x603d3a),
            minimap_bg: hex(0x0f1115),
            taskbar: hex(0x191c22),
            input: hex(0x14161c),
            panel: hex(0x1f2129),
            modal: hex(0x3a3d46),
            header: hex(0x191c22),
            popup: hex(0x3a3d46),
            surface: hex(0x282b33),
            surface_alt: hex(0x2e3139),
            surface_hover: hex(0x353840),
            backdrop: hex(0x050609),
            border: hex(0x60636d),
            border_soft: hex(0x3f424b),
            input_border: hex(0x9498a2),
            card_edge: hex(0x8d929f),
            divider: hex(0x2c2f37),
            divider_strong: hex(0x3f424b),
            // C-READ RD4: the nearest shade of its hue that reads 3:1 on the window, the raised surface
            // and the dialog (4.47, 3.94, 3.02).
            scrollbar: hex(0x838792),
            text: hex(0xe6e8eb),
            text_body: hex(0xe2e2e6),
            text_dim: hex(0xc9c9cd),
            text_faint: hex(0xb8b8bc),
            on_accent: hex(0xfafaf8), // TC4: as in v0.0.13
            accent: BRAND_ORANGE,
            owned: hex(0x66abe5),
            accent_warm: hex(0xe68677),
            caret: BRAND_ORANGE,
            link: hex(0x86c5fa),
            selection: hex(0x66abe5), // the owned blue
            selection_text: hex(0x14161c),
            pin: hex(0xe8be62),
            now_line: BRAND_ORANGE,
            scrim: hex(0x020308),
        }
    }

    /// Light theme (PL1). The builder's entries are neutral greys, with no
    /// hue; the "now" line and the caret are a darker orange of the brand's
    /// hue, which reaches 3:1 where they are drawn (PL6).
    pub(crate) fn light() -> Self {
        Self {
            dark: false,
            base: hex(0xfcfcfc),
            lane_even: hex(0xfcfcfc),
            lane_odd: hex(0xfcfcfc),
            card: hex(0xfaffff),
            card_ext: hex(0xfffcfb),
            minimap_bg: hex(0xf3f3f3),
            taskbar: hex(0xfdfdfd),
            input: hex(0xfafafa),
            panel: hex(0xffffff),
            modal: hex(0xffffff),
            header: hex(0xf3f3f3),
            popup: hex(0xffffff),
            surface: hex(0xf3f3f3),
            surface_alt: hex(0xededed),
            surface_hover: hex(0xe9e9e9),
            backdrop: hex(0x202127),
            border: hex(0xd1d1d1),
            border_soft: hex(0xdcdcdc),
            input_border: hex(0x747268),
            card_edge: hex(0xc0beb3),
            divider: hex(0xe6e6e6),
            divider_strong: hex(0xd1d1d1),
            // C-READ RD4: the nearest grey that reads 3:1 on the window and the raised surface (3.36, 3.03).
            scrollbar: hex(0x8c8c8c),
            text: hex(0x191a1f),
            text_body: hex(0x4c4c4c),
            text_dim: hex(0x5c5c5c),
            text_faint: hex(0x676767),
            on_accent: hex(0xffffff), // TC4: as in v0.0.13
            accent: BRAND_ORANGE,
            owned: hex(0x0f68a2),
            accent_warm: hex(0xab4235),
            caret: hex(0xC97500),
            link: hex(0x00579a),
            selection: hex(0x8c8c8c),
            selection_text: hex(0x121212),
            pin: hex(0xa37800),
            now_line: hex(0xC97500),
            scrim: hex(0x000000),
        }
    }
}

/// The colours that carry meaning (spec ch. 12, *Theme*, « Colours that carry
/// meaning », and C-PAL PL10's named table): they are the same in both themes
/// and keep their values in v0.0.14 (decided by Claude Fable 5.2, 2026-11-26,
/// based on principles set by the project owner, 2026-11-14), except the
/// texts PL11 sets, one value per theme (decided by the project owner,
/// 2026-11-26), and the unread pill, now the brand orange. The lane hues and
/// the light theme's bands are PL3's and PL4's tables. The setup's preview of
/// each theme is here too: it shows a theme, whichever is live.
pub(crate) mod meaning {
    use super::hex;
    use vello::peniko::Color;

    // ---- Lanes (PL3, PL4) ------------------------------------------------

    /// PL3: the twelve lane hues, in their order (a thread's hue indexes it).
    pub(crate) const LANE_HUES: [Color; 12] = [
        hex(0x9f4d48),
        hex(0x3b793f),
        hex(0x4966a8),
        hex(0x985521),
        hex(0x007d65),
        hex(0x6e5ba1),
        hex(0x866300),
        hex(0x007a87),
        hex(0x88518c),
        hex(0x677014),
        hex(0x01729f),
        hex(0x994b6c),
    ];
    /// PL3: the Unfiled lane's grey.
    pub(crate) const UNFILED: Color = hex(0x696969);
    /// PL4, light: the even lanes' bands, hue 1 to 12, then Unfiled.
    pub(crate) const LIGHT_BAND_EVEN: [Color; 13] = [
        hex(0xffebe7),
        hex(0xe5fce4),
        hex(0xe7f5ff),
        hex(0xffeedc),
        hex(0xdafef3),
        hex(0xf6f0ff),
        hex(0xfff3d7),
        hex(0xd6fdff),
        hex(0xffecff),
        hex(0xf3f8da),
        hex(0xdcfaff),
        hex(0xffeaf6),
        hex(0xf4f4f4),
    ];
    /// PL4, light: the odd lanes' bands, hue 1 to 12, then Unfiled.
    pub(crate) const LIGHT_BAND_ODD: [Color; 13] = [
        hex(0xffefec),
        hex(0xeaffea),
        hex(0xecf8ff),
        hex(0xfff2e2),
        hex(0xe1fff6),
        hex(0xf9f4ff),
        hex(0xfff7de),
        hex(0xdeffff),
        hex(0xfff0ff),
        hex(0xf7fbe1),
        hex(0xe2fcff),
        hex(0xffeff9),
        hex(0xf8f8f8),
    ];
    /// PL4, dark: a band is its hue at this alpha over `lane_even`/`lane_odd`.
    pub(crate) const DARK_BAND_ALPHA: f64 = 0.34;

    // ---- Action gravity (green → amber → orange → red) ---------------------

    pub(crate) const GRAVITY_OBSERVE: Color = hex(0x6EAA82);
    pub(crate) const GRAVITY_ANNOTATE: Color = hex(0x96AF6E);
    pub(crate) const GRAVITY_MODIFY: Color = hex(0xD6A85C);
    pub(crate) const GRAVITY_TRANSMIT: Color = hex(0xD6845A);
    pub(crate) const GRAVITY_DESTRUCT: Color = hex(0xD6605C);

    // ---- States -----------------------------------------------------------

    // The states drawn as text (an error line, a warning, a success, who
    // speaks in the chat, a model's role, the menu's destructive row) take
    // one value per theme: `TEXT_LIGHT` and `TEXT_DARK` below, read through
    // `meaning_text` (C-PAL PL11).

    /// Something that asks for attention: the status bar's notice, the
    /// alerts' pills and marks, and the Alerts window's accent.
    pub(crate) const ATTENTION: Color = hex(0xF59E0B);
    /// The inbox's unread count pill: the brand orange, its count in TC1's
    /// text (PL11; decided by the project owner, 2026-11-26).
    pub(crate) const UNREAD: Color = hex(0xF59E0B);
    /// A destructive row of the card menu, under the pointer (its text is
    /// PL11's, through `meaning_text`).
    pub(crate) const DANGER_ROW: Color = hex(0x78302C);
    /// A destructive button (delete a model, a personal-data record; forget a
    /// device), and its label.
    pub(crate) const DANGER_BUTTON: Color = hex(0x423234);
    pub(crate) const DANGER_BUTTON_TEXT: Color = hex(0xE1A096);
    /// The trash's « Empty »: the red of destruction (TC2).
    pub(crate) const TRASH_EMPTY: Color = hex(0xCD5C50);
    /// The personal-data review's « Keep » button, and its label.
    pub(crate) const CONFIRM_BUTTON: Color = hex(0x2E4638);
    pub(crate) const CONFIRM_BUTTON_TEXT: Color = hex(0xD6EADC);
    /// A personal-data record's review state, its row mark.
    pub(crate) const PII_UNREVIEWED: Color = hex(0xD6A85C);
    pub(crate) const PII_CONFIRMED: Color = hex(0x78AF87);
    pub(crate) const PII_DISMISSED: Color = hex(0x787C86);
    /// A device's sync, on and off (Devices' identity dot).
    pub(crate) const DEVICE_ON: Color = hex(0x78AF87);
    pub(crate) const DEVICE_OFF: Color = hex(0x967878);
    /// A model's role (Models): router and reasoning, as a mark and a button
    /// fill. Its meta line is text, PL11's (`meaning_text`).
    pub(crate) const MODEL_ROUTER: Color = hex(0x78AF87);
    pub(crate) const MODEL_REASONING: Color = hex(0x96A0D7);

    // ---- Text in a colour of meaning (PL11): one value per theme -----------
    //
    // In `super::Meaning`'s order: error, the menu's destructive row at rest
    // and under the pointer, warning, success, the Chat's « You », the
    // assistant (and a router in Models), a reasoning model in Models.
    // Decided by the project owner (2026-11-26), after seeing each one drawn
    // on its fills in both themes.

    /// PL11, the light theme.
    pub(crate) const TEXT_LIGHT: [Color; 8] = [
        hex(0xBE5355),
        hex(0xA5443B),
        hex(0xFFF6F5),
        hex(0xA76617),
        hex(0x557656),
        hex(0x4E799F),
        hex(0x4B805B),
        hex(0x6972A6),
    ];
    /// PL11, the dark theme.
    pub(crate) const TEXT_DARK: [Color; 8] = [
        hex(0xFA8887),
        hex(0xFF99BC),
        hex(0xFFF6F5),
        hex(0xE6A05A),
        hex(0x96C896),
        hex(0x82AFD7),
        hex(0x78AF87),
        hex(0x96A0D7),
    ];
    /// A password's strength, weak to strong (the setup's meter and word).
    pub(crate) const STRENGTH_WEAK: Color = hex(0xEF4444);
    pub(crate) const STRENGTH_FAIR: Color = hex(0xF59E0B);
    pub(crate) const STRENGTH_GOOD: Color = hex(0x92610A);
    pub(crate) const STRENGTH_STRONG: Color = hex(0x10B981);
    /// A QR code's modules and its card: black on white, whatever the theme,
    /// for the scanners.
    pub(crate) const QR_DARK: Color = hex(0x000000);
    pub(crate) const QR_LIGHT: Color = hex(0xFFFFFF);

    // ---- The bubble's styles (each style's signature colour) ---------------

    pub(crate) const BUBBLE_ICON: Color = hex(0xD97706);
    pub(crate) const BUBBLE_WAVE: Color = hex(0x3B82F6);
    pub(crate) const BUBBLE_SPIN: Color = hex(0x7C3AED);
    pub(crate) const BUBBLE_PULSE: Color = hex(0xDB2777);
    pub(crate) const BUBBLE_BLINK: Color = hex(0xF59E0B);
    pub(crate) const BUBBLE_RINGS: Color = hex(0x10B981);
    pub(crate) const BUBBLE_MATRIX: Color = hex(0x22C55E);
    pub(crate) const BUBBLE_ORBIT: Color = hex(0xF59E0B);
    pub(crate) const BUBBLE_MORPH: Color = hex(0x8B5CF6);

    // ---- The windows' category accents (title bar's line, taskbar's wash) --

    pub(crate) const WINDOW_DOC_OWNED: Color = hex(0x5A966E);
    pub(crate) const WINDOW_DOC_EXTERNAL: Color = hex(0xBE7846);
    pub(crate) const WINDOW_INBOX: Color = hex(0x5A78A0);
    pub(crate) const WINDOW_HISTORY: Color = hex(0x96825A);
    pub(crate) const WINDOW_MODELS: Color = hex(0x7882A5);
    pub(crate) const WINDOW_BROWSER: Color = hex(0x6E8CAA);
    pub(crate) const WINDOW_PII: Color = hex(0xB48296);
    pub(crate) const WINDOW_PREVIOUS_VALUES: Color = hex(0x7882C8);
    pub(crate) const WINDOW_DEVICES: Color = hex(0x78A5C3);
    pub(crate) const WINDOW_CHAT: Color = hex(0x6E9678);
    pub(crate) const WINDOW_SETTINGS: Color = hex(0x968C6E);
    pub(crate) const WINDOW_SEARCH: Color = hex(0x7896B4);

    // ---- The setup's preview of each theme (background, header, a line) ----

    pub(crate) const PREVIEW_DARK: (Color, Color, Color) = (hex(0x14161C), hex(0x262A34), hex(0x464C5A));
    pub(crate) const PREVIEW_LIGHT: (Color, Color, Color) = (hex(0xF5F4F0), hex(0xFFFFFF), hex(0xCDCDCD));
}

/// The colour of every mark that shows a state (spec ch. 12, C-PAL PL7): the
/// settings' active tab and the inbox's active conversation (underlines), the
/// chosen option (the bubble picker, the setup's bubble style and theme, and
/// the setup's primary choice), a lifted card's border. The accent in the dark
/// theme (4.24:1 or more on every fill); the text colour in the light theme,
/// where the accent reads 1.77:1 against `surface_hover` (decided by Claude
/// Fable 5.2, 2026-11-26, based on principles set by the project owner,
/// 2026-11-14).
pub(crate) fn state_mark(p: &Palette) -> Color {
    if p.dark {
        p.accent
    } else {
        p.text
    }
}

/// A text drawn in a colour of meaning (spec ch. 12, C-PAL PL11): one per
/// row of PL11's table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Meaning {
    /// Every error line (the setup, the login, the recovery).
    Error,
    /// A card menu's destructive row, at rest.
    DangerRow,
    /// The same row under the pointer, on `meaning::DANGER_ROW`.
    DangerRowUnderPointer,
    /// Warnings and cautions (the injection prompt's title, the guardian's
    /// recognition proof).
    Warning,
    /// Every success (a status done, « copied », « released »).
    Success,
    /// The Chat's « You ».
    ChatUser,
    /// The assistant's name and pending line; a router in Models.
    Assistant,
    /// A reasoning model in Models.
    Reasoning,
}

/// The colour of a text of meaning `m` in `p`'s theme (PL11): it reaches
/// 4.5:1 on every fill that text is drawn on, in that theme.
pub(crate) fn meaning_text(m: Meaning, p: &Palette) -> Color {
    let row = match m {
        Meaning::Error => 0,
        Meaning::DangerRow => 1,
        Meaning::DangerRowUnderPointer => 2,
        Meaning::Warning => 3,
        Meaning::Success => 4,
        Meaning::ChatUser => 5,
        Meaning::Assistant => 6,
        Meaning::Reasoning => 7,
    };
    if p.dark {
        meaning::TEXT_DARK[row]
    } else {
        meaning::TEXT_LIGHT[row]
    }
}

/// Resolve a profile theme name ("light" / "dark") to a palette.
pub(crate) fn palette_for(name: &str) -> Palette {
    match name {
        "light" => Palette::light(),
        _ => Palette::dark(),
    }
}

fn cell() -> &'static RwLock<Palette> {
    static PALETTE: OnceLock<RwLock<Palette>> = OnceLock::new();
    PALETTE.get_or_init(|| RwLock::new(Palette::dark()))
}

/// The active palette (a cheap `Copy`). Read fields directly: `pal().text`.
pub(crate) fn pal() -> Palette {
    *cell().read().unwrap()
}

/// What a text field is filled with: the palette's input colour (spec ch. 12,
/// *Onboarding and the auth gate*, "Text fields … are readable in both
/// themes"). Field text is drawn in `text` on it, at 4.5:1 or more in both
/// themes (WCAG 1.4.3). Never `on_accent`, which is text on a coloured button:
/// on rc1 that fill left the dark theme's field text at about 1.2:1.
pub(crate) fn field_fill(p: &Palette) -> Color {
    p.input
}

/// A focused text field's border (spec ch. 12, *Theme*, TC3): the text colour,
/// which reaches 3:1 or more in both themes against `input`, `surface`,
/// `panel`, `modal`, `popup` and `base` (WCAG 1.4.11). Not the accent: on rc1
/// the light theme's accent border read 2.65:1 against `surface`. The
/// unfocused border stays `input_border`.
pub(crate) fn focused_field_border(p: &Palette) -> Color {
    p.text
}

/// The 2-pixel outline that alone marks the chosen row of a list moved
/// through by the keyboard (spec ch. 12, *Theme*, TC6): the text colour, as a
/// focused field's border and a button's focus ring. It reaches 3:1 or more in
/// both themes against the row (`surface`, `surface_hover`) and the window
/// under it (`modal`, `panel`) (WCAG 1.4.11). Not the accent: in the light
/// theme the accent read 2.65:1 against `surface`, 2.40 under the pointer.
pub(crate) fn chosen_row_outline(p: &Palette) -> Color {
    p.text
}

/// The near-black that `text_on_fill` offers against a light fill.
const TEXT_ON_LIGHT_FILL: Color = Color::from_rgb8(20, 20, 26);
/// The white that `text_on_fill` offers against a dark fill.
const TEXT_ON_DARK_FILL: Color = Color::from_rgb8(255, 255, 255);

/// WCAG 2.x relative luminance of an sRGB colour (its alpha ignored).
fn relative_luminance(c: Color) -> f64 {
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

fn contrast_ratio(a: Color, b: Color) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// The colour of text (or a glyph) drawn on a coloured fill (spec ch. 12,
/// *Theme*, TC1 and TC2): of near-black and white, the one that reads better
/// against it. `fill` is given as it is seen: opaque, or composited over what
/// is under it (`seen_over`). The same fill can thus take near-black opaque
/// and white at a transparency. `on_accent` stays for TC4's drawings only.
pub(crate) fn text_on_fill(fill: Color) -> Color {
    if contrast_ratio(TEXT_ON_LIGHT_FILL, fill) >= contrast_ratio(TEXT_ON_DARK_FILL, fill) {
        TEXT_ON_LIGHT_FILL
    } else {
        TEXT_ON_DARK_FILL
    }
}

/// `fill`, with its own alpha, as it is seen over the opaque `under` (the
/// renderer blends in sRGB): the colour to give `text_on_fill`.
pub(crate) fn seen_over(fill: Color, under: Color) -> Color {
    blend(fill, fill.components[3].clamp(0.0, 1.0) as f64, under)
}

/// `fg` at `alpha` over the opaque `under`, as the renderer blends in sRGB.
pub(crate) fn blend(fg: Color, alpha: f64, under: Color) -> Color {
    let (f, u) = (fg.to_rgba8(), under.to_rgba8());
    let mix = |x: u8, y: u8| (x as f64 * alpha + y as f64 * (1.0 - alpha)).round() as u8;
    Color::from_rgb8(mix(f.r, u.r), mix(f.g, u.g), mix(f.b, u.b))
}

/// Swap the active palette — the future settings theme hook. Unused today
/// (only Dark ships), but wired so theming is a settings toggle, not a refactor.
#[allow(dead_code)]
pub(crate) fn set_palette(p: Palette) {
    *cell().write().unwrap() = p;
}

/// The editor's colours from the shell's theme (spec ch. 12, *Theme*): the
/// document sits on the window body (`panel`), with the theme's text levels,
/// caret and provenance pair, and its document colours (link, selection).
/// Contrast (WCAG 2.1 AA) is checked for both themes in the editor's tests
/// (`app/editor_v2.rs`). Shared by the document editor and the new-thread
/// prompt's name field.
pub(crate) fn editor_palette(p: &Palette) -> sovereign_editor::Palette {
    let mut e = sovereign_editor::Palette::DARK;
    e.background = p.panel;
    e.text = p.text;
    e.muted = p.text_dim;
    e.link = p.link;
    e.selection = p.selection;
    e.selection_text = p.selection_text;
    e.caret = p.caret;
    e.placeholder_background = p.panel;
    e.placeholder_border = p.input_border;
    e.owned = p.owned;
    e.external = p.accent_warm;
    e.undetermined = p.text_dim; // text_faint is under 3:1 on white
    e
}
