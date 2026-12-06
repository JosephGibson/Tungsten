//! Scripted runs (redo 7.2): the script a run follows, the report it writes,
//! and the hooks a game adds for scripts to call.
//!
//! A script is JSON at version [`SCRIPT_VERSION`]: `version`, `frames` (the
//! last frame; the run ends after it), an optional `resolution` (`[w, h]`,
//! the window's and the captures' size) and `steps`. A step has `frame`
//! (counting frame bodies from 1, skipped renders included), optional
//! `until` and `every` (default 1) that repeat it, and one verb:
//!
//! | Verb | Value |
//! | --- | --- |
//! | `press`, `release` | an action name |
//! | `cursor` | `[x, y]` in window pixels, or `{"world": [x, y]}`, a ground point under the isometric view, with an optional `"floor"` whose lift it rises by under a `Floors` table (redo 8.13) |
//! | `action` | a name registered in [`ScriptHooks`], with `args` |
//! | `spawn` | `{"prefab": id, "at": [x, y]}` |
//! | `scene` | a scene file, relative to the game's folder |
//! | `screen` | a `ui_screens` ID or a registered screen's name, opened as `tungsten::screens::open` opens it |
//! | `stage` | `{}`, or `{"ambient": [r, g, b]}` |
//! | `room` | a `rooms` ID, spawned with `World::spawn_room` at the origin under the stage (redo 7.12) |
//! | `level` | `{"room", "apply": [commands]}`, a batch applied to the live room and journaled (`World::apply_room_batch`), `{"room", "undo": true}`, its newest batch undone, or `{"room", "redo": true}`, its newest undone batch applied again; no file is written |
//! | `generate` | `{"generator": id, "seed": n, "prefix"?: id}`: `World::generate_rooms`, the generator's ID the prefix unless given, then each room spawned at its origin under the stage (redo 7.12) |
//! | `sheet` | `{"items": ["prefab:goblin", "sprite:icon"], "columns"?, "cell"?, "labels"?}` |
//! | `camera` | `{"center": [x, y], "zoom": z}`, `{"center", "view_height": h}`, `{"fit": "staged"}` or `null`; under the isometric view a centre is a ground point |
//! | `overlay` | `{"physics": bool, "kit": bool, "view": bool}` |
//! | `ui` | a bool |
//! | `capture` | a `.png` path; with `until`, a folder of `NNNN.png` named by frame |
//! | `probe` | a name registered in [`ScriptHooks`], with `args` and `path` |
//! | `assert` | `{"probe", "args"?, "path"?, "op", "value", "tolerance"?}` |
//! | `exit` | `{}` |
//!
//! Unknown keys are refused and [`Script::parse`] names the field that
//! failed (`steps[2].captur`), so a tool rejects a bad script before it
//! builds anything. A `path` is a JSON pointer (RFC 6901) into a probe's
//! value. The umbrella crate runs scripts; core holds the formats, the
//! hooks and the engine's core probes (`frame`, `entities`, `count`,
//! `camera`, `place`, a live room's place in world pixels, `room`, a
//! room's entries read back, `view`, the World's [`Orientation`] and where
//! a ground point draws, and `floors`, the World's floors and a named
//! entity's). [`json_schema`] describes the format, every verb's value with
//! it.
//!
//! ```
//! use tungsten_core::script::{Op, Script, Verb};
//!
//! let script = Script::parse(
//!     r#"{
//!         "version": 1,
//!         "frames": 60,
//!         "steps": [
//!             { "frame": 2, "press": "jump" },
//!             { "frame": 10, "until": 30, "every": 10, "capture": "shots" },
//!             { "frame": 60, "assert": { "probe": "entities", "op": ">", "value": 0 } }
//!         ]
//!     }"#,
//! )
//! .unwrap();
//! let frames: Vec<u32> = script.schedule().iter().map(|at| at.frame).collect();
//! assert_eq!(frames, [2, 10, 20, 30, 60]);
//! assert!(matches!(&script.steps[2].verb, Verb::Assert(a) if a.op == Op::Gt));
//!
//! let err = Script::parse(r#"{ "version": 1, "frames": 5, "steps": [{ "frame": 1, "captur": "a.png" }] }"#)
//!     .unwrap_err();
//! assert_eq!(err.field, "steps[0].captur");
//! ```

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};
use thiserror::Error;

use crate::assets::room::{closed, described, hint};
use crate::assets::{PlaceShape, RoomCommand, RoomJournal, RoomRegistry, TilemapInstance};
use crate::camera::{CameraState, Orientation, view_floor};
use crate::component_registry::ComponentRegistry;
use crate::display::WindowSize;
use crate::ecs::World;
use crate::floors::{Climb, Floors, floor_of};
use crate::save::{SaveId, SaveState};

/// The script format's version; a field added or changed bumps it.
pub const SCRIPT_VERSION: u32 = 1;

/// The report format's version; a field added or changed bumps it.
pub const REPORT_VERSION: u32 = 1;

/// `~=`'s tolerance when an assert gives none.
pub const DEFAULT_TOLERANCE: f64 = 1e-6;

/// The largest `resolution` side a script may ask for.
const MAX_RESOLUTION: u32 = 16_384;

/// A run's script: what to do on which frame, and when to stop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Script {
    /// [`SCRIPT_VERSION`].
    pub version: u32,
    /// The last frame; the run ends after it.
    pub frames: u32,
    /// The window's and the captures' size, `[w, h]` in pixels; the game's
    /// own when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<[u32; 2]>,
    /// The steps, in file order.
    #[serde(default)]
    pub steps: Vec<Step>,
}

impl Script {
    /// Parses and checks a script. An error names the field that failed as
    /// `serde_path_to_error` gives it (`steps[2].captur`); a version other
    /// than [`SCRIPT_VERSION`] fails before any other field is read.
    pub fn parse(text: &str) -> Result<Self, ScriptError> {
        let value: Value = serde_json::from_str(text)
            .map_err(|err| ScriptError::new("", format!("not JSON: {err}")))?;
        match value.get("version") {
            None => {
                return Err(ScriptError::new(
                    "version",
                    format!("missing; this engine reads version {SCRIPT_VERSION}"),
                ));
            }
            Some(Value::Number(n)) if n.as_u64() == Some(u64::from(SCRIPT_VERSION)) => {}
            Some(other) => {
                return Err(ScriptError::new(
                    "version",
                    format!(
                        "version {other} is not supported; this engine reads version {SCRIPT_VERSION}"
                    ),
                ));
            }
        }
        let script: Script = serde_path_to_error::deserialize(value).map_err(|err| {
            let field = err.path().to_string();
            let field = if field == "." { String::new() } else { field };
            ScriptError::new(field, err.into_inner().to_string())
        })?;
        script.check()?;
        Ok(script)
    }

    /// The checks that span fields: frames in range, a sane resolution.
    fn check(&self) -> Result<(), ScriptError> {
        if self.frames == 0 {
            return Err(ScriptError::new("frames", "must be at least 1"));
        }
        if let Some([w, h]) = self.resolution
            && (w == 0 || h == 0 || w > MAX_RESOLUTION || h > MAX_RESOLUTION)
        {
            return Err(ScriptError::new(
                "resolution",
                format!("each side must be 1 to {MAX_RESOLUTION}, got [{w}, {h}]"),
            ));
        }
        for (index, step) in self.steps.iter().enumerate() {
            let last = step.until.unwrap_or(step.frame);
            if last > self.frames {
                let field = if step.until.is_some() {
                    "until"
                } else {
                    "frame"
                };
                return Err(ScriptError::new(
                    format!("steps[{index}].{field}"),
                    format!("frame {last} is after the last frame, {}", self.frames),
                ));
            }
        }
        Ok(())
    }

    /// Every occurrence of every step, in frame order, the steps of one
    /// frame in file order: what a runner walks.
    #[must_use]
    pub fn schedule(&self) -> Vec<Occurrence> {
        let mut out: Vec<Occurrence> = self
            .steps
            .iter()
            .enumerate()
            .flat_map(|(step, s)| s.frames().map(move |frame| Occurrence { frame, step }))
            .collect();
        out.sort_by_key(|at| (at.frame, at.step));
        out
    }
}

/// One occurrence of a step: the frame it applies on and its index in
/// [`Script::steps`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Occurrence {
    /// The frame, from 1.
    pub frame: u32,
    /// The step's index in the script.
    pub step: usize,
}

/// A script that does not parse or check: the field that failed and why.
/// Prints "`<field>: <message>`", or the message alone when `field` is
/// empty.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{}{message}", field_prefix(.field))]
#[non_exhaustive]
pub struct ScriptError {
    /// The path to the field, as `serde_path_to_error` prints it
    /// (`steps[2].captur`), empty at the top.
    pub field: String,
    /// What is wrong.
    pub message: String,
}

impl ScriptError {
    fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}

fn field_prefix(field: &str) -> String {
    if field.is_empty() {
        String::new()
    } else {
        format!("{field}: ")
    }
}

/// One step: a verb on a frame, repeated every `every` frames to `until`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawStep", into = "RawStep")]
pub struct Step {
    /// The first frame it applies on, from 1.
    pub frame: u32,
    /// The last frame it may repeat on.
    pub until: Option<u32>,
    /// The repeat's stride, at least 1.
    pub every: u32,
    /// What it does.
    pub verb: Verb,
}

impl Step {
    /// The frames this step applies on.
    pub fn frames(&self) -> impl Iterator<Item = u32> + use<> {
        let every = self.every.max(1) as usize;
        (self.frame..=self.until.unwrap_or(self.frame)).step_by(every)
    }

