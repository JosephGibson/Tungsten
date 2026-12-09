//! Cutscenes as data (8.1's third plan, P8-4): a `cutscenes` entry's steps
//! run in order on the game clock, each a camera move, a puppet's move, a
//! talk, a bark, a fade, music, a light's change, a clock skip, a wait or a
//! cue list; a skip applies what is left at once. One runs at a time, and
//! none is saved.

use std::sync::Arc;

use glam::Vec2;
use serde::de::{self, Deserializer};
use serde::ser::{self, Serializer};
use serde::{Deserialize, Serialize};
use tungsten_core::assets::room::{PlaceShape, RoomRegistry};
use tungsten_core::camera::{
    self as rigs, CameraController, CameraRig, FixedRig, FollowRig, RigBlend, RigKind,
};
use tungsten_core::physics::{BodyKind, Position, RigidBody, teleport};
use tungsten_core::post::ScreenFade;
use tungsten_core::save::{self, SaveState};
use tungsten_core::{
    AudioCommands, DataRef, DataRegistry, Easing, Entity, EventQueue, Light, MissingAsset, Plugin,
    Schedule, SoundRegistry, Tag, TilemapInstance, Time, Transform, Voice, World, audio, system,
};

use crate::foundation::describe::{
    Bound, ComponentDescription, EASING_NAMES, FieldDescription, FieldType, describe_kind,
    describe_shape,
};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::order_of;
use crate::foundation::spans::MS_PER_HOUR;
use crate::foundation::trace::{TraceKind, trace};
use crate::intent::action_input::ACTION_INPUT;
use crate::motion::drive::centre_of;
use crate::motion::follow::Follow;
use crate::motion::knockback::Knockback;
use crate::motion::linear::LinearMotion;
use crate::motion::orbit::Orbit;
use crate::motion::oscillator::Oscillator;
use crate::motion::path::PathFollower;
use crate::motion::platformer::PlatformerController;
use crate::motion::steering::Steering;
use crate::motion::top_down::TopDownMover;
use crate::present::camera::CameraRigId;
use crate::react::cues::{CUES, CueAction, changes_state, check_cutscene_list, run_list};
use crate::sim::clock::SimClock;
use crate::story::dialogue::Conversation;
use crate::story::quests::QUEST_TICK;
use crate::story::runner::{Dialogue, start_talk, talking};
use crate::story::say::{SayDef, bark};
use crate::story::travel::{TravelRequest, destination};

/// The data kind of cutscenes.
pub(crate) const CUTSCENES: &str = "cutscenes";
/// [`CutscenePlugin`]'s system in the react phase, after the cues and
/// before the quests: it runs the cutscene's steps on the game clock.
pub const CUTSCENE_TICK: &str = "cutscene_tick";
/// [`CutscenePlugin`]'s system in the intent phase, before the input: it
/// writes each running move's point at the step's end time.
pub const CUTSCENE_MOVE: &str = "cutscene_move";
/// The priority of a cutscene's own camera rigs, above every rig a game's
/// data gives.
pub const CUTSCENE_PRIORITY: i32 = i32::MAX;

/// The most steps a cutscene holds.
const MAX_STEPS: usize = 256;
/// The restore hook's name.
const RESTORE_HOOK: &str = "kit.cutscene";
/// The probe's name.
const PROBE: &str = "cutscene";
/// The script action's name.
const SKIP_ACTION: &str = "cutscene_skip";
/// Game seconds a time may be passed by and still count as reached,
/// against the steps' rounding.
const SLACK: f64 = 1e-4;
/// The event name a cutscene's skipped steps trace under.
const EVENT: &str = "cutscene";

/// Why a step did not run, for the trace.
const NO_ACTOR: &str = "no live entity answers its `who`";
const NOT_A_PUPPET: &str =
    "the actor is no puppet: a kit mover drives it, or its body is static or dynamic";
const NO_RIG: &str = "no camera rig holds the ID";
const NO_PLACE: &str = "the place's room is not loaded, or has no such place";
const TALKING: &str = "a conversation runs";
const NO_CONVERSATION: &str = "no `dialogue` entry holds the ID";
const NO_LIGHT: &str = "the actor has no light";
const NO_CLOCK: &str = "the World has no started sim clock, or the hour is past its day";
const NO_SOUND: &str = "the World has no sound or audio for it";

/// A `talk` step's form, as the census writes it.
pub(crate) const TALK_FORM: &str = r#"{ "dialogue": dialogue ID or entry, "speaker": who (self), "listener": who (other), "wait": bool (true) }"#;
/// A `say` step's form.
pub(crate) const SAY_FORM: &str =
    "a `say_action` form, `who` (self) naming its speaker in place of `target`";
/// A `clock` step's form.
pub(crate) const CLOCK_FORM: &str =
    r#"{ "to": an hour of the day } or { "by": hours }, each at least 0"#;
/// A `wait` step's form.
pub(crate) const WAIT_FORM: &str = r#"game seconds, at least 0, or "all""#;
/// An actor's form.
const WHO_FORM: &str = r#""self", "other", or { "tag": name }: the first live entity whose prefab `tag` it is, by save order, then entity index"#;
/// A point's form.
const POINT_FORM: &str = r#"[x, y], or "<room>.<place>" while its room is loaded"#;

/// Who a step acts on: the cutscene's subject or other, or the first live
/// entity whose `Tag` names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Who {
    Subject,
    Other,
    Tag(String),
}

/// An actor as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum WhoForm {
    Name(String),
    Tag(TagForm),
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TagForm {
    tag: String,
}

impl Serialize for Who {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Who::Subject => "self".serialize(serializer),
            Who::Other => "other".serialize(serializer),
            Who::Tag(tag) => TagForm { tag: tag.clone() }.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Who {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let form = WhoForm::deserialize(deserializer)
            .map_err(|_| de::Error::custom(r#"an actor is "self", "other" or { "tag": name }"#))?;
        match form {
            WhoForm::Name(name) if name == "self" => Ok(Who::Subject),
            WhoForm::Name(name) if name == "other" => Ok(Who::Other),
            WhoForm::Name(name) => Err(de::Error::custom(format!(
                r#"`{name}` is not "self", "other" or {{ "tag": name }}"#
            ))),
            WhoForm::Tag(TagForm { tag }) if tag.is_empty() => {
                Err(de::Error::custom("tag: an empty name"))
            }
            WhoForm::Tag(TagForm { tag }) => Ok(Who::Tag(tag)),
        }
    }
}

fn subject() -> Who {
    Who::Subject
}

fn other() -> Who {
    Who::Other
}

/// A point: a world point, or a room's place.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Point {
    At(Vec2),
    Place(String),
}

/// A point as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum PointForm {
    At([f32; 2]),
    Place(String),
}

impl Serialize for Point {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Point::At(at) => PointForm::At(at.to_array()).serialize(serializer),
            Point::Place(place) => PointForm::Place(place.clone()).serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Point {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let form = PointForm::deserialize(deserializer)
            .map_err(|_| de::Error::custom(r#"a point is [x, y] or "<room>.<place>""#))?;
        match form {
            PointForm::At(at) if at.iter().all(|v| v.is_finite()) => Ok(Point::At(Vec2::from(at))),
            PointForm::At(at) => Err(de::Error::custom(format!("{at:?} is not finite"))),
            PointForm::Place(place) if destination(&place).is_some() => Ok(Point::Place(place)),
            PointForm::Place(place) => Err(de::Error::custom(format!(
                "`{place}` is not `<room>.<place>`, each `[a-z][a-z0-9_]*`"
            ))),
        }
    }
}

fn sine_in_out() -> Easing {
    Easing::SineInOut
}

fn yes() -> bool {
    true
}

fn black() -> [f32; 4] {
    [0.0, 0.0, 0.0, 1.0]
}

/// A `camera` step: a pan of the cutscene's scripted rig to `at`, its
/// follow rig raised on `follow`, or prefab rigs raised by `rig`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CameraStep {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    at: Option<Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    follow: Option<Who>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rig: Option<String>,
    #[serde(default)]
    time: f32,
    #[serde(default = "sine_in_out")]
    ease: Easing,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    view_height: Option<f32>,
    #[serde(default)]
    blend: f32,
}

/// A `move` step: a puppet moved to `to` or by `by` over `time`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MoveStep {
    who: Who,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    to: Option<Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    by: Option<[f32; 2]>,
    #[serde(default)]
    time: f32,
    #[serde(default = "sine_in_out")]
    ease: Easing,
}

