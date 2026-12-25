//! Neutral text types shared by the text engine, layout and the paint list
//! (`D-117`). Core defines them and the [`TextMeasure`] trait; the renderer's
//! text engine implements it and mints [`TextNodeId`]s (`D-007`, `D-048`).

use glam::Vec2;

/// Horizontal alignment of each line inside its box, in logical order.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TextAlign {
    /// The line's start edge: left for left-to-right text.
    #[default]
    Start,
    /// Centred between both edges.
    Center,
    /// The line's end edge: right for left-to-right text.
    End,
    /// Stretched to both edges, except a paragraph's last line.
    Justified,
}

/// Where lines break when text is wider than its box.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TextWrap {
    /// Never break; a line runs past its box.
    None,
    /// Break between any two glyphs.
    Glyph,
    /// Break between words only; a word wider than the box overflows it.
    Word,
    /// Break between words, and inside a word too wide for a line of its own.
    #[default]
    WordOrGlyph,
}

/// Which part of a line an ellipsis replaces.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EllipsisAt {
    /// The start of the line.
    Start,
    /// The middle of the line.
    Middle,
    /// The end of the line.
    End,
}

/// What happens to text that does not fit its box.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TextOverflow {
    /// Lines past the box are clipped when drawn.
    #[default]
    Clip,
    /// The last line that fits ends in `…`.
    Ellipsis {
        /// Which part of that line the ellipsis replaces.
        at: EllipsisAt,
        /// Lines kept before the ellipsis. The limit counts lines per
        /// paragraph: each newline starts a new count. `None` keeps the lines
        /// that fit the box height: a section's bounds, or a node's committed
        /// size; a measurement, which has no height, keeps every line.
        lines: Option<u32>,
    },
}

/// Whether glyph positions snap to whole pixels during layout.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TextHinting {
    /// Subpixel positions.
    #[default]
    Disabled,
    /// Horizontal positions snap to whole pixels.
    Enabled,
}

/// One OpenType feature setting, such as `tnum` = 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FontFeature {
    /// The four-byte feature tag, such as `*b"tnum"`.
    pub tag: [u8; 4],
    /// The feature's value: 0 turns it off, 1 on; some features take more.
    pub value: u16,
}

/// OpenType feature settings applied to shaping, in order.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct FontFeatures(Vec<FontFeature>);

impl FontFeatures {
    /// No feature settings: each font's defaults apply.
    #[must_use]
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// Tabular figures (`tnum` = 1): every digit takes the same advance, so
    /// counters don't shift as they change.
    #[must_use]
    pub fn tabular_figures() -> Self {
        Self::new().with(*b"tnum", 1)
    }

    /// Sets `tag` to `value`, replacing an earlier setting of the same tag.
    #[must_use]
    pub fn with(mut self, tag: [u8; 4], value: u16) -> Self {
        self.set(tag, value);
        self
    }

    /// Sets `tag` to `value`, replacing an earlier setting of the same tag.
    pub fn set(&mut self, tag: [u8; 4], value: u16) {
        match self.0.iter_mut().find(|feature| feature.tag == tag) {
            Some(feature) => feature.value = value,
            None => self.0.push(FontFeature { tag, value }),
        }
    }

    /// The settings, in the order they were first set.
    #[must_use]
    pub fn as_slice(&self) -> &[FontFeature] {
        &self.0
    }

    /// True when nothing is set.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// How a block of text lays out inside its box. The default reproduces the
/// layout every section had before `TextLayout` existed.
#[non_exhaustive]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextLayout {
    /// Line alignment.
    pub align: TextAlign,
    /// Line breaking.
    pub wrap: TextWrap,
    /// Text that does not fit.
    pub overflow: TextOverflow,
    /// Pixel snapping of glyph positions.
    pub hinting: TextHinting,
    /// Extra space after each glyph, in em (multiples of the font size).
    pub letter_spacing: f32,
    /// OpenType feature settings.
    pub features: FontFeatures,
}

impl TextLayout {
    /// This layout with `align`.
    #[must_use]
    pub fn with_align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    /// This layout with `wrap`.
    #[must_use]
    pub fn with_wrap(mut self, wrap: TextWrap) -> Self {
        self.wrap = wrap;
        self
    }

    /// This layout with `overflow`.
    #[must_use]
    pub fn with_overflow(mut self, overflow: TextOverflow) -> Self {
        self.overflow = overflow;
        self
    }

    /// This layout with `hinting`.
    #[must_use]
    pub fn with_hinting(mut self, hinting: TextHinting) -> Self {
        self.hinting = hinting;
        self
    }

