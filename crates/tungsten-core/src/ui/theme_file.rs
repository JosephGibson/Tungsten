//! The theme asset (w01 §14, Q9): a JSON file of optional fields over
//! [`Theme::default`], read into a serde model and mapped onto a [`Theme`].
//! The manifest's `ui_themes` section names the files; [`UiThemeRegistry`]
//! holds the loaded themes by ID for a tree to apply and a reload to
//! replace. Colours are `#rrggbb` or `#rrggbbaa`, authored in sRGB and kept
//! as `[u8; 4]`; the pipelines decode them (Q8). Any colour field may name a
//! colour token instead, resolved once the file's tokens are known.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Map, Value, json};
use thiserror::Error;

use crate::text::{EllipsisAt, TextAlign, TextOutline, TextOverflow, TextShadow, TextWrap};

use super::look::{Look, LookState, LookTrack};
use super::screen_file::closed;
use super::theme::{
    ColorTokens, KindStyle, KindStyles, NamedStyle, StyleOverrides, TextOverrides, Theme,
    ThemeNames, ThemeSounds, Tokens, VisualStyle,
};

/// Why a theme file did not load.
#[derive(Debug, Error)]
pub enum ThemeFileError {
    /// The file could not be read.
    #[error("failed to read ui theme '{path}': {source}")]
    Io {
        /// The file.
        path: String,
        /// The read error.
        source: std::io::Error,
    },
    /// The file is not a theme: bad JSON, an unknown field, a bad colour or
    /// an unknown token name.
    #[error("invalid ui theme '{path}': {source}")]
    Parse {
        /// The file.
        path: String,
        /// The parse error.
        source: serde_json::Error,
    },
}

/// A theme file: every field optional, each `Some` replacing the built-in
/// theme's value. `tokens` holds the token groups; `kinds` holds, per widget
/// kind (`panel`, `label`, `button`, `image`, `toggle`, `slider`), a
/// `normal` look and the `focused`, `disabled`, `hovered` and `pressed`
/// variants, each merged over the kind's built-in one; `looks` holds looks
/// by name ([`Look`]), each a kind state's fields at rest with a `picture`,
/// a `frame` and its `outset`, `inks` by text style name and a scroll
/// panel's `track` (`{ "width", "color", "thumb" }`), and what `focused`,
/// `disabled`, `hovered` and `pressed` change of all but the track;
/// `text_styles` holds text objects by name, each merged over the built-in
/// style of its name, which alone take an `outline` (`{ "color", "width" }`)
/// and a `shadow` (`{ "color", "offset": [x, y] }`) in the text's units and
/// a `shrink`, the least share of its size a label shrinks to on one line,
/// in (0, 1];
/// `sizes` holds sizes by name in UI units, finite and at least 0; `sounds`
/// holds the `focus`, `activate` and `back` sounds' manifest IDs. A colour
/// field takes `#rrggbb`, `#rrggbbaa` or a colour token's name
/// ([`ColorTokens::NAMES`]), read from the tokens the file makes; a name in
/// `tokens.colors` reads the file's literal colours. An unknown field or
/// token name, or an ink for a text style the theme lacks, is an error, a
/// name's with its field path.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ThemeFile {
    tokens: TokensFile,
    kinds: KindsFile,
    looks: BTreeMap<String, LookFile>,
    text_styles: BTreeMap<String, TextFile>,
    sizes: BTreeMap<String, f32>,
    sounds: SoundsFile,
}

