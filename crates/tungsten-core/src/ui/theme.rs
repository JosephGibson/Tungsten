//! The style model (`D-125`, w01 §14): theme tokens, per-kind defaults with
//! state variants, named looks and text styles, and per-node overrides.
//! Non-text properties never inherit; text properties pass down the tree. No
//! selectors: a named style applies at the node that names it, not to the
//! nodes under it, which inherit its text as they inherit any; only a
//! look's inks reach down, to the text styles named under it.

use std::collections::BTreeMap;

use crate::text::{TextAlign, TextOutline, TextOverflow, TextShadow, TextStyle, TextWrap};

use super::look::Look;
use super::node::WidgetKind;

/// Named values the kind styles draw from. Plain data: a game edits a copy
/// and hands it to [`UiTree::set_theme`](super::UiTree::set_theme).
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    /// Colours, spacing, radii, fonts and text sizes.
    pub tokens: Tokens,
    /// One style per widget kind.
    pub kinds: KindStyles,
    /// Text styles, looks, sizes and sounds by name. Behind one pointer: the
    /// tree holds its theme, and the app re-inserts the tree each frame it
    /// paints, so what a theme names leaves the theme's size alone.
    pub names: Box<ThemeNames>,
}

impl Default for Theme {
    /// The built-in theme: a dark surface, the `sans` and `mono` families,
    /// the built-in text styles, no looks, no sizes and no sounds.
    fn default() -> Self {
        let tokens = Tokens::default();
        let kinds = KindStyles::for_tokens(&tokens);
        let names = Box::new(ThemeNames::for_tokens(&tokens));
        Self {
            tokens,
            kinds,
            names,
        }
    }
}

impl Theme {
    /// The text every root starts from: the body font at the base size,
    /// regular weight, the text colour.
    #[must_use]
    pub fn base_text(&self) -> TextStyle {
        TextStyle::new(
            self.tokens.fonts.body.clone(),
            self.tokens.text.size,
            self.tokens.text.line_height,
        )
        .with_color(self.tokens.colors.text)
    }

    /// The size named `name`, else `default`.
    #[must_use]
    pub fn size(&self, name: &str, default: f32) -> f32 {
        self.names.sizes.get(name).copied().unwrap_or(default)
    }

    /// The text style named `name`; `None` when the theme has none.
    #[must_use]
    pub fn text_style(&self, name: &str) -> Option<&NamedStyle> {
        self.names.text_styles.get(name)
    }

    /// The look named `name`; `None` when the theme has none.
    #[must_use]
    pub fn look(&self, name: &str) -> Option<&Look> {
        self.names.looks.get(name)
    }

    /// The menu sounds.
    #[must_use]
    pub fn sounds(&self) -> &ThemeSounds {
        &self.names.sounds
    }

    /// The style of `kind`.
    #[must_use]
    pub fn kind(&self, kind: WidgetKind) -> &KindStyle {
        match kind {
            // A mesh's own box looks like a panel (M57).
            WidgetKind::Panel | WidgetKind::Mesh => &self.kinds.panel,
            WidgetKind::Label => &self.kinds.label,
            WidgetKind::Button | WidgetKind::TextField => &self.kinds.button,
            WidgetKind::Image => &self.kinds.image,
            WidgetKind::Toggle => &self.kinds.toggle,
            WidgetKind::Slider => &self.kinds.slider,
        }
    }
}

/// What a [`Theme`] names: text styles, looks, sizes and the menu sounds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ThemeNames {
    /// Text styles by name, which a node takes with
    /// [`UiTree::set_text_style`](super::UiTree::set_text_style): the
    /// built-in ones ([`Self::for_tokens`]) and a theme file's.
    pub text_styles: BTreeMap<String, NamedStyle>,
    /// Looks by name, which a node takes with
    /// [`UiTree::set_look`](super::UiTree::set_look); none built in.
    pub looks: BTreeMap<String, Look>,
    /// Sizes by name, in UI units, read with [`Theme::size`]; none built in.
    pub sizes: BTreeMap<String, f32>,
    /// The menu sounds the UI plays.
    pub sounds: ThemeSounds,
}

