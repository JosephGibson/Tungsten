//! Screen files (redo 7.20): a screen as one JSON object in the manifest's
//! `ui_screens`, a tree of [`widgets`](super::widgets)' builders whose nodes
//! carry a key, a layout, overrides and a named text style, their text
//! literal or bound by name. [`ScreenFile::from_json`] reads `version`
//! first, then the model through `serde_path_to_error`, so an error names
//! its field (`root.children[2].captoin`), then the structural checks with
//! their paths. [`ScreenFile::check`] holds the names a file uses to the
//! ones a game has ([`ScreenNames`]), [`ScreenFile::to_canonical`] writes
//! the form the repository keeps and [`json_schema`] describes the format.
//! [`UiScreenRegistry`] holds the loaded files by ID.
//!
//! The format is at [`SCREEN_VERSION`]: a kind or a field added later keeps
//! it, since every file of that version still reads; a changed meaning or a
//! removed field takes the next version and a refusal of the old one that
//! names it.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt;
use std::path::Path;

use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Map, Value, json};
use thiserror::Error;

use super::theme::ColorTokens;
use super::theme_file::{Color, OverridesFile, TextFile, shared_schema_defs};
use crate::assets::data::{did_you_mean, nearest};
use crate::canonical;

/// The screen file format's version.
pub const SCREEN_VERSION: u32 = 1;

/// Why screen JSON did not read: the field that failed, as
/// `serde_path_to_error` names it (`root.children[2].captoin`), empty for
/// the whole file, and what is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub struct ScreenError {
    /// The field's path; empty for the whole file.
    pub field: String,
    /// What is wrong.
    pub message: String,
}

impl ScreenError {
    fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for ScreenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.field.is_empty() {
            f.write_str(&self.message)
        } else {
            write!(f, "{}: {}", self.field, self.message)
        }
    }
}

/// Why a screen file did not load.
#[derive(Debug, Error)]
pub enum ScreenFileError {
    /// The file could not be read.
    #[error("failed to read ui screen '{path}': {source}")]
    Io {
        /// The file.
        path: String,
        /// The read error.
        source: std::io::Error,
    },
    /// The file is not a screen.
    #[error("invalid ui screen '{path}': {source}")]
    Parse {
        /// The file.
        path: String,
        /// The field that failed and why.
        source: ScreenError,
    },
}

/// A screen file: its version and its root node, a `screen` (a modal scrim
/// and its card, as [`widgets::screen`](super::widgets::screen) builds) or a
/// bare `root` on a layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenFile {
    /// [`SCREEN_VERSION`].
    pub version: u32,
    pub(crate) root: Node,
}

/// What a control does when used, its `on` field: close the screen, open
/// another, run an action the game registered or write a setting.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScreenAction {
    /// `"pop"`: closes the screen.
    Pop,
    /// `{"push": "<id>"}`: opens the screen with this `ui_screens` ID or
    /// registered name.
    Push(String),
    /// `{"action": "<name>"}`: runs the action registered under this name.
    #[serde(rename = "action")]
    Named(String),
    /// `{"setting": "<name>"}`: writes this setting from the control's
    /// value.
    Setting(ScreenSetting),
    /// `{"popup": "<id>"}`: opens the `ui_screens` file with this ID beside
    /// the control, a popup that a press outside it or a cancel closes
    /// (`D-317`).
    Popup(String),
}

/// The settings a toggle or slider row writes: `vsync` from a toggle, the
/// volumes (0 to 1) and the UI and text scales (factors) from a slider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScreenSetting {
    /// Vertical sync.
    Vsync,
    /// The master volume.
    MasterVolume,
    /// The music bus's volume.
    MusicVolume,
    /// The effects bus's volume.
    EffectsVolume,
    /// The UI scale.
    UiScale,
    /// The text scale.
    TextScale,
}

impl ScreenSetting {
    /// Every setting, in the order the docs list them.
    pub const ALL: [Self; 6] = [
        Self::Vsync,
        Self::MasterVolume,
        Self::MusicVolume,
        Self::EffectsVolume,
        Self::UiScale,
        Self::TextScale,
    ];

    /// The name a file gives it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Vsync => "vsync",
            Self::MasterVolume => "master_volume",
            Self::MusicVolume => "music_volume",
            Self::EffectsVolume => "effects_volume",
            Self::UiScale => "ui_scale",
            Self::TextScale => "text_scale",
        }
    }

    /// Whether a toggle writes it; a slider writes the others.
    #[must_use]
    pub const fn is_toggle(self) -> bool {
        matches!(self, Self::Vsync)
    }
}

/// A node's kind: a root (`screen`, `root`), a layout node, a list that
/// scrolls, text, a control, a meter, a mount the game fills, a repeat of
/// rows from a provider or what another file's root holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Kind {
    Screen,
    Root,
    Group,
    Row,
    Column,
    Panel,
    Scroll,
    Label,
    Heading,
    Display,
    Note,
    Small,
    Prompt,
    Button,
    ChoiceRow,
    ToggleRow,
    SliderRow,
    TabRail,
    Meter,
    Mount,
    Repeat,
    TextField,
    Image,
    Include,
}

/// The fields every kind takes, a root all but `enter` ([`Kind::takes`]).
const COMMON: [&str; 17] = [
    "kind",
    "key",
    "layout",
    "overrides",
    "style",
    "look",
    "mono",
    "danger",
    "bind",
    "drag",
    "drop",
    "tooltip",
    "enabled_field",
    "visible_field",
    "name_field",
    "look_field",
    "enter",
];

impl Kind {
    const ALL: [Self; 24] = [
        Self::Screen,
        Self::Root,
        Self::Group,
        Self::Row,
        Self::Column,
        Self::Panel,
        Self::Scroll,
        Self::Label,
        Self::Heading,
        Self::Display,
        Self::Note,
        Self::Small,
        Self::Prompt,
        Self::Button,
        Self::ChoiceRow,
        Self::ToggleRow,
        Self::SliderRow,
        Self::TabRail,
        Self::Meter,
        Self::Mount,
        Self::Repeat,
        Self::TextField,
        Self::Image,
        Self::Include,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::Screen => "screen",
            Self::Root => "root",
            Self::Group => "group",
            Self::Row => "row",
            Self::Column => "column",
            Self::Panel => "panel",
            Self::Scroll => "scroll",
            Self::Label => "label",
            Self::Heading => "heading",
            Self::Display => "display",
            Self::Note => "note",
            Self::Small => "small",
            Self::Prompt => "prompt",
            Self::Button => "button",
            Self::ChoiceRow => "choice_row",
            Self::ToggleRow => "toggle_row",
            Self::SliderRow => "slider_row",
            Self::TabRail => "tab_rail",
            Self::Meter => "meter",
            Self::Mount => "mount",
            Self::Repeat => "repeat",
            Self::TextField => "text_field",
            Self::Image => "image",
            Self::Include => "include",
        }
    }

    fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// The fields this kind takes beside [`COMMON`]: the table both the
    /// structural check and the schema read.
    const fn fields(self) -> &'static [&'static str] {
        match self {
            Self::Screen => &["width", "children", "card", "over"],
            Self::Root => &["layer", "modal", "children"],
            Self::Group | Self::Row | Self::Column | Self::Panel | Self::Scroll => &["children"],
            Self::Label | Self::Display | Self::Note | Self::Small => {
                &["text", "field", "style_field"]
            }
            Self::Heading => &["text", "field", "style_field", "centred"],
            Self::Prompt => &["template"],
            Self::Button => &["text", "field", "style_field", "children", "on"],
            Self::ChoiceRow => &["caption", "text", "field", "on"],
            Self::ToggleRow => &["caption", "on"],
            Self::SliderRow => &["caption", "range", "readout", "on"],
            Self::TabRail => &["tabs", "chosen"],
            Self::Meter => &["width", "height", "color"],
            Self::Mount => &["mount"],
            Self::Repeat => &["rows", "row", "children", "cells"],
            Self::TextField => &["text", "placeholder", "max", "on"],
            Self::Image => &["sprite", "field", "tint"],
            Self::Include => &["screen"],
        }
    }

    /// Whether it takes `field`: one of its own or a common one, but no
    /// `look` on a screen, whose root is its scrim, and no `enter` on a
    /// root, whose opening is its screen's.
    fn takes(self, field: &str) -> bool {
        let common = match field {
            "look" => self != Self::Screen,
            "enter" => !self.is_root(),
            _ => COMMON.contains(&field),
        };
        common || self.fields().contains(&field)
    }

    /// The fields this kind needs.
    const fn required(self) -> &'static [&'static str] {
        match self {
            Self::Screen => &["width"],
            Self::Meter => &["width", "height"],
            Self::Root => &["layer"],
            Self::Display => &["style"],
            Self::Prompt => &["template"],
            Self::ChoiceRow | Self::ToggleRow => &["caption"],
            Self::SliderRow => &["caption", "range"],
            Self::TabRail => &["tabs"],
            Self::Mount => &["mount"],
            Self::Repeat => &["key", "rows", "row"],
            Self::Include => &["screen"],
            _ => &[],
        }
    }

    const fn is_root(self) -> bool {
        matches!(self, Self::Screen | Self::Root)
    }

    /// Whether it holds text from exactly one of `text`, `bind.text` and
    /// `field`.
    const fn holds_text(self) -> bool {
        matches!(
            self,
            Self::Label | Self::Heading | Self::Display | Self::Note | Self::Small | Self::Button
        )
    }

    /// The kind's article: `an` before `image` and `include`, else `a`.
    fn article(self) -> &'static str {
        if matches!(self, Self::Image | Self::Include) {
            "an"
        } else {
            "a"
        }
    }

    /// Whether `bind.<binding>` writes to it; `visible` and `enabled` write
    /// to every kind, and `look` to all but a screen, which takes none, and a
    /// tab rail, whose value picks its tabs'.
    fn binds(self, binding: &str) -> bool {
        match binding {
            "text" => self.holds_text() || matches!(self, Self::ChoiceRow | Self::TextField),
            "value" => matches!(self, Self::ToggleRow | Self::SliderRow | Self::TabRail),
            "fill" => self == Self::Meter,
            "image" => self == Self::Image,
            "style" => self.holds_text(),
            "look" => !matches!(self, Self::Screen | Self::TabRail),
            _ => true,
        }
    }
}