/// A `talk` step: a conversation, waited for unless `wait` is false.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TalkStep {
    dialogue: DataRef<Conversation>,
    #[serde(default = "subject")]
    speaker: Who,
    #[serde(default = "other")]
    listener: Who,
    #[serde(default = "yes")]
    wait: bool,
}

/// A `say` step: a bark over `who`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SayStep {
    say: SayDef,
    who: Who,
}

impl Serialize for SayStep {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut value = serde_json::to_value(&self.say).map_err(ser::Error::custom)?;
        if self.who != Who::Subject
            && let serde_json::Value::String(text) = &value
        {
            value = serde_json::json!({ "text": text });
        }
        if let Some(object) = value.as_object_mut() {
            object.remove("target");
            if self.who != Who::Subject {
                let who = serde_json::to_value(&self.who).map_err(ser::Error::custom)?;
                object.insert("who".to_owned(), who);
            }
        }
        value.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for SayStep {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut value = serde_json::Value::deserialize(deserializer)?;
        let who = match value.as_object_mut() {
            Some(object) => {
                if object.contains_key("target") {
                    return Err(de::Error::custom(
                        "target: a step's bark names its speaker by `who`",
                    ));
                }
                match object.remove("who") {
                    Some(who) => Who::deserialize(who).map_err(de::Error::custom)?,
                    None => Who::Subject,
                }
            }
            None => Who::Subject,
        };
        let say = SayDef::deserialize(value).map_err(de::Error::custom)?;
        Ok(Self { say, who })
    }
}

/// A `fade` step: the screen fade's progress to `to` over `time`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FadeStep {
    to: f32,
    #[serde(default)]
    time: f32,
    #[serde(default = "black")]
    color: [f32; 4],
    #[serde(default = "yes")]
    wait: bool,
}

/// A `music` step: a sound played, or the last stopped.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MusicStep {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    play: Option<String>,
    #[serde(default)]
    stop: bool,
    #[serde(default)]
    fade: f32,
}

/// A `light` step: an actor's light eased to `intensity` over `time`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LightStep {
    who: Who,
    intensity: f32,
    #[serde(default)]
    time: f32,
    #[serde(default = "sine_in_out")]
    ease: Easing,
}

/// A `clock` step: the sim clock skipped to an hour's next occurrence, or
/// by hours.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ClockStep {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    to: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    by: Option<f32>,
}

/// A `wait` step: game seconds, or every running change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum WaitStep {
    Seconds(f32),
    All,
}

impl Serialize for WaitStep {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            WaitStep::Seconds(seconds) => seconds.serialize(serializer),
            WaitStep::All => "all".serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for WaitStep {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match serde_json::Value::deserialize(deserializer)? {
            serde_json::Value::String(text) if text == "all" => Ok(WaitStep::All),
            serde_json::Value::Number(number) => {
                let seconds = number.as_f64().unwrap_or(f64::NAN) as f32;
                Ok(WaitStep::Seconds(seconds))
            }
            other => Err(de::Error::custom(format!(
                r#"{other} is neither game seconds nor "all""#
            ))),
        }
    }
}

/// One step, as data writes it: an object of exactly one field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Step {
    Camera(CameraStep),
    Move(MoveStep),
    Talk(TalkStep),
    Say(SayStep),
    Fade(FadeStep),
    Music(MusicStep),
    Light(LightStep),
    Clock(ClockStep),
    Wait(WaitStep),
    Cue(Vec<CueAction>),
}

impl Step {
    /// Its field's name.
    fn name(&self) -> &'static str {
        match self {
            Step::Camera(_) => "camera",
            Step::Move(_) => "move",
            Step::Talk(_) => "talk",
            Step::Say(_) => "say",
            Step::Fade(_) => "fade",
            Step::Music(_) => "music",
            Step::Light(_) => "light",
            Step::Clock(_) => "clock",
            Step::Wait(_) => "wait",
            Step::Cue(_) => "cue",
        }
    }
}

/// A step's check failing: the field it names, if one, and why.
struct Bad(Option<&'static str>, String);

impl Bad {
    fn at(self, prefix: &str) -> String {
        match self.0 {
            Some(field) => format!("{prefix}.{field}: {}", self.1),
            None => format!("{prefix}: {}", self.1),
        }
    }
}

/// `value` at least 0 and finite, else the error at `field`.
fn at_least_zero(field: &'static str, value: f32) -> Result<(), Bad> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(Bad(
            Some(field),
            format!("{value} is negative or not finite"),
        ))
    }
}

fn check_camera(step: &CameraStep) -> Result<(), Bad> {
    let named = [step.at.is_some(), step.follow.is_some(), step.rig.is_some()];
    if named.iter().filter(|&&set| set).count() != 1 {
        return Err(Bad(None, "exactly one of `at`, `follow` and `rig`".into()));
    }
    at_least_zero("time", step.time)?;
    at_least_zero("blend", step.blend)?;
    if let Some(height) = step.view_height
        && !(height.is_finite() && height > 0.0)
    {
        return Err(Bad(
            Some("view_height"),
            format!("{height} is not above 0 and finite"),
        ));
    }
    if step.at.is_none() && (step.time > 0.0 || step.ease != Easing::SineInOut) {
        return Err(Bad(Some("time"), "`time` and `ease` pan an `at`".into()));
    }
    if step.rig.is_some() && step.view_height.is_some() {
        return Err(Bad(
            Some("view_height"),
            "a prefab rig keeps its own view height".into(),
        ));
    }
    if let Some(id) = &step.rig
        && !crate::foundation::tags::valid_tag(id)
    {
        return Err(Bad(
            Some("rig"),
            format!("`{id}` is not a camera rig's ID (`[a-z][a-z0-9_]*` segments joined by dots)"),
        ));
    }
    Ok(())
}

fn check_move(step: &MoveStep) -> Result<(), Bad> {
    if step.to.is_some() == step.by.is_some() {
        return Err(Bad(None, "exactly one of `to` and `by`".into()));
    }
    if let Some(by) = step.by
        && !by.iter().all(|v| v.is_finite())
    {
        return Err(Bad(Some("by"), format!("{by:?} is not finite")));
    }
    at_least_zero("time", step.time)
}

fn check_fade(step: &FadeStep) -> Result<(), Bad> {
    if !(0.0..=1.0).contains(&step.to) {
        return Err(Bad(Some("to"), format!("{} is outside [0, 1]", step.to)));
    }
    at_least_zero("time", step.time)?;
    if step
        .color
        .iter()
        .any(|channel| !(0.0..=1.0).contains(channel))
    {
        return Err(Bad(
            Some("color"),
            format!("{:?} has a channel outside 0 to 1", step.color),
        ));
    }
    Ok(())
}

fn check_music(step: &MusicStep) -> Result<(), Bad> {
    if step.play.is_some() == step.stop {
        return Err(Bad(None, "exactly one of `play` and `stop: true`".into()));
    }
    at_least_zero("fade", step.fade)
}

fn check_light(step: &LightStep) -> Result<(), Bad> {
    at_least_zero("intensity", step.intensity)?;
    at_least_zero("time", step.time)
}

fn check_clock(step: &ClockStep) -> Result<(), Bad> {
    match (step.to, step.by) {
        (Some(hour), None) => at_least_zero("to", hour),
        (None, Some(hours)) => at_least_zero("by", hours),
        _ => Err(Bad(None, "exactly one of `to` and `by`".into())),
    }
}

fn check_wait(step: WaitStep) -> Result<(), Bad> {
    match step {
        WaitStep::Seconds(seconds) => {
            at_least_zero("seconds", seconds).map_err(|bad| Bad(None, bad.1))
        }
        WaitStep::All => Ok(()),
    }
}

/// A step's own checks, its errors naming the field after the step's.
fn check_step(step: &Step) -> Result<(), Bad> {
    match step {
        Step::Camera(camera) => check_camera(camera),
        Step::Move(motion) => check_move(motion),
        Step::Fade(fade) => check_fade(fade),
        Step::Music(music) => check_music(music),
        Step::Light(light) => check_light(light),
        Step::Clock(clock) => check_clock(clock),
        Step::Wait(wait) => check_wait(*wait),
        Step::Talk(_) | Step::Say(_) | Step::Cue(_) => Ok(()),
    }
}