impl ThemeNames {
    /// The built-in names for `tokens`: no looks, sizes or sounds, and the text
    /// styles `heading` (the heading family at the heading size, its line
    /// height in the body's proportion), `note` (the muted colour), `small`
    /// (13 on 18, muted), `mono` (the mono family) and `danger` (the danger
    /// colour).
    #[must_use]
    pub fn for_tokens(tokens: &Tokens) -> Self {
        Self {
            text_styles: built_in_text_styles(tokens),
            looks: BTreeMap::new(),
            sizes: BTreeMap::new(),
            sounds: ThemeSounds::default(),
        }
    }
}

/// A named text style: the text overrides a node naming it layers between
/// its look or its state variants and its own overrides, and the paint-only parts only
/// a named style carries, which pass down as text properties do: a theme's
/// kinds and a node's own overrides keep the size they have, since the app
/// re-inserts the tree, theme and all, each frame it paints.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NamedStyle {
    /// The text properties it sets.
    pub text: TextOverrides,
    /// The outline it draws around the text (P7-14), in the text's units.
    pub outline: Option<TextOutline>,
    /// The shadow it draws under the text (P7-14), in the text's units.
    pub shadow: Option<TextShadow>,
    /// A label naming it, or one naming none in a button that does, keeps to
    /// one line and shrinks to fit its box, down to this share of its size,
    /// in (0, 1]: its width, and a height fixed for it, or for a box it
    /// stands alone in or in the one row of.
    pub shrink: Option<f32>,
}

impl NamedStyle {
    /// Applies the set properties to `style`, the paint-only ones included.
    pub fn apply(&self, style: &mut TextStyle) {
        self.text.apply(style);
        if let Some(outline) = self.outline {
            style.outline = Some(outline);
        }
        if let Some(shadow) = self.shadow {
            style.shadow = Some(shadow);
        }
    }
}

impl From<TextOverrides> for NamedStyle {
    fn from(text: TextOverrides) -> Self {
        Self {
            text,
            ..Self::default()
        }
    }
}

/// [`ThemeNames::for_tokens`]' text styles.
fn built_in_text_styles(tokens: &Tokens) -> BTreeMap<String, NamedStyle> {
    let text = &tokens.text;
    let heading_line = text.heading_size * text.line_height / text.size;
    let muted = Some(tokens.colors.text_muted);
    [
        (
            "heading",
            TextOverrides {
                family: Some(tokens.fonts.heading.clone()),
                size: Some(text.heading_size),
                line_height: Some(heading_line).filter(|line| line.is_finite() && *line > 0.0),
                ..TextOverrides::default()
            },
        ),
        (
            "note",
            TextOverrides {
                color: muted,
                ..TextOverrides::default()
            },
        ),
        (
            "small",
            TextOverrides {
                size: Some(13.0),
                line_height: Some(18.0),
                color: muted,
                ..TextOverrides::default()
            },
        ),
        (
            "mono",
            TextOverrides {
                family: Some(tokens.fonts.mono.clone()),
                ..TextOverrides::default()
            },
        ),
        ("danger", text_color(tokens.colors.danger)),
    ]
    .into_iter()
    .map(|(name, text)| (name.to_owned(), NamedStyle::from(text)))
    .collect()
}

/// The menu sounds, by manifest sound ID; an unset one plays nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ThemeSounds {
    /// A focus move a navigation press made.
    pub focus: Option<String>,
    /// An activation.
    pub activate: Option<String>,
    /// A cancel, or a back button's activation.
    pub back: Option<String>,
}