/// A node of a screen file. The kind decides which fields it takes
/// ([`Kind::fields`]); every other field defaults.
#[allow(clippy::struct_excessive_bools)] // Independent flags of different kinds; no two are a state machine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Node {
    pub(crate) kind: Kind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) layout: Option<LayoutFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) overrides: Option<OverridesFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) style: Option<String>,
    /// The theme look it wears; a tab rail's is every tab's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) look: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) mono: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) danger: bool,
    /// A drag source (`D-317`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) drag: bool,
    /// A drop target (`D-317`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) drop: bool,
    #[serde(default, skip_serializing_if = "Bind::is_empty")]
    pub(crate) bind: Bind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) on: Option<ScreenAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) field: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) children: Vec<Node>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) width: Option<Length>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) height: Option<Length>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) card: Option<CardFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) over: Vec<Node>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) layer: Option<LayerName>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) modal: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) centred: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) template: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) range: Option<RangeFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) readout: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) tabs: Vec<TabFile>,
    /// The look of a tab rail's open tab, in place of its bar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) chosen: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) color: Option<Color>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) mount: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) rows: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) row: Option<Box<Node>>,
    /// Whether a repeat's rows' children lie in its own grid, with no node
    /// of the row's.
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) cells: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) placeholder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) max: Option<u32>,
    /// An image's sprite (`D-317`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) sprite: Option<String>,
    /// An image's tint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) tint: Option<Color>,
    /// A row's field naming a text style, inside a repeat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) style_field: Option<String>,
    /// A row's field that disables the node while it is `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) enabled_field: Option<String>,
    /// A row's field that hides the node while it is `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) visible_field: Option<String>,
    /// A row's field with the node's accessible name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) name_field: Option<String>,
    /// A row's field naming the node's look.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) look_field: Option<String>,
    /// What shows while the node is hovered or holds visible focus.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) tooltip: Option<TooltipFile>,
    /// How the node comes in as its screen is built.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) enter: Option<EnterFile>,
    /// The `ui_screens` file an include takes in, a bare `root`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) screen: Option<String>,
    /// What that file's root holds, which [`UiScreenRegistry::link`] fills in
    /// and no file writes.
    #[serde(skip)]
    pub(crate) included: Vec<Node>,
}

/// A node's `enter`: how far from its place it starts, in UI units, whether
/// it fades in, how long that takes, how long it waits first and how much
/// longer each row of its repeat waits than the row before.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EnterFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) from: Option<[f32; 2]>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub(crate) fade: bool,
    pub(crate) secs: f32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) delay: f32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub(crate) stagger: f32,
}

/// A node's `tooltip`: a line of text, or a `ui_screens` file shown beside
/// it (`D-317`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged, deny_unknown_fields)]
pub(crate) enum TooltipFile {
    Text(String),
    Screen {
        /// The `ui_screens` ID.
        screen: String,
    },
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's skip_serializing_if passes a reference.
fn is_false(value: &bool) -> bool {
    !*value
}

#[allow(clippy::trivially_copy_pass_by_ref)] // As `is_false`.
fn is_zero(value: &f32) -> bool {
    *value == 0.0
}

/// A node's bindings by kind, each a name the game registers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Bind {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) fill: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) visible: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) enabled: Option<String>,
    /// An image's sprite by name (`D-317`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) image: Option<String>,
    /// A text kind's text style by name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) style: Option<String>,
    /// The node's look by name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) look: Option<String>,
}

impl Bind {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Each binding set, by its field's name.
    fn named(&self) -> impl Iterator<Item = (&'static str, &str)> {
        [
            ("text", &self.text),
            ("value", &self.value),
            ("fill", &self.fill),
            ("visible", &self.visible),
            ("enabled", &self.enabled),
            ("image", &self.image),
            ("style", &self.style),
            ("look", &self.look),
        ]
        .into_iter()
        .filter_map(|(field, name)| name.as_deref().map(|name| (field, name)))
    }
}

/// A `screen`'s card: its layout and overrides over the builder's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct CardFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) layout: Option<LayoutFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) overrides: Option<OverridesFile>,
}

/// A bare root's layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LayerName {
    Game,
    GamePopup,
}

/// A slider row's range.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RangeFile {
    pub(crate) min: f32,
    pub(crate) max: f32,
    pub(crate) step: f32,
}

/// A tab rail's tab: its key and caption.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TabFile {
    pub(crate) key: String,
    pub(crate) caption: String,
}

/// A layout's fields over the builder's layout; each unset one keeps it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct LayoutFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) direction: Option<DirectionName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) width: Option<SizingFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) height: Option<SizingFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) min_width: Option<LimitFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) min_height: Option<LimitFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) max_width: Option<LimitFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) max_height: Option<LimitFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) padding: Option<EdgesFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) margin: Option<EdgesFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) gap: Option<Length>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) align_items: Option<AlignName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) align_self: Option<AlignName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) justify_content: Option<JustifyName>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) anchor: Option<AnchorFile>,
    /// A grid's columns (`D-317`): 1 to 32 tracks.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "grid_columns"
    )]
    pub(crate) columns: Option<Vec<TrackFile>>,
    /// A grid's rows, from the first: `auto` or a length each.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "grid_rows"
    )]
    pub(crate) rows: Option<Vec<TrackFile>>,
}

/// A grid track: `auto`, a length, or `<n>fr` for a column.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TrackFile {
    Auto,
    Length(Length),
    Fr(f32),
}

impl TrackFile {
    fn named(text: &str) -> Result<Self, String> {
        if text == "auto" {
            return Ok(Self::Auto);
        }
        if let Some(share) = text.strip_suffix("fr") {
            let share = share
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite() && *v > 0.0);
            return share
                .map(Self::Fr)
                .ok_or_else(|| format!("'{text}' is not a share above 0 (`<n>fr`)"));
        }
        Ok(Self::Length(Length::named(text)?))
    }
}

impl Serialize for TrackFile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Auto => serializer.serialize_str("auto"),
            Self::Length(length) => length.serialize(serializer),
            Self::Fr(share) => serializer.serialize_str(&format!("{share}fr")),
        }
    }
}

impl<'de> Deserialize<'de> for TrackFile {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(Forms {
            expecting: "a length, auto or a share (`<n>fr`)",
            number: |value| {
                let units = units(value)?;
                if units < 0.0 {
                    return Err(format!("{value} is not a size at least 0"));
                }
                Ok(Self::Length(Length::Units(units)))
            },
            text: Self::named,
        })
    }
}

/// `layout.columns`: 1 to 32 tracks.
fn grid_columns<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Vec<TrackFile>>, D::Error> {
    let columns = Vec::<TrackFile>::deserialize(deserializer)?;
    if columns.is_empty() || columns.len() > 32 {
        return Err(serde::de::Error::custom(format!(
            "a grid has 1 to 32 columns, not {}",
            columns.len()
        )));
    }
    Ok(Some(columns))
}