    /// Where a `capture` on `frame` writes: the step's path, or, for a
    /// repeated capture, `NNNN.png` named by frame in the step's folder.
    /// `None` for any other verb.
    #[must_use]
    pub fn capture_path(&self, frame: u32) -> Option<PathBuf> {
        let Verb::Capture(path) = &self.verb else {
            return None;
        };
        Some(if self.until.is_some() {
            PathBuf::from(path).join(format!("{frame:04}.png"))
        } else {
            PathBuf::from(path)
        })
    }
}

/// What a step does. See the [module docs](self) for where each applies.
#[derive(Debug, Clone, PartialEq)]
pub enum Verb {
    /// Presses an action's first binding.
    Press(String),
    /// Releases an action's first binding.
    Release(String),
    /// Moves the cursor.
    Cursor(Cursor),
    /// Calls a registered action.
    Action(ActionStep),
    /// Spawns a prefab.
    Spawn(SpawnStep),
    /// Spawns a scene file under the stage.
    Scene(String),
    /// Opens a screen: a `ui_screens` file by its ID, or a screen a game
    /// registered by name (redo 7.20).
    Screen(String),
    /// Clears the game's states for an empty stage, held from its frame.
    Stage(StageStep),
    /// Spawns a room at the origin under the stage (redo 7.12).
    Room(String),
    /// Applies a batch to a live room, or undoes its newest (redo 7.12).
    Level(LevelStep),
    /// Generates rooms from a seed and spawns each at its origin under the
    /// stage (redo 7.12).
    Generate(GenerateStep),
    /// Stages and lays out items in a captioned grid.
    Sheet(SheetStep),
    /// Draws with another camera until `None`.
    Camera(Option<CameraView>),
    /// Turns debug overlays on or off.
    Overlay(OverlayStep),
    /// Whether the UI paints.
    Ui(bool),
    /// Captures the frame's render to a `.png` path, or with `until` to a
    /// folder.
    Capture(String),
    /// Reads a registered probe into the report.
    Probe(ProbeStep),
    /// Checks a probe's value.
    Assert(Assert),
    /// Ends the run after the frame.
    Exit,
}

impl Verb {
    /// The verb's key in the file: `"press"`, `"capture"`.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Verb::Press(_) => "press",
            Verb::Release(_) => "release",
            Verb::Cursor(_) => "cursor",
            Verb::Action(_) => "action",
            Verb::Spawn(_) => "spawn",
            Verb::Scene(_) => "scene",
            Verb::Screen(_) => "screen",
            Verb::Stage(_) => "stage",
            Verb::Room(_) => "room",
            Verb::Level(_) => "level",
            Verb::Generate(_) => "generate",
            Verb::Sheet(_) => "sheet",
            Verb::Camera(_) => "camera",
            Verb::Overlay(_) => "overlay",
            Verb::Ui(_) => "ui",
            Verb::Capture(_) => "capture",
            Verb::Probe(_) => "probe",
            Verb::Assert(_) => "assert",
            Verb::Exit => "exit",
        }
    }
}

/// Where `cursor` moves the cursor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Value", into = "Value")]
pub enum Cursor {
    /// `[x, y]` in window pixels.
    Window([f32; 2]),
    /// `{"world": [x, y]}`, mapped through the game's camera: under the
    /// isometric view a ground point, at [`Orientation::screen_at`].
    World([f32; 2]),
    /// `{"world": [x, y], "floor": f}` (redo 8.13): the world point on floor
    /// `f`, which under a [`Floors`] table draws lifted by `f`'s lift, so
    /// the cursor lands where the floor draws it; as [`World`](Self::World)
    /// without a table.
    Floor([f32; 2], i8),
}

impl TryFrom<Value> for Cursor {
    type Error = String;

    fn try_from(value: Value) -> Result<Self, String> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct WorldPoint {
            world: [f32; 2],
            #[serde(default)]
            floor: Option<i8>,
        }
        const SHAPE: &str = "expected [x, y] or {\"world\": [x, y], \"floor\"?: f}";
        if value.is_array() {
            serde_json::from_value(value)
                .map(Cursor::Window)
                .map_err(|err| format!("{SHAPE}: {err}"))
        } else {
            serde_json::from_value::<WorldPoint>(value)
                .map(|point| match point.floor {
                    Some(floor) => Cursor::Floor(point.world, floor),
                    None => Cursor::World(point.world),
                })
                .map_err(|err| format!("{SHAPE}: {err}"))
        }
    }
}

impl From<Cursor> for Value {
    fn from(cursor: Cursor) -> Value {
        match cursor {
            Cursor::Window(at) => json!(at),
            Cursor::World(at) => json!({ "world": at }),
            Cursor::Floor(at, floor) => json!({ "world": at, "floor": floor }),
        }
    }
}

/// `action`: a registered action and its arguments.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionStep {
    /// The action's name in [`ScriptHooks`].
    pub name: String,
    /// Its arguments, `null` when the step gives none.
    pub args: Value,
}

/// `probe`: a registered probe, its arguments and the field to keep.
#[derive(Debug, Clone, PartialEq)]
pub struct ProbeStep {
    /// The probe's name in [`ScriptHooks`].
    pub name: String,
    /// Its arguments, `null` when the step gives none.
    pub args: Value,
    /// A JSON pointer into its value; the whole value when absent.
    pub path: Option<String>,
}

/// `spawn`: a prefab at a point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpawnStep {
    /// The manifest's prefab ID.
    pub prefab: String,
    /// Where, in world pixels.
    pub at: [f32; 2],
}

/// `generate` (redo 7.12): a registered room generator, its seed and the
/// prefix of its rooms' IDs, the generator's ID when absent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerateStep {
    /// The generator's ID.
    pub generator: String,
    /// The seed.
    pub seed: u64,
    /// The prefix of its rooms' IDs; the generator's ID when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
}

/// `stage`: an empty stage, with an ambient light when given.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageStep {
    /// The stage's `AmbientLight` colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ambient: Option<[f32; 3]>,
}

/// `sheet`: items laid out in a captioned grid on the stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SheetStep {
    /// What to lay out, in order.
    pub items: Vec<SheetItem>,
    /// Columns in the grid; a near-square grid when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<u32>,
    /// A cell's size in world pixels; from the items' sprite sizes when
    /// absent, else 64 × 64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cell: Option<[f32; 2]>,
    /// Whether each cell carries its item's name.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub labels: bool,
}

fn yes() -> bool {
    true
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference"
)]
fn is_true(value: &bool) -> bool {
    *value
}

/// One item of a `sheet`: `"prefab:goblin"`, `"sprite:icon_fire"`,
/// `"animation:wisp_idle"`, `"particles:spark"`; a bare ID is a prefab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct SheetItem {
    /// What the ID names.
    pub kind: SheetKind,
    /// The manifest ID.
    pub id: String,
}

/// What a [`SheetItem`]'s ID names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetKind {
    /// A prefab, spawned as it is.
    Prefab,
    /// A sprite, drawn alone.
    Sprite,
    /// An animation, played on a loop.
    Animation,
    /// A particle config, emitting.
    Particles,
}

impl SheetKind {
    const ALL: [(SheetKind, &'static str); 4] = [
        (SheetKind::Prefab, "prefab"),
        (SheetKind::Sprite, "sprite"),
        (SheetKind::Animation, "animation"),
        (SheetKind::Particles, "particles"),
    ];

    /// The kind's prefix in the file: `"prefab"`.
    #[must_use]
    pub fn name(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(kind, _)| *kind == self)
            .map_or("prefab", |(_, name)| name)
    }
}

impl TryFrom<String> for SheetItem {
    type Error = String;

    fn try_from(item: String) -> Result<Self, String> {
        let (kind, id) = match item.split_once(':') {
            None => (SheetKind::Prefab, item.as_str()),
            Some((prefix, id)) => {
                let kind = SheetKind::ALL
                    .iter()
                    .find(|(_, name)| *name == prefix)
                    .map(|(kind, _)| *kind)
                    .ok_or_else(|| {
                        format!(
                            "sheet item `{item}`: `{prefix}` is not one of prefab, sprite, animation, particles"
                        )
                    })?;
                (kind, id)
            }
        };
        if id.is_empty() {
            return Err(format!("sheet item `{item}` names no ID"));
        }
        Ok(SheetItem {
            kind,
            id: id.to_owned(),
        })
    }
}

impl From<SheetItem> for String {
    fn from(item: SheetItem) -> String {
        format!("{}:{}", item.kind.name(), item.id)
    }
}