    /// This layout with `letter_spacing`, in em.
    #[must_use]
    pub fn with_letter_spacing(mut self, letter_spacing: f32) -> Self {
        self.letter_spacing = letter_spacing;
        self
    }

    /// This layout with `features`.
    #[must_use]
    pub fn with_features(mut self, features: FontFeatures) -> Self {
        self.features = features;
        self
    }
}

/// An outline around text (P7-14): eight copies of the glyphs `width`
/// away on every side and corner, in `color`, drawn under the text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextOutline {
    /// The copies' colour, sRGB with straight alpha.
    pub color: [u8; 4],
    /// How far each copy sits from the text, in the text's units; a width
    /// that is not finite and above 0 draws none.
    pub width: f32,
}

impl TextOutline {
    /// An outline `width` wide in `color`.
    #[must_use]
    pub const fn new(color: [u8; 4], width: f32) -> Self {
        Self { color, width }
    }

    /// Whether it draws: a finite width above 0 and a colour not fully
    /// transparent.
    #[must_use]
    pub fn draws(self) -> bool {
        self.width.is_finite() && self.width > 0.0 && self.color[3] > 0
    }
}

/// A shadow under text (P7-14): one copy of the glyphs moved by `offset`,
/// in `color`, drawn under the text and its outline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextShadow {
    /// The copy's colour, sRGB with straight alpha.
    pub color: [u8; 4],
    /// How far the copy sits from the text, in the text's units, y down; a
    /// zero or non-finite offset draws none.
    pub offset: Vec2,
}

impl TextShadow {
    /// A shadow moved by `offset` in `color`.
    #[must_use]
    pub const fn new(color: [u8; 4], offset: Vec2) -> Self {
        Self { color, offset }
    }

    /// Whether it draws: a finite offset other than zero and a colour not
    /// fully transparent.
    #[must_use]
    pub fn draws(self) -> bool {
        self.offset.is_finite() && self.offset != Vec2::ZERO && self.color[3] > 0
    }
}

/// The copies a text's `shadow` and `outline` draw under it, in drawing
/// order: the shadow's, then the outline's eight (sides, then corners), each
/// as its offset in physical pixels at `scale` physical pixels per unit,
/// rounded to whole pixels, an outline's at least one, and its colour. A
/// part that does not draw adds none.
pub fn effect_copies(
    outline: Option<TextOutline>,
    shadow: Option<TextShadow>,
    scale: f32,
) -> impl Iterator<Item = (Vec2, [u8; 4])> {
    let mut copies = [(Vec2::ZERO, [0; 4]); 9];
    let mut count = 0;
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    if let Some(shadow) = shadow.filter(|shadow| shadow.draws()) {
        copies[count] = ((shadow.offset * scale).round(), shadow.color);
        count += 1;
    }
    if let Some(outline) = outline.filter(|outline| outline.draws()) {
        let width = (outline.width * scale).round().max(1.0);
        for [x, y] in [
            [-1.0, 0.0],
            [1.0, 0.0],
            [0.0, -1.0],
            [0.0, 1.0],
            [-1.0, -1.0],
            [1.0, -1.0],
            [-1.0, 1.0],
            [1.0, 1.0],
        ] {
            copies[count] = (Vec2::new(x, y) * width, outline.color);
            count += 1;
        }
    }
    copies.into_iter().take(count)
}

/// The base style of a block of text; spans may override parts of it.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub struct TextStyle {
    /// A `font_families` ID from the manifest (`D-115`).
    pub family: String,
    /// Font weight, 100–900; 400 is regular and 700 bold.
    pub weight: u16,
    /// Whether to use the family's italic face.
    pub italic: bool,
    /// Font size in pixels.
    pub size: f32,
    /// Line height in pixels.
    pub line_height: f32,
    /// RGBA colour.
    pub color: [u8; 4],
    /// Alignment, wrapping, overflow, hinting, spacing and features.
    pub layout: TextLayout,
    /// The outline drawn around the glyphs (P7-14); paint only, so a text
    /// node lays out as without it.
    pub outline: Option<TextOutline>,
    /// The shadow drawn under the glyphs (P7-14); paint only.
    pub shadow: Option<TextShadow>,
}

impl TextStyle {
    /// Regular, upright, white text in `family` with the default layout, no
    /// outline and no shadow.
    #[must_use]
    pub fn new(family: impl Into<String>, size: f32, line_height: f32) -> Self {
        Self {
            family: family.into(),
            weight: 400,
            italic: false,
            size,
            line_height,
            color: [255, 255, 255, 255],
            layout: TextLayout::default(),
            outline: None,
            shadow: None,
        }
    }