/// `layout.rows`: `auto` or a length each, no share.
fn grid_rows<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Vec<TrackFile>>, D::Error> {
    let rows = Vec::<TrackFile>::deserialize(deserializer)?;
    if let Some(at) = rows
        .iter()
        .position(|track| matches!(track, TrackFile::Fr(_)))
    {
        return Err(serde::de::Error::custom(format!(
            "row {at}: a row takes `auto` or a length, not a share"
        )));
    }
    Ok(Some(rows))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum DirectionName {
    Row,
    Column,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum AlignName {
    Start,
    Center,
    End,
    Stretch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum JustifyName {
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// An anchor out of the parent's flow: the corner and an `[x, y]` offset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AnchorFile {
    pub(crate) corner: CornerName,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) offset: Option<[Length; 2]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CornerName {
    TopStart,
    TopCenter,
    TopEnd,
    CenterStart,
    Center,
    CenterEnd,
    BottomStart,
    BottomCenter,
    BottomEnd,
}

/// A spacing token's name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Spacing {
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
}

impl Spacing {
    const ALL: [Self; 5] = [Self::Xs, Self::Sm, Self::Md, Self::Lg, Self::Xl];

    const fn name(self) -> &'static str {
        match self {
            Self::Xs => "spacing.xs",
            Self::Sm => "spacing.sm",
            Self::Md => "spacing.md",
            Self::Lg => "spacing.lg",
            Self::Xl => "spacing.xl",
        }
    }
}

/// A length: UI units, a size name (the theme's `sizes` over the widgets'
/// defaults) or a spacing token.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Length {
    Units(f32),
    Size(String),
    Spacing(Spacing),
}

impl Length {
    /// A name: a spacing token's, else a size's.
    fn named(name: &str) -> Result<Self, String> {
        if name.starts_with("spacing.") {
            let spacing = Spacing::ALL.into_iter().find(|each| each.name() == name);
            return spacing.map(Self::Spacing).ok_or_else(|| {
                format!(
                    "'{name}' is not one of {}",
                    Spacing::ALL.map(Spacing::name).join(", ")
                )
            });
        }
        if name.is_empty() {
            return Err("a size name is not empty".into());
        }
        Ok(Self::Size(name.to_owned()))
    }

    /// The size name it gives, if any.
    fn size(&self) -> Option<&str> {
        match self {
            Self::Size(name) => Some(name),
            _ => None,
        }
    }
}

/// `value` as a finite `f32`.
fn units(value: f64) -> Result<f32, String> {
    let units = value as f32;
    if units.is_finite() {
        Ok(units)
    } else {
        Err(format!("{value} is not a finite number"))
    }
}

impl Serialize for Length {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Units(units) => serializer.serialize_f32(*units),
            Self::Size(name) => serializer.serialize_str(name),
            Self::Spacing(spacing) => serializer.serialize_str(spacing.name()),
        }
    }
}

/// Reads a number or a string through `number` and `text`, as the length
/// forms all do.
struct Forms<T> {
    expecting: &'static str,
    number: fn(f64) -> Result<T, String>,
    text: fn(&str) -> Result<T, String>,
}

impl<T> Visitor<'_> for Forms<T> {
    type Value = T;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.expecting)
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<T, E> {
        (self.number)(value).map_err(E::custom)
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<T, E> {
        self.visit_f64(value as f64)
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<T, E> {
        self.visit_f64(value as f64)
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<T, E> {
        (self.text)(value).map_err(E::custom)
    }
}

const LENGTH: &str = "a number, a size name or spacing.xs to spacing.xl";

impl<'de> Deserialize<'de> for Length {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(Forms {
            expecting: LENGTH,
            number: |value| units(value).map(Self::Units),
            text: Self::named,
        })
    }
}

/// An axis's size: a length, `auto`, `fill` or `<n>%`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SizingFile {
    Auto,
    Fill,
    Percent(f32),
    Length(Length),
}

impl SizingFile {
    fn named(text: &str) -> Result<Self, String> {
        Ok(match text {
            "auto" => Self::Auto,
            "fill" => Self::Fill,
            _ => match text.strip_suffix('%') {
                Some(number) => {
                    let percent = number.parse::<f32>().ok().filter(|p| p.is_finite());
                    let percent = percent.filter(|p| *p >= 0.0);
                    Self::Percent(percent.ok_or_else(|| format!("'{text}' is not a percentage"))?)
                }
                None => Self::Length(Length::named(text)?),
            },
        })
    }
}

impl Serialize for SizingFile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Auto => serializer.serialize_str("auto"),
            Self::Fill => serializer.serialize_str("fill"),
            Self::Percent(percent) => serializer.serialize_str(&format!("{percent}%")),
            Self::Length(length) => length.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for SizingFile {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(Forms {
            expecting: "a length, auto, fill or a percentage",
            number: |value| units(value).map(|units| Self::Length(Length::Units(units))),
            text: Self::named,
        })
    }
}

/// A `min_*` or `max_*`: a length or `none`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum LimitFile {
    None,
    Length(Length),
}

impl Serialize for LimitFile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::None => serializer.serialize_str("none"),
            Self::Length(length) => length.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for LimitFile {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(Forms {
            expecting: "a length or none",
            number: |value| units(value).map(|units| Self::Length(Length::Units(units))),
            text: |text| match text {
                "none" => Ok(Self::None),
                _ => Length::named(text).map(Self::Length),
            },
        })
    }
}

/// Edges: one length for every side, or the sides by name, `x` and `y`
/// setting two at once and a named side over them; an unset side keeps the
/// builder's.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum EdgesFile {
    All(Length),
    Sides(Box<SidesFile>),
}

/// Edges' sides by name.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct SidesFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) top: Option<Length>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) right: Option<Length>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) bottom: Option<Length>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) left: Option<Length>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) x: Option<Length>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) y: Option<Length>,
}

impl SidesFile {
    fn lengths(&self) -> impl Iterator<Item = (&'static str, &Length)> {
        [
            ("top", &self.top),
            ("right", &self.right),
            ("bottom", &self.bottom),
            ("left", &self.left),
            ("x", &self.x),
            ("y", &self.y),
        ]
        .into_iter()
        .filter_map(|(side, length)| length.as_ref().map(|length| (side, length)))
    }
}

impl Serialize for EdgesFile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::All(length) => length.serialize(serializer),
            Self::Sides(sides) => sides.serialize(serializer),
        }
    }
}

struct EdgesVisitor;

impl<'de> Visitor<'de> for EdgesVisitor {
    type Value = EdgesFile;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a length, or an object of top, right, bottom, left, x and y")
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<EdgesFile, E> {
        units(value)
            .map(|units| EdgesFile::All(Length::Units(units)))
            .map_err(E::custom)
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<EdgesFile, E> {
        self.visit_f64(value as f64)
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<EdgesFile, E> {
        self.visit_f64(value as f64)
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<EdgesFile, E> {
        Length::named(value).map(EdgesFile::All).map_err(E::custom)
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<EdgesFile, A::Error> {
        let sides = SidesFile::deserialize(de::value::MapAccessDeserializer::new(map))?;
        Ok(EdgesFile::Sides(Box::new(sides)))
    }
}

impl<'de> Deserialize<'de> for EdgesFile {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(EdgesVisitor)
    }
}

impl LayoutFile {
    /// Each size name the layout gives, with its field's path under it.
    fn sizes(&self) -> Vec<(String, &str)> {
        fn length<'a>(out: &mut Vec<(String, &'a str)>, field: String, length: &'a Length) {
            if let Some(name) = length.size() {
                out.push((field, name));
            }
        }
        let mut out = Vec::new();
        for (field, sizing) in [("width", &self.width), ("height", &self.height)] {
            if let Some(SizingFile::Length(each)) = sizing {
                length(&mut out, field.into(), each);
            }
        }
        for (field, limit) in [
            ("min_width", &self.min_width),
            ("min_height", &self.min_height),
            ("max_width", &self.max_width),
            ("max_height", &self.max_height),
        ] {
            if let Some(LimitFile::Length(each)) = limit {
                length(&mut out, field.into(), each);
            }
        }
        for (field, edges) in [("padding", &self.padding), ("margin", &self.margin)] {
            match edges {
                Some(EdgesFile::All(each)) => length(&mut out, field.into(), each),
                Some(EdgesFile::Sides(sides)) => {
                    for (side, each) in sides.lengths() {
                        length(&mut out, format!("{field}.{side}"), each);
                    }
                }
                None => {}
            }
        }
        if let Some(gap) = &self.gap {
            length(&mut out, "gap".into(), gap);
        }
        for (field, tracks) in [("columns", &self.columns), ("rows", &self.rows)] {
            for (at, track) in tracks.iter().flatten().enumerate() {
                if let TrackFile::Length(each) = track {
                    length(&mut out, format!("{field}[{at}]"), each);
                }
            }
        }
        if let Some(offset) = self
            .anchor
            .as_ref()
            .and_then(|anchor| anchor.offset.as_ref())
        {
            for (at, each) in offset.iter().enumerate() {
                length(&mut out, format!("anchor.offset[{at}]"), each);
            }
        }
        out
    }
}

impl ScreenFile {
    /// Reads and parses `path`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ScreenFileError> {
        let path = path.as_ref();
        let contents = std::fs::read_to_string(path).map_err(|source| ScreenFileError::Io {
            path: path.display().to_string(),
            source,
        })?;
        Self::from_json(&contents).map_err(|source| ScreenFileError::Parse {
            path: path.display().to_string(),
            source,
        })
    }