/// `camera`: the view a run draws with in place of the game's. Under the
/// isometric view a centre is a ground point, the view centred on its
/// [`Orientation::to_view`], and a staged fit covers the
/// [`Orientation::view_rect`] of what the stage holds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawCamera", into = "RawCamera")]
pub enum CameraView {
    /// Centred on a world point at a zoom.
    Zoom {
        /// The view's centre in world pixels.
        center: [f32; 2],
        /// Screen pixels per world pixel.
        zoom: f32,
    },
    /// Centred on a world point, showing `view_height` world pixels.
    ViewHeight {
        /// The view's centre in world pixels.
        center: [f32; 2],
        /// World pixels from the view's top to its bottom.
        view_height: f32,
    },
    /// Fits what the stage holds.
    FitStaged,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCamera {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    center: Option<[f32; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    zoom: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    view_height: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fit: Option<String>,
}

impl TryFrom<RawCamera> for CameraView {
    type Error = String;

    fn try_from(raw: RawCamera) -> Result<Self, String> {
        const SHAPE: &str = "give `center` with `zoom` or `view_height`, or `fit`: \"staged\"";
        match raw {
            RawCamera {
                center: None,
                zoom: None,
                view_height: None,
                fit: Some(fit),
            } if fit == "staged" => Ok(CameraView::FitStaged),
            RawCamera {
                center: Some(center),
                zoom: Some(zoom),
                view_height: None,
                fit: None,
            } => positive("zoom", zoom).map(|zoom| CameraView::Zoom { center, zoom }),
            RawCamera {
                center: Some(center),
                zoom: None,
                view_height: Some(height),
                fit: None,
            } => positive("view_height", height).map(|view_height| CameraView::ViewHeight {
                center,
                view_height,
            }),
            _ => Err(SHAPE.to_owned()),
        }
    }
}

impl From<CameraView> for RawCamera {
    fn from(view: CameraView) -> RawCamera {
        match view {
            CameraView::Zoom { center, zoom } => RawCamera {
                center: Some(center),
                zoom: Some(zoom),
                ..RawCamera::default()
            },
            CameraView::ViewHeight {
                center,
                view_height,
            } => RawCamera {
                center: Some(center),
                view_height: Some(view_height),
                ..RawCamera::default()
            },
            CameraView::FitStaged => RawCamera {
                fit: Some("staged".to_owned()),
                ..RawCamera::default()
            },
        }
    }
}

fn positive(field: &str, value: f32) -> Result<f32, String> {
    if value > 0.0 {
        Ok(value)
    } else {
        Err(format!("`{field}` must be above 0, got {value}"))
    }
}

/// `overlay`: debug overlays on or off; an absent one is left as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlayStep {
    /// The physics overlay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physics: Option<bool>,
    /// The kit's debug overlay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kit: Option<bool>,
    /// The view overlay (redo 8.12): under the isometric view, a cross at
    /// each drawn sprite's ground point and each standing tile's foot,
    /// labelled with the z it sorts at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<bool>,
}

/// An `assert` step's check of a probe's value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assert {
    /// The probe's name in [`ScriptHooks`].
    pub probe: String,
    /// The probe's arguments, `null` when absent.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub args: Value,
    /// A JSON pointer into the probe's value; the whole value when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// How the value compares.
    pub op: Op,
    /// What it compares against.
    pub value: Value,
    /// `~=`'s tolerance, [`DEFAULT_TOLERANCE`] when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<f64>,
}

/// An assert's comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    /// `==`: equal; numbers compare by value, arrays and objects by member.
    #[serde(rename = "==")]
    Eq,
    /// `!=`: not `==`.
    #[serde(rename = "!=")]
    Ne,
    /// `<`: two numbers, or two strings by bytes.
    #[serde(rename = "<")]
    Lt,
    /// `<=`.
    #[serde(rename = "<=")]
    Le,
    /// `>`.
    #[serde(rename = ">")]
    Gt,
    /// `>=`.
    #[serde(rename = ">=")]
    Ge,
    /// `~=`: two numbers, or two arrays of numbers of one length, within
    /// the tolerance.
    #[serde(rename = "~=")]
    Near,
}

impl Op {
    /// The op as the file writes it: `"=="`.
    #[must_use]
    pub fn symbol(self) -> &'static str {
        match self {
            Op::Eq => "==",
            Op::Ne => "!=",
            Op::Lt => "<",
            Op::Le => "<=",
            Op::Gt => ">",
            Op::Ge => ">=",
            Op::Near => "~=",
        }
    }
}

impl fmt::Display for Op {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl Assert {
    /// Whether `probed`, the probe's whole value, holds: the `path`'s field
    /// selected, then compared by `op`. `Err` when the path finds nothing
    /// or the op cannot compare the two values.
    pub fn check(&self, probed: &Value) -> Result<bool, String> {
        let actual = select(probed, self.path.as_deref())?;
        match self.op {
            Op::Eq => Ok(values_equal(actual, &self.value)),
            Op::Ne => Ok(!values_equal(actual, &self.value)),
            Op::Lt | Op::Le | Op::Gt | Op::Ge => {
                let ordering = order(actual, &self.value).ok_or_else(|| {
                    format!(
                        "`{}` compares two numbers or two strings, not {} and {}",
                        self.op,
                        kind_of(actual),
                        kind_of(&self.value)
                    )
                })?;
                Ok(match self.op {
                    Op::Lt => ordering == Ordering::Less,
                    Op::Le => ordering != Ordering::Greater,
                    Op::Gt => ordering == Ordering::Greater,
                    _ => ordering != Ordering::Less,
                })
            }
            Op::Near => near(
                actual,
                &self.value,
                self.tolerance.unwrap_or(DEFAULT_TOLERANCE),
            ),
        }
    }

    /// The report's entry for this assert on `frame`: `probed` is the
    /// probe's value, or the error that kept it from reading.
    #[must_use]
    pub fn evaluate(&self, frame: u32, probed: Result<&Value, String>) -> AssertReport {
        let mut report = AssertReport {
            frame,
            probe: self.probe.clone(),
            path: self.path.clone(),
            op: self.op,
            value: self.value.clone(),
            actual: Value::Null,
            passed: false,
            error: None,
        };
        match probed {
            Err(err) => report.error = Some(err),
            Ok(probed) => {
                if let Ok(actual) = select(probed, self.path.as_deref()) {
                    report.actual = actual.clone();
                }
                match self.check(probed) {
                    Ok(holds) => report.passed = holds,
                    Err(err) => report.error = Some(err),
                }
            }
        }
        report
    }
}

/// The field of `value` a JSON pointer names, or the whole value for
/// `None`. `Err` names the pointer when it finds nothing.
pub fn select<'v>(value: &'v Value, path: Option<&str>) -> Result<&'v Value, String> {
    match path {
        None => Ok(value),
        Some(path) => value
            .pointer(path)
            .ok_or_else(|| format!("path `{path}` finds nothing in {value}")),
    }
}

/// Two JSON numbers by value: two integers exactly, whatever their size,
/// and a float with either through `f64`.
fn number_order(x: &serde_json::Number, y: &serde_json::Number) -> Option<Ordering> {
    let integer = |n: &serde_json::Number| {
        n.as_i64()
            .map(i128::from)
            .or_else(|| n.as_u64().map(i128::from))
    };
    match (integer(x), integer(y)) {
        (Some(x), Some(y)) => Some(x.cmp(&y)),
        _ => x.as_f64()?.partial_cmp(&y.as_f64()?),
    }
}

/// `==` on JSON values, numbers compared by value.
fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => number_order(x, y) == Some(Ordering::Equal),
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(x, y)| values_equal(x, y))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(key, x)| y.get(key).is_some_and(|y| values_equal(x, y)))
        }
        _ => a == b,
    }
}

fn order(a: &Value, b: &Value) -> Option<Ordering> {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => number_order(x, y),
        (Value::String(x), Value::String(y)) => Some(x.cmp(y)),
        _ => None,
    }
}

fn near(a: &Value, b: &Value, tolerance: f64) -> Result<bool, String> {
    let shape = || {
        format!(
            "`~=` compares two numbers or two arrays of numbers of one length, not {} and {}",
            kind_of(a),
            kind_of(b)
        )
    };
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            Ok((x.as_f64().ok_or_else(shape)? - y.as_f64().ok_or_else(shape)?).abs() <= tolerance)
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            let mut holds = true;
            for (x, y) in x.iter().zip(y) {
                let (Some(x), Some(y)) = (x.as_f64(), y.as_f64()) else {
                    return Err(shape());
                };
                holds &= (x - y).abs() <= tolerance;
            }
            Ok(holds)
        }
        _ => Err(shape()),
    }
}

fn kind_of(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a bool",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    }
}

/// The step as the file writes it: every verb a key, one present.
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStep {
    frame: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    every: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    press: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    release: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cursor: Option<Cursor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    action: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    spawn: Option<SpawnStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scene: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    screen: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stage: Option<StageStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    room: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    level: Option<LevelStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    generate: Option<GenerateStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sheet: Option<SheetStep>,
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    #[expect(clippy::option_option, reason = "an absent key differs from `null`")]
    camera: Option<Option<CameraView>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    overlay: Option<OverlayStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ui: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    capture: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    probe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    assert: Option<Assert>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exit: Option<ExitStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    args: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    path: Option<String>,
}

/// `exit`'s value: `{}`.
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExitStep {}

/// `level`'s value (redo 7.12): a room and what the step does to it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RawLevel", into = "RawLevel")]
pub struct LevelStep {
    /// The room, a `rooms` ID, live when the step runs.
    pub room: String,
    /// What the step does to it.
    pub edit: LevelEdit,
}

/// What a `level` step does to its room.
#[derive(Debug, Clone, PartialEq)]
pub enum LevelEdit {
    /// Applies the batch as `tungsten level apply` does, patches the live
    /// room and journals it, writing no file.
    Apply(Vec<RoomCommand>),
    /// Undoes the room's newest journaled batch.
    Undo,
    /// Applies the room's newest undone batch again.
    Redo,
}

/// `level` as the file writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLevel {
    room: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    apply: Option<Vec<RoomCommand>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    undo: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    redo: Option<bool>,
}

impl TryFrom<RawLevel> for LevelStep {
    type Error = String;