/// WCAG's contrast ratio of two opaque sRGB colours, 1 to 21; alpha is
/// ignored.
#[must_use]
pub fn contrast_ratio(a: [u8; 4], b: [u8; 4]) -> f32 {
    let luminance = |color: [u8; 4]| {
        let channel = |value: u8| {
            let value = f32::from(value) / 255.0;
            if value <= 0.040_45 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(color[0]) + 0.7152 * channel(color[1]) + 0.0722 * channel(color[2])
    };
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The theme's token groups.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tokens {
    /// RGBA colours.
    pub colors: ColorTokens,
    /// Spacing steps.
    pub spacing: SpacingTokens,
    /// Corner radii.
    pub radii: RadiusTokens,
    /// Font families.
    pub fonts: FontTokens,
    /// Text sizes.
    pub text: TextTokens,
}

/// RGBA colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorTokens {
    /// The window behind every root.
    pub background: [u8; 4],
    /// Panels.
    pub surface: [u8; 4],
    /// Panel and button borders.
    pub border: [u8; 4],
    /// Body text.
    pub text: [u8; 4],
    /// Secondary text.
    pub text_muted: [u8; 4],
    /// Buttons and highlights.
    pub accent: [u8; 4],
    /// Text on the accent.
    pub accent_text: [u8; 4],
    /// The focus ring.
    pub focus: [u8; 4],
    /// Text of a disabled widget.
    pub disabled_text: [u8; 4],
    /// Destructive actions and warnings, such as a Delete button's text or
    /// a low-health bar (`D-184`). No built-in kind uses it.
    pub danger: [u8; 4],
    /// A modal screen's veil over the screens below; built in, the
    /// background at alpha 184. No built-in kind uses it.
    pub scrim: [u8; 4],
    /// A hovered or focused control's fill; built in, the surface. No
    /// built-in kind uses it.
    pub raised: [u8; 4],
}

impl Default for ColorTokens {
    fn default() -> Self {
        let background = [18, 18, 22, 255];
        let surface = [32, 33, 40, 255];
        Self {
            background,
            surface,
            border: [70, 72, 84, 255],
            text: [235, 235, 240, 255],
            text_muted: [160, 162, 175, 255],
            accent: [86, 156, 255, 255],
            accent_text: [255, 255, 255, 255],
            focus: [255, 196, 64, 255],
            disabled_text: [120, 122, 135, 255],
            danger: [255, 107, 107, 255],
            scrim: Self::scrim_of(background),
            raised: surface,
        }
    }
}

impl ColorTokens {
    /// The tokens' names, which a theme file's colour fields take in place
    /// of a colour.
    pub const NAMES: [&'static str; 12] = [
        "background",
        "surface",
        "border",
        "text",
        "text_muted",
        "accent",
        "accent_text",
        "focus",
        "disabled_text",
        "danger",
        "scrim",
        "raised",
    ];

    /// The colour of the token named `name`; `None` for a name not in
    /// [`Self::NAMES`].
    #[must_use]
    pub fn named(&self, name: &str) -> Option<[u8; 4]> {
        Some(match name {
            "background" => self.background,
            "surface" => self.surface,
            "border" => self.border,
            "text" => self.text,
            "text_muted" => self.text_muted,
            "accent" => self.accent,
            "accent_text" => self.accent_text,
            "focus" => self.focus,
            "disabled_text" => self.disabled_text,
            "danger" => self.danger,
            "scrim" => self.scrim,
            "raised" => self.raised,
            _ => return None,
        })
    }

    /// The built-in scrim over `background`: its colour at alpha 184.
    #[must_use]
    pub const fn scrim_of(background: [u8; 4]) -> [u8; 4] {
        [background[0], background[1], background[2], 184]
    }
}

/// Spacing steps in UI units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpacingTokens {
    /// Extra small.
    pub xs: f32,
    /// Small.
    pub sm: f32,
    /// Medium.
    pub md: f32,
    /// Large.
    pub lg: f32,
    /// Extra large.
    pub xl: f32,
}

impl Default for SpacingTokens {
    fn default() -> Self {
        Self {
            xs: 4.0,
            sm: 8.0,
            md: 12.0,
            lg: 16.0,
            xl: 24.0,
        }
    }
}