    /// Parses screen JSON: `version` first, so a version other than
    /// [`SCREEN_VERSION`] fails before any other field is read; then the
    /// model, an error naming its field's path; then the structural checks
    /// (each kind's fields, keys, text sources, rows), the first that fails
    /// naming its path.
    pub fn from_json(json: &str) -> Result<Self, ScreenError> {
        let value: Value = serde_json::from_str(json)
            .map_err(|err| ScreenError::new("", format!("not JSON: {err}")))?;
        if !value.is_object() {
            return Err(ScreenError::new("", "a screen file is a JSON object"));
        }
        match value.get("version") {
            None => {
                return Err(ScreenError::new(
                    "version",
                    format!("missing; this engine reads version {SCREEN_VERSION}"),
                ));
            }
            Some(Value::Number(n)) if n.as_u64() == Some(u64::from(SCREEN_VERSION)) => {}
            Some(other) => {
                return Err(ScreenError::new(
                    "version",
                    format!(
                        "version {other} is not supported; this engine reads version {SCREEN_VERSION}"
                    ),
                ));
            }
        }
        let file: Self = serde_path_to_error::deserialize(&value).map_err(|err| {
            let field = err.path().to_string();
            let field = if field == "." { String::new() } else { field };
            ScreenError::new(field, err.into_inner().to_string())
        })?;
        if let Some(root) = value.get("root") {
            kind_fields(root, "root")?;
        }
        Checker::default().node(&file.root, "root", Place::Root)?;
        Ok(file)
    }

    /// The file in its canonical form: the model as JSON with defaults left
    /// out, keys sorted, arrays in order, two-space indents, whole numbers
    /// without a fraction and others in the shortest form that reads back
    /// as the same number, and a final newline. It reads back as the same
    /// file, and is its own canonical form.
    #[must_use]
    pub fn to_canonical(&self) -> String {
        canonical::to_canonical(self, canonical::Arrays::Lines)
    }

    /// Each name the file uses that `known` lacks, with its field's path:
    /// bindings, providers, mounts and actions the game has not registered,
    /// text styles, looks and sizes no theme names, and screens a `push`
    /// cannot open. Empty when every name is known. What it includes is
    /// another file's to answer for.
    #[must_use]
    pub fn check(&self, known: &ScreenNames) -> Vec<ScreenError> {
        let mut issues = Vec::new();
        self.walk(false, &mut |path, name, use_| {
            let (set, what) = match use_ {
                Use::Binding("text") => (&known.text, "text binding"),
                Use::Binding("value") => (&known.value, "value binding"),
                Use::Binding("fill") => (&known.fill, "fill binding"),
                Use::Binding("visible") => (&known.visible, "visible binding"),
                Use::Binding("image") => (&known.image, "image binding"),
                Use::Binding("style") => (&known.style, "style binding"),
                Use::Binding("look") => (&known.look, "look binding"),
                Use::Binding(_) => (&known.enabled, "enabled binding"),
                Use::Rows => (&known.rows, "row provider"),
                Use::Mount => (&known.mounts, "mount"),
                Use::Action => (&known.actions, "action"),
                Use::Style => (&known.styles, "text style"),
                Use::Look => (&known.looks, "look"),
                Use::Size => (&known.sizes, "size"),
                Use::Push => {
                    if known.refused.contains(name) {
                        issues.push(ScreenError::new(
                            path,
                            format!(
                                "screen '{name}' is a file a data screen refuses: its root is not modal on the popup layer"
                            ),
                        ));
                        return;
                    }
                    (&known.screens, "screen to push")
                }
                Use::Popup | Use::Tooltip => {
                    let (fits, what, modal) = match use_ {
                        Use::Popup => (&known.popups, "a popup", "modal"),
                        _ => (&known.tooltips, "a tooltip", "not modal"),
                    };
                    if known.screens.contains(name) && !fits.contains(name) {
                        issues.push(ScreenError::new(
                            path,
                            format!(
                                "screen '{name}' does not show as {what}: its root is not a bare `root`, {modal}, on the popup layer"
                            ),
                        ));
                        return;
                    }
                    (fits, "screen file")
                }
                // The registry's link answers for it.
                Use::Include => return,
            };
            if !set.contains(name) {
                issues.push(ScreenError::new(path, format!("no {what} '{name}'")));
            }
        });
        issues
    }

    /// The names the file uses, by kind, those of what it includes among them;
    /// `refused` stays empty.
    #[must_use]
    pub fn uses(&self) -> ScreenNames {
        let mut names = ScreenNames::default();
        self.walk(true, &mut |_, name, use_| {
            let set = match use_ {
                Use::Binding("text") => &mut names.text,
                Use::Binding("value") => &mut names.value,
                Use::Binding("fill") => &mut names.fill,
                Use::Binding("visible") => &mut names.visible,
                Use::Binding("image") => &mut names.image,
                Use::Binding("style") => &mut names.style,
                Use::Binding("look") => &mut names.look,
                Use::Binding(_) => &mut names.enabled,
                Use::Rows => &mut names.rows,
                Use::Mount => &mut names.mounts,
                Use::Action => &mut names.actions,
                Use::Style => &mut names.styles,
                Use::Look => &mut names.looks,
                Use::Size => &mut names.sizes,
                Use::Push | Use::Include => &mut names.screens,
                Use::Popup => {
                    names.screens.insert(name.to_owned());
                    &mut names.popups
                }
                Use::Tooltip => {
                    names.screens.insert(name.to_owned());
                    &mut names.tooltips
                }
            };
            set.insert(name.to_owned());
        });
        names
    }

    /// Each image's literal `sprite` but those of what it includes, with its
    /// path, in file order: what `tungsten check` holds to the manifest's
    /// sprites (`D-317`).
    #[must_use]
    pub fn sprites(&self) -> Vec<(String, String)> {
        let mut sprites = Vec::new();
        visit(&self.root, "root", false, false, &mut |node, path, _| {
            if let Some(sprite) = &node.sprite {
                sprites.push((format!("{path}.sprite"), sprite.clone()));
            }
        });
        sprites
    }

    /// The file's keys in file order, tab keys and those of what it includes
    /// among them; the keys inside a repeat's row, which its rows qualify,
    /// are left out.
    #[must_use]
    pub fn keys(&self) -> Vec<String> {
        let mut keys = Vec::new();
        visit(&self.root, "root", false, true, &mut |node, _, in_row| {
            if in_row {
                return;
            }
            keys.extend(node.key.clone());
            keys.extend(node.tabs.iter().map(|tab| tab.key.clone()));
        });
        keys
    }