    fn try_from(raw: RawLevel) -> Result<Self, String> {
        let edit = match (raw.apply, raw.undo, raw.redo) {
            (Some(batch), None, None) if batch.is_empty() => {
                return Err("`apply` needs at least one command".to_owned());
            }
            (Some(batch), None, None) => LevelEdit::Apply(batch),
            (None, Some(true), None) => LevelEdit::Undo,
            (None, None, Some(true)) => LevelEdit::Redo,
            (None, Some(false), None) => return Err("`undo` is `true` or left out".to_owned()),
            (None, None, Some(false)) => return Err("`redo` is `true` or left out".to_owned()),
            (None, None, None) => {
                return Err("`level` needs `apply`, `undo` or `redo`".to_owned());
            }
            _ => {
                return Err("`level` takes one of `apply`, `undo` and `redo`".to_owned());
            }
        };
        Ok(Self {
            room: raw.room,
            edit,
        })
    }
}

impl From<LevelStep> for RawLevel {
    fn from(step: LevelStep) -> Self {
        let (apply, undo, redo) = match step.edit {
            LevelEdit::Apply(batch) => (Some(batch), None, None),
            LevelEdit::Undo => (None, Some(true), None),
            LevelEdit::Redo => (None, None, Some(true)),
        };
        Self {
            room: step.room,
            apply,
            undo,
            redo,
        }
    }
}

/// A present key, `null` included: `Some(None)` for `"camera": null`.
#[expect(clippy::option_option, reason = "an absent key differs from `null`")]
fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(deserializer).map(Some)
}

impl TryFrom<RawStep> for Step {
    type Error = String;

    fn try_from(raw: RawStep) -> Result<Self, String> {
        if raw.frame == 0 {
            return Err("`frame` counts from 1".to_owned());
        }
        if let Some(until) = raw.until
            && until < raw.frame
        {
            return Err(format!("`until` {until} is before `frame` {}", raw.frame));
        }
        if raw.every.is_some() && raw.until.is_none() {
            return Err("`every` needs `until`".to_owned());
        }
        let every = raw.every.unwrap_or(1);
        if every == 0 {
            return Err("`every` must be at least 1".to_owned());
        }
        let mut verbs: Vec<(&str, Verb)> = Vec::new();
        if let Some(name) = raw.press {
            verbs.push(("press", Verb::Press(name)));
        }
        if let Some(name) = raw.release {
            verbs.push(("release", Verb::Release(name)));
        }
        if let Some(cursor) = raw.cursor {
            verbs.push(("cursor", Verb::Cursor(cursor)));
        }
        if let Some(name) = raw.action {
            let args = raw.args.clone().unwrap_or(Value::Null);
            verbs.push(("action", Verb::Action(ActionStep { name, args })));
        }
        if let Some(spawn) = raw.spawn {
            verbs.push(("spawn", Verb::Spawn(spawn)));
        }
        if let Some(scene) = raw.scene {
            verbs.push(("scene", Verb::Scene(scene)));
        }
        if let Some(id) = raw.screen {
            verbs.push(("screen", Verb::Screen(id)));
        }
        if let Some(stage) = raw.stage {
            verbs.push(("stage", Verb::Stage(stage)));
        }
        if let Some(room) = raw.room {
            verbs.push(("room", Verb::Room(room)));
        }
        if let Some(level) = raw.level {
            verbs.push(("level", Verb::Level(level)));
        }
        if let Some(generate) = raw.generate {
            verbs.push(("generate", Verb::Generate(generate)));
        }
        if let Some(sheet) = raw.sheet {
            verbs.push(("sheet", Verb::Sheet(sheet)));
        }
        if let Some(camera) = raw.camera {
            verbs.push(("camera", Verb::Camera(camera)));
        }
        if let Some(overlay) = raw.overlay {
            verbs.push(("overlay", Verb::Overlay(overlay)));
        }
        if let Some(ui) = raw.ui {
            verbs.push(("ui", Verb::Ui(ui)));
        }
        if let Some(capture) = raw.capture {
            verbs.push(("capture", Verb::Capture(capture)));
        }
        if let Some(name) = raw.probe {
            let args = raw.args.clone().unwrap_or(Value::Null);
            let path = raw.path.clone();
            verbs.push(("probe", Verb::Probe(ProbeStep { name, args, path })));
        }
        if let Some(assert) = raw.assert {
            verbs.push(("assert", Verb::Assert(assert)));
        }
        if raw.exit.is_some() {
            verbs.push(("exit", Verb::Exit));
        }
        let verb = match verbs.len() {
            0 => return Err("a step needs a verb".to_owned()),
            1 => verbs.pop().map_or(Verb::Exit, |(_, verb)| verb),
            _ => {
                let names: Vec<String> =
                    verbs.iter().map(|(name, _)| format!("`{name}`")).collect();
                return Err(format!("a step takes one verb, not {}", names.join(", ")));
            }
        };
        if raw.args.is_some() && !matches!(verb, Verb::Action(_) | Verb::Probe(_)) {
            return Err(format!(
                "`args` goes with `action` or `probe`, not `{}`",
                verb.name()
            ));
        }
        if raw.path.is_some() && !matches!(verb, Verb::Probe(_)) {
            return Err(format!("`path` goes with `probe`, not `{}`", verb.name()));
        }
        if raw.until.is_some()
            && matches!(
                verb,
                Verb::Exit
                    | Verb::Stage(_)
                    | Verb::Sheet(_)
                    | Verb::Room(_)
                    | Verb::Level(_)
                    | Verb::Generate(_)
            )
        {
            return Err(format!("`{}` does not repeat; drop `until`", verb.name()));
        }
        check_verb(&verb, raw.until.is_some())?;
        Ok(Step {
            frame: raw.frame,
            until: raw.until,
            every,
            verb,
        })
    }
}

/// The checks of one verb's value beyond its shape.
fn check_verb(verb: &Verb, repeats: bool) -> Result<(), String> {
    match verb {
        Verb::Press(name) | Verb::Release(name) | Verb::Scene(name) | Verb::Screen(name) => {
            non_empty(name)
        }
        Verb::Room(id) | Verb::Level(LevelStep { room: id, .. }) => hook_name(id),
        Verb::Generate(generate) => {
            hook_name(&generate.generator)?;
            generate.prefix.as_deref().map_or(Ok(()), hook_name)
        }
        Verb::Action(ActionStep { name, .. }) => hook_name(name),
        Verb::Probe(ProbeStep { name, path, .. }) => {
            hook_name(name)?;
            pointer(path.as_deref())
        }
        Verb::Assert(assert) => {
            hook_name(&assert.probe)?;
            pointer(assert.path.as_deref())?;
            match assert.tolerance {
                Some(_) if assert.op != Op::Near => Err("`tolerance` goes with `~=`".to_owned()),
                Some(t) if t.is_nan() || t < 0.0 => {
                    Err(format!("`tolerance` must be 0 or above, got {t}"))
                }
                _ => Ok(()),
            }
        }
        Verb::Spawn(spawn) => non_empty(&spawn.prefab),
        Verb::Sheet(sheet) => {
            if sheet.items.is_empty() {
                return Err("`sheet` needs at least one item".to_owned());
            }
            if sheet.columns == Some(0) {
                return Err("`columns` must be at least 1".to_owned());
            }
            if let Some([w, h]) = sheet.cell {
                positive("cell", w.min(h))?;
            }
            Ok(())
        }
        Verb::Capture(path) => {
            let png = path.to_ascii_lowercase().ends_with(".png");
            match (repeats, png) {
                (false, false) => Err(format!("`capture` writes a .png file, not `{path}`")),
                (true, true) => Err(format!(
                    "a repeated `capture` names a folder for its NNNN.png frames, not `{path}`"
                )),
                _ => Ok(()),
            }
        }
        Verb::Overlay(overlay)
            if overlay.physics.is_none() && overlay.kit.is_none() && overlay.view.is_none() =>
        {
            Err("`overlay` names one or more of `physics`, `kit` and `view`".to_owned())
        }
        _ => Ok(()),
    }
}

fn non_empty(value: &str) -> Result<(), String> {
    if value.is_empty() {
        Err("must not be empty".to_owned())
    } else {
        Ok(())
    }
}

fn hook_name(name: &str) -> Result<(), String> {
    if valid_name(name) {
        Ok(())
    } else {
        Err(format!("`{name}` must match [a-z][a-z0-9_]*"))
    }
}

fn pointer(path: Option<&str>) -> Result<(), String> {
    match path {
        Some(path) if !path.is_empty() && !path.starts_with('/') => Err(format!(
            "`path` is a JSON pointer, `/position` or `/0`, not `{path}`"
        )),
        _ => Ok(()),
    }
}

/// `[a-z][a-z0-9_]*`.
fn valid_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_lowercase())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