/// A cutscene: 1 to 256 steps run in order on the game clock by
/// [`CUTSCENE_TICK`], `lock` (default true) holding the action input
/// neutral while it runs and `skip` (default true) letting
/// [`cutscene::skip`](crate::cutscene::skip) end it. A `cutscenes` entry,
/// checked to its field paths as conversations are: a step's own fields at
/// the parse (`steps.1.move: exactly one of `to` and `by``), the IDs it
/// names at the load.
///
/// # Examples
///
/// ```
/// use tungsten_kit::Cutscene;
///
/// let turn: Cutscene = serde_json::from_str(
///     r#"{ "steps": [{ "camera": { "at": [200, 64], "time": 1 } }, { "wait": "all" }] }"#,
/// )
/// .unwrap();
/// assert_eq!(turn.len(), 2);
/// let error = serde_json::from_str::<Cutscene>(
///     r#"{ "steps": [{ "wait": 1 }, { "fade": { "to": 2 } }] }"#,
/// )
/// .unwrap_err();
/// assert!(error.to_string().contains("steps.1.fade.to: 2 is outside [0, 1]"), "{error}");
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "CutsceneFields", into = "CutsceneFields")]
pub struct Cutscene {
    steps: Vec<Step>,
    lock: bool,
    skip: bool,
}

impl Cutscene {
    /// Its steps.
    #[must_use]
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Whether it has no steps, which a checked one never is.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Whether it holds the action input neutral while it runs.
    #[must_use]
    pub fn locks(&self) -> bool {
        self.lock
    }

    /// Whether a skip ends it.
    #[must_use]
    pub fn skippable(&self) -> bool {
        self.skip
    }
}

/// A cutscene as data writes it, its steps parsed one at a time so an
/// error names the step.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CutsceneFields {
    steps: Vec<serde_json::Value>,
    #[serde(default = "yes")]
    lock: bool,
    #[serde(default = "yes")]
    skip: bool,
}

impl TryFrom<CutsceneFields> for Cutscene {
    type Error = String;

    fn try_from(fields: CutsceneFields) -> Result<Self, String> {
        if fields.steps.is_empty() || fields.steps.len() > MAX_STEPS {
            return Err(format!(
                "steps: 1 to {MAX_STEPS} steps, not {}",
                fields.steps.len()
            ));
        }
        let mut steps = Vec::with_capacity(fields.steps.len());
        for (i, value) in fields.steps.into_iter().enumerate() {
            let prefix = match value.as_object() {
                Some(object) if object.len() == 1 => {
                    format!("steps.{i}.{}", object.keys().next().unwrap())
                }
                _ => format!("steps.{i}"),
            };
            let step: Step = serde_json::from_value(value).map_err(|e| format!("{prefix}: {e}"))?;
            check_step(&step).map_err(|bad| bad.at(&prefix))?;
            steps.push(step);
        }
        Ok(Self {
            steps,
            lock: fields.lock,
            skip: fields.skip,
        })
    }
}

impl From<Cutscene> for CutsceneFields {
    fn from(cutscene: Cutscene) -> Self {
        Self {
            steps: cutscene
                .steps
                .iter()
                .map(|step| serde_json::to_value(step).unwrap_or(serde_json::Value::Null))
                .collect(),
            lock: cutscene.lock,
            skip: cutscene.skip,
        }
    }
}

/// The `cutscenes` kind's check: each talk's conversation, each music
/// step's sound and each cue list as a story list with an other entity,
/// refusing `travel`.
fn check_cutscene(cutscene: &Cutscene, world: &World) -> Result<(), MissingAsset> {
    for (i, step) in cutscene.steps.iter().enumerate() {
        let at = format!("steps.{i}.{}", step.name());
        match step {
            Step::Talk(talk) => talk.dialogue.check(world, &format!("{at}.dialogue"))?,
            Step::Music(MusicStep { play: Some(id), .. }) => {
                if let Some(sounds) = world.get_resource::<SoundRegistry>()
                    && sounds.get_by_id(id).is_none()
                {
                    return Err(MissingAsset::new(
                        format!("{at}.play"),
                        "sound",
                        id.as_str(),
                    ));
                }
            }
            Step::Cue(actions) => check_cutscene_list(world, &at, actions)?,
            _ => {}
        }
    }
    Ok(())
}

/// The ID a `cutscene` action names is a `cutscenes` entry; a World
/// without data passes.
pub(crate) fn check_cutscene_ref(world: &World, field: &str, id: &str) -> Result<(), MissingAsset> {
    match world.get_resource::<DataRegistry>() {
        Some(data) if data.get::<Cutscene>(id).is_none() => {
            Err(MissingAsset::new(field, "cutscene", id))
        }
        _ => Ok(()),
    }
}

/// A cutscene ended: its last step and every change it started done, a
/// skip, or a restore.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CutsceneEnded {
    /// The `cutscenes` ID.
    pub id: String,
    /// Whether a skip ended it.
    pub skipped: bool,
}

/// Where the action input's lock stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Lock {
    /// No lock: the input writes from the actions.
    #[default]
    Off,
    /// A lock began: the next input step writes the neutral intent.
    Fresh,
    /// The neutral intent is written: the input writes nothing.
    Held,
}

/// What the action input does this step under the lock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LockStep {
    /// It writes from the actions.
    Free,
    /// It writes each holder's neutral intent, once.
    Neutral,
    /// It writes nothing.
    Held,
}

/// The action input's step under a cutscene's lock: the neutral intent at
/// the lock's first step, nothing after it, the actions once it ends.
pub(crate) fn lock_step(world: &mut World) -> LockStep {
    let Some(cutscenes) = world.get_resource_mut::<Cutscenes>() else {
        return LockStep::Free;
    };
    match cutscenes.lock {
        Lock::Off => LockStep::Free,
        Lock::Fresh => {
            cutscenes.lock = Lock::Held;
            LockStep::Neutral
        }
        Lock::Held => LockStep::Held,
    }
}

/// What a running change moves.
#[derive(Debug, Clone, Copy)]
enum Changing {
    /// A puppet from one point to another; whether its end is written.
    Move {
        who: Entity,
        from: Vec2,
        to: Vec2,
        landed: bool,
    },
    /// The scripted rig's point, and its view height when the pan sets one.
    Pan {
        rig: Entity,
        from: Vec2,
        to: Vec2,
        height: Option<(f32, f32)>,
    },
    /// A light's intensity.
    Light { who: Entity, from: f32, to: f32 },
    /// The screen fade's progress.
    Fade { from: f32, to: f32 },
}

/// A change a step started, running on until its end.
#[derive(Debug, Clone, Copy)]
struct Change {
    /// The cutscene time it began at.
    start: f64,
    time: f32,
    ease: Easing,
    what: Changing,
}

impl Change {
    /// The cutscene time it ends at.
    fn end(&self) -> f64 {
        self.start + f64::from(self.time)
    }

    /// Its share of the way at cutscene time `at`: 0 to its start, 1 from
    /// its end, each within the slack.
    fn share(&self, at: f64) -> f32 {
        if at + SLACK >= self.end() {
            1.0
        } else if at < self.start + SLACK {
            0.0
        } else {
            (((at - self.start) / f64::from(self.time)) as f32).clamp(0.0, 1.0)
        }
    }

    /// Its value between `from` and `to` at share `share`: `to` at 1.
    fn eased(&self, share: f32) -> f32 {
        if share >= 1.0 {
            1.0
        } else {
            self.ease.apply(share)
        }
    }
}

/// `from` moved toward `to` by `s`, `to` exactly at 1.
fn lerp(from: Vec2, to: Vec2, s: f32) -> Vec2 {
    if s >= 1.0 { to } else { from + (to - from) * s }
}

/// What the steps wait on.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Wait {
    /// A cutscene time.
    Until(f64),
    /// Every running change's end.
    All,
    /// The end of the talk a step started.
    Talk,
}