impl ThemeFile {
    /// Reads and parses `path`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ThemeFileError> {
        let path = path.as_ref();
        let contents = std::fs::read_to_string(path).map_err(|source| ThemeFileError::Io {
            path: path.display().to_string(),
            source,
        })?;
        Self::from_json(&contents).map_err(|source| ThemeFileError::Parse {
            path: path.display().to_string(),
            source,
        })
    }

    /// Parses theme JSON: one object, as the file format describes, its
    /// token names resolved.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let value: serde_json::Value = serde_json::from_str(json)?;
        if !value.is_object() {
            return Err(de::Error::custom("a theme file is a JSON object"));
        }
        let mut file: Self = serde_json::from_value(value)?;
        file.resolve_names().map_err(de::Error::custom)?;
        Ok(file)
    }

    /// Checks the sizes and the looks and turns every colour token's name
    /// into the token's colour: the token fields' first, against the file's
    /// literal colours, then the rest against the tokens the file makes.
    fn resolve_names(&mut self) -> Result<(), String> {
        for (name, size) in &self.sizes {
            if !(size.is_finite() && *size >= 0.0) {
                return Err(format!(
                    "sizes.{name}: {size} is not a finite number at or above 0"
                ));
            }
        }
        let literal = self.tokens.colors.tokens();
        for (name, value) in self.tokens.colors.fields() {
            resolve(value, &literal, &|| format!("tokens.colors.{name}"))?;
        }
        let tokens = self.tokens.colors.tokens();
        for (kind, file) in self.kinds.fields() {
            let Some(file) = file else {
                continue;
            };
            for (state, overrides) in file.fields() {
                let path = |field: &str| format!("kinds.{kind}.{state}.{field}");
                resolve(&mut overrides.background, &tokens, &|| path("background"))?;
                resolve(&mut overrides.border, &tokens, &|| path("border"))?;
                overrides.text.resolve_unnamed(&tokens, &path)?;
            }
        }
        for (name, text) in &mut self.text_styles {
            text.resolve(&tokens, &|field| format!("text_styles.{name}.{field}"))?;
        }
        let built_in = ThemeNames::for_tokens(&Tokens::default()).text_styles;
        let styles = &self.text_styles;
        let styled = |name: &str| styles.contains_key(name) || built_in.contains_key(name);
        for (name, look) in &mut self.looks {
            look.resolve(&tokens, &styled, &format!("looks.{name}"))?;
        }
        Ok(())
    }

    /// The theme: the built-in tokens under this file's, the kind styles
    /// drawn from those tokens, then each named kind's fields over them.
    #[must_use]
    pub fn into_theme(self) -> Theme {
        let mut tokens = Tokens::default();
        self.tokens.apply(&mut tokens);
        let mut kinds = KindStyles::for_tokens(&tokens);
        let KindsFile {
            panel,
            label,
            button,
            image,
            toggle,
            slider,
        } = self.kinds;
        for (file, kind) in [
            (panel, &mut kinds.panel),
            (label, &mut kinds.label),
            (button, &mut kinds.button),
            (image, &mut kinds.image),
            (toggle, &mut kinds.toggle),
            (slider, &mut kinds.slider),
        ] {
            if let Some(file) = file {
                file.apply(kind);
            }
        }
        let mut names = ThemeNames::for_tokens(&tokens);
        for (name, file) in self.text_styles {
            file.apply_named(names.text_styles.entry(name).or_default());
        }
        for (name, look) in self.looks {
            names.looks.insert(name, look.into_look());
        }
        names.sizes = self.sizes;
        names.sounds = ThemeSounds {
            focus: self.sounds.focus,
            activate: self.sounds.activate,
            back: self.sounds.back,
        };
        Theme {
            tokens,
            kinds,
            names: Box::new(names),
        }
    }
}

/// A colour field's value: an sRGB colour parsed from `#rrggbb` or
/// `#rrggbbaa`, or a colour token's name, which
/// [`ThemeFile::from_json`] turns into the token's colour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Color {
    Rgba([u8; 4]),
    Token(String),
}

impl Color {
    /// The colour; a name left unresolved, which no parsed file holds, reads
    /// transparent.
    fn rgba(&self) -> [u8; 4] {
        match self {
            Self::Rgba(rgba) => *rgba,
            Self::Token(_) => [0; 4],
        }
    }

    /// Turns the colour, when it names a token, into that token's colour in
    /// `tokens`; an unknown name is an error naming `path`.
    fn resolve(&mut self, tokens: &ColorTokens, path: &dyn Fn() -> String) -> Result<(), String> {
        let Self::Token(name) = self else {
            return Ok(());
        };
        let Some(rgba) = tokens.named(name) else {
            return Err(format!(
                "{}: colour '{name}' is not #rrggbb, #rrggbbaa or a colour token's name ({})",
                path(),
                ColorTokens::NAMES.join(", ")
            ));
        };
        *self = Self::Rgba(rgba);
        Ok(())
    }
}

/// `#rrggbb` when opaque, else `#rrggbbaa`; a token by its name.
impl Serialize for Color {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Rgba([r, g, b, 255]) => {
                serializer.serialize_str(&format!("#{r:02x}{g:02x}{b:02x}"))
            }
            Self::Rgba([r, g, b, a]) => {
                serializer.serialize_str(&format!("#{r:02x}{g:02x}{b:02x}{a:02x}"))
            }
            Self::Token(name) => serializer.serialize_str(name),
        }
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        if text.starts_with('#') {
            parse_color(&text)
                .map(Color::Rgba)
                .map_err(de::Error::custom)
        } else {
            Ok(Color::Token(text))
        }
    }
}

/// [`Color::resolve`] on a field that may be unset.
pub(crate) fn resolve(
    color: &mut Option<Color>,
    tokens: &ColorTokens,
    path: &dyn Fn() -> String,
) -> Result<(), String> {
    color
        .as_mut()
        .map_or(Ok(()), |color| color.resolve(tokens, path))
}

