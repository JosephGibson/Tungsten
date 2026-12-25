//! Minds (redo 8.2's second plan, §2.4, PS-15): what a holder chooses
//! among the adverts near it, by considerations read through curves and
//! compensated for their count, weighted by a stat's lines in the
//! candidate's context, with inertia, keyed ties and its schedule as a
//! consideration; and when it chooses: at a behaviour's end, at a
//! [`rethink`] and at its tier's recheck, a step's choices bounded.
//!
//! In a side view (redo 8.4) a mind sits beside a platformer controller
//! that a [`Walker`] drives: its `go` steps set the walker's goal, and with
//! no grid its `cover` input reads the line from a spot to the threat.

use std::collections::HashSet;
use std::ops::Range;

use glam::Vec2;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Value, json};
use tungsten_core::physics::RigidBody;
use tungsten_core::save;
use tungsten_core::script::ScriptHooks;
use tungsten_core::{
    DataRef, DataRegistry, Entity, Floors, Inspectable, MissingAsset, Plugin, Schedule,
    SpawnContext, World, floor_of, system,
};

use super::acts::{check_act_tags, witnessed};
use super::behaviour::{
    Behaviour, Ending, behave_system, describe_behaviours, end, end_walk, register_behaviours,
    stand,
};
use super::choice::{keep, record};
use super::cover::{
    CoverRule, Square, Threat, build_grid, covered, grid_of, points, shielded, side_on, threat_of,
};
use super::detail::{AiBand, AiQueue, AiWork, ai_band, order_lane};
use super::influence::{InfluenceEntry, level_at};
use super::meetings::{self, MEET};
use super::neighbours::{Neighbours, ensure_crowd, is_member};
use super::pattern::steers;
use super::relations::{Stances, WHO_SHAPE, Who, describe_who, opinion, stance};
use super::smart::{
    Advert, COVER, Held, Reservations, SmartObject, anchor_of, leaving, release_place, reserve_at,
    reserve_cover, spot_of,
};
use super::threat::ThreatTable;
use crate::foundation::curve::{CURVES, Curve, register_curves};
use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, PLATFORMER, RPG, SHOOTER, SIM,
    TOP_DOWN, describe, describe_kind, describe_shape, round_trip,
};
use crate::foundation::explain::{KitExplain, LineRecord};
use crate::foundation::fast_hash::FastMap;
use crate::foundation::inspect::register_rows;
use crate::foundation::lines::{Read, TagSet};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::rng::{KitRng, keyed_unit};
use crate::foundation::saved::{OrderKeys, order_of};
use crate::foundation::spans::SimState;
use crate::foundation::stats::{StatId, Stats, bounds_of, urgency_of, valid_stat};
use crate::foundation::tags::{TagFilter, Tags, check_declared, covers};
use crate::intent::action_input::{ACTION_INPUT, ActionInput};
use crate::lifecycle::hit_stop::Stopped;
use crate::motion::drive::centre_of;
use crate::motion::platformer::PlatformerController;
use crate::motion::slide::step_dt;
use crate::motion::steering::Steering;
use crate::nav::grid::Grid;
use crate::nav::walker::Walker;
use crate::overlap::interact::INTERACT;
use crate::sim::clock::SimClock;
use crate::sim::explain::lines_of;
use crate::sim::hauling::{Hauling, lay_cargo};
use crate::sim::residents::block_at;
use crate::sim::spaces::space_at;

/// [`MindPlugin`]'s choosing system, in the intent phase after
/// `action_input` and before `behave` and `interact`.
pub const THINK: &str = "think";

/// The scene component and the probe.
const MIND: &str = "mind";
/// The data kind and its shapes.
const MINDS: &str = "minds";
const MIND_ENTRY: &str = "mind_entry";
const CONSIDERATION: &str = "consideration";
const MIND_RECHECK: &str = "mind_recheck";
const MIND_COVER: &str = "mind_cover";
/// A cover template's form (the describe test's probe value).
const COVER_ADVERT_FORM: &str = "`{ \"id\": .., \"tags\": [..], \"behaviour\": .., \"hours\": 0 }`";
/// The restore hook's name.
const RESTORE_HOOK: &str = "kit.minds";

/// The most considerations a mind weighs.
pub(crate) const MOST_CONSIDERATIONS: usize = 16;
/// The choices a step serves by default.
const DEFAULT_CHOICES: u32 = 32;

/// A consideration's input form, as data writes it (the describe test's
/// probe value).
pub(crate) const INPUT_FORM: &str = "`benefit`, `distance`, `schedule`, `available`, `threat`, `threat_level`, `cover`, `flank`, `range` or `opinion`, `{ \"stat\": name }`, `{ \"influence\": layer }`, `{ \"stance\": [stances] }` or `{ \"witnessed\": filter }`: what the consideration reads of a candidate";

/// What a consideration reads of a candidate (redo 8.2's second plan,
/// §2.4).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Input {
    /// 1 when the advert has a free place for the holder, else 0.
    Available,
    /// The schedule's block: 1 for its activity, else its `factor`.
    Schedule,
    /// The holder's value of a stat, 0 without it.
    Stat(String),
    /// `min(1, Σ satisfies × urgency)`.
    Benefit,
    /// Pixels from the holder's centre to the advert's spot.
    Distance,
    /// The threat's age in seconds; past every point with none.
    Threat,
    /// 1 when the spot's footprint is covered from the threat, else 0;
    /// with no grid, when the line from the spot to the threat meets a tile
    /// or the advert's object (redo 8.4).
    Cover,
    /// Degrees at the threat between the squad's line and the spot.
    Flank,
    /// Pixels from the spot to the threat; past every point with none.
    Range,
    /// An `influence` layer's level at the spot: its value over its
    /// `most`, 0 to 1 (8.14's first plan).
    Influence(String),
    /// 1 when the holder's stance toward the candidate's object is one of
    /// these, else 0 (8.14's second plan); an object without `relations`,
    /// a place's cover among them, reads neutral, so a consideration meant
    /// for characters takes a `with`.
    Stance(Stances),
    /// The holder's opinion of the candidate's object, -100 to 100, 0
    /// when it holds none (8.14's second plan).
    Opinion,
    /// The candidate's object's threat in the holder's `threat_table`
    /// over its top's, 0 to 1; 0 without a table or an entry (8.14's
    /// second plan).
    ThreatLevel,
    /// 1 when the holder keeps a record, not forgotten, of an act whose
    /// tags pass the filter with the candidate's object its actor, else 0
    /// (8.14's second plan).
    Witnessed(TagFilter),
}

impl Input {
    /// Its name, as data and `explain` write it.
    pub(crate) fn name(&self) -> &str {
        match self {
            Input::Available => "available",
            Input::Schedule => "schedule",
            Input::Stat(stat) => stat,
            Input::Benefit => "benefit",
            Input::Distance => "distance",
            Input::Threat => "threat",
            Input::Cover => "cover",
            Input::Flank => "flank",
            Input::Range => "range",
            Input::Influence(layer) => layer,
            Input::Stance(_) => "stance",
            Input::Opinion => "opinion",
            Input::ThreatLevel => "threat_level",
            Input::Witnessed(_) => "witnessed",
        }
    }

    /// Its place in the cheap-first order a score reads in.
    fn cost(&self) -> u8 {
        match self {
            Input::Available => 0,
            Input::Schedule => 1,
            Input::Stat(_)
            | Input::Stance(_)
            | Input::Opinion
            | Input::ThreatLevel
            | Input::Witnessed(_) => 2,
            Input::Threat => 3,
            Input::Benefit => 4,
            Input::Distance => 5,
            Input::Influence(_) => 6,
            Input::Range => 7,
            Input::Flank => 8,
            Input::Cover => 9,
        }
    }

    /// Whether its consideration must name a curve: a raw value past 1.
    fn needs_curve(&self) -> bool {
        matches!(
            self,
            Input::Distance | Input::Threat | Input::Flank | Input::Range | Input::Opinion
        )
    }
}

impl Serialize for Input {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Input::Stat(stat) => json!({ "stat": stat }).serialize(serializer),
            Input::Influence(layer) => json!({ "influence": layer }).serialize(serializer),
            Input::Stance(stances) => json!({ "stance": stances }).serialize(serializer),
            Input::Witnessed(filter) => json!({ "witnessed": filter }).serialize(serializer),
            other => serializer.serialize_str(other.name()),
        }
    }
}

impl<'de> Deserialize<'de> for Input {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        match Value::deserialize(deserializer)? {
            Value::String(name) => match name.as_str() {
                "available" => Ok(Input::Available),
                "schedule" => Ok(Input::Schedule),
                "benefit" => Ok(Input::Benefit),
                "distance" => Ok(Input::Distance),
                "threat" => Ok(Input::Threat),
                "cover" => Ok(Input::Cover),
                "flank" => Ok(Input::Flank),
                "range" => Ok(Input::Range),
                "opinion" => Ok(Input::Opinion),
                "threat_level" => Ok(Input::ThreatLevel),
                other => Err(D::Error::custom(format!(
                    "`{other}` is no input: `benefit`, `distance`, `schedule`, `available`, `threat`, `threat_level`, `cover`, `flank`, `range`, `opinion`, `{{ \"stat\": name }}`, `{{ \"influence\": layer }}`, `{{ \"stance\": [stances] }}` or `{{ \"witnessed\": filter }}`"
                ))),
            },
            Value::Object(fields) => {
                match (
                    fields.len(),
                    fields.get("stat"),
                    fields.get("influence"),
                    fields.get("stance"),
                    fields.get("witnessed"),
                ) {
                    (1, Some(Value::String(stat)), _, _, _) if valid_stat(stat) => {
                        Ok(Input::Stat(stat.clone()))
                    }
                    (1, _, Some(Value::String(layer)), _, _) if !layer.is_empty() => {
                        Ok(Input::Influence(layer.clone()))
                    }
                    (1, _, _, Some(stances), _) => Stances::deserialize(stances)
                        .map(Input::Stance)
                        .map_err(|error| D::Error::custom(format!("stance: {error}"))),
                    (1, _, _, _, Some(filter)) => TagFilter::deserialize(filter)
                        .map(Input::Witnessed)
                        .map_err(|error| D::Error::custom(format!("witnessed: {error}"))),
                    _ => Err(D::Error::custom(
                        "an object input is `{ \"stat\": name }`, the name `[a-z][a-z0-9_]*`, `{ \"influence\": layer }`, `{ \"stance\": [stances] }` or `{ \"witnessed\": filter }`",
                    )),
                }
            }
            other => Err(D::Error::custom(format!("{other} is no input"))),
        }
    }
}

/// One consideration (redo 8.2's second plan): an input read of a
/// candidate, through a curve or clamped to `[0, 1]`, for the candidates
/// whose advert's and object's tags pass `with`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Consideration {
    pub(crate) input: Input,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) curve: Option<DataRef<Curve>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) with: Option<TagFilter>,
}