/// The cutscene running.
#[derive(Debug)]
struct Running {
    id: String,
    cutscene: Arc<Cutscene>,
    subject: Option<Entity>,
    other: Option<Entity>,
    /// The next step to apply.
    next: usize,
    /// Game seconds since it began.
    elapsed: f64,
    /// The cutscene time the next step applies at: the last wait's end.
    cursor: f64,
    /// Whether its first tick ran.
    ticked: bool,
    wait: Option<Wait>,
    changes: Vec<Change>,
    /// The latest end of any change that ran to it.
    ended: f64,
    /// Whether a step began a fade.
    faded: bool,
    /// The talk a step started: its speaker and listener.
    talk: Option<(Entity, Entity)>,
    /// The music a step started.
    music: Option<Voice>,
    /// Its own scripted and follow rigs, once a step spawned them.
    scripted: Option<Entity>,
    follow: Option<Entity>,
    /// The prefab rigs a step raised.
    raised: Vec<Entity>,
    /// Whether its first camera step noted the winner then.
    noted: bool,
    /// The rig that won before its first camera step: `None` for the base
    /// rig.
    before: Option<Entity>,
}

impl Running {
    /// Begins `change`.
    fn begin(&mut self, change: Change) {
        self.changes.push(change);
    }

    /// Where a `wait: "all"` ends: the latest end of the changes running
    /// and of those that ran to theirs. One a later step replaced counts
    /// for nothing.
    fn all_end(&self) -> f64 {
        self.changes
            .iter()
            .map(Change::end)
            .fold(self.ended.max(self.cursor), f64::max)
    }
}

/// The running cutscene, a World resource [`CutscenePlugin`] inserts: at
/// most one at a time, [`cutscene::play`](crate::cutscene::play) starting
/// it and its steps run by [`CUTSCENE_TICK`] on the game clock, so a pause
/// or a covering box holds it. Not saved: a capture writes the World as it
/// stands, a load starts none, and a restore ends a running one without its
/// steps.
#[derive(Debug, Default)]
pub struct Cutscenes {
    /// The running cutscene's ID, kept while its steps run.
    id: Option<String>,
    state: Option<Box<Running>>,
    lock: Lock,
}

impl Cutscenes {
    /// The running cutscene's ID.
    #[must_use]
    pub fn running(&self) -> Option<&str> {
        self.id.as_deref()
    }

    /// The index of the running cutscene's next step.
    #[must_use]
    pub fn step(&self) -> Option<usize> {
        self.state.as_ref().map(|state| state.next)
    }

    /// Game seconds since the running cutscene began.
    #[must_use]
    pub fn elapsed(&self) -> Option<f64> {
        self.state.as_ref().map(|state| state.elapsed)
    }
}

/// The running cutscene's ID.
#[must_use]
pub fn running(world: &World) -> Option<&str> {
    world.get_resource::<Cutscenes>()?.running()
}

/// Starts `cutscenes` entry `id` with `subject` and `other` as its `self`
/// and `other`: refused, returning `false`, while one runs, while a travel
/// waits, while a room change holds the clock's loading stop, or for an
/// unknown ID. Its first steps apply at the next [`CUTSCENE_TICK`], this
/// step's when a cue started it; a `lock: true` cutscene holds the action
/// input neutral from the next input step.
pub fn play(world: &mut World, id: &str, subject: Option<Entity>, other: Option<Entity>) -> bool {
    if running(world).is_some()
        || world
            .get_resource::<TravelRequest>()
            .is_some_and(|request| request.waiting().is_some())
        || world.get_resource::<Time>().is_some_and(Time::is_loading)
    {
        return false;
    }
    let Some(cutscene) = world
        .get_resource::<DataRegistry>()
        .and_then(|data| data.get::<Cutscene>(id))
        .cloned()
    else {
        log::warn!("cutscene: no `cutscenes` entry `{id}`");
        return false;
    };
    if !world.has_resource::<Cutscenes>() {
        world.insert_resource(Cutscenes::default());
    }
    let lock = cutscene.lock;
    let cutscenes = world.resource_mut::<Cutscenes>();
    cutscenes.id = Some(id.to_owned());
    cutscenes.lock = if lock { Lock::Fresh } else { Lock::Off };
    cutscenes.state = Some(Box::new(Running {
        id: id.to_owned(),
        cutscene: Arc::new(cutscene),
        subject,
        other,
        next: 0,
        elapsed: 0.0,
        cursor: 0.0,
        ticked: false,
        wait: None,
        changes: Vec::new(),
        ended: 0.0,
        faded: false,
        talk: None,
        music: None,
        scripted: None,
        follow: None,
        raised: Vec::new(),
        noted: false,
        before: None,
    }));
    true
}

/// Skips the running cutscene when its `skip` is true, returning whether
/// it did: its running moves, pans, light changes and fades at their ends,
/// a talk it started ended without its lists, then every step left at once
/// by its kind (moves at their points, fades and lights at their values,
/// music at its target, the clock skipped, a cue list's state actions run
/// and its presentation dropped; talks, barks, pans and waits dropped), its
/// rigs lowered and the camera cut to the winner's view.
pub fn skip(world: &mut World) -> bool {
    let skippable = world
        .get_resource::<Cutscenes>()
        .and_then(|cutscenes| cutscenes.state.as_ref())
        .is_some_and(|state| state.cutscene.skip);
    if !skippable {
        return false;
    }
    let mut running = world
        .resource_mut::<Cutscenes>()
        .state
        .take()
        .expect("checked above");
    let at = f64::INFINITY;
    move_all(world, &mut running, at);
    apply_changes(world, &mut running, at);
    running.changes.clear();
    end_talk(world, &running);
    let cutscene = Arc::clone(&running.cutscene);
    for step in &cutscene.steps[running.next..] {
        skip_step(world, &mut running, step);
    }
    running.next = cutscene.steps.len();
    end(world, running, true);
    true
}

/// Ends the talk the cutscene started, while it runs, without its lists.
fn end_talk(world: &mut World, running: &Running) {
    let Some((speaker, listener)) = running.talk else {
        return;
    };
    let current = world
        .get_resource::<Dialogue>()
        .and_then(Dialogue::current)
        .is_some_and(|talk| talk.speaker() == speaker && talk.listener() == listener);
    if current {
        Dialogue::end(world);
    }
}

/// One step a skip applies at once by its kind.
fn skip_step(world: &mut World, running: &mut Running, step: &Step) {
    match step {
        Step::Move(motion) => {
            if let Some((who, _, to)) = motion_of(world, running, motion) {
                teleport(world, who, to);
            }
        }
        Step::Fade(fade) => set_fade(world, fade.to, Some(fade.color)),
        Step::Music(music) => play_music(world, running, music, 0.0),
        Step::Light(light) => {
            if let Some(who) = actor(world, running, &light.who)
                && let Some(lit) = world.get_mut::<Light>(who)
            {
                lit.intensity = light.intensity;
            }
        }
        Step::Clock(clock) => skip_clock(world, running, *clock),
        Step::Cue(actions) => {
            let state: Vec<CueAction> = actions
                .iter()
                .filter(|action| changes_state(action))
                .cloned()
                .collect();
            run_cue(world, running, &state);
        }
        Step::Camera(_) | Step::Talk(_) | Step::Say(_) | Step::Wait(_) => {}
    }
}

/// Traces a skipped step.
fn skipped(world: &mut World, running: &Running, step: &'static str, why: &'static str) {
    let entity = running.subject.unwrap_or(Entity::PLACEHOLDER);
    trace(world, entity, || TraceKind::Skipped {
        event: EVENT,
        action: step,
        why,
    });
}

/// The live entity `who` names.
fn actor(world: &World, running: &Running, who: &Who) -> Option<Entity> {
    match who {
        Who::Subject => running.subject.filter(|&entity| world.is_alive(entity)),
        Who::Other => running.other.filter(|&entity| world.is_alive(entity)),
        Who::Tag(name) => {
            let order = order_of(world);
            world
                .query::<(Entity, &Tag)>()
                .filter(|(_, tag)| tag.name == *name)
                .map(|(entity, _)| entity)
                .min_by_key(|&entity| order.key(entity))
        }
    }
}