    /// This style with `outline`.
    #[must_use]
    pub fn with_outline(mut self, outline: TextOutline) -> Self {
        self.outline = Some(outline);
        self
    }

    /// This style with `shadow`.
    #[must_use]
    pub fn with_shadow(mut self, shadow: TextShadow) -> Self {
        self.shadow = Some(shadow);
        self
    }

    /// This style with `weight`.
    #[must_use]
    pub fn with_weight(mut self, weight: u16) -> Self {
        self.weight = weight;
        self
    }

    /// This style, italic or upright.
    #[must_use]
    pub fn with_italic(mut self, italic: bool) -> Self {
        self.italic = italic;
        self
    }

    /// This style with `color`.
    #[must_use]
    pub fn with_color(mut self, color: [u8; 4]) -> Self {
        self.color = color;
        self
    }

    /// This style with `layout`.
    #[must_use]
    pub fn with_layout(mut self, layout: TextLayout) -> Self {
        self.layout = layout;
        self
    }
}

/// A run of text; each `None` takes the [`TextStyle`]'s value.
#[non_exhaustive]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextSpan {
    /// The run's text.
    pub text: String,
    /// Weight override.
    pub weight: Option<u16>,
    /// Italic override.
    pub italic: Option<bool>,
    /// RGBA colour override.
    pub color: Option<[u8; 4]>,
}

impl TextSpan {
    /// A span of `text` with no overrides.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    /// This span with a weight override.
    #[must_use]
    pub fn with_weight(mut self, weight: u16) -> Self {
        self.weight = Some(weight);
        self
    }

    /// This span with an italic override.
    #[must_use]
    pub fn with_italic(mut self, italic: bool) -> Self {
        self.italic = Some(italic);
        self
    }

    /// This span with a colour override.
    #[must_use]
    pub fn with_color(mut self, color: [u8; 4]) -> Self {
        self.color = Some(color);
        self
    }
}

/// Text made of spans, in reading order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StyledText {
    /// The spans, concatenated when laid out.
    pub spans: Vec<TextSpan>,
}

impl From<&str> for StyledText {
    /// One span with no overrides.
    fn from(text: &str) -> Self {
        Self {
            spans: vec![TextSpan::new(text)],
        }
    }
}

impl From<String> for StyledText {
    /// One span with no overrides.
    fn from(text: String) -> Self {
        Self {
            spans: vec![TextSpan::new(text)],
        }
    }
}

/// The width a measurement may use, as layout's available space.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MeasureWidth {
    /// The narrowest width the text can take without overflowing: its widest
    /// word, or glyph under [`TextWrap::Glyph`].
    MinContent,
    /// The width of the text with no wrapping.
    MaxContent,
    /// A fixed width in pixels.
    Definite(f32),
}

/// The laid-out size of a text node.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TextMetrics {
    /// Width and height in pixels.
    pub size: Vec2,
    /// Distance from the top to the first line's baseline, in pixels.
    pub first_baseline: f32,
    /// Lines laid out.
    pub line_count: u32,
    /// How far the face reaches under the last line, in pixels (Sexton's
    /// step 8f): half of its ascent and descent past the line's height, 0
    /// for a line set as high as its face or higher.
    pub overhang: f32,
}

impl TextMetrics {
    /// Metrics with these values, and no overhang.
    #[must_use]
    pub const fn new(size: Vec2, first_baseline: f32, line_count: u32) -> Self {
        Self {
            size,
            first_baseline,
            line_count,
            overhang: 0.0,
        }
    }

    /// The metrics with this [`overhang`](Self::overhang).
    #[must_use]
    pub const fn with_overhang(mut self, overhang: f32) -> Self {
        self.overhang = overhang;
        self
    }
}

/// A retained text node. The text engine mints IDs; a removed node's ID never
/// names the node that later takes its slot. An ID may name the node's plain
/// view instead ([`Self::plain`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextNodeId {
    index: u32,
    generation: u32,
    plain: bool,
}

impl TextNodeId {
    /// The ID of slot `index` at `generation`. For the engine that mints them.
    #[must_use]
    pub const fn new(index: u32, generation: u32) -> Self {
        Self {
            index,
            generation,
            plain: false,
        }
    }

    /// The node's plain view (P7-14): its committed layout drawn without its
    /// spans' own colours, so an outline or shadow copy of a node with
    /// coloured spans draws all in the copy's colour.
    #[must_use]
    pub const fn plain(self) -> Self {
        Self {
            plain: true,
            ..self
        }
    }