/// How often a mind checks its choice while a behaviour runs: `near` game
/// seconds for a holder with a body, `far` for one without.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Recheck {
    #[serde(
        default = "one_second",
        deserialize_with = "crate::foundation::positive"
    )]
    pub(crate) near: f32,
    #[serde(
        default = "four_seconds",
        deserialize_with = "crate::foundation::positive"
    )]
    pub(crate) far: f32,
}

fn one_second() -> f32 {
    1.0
}

fn four_seconds() -> f32 {
    4.0
}

impl Default for Recheck {
    fn default() -> Self {
        Self {
            near: one_second(),
            far: four_seconds(),
        }
    }
}

/// A `minds` entry (redo 8.2's second plan): its considerations, its
/// recheck, inertia, search radius and weight stat, the targets it holds
/// hostile and the tags that hold it still; and the stat that scales a
/// benefit by its holder's taste (redo 8.9's second part, §2.3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "MindFields", into = "MindFields")]
pub(crate) struct MindEntry {
    pub(crate) considerations: Vec<Consideration>,
    pub(crate) recheck: Recheck,
    pub(crate) inertia: f32,
    pub(crate) search: f32,
    pub(crate) weight: String,
    /// The stat each need's benefit is scaled by, read in the candidate's
    /// context and the need's `need.<name>`; none reads 1.
    pub(crate) satisfaction: Option<String>,
    pub(crate) hostile: Option<Who>,
    pub(crate) hold: Option<TagFilter>,
    /// Its cover points as adverts of one place (redo 8.2, §2.7).
    pub(crate) cover: Option<CoverRule>,
    /// The considerations' indices in the cheap-first order a score reads.
    order: Vec<u8>,
}

/// A `minds` entry as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MindFields {
    considerations: Vec<Consideration>,
    #[serde(default)]
    recheck: Recheck,
    #[serde(default = "a_tenth")]
    inertia: f32,
    #[serde(default = "four_hundred")]
    search: f32,
    #[serde(default = "weight_stat")]
    weight: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    satisfaction: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hostile: Option<Who>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hold: Option<TagFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cover: Option<CoverRule>,
}

fn a_tenth() -> f32 {
    0.1
}

fn four_hundred() -> f32 {
    400.0
}

fn weight_stat() -> String {
    "weight".to_owned()
}

impl TryFrom<MindFields> for MindEntry {
    type Error = String;

    fn try_from(fields: MindFields) -> Result<Self, Self::Error> {
        let count = fields.considerations.len();
        if count == 0 || count > MOST_CONSIDERATIONS {
            return Err(format!(
                "considerations: {count}, 1 to {MOST_CONSIDERATIONS}"
            ));
        }
        for (i, consideration) in fields.considerations.iter().enumerate() {
            if consideration.input.needs_curve() && consideration.curve.is_none() {
                return Err(format!(
                    "considerations.{i}: `{}` reads past 1 and takes a curve",
                    consideration.input.name()
                ));
            }
        }
        if !(fields.inertia.is_finite() && fields.inertia >= 0.0) {
            return Err(format!(
                "inertia: must be finite and >= 0 (got {})",
                fields.inertia
            ));
        }
        if !(fields.search.is_finite() && fields.search > 0.0) {
            return Err(format!(
                "search: must be finite and > 0 (got {})",
                fields.search
            ));
        }
        if !valid_stat(&fields.weight) {
            return Err(format!(
                "weight: `{}` is not a stat name (`[a-z][a-z0-9_]*`)",
                fields.weight
            ));
        }
        if let Some(stat) = fields
            .satisfaction
            .as_deref()
            .filter(|stat| !valid_stat(stat))
        {
            return Err(format!(
                "satisfaction: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
            ));
        }
        let mut order: Vec<u8> = (0..count as u8).collect();
        order.sort_by_key(|&i| fields.considerations[usize::from(i)].input.cost());
        Ok(Self {
            considerations: fields.considerations,
            recheck: fields.recheck,
            inertia: fields.inertia,
            search: fields.search,
            weight: fields.weight,
            satisfaction: fields.satisfaction,
            hostile: fields.hostile,
            hold: fields.hold,
            cover: fields.cover,
            order,
        })
    }
}

impl From<MindEntry> for MindFields {
    fn from(entry: MindEntry) -> Self {
        Self {
            considerations: entry.considerations,
            recheck: entry.recheck,
            inertia: entry.inertia,
            search: entry.search,
            weight: entry.weight,
            satisfaction: entry.satisfaction,
            hostile: entry.hostile,
            hold: entry.hold,
            cover: entry.cover,
        }
    }
}

/// The `minds` kind's load check: each curve and `influence` layer there,
/// each filter's tags declared.
pub(crate) fn check_entry(entry: &MindEntry, world: &World) -> Result<(), MissingAsset> {
    for (i, consideration) in entry.considerations.iter().enumerate() {
        if let Some(curve) = &consideration.curve {
            curve.check(world, &format!("considerations.{i}.curve"))?;
        }
        if let Input::Influence(layer) = &consideration.input
            && world
                .get_resource::<DataRegistry>()
                .and_then(|data| data.get::<InfluenceEntry>(layer))
                .is_none()
        {
            return Err(MissingAsset::new(
                format!("considerations.{i}.input.influence"),
                "influence entry",
                layer.as_str(),
            ));
        }
        if let Input::Witnessed(filter) = &consideration.input {
            check_act_tags(
                world,
                &format!("considerations.{i}.input.witnessed"),
                filter,
            )?;
        }
        if let Some(with) = &consideration.with {
            with.check(world, &format!("considerations.{i}.with"))?;
        }
    }
    if let Some(hostile) = &entry.hostile {
        hostile.check(world, "hostile")?;
    }
    if let Some(hold) = &entry.hold {
        hold.check(world, "hold")?;
    }
    if let Some(cover) = &entry.cover {
        for tag in cover.advert.tags() {
            check_declared(world, "cover.advert.tags", tag)?;
        }
        if let Some(data) = world.get_resource::<DataRegistry>()
            && data.get::<Behaviour>(cover.advert.behaviour()).is_none()
        {
            return Err(MissingAsset::new(
                "cover.advert.behaviour",
                "behaviours entry",
                cover.advert.behaviour(),
            ));
        }
    }
    Ok(())
}

/// What a mind chose: an advert of an object, or a cover point: the grid's
/// placement, [`COVER`] and its square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Choice {
    pub(crate) object: Entity,
    pub(crate) advert: u16,
    pub(crate) square: Option<Square>,
}

impl Choice {
    /// An advert of an object.
    pub(crate) fn advert(object: Entity, advert: u16) -> Self {
        Self {
            object,
            advert,
            square: None,
        }
    }
}

/// The advert `choice` names: its object's, or the mind's cover template.
pub(crate) fn advert_of<'w>(
    world: &'w World,
    entry: &'w MindEntry,
    choice: Choice,
) -> Option<&'w Advert> {
    if choice.advert == COVER {
        return entry.cover.as_ref().map(|cover| &cover.advert);
    }
    world
        .get::<SmartObject>(choice.object)?
        .adverts()
        .get(usize::from(choice.advert))
}

/// A running behaviour's step state.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct StepRun {
    /// The step has begun.
    pub(crate) begun: bool,
    /// Game seconds it has run.
    pub(crate) elapsed: f32,
    /// The world time it waits for, in world milliseconds.
    pub(crate) until: Option<u64>,
}

/// A mind's state between steps: none of it saved.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Run {
    /// The running behaviour's name.
    pub(crate) behaviour: Option<String>,
    /// Its step.
    pub(crate) step: usize,
    pub(crate) stepped: StepRun,
    /// What it chose.
    pub(crate) choice: Option<Choice>,
    /// The choice's score.
    pub(crate) score: f64,
    /// Game seconds to its next recheck.
    pub(crate) recheck_in: f32,
    /// It chooses at its next pass.
    pub(crate) due: bool,
    /// It waits in the queue.
    pub(crate) queued: bool,
    /// Its choices so far, which key its ties.
    pub(crate) choices: u64,
    /// The adverts whose behaviour failed, each with the game seconds left
    /// before it may choose them again.
    pub(crate) failed: Vec<(Choice, f32)>,
    /// While held: whether its navigator was on at the hold's start.
    pub(crate) held: Option<bool>,
    /// Its behaviour's `release` step ran.
    pub(crate) released: bool,
    /// The serial of the status its use holds (redo 8.9's second part).
    pub(crate) using: Option<u64>,
}

impl Default for Run {
    fn default() -> Self {
        Self {
            behaviour: None,
            step: 0,
            stepped: StepRun::default(),
            choice: None,
            score: 0.0,
            recheck_in: 0.0,
            due: true,
            queued: false,
            choices: 0,
            failed: Vec::new(),
            held: None,
            released: false,
            using: None,
        }
    }
}

/// A holder that chooses (redo 8.2's second plan, PS-15): its `minds`
/// entry and, optionally, its `schedules` entry. [`MindPlugin`]'s
/// [`THINK`] scores the adverts within its search by the entry's
/// considerations and starts the winner's behaviour, which
/// [`BEHAVE`](crate::BEHAVE) runs. A mind beside an `action_input`, a `platformer_controller`
/// with no walker or a steering that is on is refused, warned once.
///
/// Scene name `mind`: `{ "mind": "villager", "schedule": "tobin_day" }`,
/// `schedule` optional; the load checks both names. Not saved: a restore
/// ends every behaviour and the mind chooses again.
///
/// # Examples
///
/// ```
/// use tungsten_kit::Mind;
///
/// let tobin = Mind::new("villager").with_schedule("tobin_day");
/// assert_eq!((tobin.mind(), tobin.schedule()), ("villager", Some("tobin_day")));
/// assert_eq!(tobin.behaviour(), None, "it has chosen nothing yet");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "MindDef", into = "MindDef")]
pub struct Mind {
    entry: String,
    schedule: Option<String>,
    pub(crate) run: Run,
}

impl PartialEq for Mind {
    /// Equal settings; the run is found again.
    fn eq(&self, other: &Self) -> bool {
        self.entry == other.entry && self.schedule == other.schedule
    }
}

impl Mind {
    /// A mind of `minds` entry `mind`, with no schedule.
    #[must_use]
    pub fn new(mind: impl Into<String>) -> Self {
        Self {
            entry: mind.into(),
            schedule: None,
            run: Run::default(),
        }
    }

    /// The mind, its `schedule` input reading `schedules` entry
    /// `schedule`.
    #[must_use]
    pub fn with_schedule(mut self, schedule: impl Into<String>) -> Self {
        self.schedule = Some(schedule.into());
        self
    }

    /// Its `minds` entry.
    #[must_use]
    pub fn mind(&self) -> &str {
        &self.entry
    }

    /// Its `schedules` entry.
    #[must_use]
    pub fn schedule(&self) -> Option<&str> {
        self.schedule.as_deref()
    }

    /// The behaviour it runs, a game's state machine reading it for a
    /// `machine` behaviour; `None` while it stands.
    #[must_use]
    pub fn behaviour(&self) -> Option<&str> {
        self.run.behaviour.as_deref()
    }

    /// The step its behaviour stands at, from 0.
    #[must_use]
    pub fn step(&self) -> Option<usize> {
        self.run.behaviour.as_ref().map(|_| self.run.step)
    }