/// Corner radii in UI units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadiusTokens {
    /// Square corners.
    pub none: f32,
    /// Small.
    pub sm: f32,
    /// Medium.
    pub md: f32,
    /// Large.
    pub lg: f32,
}

impl Default for RadiusTokens {
    fn default() -> Self {
        Self {
            none: 0.0,
            sm: 2.0,
            md: 4.0,
            lg: 8.0,
        }
    }
}

/// Manifest `font_families` IDs (`D-115`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontTokens {
    /// Body text.
    pub body: String,
    /// Headings.
    pub heading: String,
    /// Monospaced text.
    pub mono: String,
}

impl Default for FontTokens {
    /// `sans`, `sans` and `mono`, the root manifest's families.
    fn default() -> Self {
        Self {
            body: "sans".to_owned(),
            heading: "sans".to_owned(),
            mono: "mono".to_owned(),
        }
    }
}

/// Base text sizes in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextTokens {
    /// Body size.
    pub size: f32,
    /// Body line height.
    pub line_height: f32,
    /// Heading size.
    pub heading_size: f32,
}

impl Default for TextTokens {
    fn default() -> Self {
        Self {
            size: 16.0,
            line_height: 20.0,
            heading_size: 24.0,
        }
    }
}

/// One [`KindStyle`] per [`WidgetKind`].
#[derive(Debug, Clone, PartialEq)]
pub struct KindStyles {
    /// Panels, roots included.
    pub panel: KindStyle,
    /// Labels.
    pub label: KindStyle,
    /// Buttons.
    pub button: KindStyle,
    /// Images.
    pub image: KindStyle,
    /// Toggles: the box in the background and border, the mark in the text
    /// colour.
    pub toggle: KindStyle,
    /// Sliders: the track in the background, the fill and thumb in the text
    /// colour, the thumb's border in the border colour and width.
    pub slider: KindStyle,
}

impl KindStyles {
    /// The built-in kind styles drawn from `tokens`: panels on the surface
    /// with a border, labels and images transparent, buttons on the accent
    /// with bold accent text, a focus-coloured border when focused, a lighter
    /// fill when hovered, a darker one when pressed and muted text when
    /// disabled. Toggles are a bordered surface box with an accent mark,
    /// lighter when hovered and darker when pressed; sliders a
    /// border-coloured track with an accent fill and thumb, lighter when
    /// hovered and darker when pressed. Both take the focus border when
    /// focused and the disabled text colour, their indicator's, when
    /// disabled.
    #[must_use]
    pub fn for_tokens(tokens: &Tokens) -> Self {
        let transparent = [0, 0, 0, 0];
        let focused = || StyleOverrides {
            border: Some(tokens.colors.focus),
            border_width: Some(2.0),
            ..StyleOverrides::default()
        };
        let plain = || {
            KindStyle::plain(VisualStyle {
                background: transparent,
                border: transparent,
                border_width: 0.0,
                corner_radius: tokens.radii.none,
                text: TextOverrides::default(),
            })
        };
        Self {
            panel: KindStyle::plain(VisualStyle {
                background: tokens.colors.surface,
                border: tokens.colors.border,
                border_width: 1.0,
                corner_radius: tokens.radii.md,
                text: TextOverrides::default(),
            }),
            label: plain(),
            image: plain(),
            button: KindStyle {
                normal: VisualStyle {
                    background: tokens.colors.accent,
                    border: tokens.colors.border,
                    border_width: 1.0,
                    corner_radius: tokens.radii.md,
                    text: TextOverrides {
                        color: Some(tokens.colors.accent_text),
                        weight: Some(600),
                        ..TextOverrides::default()
                    },
                },
                focused: StyleOverrides {
                    border: Some(tokens.colors.focus),
                    border_width: Some(2.0),
                    ..StyleOverrides::default()
                },
                disabled: StyleOverrides {
                    background: Some(tokens.colors.surface),
                    text: TextOverrides {
                        color: Some(tokens.colors.disabled_text),
                        ..TextOverrides::default()
                    },
                    ..StyleOverrides::default()
                },
                hovered: StyleOverrides {
                    background: Some(lighten(tokens.colors.accent, 24)),
                    ..StyleOverrides::default()
                },
                pressed: StyleOverrides {
                    background: Some(darken(tokens.colors.accent, 32)),
                    ..StyleOverrides::default()
                },
            },
            toggle: KindStyle {
                normal: VisualStyle {
                    background: tokens.colors.surface,
                    border: tokens.colors.border,
                    border_width: 1.0,
                    corner_radius: tokens.radii.sm,
                    text: text_color(tokens.colors.accent),
                },
                focused: focused(),
                disabled: StyleOverrides {
                    text: text_color(tokens.colors.disabled_text),
                    ..StyleOverrides::default()
                },
                hovered: StyleOverrides {
                    background: Some(lighten(tokens.colors.surface, 24)),
                    ..StyleOverrides::default()
                },
                pressed: StyleOverrides {
                    background: Some(darken(tokens.colors.surface, 16)),
                    ..StyleOverrides::default()
                },
            },
            slider: KindStyle {
                normal: VisualStyle {
                    background: tokens.colors.border,
                    border: tokens.colors.border,
                    border_width: 0.0,
                    corner_radius: tokens.radii.sm,
                    text: text_color(tokens.colors.accent),
                },
                focused: focused(),
                disabled: StyleOverrides {
                    text: text_color(tokens.colors.disabled_text),
                    ..StyleOverrides::default()
                },
                hovered: StyleOverrides {
                    text: text_color(lighten(tokens.colors.accent, 24)),
                    ..StyleOverrides::default()
                },
                pressed: StyleOverrides {
                    text: text_color(darken(tokens.colors.accent, 32)),
                    ..StyleOverrides::default()
                },
            },
        }
    }
}