    /// Whether this names a node's plain view.
    #[must_use]
    pub const fn is_plain(self) -> bool {
        self.plain
    }

    /// The node itself, for a plain view's ID.
    #[must_use]
    pub const fn base(self) -> Self {
        Self {
            plain: false,
            ..self
        }
    }

    /// The slot index.
    #[must_use]
    pub const fn index(self) -> u32 {
        self.index
    }

    /// The slot's generation when the ID was minted.
    #[must_use]
    pub const fn generation(self) -> u32 {
        self.generation
    }
}

/// A count of font changes: it rises whenever a font load, a reload or a
/// change of families or the fallback chain could change shaping. A layout
/// made under an older epoch is stale.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FontEpoch(u64);

impl FontEpoch {
    /// The epoch `value`. For the engine that counts them.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// The count.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The epoch after this one.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

/// Measures retained text nodes for layout. The renderer's text engine
/// implements it with the fonts, shaping and wrapping that draw the text.
pub trait TextMeasure {
    /// The size of `node` laid out in `available` width. `known_width` is a
    /// width layout has already fixed; it wins over `available`. A stale or
    /// removed node measures [`TextMetrics::default()`].
    fn measure(
        &mut self,
        node: TextNodeId,
        known_width: Option<f32>,
        available: MeasureWidth,
    ) -> TextMetrics;
}

/// Retained text nodes for layout (`D-125`): creation, text and style, the
/// committed box and the font epoch, beside [`TextMeasure`]'s measurement.
/// The renderer's text engine and the facade it lends implement it; core's
/// UI tree drives its labels through it and never calls render (`D-007`).
pub trait TextNodeStore: TextMeasure {
    /// The current font epoch. A commit made under an older one is stale,
    /// and [`Self::committed`] no longer returns it.
    fn font_epoch(&self) -> FontEpoch;

    /// A new node with no text; it measures [`TextMetrics::default()`] until
    /// [`Self::set_text`].
    fn create_node(&mut self) -> TextNodeId;

    /// Removes `node`. Its ID never names a node again; a stale ID does
    /// nothing.
    fn remove_node(&mut self, node: TextNodeId);

    /// Sets `node`'s text and base style. Equal input does no work; any
    /// other text or style drops the node's layout and its commit.
    fn set_text(&mut self, node: TextNodeId, text: &StyledText, style: &TextStyle);

    /// Lays `node` out in its final box, `size.x` wide and `size.y` high,
    /// and keeps that layout for drawing.
    fn commit_layout(&mut self, node: TextNodeId, size: Vec2) -> TextMetrics;

    /// The metrics of `node`'s last commit while it still holds, under the
    /// current font epoch and with no later text or style change.
    fn committed(&self, node: TextNodeId) -> Option<TextMetrics>;
}

/// One label for this frame: text drawn at a world point, such as a damage
/// number or a name tag. The extract projects `anchor` through the camera,
/// adds `offset`, and places the label's box so that its `pivot` lands
/// there; the label then scales as a whole (`D-126`). Labels with equal text,
/// font and size share one layout (`D-085`).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub struct WorldLabel {
    /// The label's text, laid out on one line.
    pub text: String,
    /// The world point the label follows, in world units.
    pub anchor: Vec2,
    /// A shift after projection, in UI units, y down; (0, 0) by default.
    pub offset: Vec2,
    /// The point of the label's box placed at `anchor` + `offset`, from
    /// (0, 0) at its top-left to (1, 1) at its bottom-right; (0.5, 1.0), so
    /// the label sits centred above the point, by default.
    pub pivot: Vec2,
    /// A face or family ID from the manifest.
    pub font_id: String,
    /// Font size in UI units.
    pub font_size: f32,
    /// Line height in UI units; one that is not finite and above zero, such
    /// as the default 0, lays out at 1.25 times `font_size`.
    pub line_height: f32,
    /// RGBA colour, sRGB; opaque white by default.
    pub color: [u8; 4],
    /// The label's own scale around its pivot, such as a pop; 1.0 by
    /// default. The extract snaps the drawn scale to steps of 1/8.
    pub scale: f32,
    /// The outline drawn around it, in UI units; none by default. The
    /// extract's cull margin grows by its width.
    pub outline: Option<TextOutline>,
    /// The shadow drawn under it, in UI units; none by default. The
    /// extract's cull margin grows by its offset.
    pub shadow: Option<TextShadow>,
    /// The floor it is on (redo 8.13), none by default: under a `Floors`
    /// table the extract lifts a label on a floor by that floor's lift, and
    /// hides it on a floor the view hides or below the focus's. One on no
    /// floor draws as it does without a table.
    pub floor: Option<i8>,
}