    /// The object whose advert it chose.
    #[must_use]
    pub fn object(&self) -> Option<Entity> {
        self.run.choice.map(|choice| choice.object)
    }

    /// The score its choice won by.
    #[must_use]
    pub fn score(&self) -> f64 {
        self.run.score
    }

    /// Whether its hold holds it still.
    #[must_use]
    pub fn is_held(&self) -> bool {
        self.run.held.is_some()
    }
}

/// `components.mind` as a scene writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MindDef {
    mind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    schedule: Option<String>,
}

impl TryFrom<MindDef> for Mind {
    type Error = String;

    fn try_from(def: MindDef) -> Result<Self, Self::Error> {
        if def.mind.is_empty() {
            return Err("mind: a `minds` entry's ID".into());
        }
        if def.schedule.as_ref().is_some_and(String::is_empty) {
            return Err("schedule: a `schedules` entry's ID".into());
        }
        Ok(Self {
            entry: def.mind,
            schedule: def.schedule,
            run: Run::default(),
        })
    }
}

impl From<Mind> for MindDef {
    fn from(mind: Mind) -> Self {
        Self {
            mind: mind.entry,
            schedule: mind.schedule,
        }
    }
}

impl Inspectable for Mind {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        vec![
            ("mind", self.entry.clone()),
            (
                "behaviour",
                self.run.behaviour.clone().unwrap_or_else(|| "none".into()),
            ),
            ("step", self.run.step.to_string()),
            ("recheck", format!("{:.1}s", self.run.recheck_in.max(0.0))),
        ]
    }
}

/// The `mind` component's load check: its entry there, and its schedule
/// when the World knows schedules.
fn check_mind(mind: &Mind, world: &World) -> Result<(), MissingAsset> {
    let Some(data) = world.get_resource::<DataRegistry>() else {
        return Ok(());
    };
    if data.get::<MindEntry>(&mind.entry).is_none() {
        return Err(MissingAsset::new(
            "mind",
            "minds entry",
            mind.entry.as_str(),
        ));
    }
    if let Some(schedule) = &mind.schedule
        && data.contains_kind("schedules")
        && data
            .get::<crate::sim::residents::DaySchedule>(schedule)
            .is_none()
    {
        return Err(MissingAsset::new(
            "schedule",
            "schedules entry",
            schedule.as_str(),
        ));
    }
    Ok(())
}

/// The choices the minds make a step at most (redo 8.2's second plan), a
/// World resource [`MindPlugin`] inserts: the due beyond it wait, oldest
/// first.
///
/// # Examples
///
/// ```
/// use tungsten_kit::MindBudget;
///
/// assert_eq!(MindBudget::default().choices(), 32);
/// assert_eq!(MindBudget::new(4).choices(), 4);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MindBudget {
    choices: u32,
}

impl MindBudget {
    /// A budget of `choices` a step.
    ///
    /// # Panics
    ///
    /// When `choices` is 0.
    #[must_use]
    #[track_caller]
    pub fn new(choices: u32) -> Self {
        assert!(choices > 0, "MindBudget::new: choices must be above 0");
        Self { choices }
    }

    /// The choices a step serves.
    #[must_use]
    pub fn choices(&self) -> u32 {
        self.choices
    }
}

impl Default for MindBudget {
    fn default() -> Self {
        Self {
            choices: DEFAULT_CHOICES,
        }
    }
}

/// What the minds did, counted since the resource was made: a resource
/// [`MindPlugin`] inserts, for a game's meters and the benches' guards.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MindCounts {
    pub(crate) choices: u64,
    pub(crate) started: u64,
    pub(crate) ended: u64,
    pub(crate) aborted: u64,
    pub(crate) lost: u64,
}

impl MindCounts {
    /// The choices made.
    #[must_use]
    pub fn choices(&self) -> u64 {
        self.choices
    }

    /// The behaviours started.
    #[must_use]
    pub fn started(&self) -> u64 {
        self.started
    }

    /// The behaviours run to their end.
    #[must_use]
    pub fn ended(&self) -> u64 {
        self.ended
    }

    /// The behaviours aborted: a step failed, the holder or its place
    /// left, its `when` failed, or a recheck switched.
    #[must_use]
    pub fn aborted(&self) -> u64 {
        self.aborted
    }

    /// The cover places lost: their footprint blocked or their cover
    /// broken or walked round (redo 8.2's §2.7), each also an abort.
    #[must_use]
    pub fn lost(&self) -> u64 {
        self.lost
    }
}

/// Makes `entity`'s mind choose at its next [`THINK`] pass (redo 8.2's
/// second plan): a recheck when a behaviour runs, inertia kept, else a
/// choice; a meeting's host or a hauler with cargo, which skip their timed
/// rechecks, choose anew, ending the hosting or laying the cargo where the
/// hauler stands. False without a mind.
pub fn rethink(world: &mut World, entity: Entity) -> bool {
    let Some(mind) = world.get_mut::<Mind>(entity) else {
        return false;
    };
    mind.run.due = true;
    true
}

/// `entity`'s mind entry.
pub(crate) fn entry_of<'w>(world: &'w World, mind: &Mind) -> Option<&'w MindEntry> {
    world
        .get_resource::<DataRegistry>()?
        .get::<MindEntry>(&mind.entry)
}

/// Why a mind writes nothing: beside an action input, a platformer
/// controller with no walker or a steering that is on.
pub(crate) fn refused(world: &World, entity: Entity) -> Option<&'static str> {
    if world.has::<ActionInput>(entity) {
        Some("beside an action_input, which drives its intent; it chooses nothing")
    } else if world.has::<PlatformerController>(entity) && !world.has::<Walker>(entity) {
        Some("beside a platformer_controller with no walker to drive it; it chooses nothing")
    } else if world.get::<Steering>(entity).is_some_and(Steering::is_on) {
        Some("beside a steering that is on, which its mover follows; it chooses nothing")
    } else {
        None
    }
}

/// Whether `entity`'s tags pass its entry's `hold`.
pub(crate) fn holds(world: &World, entity: Entity, entry: &MindEntry) -> bool {
    entry
        .hold
        .as_ref()
        .is_some_and(|hold| hold.matches(world.get::<Tags>(entity)))
}

/// A recheck's interval for `entity`: `near` with a body in the near band,
/// `far` without a body or in the far band (8.14's level of detail).
pub(crate) fn tier(world: &World, entity: Entity, entry: &MindEntry) -> f32 {
    if world.has::<RigidBody>(entity) && ai_band(world, entity) == AiBand::Near {
        entry.recheck.near
    } else {
        entry.recheck.far
    }
}

/// One consideration's reading of a candidate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Reading {
    /// The input's raw value.
    pub(crate) raw: f64,
    /// Through the curve, or clamped, to `[0, 1]`.
    pub(crate) curved: f64,
    /// Compensated for the count that applies.
    pub(crate) compensated: f64,
}

/// A candidate's scoring: each consideration's reading in the mind's
/// order, none where its `with` failed the candidate or a zero before it
/// ended the product.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Scored {
    pub(crate) read: [Option<Reading>; MOST_CONSIDERATIONS],
    /// The considerations whose `with` passes, by bit.
    pub(crate) applies: u16,
    pub(crate) product: f64,
}

/// One candidate of a choice.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Candidate {
    pub(crate) choice: Choice,
    /// The spot it scores: its held place's, else its lowest free one's.
    pub(crate) spot: Vec2,
    /// It has a place free for the holder.
    pub(crate) free: bool,
    pub(crate) scored: Scored,
    pub(crate) weight: f64,
    pub(crate) score: f64,
    /// It is the holder's current choice.
    pub(crate) current: bool,
}