/// A `line_height`: finite and above zero, since the text engine cannot lay a
/// line out at zero (cosmic-text asserts it). `null` is no value.
fn line_height<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<f32>, D::Error> {
    match Option::<f32>::deserialize(deserializer)? {
        Some(value) if !(value.is_finite() && value > 0.0) => Err(de::Error::custom(format!(
            "line_height {value} is not a finite number above 0"
        ))),
        value => Ok(value),
    }
}

/// `#rrggbb` (opaque) or `#rrggbbaa`, case-insensitive.
pub(crate) fn parse_color(text: &str) -> Result<[u8; 4], String> {
    let invalid = || format!("colour '{text}' is not #rrggbb or #rrggbbaa");
    let hex = text.strip_prefix('#').ok_or_else(invalid)?;
    // Hex digits alone: `from_str_radix` would take a pair's leading `+`.
    if hex.len() != 6 && hex.len() != 8 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(invalid());
    }
    let mut out = [0, 0, 0, 255];
    for (i, pair) in hex.as_bytes().chunks(2).enumerate() {
        let pair = std::str::from_utf8(pair).map_err(|_| invalid())?;
        out[i] = u8::from_str_radix(pair, 16).map_err(|_| invalid())?;
    }
    Ok(out)
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct TokensFile {
    colors: ColorsFile,
    spacing: SpacingFile,
    radii: RadiiFile,
    fonts: FontsFile,
    text: TextTokensFile,
}