impl From<Step> for RawStep {
    fn from(step: Step) -> RawStep {
        let mut raw = RawStep {
            frame: step.frame,
            until: step.until,
            every: (step.every != 1).then_some(step.every),
            ..RawStep::default()
        };
        match step.verb {
            Verb::Press(name) => raw.press = Some(name),
            Verb::Release(name) => raw.release = Some(name),
            Verb::Cursor(cursor) => raw.cursor = Some(cursor),
            Verb::Action(ActionStep { name, args }) => {
                raw.action = Some(name);
                raw.args = (!args.is_null()).then_some(args);
            }
            Verb::Spawn(spawn) => raw.spawn = Some(spawn),
            Verb::Scene(scene) => raw.scene = Some(scene),
            Verb::Screen(id) => raw.screen = Some(id),
            Verb::Stage(stage) => raw.stage = Some(stage),
            Verb::Room(room) => raw.room = Some(room),
            Verb::Level(level) => raw.level = Some(level),
            Verb::Generate(generate) => raw.generate = Some(generate),
            Verb::Sheet(sheet) => raw.sheet = Some(sheet),
            Verb::Camera(camera) => raw.camera = Some(camera),
            Verb::Overlay(overlay) => raw.overlay = Some(overlay),
            Verb::Ui(ui) => raw.ui = Some(ui),
            Verb::Capture(path) => raw.capture = Some(path),
            Verb::Probe(ProbeStep { name, args, path }) => {
                raw.probe = Some(name);
                raw.args = (!args.is_null()).then_some(args);
                raw.path = path;
            }
            Verb::Assert(assert) => raw.assert = Some(assert),
            Verb::Exit => raw.exit = Some(ExitStep {}),
        }
        raw
    }
}

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ending {
    /// After the script's last frame.
    Frames,
    /// On an `exit` step.
    Exit,
    /// On the game's own exit.
    GameExit,
    /// On a fatal error: a failed frame or setup.
    Failed,
}

/// What a run did, written on every ending at [`REPORT_VERSION`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// [`REPORT_VERSION`].
    pub version: u32,
    /// The script's path as the run was given it.
    pub script: String,
    /// Frames run.
    pub frames: u32,
    /// How the run ended.
    pub ended: Ending,
    /// The fatal error, for a `failed` ending.
    pub error: Option<String>,
    /// Whether the run passed: [`Report::finish`]'s verdict.
    pub passed: bool,
    /// Each capture, written or not.
    pub captures: Vec<CaptureReport>,
    /// Each probe's value.
    pub probes: Vec<ProbeReport>,
    /// Each assert.
    pub asserts: Vec<AssertReport>,
    /// The steps that failed.
    pub failed_steps: Vec<FailedStep>,
    /// The occurrences the run never settled.
    pub unreached: Vec<Unreached>,
    /// The run's log lines at warning and error level.
    pub log: LogReport,
}

impl Report {
    /// An empty report of the script at `script`, ended `failed` until
    /// [`finish`](Self::finish) says otherwise.
    #[must_use]
    pub fn new(script: impl Into<String>) -> Self {
        Self {
            version: REPORT_VERSION,
            script: script.into(),
            frames: 0,
            ended: Ending::Failed,
            error: None,
            passed: false,
            captures: Vec::new(),
            probes: Vec::new(),
            asserts: Vec::new(),
            failed_steps: Vec::new(),
            unreached: Vec::new(),
            log: LogReport::default(),
        }
    }

    /// Records the ending and the fatal error, and sets
    /// [`passed`](Self::passed): the run ended in `frames`, `exit` or
    /// `game_exit`, every assert and capture passed, no step failed and
    /// nothing went unreached. Log lines only count.
    pub fn finish(&mut self, ended: Ending, error: Option<String>) {
        self.ended = ended;
        self.error = error;
        self.passed = ended != Ending::Failed
            && self.error.is_none()
            && self.asserts.iter().all(|a| a.passed)
            && self.captures.iter().all(|c| c.written)
            && self.failed_steps.is_empty()
            && self.unreached.is_empty();
    }
}

/// One capture in a [`Report`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureReport {
    /// The frame it was armed on.
    pub frame: u32,
    /// Where it was to be written.
    pub path: String,
    /// Whether the PNG was written.
    pub written: bool,
    /// Why not, when it was not.
    pub error: Option<String>,
}

/// One probe's value in a [`Report`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProbeReport {
    /// The frame it read after.
    pub frame: u32,
    /// The probe's name.
    pub name: String,
    /// The pointer it kept, when the step gave one.
    pub path: Option<String>,
    /// The value, or the pointer's field of it.
    pub value: Value,
}

/// One assert in a [`Report`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssertReport {
    /// The frame it checked after.
    pub frame: u32,
    /// The probe it read.
    pub probe: String,
    /// The pointer into the probe's value.
    pub path: Option<String>,
    /// The comparison.
    pub op: Op,
    /// The expected value.
    pub value: Value,
    /// The value the probe gave at `path`, `null` when it gave none.
    pub actual: Value,
    /// Whether it held.
    pub passed: bool,
    /// Why it could not compare: an unknown probe, a probe's error, a path
    /// that finds nothing, values the op cannot compare.
    pub error: Option<String>,
}

/// A step that failed in a [`Report`]: an action's error, an unknown
/// action, probe or prefab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FailedStep {
    /// The frame.
    pub frame: u32,
    /// The step's index in the script.
    pub index: usize,
    /// The step's verb, as the file writes it.
    pub verb: String,
    /// What went wrong.
    pub error: String,
}

/// An occurrence the run never settled in a [`Report`]: a step after the
/// run's end, or one after render on a frame the game exited.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unreached {
    /// The frame.
    pub frame: u32,
    /// The step's index in the script.
    pub index: usize,
    /// The step's verb, as the file writes it.
    pub verb: String,
}

/// A run's log lines at warning and error level in a [`Report`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LogReport {
    /// Error lines.
    pub errors: u32,
    /// Warning lines.
    pub warnings: u32,
    /// The first five error lines.
    pub first_errors: Vec<String>,
}

/// What a running script shows the World: its frame and the camera it
/// draws with. The runner keeps it; the `frame` and `camera` probes read it.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScriptRun {
    /// The frame, from 1.
    pub frame: u32,
    /// The `camera` step's view in force, as the frame drew it; `None`
    /// while the game's camera draws.
    pub drawn_camera: Option<CameraState>,
}

/// A script action: changes the World before the frame's `PreUpdate`. The
/// `Err` fails the step.
pub type ScriptAction = dyn Fn(&mut World, &Value) -> Result<(), String>;

/// A script probe: reads the World after the frame. The `Err` fails the
/// step.
pub type ScriptProbe = dyn Fn(&World, &Value) -> Result<Value, String>;

struct Hook<F: ?Sized> {
    doc: &'static str,
    run: Rc<F>,
}

/// The actions and probes scripts call by name, each with a one-line doc:
/// a `World` resource the engine inserts with its own probes, and that a
/// game or plugin adds to in `build`.
///
/// ```
/// use serde_json::{Value, json};
/// use tungsten_core::World;
/// use tungsten_core::script::ScriptHooks;
///
/// struct Score(u32);
///
/// let mut world = World::new();
/// world.insert_resource(Score(0));
/// world.add_script_action("add_score", "Adds `{\"points\": n}` to the score.", |world, args| {
///     let points = args["points"].as_u64().ok_or("`points` must be a number")?;
///     world.resource_mut::<Score>().0 += u32::try_from(points).map_err(|e| e.to_string())?;
///     Ok(())
/// });
/// world.add_script_probe("score", "The score.", |world, _| Ok(json!(world.resource::<Score>().0)));
///
/// ScriptHooks::call_action(&mut world, "add_score", &json!({ "points": 3 })).unwrap();
/// assert_eq!(ScriptHooks::read_probe(&world, "score", &Value::Null), Ok(json!(3)));
/// assert!(ScriptHooks::read_probe(&world, "lives", &Value::Null).is_err());
/// ```
pub struct ScriptHooks {
    actions: BTreeMap<String, Hook<ScriptAction>>,
    probes: BTreeMap<String, Hook<ScriptProbe>>,
}

impl Default for ScriptHooks {
    fn default() -> Self {
        Self::new()
    }
}

impl ScriptHooks {
    /// The core probes: `frame`, `entities`, `count`, `camera`, `place`,
    /// `room`, `view` and `floors`.
    #[must_use]
    pub fn new() -> Self {
        let mut hooks = Self {
            actions: BTreeMap::new(),
            probes: BTreeMap::new(),
        };
        hooks.add_probe("frame", "The script's frame, from 1.", |world, _| {
            Ok(json!(
                world.get_resource::<ScriptRun>().map_or(0, |run| run.frame)
            ))
        });
        hooks.add_probe("entities", "How many entities are alive.", |world, _| {
            Ok(json!(world.entity_count()))
        });
        hooks.add_probe(
            "count",
            "`{\"component\": name}`: how many entities hold a component registered as itself; one a definition registers (the kit's, such as `health`) has no count: use `entities` or a game probe.",
            probe_count,
        );
        hooks.add_probe(
            "camera",
            "The game's camera `{position, zoom, rotation}`; `{\"drawn\": true}` for the view the frame drew.",
            probe_camera,
        );
        hooks.add_probe(
            "place",
            "`{\"room\", \"id\"}`: a live room's place in world pixels, a point `[x, y]`, an area `{min, size}` or a route's points.",
            probe_place,
        );
        hooks.add_probe(
            "room",
            "`{\"room\"}`: a room read back: `live`, `origin`, `cell`, `size`, `orientation` (its own, or null), `floors` (a storeyed room's `base`, `levels`, `storey` and `above`, redo 8.13), `tileset`, its `layers`, `shapes`, `objects` (each with `world`, its spawn point in world pixels, and `alive` while live) and `places`, and its journal's `undo` and `redo` counts; `{\"room\", \"id\"}`: one entry as `{kind, index, entry}`, each `null` for an ID the room lacks (with `nearest`, the ID a misspelt one may have meant), so `/kind == null` asserts an entry is gone.",
            probe_room,
        );
        hooks.add_probe(
            "view",
            "The World's view, `{orientation}`, `orthogonal` or `isometric`; `{\"at\": [x, y]}`, a ground point, adds `view`, where it draws in the view's space, and `screen`, its window pixels through the game's camera.",
            probe_view,
        );
        hooks.add_probe(
            "floors",
            "The World's floors (redo 8.13): `base`, `levels` (each `{floor, layers}`), `storey`, `above` and `focus`, the floor the view shows (null with no focus); `{\"levels\": []}` without a table. `{\"of\": name}` adds a named entity's `floor` and whether it is `climbing`.",
            probe_floors,
        );
        hooks
    }