/// Whether `entity` is a puppet: no kit mover drives it, and its body, if
/// any, is kinematic or a sensor.
fn puppet(world: &World, entity: Entity) -> bool {
    let driven = world.has::<TopDownMover>(entity)
        || world.has::<PlatformerController>(entity)
        || world.has::<Steering>(entity)
        || world.has::<PathFollower>(entity)
        || world.has::<LinearMotion>(entity)
        || world.has::<Oscillator>(entity)
        || world.has::<Follow>(entity)
        || world.has::<Orbit>(entity)
        || world.has::<Knockback>(entity);
    !driven
        && world
            .get::<RigidBody>(entity)
            .is_none_or(|body| matches!(body.kind, BodyKind::Kinematic | BodyKind::Sensor))
}

/// Where `entity` is: its `Position`, else its `Transform.position`.
fn point_of(world: &World, entity: Entity) -> Option<Vec2> {
    world.get::<Position>(entity).map(|p| p.0).or_else(|| {
        world
            .get::<Transform>(entity)
            .map(|transform| transform.position)
    })
}

/// The world point `point` names: its own, or its place's spot while the
/// place's room is loaded and done loading.
fn spot(world: &World, point: &Point) -> Option<Vec2> {
    let place = match point {
        Point::At(at) => return Some(*at),
        Point::Place(place) => place,
    };
    let (room, place) = destination(place)?;
    let loaded = world
        .get_resource::<SaveState>()
        .is_none_or(|state| state.is_loaded(room) && !state.is_loading(room));
    let rooms = world.get_resource::<RoomRegistry>()?;
    let instance = rooms.live(room).filter(|&e| world.is_alive(e))?;
    if !loaded {
        return None;
    }
    let origin = world.get::<TilemapInstance>(instance)?.origin;
    let at = match &rooms.place(room, place)?.shape {
        PlaceShape::Point(point) => *point,
        PlaceShape::Rect { min, size } => *min + *size * 0.5,
        PlaceShape::Route(stops) => *stops.first()?,
        _ => return None,
    };
    Some(origin + at)
}

/// A move step's puppet, start and end; traced and `None` when it cannot
/// run.
fn motion_of(
    world: &mut World,
    running: &Running,
    motion: &MoveStep,
) -> Option<(Entity, Vec2, Vec2)> {
    let Some(who) = actor(world, running, &motion.who) else {
        skipped(world, running, "move", NO_ACTOR);
        return None;
    };
    if !puppet(world, who) {
        skipped(world, running, "move", NOT_A_PUPPET);
        return None;
    }
    let from = point_of(world, who).unwrap_or(Vec2::ZERO);
    let to = match (&motion.to, motion.by) {
        (Some(point), _) => {
            let Some(to) = spot(world, point) else {
                skipped(world, running, "move", NO_PLACE);
                return None;
            };
            to
        }
        (None, Some(by)) => from + Vec2::from(by),
        (None, None) => unreachable!("checked at the parse"),
    };
    Some((who, from, to))
}

/// The screen fade's progress set to `progress`, and its colour.
fn set_fade(world: &mut World, progress: f32, color: Option<[f32; 4]>) {
    if !world.has_resource::<ScreenFade>() {
        world.insert_resource(ScreenFade::default());
    }
    let fade = &mut world.resource_mut::<ScreenFade>().0;
    fade.progress = progress;
    if let Some(color) = color {
        fade.color = color;
    }
}

/// A music step: the last music stopped over `fade`, then a play started.
fn play_music(world: &mut World, running: &mut Running, music: &MusicStep, fade: f32) {
    if let Some(voice) = running.music.take()
        && let Some(commands) = world.get_resource_mut::<AudioCommands>()
    {
        commands.stop_voice(voice, fade);
    }
    if let Some(id) = &music.play {
        match audio::play(world, id, fade) {
            Some(voice) => running.music = Some(voice),
            None => skipped(world, running, "music", NO_SOUND),
        }
    }
}

/// A clock step: the sim clock skipped to its hour's next occurrence, or
/// by its hours.
fn skip_clock(world: &mut World, running: &Running, clock: ClockStep) {
    let until = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .and_then(|sim| {
            let now = sim.now();
            let calendar = sim.calendar_in_use();
            let day = calendar.day_ms().max(1);
            let until = match (clock.to, clock.by) {
                (Some(hour), _) if hour < calendar.hours_per_day() as f32 => {
                    let at = (f64::from(hour) * MS_PER_HOUR).round() as u64;
                    let base = now - now % day + at;
                    Some(if base <= now { base + day } else { base })
                }
                // Past the clock's range: no time to skip to.
                (_, Some(hours)) => {
                    now.checked_add((f64::from(hours) * MS_PER_HOUR).round() as u64)
                }
                _ => None,
            };
            until.filter(|&until| until > now)
        });
    let Some(until) = until else {
        return skipped(world, running, "clock", NO_CLOCK);
    };
    if crate::sim::skip(world, until, &[]).is_err() {
        skipped(world, running, "clock", NO_CLOCK);
    }
}

/// A cue list run as a story list with the cutscene's subject and other,
/// at the subject's centre.
fn run_cue(world: &mut World, running: &Running, actions: &[CueAction]) {
    let at = running
        .subject
        .filter(|&entity| world.is_alive(entity))
        .and_then(|entity| centre_of(world, entity))
        .unwrap_or(Vec2::ZERO);
    run_list(world, actions, running.subject, running.other, at);
}

/// The last view the camera drew: its centre and height, when it drew one.
fn drawn(world: &World) -> Option<(Vec2, f32)> {
    let frame = world.get_resource::<CameraController>()?.frame();
    (frame.size.y > 0.0).then(|| (frame.corner + frame.size * 0.5, frame.size.y))
}

/// Notes the rig that won before the cutscene's first camera step.
fn note_winner(world: &World, running: &mut Running) {
    if !running.noted {
        running.noted = true;
        running.before = world
            .get_resource::<CameraController>()
            .and_then(CameraController::winner);
    }
}

/// A camera step.
fn camera_step(world: &mut World, running: &mut Running, camera: &CameraStep) {
    note_winner(world, running);
    let blend = RigBlend::over(camera.blend);
    if let Some(point) = &camera.at {
        let Some(to) = spot(world, point) else {
            return skipped(world, running, "camera", NO_PLACE);
        };
        let (rig, from, height) = if let Some(rig) = running.scripted.filter(|&e| world.is_alive(e))
        {
            let own = world.get::<CameraRig>(rig).copied();
            let from = match own.map(|rig| rig.kind) {
                Some(RigKind::Scripted(at)) => at,
                _ => to,
            };
            (rig, from, own.and_then(|rig| rig.view_height))
        } else {
            let (from, height) = drawn(world).map_or((to, None), |(c, h)| (c, Some(h)));
            let mut own = CameraRig::scripted(from).with_priority(CUTSCENE_PRIORITY);
            if let Some(height) = height {
                own = own.with_view_height(height);
            }
            let rig = world.spawn_with((own,));
            running.scripted = Some(rig);
            (rig, from, height)
        };
        if let Some(own) = world.get_mut::<CameraRig>(rig) {
            own.blend = blend;
        }
        rigs::raise(world, rig);
        let height = match (height, camera.view_height) {
            (Some(from), Some(to)) => Some((from, to)),
            (None, Some(to)) => Some((to, to)),
            _ => None,
        };
        running
            .changes
            .retain(|change| !matches!(change.what, Changing::Pan { .. }));
        running.begin(Change {
            start: running.cursor,
            time: camera.time,
            ease: camera.ease,
            what: Changing::Pan {
                rig,
                from,
                to,
                height,
            },
        });
    } else if let Some(who) = &camera.follow {
        let Some(target) = actor(world, running, who) else {
            return skipped(world, running, "camera", NO_ACTOR);
        };
        let scripted = running
            .scripted
            .filter(|&e| world.is_alive(e))
            .and_then(|rig| world.get::<CameraRig>(rig))
            .and_then(|rig| rig.view_height);
        let height = camera
            .view_height
            .or(scripted)
            .or_else(|| drawn(world).map(|(_, h)| h));
        let rig = if let Some(rig) = running.follow.filter(|&e| world.is_alive(e)) {
            rig
        } else {
            let own = CameraRig::follow(FollowRig::of(target)).with_priority(CUTSCENE_PRIORITY);
            let rig = world.spawn_with((own,));
            running.follow = Some(rig);
            rig
        };
        if let Some(own) = world.get_mut::<CameraRig>(rig) {
            own.kind = RigKind::Follow(FollowRig::of(target));
            own.blend = blend;
            own.view_height = height.filter(|h| h.is_finite() && *h > 0.0);
        }
        rigs::raise(world, rig);
    } else if let Some(id) = &camera.rig {
        let found: Vec<Entity> = if world.has_any::<CameraRigId>() {
            world
                .query::<(Entity, &CameraRigId)>()
                .filter(|(_, rig)| rig.as_str() == id)
                .map(|(entity, _)| entity)
                .collect()
        } else {
            Vec::new()
        };
        if found.is_empty() {
            return skipped(world, running, "camera", NO_RIG);
        }
        for own in [running.scripted, running.follow].into_iter().flatten() {
            rigs::lower(world, own);
        }
        for rig in found {
            if let Some(prefab) = world.get_mut::<CameraRig>(rig)
                && camera.blend > 0.0
            {
                prefab.blend = blend;
            }
            rigs::raise(world, rig);
            if !running.raised.contains(&rig) {
                running.raised.push(rig);
            }
        }
    }
}