fn text_color(color: [u8; 4]) -> TextOverrides {
    TextOverrides {
        color: Some(color),
        ..TextOverrides::default()
    }
}

fn lighten(color: [u8; 4], by: u8) -> [u8; 4] {
    let [r, g, b, a] = color;
    [
        r.saturating_add(by),
        g.saturating_add(by),
        b.saturating_add(by),
        a,
    ]
}

fn darken(color: [u8; 4], by: u8) -> [u8; 4] {
    let [r, g, b, a] = color;
    [
        r.saturating_sub(by),
        g.saturating_sub(by),
        b.saturating_sub(by),
        a,
    ]
}

/// A kind's look: its normal visual and the overrides each state applies.
/// An enabled widget layers `focused`, `hovered` and `pressed` in that
/// order, each over the last; a disabled one applies `disabled` alone (`D-149`).
#[derive(Debug, Clone, PartialEq)]
pub struct KindStyle {
    /// The enabled, unfocused look.
    pub normal: VisualStyle,
    /// Applied while the widget holds keyboard focus and focus is visible.
    pub focused: StyleOverrides,
    /// Applied alone while the widget is disabled.
    pub disabled: StyleOverrides,
    /// Applied over `focused` while the pointer is over the widget.
    pub hovered: StyleOverrides,
    /// Applied over `hovered` while the widget is pressed.
    pub pressed: StyleOverrides,
}

impl KindStyle {
    /// `normal` with no state variants.
    #[must_use]
    pub fn plain(normal: VisualStyle) -> Self {
        Self {
            normal,
            focused: StyleOverrides::default(),
            disabled: StyleOverrides::default(),
            hovered: StyleOverrides::default(),
            pressed: StyleOverrides::default(),
        }
    }

    /// The overrides `state` applies; none for `Normal`.
    #[must_use]
    pub fn variant(&self, state: WidgetState) -> Option<&StyleOverrides> {
        match state {
            WidgetState::Normal => None,
            WidgetState::Focused => Some(&self.focused),
            WidgetState::Disabled => Some(&self.disabled),
            WidgetState::Hovered => Some(&self.hovered),
            WidgetState::Pressed => Some(&self.pressed),
        }
    }
}