/// What a choice reads of its holder, once a choice.
pub(crate) struct Scorer<'w> {
    pub(crate) world: &'w World,
    pub(crate) holder: Entity,
    pub(crate) entry: &'w MindEntry,
    pub(crate) centre: Vec2,
    data: &'w DataRegistry,
    stats: Option<&'w Stats>,
    sim: Option<&'w SimState>,
    tags: Option<&'w Tags>,
    /// The world time, with a clock.
    now: Option<u64>,
    /// The schedule's block now: its activity and factor.
    block: Option<(&'w str, f32)>,
    /// Its threat (redo 8.2's §2.7).
    pub(crate) threat: Option<Threat>,
    /// Its threat table, for `threat_level` (8.14's second plan).
    table: Option<&'w ThreatTable>,
    /// Where its flank's line starts: its squad's centre, else the
    /// holder's.
    pub(crate) line: Vec2,
    /// Its grid as last built and its footprint there, for a mind that
    /// reads cover.
    grid: Option<(&'w Grid, u8)>,
}

impl<'w> Scorer<'w> {
    /// The scorer for `holder` at `centre`, or `None` without data.
    pub(crate) fn new(
        world: &'w World,
        holder: Entity,
        mind: &'w Mind,
        entry: &'w MindEntry,
        centre: Vec2,
    ) -> Option<Self> {
        let data = world.get_resource::<DataRegistry>()?;
        let now = world.get_resource::<SimClock>().map(SimClock::now);
        let block = match (&mind.schedule, now) {
            (Some(schedule), Some(now)) => {
                block_at(world, schedule, now).map(|block| (block.activity(), block.factor()))
            }
            _ => None,
        };
        Some(Self {
            world,
            holder,
            entry,
            centre,
            data,
            stats: world.get::<Stats>(holder),
            sim: world.get::<SimState>(holder),
            tags: world.get::<Tags>(holder),
            now,
            block,
            threat: threat_of(world, holder, entry),
            table: world.get::<ThreatTable>(holder),
            line: super::squad::squad_of(world, holder)
                .map_or(centre, super::squad::SquadBoard::centre),
            grid: (reads_cover(entry) && !side_on(world, holder))
                .then(|| grid_of(world, holder, centre))
                .flatten(),
        })
    }

    /// The holder's level of need `need`: its span's at the world time
    /// when its sim state simulates it, else its stats' value.
    fn level(&self, need: &str) -> Option<f64> {
        level_of(self.sim, self.stats, need, self.now)
    }

    /// `min(1, Σ satisfies × urgency × satisfaction)` for `advert` on
    /// `object` at `spot`: each need's satisfaction the holder's taste for
    /// it there (redo 8.9's second part, §2.3), 1 without the stat.
    pub(crate) fn benefit(&self, advert: &Advert, object: Entity, spot: Vec2) -> f64 {
        let mut sum = 0.0;
        for (need, amount) in advert.satisfies() {
            let (Some(level), Some(urgency)) = (self.level(need), urgency_of(self.world, need))
            else {
                continue;
            };
            let urgency = f64::from(urgency.at(level as f32)).clamp(0.0, 1.0);
            sum += f64::from(amount) * urgency * self.satisfaction(advert, object, spot, need);
        }
        sum.min(1.0)
    }

    /// The holder's satisfaction from need `need` met by `advert` on
    /// `object` at `spot`: its `satisfaction` stat read in the candidate's
    /// context, as its weight is, and the need's tag `need.<name>`, over a
    /// base of 1 and at least 0; 1, building no context, for an entry
    /// without the field or a holder without the stat.
    fn satisfaction(&self, advert: &Advert, object: Entity, spot: Vec2, need: &str) -> f64 {
        let (Some(stat), Some(stats)) = (self.entry.satisfaction.as_deref(), self.stats) else {
            return 1.0;
        };
        let id = StatId::of(stat);
        if stats.base_id(id).is_none() && !stats.has_lines_id(id) {
            return 1.0;
        }
        let (min, max) = stats
            .bounds_id(id)
            .or_else(|| bounds_of(self.world, stat))
            .unwrap_or((f32::NEG_INFINITY, f32::INFINITY));
        // Below 0 reads 0: a distaste for one need takes nothing from
        // another's.
        with_need_tag(need, |tag| {
            self.in_context_with(advert, object, spot, Some(tag), |read| {
                f64::from(stats.sums_id_or(id, read, 1.0).value(min, max)).max(0.0)
            })
        })
    }

    /// The input `input`'s raw value for a candidate of `advert` on
    /// `object`.
    fn raw(&self, input: &Input, advert: &Advert, object: Entity, free: bool, spot: Vec2) -> f64 {
        match input {
            Input::Available => f64::from(u8::from(free)),
            Input::Schedule => schedule_read(self.block, advert.tags()),
            Input::Stat(stat) => self
                .stats
                .and_then(|stats| stats.get(stat))
                .map_or(0.0, f64::from),
            Input::Benefit => self.benefit(advert, object, spot),
            Input::Distance => f64::from(self.centre.distance(spot)),
            Input::Threat => self
                .threat
                .map_or(f64::INFINITY, |threat| f64::from(threat.age)),
            Input::Cover => match (self.threat, self.grid) {
                (Some(threat), Some((grid, k))) => {
                    let (col, row) = grid.col_row(grid.footprint_at(spot, k));
                    let square = Square {
                        col: u16::try_from(col).unwrap_or(u16::MAX),
                        row: u16::try_from(row).unwrap_or(u16::MAX),
                        k,
                    };
                    f64::from(u8::from(covered(grid, square, threat.point)))
                }
                // A side view's, with no grid (redo 8.4): the line from the
                // spot to the threat meets a tile or the advert's object.
                (Some(threat), None) => {
                    f64::from(u8::from(shielded(self.world, object, spot, threat.point)))
                }
                _ => 0.0,
            },
            Input::Flank => self
                .threat
                .map_or(0.0, |threat| angle_at(threat.point, self.line, spot)),
            Input::Range => self.threat.map_or(f64::INFINITY, |threat| {
                f64::from(spot.distance(threat.point))
            }),
            Input::Influence(layer) => f64::from(level_at(self.world, layer, spot)),
            Input::Stance(stances) => f64::from(u8::from(stances.has(stance(
                self.world,
                self.holder,
                object,
            )))),
            Input::Opinion => f64::from(opinion(self.world, self.holder, object)),
            Input::ThreatLevel => self
                .table
                .map_or(0.0, |table| f64::from(table.share(object))),
            Input::Witnessed(filter) => {
                f64::from(u8::from(witnessed(self.world, self.holder, object, filter)))
            }
        }
    }

    /// Scores `advert` on `object`, tagged `object_tags`: `None` when no
    /// consideration applies to it.
    pub(crate) fn score(
        &self,
        advert: &Advert,
        object: Entity,
        object_tags: Option<&Tags>,
        free: bool,
        spot: Vec2,
    ) -> Option<Scored> {
        let considerations = &self.entry.considerations;
        scored_with(
            considerations.len(),
            &self.entry.order,
            |i| passes(considerations[i].with.as_ref(), advert.tags(), object_tags),
            |i| {
                let consideration = &considerations[i];
                let raw = self.raw(&consideration.input, advert, object, free, spot);
                let curve = consideration
                    .curve
                    .as_ref()
                    .and_then(|curve| curve.resolve(self.data));
                (raw, through(curve, raw))
            },
        )
    }

    /// The holder's weight for a candidate of `advert` on `object` at
    /// `spot`: its weight stat read with the advert's tags, the object's
    /// and the space's at the spot as the context and its own for `while`;
    /// a base of 1 without the stat.
    pub(crate) fn weight(&self, advert: &Advert, object: Entity, spot: Vec2) -> f64 {
        let Some(stats) = self.stats else {
            return 1.0;
        };
        let id = StatId::of(&self.entry.weight);
        let (min, max) = stats
            .bounds_id(id)
            .or_else(|| bounds_of(self.world, &self.entry.weight))
            .unwrap_or((f32::NEG_INFINITY, f32::INFINITY));
        self.in_context(advert, object, spot, |read| {
            f64::from(stats.sums_id_or(id, read, 1.0).value(min, max))
        })
    }

    /// The weight stat's lines as a candidate's read meets them, for
    /// `explain`.
    pub(crate) fn weight_lines(
        &self,
        advert: &Advert,
        object: Entity,
        spot: Vec2,
    ) -> Vec<LineRecord> {
        let Some(stats) = self.stats else {
            return Vec::new();
        };
        self.in_context(advert, object, spot, |read| {
            lines_of(stats, read, self.tags, &self.entry.weight)
        })
    }

    /// `read` of a candidate's context: the advert's tags, the object's and
    /// the space's at the spot, the holder's own for `while`.
    fn in_context<T>(
        &self,
        advert: &Advert,
        object: Entity,
        spot: Vec2,
        read: impl FnOnce(&Read<'_>) -> T,
    ) -> T {
        self.in_context_with(advert, object, spot, None, read)
    }

    /// [`in_context`](Self::in_context) with one name more in the context,
    /// when given: a need's tag.
    fn in_context_with<T>(
        &self,
        advert: &Advert,
        object: Entity,
        spot: Vec2,
        name: Option<&str>,
        read: impl FnOnce(&Read<'_>) -> T,
    ) -> T {
        let object_tags = self.world.get::<Tags>(object);
        let space_tags = space_at(self.world, spot).and_then(|space| self.world.get::<Tags>(space));
        let (context, sets) = context_of(advert.tags(), object_tags, space_tags, name);
        read(&Read::new(&context[..sets]).holder(self.tags))
    }
}

/// The holder's level of need `need` at world time `now`: its span's when
/// its sim state `sim` simulates it, else its stats' value.
fn level_of(
    sim: Option<&SimState>,
    stats: Option<&Stats>,
    need: &str,
    now: Option<u64>,
) -> Option<f64> {
    if let (Some(sim), Some(now)) = (sim, now)
        && let Some(value) = sim.value(need, now)
    {
        return Some(value);
    }
    stats?.get(need).map(f64::from)
}

/// Whether consideration `with` passes a candidate of an advert tagged
/// `advert_tags` on an object tagged `object_tags`.
fn passes(with: Option<&TagFilter>, advert_tags: &[String], object_tags: Option<&Tags>) -> bool {
    with.is_none_or(|filter| {
        filter.matches_by(|tag| {
            advert_tags.iter().any(|held| covers(held, tag))
                || object_tags.is_some_and(|tags| tags.has(tag))
        })
    })
}

/// What `schedule` reads of an advert tagged `advert_tags` in the block
/// `block`, its activity and factor: 1 for its activity, else its factor;
/// 1 without a block.
fn schedule_read(block: Option<(&str, f32)>, advert_tags: &[String]) -> f64 {
    match block {
        None => 1.0,
        Some((activity, factor)) => {
            let serves = activity == "any"
                || advert_tags.iter().any(|tag| {
                    tag.strip_prefix("activity.")
                        .is_some_and(|name| name == activity)
                });
            if serves { 1.0 } else { f64::from(factor) }
        }
    }
}

/// `raw` through `curve`, else as it is, clamped to `[0, 1]`.
fn through(curve: Option<&Curve>, raw: f64) -> f64 {
    match curve {
        Some(curve) => f64::from(curve.at(raw as f32)),
        None => raw,
    }
    .clamp(0.0, 1.0)
}

/// A candidate's scoring from its `count` considerations: those `passes`
/// lets apply, each read by `reading` (its raw value and its curved one)
/// in the cheap-first `order` and compensated for how many apply, a zero
/// ending the product; `None` when none applies.
fn scored_with(
    count: usize,
    order: &[u8],
    passes: impl Fn(usize) -> bool,
    mut reading: impl FnMut(usize) -> (f64, f64),
) -> Option<Scored> {
    let mut applies = 0_u16;
    for i in 0..count {
        if passes(i) {
            applies |= 1 << i;
        }
    }
    let applied = applies.count_ones();
    if applied == 0 {
        return None;
    }
    let share = 1.0 - 1.0 / f64::from(applied);
    let mut scored = Scored {
        read: [None; MOST_CONSIDERATIONS],
        applies,
        product: 1.0,
    };
    for &i in order {
        let i = usize::from(i);
        if applies & (1 << i) == 0 {
            continue;
        }
        let (raw, curved) = reading(i);
        let compensated = curved + (1.0 - curved) * share * curved;
        scored.read[i] = Some(Reading {
            raw,
            curved,
            compensated,
        });
        scored.product *= compensated;
        if compensated == 0.0 {
            scored.product = 0.0;
            break;
        }
    }
    Some(scored)
}

/// A candidate's context: the advert's tags, the object's and the space's
/// at its spot, and one name more when given, a need's tag; the sets and
/// how many there are.
fn context_of<'a>(
    advert_tags: &'a [String],
    object_tags: Option<&'a Tags>,
    space_tags: Option<&'a Tags>,
    name: Option<&'a str>,
) -> ([TagSet<'a>; 4], usize) {
    let mut context = [TagSet::Names(advert_tags); 4];
    let mut sets = 1;
    for tags in [object_tags, space_tags].into_iter().flatten() {
        context[sets] = TagSet::Tags(tags);
        sets += 1;
    }
    if let Some(name) = name {
        context[sets] = TagSet::Name(name);
        sets += 1;
    }
    (context, sets)
}

/// Calls `read` with the tag `need.<need>`, built in a buffer on the stack,
/// so a satisfaction's read allocates nothing; a need's name past the
/// buffer builds its tag in a `String`.
fn with_need_tag<R>(need: &str, read: impl FnOnce(&str) -> R) -> R {
    const PREFIX: &[u8] = b"need.";
    let mut buffer = [0_u8; 96];
    let len = PREFIX.len() + need.len();
    if len <= buffer.len() {
        buffer[..PREFIX.len()].copy_from_slice(PREFIX);
        buffer[PREFIX.len()..len].copy_from_slice(need.as_bytes());
        // Two whole UTF-8 strings joined: always valid.
        if let Ok(tag) = std::str::from_utf8(&buffer[..len]) {
            return read(tag);
        }
    }
    read(&format!("need.{need}"))
}

/// The smart objects within reach of a choice, by the kit's step order:
/// each object and its anchor.
pub(crate) fn objects_in_order(world: &World, out: &mut Vec<(Entity, Vec2, (bool, u64))>) {
    out.clear();
    if !world.has_any::<SmartObject>() {
        return;
    }
    let order = order_of(world);
    out.extend(
        world
            .query::<(Entity, &SmartObject)>()
            .filter(|&(object, _)| !leaving(world, object))
            .filter_map(|(object, _)| Some((object, anchor_of(world, object)?, order.key(object)))),
    );
    out.sort_by_key(|&(.., key)| key);
}

/// Every candidate of `scorer`'s holder among `objects`, scored, its
/// current choice `current` marked: each advert within the search whose
/// behaviour is known, whose `when` holds and that has not failed it of
/// late, a full one only when the mind lists `available`.
pub(crate) fn candidates(
    scorer: &Scorer<'_>,
    objects: &[(Entity, Vec2, (bool, u64))],
    current: Option<Choice>,
    failed: &[(Choice, f32)],
    out: &mut Vec<Candidate>,
) {
    out.clear();
    let world = scorer.world;
    let holder = scorer.holder;
    let reservations = world.get_resource::<Reservations>();
    let held = reservations.and_then(|reservations| reservations.of(holder).copied());
    let lists_available = lists_available(scorer.entry);
    let search = scorer.entry.search;
    for &(object, anchor, _) in objects {
        if object == holder || anchor.distance(scorer.centre) > search {
            continue;
        }
        let Some(smart) = world.get::<SmartObject>(object) else {
            continue;
        };
        let object_tags = world.get::<Tags>(object);
        for (index, advert) in smart.adverts().iter().enumerate() {
            let Ok(index) = u16::try_from(index) else {
                break;
            };
            let choice = Choice::advert(object, index);
            if failed.iter().any(|(gone, _)| *gone == choice)
                || scorer.data.get::<Behaviour>(advert.behaviour()).is_none()
            {
                continue;
            }
            let place = (reservations, held, lists_available);
            let Some((free, spot)) = place_for(world, holder, object, index, advert, place) else {
                continue;
            };
            let Some(scored) = scorer.score(advert, object, object_tags, free, spot) else {
                continue;
            };
            let weight = if scored.product > 0.0 {
                scorer.weight(advert, object, spot)
            } else {
                0.0
            };
            out.push(Candidate {
                choice,
                spot,
                free,
                scored,
                weight,
                score: weight * scored.product,
                current: current == Some(choice),
            });
        }
    }
    cover_candidates(scorer, current, failed, out);
}

/// Whether `entry` lists `available`, so a full advert stays a candidate.
fn lists_available(entry: &MindEntry) -> bool {
    entry
        .considerations
        .iter()
        .any(|consideration| consideration.input == Input::Available)
}

/// The reservations, the holder's own place and whether its mind lists
/// `available`, as [`place_for`] reads them.
type PlaceReads<'w> = (Option<&'w Reservations>, Option<Held>, bool);

/// `object`'s advert `advert`, at `index`, as `holder`'s candidate: whether
/// a place is free for it and the spot it scores, its held place's, else
/// its lowest free one's; none when the advert is not offered to it, or
/// is full and its mind does not list `available`, or has no spot.
fn place_for(
    world: &World,
    holder: Entity,
    object: Entity,
    index: u16,
    advert: &Advert,
    (reservations, held, lists_available): PlaceReads<'_>,
) -> Option<(bool, Vec2)> {
    if !advert.offered(world, object, holder) {
        return None;
    }
    let mine = held.filter(|held| held.object == object && held.advert == index);
    let place = match mine {
        Some(held) => Some(held.place),
        None => reservations.and_then(|reservations| {
            reservations.free_place(object, index, advert.capacity(), holder)
        }),
    };
    // A meeting's advert reads as full while either side is in another
    // (redo 8.14's second plan, §2.5); a stock that a use would leave under
    // its minimum, as full to all but its holder, whose use drew it or
    // fails at its step (redo 8.9's second part, §2.3).
    let free = place.is_some()
        && (advert.meet().is_none()
            || reservations
                .is_some_and(|reservations| meetings::open(reservations, object, index, holder)))
        && (mine.is_some()
            || advert
                .stock()
                .is_none_or(|stock| super::smart::stocked(world, object, stock)));
    if !free && !lists_available {
        return None;
    }
    let spot = spot_of(world, object, advert, place.unwrap_or(0), holder)?;
    Some((free, spot))
}

/// A mind's entry as abstract mode's owned score reads it (redo 8.9's
/// second part, §2.10): each consideration's input, its curve resolved
/// and its `with`; the cheap-first order; the weight stat and the
/// satisfaction stat, each with its declared bounds; whether it lists
/// `available`.
struct OwnedEntry {
    mind: String,
    considerations: Vec<(Input, Option<Curve>, Option<TagFilter>)>,
    order: Vec<u8>,
    weight: (StatId, Option<(f32, f32)>),
    satisfaction: Option<(StatId, Option<(f32, f32)>)>,
    lists_available: bool,
}

/// A choosing holder as the owned score reads it: its entry's place, its
/// stats and tags, its block's activity and factor, and each need its
/// candidates satisfy with its urgency at the decision time (none without
/// a level or an urgency curve).
struct OwnedHolder {
    entity: Entity,
    entry: usize,
    stats: Option<Stats>,
    tags: Option<Tags>,
    block: Option<(String, f32)>,
    urgencies: Vec<(String, Option<f64>)>,
}

/// An advert as the owned score reads it: its tags and what it satisfies.
struct OwnedAdvert {
    tags: Vec<String>,
    satisfies: Vec<(String, f32)>,
}

/// A candidate of a choice at a decision time: its choice, its spot and
/// whether a place is free; its holder, its advert and its object's and
/// space's tags by their places in the input.
#[derive(Debug, Clone, Copy)]
pub(crate) struct OwnedCandidate {
    pub(crate) choice: Choice,
    pub(crate) spot: Vec2,
    pub(crate) free: bool,
    holder: u32,
    advert: u32,
    object_tags: Option<u32>,
    space: Option<Entity>,
    space_tags: Option<u32>,
}

/// Abstract mode's choices at one decision time (redo 8.9's second part,
/// §2.10): each choosing holder's reads and each candidate's context,
/// owned, so [`score_range`] reads no World and the system workers map
/// it. Each holder's candidates lie together, in [`candidates`]' order.
#[derive(Default)]
pub(crate) struct OwnedChoices {
    entries: Vec<OwnedEntry>,
    holders: Vec<OwnedHolder>,
    adverts: Vec<OwnedAdvert>,
    tags: Vec<Tags>,
    pub(crate) candidates: Vec<OwnedCandidate>,
    /// Each gathered holder's candidates.
    pub(crate) ranges: Vec<Range<usize>>,
    /// The adverts and the entities' tags gathered, by their places.
    advert_at: FastMap<(Entity, u16), u32>,
    tags_at: FastMap<Entity, Option<u32>>,
}

impl OwnedChoices {
    /// Empties the input, keeping its allocations.
    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.holders.clear();
        self.adverts.clear();
        self.tags.clear();
        self.candidates.clear();
        self.ranges.clear();
        self.advert_at.clear();
        self.tags_at.clear();
    }

    /// Gathers `holder`'s choice at world time `at`, its search centred on
    /// `centre`, among `objects`: its reads and its candidates as
    /// [`candidates`] lists them with no current choice and none failed.
    /// Its place among the gathered holders; none without data.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn gather(
        &mut self,
        world: &World,
        holder: Entity,
        mind: &Mind,
        entry: &MindEntry,
        centre: Vec2,
        at: u64,
        objects: &[(Entity, Vec2, (bool, u64))],
    ) -> Option<usize> {
        let data = world.get_resource::<DataRegistry>()?;
        let owned = self.entry_index(world, data, mind.mind(), entry);
        let sim = world.get::<SimState>(holder);
        let stats = world.get::<Stats>(holder);
        let reservations = world.get_resource::<Reservations>();
        let held = reservations.and_then(|reservations| reservations.of(holder).copied());
        let place = (reservations, held, self.entries[owned].lists_available);
        let slot = self.holders.len();
        let start = self.candidates.len();
        let mut urgencies: Vec<(String, Option<f64>)> = Vec::new();
        for &(object, anchor, _) in objects {
            if object == holder || anchor.distance(centre) > entry.search {
                continue;
            }
            let Some(smart) = world.get::<SmartObject>(object) else {
                continue;
            };
            for (index, advert) in smart.adverts().iter().enumerate() {
                let Ok(index) = u16::try_from(index) else {
                    break;
                };
                if data.get::<Behaviour>(advert.behaviour()).is_none() {
                    continue;
                }
                let Some((free, spot)) = place_for(world, holder, object, index, advert, place)
                else {
                    continue;
                };
                for (need, _) in advert.satisfies() {
                    if !urgencies.iter().any(|(held, _)| held == need) {
                        let urgency = level_of(sim, stats, need, Some(at))
                            .zip(urgency_of(world, need))
                            .map(|(level, curve)| {
                                f64::from(curve.at(level as f32)).clamp(0.0, 1.0)
                            });
                        urgencies.push((need.to_owned(), urgency));
                    }
                }
                let space = space_at(world, spot);
                let candidate = OwnedCandidate {
                    choice: Choice::advert(object, index),
                    spot,
                    free,
                    holder: slot as u32,
                    advert: self.advert_index(object, index, advert),
                    object_tags: self.tags_index(world, object),
                    space,
                    space_tags: space.and_then(|space| self.tags_index(world, space)),
                };
                self.candidates.push(candidate);
            }
        }
        let block = mind
            .schedule
            .as_deref()
            .and_then(|schedule| block_at(world, schedule, at))
            .map(|block| (block.activity().to_owned(), block.factor()));
        self.holders.push(OwnedHolder {
            entity: holder,
            entry: owned,
            stats: stats.cloned(),
            tags: world.get::<Tags>(holder).cloned(),
            block,
            urgencies,
        });
        self.ranges.push(start..self.candidates.len());
        Some(slot)
    }

    /// Candidate `at`, scored `score`, read again against the World now
    /// (§2.10): an earlier commit at its decision time reserved a place on
    /// its object or drew its stock, or its object committed. The same
    /// score while its place is as free and its spot the same, else scored
    /// again here; none when it is a candidate no more.
    pub(crate) fn rescore(&mut self, world: &World, at: usize, score: Option<f64>) -> Option<f64> {
        let candidate = self.candidates[at];
        let holder = &self.holders[candidate.holder as usize];
        let entity = holder.entity;
        let lists_available = self.entries[holder.entry].lists_available;
        let (object, index) = (candidate.choice.object, candidate.choice.advert);
        let advert = world
            .get::<SmartObject>(object)?
            .adverts()
            .get(usize::from(index))?;
        let reservations = world.get_resource::<Reservations>();
        let held = reservations.and_then(|reservations| reservations.of(entity).copied());
        let place = (reservations, held, lists_available);
        let (free, spot) = place_for(world, entity, object, index, advert, place)?;
        if free == candidate.free && spot == candidate.spot {
            return score;
        }
        let space = space_at(world, spot);
        let space_tags = if space == candidate.space {
            candidate.space_tags
        } else {
            space.and_then(|space| self.tags_index(world, space))
        };
        self.candidates[at] = OwnedCandidate {
            spot,
            free,
            space,
            space_tags,
            ..candidate
        };
        score_owned(self, at)
    }

    /// The place of the entry of mind `mind`, gathered at its first holder.
    fn entry_index(
        &mut self,
        world: &World,
        data: &DataRegistry,
        mind: &str,
        entry: &MindEntry,
    ) -> usize {
        if let Some(at) = self.entries.iter().position(|owned| owned.mind == mind) {
            return at;
        }
        let considerations = entry
            .considerations
            .iter()
            .map(|consideration| {
                let curve = consideration
                    .curve
                    .as_ref()
                    .and_then(|curve| curve.resolve(data))
                    .cloned();
                (
                    consideration.input.clone(),
                    curve,
                    consideration.with.clone(),
                )
            })
            .collect();
        self.entries.push(OwnedEntry {
            mind: mind.to_owned(),
            considerations,
            order: entry.order.clone(),
            weight: (StatId::of(&entry.weight), bounds_of(world, &entry.weight)),
            satisfaction: entry
                .satisfaction
                .as_deref()
                .map(|stat| (StatId::of(stat), bounds_of(world, stat))),
            lists_available: lists_available(entry),
        });
        self.entries.len() - 1
    }

    /// The place of `object`'s advert `advert`, at `index`.
    fn advert_index(&mut self, object: Entity, index: u16, advert: &Advert) -> u32 {
        let adverts = &mut self.adverts;
        *self.advert_at.entry((object, index)).or_insert_with(|| {
            adverts.push(OwnedAdvert {
                tags: advert.tags().to_vec(),
                satisfies: advert
                    .satisfies()
                    .map(|(need, amount)| (need.to_owned(), amount))
                    .collect(),
            });
            (adverts.len() - 1) as u32
        })
    }

    /// The place of `entity`'s tags; none without them.
    fn tags_index(&mut self, world: &World, entity: Entity) -> Option<u32> {
        let tags = &mut self.tags;
        *self.tags_at.entry(entity).or_insert_with(|| {
            let held = world.get::<Tags>(entity)?;
            tags.push(held.clone());
            Some((tags.len() - 1) as u32)
        })
    }
}