    /// Why a data screen refuses to open the file, `None` when it opens
    /// it: a data screen's root is a `screen`, or a `root` that is modal on
    /// the popup layer, since screens close front-most first.
    #[must_use]
    pub fn data_screen_refusal(&self) -> Option<&'static str> {
        let root = &self.root;
        let popup = root.layer == Some(LayerName::GamePopup) && root.modal;
        (root.kind == Kind::Root && !popup).then_some("its root is not modal on the popup layer")
    }

    /// Why the file does not open as a popup (`D-317`), `None` when it
    /// does: a popup's root is a bare `root`, modal, on the popup layer.
    #[must_use]
    pub fn popup_refusal(&self) -> Option<&'static str> {
        self.beside_refusal(true)
    }

    /// Why the file does not show as a tooltip (`D-317`), `None` when it
    /// does: a tooltip's root is a bare `root`, not modal, on the popup
    /// layer.
    #[must_use]
    pub fn tooltip_refusal(&self) -> Option<&'static str> {
        self.beside_refusal(false)
    }

    /// Why a question cannot be asked on the file, `None` when it can: it
    /// opens as a data screen, holds, outside a repeat's rows, text keyed
    /// `question` and `count` and buttons keyed `yes` and `no`, and has no
    /// `on`, since a question runs its two answers alone.
    #[must_use]
    pub fn question_refusal(&self) -> Option<String> {
        if let Some(why) = self.data_screen_refusal() {
            return Some(why.to_owned());
        }
        let parts = [
            ("question", "text"),
            ("count", "text"),
            ("yes", "button"),
            ("no", "button"),
        ];
        let short = parts.into_iter().find_map(|(key, what)| {
            let mut found = false;
            visit(&self.root, "root", false, true, &mut |node, _, in_row| {
                let button = node.kind == Kind::Button;
                let fits = node.kind.holds_text() && button == (what == "button");
                found |= fits && !in_row && node.key.as_deref() == Some(key);
            });
            (!found).then(|| format!("a question's file needs a {what} keyed '{key}'"))
        });
        short.or_else(|| {
            let mut acts = None;
            visit(&self.root, "root", false, true, &mut |node, path, _| {
                if node.on.is_some() && acts.is_none() {
                    acts = Some(format!("{path}.on: a question runs its two answers alone"));
                }
            });
            acts
        })
    }

    /// Whether a node of the file has an `enter`, so the screen opens and
    /// closes by it alone.
    pub(crate) fn has_enter(&self) -> bool {
        let mut found = false;
        visit(&self.root, "root", false, true, &mut |node, _, _| {
            found |= node.enter.is_some();
        });
        found
    }

    /// Whether it includes `id`, itself or through a file it includes; any
    /// file at all with `None`.
    fn includes(&self, id: Option<&str>) -> bool {
        let mut found = false;
        visit(&self.root, "root", false, true, &mut |node, _, _| {
            let named = node.screen.as_deref();
            found |= named.is_some() && (id.is_none() || named == id);
        });
        found
    }

    fn beside_refusal(&self, modal: bool) -> Option<&'static str> {
        let root = &self.root;
        if root.kind != Kind::Root || root.layer == Some(LayerName::Game) {
            return Some("its root is not a bare `root` on the popup layer");
        }
        match (modal, root.modal) {
            (true, false) => Some("a popup's root is not modal"),
            (false, true) => Some("a tooltip's root is modal"),
            _ => None,
        }
    }

    /// Calls `each` with every name the file uses, its field's path and its
    /// use, in file order; those of what it includes too when `included`.
    fn walk(&self, included: bool, each: &mut dyn FnMut(String, &str, Use)) {
        visit(&self.root, "root", false, included, &mut |node, path, _| {
            for (field, name, use_) in [
                ("style", &node.style, Use::Style),
                ("look", &node.look, Use::Look),
                ("chosen", &node.chosen, Use::Look),
                ("screen", &node.screen, Use::Include),
            ] {
                if let Some(name) = name {
                    each(format!("{path}.{field}"), name, use_);
                }
            }
            for (field, name) in node.bind.named() {
                each(format!("{path}.bind.{field}"), name, Use::Binding(field));
            }
            if let Some(readout) = &node.readout {
                each(format!("{path}.readout"), readout, Use::Binding("text"));
            }
            if let Some(rows) = &node.rows {
                each(format!("{path}.rows"), rows, Use::Rows);
            }
            if let Some(mount) = &node.mount {
                each(format!("{path}.mount"), mount, Use::Mount);
            }
            match &node.on {
                Some(ScreenAction::Named(name)) => {
                    each(format!("{path}.on.action"), name, Use::Action);
                }
                Some(ScreenAction::Push(id)) => each(format!("{path}.on.push"), id, Use::Push),
                Some(ScreenAction::Popup(id)) => each(format!("{path}.on.popup"), id, Use::Popup),
                _ => {}
            }
            if let Some(TooltipFile::Screen { screen }) = &node.tooltip {
                each(format!("{path}.tooltip.screen"), screen, Use::Tooltip);
            }
            for (field, length) in [("width", &node.width), ("height", &node.height)] {
                if let Some(name) = length.as_ref().and_then(Length::size) {
                    each(format!("{path}.{field}"), name, Use::Size);
                }
            }
            let layouts = [
                ("layout", node.layout.as_ref()),
                (
                    "card.layout",
                    node.card.as_ref().and_then(|card| card.layout.as_ref()),
                ),
            ];
            for (field, layout) in layouts {
                for (sub, name) in layout.map(LayoutFile::sizes).unwrap_or_default() {
                    each(format!("{path}.{field}.{sub}"), name, Use::Size);
                }
            }
        });
    }
}

/// How a file uses a name.
#[derive(Debug, Clone, Copy)]
enum Use {
    Binding(&'static str),
    Rows,
    Mount,
    Action,
    Style,
    Look,
    Size,
    Push,
    Popup,
    Tooltip,
    Include,
}

/// Calls `each` with every node under `node`, `node` included, its path and
/// whether it sits inside a repeat's row, in file order; with what the
/// includes among them took in when `included`.
fn visit<'a>(
    node: &'a Node,
    path: &str,
    in_row: bool,
    included: bool,
    each: &mut dyn FnMut(&'a Node, &str, bool),
) {
    each(node, path, in_row);
    let taken: &[Node] = if included { &node.included } else { &[] };
    for (list, nodes) in [
        ("children", node.children.as_slice()),
        ("over", &node.over),
        ("included", taken),
    ] {
        for (at, child) in nodes.iter().enumerate() {
            let path = format!("{path}.{list}[{at}]");
            visit(child, &path, in_row, included, each);
        }
    }
    if let Some(row) = &node.row {
        visit(row, &format!("{path}.row"), true, included, each);
    }
}

/// How many files deep includes go, and how many nodes one file's take in, at
/// the most: a few small files, each with the next one twice, would else fill
/// the memory.
const DEEPEST: usize = 16;
const MOST: usize = 4096;

/// Fills each include under `node`, at `path`, with what the root of the file
/// it names holds, that file's own includes filled first. `trail` names the
/// files it stands in, outermost first, and `left` counts down the nodes its
/// file may still take in.
fn fill<'a>(
    screens: &'a BTreeMap<String, ScreenFile>,
    node: &mut Node,
    path: &str,
    trail: &mut Vec<&'a str>,
    left: &mut usize,
) -> Result<(), ScreenError> {
    let mut within = false;
    if let Some(named) = &node.screen {
        let fail = |message: String| Err(ScreenError::new(format!("{path}.screen"), message));
        let Some((id, file)) = screens.get_key_value(named) else {
            let near = nearest(named, screens.keys().map(String::as_str));
            return fail(format!(
                "no ui screen '{named}' to include{}",
                did_you_mean(near)
            ));
        };
        if trail.contains(&id.as_str()) {
            return fail(format!(
                "'{id}' is included in itself: {} > {id}",
                trail.join(" > ")
            ));
        }
        if file.root.kind != Kind::Root {
            return fail(format!("screen '{id}' is no bare `root` to include"));
        }
        if trail.len() > DEEPEST {
            return fail(format!("'{id}' is over {DEEPEST} files deep"));
        }
        let mut takes = 0;
        for child in &file.root.children {
            visit(child, "", false, false, &mut |_, _, _| takes += 1);
        }
        let Some(rest) = left.checked_sub(takes) else {
            return fail(format!("its includes take in over {MOST} nodes"));
        };
        *left = rest;
        node.included.clone_from(&file.root.children);
        trail.push(id);
        within = true;
    }
    for (list, nodes) in [
        ("children", &mut node.children),
        ("over", &mut node.over),
        ("included", &mut node.included),
    ] {
        for (at, child) in nodes.iter_mut().enumerate() {
            fill(screens, child, &format!("{path}.{list}[{at}]"), trail, left)?;
        }
    }
    if let Some(row) = &mut node.row {
        fill(screens, row, &format!("{path}.row"), trail, left)?;
    }
    if within {
        trail.pop();
    }
    Ok(())
}

/// Empties each include under `node`.
fn empty(node: &mut Node) {
    node.included.clear();
    for child in node.children.iter_mut().chain(&mut node.over) {
        empty(child);
    }
    if let Some(row) = &mut node.row {
        empty(row);
    }
}

/// Fails the first field a node's kind does not take, with its path, in
/// the JSON as written, so a field set to its default is caught too.
fn kind_fields(node: &Value, path: &str) -> Result<(), ScreenError> {
    let Some(object) = node.as_object() else {
        return Ok(());
    };
    let Some(kind) = object
        .get("kind")
        .and_then(Value::as_str)
        .and_then(Kind::named)
    else {
        return Ok(());
    };
    for field in object.keys() {
        if !kind.takes(field) {
            return Err(ScreenError::new(
                format!("{path}.{field}"),
                format!("{} {} takes no {field}", kind.article(), kind.name()),
            ));
        }
    }
    for list in ["children", "over"] {
        if let Some(Value::Array(nodes)) = object.get(list) {
            for (at, child) in nodes.iter().enumerate() {
                kind_fields(child, &format!("{path}.{list}[{at}]"))?;
            }
        }
    }
    let Some(row) = object.get("row") else {
        return Ok(());
    };
    if object.get("cells") == Some(&Value::Bool(true))
        && let Some(fields) = row.as_object()
        && let Some(field) = fields
            .keys()
            .find(|field| !["kind", "children"].contains(&field.as_str()))
    {
        return Err(ScreenError::new(format!("{path}.row.{field}"), CELLS_ROW));
    }
    kind_fields(row, &format!("{path}.row"))
}

/// What the row of a repeat of `cells` is, since no node is built for it.
const CELLS_ROW: &str = "a row of cells is a group with children and nothing else";

/// Where a node sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Root,
    Child,
    InRow,
}

/// The structural checks: keys unique in the file (a repeat row's within
/// the row), each kind's required fields, text sources and bindings, and the
/// values the model alone cannot hold to.
#[derive(Default)]
struct Checker {
    keys: HashSet<String>,
    row_keys: HashSet<String>,
}