impl WorldLabel {
    /// White `text` at `anchor`, centred above it, in `font_id` at
    /// `font_size` UI units.
    #[must_use]
    pub fn new(
        text: impl Into<String>,
        anchor: Vec2,
        font_id: impl Into<String>,
        font_size: f32,
    ) -> Self {
        Self {
            text: text.into(),
            anchor,
            offset: Vec2::ZERO,
            pivot: Vec2::new(0.5, 1.0),
            font_id: font_id.into(),
            font_size,
            line_height: 0.0,
            color: [255, 255, 255, 255],
            scale: 1.0,
            outline: None,
            shadow: None,
            floor: None,
        }
    }

    /// This label shifted by `offset` UI units after projection.
    #[must_use]
    pub fn with_offset(mut self, offset: Vec2) -> Self {
        self.offset = offset;
        self
    }

    /// This label with `pivot`.
    #[must_use]
    pub fn with_pivot(mut self, pivot: Vec2) -> Self {
        self.pivot = pivot;
        self
    }

    /// This label with `line_height` UI units.
    #[must_use]
    pub fn with_line_height(mut self, line_height: f32) -> Self {
        self.line_height = line_height;
        self
    }

    /// This label with `color`.
    #[must_use]
    pub fn with_color(mut self, color: [u8; 4]) -> Self {
        self.color = color;
        self
    }

    /// This label at `scale`.
    #[must_use]
    pub fn with_scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// This label with `outline`.
    #[must_use]
    pub fn with_outline(mut self, outline: TextOutline) -> Self {
        self.outline = Some(outline);
        self
    }

    /// This label with `shadow`.
    #[must_use]
    pub fn with_shadow(mut self, shadow: TextShadow) -> Self {
        self.shadow = Some(shadow);
        self
    }

    /// This label on floor `floor` (redo 8.13).
    #[must_use]
    pub fn with_floor(mut self, floor: i8) -> Self {
        self.floor = Some(floor);
        self
    }
}

/// The labels pushed this frame: a `World` resource that `App` inserts.
/// Systems push during the frame; every extract drains it, drawn or not, so
/// a label lasts one frame. The extract culls labels whose projected point
/// lies outside the viewport grown by [`cull_margin`](Self::cull_margin) and
/// keeps the first [`cap`](Self::cap) of the rest in push order.
#[derive(Debug)]
pub struct WorldLabels {
    labels: Vec<WorldLabel>,
    cap: usize,
    cull_margin: f32,
}

impl Default for WorldLabels {
    /// No labels, a cap of 512 and a cull margin of 64 UI units.
    fn default() -> Self {
        Self {
            labels: Vec::new(),
            cap: 512,
            cull_margin: 64.0,
        }
    }
}

impl WorldLabels {
    /// Adds `label` to this frame's labels.
    pub fn push(&mut self, label: WorldLabel) {
        self.labels.push(label);
    }

    /// The labels pushed since the last drain.
    #[must_use]
    pub fn len(&self) -> usize {
        self.labels.len()
    }

    /// True when no label was pushed since the last drain.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.labels.is_empty()
    }

    /// Drops this frame's labels.
    pub fn clear(&mut self) {
        self.labels.clear();
    }

    /// Takes this frame's labels in push order. For the extract.
    pub fn drain(&mut self) -> impl Iterator<Item = WorldLabel> + '_ {
        self.labels.drain(..)
    }

    /// The most labels a frame draws; later pushes beyond it are dropped and
    /// counted.
    #[must_use]
    pub fn cap(&self) -> usize {
        self.cap
    }

    /// Sets the most labels a frame draws.
    pub fn set_cap(&mut self, cap: usize) {
        self.cap = cap;
    }

    /// How far outside the viewport, in UI units, a label's projected point
    /// may lie and still draw.
    #[must_use]
    pub fn cull_margin(&self) -> f32 {
        self.cull_margin
    }

    /// Sets the cull margin in UI units; a value that is not finite or is
    /// negative is ignored.
    pub fn set_cull_margin(&mut self, margin: f32) {
        if margin.is_finite() && margin >= 0.0 {
            self.cull_margin = margin;
        }
    }
}

#[cfg(test)]
#[path = "tests/text.rs"]
mod tests;