/// A step, applied at the cutscene's cursor.
fn apply(world: &mut World, running: &mut Running, step: &Step) {
    let at = running.cursor;
    match step {
        Step::Camera(camera) => camera_step(world, running, camera),
        Step::Move(motion) => {
            if let Some((who, from, to)) = motion_of(world, running, motion) {
                running.changes.retain(
                    |change| !matches!(change.what, Changing::Move { who: w, .. } if w == who),
                );
                running.begin(Change {
                    start: at,
                    time: motion.time,
                    ease: motion.ease,
                    what: Changing::Move {
                        who,
                        from,
                        to,
                        landed: false,
                    },
                });
            }
        }
        Step::Talk(talk) => talk_step(world, running, talk),
        Step::Say(say) => match actor(world, running, &say.who) {
            Some(who) => bark(world, who, &say.say.style),
            None => skipped(world, running, "say", NO_ACTOR),
        },
        Step::Fade(fade) => {
            let from = world
                .get_resource::<ScreenFade>()
                .map_or(0.0, |screen| screen.0.progress);
            set_fade(world, from, Some(fade.color));
            running.faded = true;
            running
                .changes
                .retain(|change| !matches!(change.what, Changing::Fade { .. }));
            running.begin(Change {
                start: at,
                time: fade.time,
                ease: Easing::Linear,
                what: Changing::Fade { from, to: fade.to },
            });
            if fade.wait {
                running.wait = Some(Wait::Until(at + f64::from(fade.time)));
            }
        }
        Step::Music(music) => play_music(world, running, music, music.fade),
        Step::Light(light) => {
            let Some(who) = actor(world, running, &light.who) else {
                return skipped(world, running, "light", NO_ACTOR);
            };
            let Some(from) = world.get::<Light>(who).map(|lit| lit.intensity) else {
                return skipped(world, running, "light", NO_LIGHT);
            };
            running.changes.retain(
                |change| !matches!(change.what, Changing::Light { who: w, .. } if w == who),
            );
            running.begin(Change {
                start: at,
                time: light.time,
                ease: light.ease,
                what: Changing::Light {
                    who,
                    from,
                    to: light.intensity,
                },
            });
        }
        Step::Clock(clock) => skip_clock(world, running, *clock),
        Step::Wait(WaitStep::Seconds(seconds)) => {
            running.wait = Some(Wait::Until(at + f64::from(*seconds)));
        }
        Step::Wait(WaitStep::All) => running.wait = Some(Wait::All),
        Step::Cue(actions) => run_cue(world, running, actions),
    }
}

/// A talk step: its conversation started, waited for unless `wait` is
/// false.
fn talk_step(world: &mut World, running: &mut Running, talk: &TalkStep) {
    if talking(world) {
        return skipped(world, running, "talk", TALKING);
    }
    let (Some(speaker), Some(listener)) = (
        actor(world, running, &talk.speaker),
        actor(world, running, &talk.listener),
    ) else {
        return skipped(world, running, "talk", NO_ACTOR);
    };
    let found = match talk.dialogue.as_inline() {
        Some(inline) => Some(("inline".to_owned(), inline.clone())),
        None => talk.dialogue.id().and_then(|id| {
            let data = world.get_resource::<DataRegistry>()?;
            Some((id.to_owned(), data.get::<Conversation>(id)?.clone()))
        }),
    };
    let Some((id, conversation)) = found else {
        return skipped(world, running, "talk", NO_CONVERSATION);
    };
    if start_talk(world, id, conversation, speaker, listener) {
        running.talk = Some((speaker, listener));
        if talk.wait {
            running.wait = Some(Wait::Talk);
        }
    }
}

/// The cutscene time `wait` ends at, once it has; `None` while it holds.
fn wait_end(world: &World, running: &Running, wait: Wait) -> Option<f64> {
    let reached = |end: f64| (running.elapsed + SLACK >= end).then_some(end);
    match wait {
        Wait::Until(end) => reached(end),
        Wait::All => reached(running.all_end()),
        Wait::Talk => {
            let holds = running.talk.is_some_and(|(speaker, listener)| {
                world
                    .get_resource::<Dialogue>()
                    .and_then(Dialogue::current)
                    .is_some_and(|talk| talk.speaker() == speaker && talk.listener() == listener)
            });
            (!holds).then_some(running.elapsed)
        }
    }
}

/// Writes each running pan, light change and fade at cutscene time `at`,
/// and the end of each move that ended before its point was written,
/// dropping the changes done.
fn apply_changes(world: &mut World, running: &mut Running, at: f64) {
    let mut i = 0;
    while i < running.changes.len() {
        let change = running.changes[i];
        let share = change.share(at);
        let s = change.eased(share);
        match change.what {
            Changing::Move {
                who, to, landed, ..
            } => {
                if share >= 1.0 && !landed {
                    teleport(world, who, to);
                }
            }
            Changing::Pan {
                rig,
                from,
                to,
                height,
            } => {
                if let Some(own) = world.get_mut::<CameraRig>(rig) {
                    own.set_point(lerp(from, to, s));
                    if let Some((from, to)) = height {
                        let h = if share >= 1.0 {
                            to
                        } else {
                            from * (to / from).powf(s)
                        };
                        if h.is_finite() && h > 0.0 {
                            own.view_height = Some(h);
                        }
                    }
                }
            }
            Changing::Light { who, from, to } => {
                if let Some(light) = world.get_mut::<Light>(who) {
                    light.intensity = if share >= 1.0 {
                        to
                    } else {
                        from + (to - from) * s
                    };
                }
            }
            Changing::Fade { from, to } => {
                let progress = if share >= 1.0 {
                    to
                } else {
                    from + (to - from) * s
                };
                set_fade(world, progress, None);
            }
        }
        if share >= 1.0 {
            running.ended = running.ended.max(change.end());
            running.changes.remove(i);
        } else {
            i += 1;
        }
    }
}

/// Writes each running move's point at cutscene time `at`.
fn move_all(world: &mut World, running: &mut Running, at: f64) {
    for change in &mut running.changes {
        let share = change.share(at);
        let s = change.eased(share);
        if let Changing::Move {
            who,
            from,
            to,
            landed,
        } = &mut change.what
        {
            teleport(world, *who, lerp(*from, *to, s));
            if share >= 1.0 {
                *landed = true;
            }
        }
    }
}

/// [`CUTSCENE_MOVE`]: each running move's point at the step's end time,
/// by `teleport`, so the movers, the physics step, the overlaps and the
/// hits all see it. Nothing runs without a running move.
fn cutscene_move(world: &mut World) {
    let moving = world
        .get_resource::<Cutscenes>()
        .and_then(|cutscenes| cutscenes.state.as_ref())
        .is_some_and(|state| {
            state
                .changes
                .iter()
                .any(|change| matches!(change.what, Changing::Move { .. }))
        });
    if !moving {
        return;
    }
    let dt = f64::from(world.get_resource::<Time>().map_or(0.0, Time::delta));
    let mut running = world
        .resource_mut::<Cutscenes>()
        .state
        .take()
        .expect("checked above");
    let at = if running.ticked {
        running.elapsed + dt
    } else {
        running.elapsed
    };
    move_all(world, &mut running, at);
    world.resource_mut::<Cutscenes>().state = Some(running);
}