impl Checker {
    fn node(&mut self, node: &Node, path: &str, place: Place) -> Result<(), ScreenError> {
        let kind = node.kind;
        let fail = |field: &str, message: String| {
            Err(ScreenError::new(format!("{path}.{field}"), message))
        };
        if place == Place::Root && !kind.is_root() {
            return fail("kind", "a file's root is a screen or a root".into());
        }
        if place != Place::Root && kind.is_root() {
            return fail(
                "kind",
                format!("{} {} is only a file's root", kind.article(), kind.name()),
            );
        }
        if place == Place::InRow && kind == Kind::Repeat {
            return fail("kind", "a repeat cannot sit inside a repeat's row".into());
        }
        for field in kind.required() {
            if !node.has(field) {
                return fail(
                    field,
                    format!("{} {} needs its {field}", kind.article(), kind.name()),
                );
            }
        }
        if let Some(key) = &node.key {
            self.key(key, &format!("{path}.key"), place)?;
        }
        let sources = [
            node.text.is_some(),
            node.bind.text.is_some(),
            node.field.is_some(),
        ];
        let sources = sources.into_iter().filter(|set| *set).count();
        if (kind.holds_text() && sources != 1)
            || (matches!(kind, Kind::ChoiceRow | Kind::TextField) && sources > 1)
        {
            let exactly = if kind.holds_text() {
                "exactly"
            } else {
                "at most"
            };
            return fail(
                "text",
                format!(
                    "{} {} takes {exactly} one of text, bind.text and field",
                    kind.article(),
                    kind.name()
                ),
            );
        }
        let images = [
            node.sprite.is_some(),
            node.field.is_some(),
            node.bind.image.is_some(),
        ];
        if kind == Kind::Image && images.into_iter().filter(|set| *set).count() != 1 {
            return fail(
                "sprite",
                "an image takes exactly one of sprite, field and bind.image".into(),
            );
        }
        for (field, name) in node.row_fields() {
            let Some(name) = name else { continue };
            if place != Place::InRow {
                return fail(field, format!("{field} is read only inside a repeat's row"));
            }
            not_empty(name, &format!("{path}.{field}"))?;
        }
        for (field, name, binding, bound) in [
            (
                "enabled_field",
                &node.enabled_field,
                "enabled",
                &node.bind.enabled,
            ),
            (
                "visible_field",
                &node.visible_field,
                "visible",
                &node.bind.visible,
            ),
            ("look_field", &node.look_field, "look", &node.bind.look),
        ] {
            if name.is_some() && bound.is_some() {
                return fail(
                    field,
                    format!("a node takes {field} or bind.{binding}, not both"),
                );
            }
        }
        if kind == Kind::TabRail && node.look_field.is_some() {
            return fail(
                "look_field",
                "a tab_rail's look and chosen are its tabs'".into(),
            );
        }
        if node.chosen.is_some() && node.bind.value.is_none() {
            return fail("chosen", "bind.value says which tab is open".into());
        }
        if kind == Kind::Image && node.visible_field.is_some() && node.sprite.is_none() {
            return fail(
                "visible_field",
                "an empty name hides an image whose sprite is a field or a binding".into(),
            );
        }
        if let Some(tint) = &node.tint {
            color_check(tint, &format!("{path}.tint"))?;
        }
        match &node.tooltip {
            Some(TooltipFile::Text(text)) if text.is_empty() => {
                return fail("tooltip", "a tooltip's text is not empty".into());
            }
            Some(TooltipFile::Screen { screen }) => {
                not_empty(screen, &format!("{path}.tooltip.screen"))?;
            }
            _ => {}
        }
        if kind == Kind::TextField && node.field.is_some() {
            return fail(
                "field",
                "a text_field takes text or bind.text, read at build".into(),
            );
        }
        if node.max == Some(0) {
            return fail("max", "a text_field's max is at least 1".into());
        }
        if node.field.is_some() && place != Place::InRow {
            return fail("field", "a field is read only inside a repeat's row".into());
        }
        for (binding, name) in node.bind.named() {
            if !kind.binds(binding) {
                return fail(
                    &format!("bind.{binding}"),
                    format!(
                        "{} {} takes no {binding} binding",
                        kind.article(),
                        kind.name()
                    ),
                );
            }
            not_empty(name, &format!("{path}.bind.{binding}"))?;
        }
        for (field, name) in [
            ("style", &node.style),
            ("look", &node.look),
            ("chosen", &node.chosen),
            ("field", &node.field),
            ("template", &node.template),
            ("readout", &node.readout),
            ("mount", &node.mount),
            ("rows", &node.rows),
            ("sprite", &node.sprite),
            ("screen", &node.screen),
        ] {
            if let Some(name) = name {
                not_empty(name, &format!("{path}.{field}"))?;
            }
        }
        action_check(node, path)?;
        if let Some(enter) = &node.enter {
            enter_check(enter, &format!("{path}.enter"), place)?;
        }
        if let Some(range) = node.range {
            range_check(range, &format!("{path}.range"))?;
        }
        for (at, tab) in node.tabs.iter().enumerate() {
            self.key(&tab.key, &format!("{path}.tabs[{at}].key"), place)?;
        }
        for (field, overrides) in [
            ("overrides", node.overrides.as_ref()),
            (
                "card.overrides",
                node.card.as_ref().and_then(|card| card.overrides.as_ref()),
            ),
        ] {
            if let Some(overrides) = overrides {
                overrides_check(overrides, &format!("{path}.{field}"))?;
            }
        }
        if let Some(color) = &node.color {
            color_check(color, &format!("{path}.color"))?;
        }
        let child = if place == Place::Root {
            Place::Child
        } else {
            place
        };
        for (list, nodes) in [
            ("children", &node.children),
            ("over", &node.over),
            ("included", &node.included),
        ] {
            for (at, each) in nodes.iter().enumerate() {
                self.node(each, &format!("{path}.{list}[{at}]"), child)?;
            }
        }
        if node.cells {
            cells_check(node, path)?;
        }
        if let Some(row) = &node.row {
            self.row_keys.clear();
            self.node(row, &format!("{path}.row"), Place::InRow)?;
        }
        Ok(())
    }

    /// A key: a name without a `/`, unique in the file, or within its row
    /// inside a repeat's row.
    fn key(&mut self, key: &str, path: &str, place: Place) -> Result<(), ScreenError> {
        not_empty(key, path)?;
        if key.contains('/') {
            return Err(ScreenError::new(
                path,
                format!("key '{key}' holds a '/', which only the keys a repeat builds hold"),
            ));
        }
        let (keys, scope) = match place {
            Place::InRow => (&mut self.row_keys, "this repeat's row"),
            _ => (&mut self.keys, "this file"),
        };
        if !keys.insert(key.to_owned()) {
            return Err(ScreenError::new(
                path,
                format!("key '{key}' is used twice in {scope}"),
            ));
        }
        Ok(())
    }
}

/// A repeat of `cells`: a grid to lie in, a row that is a [`CELLS_ROW`], and
/// a head and a row that each fill whole lines of the grid, none of their
/// cells anchored out of it, so a column holds the same cell of every row.
fn cells_check(node: &Node, path: &str) -> Result<(), ScreenError> {
    let grid = node.layout.as_ref();
    let Some(columns) = grid.and_then(|layout| layout.columns.as_ref()) else {
        return Err(ScreenError::new(
            format!("{path}.layout.columns"),
            "a repeat of cells needs its grid's columns",
        ));
    };
    let Some(row) = &node.row else {
        return Ok(());
    };
    if row.kind != Kind::Group || row.children.is_empty() {
        let field = if row.kind == Kind::Group {
            "children"
        } else {
            "kind"
        };
        return Err(ScreenError::new(format!("{path}.row.{field}"), CELLS_ROW));
    }
    for (field, cells) in [
        ("children", &node.children),
        ("row.children", &row.children),
    ] {
        let anchored = |cell: &Node| cell.layout.as_ref().is_some_and(|own| own.anchor.is_some());
        if let Some(at) = cells.iter().position(anchored) {
            return Err(ScreenError::new(
                format!("{path}.{field}[{at}].layout.anchor"),
                "a cell lies in its grid; anchor what it holds",
            ));
        }
        if cells.len() % columns.len() != 0 {
            return Err(ScreenError::new(
                format!("{path}.{field}"),
                format!(
                    "{} cells do not fill lines of {} columns",
                    cells.len(),
                    columns.len()
                ),
            ));
        }
    }
    Ok(())
}

/// An `on` action: a setting only on the row kind that writes it, and names
/// that are not empty.
fn action_check(node: &Node, path: &str) -> Result<(), ScreenError> {
    match &node.on {
        Some(ScreenAction::Setting(setting)) => {
            let fits = match node.kind {
                Kind::ToggleRow => setting.is_toggle(),
                Kind::SliderRow => !setting.is_toggle(),
                _ => false,
            };
            if !fits {
                let row = if setting.is_toggle() {
                    "toggle_row"
                } else {
                    "slider_row"
                };
                return Err(ScreenError::new(
                    format!("{path}.on.setting"),
                    format!("setting '{}' is written by a {row}", setting.name()),
                ));
            }
            Ok(())
        }
        Some(ScreenAction::Push(id)) => not_empty(id, &format!("{path}.on.push")),
        Some(ScreenAction::Named(name)) => not_empty(name, &format!("{path}.on.action")),
        Some(ScreenAction::Popup(id)) => not_empty(id, &format!("{path}.on.popup")),
        Some(ScreenAction::Pop) | None => Ok(()),
    }
}