/// A complete non-text look plus the text overrides a kind applies to the
/// text under it.
#[derive(Debug, Clone, PartialEq)]
pub struct VisualStyle {
    /// Fill colour.
    pub background: [u8; 4],
    /// Border colour.
    pub border: [u8; 4],
    /// Border width in UI units; zero for none.
    pub border_width: f32,
    /// Corner radius in UI units.
    pub corner_radius: f32,
    /// Text changes for this widget and everything under it.
    pub text: TextOverrides,
}

/// Optional changes to a [`VisualStyle`]: a state variant's, or a node's own
/// through [`UiTree::set_overrides`](super::UiTree::set_overrides).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StyleOverrides {
    /// Fill colour.
    pub background: Option<[u8; 4]>,
    /// Border colour.
    pub border: Option<[u8; 4]>,
    /// Border width.
    pub border_width: Option<f32>,
    /// Corner radius.
    pub corner_radius: Option<f32>,
    /// Text changes for this widget and everything under it.
    pub text: TextOverrides,
}

impl StyleOverrides {
    /// Applies the non-text overrides to `visual`; the text ones are applied
    /// separately, since they inherit.
    pub fn apply_visual(&self, visual: &mut VisualStyle) {
        if let Some(background) = self.background {
            visual.background = background;
        }
        if let Some(border) = self.border {
            visual.border = border;
        }
        if let Some(border_width) = self.border_width {
            visual.border_width = border_width;
        }
        if let Some(corner_radius) = self.corner_radius {
            visual.corner_radius = corner_radius;
        }
    }
}

/// Optional text properties; each `Some` replaces the inherited value. The
/// only properties that pass down the tree (w01 §14).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextOverrides {
    /// A `font_families` ID.
    pub family: Option<String>,
    /// Font size in pixels.
    pub size: Option<f32>,
    /// Line height in pixels.
    pub line_height: Option<f32>,
    /// Weight, 100–900.
    pub weight: Option<u16>,
    /// Italic.
    pub italic: Option<bool>,
    /// RGBA colour.
    pub color: Option<[u8; 4]>,
    /// Line alignment.
    pub align: Option<TextAlign>,
    /// Line breaking.
    pub wrap: Option<TextWrap>,
    /// Text that does not fit.
    pub overflow: Option<TextOverflow>,
    /// Space added after each glyph, in em, as `TextLayout::letter_spacing`
    /// takes it; passes down the tree with the other text properties. A
    /// value that is not finite is ignored.
    pub letter_spacing: Option<f32>,
}

impl TextOverrides {
    /// Whether every property is left as inherited.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Applies the set properties to `style`.
    pub fn apply(&self, style: &mut TextStyle) {
        if let Some(family) = &self.family {
            style.family.clone_from(family);
        }
        if let Some(size) = self.size {
            style.size = size;
        }
        if let Some(line_height) = self.line_height {
            style.line_height = line_height;
        }
        if let Some(weight) = self.weight {
            style.weight = weight;
        }
        if let Some(italic) = self.italic {
            style.italic = italic;
        }
        if let Some(color) = self.color {
            style.color = color;
        }
        if let Some(align) = self.align {
            style.layout.align = align;
        }
        if let Some(wrap) = self.wrap {
            style.layout.wrap = wrap;
        }
        if let Some(overflow) = self.overflow {
            style.layout.overflow = overflow;
        }
        if let Some(letter_spacing) = self.letter_spacing.filter(|value| value.is_finite()) {
            style.layout.letter_spacing = letter_spacing;
        }
    }
}

/// A state whose variant a widget's style applies (`D-149`). An enabled
/// widget layers `Focused`, `Hovered` and `Pressed` in that order; a
/// disabled one is `Disabled` alone, since it holds no focus and the pointer
/// does not act on it.
/// [`UiTree::widget_state`](super::UiTree::widget_state) names the top
/// layer: `Disabled`, then `Pressed`, `Hovered`, `Focused`, `Normal`.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum WidgetState {
    /// Enabled, with no state applied.
    #[default]
    Normal,
    /// Holding keyboard focus while focus is visible.
    Focused,
    /// Disabled.
    Disabled,
    /// Under the pointer: the hovered target.
    Hovered,
    /// Pressed: captured by a press with the pointer over it.
    Pressed,
}