/// [`CUTSCENE_TICK`]: the running cutscene's time moved by the step, every
/// running change written at its eased share, each due step applied in
/// order until one waits, then the changes those steps began written; the
/// cutscene ends once its last step has applied and every change it
/// started is done. Nothing runs without one.
fn cutscene_tick(world: &mut World) {
    let Some(mut running) = world
        .get_resource_mut::<Cutscenes>()
        .and_then(|cutscenes| cutscenes.state.take())
    else {
        return;
    };
    if running.ticked {
        let dt = world.get_resource::<Time>().map_or(0.0, Time::delta);
        running.elapsed += f64::from(dt);
    } else {
        running.ticked = true;
    }
    let cutscene = Arc::clone(&running.cutscene);
    let at = running.elapsed;
    apply_changes(world, &mut running, at);
    loop {
        if let Some(wait) = running.wait {
            match wait_end(world, &running, wait) {
                Some(end) => {
                    running.cursor = running.cursor.max(end);
                    running.wait = None;
                }
                None => break,
            }
        }
        let Some(step) = cutscene.steps.get(running.next) else {
            break;
        };
        running.next += 1;
        apply(world, &mut running, step);
    }
    let at = running.elapsed;
    apply_changes(world, &mut running, at);
    let done = running.next >= cutscene.steps.len()
        && running.wait.is_none()
        && running.changes.is_empty();
    if done {
        end(world, running, false);
    } else if let Some(cutscenes) = world.get_resource_mut::<Cutscenes>() {
        cutscenes.state = Some(running);
    }
}

/// The view centre of the rig that wins once the cutscene's are gone: the
/// one that won before it when still live at the top priority, else the
/// top live rig, the lower entity index first, else the base rig.
fn winner_view(world: &World, running: &Running) -> Option<Vec2> {
    let own = [running.scripted, running.follow];
    let live: Vec<(Entity, CameraRig)> = world
        .query::<(Entity, &CameraRig)>()
        .filter(|(entity, rig)| rig.is_live() && !own.contains(&Some(*entity)))
        .map(|(entity, rig)| (entity, *rig))
        .collect();
    let top = live.iter().map(|(_, rig)| rig.priority).max();
    let before = running.before;
    let winner = live
        .iter()
        .filter(|(_, rig)| Some(rig.priority) == top)
        .min_by_key(|(entity, _)| (Some(*entity) != before, entity.id()))
        .map(|(entity, rig)| (Some(*entity), *rig))
        .or_else(|| {
            world
                .get_resource::<CameraController>()
                .map(|controller| (None, controller.rig))
        })?;
    let size = world
        .get_resource::<CameraController>()
        .map_or(Vec2::ZERO, |controller| controller.frame().size);
    let drawn_point = |entity: Entity| world.get::<Transform>(entity).map(|t| t.position);
    match winner.1.kind {
        RigKind::Follow(follow) => {
            let target = follow.target.or(winner.0)?;
            drawn_point(target).map(|point| point + follow.offset)
        }
        RigKind::Scripted(at) | RigKind::Fixed(FixedRig::At(at)) => Some(at),
        RigKind::Fixed(FixedRig::Corner(corner)) => Some(corner + size * 0.5),
        RigKind::Fixed(FixedRig::Rect(rect)) => Some((rect.min + rect.max) * 0.5),
    }
}

/// Ends the cutscene: the prefab rigs it raised lowered and its own
/// despawned, the camera cut to the winner's view after a skip, the lock
/// lifted, [`CutsceneEnded`] sent.
fn end(world: &mut World, running: Box<Running>, skipped: bool) {
    for &rig in &running.raised {
        rigs::lower(world, rig);
    }
    let cut = if skipped {
        winner_view(world, &running)
    } else {
        None
    };
    for rig in [running.scripted, running.follow].into_iter().flatten() {
        if world.is_alive(rig) {
            world.despawn(rig);
        }
    }
    if let (Some(centre), Some(controller)) = (cut, world.get_resource_mut::<CameraController>())
        && centre.is_finite()
    {
        controller.cut_to(centre);
    }
    if let Some(cutscenes) = world.get_resource_mut::<Cutscenes>() {
        cutscenes.id = None;
        cutscenes.state = None;
        cutscenes.lock = Lock::Off;
    }
    if let Some(queue) = world.get_resource_mut::<EventQueue<CutsceneEnded>>() {
        queue.send(CutsceneEnded {
            id: running.id,
            skipped,
        });
    }
}

/// The restore hook: a restore ends a running cutscene without its steps,
/// and lifts the fade it began, which no step is left to lift.
fn end_on_restore(world: &mut World) {
    let running = world
        .get_resource_mut::<Cutscenes>()
        .and_then(|cutscenes| cutscenes.state.take());
    if let Some(running) = running {
        if running.faded {
            set_fade(world, 0.0, None);
        }
        end(world, running, false);
    }
}

/// The `cutscene` probe and the `cutscene_skip` action.
fn register_script(world: &mut World) {
    let hooks = world.get_resource::<tungsten_core::script::ScriptHooks>();
    let (probed, acted) = hooks.map_or((false, false), |hooks| {
        (hooks.has_probe(PROBE), hooks.has_action(SKIP_ACTION))
    });
    if !probed {
        world.add_script_probe(
            PROBE,
            "The running cutscene: `{id, step, elapsed}`, `step` the next step's index and `elapsed` game seconds; null with none.",
            |world, _| {
                let Some(cutscenes) = world.get_resource::<Cutscenes>() else {
                    return Ok(serde_json::Value::Null);
                };
                Ok(match (cutscenes.running(), cutscenes.step(), cutscenes.elapsed()) {
                    (Some(id), Some(step), Some(elapsed)) => {
                        serde_json::json!({ "id": id, "step": step, "elapsed": elapsed })
                    }
                    _ => serde_json::Value::Null,
                })
            },
        );
    }
    if !acted {
        world.add_script_action(
            SKIP_ACTION,
            "Skips the running cutscene as Cancel does; fails with none running, or one that refuses a skip.",
            |world, _| {
                if skip(world) {
                    Ok(())
                } else {
                    Err("no skippable cutscene runs".to_owned())
                }
            },
        );
    }
}

/// Registers the `cutscenes` kind, its descriptions, [`Cutscenes`],
/// `EventQueue<CutsceneEnded>`, a restore hook that ends a running
/// cutscene, the `cutscene` probe and `cutscene_skip` action,
/// [`CUTSCENE_MOVE`] in the intent phase before the action input and
/// [`CUTSCENE_TICK`] in the react phase after the cues and before the
/// quests, each doing nothing while no cutscene runs (`D-247`).
#[derive(Debug, Default, Clone, Copy)]
pub struct CutscenePlugin;

impl Plugin for CutscenePlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_data_kind_with_assets(CUTSCENES, check_cutscene);
        world.register_event::<CutsceneEnded>();
        if !world.has_resource::<Cutscenes>() {
            world.insert_resource(Cutscenes::default());
        }
        save::on_restore(world, RESTORE_HOOK, end_on_restore);
        register_script(world);
        describe_cutscenes(world);
        schedule.add(
            Phase::Intent.stage(),
            Phase::Intent
                .join(system(CUTSCENE_MOVE, cutscene_move).before_if_present(ACTION_INPUT)),
        );
        schedule.add(
            Phase::React.stage(),
            Phase::React.join(
                system(CUTSCENE_TICK, cutscene_tick)
                    .after_if_present(CUES)
                    .before_if_present(QUEST_TICK),
            ),
        );
    }
}

/// A shape's round trip: its DTO parsed and checked, then written back.
fn checked_round_trip<T: serde::de::DeserializeOwned + Serialize>(
    value: serde_json::Value,
    check: fn(&T) -> Result<(), Bad>,
) -> Result<serde_json::Value, String> {
    let dto: T = serde_json::from_value(value).map_err(|e| e.to_string())?;
    check(&dto).map_err(|bad| match bad.0 {
        Some(field) => format!("{field}: {}", bad.1),
        None => bad.1,
    })?;
    serde_json::to_value(dto).map_err(|e| e.to_string())
}