impl Node {
    /// The fields that name a field of the repeat's row the node sits in,
    /// `field` itself aside.
    fn row_fields(&self) -> [(&'static str, Option<&str>); 5] {
        [
            ("style_field", self.style_field.as_deref()),
            ("enabled_field", self.enabled_field.as_deref()),
            ("visible_field", self.visible_field.as_deref()),
            ("name_field", self.name_field.as_deref()),
            ("look_field", self.look_field.as_deref()),
        ]
    }

    /// Whether `field` is set.
    fn has(&self, field: &str) -> bool {
        match field {
            "width" => self.width.is_some(),
            "height" => self.height.is_some(),
            "layer" => self.layer.is_some(),
            "style" => self.style.is_some(),
            "template" => self.template.is_some(),
            "caption" => self.caption.is_some(),
            "range" => self.range.is_some(),
            "tabs" => !self.tabs.is_empty(),
            "mount" => self.mount.is_some(),
            "key" => self.key.is_some(),
            "rows" => self.rows.is_some(),
            "row" => self.row.is_some(),
            "screen" => self.screen.is_some(),
            _ => true,
        }
    }
}

/// Holds an `enter` at `path` to a move that can run: from an offset, a
/// fade or both, over a time above 0 and after a wait of at least 0, which
/// only a repeat's rows stagger.
fn enter_check(enter: &EnterFile, path: &str, place: Place) -> Result<(), ScreenError> {
    let fail = |field: &str, why: &str| Err(ScreenError::new(format!("{path}{field}"), why));
    if enter.from.is_none() && !enter.fade {
        return fail("", "an enter moves from an offset, fades or does both");
    }
    let from = enter.from.unwrap_or_default();
    if !from.iter().all(|value| value.is_finite()) {
        return fail(".from", "an offset is finite");
    }
    if !(enter.secs.is_finite() && enter.secs > 0.0) {
        return fail(".secs", "it takes a finite time above 0");
    }
    for (field, secs) in [(".delay", enter.delay), (".stagger", enter.stagger)] {
        if !(secs.is_finite() && secs >= 0.0) {
            return fail(field, "it waits a finite time, at least 0");
        }
    }
    if enter.stagger > 0.0 && place != Place::InRow {
        return fail(".stagger", "only the rows of a repeat are staggered");
    }
    Ok(())
}

fn not_empty(name: &str, path: &str) -> Result<(), ScreenError> {
    if name.is_empty() {
        Err(ScreenError::new(path, "a name is not empty"))
    } else {
        Ok(())
    }
}

/// A range: finite, `min` below `max`, `step` above 0.
fn range_check(range: RangeFile, path: &str) -> Result<(), ScreenError> {
    let RangeFile { min, max, step } = range;
    let message = if ![min, max, step].iter().all(|value| value.is_finite()) {
        "a range's numbers are finite".to_owned()
    } else if min >= max {
        format!("min {min} is not below max {max}")
    } else if step <= 0.0 {
        format!("step {step} is not above 0")
    } else {
        return Ok(());
    };
    Err(ScreenError::new(path, message))
}

/// A colour's token name, when it gives one, among [`ColorTokens::NAMES`].
fn color_check(color: &Color, path: &str) -> Result<(), ScreenError> {
    match color {
        Color::Token(name) if !ColorTokens::NAMES.contains(&name.as_str()) => {
            Err(ScreenError::new(
                path,
                format!(
                    "colour '{name}' is not #rrggbb, #rrggbbaa or a colour token's name ({})",
                    ColorTokens::NAMES.join(", ")
                ),
            ))
        }
        _ => Ok(()),
    }
}

/// An overrides object: its colours' token names known, and no field only a
/// theme's named styles take.
fn overrides_check(overrides: &OverridesFile, path: &str) -> Result<(), ScreenError> {
    for (field, color) in [
        ("background", &overrides.background),
        ("border", &overrides.border),
        ("text.color", &overrides.text.color),
    ] {
        if let Some(color) = color {
            color_check(color, &format!("{path}.{field}"))?;
        }
    }
    if let Some(field) = TextFile::named_only(&overrides.text) {
        return Err(ScreenError::new(
            format!("{path}.text.{field}"),
            format!("only a theme's named styles take {field}"),
        ));
    }
    Ok(())
}

/// Names a screen file may use, by kind: what [`ScreenFile::check`] holds a
/// file to, and what [`ScreenFile::uses`] reports a file using.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScreenNames {
    /// Text bindings: `bind.text` and slider rows' `readout`.
    pub text: BTreeSet<String>,
    /// Value bindings: `bind.value`.
    pub value: BTreeSet<String>,
    /// Meter fill bindings: `bind.fill`.
    pub fill: BTreeSet<String>,
    /// Visibility bindings: `bind.visible`.
    pub visible: BTreeSet<String>,
    /// Enabled-state bindings: `bind.enabled`.
    pub enabled: BTreeSet<String>,
    /// Image bindings: `bind.image`.
    pub image: BTreeSet<String>,
    /// Style bindings: `bind.style`.
    pub style: BTreeSet<String>,
    /// Look bindings: `bind.look`.
    pub look: BTreeSet<String>,
    /// Row providers: a repeat's `rows`.
    pub rows: BTreeSet<String>,
    /// Mounts: a mount node's `mount`.
    pub mounts: BTreeSet<String>,
    /// Actions: `on`'s `action`.
    pub actions: BTreeSet<String>,
    /// Text styles: built in or in a loaded theme's `text_styles`.
    pub styles: BTreeSet<String>,
    /// Looks: in a loaded theme's `looks`.
    pub looks: BTreeSet<String>,
    /// Size names: a loaded theme's `sizes` or the widgets' defaults.
    pub sizes: BTreeSet<String>,
    /// Screens a `push` or a `popup` opens, a `tooltip` shows or an
    /// `include` takes in: `ui_screens` IDs and registered screens.
    pub screens: BTreeSet<String>,
    /// `ui_screens` IDs a data screen refuses to open, which no `push` may
    /// name; [`ScreenFile::uses`] leaves it empty.
    pub refused: BTreeSet<String>,
    /// `ui_screens` IDs a `popup` may open ([`ScreenFile::popup_refusal`]).
    pub popups: BTreeSet<String>,
    /// `ui_screens` IDs a `tooltip` may show
    /// ([`ScreenFile::tooltip_refusal`]).
    pub tooltips: BTreeSet<String>,
}

/// The loaded `ui_screens` by ID: a `World` resource the asset loader fills,
/// only when a manifest lists screens, and a reload replaces entries in.
#[derive(Debug, Default)]
pub struct UiScreenRegistry {
    screens: BTreeMap<String, ScreenFile>,
    interned: HashSet<&'static str>,
}

impl UiScreenRegistry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores `file` under `id`, returning the file it replaced.
    pub fn insert(&mut self, id: impl Into<String>, file: ScreenFile) -> Option<ScreenFile> {
        self.screens.insert(id.into(), file)
    }

    /// Takes out the file loaded as `id`.
    pub fn remove(&mut self, id: &str) -> Option<ScreenFile> {
        self.screens.remove(id)
    }

    /// Fills every `include` with what the root of the file it names holds,
    /// and returns each file that does not link, with why: a name no file is
    /// loaded as, a file whose root is a `screen`, one inside itself or over
    /// sixteen files deep, over 4096 nodes taken in, or a key used twice in
    /// what it comes to. Its includes stay empty. The loader calls it once
    /// its files are in, and again after a change.
    pub fn link(&mut self) -> Vec<(String, ScreenError)> {
        let mut roots = Vec::new();
        let mut issues = Vec::new();
        for (id, file) in &self.screens {
            if !file.includes(None) {
                continue;
            }
            let mut root = file.root.clone();
            let (mut trail, mut left) = (vec![id.as_str()], MOST);
            let linked = fill(&self.screens, &mut root, "root", &mut trail, &mut left)
                .and_then(|()| Checker::default().node(&root, "root", Place::Root));
            if let Err(issue) = linked {
                empty(&mut root);
                issues.push((id.clone(), issue));
            }
            roots.push((id.clone(), root));
        }
        for (id, root) in roots {
            if let Some(file) = self.screens.get_mut(&id) {
                file.root = root;
            }
        }
        issues
    }

    /// The files that include `id`, themselves or through a file they
    /// include, sorted.
    #[must_use]
    pub fn includers(&self, id: &str) -> Vec<String> {
        let holds = |file: &ScreenFile| file.includes(Some(id));
        let holders = self.screens.iter().filter(|(_, file)| holds(file));
        holders.map(|(id, _)| id.clone()).collect()
    }

    /// The file loaded as `id`.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&ScreenFile> {
        self.screens.get(id)
    }

    /// Whether `id` is loaded.
    #[must_use]
    pub fn contains(&self, id: &str) -> bool {
        self.screens.contains_key(id)
    }

    /// The loaded IDs, sorted.
    #[must_use]
    pub fn ids(&self) -> Vec<&str> {
        self.screens.keys().map(String::as_str).collect()
    }

    /// How many files are loaded.
    #[must_use]
    pub fn len(&self) -> usize {
        self.screens.len()
    }

    /// Whether no file is loaded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.screens.is_empty()
    }

    /// The loaded ID `id` as a `&'static str`, a data screen's state ID:
    /// each ID leaks once, so the set is bounded by the manifests' entries.
    /// `None` when `id` is not loaded.
    pub fn intern(&mut self, id: &str) -> Option<&'static str> {
        if !self.contains(id) {
            return None;
        }
        if let Some(&interned) = self.interned.get(id) {
            return Some(interned);
        }
        let interned: &'static str = Box::leak(id.to_owned().into_boxed_str());
        self.interned.insert(interned);
        Some(interned)
    }
}