impl TokensFile {
    fn apply(self, tokens: &mut Tokens) {
        tokens.colors = self.colors.tokens();
        let spacing = &mut tokens.spacing;
        for (value, slot) in [
            (self.spacing.xs, &mut spacing.xs),
            (self.spacing.sm, &mut spacing.sm),
            (self.spacing.md, &mut spacing.md),
            (self.spacing.lg, &mut spacing.lg),
            (self.spacing.xl, &mut spacing.xl),
        ] {
            if let Some(value) = value {
                *slot = value;
            }
        }
        let radii = &mut tokens.radii;
        for (value, slot) in [
            (self.radii.none, &mut radii.none),
            (self.radii.sm, &mut radii.sm),
            (self.radii.md, &mut radii.md),
            (self.radii.lg, &mut radii.lg),
        ] {
            if let Some(value) = value {
                *slot = value;
            }
        }
        let fonts = &mut tokens.fonts;
        for (value, slot) in [
            (self.fonts.body, &mut fonts.body),
            (self.fonts.heading, &mut fonts.heading),
            (self.fonts.mono, &mut fonts.mono),
        ] {
            if let Some(value) = value {
                *slot = value;
            }
        }
        let text = &mut tokens.text;
        for (value, slot) in [
            (self.text.size, &mut text.size),
            (self.text.line_height, &mut text.line_height),
            (self.text.heading_size, &mut text.heading_size),
        ] {
            if let Some(value) = value {
                *slot = value;
            }
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ColorsFile {
    background: Option<Color>,
    surface: Option<Color>,
    border: Option<Color>,
    text: Option<Color>,
    text_muted: Option<Color>,
    accent: Option<Color>,
    accent_text: Option<Color>,
    focus: Option<Color>,
    disabled_text: Option<Color>,
    danger: Option<Color>,
    scrim: Option<Color>,
    raised: Option<Color>,
}

impl ColorsFile {
    /// Each field by its token's name.
    fn fields(&mut self) -> [(&'static str, &mut Option<Color>); 12] {
        [
            ("background", &mut self.background),
            ("surface", &mut self.surface),
            ("border", &mut self.border),
            ("text", &mut self.text),
            ("text_muted", &mut self.text_muted),
            ("accent", &mut self.accent),
            ("accent_text", &mut self.accent_text),
            ("focus", &mut self.focus),
            ("disabled_text", &mut self.disabled_text),
            ("danger", &mut self.danger),
            ("scrim", &mut self.scrim),
            ("raised", &mut self.raised),
        ]
    }

    /// The colour tokens: the built-in ones under this file's colours, an
    /// unset scrim the background's and an unset raised fill the surface.
    /// Names not yet resolved are left out.
    fn tokens(&self) -> ColorTokens {
        let mut tokens = ColorTokens::default();
        let mut file = self.clone();
        let (scrim, raised) = (self.scrim.is_some(), self.raised.is_some());
        for (name, value) in file.fields() {
            if let Some(Color::Rgba(rgba)) = value
                && let Some(slot) = token_slot(&mut tokens, name)
            {
                *slot = *rgba;
            }
        }
        if !scrim {
            tokens.scrim = ColorTokens::scrim_of(tokens.background);
        }
        if !raised {
            tokens.raised = tokens.surface;
        }
        tokens
    }
}

/// The token named `name` in `tokens`.
fn token_slot<'a>(tokens: &'a mut ColorTokens, name: &str) -> Option<&'a mut [u8; 4]> {
    Some(match name {
        "background" => &mut tokens.background,
        "surface" => &mut tokens.surface,
        "border" => &mut tokens.border,
        "text" => &mut tokens.text,
        "text_muted" => &mut tokens.text_muted,
        "accent" => &mut tokens.accent,
        "accent_text" => &mut tokens.accent_text,
        "focus" => &mut tokens.focus,
        "disabled_text" => &mut tokens.disabled_text,
        "danger" => &mut tokens.danger,
        "scrim" => &mut tokens.scrim,
        "raised" => &mut tokens.raised,
        _ => return None,
    })
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct SpacingFile {
    xs: Option<f32>,
    sm: Option<f32>,
    md: Option<f32>,
    lg: Option<f32>,
    xl: Option<f32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct RadiiFile {
    none: Option<f32>,
    sm: Option<f32>,
    md: Option<f32>,
    lg: Option<f32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct FontsFile {
    body: Option<String>,
    heading: Option<String>,
    mono: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct TextTokensFile {
    size: Option<f32>,
    #[serde(deserialize_with = "line_height")]
    line_height: Option<f32>,
    heading_size: Option<f32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct KindsFile {
    panel: Option<KindFile>,
    label: Option<KindFile>,
    button: Option<KindFile>,
    image: Option<KindFile>,
    toggle: Option<KindFile>,
    slider: Option<KindFile>,
}

impl KindsFile {
    /// Each kind by its name.
    fn fields(&mut self) -> [(&'static str, &mut Option<KindFile>); 6] {
        [
            ("panel", &mut self.panel),
            ("label", &mut self.label),
            ("button", &mut self.button),
            ("image", &mut self.image),
            ("toggle", &mut self.toggle),
            ("slider", &mut self.slider),
        ]
    }
}

/// The `sounds` object: the menu sounds' manifest IDs.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct SoundsFile {
    focus: Option<String>,
    activate: Option<String>,
    back: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct KindFile {
    normal: OverridesFile,
    focused: OverridesFile,
    disabled: OverridesFile,
    hovered: OverridesFile,
    pressed: OverridesFile,
}

impl KindFile {
    /// Each state's overrides by its name.
    fn fields(&mut self) -> [(&'static str, &mut OverridesFile); 5] {
        [
            ("normal", &mut self.normal),
            ("focused", &mut self.focused),
            ("disabled", &mut self.disabled),
            ("hovered", &mut self.hovered),
            ("pressed", &mut self.pressed),
        ]
    }

    fn apply(self, kind: &mut KindStyle) {
        self.normal.apply_visual(&mut kind.normal);
        self.focused.apply_overrides(&mut kind.focused);
        self.disabled.apply_overrides(&mut kind.disabled);
        self.hovered.apply_overrides(&mut kind.hovered);
        self.pressed.apply_overrides(&mut kind.pressed);
    }
}

/// An overrides object: a kind state's in a theme file, a node's own in a
/// screen file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct OverridesFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) background: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) border: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) border_width: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) corner_radius: Option<f32>,
    #[serde(skip_serializing_if = "TextFile::is_empty")]
    pub(crate) text: TextFile,
}

impl OverridesFile {
    fn apply_visual(self, visual: &mut VisualStyle) {
        if let Some(background) = &self.background {
            visual.background = background.rgba();
        }
        if let Some(border) = &self.border {
            visual.border = border.rgba();
        }
        if let Some(border_width) = self.border_width {
            visual.border_width = border_width;
        }
        if let Some(corner_radius) = self.corner_radius {
            visual.corner_radius = corner_radius;
        }
        self.text.apply(&mut visual.text);
    }

    pub(crate) fn apply_overrides(self, overrides: &mut StyleOverrides) {
        if let Some(background) = &self.background {
            overrides.background = Some(background.rgba());
        }
        if let Some(border) = &self.border {
            overrides.border = Some(border.rgba());
        }
        if let Some(border_width) = self.border_width {
            overrides.border_width = Some(border_width);
        }
        if let Some(corner_radius) = self.corner_radius {
            overrides.corner_radius = Some(corner_radius);
        }
        self.text.apply(&mut overrides.text);
    }
}

/// A look in a theme file: its level at rest, the levels its states add and
/// a scroll panel's track. A state is one too, held by [`Self::resolve`] to
/// hold neither.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct LookFile {
    background: Option<Color>,
    border: Option<Color>,
    border_width: Option<f32>,
    corner_radius: Option<f32>,
    text: TextFile,
    picture: Option<String>,
    frame: Option<String>,
    outset: Option<f32>,
    inks: BTreeMap<String, Color>,
    focused: Option<Box<LookFile>>,
    disabled: Option<Box<LookFile>>,
    hovered: Option<Box<LookFile>>,
    pressed: Option<Box<LookFile>>,
    track: Option<LookTrackFile>,
}

/// A look's `track`: its width in UI units and its two colours, all
/// required.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct LookTrackFile {
    width: f32,
    color: Color,
    thumb: Color,
}

impl LookFile {
    /// Each state's level by its name.
    fn states(&mut self) -> [(&'static str, &mut Option<Box<Self>>); 4] {
        [
            ("focused", &mut self.focused),
            ("disabled", &mut self.disabled),
            ("hovered", &mut self.hovered),
            ("pressed", &mut self.pressed),
        ]
    }

    /// Checks the look at `path` and turns its colour names into colours;
    /// `styled` tells whether the theme has a text style.
    fn resolve(
        &mut self,
        tokens: &ColorTokens,
        styled: &dyn Fn(&str) -> bool,
        path: &str,
    ) -> Result<(), String> {
        self.resolve_level(tokens, styled, path)?;
        if let Some(track) = &mut self.track {
            let width = track.width;
            if !(width.is_finite() && width > 0.0) {
                return Err(format!(
                    "{path}.track.width: {width} is not a finite number above 0"
                ));
            }
            for (field, color) in [("color", &mut track.color), ("thumb", &mut track.thumb)] {
                color.resolve(tokens, &|| format!("{path}.track.{field}"))?;
            }
        }
        for (state, level) in self.states() {
            let Some(level) = level else {
                continue;
            };
            let path = format!("{path}.{state}");
            if level.track.is_some() {
                return Err(format!("{path}.track: a look has one track, at rest"));
            }
            if let Some((inner, _)) = level.states().into_iter().find(|(_, each)| each.is_some()) {
                return Err(format!("{path}.{inner}: a state holds no state of its own"));
            }
            level.resolve_level(tokens, styled, &path)?;
        }
        Ok(())
    }

    /// [`Self::resolve`] for the fields a look and its states share.
    fn resolve_level(
        &mut self,
        tokens: &ColorTokens,
        styled: &dyn Fn(&str) -> bool,
        path: &str,
    ) -> Result<(), String> {
        let at = |field: &str| format!("{path}.{field}");
        resolve(&mut self.background, tokens, &|| at("background"))?;
        resolve(&mut self.border, tokens, &|| at("border"))?;
        self.text.resolve_unnamed(tokens, &at)?;
        for (style, ink) in &mut self.inks {
            let path = at(&format!("inks.{style}"));
            if !styled(style) {
                return Err(format!("{path}: the theme has no text style '{style}'"));
            }
            ink.resolve(tokens, &|| path.clone())?;
        }
        for (field, sprite) in [("picture", &self.picture), ("frame", &self.frame)] {
            if sprite.as_deref() == Some("") {
                return Err(format!("{}: a sprite's name is not empty", at(field)));
            }
        }
        if self.outset.is_some_and(|outset| !outset.is_finite()) {
            return Err(format!("{}: an outset is finite", at("outset")));
        }
        Ok(())
    }

    fn into_look(mut self) -> Look {
        let level = |level: &mut Option<Box<Self>>| {
            level
                .take()
                .map_or_else(LookState::default, |level| level.into_level())
        };
        Look {
            focused: level(&mut self.focused),
            disabled: level(&mut self.disabled),
            hovered: level(&mut self.hovered),
            pressed: level(&mut self.pressed),
            track: self.track.take().map(|track| LookTrack {
                width: track.width,
                color: track.color.rgba(),
                thumb: track.thumb.rgba(),
            }),
            rest: self.into_level(),
        }
    }

    /// The look's own level, its states left out.
    fn into_level(self) -> LookState {
        let mut style = StyleOverrides::default();
        let overrides = OverridesFile {
            background: self.background,
            border: self.border,
            border_width: self.border_width,
            corner_radius: self.corner_radius,
            text: self.text,
        };
        overrides.apply_overrides(&mut style);
        let inks = self.inks.into_iter();
        LookState {
            style,
            picture: self.picture,
            frame: self.frame,
            outset: self.outset,
            inks: inks.map(|(style, ink)| (style, ink.rgba())).collect(),
        }
    }
}

/// A text object: a named style's in a theme file, or an overrides
/// object's `text`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct TextFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) family: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) size: Option<f32>,
    #[serde(
        deserialize_with = "line_height",
        skip_serializing_if = "Option::is_none"
    )]
    pub(crate) line_height: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) weight: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) italic: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) color: Option<Color>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) align: Option<AlignFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) wrap: Option<WrapFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) overflow: Option<OverflowFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) letter_spacing: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) outline: Option<OutlineFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) shadow: Option<ShadowFile>,
    #[serde(deserialize_with = "shrink", skip_serializing_if = "Option::is_none")]
    pub(crate) shrink: Option<f32>,
}