fn step_round_trip(value: serde_json::Value) -> Result<serde_json::Value, String> {
    checked_round_trip::<Step>(value, check_step)
}

fn cutscene_round_trip(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let cutscene: Cutscene = serde_json::from_value(value).map_err(|e| e.to_string())?;
    serde_json::to_value(cutscene).map_err(|e| e.to_string())
}

/// A non-negative seconds field.
fn seconds(name: &'static str, text: &'static str) -> FieldDescription {
    FieldDescription::new(
        name,
        FieldType::F32 {
            min: Bound::Inclusive(0.0),
            max: Bound::Open,
        },
        text,
    )
}

/// An easing field, `sine_in_out` by default.
fn ease(text: &'static str) -> FieldDescription {
    FieldDescription::new("ease", FieldType::Enum(EASING_NAMES), text).default(r#""sine_in_out""#)
}

/// The kind's description and its seven shapes.
fn describe_cutscenes(world: &mut World) {
    describe_kind(
        world,
        CUTSCENES,
        "A `cutscene`: steps run in order on the game clock, skipped on Cancel.",
    );
    let shapes = [
        ComponentDescription::new(
            "cutscene",
            "A cutscene: its steps, the input's lock and the skip; one runs at a time, unsaved.",
        )
        .field(FieldDescription::new(
            "steps",
            FieldType::List(Box::new(FieldType::Shape("cutscene_step"))),
            "1 to 256 steps, applied in order until one waits",
        ))
        .field(
            FieldDescription::new(
                "lock",
                FieldType::Bool,
                "whether the action input holds every holder's intent neutral while it runs",
            )
            .default("true"),
        )
        .field(
            FieldDescription::new(
                "skip",
                FieldType::Bool,
                "whether Cancel skips it, applying every step left at once",
            )
            .default("true"),
        )
        .sample(r#"{ "steps": [{ "wait": 1.0 }] }"#)
        .roundtrip(cutscene_round_trip),
        ComponentDescription::new("cutscene_step", "One step of a cutscene.")
            .one_of()
            .field(FieldDescription::new(
                "camera",
                FieldType::Shape("cutscene_camera"),
                "a pan of the cutscene's scripted rig, its follow rig raised, or prefab rigs raised; its rigs lowered at its end",
            ))
            .field(FieldDescription::new(
                "move",
                FieldType::Shape("cutscene_move"),
                "a puppet moved on to the next steps; a mover's or a dynamic body's, a traced skip",
            ))
            .field(FieldDescription::new(
                "talk",
                FieldType::Object(TALK_FORM),
                "a conversation, waited for by default; while one runs, a traced skip",
            ))
            .field(FieldDescription::new(
                "say",
                FieldType::Object(SAY_FORM),
                "a bark over the actor",
            ))
            .field(FieldDescription::new(
                "fade",
                FieldType::Shape("cutscene_fade"),
                "the screen fade on the game clock, waited for by default",
            ))
            .field(FieldDescription::new(
                "music",
                FieldType::Shape("cutscene_music"),
                "a sound played, kept until a later music step, or the last stopped",
            ))
            .field(FieldDescription::new(
                "light",
                FieldType::Shape("cutscene_light"),
                "an actor's light eased to an intensity, running on",
            ))
            .field(FieldDescription::new(
                "clock",
                FieldType::Object(CLOCK_FORM),
                "the sim clock skipped; without a started clock, a traced skip",
            ))
            .field(FieldDescription::new(
                "wait",
                FieldType::Object(WAIT_FORM),
                "the next steps held for game seconds, or until every move, pan, light change and fade ends",
            ))
            .field(FieldDescription::new(
                "cue",
                FieldType::List(Box::new(FieldType::Shape("cue_action"))),
                "cue actions run at once with the cutscene's subject and other, as a story list; no ability, loop, stop, label or travel",
            ))
            .sample(r#"{ "wait": 1.0 }"#)
            .roundtrip(step_round_trip),
        ComponentDescription::new(
            "cutscene_camera",
            "A camera step: exactly one of `at`, `follow` and `rig`.",
        )
        .field(
            FieldDescription::new(
                "at",
                FieldType::Object(POINT_FORM),
                "the point the cutscene's scripted rig pans to from the view it starts at",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "follow",
                FieldType::Object(WHO_FORM),
                "the actor the cutscene's follow rig follows",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "rig",
                FieldType::Text,
                "the ID of prefab rigs raised, as the `camera` cue action raises them",
            )
            .default("null"),
        )
        .field(seconds("time", "game seconds the pan takes; 0 jumps").default("0.0"))
        .field(ease("the pan's easing"))
        .field(
            FieldDescription::new(
                "view_height",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "the world units the view shows top to bottom, eased with the pan; the drawn view's by default",
            )
            .default("null"),
        )
        .field(
            seconds(
                "blend",
                "game seconds the view blends over from the last drawn view when the rig starts winning",
            )
            .default("0.0"),
        )
        .sample(r#"{ "at": [0.0, 0.0] }"#)
        .roundtrip(|value| checked_round_trip::<CameraStep>(value, check_camera)),
        ComponentDescription::new(
            "cutscene_move",
            "A puppet's move: an actor no kit mover drives, its body, if any, kinematic or a sensor; written each step before the movers.",
        )
        .field(FieldDescription::new(
            "who",
            FieldType::Object(WHO_FORM),
            "the puppet",
        ))
        .field(
            FieldDescription::new("to", FieldType::Object(POINT_FORM), "where it ends")
                .default("null"),
        )
        .field(
            FieldDescription::new("by", FieldType::Vec2, "how far it moves from where it starts")
                .default("null"),
        )
        .field(seconds("time", "game seconds it takes; 0 jumps").default("0.0"))
        .field(ease("its easing"))
        .sample(r#"{ "who": "self", "by": [8.0, 0.0], "time": 1.0 }"#)
        .roundtrip(|value| checked_round_trip::<MoveStep>(value, check_move)),
        ComponentDescription::new(
            "cutscene_fade",
            "The screen fade's progress eased on the game clock, linearly.",
        )
        .field(FieldDescription::new(
            "to",
            FieldType::F32 {
                min: Bound::Inclusive(0.0),
                max: Bound::Inclusive(1.0),
            },
            "the progress it ends at: 0 clear, 1 covered",
        ))
        .field(seconds("time", "game seconds it takes; 0 at once").default("0.0"))
        .field(
            FieldDescription::new("color", FieldType::Color, "the cover's colour")
                .default("[0.0, 0.0, 0.0, 1.0]"),
        )
        .field(
            FieldDescription::new(
                "wait",
                FieldType::Bool,
                "whether the next steps wait for its end",
            )
            .default("true"),
        )
        .sample(r#"{ "to": 1.0, "time": 0.5 }"#)
        .roundtrip(|value| checked_round_trip::<FadeStep>(value, check_fade)),
        ComponentDescription::new(
            "cutscene_music",
            "Music: exactly one of `play` and `stop: true`.",
        )
        .field(
            FieldDescription::new(
                "play",
                FieldType::Text,
                "a sound ID, played at its entry's volume after the last music stops",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new("stop", FieldType::Bool, "stops the last music").default("false"),
        )
        .field(seconds("fade", "seconds the change fades over").default("0.0"))
        .sample(r#"{ "play": "theme" }"#)
        .roundtrip(|value| checked_round_trip::<MusicStep>(value, check_music)),
        ComponentDescription::new(
            "cutscene_light",
            "An actor's light eased to an intensity, running on until a `wait`.",
        )
        .field(FieldDescription::new(
            "who",
            FieldType::Object(WHO_FORM),
            "the actor whose light changes",
        ))
        .field(FieldDescription::new(
            "intensity",
            FieldType::F32 {
                min: Bound::Inclusive(0.0),
                max: Bound::Open,
            },
            "the intensity it ends at",
        ))
        .field(seconds("time", "game seconds it takes; 0 at once").default("0.0"))
        .field(ease("its easing"))
        .sample(r#"{ "who": "self", "intensity": 0.0 }"#)
        .roundtrip(|value| checked_round_trip::<LightStep>(value, check_light)),
    ];
    for shape in shapes {
        describe_shape(world, shape);
    }
}

#[cfg(test)]
#[path = "../tests/cutscene.rs"]
mod tests;