/// The JSON Schema (draft 2020-12) of a screen file: every object closed
/// (`additionalProperties: false`), one `$defs` entry per node kind chosen
/// by its `kind`, the overrides and text objects shared with the theme
/// file's schema, enums for kinds, layers, alignments, corners and
/// settings, and the game's names as strings.
#[must_use]
pub fn json_schema() -> Value {
    let mut defs = shared_schema_defs();
    let reference = |name: &str| json!({ "$ref": format!("#/$defs/{name}") });
    let children = Kind::ALL.into_iter().filter(|kind| !kind.is_root());
    defs.insert(
        "root_node".into(),
        json!({ "oneOf": [reference("screen"), reference("root")] }),
    );
    defs.insert(
        "node".into(),
        json!({ "oneOf": children.map(|kind| reference(kind.name())).collect::<Vec<_>>() }),
    );
    for kind in Kind::ALL {
        let mut properties = Map::new();
        properties.insert("kind".into(), json!({ "const": kind.name() }));
        for field in COMMON.iter().skip(1).chain(kind.fields()) {
            if kind.takes(field) {
                properties.insert((*field).into(), field_schema(field));
            }
        }
        let mut required = vec!["kind"];
        required.extend(kind.required());
        defs.insert(
            kind.name().into(),
            json!({
                "type": "object",
                "additionalProperties": false,
                "required": required,
                "properties": properties,
            }),
        );
    }
    let name = json!({ "type": "string", "minLength": 1 });
    let length = json!({
        "anyOf": [
            { "type": "number" },
            { "enum": Spacing::ALL.map(Spacing::name) },
            name,
        ],
    });
    defs.insert("length".into(), length);
    defs.insert(
        "sizing".into(),
        json!({ "anyOf": [
            reference("length"),
            { "enum": ["auto", "fill"] },
            { "type": "string", "pattern": "^[0-9]+(\\.[0-9]+)?%$" },
        ] }),
    );
    defs.insert(
        "limit".into(),
        json!({ "anyOf": [reference("length"), { "const": "none" }] }),
    );
    let sides =
        ["top", "right", "bottom", "left", "x", "y"].map(|side| (side, reference("length")));
    defs.insert(
        "edges".into(),
        json!({ "anyOf": [reference("length"), closed(&sides, &[])] }),
    );
    let aligns = json!({ "enum": ["start", "center", "end", "stretch"] });
    defs.insert(
        "layout".into(),
        closed(
            &[
                ("direction", json!({ "enum": ["row", "column"] })),
                ("width", reference("sizing")),
                ("height", reference("sizing")),
                ("min_width", reference("limit")),
                ("min_height", reference("limit")),
                ("max_width", reference("limit")),
                ("max_height", reference("limit")),
                ("padding", reference("edges")),
                ("margin", reference("edges")),
                ("gap", reference("length")),
                ("align_items", aligns.clone()),
                ("align_self", aligns),
                (
                    "justify_content",
                    json!({ "enum": ["start", "center", "end", "space_between", "space_around", "space_evenly"] }),
                ),
                ("anchor", reference("anchor")),
                (
                    "columns",
                    json!({ "type": "array", "items": reference("track"), "minItems": 1, "maxItems": 32 }),
                ),
                (
                    "rows",
                    json!({ "type": "array", "items": { "anyOf": [reference("length"), { "const": "auto" }] } }),
                ),
            ],
            &[],
        ),
    );
    defs.insert(
        "track".into(),
        json!({ "anyOf": [
            reference("length"),
            { "const": "auto" },
            { "type": "string", "pattern": "^[0-9]+(\\.[0-9]+)?fr$" },
        ] }),
    );
    let corners = [
        "top_start",
        "top_center",
        "top_end",
        "center_start",
        "center",
        "center_end",
        "bottom_start",
        "bottom_center",
        "bottom_end",
    ];
    defs.insert(
        "anchor".into(),
        closed(
            &[
                ("corner", json!({ "enum": corners })),
                (
                    "offset",
                    json!({ "type": "array", "prefixItems": [reference("length"), reference("length")], "minItems": 2, "maxItems": 2 }),
                ),
            ],
            &["corner"],
        ),
    );
    let bindings = [
        "text", "value", "fill", "visible", "enabled", "image", "style", "look",
    ]
    .map(|each| (each, name.clone()));
    defs.insert("bind".into(), closed(&bindings, &[]));
    defs.insert(
        "card".into(),
        closed(
            &[
                ("layout", reference("layout")),
                ("overrides", reference("overrides")),
            ],
            &[],
        ),
    );
    let number = json!({ "type": "number" });
    let wait = json!({ "type": "number", "minimum": 0 });
    let pair = json!({ "type": "array", "items": number, "minItems": 2, "maxItems": 2 });
    defs.insert(
        "enter".into(),
        closed(
            &[
                ("from", pair),
                ("fade", json!({ "type": "boolean" })),
                ("secs", json!({ "type": "number", "exclusiveMinimum": 0 })),
                ("delay", wait.clone()),
                ("stagger", wait),
            ],
            &["secs"],
        ),
    );
    defs.insert(
        "range".into(),
        closed(
            &[
                ("min", number.clone()),
                ("max", number),
                ("step", json!({ "type": "number", "exclusiveMinimum": 0 })),
            ],
            &["min", "max", "step"],
        ),
    );
    defs.insert(
        "tab".into(),
        closed(
            &[
                ("key", json!({ "type": "string", "pattern": "^[^/]+$" })),
                ("caption", json!({ "type": "string" })),
            ],
            &["key", "caption"],
        ),
    );
    let action = |field: &str, value: Value| closed(&[(field, value)], &[field]);
    defs.insert(
        "action".into(),
        json!({ "oneOf": [
            { "const": "pop" },
            action("push", name.clone()),
            action("action", name.clone()),
            action("setting", json!({ "enum": ScreenSetting::ALL.map(ScreenSetting::name) })),
            action("popup", name),
        ] }),
    );
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "Tungsten UI screen",
        "description": "A screen file, listed in a manifest's ui_screens.",
        "type": "object",
        "additionalProperties": false,
        "required": ["version", "root"],
        "properties": {
            "version": { "const": SCREEN_VERSION },
            "root": reference("root_node"),
        },
        "$defs": defs,
    })
}

/// A node field's schema.
fn field_schema(field: &str) -> Value {
    let reference = |name: &str| json!({ "$ref": format!("#/$defs/{name}") });
    match field {
        "key" => json!({ "type": "string", "pattern": "^[^/]+$" }),
        "style" | "look" | "chosen" | "field" | "template" | "readout" | "mount" | "rows"
        | "sprite" | "style_field" | "enabled_field" | "visible_field" | "name_field"
        | "look_field" | "screen" => {
            json!({ "type": "string", "minLength": 1 })
        }
        "tooltip" => json!({ "anyOf": [
            { "type": "string", "minLength": 1 },
            { "type": "object", "additionalProperties": false, "required": ["screen"],
              "properties": { "screen": { "type": "string", "minLength": 1 } } },
        ] }),
        "text" | "caption" | "placeholder" => json!({ "type": "string" }),
        "max" => json!({ "type": "integer", "minimum": 1 }),
        "mono" | "danger" | "drag" | "drop" | "modal" | "centred" | "cells" => {
            json!({ "type": "boolean" })
        }
        "children" | "over" => json!({ "type": "array", "items": reference("node") }),
        "tabs" => json!({ "type": "array", "minItems": 1, "items": reference("tab") }),
        "width" | "height" => reference("length"),
        "layer" => json!({ "enum": ["game", "game_popup"] }),
        "row" => reference("node"),
        "on" => reference("action"),
        "color" | "tint" => reference("color"),
        other => reference(other),
    }
}

/// A closed object of `properties`, `required` among them.
pub(crate) fn closed(properties: &[(&str, Value)], required: &[&str]) -> Value {
    let properties: Map<String, Value> = properties
        .iter()
        .map(|(name, schema)| ((*name).to_owned(), schema.clone()))
        .collect();
    let mut object = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": properties,
    });
    if !required.is_empty() {
        object["required"] = json!(required);
    }
    object
}

#[cfg(test)]
#[path = "../tests/ui/screen_file.rs"]
mod tests;