    /// Registers the action `name`, documented by `doc` (one line).
    ///
    /// # Panics
    ///
    /// When `name` is not `[a-z][a-z0-9_]*` or is already an action.
    #[track_caller]
    pub fn add_action(
        &mut self,
        name: &str,
        doc: &'static str,
        run: impl Fn(&mut World, &Value) -> Result<(), String> + 'static,
    ) {
        assert!(
            valid_name(name),
            "ScriptHooks::add_action: `{name}` must match [a-z][a-z0-9_]*"
        );
        assert!(
            !self.actions.contains_key(name),
            "ScriptHooks::add_action: `{name}` is already an action"
        );
        self.actions.insert(
            name.to_owned(),
            Hook {
                doc,
                run: Rc::new(run),
            },
        );
    }

    /// [`add_action`](Self::add_action) with typed arguments (S-176): the
    /// step's `args` deserialize into `A`, `null` (a step that gives none)
    /// as `A::default()`, and a value that does not deserialize fails the
    /// step with serde's message.
    ///
    /// # Panics
    ///
    /// As [`add_action`](Self::add_action).
    #[track_caller]
    pub fn add_action_typed<A: DeserializeOwned + Default + 'static>(
        &mut self,
        name: &str,
        doc: &'static str,
        run: impl Fn(&mut World, A) -> Result<(), String> + 'static,
    ) {
        self.add_action(name, doc, move |world, args| {
            let args = if args.is_null() {
                A::default()
            } else {
                hook_args(args)?
            };
            run(world, args)
        });
    }

    /// Registers the probe `name`, documented by `doc` (one line).
    ///
    /// # Panics
    ///
    /// When `name` is not `[a-z][a-z0-9_]*` or is already a probe.
    #[track_caller]
    pub fn add_probe(
        &mut self,
        name: &str,
        doc: &'static str,
        run: impl Fn(&World, &Value) -> Result<Value, String> + 'static,
    ) {
        assert!(
            valid_name(name),
            "ScriptHooks::add_probe: `{name}` must match [a-z][a-z0-9_]*"
        );
        assert!(
            !self.probes.contains_key(name),
            "ScriptHooks::add_probe: `{name}` is already a probe"
        );
        self.probes.insert(
            name.to_owned(),
            Hook {
                doc,
                run: Rc::new(run),
            },
        );
    }

    /// Whether `name` is an action.
    #[must_use]
    pub fn has_action(&self, name: &str) -> bool {
        self.actions.contains_key(name)
    }

    /// Whether `name` is a probe.
    #[must_use]
    pub fn has_probe(&self, name: &str) -> bool {
        self.probes.contains_key(name)
    }

    /// The actions' names and docs, sorted by name.
    pub fn actions(&self) -> impl Iterator<Item = (&str, &'static str)> {
        self.actions
            .iter()
            .map(|(name, hook)| (name.as_str(), hook.doc))
    }

    /// The probes' names and docs, sorted by name.
    pub fn probes(&self) -> impl Iterator<Item = (&str, &'static str)> {
        self.probes
            .iter()
            .map(|(name, hook)| (name.as_str(), hook.doc))
    }

    /// Runs the action `name` of `world`'s hooks on `world`. `Err` for an
    /// unknown action or the action's own error.
    pub fn call_action(world: &mut World, name: &str, args: &Value) -> Result<(), String> {
        let run = world
            .get_resource::<ScriptHooks>()
            .and_then(|hooks| hooks.actions.get(name))
            .map(|hook| Rc::clone(&hook.run))
            .ok_or_else(|| format!("unknown action `{name}`"))?;
        run(world, args).map_err(|err| format!("action `{name}`: {err}"))
    }

    /// Reads the probe `name` of `world`'s hooks. `Err` for an unknown
    /// probe or the probe's own error.
    pub fn read_probe(world: &World, name: &str, args: &Value) -> Result<Value, String> {
        let hook = world
            .get_resource::<ScriptHooks>()
            .and_then(|hooks| hooks.probes.get(name))
            .ok_or_else(|| format!("unknown probe `{name}`"))?;
        (hook.run)(world, args).map_err(|err| format!("probe `{name}`: {err}"))
    }
}

impl fmt::Debug for ScriptHooks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScriptHooks")
            .field("actions", &self.actions.keys().collect::<Vec<_>>())
            .field("probes", &self.probes.keys().collect::<Vec<_>>())
            .finish()
    }
}

/// A hook's arguments as `T`, serde's error as the message.
fn hook_args<T: DeserializeOwned>(args: &Value) -> Result<T, String> {
    T::deserialize(args).map_err(|err| format!("args: {err}"))
}

fn probe_count(world: &World, args: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Args {
        component: String,
    }
    let Args { component } = hook_args(args)?;
    let registry = world
        .get_resource::<ComponentRegistry>()
        .filter(|registry| registry.contains(&component))
        .ok_or_else(|| format!("unknown component `{component}`"))?;
    registry.count(&component, world).map(|n| json!(n)).ok_or_else(|| {
        format!(
            "component `{component}` is registered by a definition, so its spawned types are its build's; count it with a game probe"
        )
    })
}

fn probe_place(world: &World, args: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Args {
        room: String,
        id: String,
    }
    let Args { room, id } = hook_args(args)?;
    let rooms = world
        .get_resource::<RoomRegistry>()
        .ok_or("the World has no rooms")?;
    if rooms.compiled(&room).is_none() {
        return Err(format!("unknown room `{room}`"));
    }
    let place = rooms
        .place(&room, &id)
        .ok_or_else(|| format!("room `{room}` has no place `{id}`"))?;
    let origin = rooms
        .live(&room)
        .filter(|&instance| world.is_alive(instance))
        .and_then(|instance| world.get::<TilemapInstance>(instance))
        .map(|instance| instance.origin)
        .ok_or_else(|| format!("room `{room}` is not live"))?;
    Ok(match &place.shape {
        PlaceShape::Point(point) => {
            let point = *point + origin;
            json!([point.x, point.y])
        }
        PlaceShape::Rect { min, size } => {
            let min = *min + origin;
            json!({ "min": [min.x, min.y], "size": [size.x, size.y] })
        }
        PlaceShape::Route(stops) => json!(
            stops
                .iter()
                .map(|stop| {
                    let stop = *stop + origin;
                    [stop.x, stop.y]
                })
                .collect::<Vec<_>>()
        ),
    })
}

fn probe_room(world: &World, args: &Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Args {
        room: String,
        #[serde(default)]
        id: Option<String>,
    }
    let Args { room, id } = hook_args(args)?;
    let rooms = world
        .get_resource::<RoomRegistry>()
        .ok_or("the World has no rooms")?;
    let document = rooms
        .room(&room)
        .ok_or_else(|| format!("unknown room `{room}`{}", hint(&room, rooms.ids())))?;
    let origin = rooms
        .live(&room)
        .filter(|&instance| world.is_alive(instance))
        .and_then(|instance| world.get::<TilemapInstance>(instance))
        .map(|instance| instance.origin);
    let cell = glam::Vec2::new(document.cell[0] as f32, document.cell[1] as f32);
    let written = |entry: Result<Value, serde_json::Error>| entry.unwrap_or_default();
    // An object as its file writes it and, while its room is live, where it
    // spawns in world pixels and whether the entity it spawned as lives.
    let object = |object: &crate::assets::room::RoomObject| {
        let mut entry = written(serde_json::to_value(object));
        if let Some(origin) = origin {
            let at = origin + glam::Vec2::from(object.at) * cell;
            let alive = world
                .get_resource::<SaveState>()
                .and_then(|state| {
                    state.named_entity(SaveId::authored(&format!("{room}.{}", object.id)))
                })
                .is_some_and(|entity| world.is_alive(entity));
            entry["world"] = json!([at.x, at.y]);
            entry["alive"] = json!(alive);
        }
        entry
    };
    if let Some(id) = id {
        let found = if let Some(at) = document.shapes.iter().position(|shape| shape.id == id) {
            (
                "shape",
                at,
                written(serde_json::to_value(&document.shapes[at])),
            )
        } else if let Some(at) = document.objects.iter().position(|entry| entry.id == id) {
            ("object", at, object(&document.objects[at]))
        } else if let Some(at) = document.places.iter().position(|place| place.id == id) {
            (
                "place",
                at,
                written(serde_json::to_value(&document.places[at])),
            )
        } else {
            // An ID the room lacks reads `null` under each key, so a script
            // asserts an entry is gone (`/kind == null`); `nearest` is the
            // ID a misspelt one may have meant, which a failed assert on a
            // deeper path then shows.
            let mut ids: Vec<&str> = (document.shapes.iter().map(|shape| shape.id.as_str()))
                .chain(document.objects.iter().map(|entry| entry.id.as_str()))
                .chain(document.places.iter().map(|place| place.id.as_str()))
                .collect();
            ids.sort_unstable();
            let nearest = crate::assets::data::nearest(&id, ids.into_iter());
            return Ok(json!({ "kind": null, "index": null, "entry": null, "nearest": nearest }));
        };
        let (kind, index, entry) = found;
        return Ok(json!({ "kind": kind, "index": index, "entry": entry }));
    }
    let (undo, redo) = world
        .get_resource::<RoomJournal>()
        .map_or((0, 0), |journal| {
            (journal.undo_len(&room), journal.redo_len(&room))
        });
    let layers: Vec<Value> = document
        .layers
        .iter()
        .map(|layer| {
            json!({
                "name": layer.name,
                "kind": written(serde_json::to_value(layer.kind)),
                "cells": layer.cells.len(),
            })
        })
        .collect();
    let mut value = json!({
        "room": room,
        "live": origin.is_some(),
        "origin": origin.map(|origin| [origin.x, origin.y]),
        "cell": document.cell,
        "size": document.size,
        "orientation": document.orientation,
        "tileset": document.tileset,
        "layers": layers,
        "shapes": written(serde_json::to_value(&document.shapes)),
        "objects": document.objects.iter().map(object).collect::<Vec<_>>(),
        "places": written(serde_json::to_value(&document.places)),
        "undo": undo,
        "redo": redo,
    });
    // A storeyed room's floors (redo 8.13); a room without keeps its keys.
    if let Some(floors) = rooms
        .compiled(&room)
        .and_then(|compiled| compiled.floors.as_deref())
    {
        value["floors"] = floors_value(floors);
    }
    Ok(value)
}