/// A `shrink`: in (0, 1]. `null` is no value.
fn shrink<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<f32>, D::Error> {
    match Option::<f32>::deserialize(deserializer)? {
        Some(value) if !(value > 0.0 && value <= 1.0) => Err(de::Error::custom(format!(
            "shrink {value} is not in (0, 1]"
        ))),
        value => Ok(value),
    }
}

/// A text object's `outline`: its colour and width, both required.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OutlineFile {
    color: Color,
    #[serde(deserialize_with = "effect_length")]
    width: f32,
}

/// A text object's `shadow`: its colour and `[x, y]` offset, both required.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ShadowFile {
    color: Color,
    offset: [f32; 2],
}

/// An outline's width: finite and at least 0; 0 draws none.
fn effect_length<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    let value = f32::deserialize(deserializer)?;
    if value.is_finite() && value >= 0.0 {
        Ok(value)
    } else {
        Err(de::Error::custom(format!(
            "outline width {value} is not a finite number at or above 0"
        )))
    }
}

impl TextFile {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The first field set that only a named style takes.
    pub(crate) fn named_only(&self) -> Option<&'static str> {
        if self.outline.is_some() {
            Some("outline")
        } else if self.shadow.is_some() {
            Some("shadow")
        } else if self.shrink.is_some() {
            Some("shrink")
        } else {
            None
        }
    }

    /// [`Self::apply`] into a named style, the fields only it takes
    /// included.
    fn apply_named(self, style: &mut NamedStyle) {
        if let Some(shrink) = self.shrink {
            style.shrink = Some(shrink);
        }
        if let Some(outline) = &self.outline {
            style.outline = Some(TextOutline::new(outline.color.rgba(), outline.width));
        }
        if let Some(shadow) = &self.shadow {
            let offset = shadow.offset.into();
            style.shadow = Some(TextShadow::new(shadow.color.rgba(), offset));
        }
        self.apply(&mut style.text);
    }

    /// [`Self::resolve`] for an overrides object's `text`, whose fields
    /// that only a named style takes are an error; `path` is the object's.
    fn resolve_unnamed(
        &mut self,
        tokens: &ColorTokens,
        path: &dyn Fn(&str) -> String,
    ) -> Result<(), String> {
        let path = |field: &str| path(&format!("text.{field}"));
        if let Some(field) = self.named_only() {
            return Err(format!(
                "{}: an {field} belongs to a named style, in text_styles",
                path(field)
            ));
        }
        self.resolve(tokens, &path)
    }

    /// Turns the colour fields' token names into colours, an unknown one an
    /// error at `path` of the field.
    pub(crate) fn resolve(
        &mut self,
        tokens: &ColorTokens,
        path: &dyn Fn(&str) -> String,
    ) -> Result<(), String> {
        resolve(&mut self.color, tokens, &|| path("color"))?;
        if let Some(outline) = &mut self.outline {
            outline.color.resolve(tokens, &|| path("outline.color"))?;
        }
        if let Some(shadow) = &mut self.shadow {
            if !shadow.offset.iter().all(|value| value.is_finite()) {
                return Err(format!(
                    "{}: a shadow's offset is finite",
                    path("shadow.offset")
                ));
            }
            shadow.color.resolve(tokens, &|| path("shadow.color"))?;
        }
        Ok(())
    }

    fn apply(self, text: &mut TextOverrides) {
        if let Some(family) = self.family {
            text.family = Some(family);
        }
        if let Some(size) = self.size {
            text.size = Some(size);
        }
        if let Some(line_height) = self.line_height {
            text.line_height = Some(line_height);
        }
        if let Some(weight) = self.weight {
            text.weight = Some(weight);
        }
        if let Some(italic) = self.italic {
            text.italic = Some(italic);
        }
        if let Some(color) = &self.color {
            text.color = Some(color.rgba());
        }
        if let Some(align) = self.align {
            text.align = Some(align.into());
        }
        if let Some(wrap) = self.wrap {
            text.wrap = Some(wrap.into());
        }
        if let Some(overflow) = self.overflow {
            text.overflow = Some(overflow.into());
        }
        if let Some(letter_spacing) = self.letter_spacing {
            text.letter_spacing = Some(letter_spacing);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum AlignFile {
    Start,
    Center,
    End,
    Justified,
}

impl From<AlignFile> for TextAlign {
    fn from(align: AlignFile) -> Self {
        match align {
            AlignFile::Start => Self::Start,
            AlignFile::Center => Self::Center,
            AlignFile::End => Self::End,
            AlignFile::Justified => Self::Justified,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WrapFile {
    None,
    Glyph,
    Word,
    WordOrGlyph,
}

impl From<WrapFile> for TextWrap {
    fn from(wrap: WrapFile) -> Self {
        match wrap {
            WrapFile::None => Self::None,
            WrapFile::Glyph => Self::Glyph,
            WrapFile::Word => Self::Word,
            WrapFile::WordOrGlyph => Self::WordOrGlyph,
        }
    }
}

/// `"clip"`, or `{ "ellipsis": { "at": "end", "lines": 2 } }` with `lines`
/// optional.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum OverflowFile {
    Clip,
    Ellipsis {
        at: EllipsisAtFile,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        lines: Option<u32>,
    },
}

impl From<OverflowFile> for TextOverflow {
    fn from(overflow: OverflowFile) -> Self {
        match overflow {
            OverflowFile::Clip => Self::Clip,
            OverflowFile::Ellipsis { at, lines } => Self::Ellipsis {
                at: at.into(),
                lines,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum EllipsisAtFile {
    Start,
    Middle,
    End,
}

impl From<EllipsisAtFile> for EllipsisAt {
    fn from(at: EllipsisAtFile) -> Self {
        match at {
            EllipsisAtFile::Start => Self::Start,
            EllipsisAtFile::Middle => Self::Middle,
            EllipsisAtFile::End => Self::End,
        }
    }
}

/// The loaded `ui_themes` by ID: a `World` resource the asset loader fills
/// and a theme reload replaces entries in, which a tree applies through
/// [`UiTree::set_theme_asset`](super::UiTree::set_theme_asset).
#[derive(Debug, Default)]
pub struct UiThemeRegistry {
    themes: HashMap<String, Theme>,
}

impl UiThemeRegistry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores `theme` under `id`, returning the theme it replaced.
    pub fn insert(&mut self, id: impl Into<String>, theme: Theme) -> Option<Theme> {
        self.themes.insert(id.into(), theme)
    }

    /// The theme loaded as `id`.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Theme> {
        self.themes.get(id)
    }

    /// Whether `id` is loaded.
    #[must_use]
    pub fn contains(&self, id: &str) -> bool {
        self.themes.contains_key(id)
    }

    /// The loaded IDs, sorted.
    #[must_use]
    pub fn ids(&self) -> Vec<&str> {
        let mut ids: Vec<&str> = self.themes.keys().map(String::as_str).collect();
        ids.sort_unstable();
        ids
    }

    /// How many themes are loaded.
    #[must_use]
    pub fn len(&self) -> usize {
        self.themes.len()
    }

    /// Whether no theme is loaded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.themes.is_empty()
    }
}

/// The schema parts a theme file and a screen file share: `color`, `text`
/// with its `outline`, `shadow`, `overflow` and `ellipsis`, and
/// `overrides`.
pub(crate) fn shared_schema_defs() -> Map<String, Value> {
    let reference = |name: &str| json!({ "$ref": format!("#/$defs/{name}") });
    let number = json!({ "type": "number" });
    let mut defs = Map::new();
    defs.insert(
        "color".into(),
        json!({ "anyOf": [
            { "type": "string", "pattern": "^#([0-9a-fA-F]{6}|[0-9a-fA-F]{8})$" },
            { "enum": ColorTokens::NAMES },
        ] }),
    );
    defs.insert(
        "outline".into(),
        closed(
            &[
                ("color", reference("color")),
                ("width", json!({ "type": "number", "minimum": 0 })),
            ],
            &["color", "width"],
        ),
    );
    let pair =
        json!({ "type": "array", "prefixItems": [number, number], "minItems": 2, "maxItems": 2 });
    defs.insert(
        "shadow".into(),
        closed(
            &[("color", reference("color")), ("offset", pair)],
            &["color", "offset"],
        ),
    );
    defs.insert(
        "ellipsis".into(),
        closed(
            &[
                ("at", json!({ "enum": ["start", "middle", "end"] })),
                ("lines", json!({ "type": "integer", "minimum": 0 })),
            ],
            &["at"],
        ),
    );
    defs.insert(
        "overflow".into(),
        json!({ "oneOf": [
            { "const": "clip" },
            closed(&[("ellipsis", reference("ellipsis"))], &["ellipsis"]),
        ] }),
    );
    defs.insert(
        "text".into(),
        closed(
            &[
                ("family", json!({ "type": "string" })),
                ("size", number.clone()),
                (
                    "line_height",
                    json!({ "type": "number", "exclusiveMinimum": 0 }),
                ),
                (
                    "weight",
                    json!({ "type": "integer", "minimum": 0, "maximum": 65535 }),
                ),
                ("italic", json!({ "type": "boolean" })),
                ("color", reference("color")),
                (
                    "align",
                    json!({ "enum": ["start", "center", "end", "justified"] }),
                ),
                (
                    "wrap",
                    json!({ "enum": ["none", "glyph", "word", "word_or_glyph"] }),
                ),
                ("overflow", reference("overflow")),
                ("letter_spacing", number.clone()),
                ("outline", reference("outline")),
                ("shadow", reference("shadow")),
                (
                    "shrink",
                    json!({ "type": "number", "exclusiveMinimum": 0, "maximum": 1 }),
                ),
            ],
            &[],
        ),
    );
    defs.insert("overrides".into(), closed(&override_fields(), &[]));
    defs
}

/// An overrides object's fields, which a look's level has too.
fn override_fields() -> Vec<(&'static str, Value)> {
    let number = json!({ "type": "number" });
    let color = json!({ "$ref": "#/$defs/color" });
    vec![
        ("background", color.clone()),
        ("border", color),
        ("border_width", number.clone()),
        ("corner_radius", number),
        ("text", json!({ "$ref": "#/$defs/text" })),
    ]
}

/// The JSON Schema (draft 2020-12) of a theme file: every object closed
/// (`additionalProperties: false`), the token groups, each kind's states,
/// looks, named text styles, sizes and sounds, the overrides and text
/// objects shared with the screen file's schema.
#[must_use]
pub fn json_schema() -> Value {
    let mut defs = shared_schema_defs();
    let reference = |name: &str| json!({ "$ref": format!("#/$defs/{name}") });
    let number = json!({ "type": "number" });
    let text = json!({ "type": "string" });
    let of = |names: &[&'static str], schema: &Value| {
        let fields: Vec<(&str, Value)> = names.iter().map(|name| (*name, schema.clone())).collect();
        closed(&fields, &[])
    };
    defs.insert(
        "colors".into(),
        of(&ColorTokens::NAMES, &reference("color")),
    );
    defs.insert(
        "spacing".into(),
        of(&["xs", "sm", "md", "lg", "xl"], &number),
    );
    defs.insert("radii".into(), of(&["none", "sm", "md", "lg"], &number));
    defs.insert("fonts".into(), of(&["body", "heading", "mono"], &text));
    defs.insert(
        "text_tokens".into(),
        closed(
            &[
                ("size", number.clone()),
                (
                    "line_height",
                    json!({ "type": "number", "exclusiveMinimum": 0 }),
                ),
                ("heading_size", number),
            ],
            &[],
        ),
    );
    defs.insert(
        "tokens".into(),
        closed(
            &[
                ("colors", reference("colors")),
                ("spacing", reference("spacing")),
                ("radii", reference("radii")),
                ("fonts", reference("fonts")),
                ("text", reference("text_tokens")),
            ],
            &[],
        ),
    );
    let states = ["normal", "focused", "disabled", "hovered", "pressed"];
    defs.insert("kind".into(), of(&states, &reference("overrides")));
    let kinds = ["panel", "label", "button", "image", "toggle", "slider"];
    defs.insert("kinds".into(), of(&kinds, &reference("kind")));
    defs.insert("sounds".into(), of(&["focus", "activate", "back"], &text));
    let sprite = json!({ "type": "string", "minLength": 1 });
    let mut level = override_fields();
    level.extend([
        ("picture", sprite.clone()),
        ("frame", sprite),
        ("outset", json!({ "type": "number" })),
        (
            "inks",
            json!({ "type": "object", "additionalProperties": reference("color") }),
        ),
    ]);
    defs.insert("look_state".into(), closed(&level, &[]));
    for state in &states[1..] {
        level.push((state, reference("look_state")));
    }
    level.push(("track", reference("look_track")));
    defs.insert("look".into(), closed(&level, &[]));
    let colors = [("color", reference("color")), ("thumb", reference("color"))];
    let width = json!({ "type": "number", "exclusiveMinimum": 0 });
    let track: Vec<(&str, Value)> = [("width", width)].into_iter().chain(colors).collect();
    defs.insert(
        "look_track".into(),
        closed(&track, &["width", "color", "thumb"]),
    );
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "Tungsten UI theme",
        "description": "A theme file, listed in a manifest's ui_themes.",
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "tokens": reference("tokens"),
            "kinds": reference("kinds"),
            "looks": { "type": "object", "additionalProperties": reference("look") },
            "text_styles": { "type": "object", "additionalProperties": reference("text") },
            "sizes": { "type": "object", "additionalProperties": { "type": "number", "minimum": 0 } },
            "sounds": reference("sounds"),
        },
        "$defs": defs,
    })
}

#[cfg(test)]
#[path = "../tests/ui/theme_file.rs"]
mod tests;