/// Rises on every [`UiTree::set_theme`](super::UiTree::set_theme); part of
/// the resolution cache key.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ThemeEpoch(u64);

impl ThemeEpoch {
    /// The epoch after this one.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0 + 1)
    }

    /// The count.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// A widget's style after resolution: the kind's normal visual, then the
/// state variants in layer order, then its look's levels, then the node's
/// own overrides; text inherited down the tree with the same layers applied
/// at every node.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedStyle {
    /// Fill colour.
    pub background: [u8; 4],
    /// Border colour.
    pub border: [u8; 4],
    /// Border width in UI units.
    pub border_width: f32,
    /// Corner radius in UI units.
    pub corner_radius: f32,
    /// The text style a label under this widget shapes with.
    pub text: TextStyle,
}

impl ResolvedStyle {
    /// Whether `other` lays text out differently: any text property but the
    /// colour.
    #[must_use]
    pub fn text_measures_differently(&self, other: &Self) -> bool {
        let (a, b) = (&self.text, &other.text);
        a.family != b.family
            || a.weight != b.weight
            || a.italic != b.italic
            || a.size != b.size
            || a.line_height != b.line_height
            || a.layout != b.layout
    }
}

/// Resolves one widget: `kind`'s normal visual, then the `state` variant,
/// then the node's own `overrides`, each layer's non-text properties
/// replacing and its text overrides applied to `parent_text` in order.
#[must_use]
pub fn resolve(
    theme: &Theme,
    kind: WidgetKind,
    state: WidgetState,
    overrides: &StyleOverrides,
    parent_text: &TextStyle,
) -> ResolvedStyle {
    let layers = Layers {
        states: &[state],
        ..Layers::default()
    };
    resolve_layers(theme, kind, &layers, overrides, parent_text)
}

/// What a node brings to its resolution between its kind and its own
/// overrides, in the order it applies.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Layers<'a> {
    /// The states whose variants its kind and its look apply, in order;
    /// `Normal` applies nothing.
    pub(crate) states: &'a [WidgetState],
    /// Whether its kind's surface and border are left out.
    pub(crate) bare: bool,
    /// The look it names.
    pub(crate) look: Option<&'a Look>,
    /// The text style it names.
    pub(crate) named: Option<&'a NamedStyle>,
    /// That style's ink in the look over it.
    pub(crate) ink: Option<[u8; 4]>,
}

/// [`resolve`] with every one of `layers` applied, the tree's way.
pub(crate) fn resolve_layers(
    theme: &Theme,
    kind: WidgetKind,
    layers: &Layers,
    overrides: &StyleOverrides,
    parent_text: &TextStyle,
) -> ResolvedStyle {
    let kind_style = theme.kind(kind);
    let mut visual = kind_style.normal.clone();
    let mut text = parent_text.clone();
    visual.text.apply(&mut text);
    let variants = layers.states.iter();
    for variant in variants.filter_map(|state| kind_style.variant(*state)) {
        variant.apply_visual(&mut visual);
        variant.text.apply(&mut text);
    }
    if layers.bare {
        (visual.background, visual.border) = ([0; 4], [0; 4]);
        visual.border_width = 0.0;
    }
    for level in layers
        .look
        .iter()
        .flat_map(|look| look.applied(layers.states))
    {
        level.style.apply_visual(&mut visual);
        level.style.text.apply(&mut text);
    }
    if let Some(named) = layers.named {
        named.apply(&mut text);
    }
    if let Some(ink) = layers.ink {
        text.color = ink;
    }
    overrides.apply_visual(&mut visual);
    overrides.text.apply(&mut text);
    ResolvedStyle {
        background: visual.background,
        border: visual.border,
        border_width: visual.border_width,
        corner_radius: visual.corner_radius,
        text,
    }
}