fn probe_camera(world: &World, args: &Value) -> Result<Value, String> {
    #[derive(Deserialize, Default)]
    #[serde(deny_unknown_fields)]
    struct Args {
        #[serde(default)]
        drawn: bool,
    }
    let Args { drawn } = if args.is_null() {
        Args::default()
    } else {
        hook_args(args)?
    };
    let game = world
        .get_resource::<CameraState>()
        .copied()
        .ok_or("the World has no CameraState")?;
    let camera = if drawn {
        world
            .get_resource::<ScriptRun>()
            .and_then(|run| run.drawn_camera)
            .unwrap_or(game)
    } else {
        game
    };
    Ok(json!({
        "position": [camera.position.x, camera.position.y],
        "zoom": camera.zoom,
        "rotation": camera.rotation,
    }))
}

/// The `view` probe (redo 8.12): the World's [`Orientation`] and, for a
/// ground point `at`, its view point and its screen point through the
/// game's camera, as a `cursor` step's world form lands.
fn probe_view(world: &World, args: &Value) -> Result<Value, String> {
    #[derive(Deserialize, Default)]
    #[serde(deny_unknown_fields)]
    struct Args {
        #[serde(default)]
        at: Option<[f32; 2]>,
    }
    let Args { at } = if args.is_null() {
        Args::default()
    } else {
        hook_args(args)?
    };
    let orientation = Orientation::of(world);
    let mut value = json!({ "orientation": orientation });
    if let Some(at) = at {
        let camera = world
            .get_resource::<CameraState>()
            .copied()
            .ok_or("the World has no CameraState")?;
        let ground = glam::Vec2::from(at);
        let view = orientation.to_view(ground);
        let screen = orientation.screen_at(&camera, ground);
        value["view"] = json!([view.x, view.y]);
        value["screen"] = json!([screen.x, screen.y]);
    }
    Ok(value)
}

/// A [`Floors`] table as the `floors` and `room` probes give it (redo
/// 8.13): its `base` layers, each level's floor and copies, lowest first,
/// its `storey` and what hides `above` the focus.
fn floors_value(floors: &Floors) -> Value {
    let levels: Vec<Value> = floors
        .levels()
        .map(|floor| json!({ "floor": floor, "layers": floors.copies(floor).unwrap_or_default() }))
        .collect();
    json!({
        "base": floors.base(),
        "levels": levels,
        "storey": floors.storey(),
        "above": floors.above(),
    })
}

/// The `floors` probe (redo 8.13): the World's [`Floors`] table as
/// [`floors_value`] gives it and `focus`, the floor the view shows
/// ([`view_floor`] at the centre of the game camera's view at the
/// `WindowSize`, 1280 x 720 without one, as the kit's cursor reads it),
/// null with no visible focus; `{"levels": []}` without a table. With
/// `of`, a World name, that entity's `floor` and whether it is `climbing`.
fn probe_floors(world: &World, args: &Value) -> Result<Value, String> {
    #[derive(Deserialize, Default)]
    #[serde(deny_unknown_fields)]
    struct Args {
        #[serde(default)]
        of: Option<String>,
    }
    let Args { of } = if args.is_null() {
        Args::default()
    } else {
        hook_args(args)?
    };
    let mut value = match world.get_resource::<Floors>() {
        Some(floors) => {
            let mut value = floors_value(floors);
            let camera = world
                .get_resource::<CameraState>()
                .copied()
                .unwrap_or_default();
            let (width, height) = world
                .get_resource::<WindowSize>()
                .map_or((1280.0, 720.0), |size| {
                    (size.width as f32, size.height as f32)
                });
            let (min, max) = camera.visible_world_aabb(width, height);
            value["focus"] = json!(view_floor(world, (min + max) * 0.5).map(|(floor, _)| floor));
            value
        }
        None => json!({ "levels": [] }),
    };
    if let Some(name) = of {
        let entity = world
            .get_resource::<SaveState>()
            .and_then(|state| state.named_entity(SaveId::authored(&name)))
            .filter(|&entity| world.is_alive(entity))
            .ok_or_else(|| format!("no live entity named `{name}`"))?;
        value["floor"] = json!(floor_of(world, entity));
        value["climbing"] = json!(world.has::<Climb>(entity));
    }
    Ok(value)
}

impl World {
    /// [`ScriptHooks::add_action`] on this World's hooks, which it inserts
    /// first when the World has none, so a plugin built on a bare World
    /// registers.
    ///
    /// `run` takes the step's `args`, `null` when it gives none, as
    /// `serde_json`'s `Value`, re-exported as `tungsten::core::save::Value`,
    /// so a game needs no JSON crate of its own.
    ///
    /// # Panics
    ///
    /// As [`ScriptHooks::add_action`].
    #[track_caller]
    pub fn add_script_action(
        &mut self,
        name: &str,
        doc: &'static str,
        run: impl Fn(&mut World, &Value) -> Result<(), String> + 'static,
    ) {
        hooks_mut(self).add_action(name, doc, run);
    }

    /// [`ScriptHooks::add_action_typed`] on this World's hooks, which it
    /// inserts first when the World has none (S-176): `run` takes the step's
    /// `args` as `A`, `A::default()` when it gives none, so a game parses no
    /// JSON by hand.
    ///
    /// # Panics
    ///
    /// As [`ScriptHooks::add_action`].
    #[track_caller]
    pub fn add_script_action_typed<A: DeserializeOwned + Default + 'static>(
        &mut self,
        name: &str,
        doc: &'static str,
        run: impl Fn(&mut World, A) -> Result<(), String> + 'static,
    ) {
        hooks_mut(self).add_action_typed(name, doc, run);
    }

    /// [`ScriptHooks::add_probe`] on this World's hooks, which it inserts
    /// first when the World has none.
    ///
    /// `run` takes the step's `args`, `null` when it gives none, and returns
    /// the value it reads, both `serde_json`'s `Value`, re-exported as
    /// `tungsten::core::save::Value`, so a game needs no JSON crate of its
    /// own: `Value::from`, `.into()` or `collect()` over `(name, value)`
    /// pairs builds one.
    ///
    /// # Panics
    ///
    /// As [`ScriptHooks::add_probe`].
    #[track_caller]
    pub fn add_script_probe(
        &mut self,
        name: &str,
        doc: &'static str,
        run: impl Fn(&World, &Value) -> Result<Value, String> + 'static,
    ) {
        hooks_mut(self).add_probe(name, doc, run);
    }
}

fn hooks_mut(world: &mut World) -> &mut ScriptHooks {
    if !world.has_resource::<ScriptHooks>() {
        world.insert_resource(ScriptHooks::new());
    }
    world.resource_mut::<ScriptHooks>()
}