/// Scores candidate `at` of `input` as abstract mode reads it (Q17):
/// `available`, `schedule`, `stat` and `benefit` read, every other input
/// 1, so a choice reads no position or other character; its weight times
/// its product, `None` when no consideration applies to it.
fn score_owned(input: &OwnedChoices, at: usize) -> Option<f64> {
    let candidate = &input.candidates[at];
    let holder = &input.holders[candidate.holder as usize];
    let entry = &input.entries[holder.entry];
    let advert = &input.adverts[candidate.advert as usize];
    let object_tags = candidate.object_tags.map(|i| &input.tags[i as usize]);
    let space_tags = candidate.space_tags.map(|i| &input.tags[i as usize]);
    let sets = (advert, object_tags, space_tags);
    let scored = scored_with(
        entry.considerations.len(),
        &entry.order,
        |i| {
            passes(
                entry.considerations[i].2.as_ref(),
                &advert.tags,
                object_tags,
            )
        },
        |i| {
            let (read, curve, _) = &entry.considerations[i];
            let raw = match read {
                Input::Available => f64::from(u8::from(candidate.free)),
                Input::Schedule => {
                    let block = holder.block.as_ref();
                    schedule_read(block.map(|(a, f)| (a.as_str(), *f)), &advert.tags)
                }
                Input::Stat(stat) => holder
                    .stats
                    .as_ref()
                    .and_then(|stats| stats.get(stat))
                    .map_or(0.0, f64::from),
                Input::Benefit => owned_benefit(holder, entry, sets),
                _ => return (1.0, 1.0),
            };
            (raw, through(curve.as_ref(), raw))
        },
    )?;
    let weight = if scored.product > 0.0 {
        owned_weight(holder, entry, sets)
    } else {
        0.0
    };
    Some(weight * scored.product)
}