/// The JSON Schema (draft 2020-12) of a script: its header, its steps and
/// every verb's value, each with a `description` and an example, so a
/// script is written from the schema alone. A step holds exactly one verb.
#[must_use]
pub fn json_schema() -> Value {
    let name = |text: &str| {
        described(
            json!({ "type": "string", "pattern": "^[a-z][a-z0-9_]*$" }),
            text,
        )
    };
    let text = |about: &str| described(json!({ "type": "string", "minLength": 1 }), about);
    let numbers = |count: usize, about: &str| {
        described(
            json!({ "type": "array", "items": { "type": "number" }, "minItems": count, "maxItems": count }),
            about,
        )
    };
    let flag = |about: &str| described(json!({ "type": "boolean" }), about);
    let whole =
        |least: u32, about: &str| described(json!({ "type": "integer", "minimum": least }), about);

    let mut cursor = described(
        json!({ "oneOf": [
            { "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 2 },
            closed(
                &[
                    ("world", numbers(2, "A point of the game's world, through its camera; a ground point under the isometric view.")),
                    ("floor", described(json!({ "type": "integer", "minimum": -128, "maximum": 127 }), "The point's floor, whose lift it rises by under a `Floors` table (redo 8.13); 0 when absent.")),
                ],
                &["world"],
            ),
        ] }),
        "Moves the cursor: `[x, y]` in window pixels, or `{\"world\": [x, y]}` through the game's camera, with an optional `floor`.",
    );
    cursor["examples"] =
        json!([[640, 360], { "world": [88, 312] }, { "world": [88, 312], "floor": 1 }]);
    let spawn = closed(
        &[
            ("prefab", text("The manifest's prefab ID.")),
            ("at", numbers(2, "Where, in world pixels.")),
        ],
        &["prefab", "at"],
    );
    let stage = closed(
        &[(
            "ambient",
            numbers(3, "The stage's ambient light, linear `[r, g, b]`."),
        )],
        &[],
    );
    let mut level = closed(
        &[
            (
                "room",
                name("The room, a `rooms` ID, live when the step runs."),
            ),
            (
                "apply",
                described(
                    json!({ "type": "array", "minItems": 1, "items": { "type": "object" } }),
                    "A batch of room commands, as `tungsten level apply` takes (`tungsten schema batch`): applied whole or not at all, the live room patched and the batch journaled.",
                ),
            ),
            (
                "undo",
                described(json!({ "const": true }), "Undoes the room's newest batch."),
            ),
            (
                "redo",
                described(
                    json!({ "const": true }),
                    "Applies the room's newest undone batch again.",
                ),
            ),
        ],
        &["room"],
    );
    level["oneOf"] = json!([
        { "required": ["apply"] },
        { "required": ["undo"] },
        { "required": ["redo"] },
    ]);
    let generate = closed(
        &[
            ("generator", name("A registered room generator's ID.")),
            ("seed", whole(0, "The seed.")),
            (
                "prefix",
                name("The prefix of its rooms' IDs; the generator's ID when absent."),
            ),
        ],
        &["generator", "seed"],
    );
    let sheet = closed(
        &[
            (
                "items",
                described(
                    json!({ "type": "array", "minItems": 1, "items": { "type": "string" } }),
                    "What to lay out, in order: `prefab:<id>` or a bare prefab ID, `sprite:<id>`, `animation:<id>`, `particles:<id>`.",
                ),
            ),
            (
                "columns",
                whole(1, "Columns in the grid; a near-square grid when absent."),
            ),
            (
                "cell",
                numbers(
                    2,
                    "A cell's size in world pixels; from the items' sprites when absent.",
                ),
            ),
            (
                "labels",
                flag("Whether each cell carries its item's name; true when absent."),
            ),
        ],
        &["items"],
    );
    let camera = described(
        json!({ "oneOf": [
            { "type": "null" },
            closed(&[
                ("center", numbers(2, "The view's centre in world pixels.")),
                ("zoom", described(json!({ "type": "number", "exclusiveMinimum": 0 }), "Screen pixels per world pixel.")),
            ], &["center", "zoom"]),
            closed(&[
                ("center", numbers(2, "The view's centre in world pixels.")),
                ("view_height", described(json!({ "type": "number", "exclusiveMinimum": 0 }), "World pixels from the view's top to its bottom.")),
            ], &["center", "view_height"]),
            closed(&[("fit", described(json!({ "const": "staged" }), "Fits what the stage holds."))], &["fit"]),
        ] }),
        "Draws with another camera from this frame: a centre with a `zoom` or a `view_height`, or `{\"fit\": \"staged\"}`; null gives the game's camera back. Under the isometric view a centre is a ground point, and a fit covers the view rect of what the stage holds.",
    );
    let overlay = closed(
        &[
            (
                "physics",
                flag("The physics overlay: what collides, outlined."),
            ),
            ("kit", flag("The kit's debug overlay.")),
            (
                "view",
                flag(
                    "The view overlay: under the isometric view, a cross at each drawn sprite's ground point and each standing tile's foot, labelled with the z it sorts at.",
                ),
            ),
        ],
        &[],
    );
    let assert = closed(
        &[
            ("probe", name("The probe to read.")),
            ("args", described(json!({}), "The probe's arguments.")),
            (
                "path",
                text(
                    "A JSON pointer into the probe's value, as `/objects/0/at`; the whole value when absent.",
                ),
            ),
            (
                "op",
                described(
                    json!({ "enum": ["==", "!=", "<", "<=", ">", ">=", "~="] }),
                    "How the value compares: `==` and `!=` any JSON values, the orderings two numbers or two strings, `~=` two numbers or two arrays of numbers within `tolerance`.",
                ),
            ),
            ("value", described(json!({}), "What it compares against.")),
            (
                "tolerance",
                described(
                    json!({ "type": "number", "minimum": 0 }),
                    "`~=`'s tolerance; 1e-6 when absent.",
                ),
            ),
        ],
        &["probe", "op", "value"],
    );

    // Each verb: its key, its value's schema and an example of the value.
    let verbs: Vec<(&str, Value, Value)> = vec![
        (
            "press",
            name("Presses an action's first binding and holds it until a `release`."),
            json!("jump"),
        ),
        (
            "release",
            name("Releases an action's first binding."),
            json!("jump"),
        ),
        ("cursor", cursor, json!({ "world": [88, 312] })),
        (
            "action",
            name(
                "Calls an action the game or the engine registered, with the step's `args`; `tungsten describe` lists them.",
            ),
            json!("start_run"),
        ),
        (
            "spawn",
            described(spawn, "Spawns a prefab at a point."),
            json!({ "prefab": "goblin", "at": [64, 128] }),
        ),
        (
            "scene",
            text("Spawns a scene file, its path relative to the game's folder."),
            json!("assets/scenes/arena.json"),
        ),
        (
            "screen",
            text("Opens a screen: a `ui_screens` ID, or a screen the game registered by name."),
            json!("pause"),
        ),
        (
            "stage",
            described(
                stage,
                "Clears the game's states for an empty stage, held from this frame: `{}`. The steps that spawn (`spawn`, `scene`, `room`, `generate`, `sheet`) then spawn on it.",
            ),
            json!({}),
        ),
        (
            "room",
            name("Spawns a room by its `rooms` ID, its top-left at the world's origin."),
            json!("cave"),
        ),
        (
            "level",
            described(
                level,
                "Edits a live room, as `tungsten level apply` edits its file: one of `apply`, `undo` and `redo`. No file is written.",
            ),
            json!({ "room": "cave", "apply": [{ "move": { "id": "crate_1", "by": [1, 0] } }] }),
        ),
        (
            "generate",
            described(
                generate,
                "Generates rooms from a seed and spawns each at its origin.",
            ),
            json!({ "generator": "chain", "seed": 7 }),
        ),
        (
            "sheet",
            described(sheet, "Lays items out in a captioned grid on the stage."),
            json!({ "items": ["goblin", "sprite:icon_fire"] }),
        ),
        ("camera", camera, json!({ "center": [320, 192], "zoom": 2 })),
        (
            "overlay",
            described(
                overlay,
                "Turns debug overlays on or off; one left out stays as it is.",
            ),
            json!({ "physics": true }),
        ),
        ("ui", flag("Whether the UI draws."), json!(false)),
        (
            "capture",
            text(
                "Captures the frame to a `.png` path, a relative one from the game's folder; with `until`, to a folder of `NNNN.png` frames named by frame.",
            ),
            json!("shots/room.png"),
        ),
        (
            "probe",
            name(
                "Reads a probe into the report, with the step's `args` and `path`; `tungsten describe` lists the probes.",
            ),
            json!("entities"),
        ),
        (
            "assert",
            described(
                assert,
                "Checks a probe's value; a failed one fails the run.",
            ),
            json!({ "probe": "room", "args": { "room": "cave" }, "path": "/objects/0/at", "op": "==", "value": [5, 19] }),
        ),
        (
            "exit",
            described(closed(&[], &[]), "Ends the run after this frame: `{}`."),
            json!({}),
        ),
    ];
    let mut properties = vec![
        ("frame", whole(1, "The frame it runs on, counting from 1.")),
        (
            "until",
            whole(
                1,
                "With it, the step repeats through this frame; not for `stage`, `sheet`, `room`, `level`, `generate` or `exit`.",
            ),
        ),
        (
            "every",
            whole(
                1,
                "A repeat's stride in frames; 1 when absent. Needs `until`.",
            ),
        ),
        (
            "args",
            described(json!({}), "The arguments of an `action` or a `probe`."),
        ),
        ("path", text("With `probe`: a JSON pointer into its value.")),
    ];
    let mut one_of = Vec::new();
    for (verb, mut schema, example) in verbs {
        if schema.get("examples").is_none() {
            schema["examples"] = json!([example]);
        }
        one_of.push(json!({ "required": [verb] }));
        properties.push((verb, schema));
    }
    let mut step = closed(&properties, &["frame"]);
    step["oneOf"] = Value::Array(one_of);
    step["description"] = json!("One step: a frame and exactly one verb.");
    let mut schema = closed(
        &[
            (
                "version",
                described(json!({ "const": SCRIPT_VERSION }), "The format's version."),
            ),
            ("frames", whole(1, "The last frame; the run ends after it.")),
            (
                "resolution",
                described(
                    json!({ "type": "array", "items": { "type": "integer", "minimum": 1 }, "minItems": 2, "maxItems": 2 }),
                    "The window's and the captures' size, `[width, height]` in pixels; the game's own when absent.",
                ),
            ),
            (
                "steps",
                described(
                    json!({ "type": "array", "items": { "$ref": "#/$defs/step" } }),
                    "The steps, each run on its frame; steps of one frame run in file order.",
                ),
            ),
        ],
        &["version", "frames"],
    );
    schema["$schema"] = json!("https://json-schema.org/draft/2020-12/schema");
    schema["title"] = json!("Tungsten script");
    schema["description"] = json!(
        "A script for `tungsten run --script`: what the run does on which frame, and its last frame. dt is pinned at 60 Hz and the keyboard and mouse are ignored, so a run repeats."
    );
    schema["$defs"] = json!({ "step": step });
    schema
}

#[cfg(test)]
#[path = "tests/script.rs"]
mod tests;