/// A candidate's advert and its object's and space's tags, as the owned
/// score reads them.
type OwnedSets<'a> = (&'a OwnedAdvert, Option<&'a Tags>, Option<&'a Tags>);

/// [`Scorer::benefit`] of the owned input.
fn owned_benefit(holder: &OwnedHolder, entry: &OwnedEntry, sets: OwnedSets<'_>) -> f64 {
    let mut sum = 0.0;
    for (need, amount) in &sets.0.satisfies {
        let Some(urgency) = holder
            .urgencies
            .iter()
            .find(|(held, _)| held == need)
            .and_then(|&(_, urgency)| urgency)
        else {
            continue;
        };
        sum += f64::from(*amount) * urgency * owned_satisfaction(holder, entry, sets, need);
    }
    sum.min(1.0)
}

/// [`Scorer::satisfaction`] of the owned input.
fn owned_satisfaction(
    holder: &OwnedHolder,
    entry: &OwnedEntry,
    (advert, object_tags, space_tags): OwnedSets<'_>,
    need: &str,
) -> f64 {
    let (Some((id, declared)), Some(stats)) = (entry.satisfaction, holder.stats.as_ref()) else {
        return 1.0;
    };
    if stats.base_id(id).is_none() && !stats.has_lines_id(id) {
        return 1.0;
    }
    let (min, max) = stats
        .bounds_id(id)
        .or(declared)
        .unwrap_or((f32::NEG_INFINITY, f32::INFINITY));
    with_need_tag(need, |tag| {
        let (context, sets) = context_of(&advert.tags, object_tags, space_tags, Some(tag));
        let read = Read::new(&context[..sets]).holder(holder.tags.as_ref());
        f64::from(stats.sums_id_or(id, &read, 1.0).value(min, max)).max(0.0)
    })
}

/// [`Scorer::weight`] of the owned input.
fn owned_weight(
    holder: &OwnedHolder,
    entry: &OwnedEntry,
    (advert, object_tags, space_tags): OwnedSets<'_>,
) -> f64 {
    let Some(stats) = holder.stats.as_ref() else {
        return 1.0;
    };
    let (id, declared) = entry.weight;
    let (min, max) = stats
        .bounds_id(id)
        .or(declared)
        .unwrap_or((f32::NEG_INFINITY, f32::INFINITY));
    let (context, sets) = context_of(&advert.tags, object_tags, space_tags, None);
    let read = Read::new(&context[..sets]).holder(holder.tags.as_ref());
    f64::from(stats.sums_id_or(id, &read, 1.0).value(min, max))
}

/// Scores each candidate of `input[range]` into `out`, in index order:
/// abstract mode's map on the system workers (§2.10).
pub(crate) fn score_range(input: &OwnedChoices, range: Range<usize>, out: &mut Vec<Option<f64>>) {
    out.extend(range.map(|at| score_owned(input, at)));
}

/// The holder's cover points as candidates, each an advert of the mind's
/// template with one place: with a threat and a grid, the points within its
/// radius, nearest first, at most its `max`, past those whose square
/// another holder's held square shares a cell with.
fn cover_candidates(
    scorer: &Scorer<'_>,
    current: Option<Choice>,
    failed: &[(Choice, f32)],
    out: &mut Vec<Candidate>,
) {
    let (Some(cover), Some(threat), Some((grid, k))) =
        (&scorer.entry.cover, scorer.threat, scorer.grid)
    else {
        return;
    };
    let world = scorer.world;
    if scorer
        .data
        .get::<Behaviour>(cover.advert.behaviour())
        .is_none()
    {
        return;
    }
    let reservations = world.get_resource::<Reservations>();
    let mut found = Vec::new();
    points(
        grid,
        k,
        scorer.centre,
        threat.point,
        cover.radius,
        &mut found,
    );
    let mut taken = 0;
    for (_, square, spot) in found {
        if taken == cover.max {
            break;
        }
        if reservations.is_some_and(|reservations| {
            reservations.cover_taken(grid.placement, square, scorer.holder)
        }) {
            continue;
        }
        let choice = Choice {
            object: grid.placement,
            advert: COVER,
            square: Some(square),
        };
        if failed.iter().any(|(gone, _)| *gone == choice) {
            continue;
        }
        taken += 1;
        let Some(scored) = scorer.score(&cover.advert, grid.placement, None, true, spot) else {
            continue;
        };
        let weight = if scored.product > 0.0 {
            scorer.weight(&cover.advert, grid.placement, spot)
        } else {
            0.0
        };
        out.push(Candidate {
            choice,
            spot,
            free: true,
            scored,
            weight,
            score: weight * scored.product,
            current: current == Some(choice),
        });
    }
}

/// Whether `entry` reads the terrain's cover: a `cover` rule or a `cover`
/// input.
fn reads_cover(entry: &MindEntry) -> bool {
    entry.cover.is_some()
        || entry
            .considerations
            .iter()
            .any(|consideration| consideration.input == Input::Cover)
}

/// The angle in degrees at `at` between the lines to `from` and to `to`; 0
/// when either is a point.
pub(crate) fn angle_at(at: Vec2, from: Vec2, to: Vec2) -> f64 {
    let (a, b) = (from - at, to - at);
    if a.length_squared() <= f32::EPSILON || b.length_squared() <= f32::EPSILON {
        return 0.0;
    }
    f64::from(a.angle_to(b).abs().to_degrees())
}

/// The winner's order among `candidates`: by score with the current one's
/// inertia added, highest first; exact ties ordered by the keyed draw of
/// the holder's `key` and its choice count `count`, which moves no stream.
pub(crate) fn ranked(
    world: &World,
    candidates: &[Candidate],
    inertia: f32,
    key: u64,
    count: u64,
    out: &mut Vec<(usize, f64)>,
) -> Option<(f64, Option<f64>)> {
    out.clear();
    out.extend(candidates.iter().enumerate().map(|(at, candidate)| {
        let boost = if candidate.current && candidate.score > 0.0 {
            f64::from(inertia)
        } else {
            0.0
        };
        (at, candidate.score + boost)
    }));
    rank(world, key, count, out)
}

/// Orders `out`, each candidate's place and score, as [`ranked`] does:
/// highest first, equal scores in the candidates' order, exact ties at the
/// top by the keyed draw of `key` and `count`.
pub(crate) fn rank(
    world: &World,
    key: u64,
    count: u64,
    out: &mut [(usize, f64)],
) -> Option<(f64, Option<f64>)> {
    // Highest first; equal scores keep the candidates' order.
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    let best = out.first()?.1;
    let tied = out.iter().take_while(|(_, score)| *score == best).count();
    if tied > 1 {
        let seed = world
            .get_resource::<KitRng>()
            .map_or(KitRng::DEFAULT_SEED, KitRng::seed);
        let draw = keyed_unit(seed, key, count);
        let drawn = (draw * tied as f64) as usize;
        out[..tied].rotate_left(drawn.min(tied - 1));
        return Some((best, Some(draw)));
    }
    Some((best, None))
}

/// A test's switch (redo 8.14's second plan): partner searches scan every
/// object, the index unread, as the equivalence test compares.
#[cfg(test)]
pub(crate) struct ScanPartners;

/// Whether a test switched partner searches to the scan.
fn scanning(world: &World) -> bool {
    #[cfg(test)]
    {
        world.has_resource::<ScanPartners>()
    }
    #[cfg(not(test))]
    {
        let _ = world;
        false
    }
}

/// The think system's scratch lists, kept so a warm step allocates
/// nothing.
#[derive(Default)]
struct Thinker {
    minds: Vec<Entity>,
    /// The step's sort keys beside their entities, kept ([`Order::sort`]).
    keys: OrderKeys,
    /// The step's smart objects: the static ones while partner searches
    /// read the index, else every one.
    objects: Vec<(Entity, Vec2, (bool, u64))>,
    /// One choice's objects on members, found on the index, and its whole
    /// list merged by order key.
    members: Vec<(Entity, Vec2, (bool, u64))>,
    merged: Vec<(Entity, Vec2, (bool, u64))>,
    /// Whether the step's partner searches read the index.
    indexed: bool,
    candidates: Vec<Candidate>,
    ranked: Vec<(usize, f64)>,
    warned: HashSet<Entity>,
}

impl Thinker {
    fn run(&mut self, world: &mut World) {
        if !world.has_any::<Mind>() {
            return;
        }
        let dt = step_dt(world);
        if dt <= 0.0 {
            return;
        }
        if !world.has_resource::<AiQueue>() {
            // Its plugin's queue gone: one of its own, so due minds wait.
            world.insert_resource(AiQueue::default());
        }
        let order = order_of(world);
        self.minds.clear();
        self.minds
            .extend(world.query::<(Entity, &Mind)>().map(|(entity, _)| entity));
        order.sort(&mut self.minds, &mut self.keys);
        Stopped::of(world).drop_from(&mut self.minds);
        for at in 0..self.minds.len() {
            let entity = self.minds[at];
            if let Some(why) = refused(world, entity) {
                if self.warned.insert(entity) {
                    log::warn!("Mind on {entity:?}: {why}");
                }
                continue;
            }
            let mind = world.get::<Mind>(entity).expect("queried");
            let Some(entry) = entry_of(world, mind) else {
                if self.warned.insert(entity) {
                    log::warn!("Mind on {entity:?}: no `minds` entry `{}`", mind.entry);
                }
                continue;
            };
            if holds(world, entity, entry) || leaving(world, entity) {
                continue;
            }
            let carrying = world.has::<Hauling>(entity);
            let mind = world.get_mut::<Mind>(entity).expect("queried");
            let run = &mut mind.run;
            run.recheck_in -= dt;
            run.failed.retain_mut(|(_, left)| {
                *left -= dt;
                *left > 0.0
            });
            // A host keeps its meeting (§2.5) and a hauler its cargo (redo
            // 8.9's second part, §2.4): no timed recheck while either runs;
            // a `rethink` still chooses, ending it.
            let keeps = run.behaviour.is_some()
                && (carrying
                    || run
                        .choice
                        .is_some_and(|choice| choice.advert == MEET && choice.square.is_none()));
            if (run.due || (!keeps && run.recheck_in <= 0.0)) && !run.queued {
                run.queued = true;
                let key = order_of(world).key(entity);
                if let Some(queue) = world.get_resource_mut::<AiQueue>() {
                    queue.push(AiWork::Choice, entity, key);
                }
            }
        }
        let budget = world
            .get_resource::<MindBudget>()
            .copied()
            .unwrap_or_default()
            .choices();
        let Some(allowance) = world.get_resource::<AiQueue>().map(|queue| {
            queue
                .allowance(AiWork::Choice, Some(budget))
                .unwrap_or(budget)
        }) else {
            return;
        };
        order_lane(world, AiWork::Choice);
        let mut served = 0;
        let mut gathered = false;
        while served < allowance {
            let Some(entity) = world.resource_mut::<AiQueue>().pop(AiWork::Choice) else {
                break;
            };
            let Some(mind) = world.get::<Mind>(entity) else {
                continue;
            };
            if !mind.run.queued {
                continue;
            }
            if !gathered {
                self.gather(world);
                gathered = true;
            }
            world.get_mut::<Mind>(entity).expect("held").run.queued = false;
            self.choose(world, entity);
            served += 1;
        }
        if served > 0 {
            world
                .resource_mut::<AiQueue>()
                .count(AiWork::Choice, served);
        }
    }

    /// The step's smart objects (redo 8.14's second plan, §2.5): with an
    /// object on a member and the index built this step, those its build
    /// holds left to each choice's search of the index and the rest kept,
    /// a member the build missed (spawned or made one since) among them;
    /// else every one, scanned. The index is flagged to build for the next
    /// step while an object sits on a member (A16).
    fn gather(&mut self, world: &mut World) {
        objects_in_order(world, &mut self.objects);
        let on_members = self
            .objects
            .iter()
            .any(|&(object, ..)| is_member(world, object));
        self.indexed = on_members
            && world
                .get_resource::<Neighbours>()
                .is_some_and(Neighbours::built)
            && !scanning(world);
        if self.indexed
            && let Some(index) = world.get_resource::<Neighbours>()
        {
            self.objects.retain(|&(object, ..)| !index.holds(object));
        }
        if let Some(index) = world.get_resource_mut::<Neighbours>() {
            index.adverts = on_members;
        }
    }

    /// One choice's objects within `search` of `centre`: the static ones
    /// and the members the index holds there with an object, by the order
    /// key, as the scan lists them. A member moved since the build is found
    /// at its built point (Q28).
    fn partners(&mut self, world: &World, holder: Entity, centre: Vec2, search: f32) {
        self.members.clear();
        if let Some(index) = world.get_resource::<Neighbours>() {
            // Under a `Floors` table, its floor's members alone (redo 8.13).
            let floor = world
                .has_resource::<Floors>()
                .then(|| floor_of(world, holder));
            index.within(centre, search, floor, |member| {
                if member.entity != holder
                    && world.has::<SmartObject>(member.entity)
                    && !leaving(world, member.entity)
                {
                    self.members
                        .push((member.entity, member.centre, member.key));
                }
            });
        }
        self.members.sort_unstable_by_key(|&(.., key)| key);
        self.merged.clear();
        let (mut statics, mut members) = (0, 0);
        while statics < self.objects.len() || members < self.members.len() {
            let static_first = match (self.objects.get(statics), self.members.get(members)) {
                (Some(a), Some(b)) => a.2 <= b.2,
                (some, _) => some.is_some(),
            };
            if static_first {
                self.merged.push(self.objects[statics]);
                statics += 1;
            } else {
                self.merged.push(self.members[members]);
                members += 1;
            }
        }
    }

    /// `entity`'s choice: its candidates scored and the winner's behaviour
    /// started, its current one kept when the winner, nothing chosen when
    /// none scores above 0; kept in [`KitExplain`] when the World holds it.
    fn choose(&mut self, world: &mut World, entity: Entity) {
        // A mind that reads cover needs its grid: built as its navigator's
        // first search would build it.
        let wants_grid = world
            .get::<Mind>(entity)
            .and_then(|mind| entry_of(world, mind))
            .is_some_and(|entry| reads_cover(entry) && threat_of(world, entity, entry).is_some())
            && !side_on(world, entity);
        if wants_grid
            && let Some(centre) = centre_of(world, entity)
            && grid_of(world, entity, centre).is_none()
        {
            build_grid(world, entity, centre);
        }
        let mind = world.get::<Mind>(entity).expect("held");
        let Some(entry) = entry_of(world, mind) else {
            return;
        };
        let (current, count) = (mind.run.choice, mind.run.choices);
        let current = current.filter(|_| mind.run.behaviour.is_some() && !mind.run.released);
        let tier = tier(world, entity, entry);
        let inertia = entry.inertia;
        let key = order_of(world).key(entity).1;
        let centre = centre_of(world, entity);
        if self.indexed
            && let Some(centre) = centre
        {
            self.partners(world, entity, centre, entry.search);
        }
        let objects = if self.indexed {
            &self.merged
        } else {
            &self.objects
        };
        let ranking = match centre {
            Some(centre) => match Scorer::new(world, entity, mind, entry, centre) {
                Some(scorer) => {
                    candidates(
                        &scorer,
                        objects,
                        current,
                        &mind.run.failed,
                        &mut self.candidates,
                    );
                    ranked(
                        world,
                        &self.candidates,
                        inertia,
                        key,
                        count,
                        &mut self.ranked,
                    )
                }
                None => None,
            },
            None => None,
        };
        let draw = ranking.and_then(|(_, draw)| draw);
        if let Some(counts) = world.get_resource_mut::<MindCounts>() {
            counts.choices += 1;
        }
        let run = &mut world.get_mut::<Mind>(entity).expect("held").run;
        run.choices += 1;
        run.due = false;
        run.recheck_in = tier;
        let (mut winner, mut reserved) = (None, None);
        if ranking.is_some_and(|(best, _)| best > 0.0) {
            for at in 0..self.ranked.len() {
                let (index, score) = self.ranked[at];
                if score <= 0.0 {
                    break;
                }
                let candidate = self.candidates[index];
                if candidate.current {
                    // The current choice holds: its behaviour runs on.
                    world.get_mut::<Mind>(entity).expect("held").run.score = candidate.score;
                    winner = Some(index);
                    break;
                }
                if !candidate.free {
                    continue;
                }
                let place = match candidate.choice.square {
                    Some(square) => reserve_cover(
                        world,
                        candidate.choice.object,
                        square,
                        candidate.spot,
                        entity,
                    )
                    .then_some(0),
                    None => reserve_at(
                        world,
                        candidate.choice.object,
                        usize::from(candidate.choice.advert),
                        entity,
                        false,
                    ),
                };
                let Some(place) = place else {
                    continue;
                };
                start(world, entity, candidate.choice, candidate.score, tier);
                (winner, reserved) = (Some(index), Some(place));
                break;
            }
        }
        if winner.is_none() {
            // Nothing above 0, or every place refused: it stands until its
            // recheck.
            if world
                .get::<Mind>(entity)
                .is_some_and(|mind| mind.run.behaviour.is_some())
            {
                end(world, entity, Ending::Aborted);
            }
            stand(world, entity);
            if let Some(mind) = world.get_mut::<Mind>(entity) {
                mind.run.due = false;
                mind.run.recheck_in = tier;
            }
        }
        if world.has_resource::<KitExplain>()
            && let (Some(centre), Some(mind)) = (centre, world.get::<Mind>(entity))
            && let Some(entry) = entry_of(world, mind)
            && let Some(scorer) = Scorer::new(world, entity, mind, entry, centre)
        {
            let record = record(&scorer, &self.candidates, winner, reserved, draw);
            keep(world, &record);
        }
    }
}

/// Starts `choice`'s behaviour for `entity` at its first step, its place
/// held: a running behaviour aborted first.
fn start(world: &mut World, entity: Entity, choice: Choice, score: f64, tier: f32) {
    let Some(behaviour) = world
        .get::<Mind>(entity)
        .and_then(|mind| entry_of(world, mind))
        .and_then(|entry| advert_of(world, entry, choice))
        .map(|advert| advert.behaviour().to_owned())
    else {
        return;
    };
    let switching = world
        .get::<Mind>(entity)
        .is_some_and(|mind| mind.run.behaviour.is_some());
    if switching {
        // The running behaviour's `using` status ends with it and its cargo
        // is laid where the holder stands (redo 8.9's second part, §2.3,
        // §2.4).
        super::behaviour::end_use(world, entity);
        lay_cargo(world, entity);
    }
    if switching && let Some(counts) = world.get_resource_mut::<MindCounts>() {
        counts.aborted += 1;
    }
    // Whatever walk the last behaviour left on: a leading `go` turns the
    // navigator on again in this same step. A movement its pattern steers
    // stays, a far holder's written every few steps.
    if steers(world, entity) {
        end_walk(world, entity);
    } else {
        stand(world, entity);
    }
    let Some(mind) = world.get_mut::<Mind>(entity) else {
        return;
    };
    let run = &mut mind.run;
    run.behaviour = Some(behaviour);
    run.step = 0;
    run.stepped = StepRun::default();
    run.choice = Some(choice);
    run.score = score;
    run.recheck_in = tier;
    run.due = false;
    run.released = false;
    if let Some(counts) = world.get_resource_mut::<MindCounts>() {
        counts.started += 1;
    }
}

/// The restore hook: every behaviour ended, every wait cleared and every
/// mind due at its next pass.
/// Frees every mind's waiting choice, the choice lane emptied by a
/// restore: each falls due again at its next pass.
pub(crate) fn unqueue_choices(world: &mut World) {
    if !world.has_any::<Mind>() {
        return;
    }
    for mind in world.query_mut::<&mut Mind>() {
        mind.run.queued = false;
    }
}

fn restore_minds(world: &mut World) {
    if !world.has_any::<Mind>() {
        return;
    }
    let minds: Vec<Entity> = world
        .query::<(Entity, &Mind)>()
        .map(|(entity, _)| entity)
        .collect();
    for entity in minds {
        release_place(world, entity);
        if let Some(mind) = world.get_mut::<Mind>(entity) {
            let choices = mind.run.choices;
            mind.run = Run {
                choices,
                ..Run::default()
            };
        }
    }
}

/// Registers the `minds` and `behaviours` data kinds, the `mind` scene
/// component and their shapes, the [`MindBudget`] and [`MindCounts`]
/// resources, the `mind` script probe, a restore hook that ends every
/// behaviour, and [`THINK`] then [`BEHAVE`](crate::BEHAVE) in the intent phase, after
/// `action_input` and before `interact`, so a `use` lands in the step's
/// `interact` and a `go` in its `navigate`. Both return before any query
/// in a World with no mind.
#[derive(Debug, Default, Clone, Copy)]
pub struct MindPlugin;

impl Plugin for MindPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        ensure_crowd(schedule, world);
        register_rows::<Mind>(world, "Mind");
        register_curves(world);
        if !world.has_resource::<MindBudget>() {
            world.insert_resource(MindBudget::default());
        }
        if !world.has_resource::<MindCounts>() {
            world.insert_resource(MindCounts::default());
        }
        world.register_data_kind_with_assets::<MindEntry>(MINDS, check_entry);
        register_behaviours(world);
        describe_minds(world);
        describe_behaviours(world);
        world.register_component_with_assets(
            MIND,
            check_mind,
            |mind: Mind, _: &SpawnContext<'_>| (mind,),
        );
        register_probe(world);
        super::choice::register_probe(world);
        save::on_restore(world, RESTORE_HOOK, restore_minds);
        let mut thinker = Thinker::default();
        schedule.add(
            Phase::Intent.stage(),
            Phase::Intent.join(
                system(THINK, move |world: &mut World| thinker.run(world))
                    .after_if_present(ACTION_INPUT)
                    .before(INTERACT),
            ),
        );
        schedule.add(
            Phase::Intent.stage(),
            Phase::Intent.join(behave_system().after(THINK).before(INTERACT)),
        );
    }
}

/// The `mind` probe: the first entity holding a tag with a mind, and its
/// choice.
fn register_probe(world: &mut World) {
    if world
        .get_resource::<ScriptHooks>()
        .is_some_and(|hooks| hooks.has_probe(MIND))
    {
        return;
    }
    world.add_script_probe(
        MIND,
        "The first entity holding `{\"tag\": t}` with a mind: `{mind, behaviour, step, advert, object, place, spot: [x, y], recheck}`, the behaviour, advert, object and place null while it stands; null for none.",
        |world, args| {
            let tag = args
                .get("tag")
                .and_then(Value::as_str)
                .ok_or("`tag` is required")?;
            let order = order_of(world);
            let found = world
                .query::<(Entity, &Tags, &Mind)>()
                .filter(|(_, tags, _)| tags.has(tag))
                .min_by_key(|(entity, ..)| order.key(*entity));
            Ok(found.map_or(Value::Null, |(entity, _, mind)| {
                let reservation = super::smart::reservation_of(world, entity);
                let advert = mind.run.choice.and_then(|choice| {
                    advert_of(world, entry_of(world, mind)?, choice)
                        .map(|advert| advert.id().to_owned())
                });
                json!({
                    "mind": mind.entry,
                    "behaviour": mind.run.behaviour,
                    "step": mind.step(),
                    "advert": advert,
                    "object": mind.object().map(Entity::id),
                    "place": reservation.as_ref().map(super::smart::Reservation::place),
                    "spot": reservation.as_ref().map(|held| [held.spot().x, held.spot().y]),
                    "recheck": mind.run.recheck_in.max(0.0),
                })
            }))
        },
    );
}

/// The descriptions of `mind`, the `minds` kind and its shapes.
fn describe_minds(world: &mut World) {
    describe_who(world);
    let number = |name: &'static str, min: Bound, what: &'static str| {
        FieldDescription::new(
            name,
            FieldType::F32 {
                min,
                max: Bound::Open,
            },
            what,
        )
    };
    describe(
        world,
        ComponentDescription::new(
            MIND,
            "A holder that chooses: its `minds` entry scores the adverts within its search and starts the winner's behaviour, its schedule a consideration.",
        )
        .field(FieldDescription::new(
            "mind",
            FieldType::Data(MINDS),
            "its `minds` entry's ID",
        ))
        .field(
            FieldDescription::new(
                "schedule",
                FieldType::Text,
                "the `schedules` entry its `schedule` input reads",
            )
            .default("null"),
        )
        .genre(PLATFORMER)
        .genre(TOP_DOWN)
        .genre(RPG)
        .genre(SHOOTER)
        .genre(ARPG)
        .genre(SIM)
        .sample(r#"{ "mind": "villager" }"#)
        .roundtrip(round_trip::<Mind>),
    );
    describe_kind(
        world,
        MINDS,
        "A `mind_entry`: the considerations a mind scores adverts by, its recheck, inertia, search, weight stat, hostile targets and hold.",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            MIND_ENTRY,
            "How a mind chooses: considerations read through curves and compensated for their count, the product weighted by a stat's lines in the candidate's context; inertia keeps the current choice and ties draw by the holder's key.",
        )
        .field(FieldDescription::new(
            "considerations",
            FieldType::List(Box::new(FieldType::Shape(CONSIDERATION))),
            "1 to 16; an advert none applies to is no candidate",
        ))
        .field(
            FieldDescription::new(
                "recheck",
                FieldType::Shape(MIND_RECHECK),
                "how often it checks its choice while a behaviour runs",
            )
            .default(r#"{ "near": 1.0, "far": 4.0 }"#),
        )
        .field(
            number(
                "inertia",
                Bound::Inclusive(0.0),
                "added to the current choice's score at a recheck",
            )
            .default("0.1"),
        )
        .field(
            number(
                "search",
                Bound::Exclusive(0.0),
                "world pixels from the holder within which an object's adverts are candidates",
            )
            .default("400.0"),
        )
        .field(
            FieldDescription::new(
                "weight",
                FieldType::Text,
                "the stat a candidate's score is weighted by, read in its context: the advert's tags, the object's and the space's at its spot; 1 without it",
            )
            .default(r#""weight""#),
        )
        .field(
            FieldDescription::new(
                "satisfaction",
                FieldType::Text,
                "the stat each need's benefit is scaled by, read in the candidate's context and the need's tag `need.<name>` over a base of 1, below 0 read as 0; none, or a holder without it, reads 1",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "hostile",
                FieldType::Shape(WHO_SHAPE),
                "the remembered targets it holds a threat, by their tags and, when given, its stance toward them; every target without one",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "hold",
                FieldType::Filter,
                "the holder's tags that hold it still: no choice, no step, its mover stopped",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "cover",
                FieldType::Shape(MIND_COVER),
                "with a threat, the cover points on its navigator's grid near it, each an advert of one place",
            )
            .default("null"),
        )
        .sample(r#"{ "considerations": [{ "input": "benefit" }] }"#)
        .roundtrip(round_trip::<MindEntry>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            CONSIDERATION,
            "One input read of a candidate, through a curve or clamped to 0 to 1, for the candidates whose advert's and object's tags pass `with`.",
        )
        .field(FieldDescription::new(
            "input",
            FieldType::Object(INPUT_FORM),
            "what it reads: `benefit` (the advert's needs by their urgency), `distance` (px to its spot, a curve required), `schedule`, `available` or a stat",
        ))
        .field(
            FieldDescription::new(
                "curve",
                FieldType::Data(CURVES),
                "the curve the input goes through; clamped to 0 to 1 without one",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "with",
                FieldType::Filter,
                "the candidates it applies to, by the advert's and the object's tags; every one without",
            )
            .default("null"),
        )
        .sample(r#"{ "input": "benefit" }"#)
        .roundtrip(round_trip::<Consideration>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            MIND_COVER,
            "A mind's cover points as adverts: with a threat, the free footprints of its box beside a blocked cell that blocks the walk toward the threat within two cells, within `radius`, nearest first, at most `max`, each one place of the template `advert`.",
        )
        .field(FieldDescription::new(
            "advert",
            FieldType::Object(COVER_ADVERT_FORM),
            "the template each point offers: its `id`, `tags`, `behaviour` and `hours`",
        ))
        .field(
            number(
                "radius",
                Bound::Exclusive(0.0),
                "world pixels from the holder within which its points lie",
            )
            .default("256.0"),
        )
        .field(
            FieldDescription::new(
                "max",
                FieldType::U32 {
                    min: Some(1),
                    max: Some(64),
                },
                "the most points a choice gathers",
            )
            .default("16"),
        )
        .sample(r#"{ "advert": { "id": "cover", "behaviour": "take_cover" } }"#)
        .roundtrip(round_trip::<CoverRule>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            MIND_RECHECK,
            "A mind's recheck while a behaviour runs: game seconds, `near` for a holder with a body, `far` for one without.",
        )
        .field(
            number("near", Bound::Exclusive(0.0), "a bodied holder's interval").default("1.0"),
        )
        .field(number("far", Bound::Exclusive(0.0), "a bodiless holder's interval").default("4.0"))
        .sample("{}")
        .roundtrip(round_trip::<Recheck>),
    );
}

#[cfg(test)]
#[path = "../tests/minds.rs"]
pub(crate) mod tests;
