//! Patterns (8.14's first plan, §2.5): context steering as data. A
//! `pattern` on a top-down mover names a `patterns` entry whose
//! contributors write interest and danger over a fixed set of directions
//! ([`context`](super::context)); [`STEER`] gathers each holder's inputs
//! from the step's snapshot in the World's order, maps each holder alone on
//! the workers (`D-311`) and applies the outputs in that order, so a run on
//! the workers equals the serial one bit for bit. The gather keeps, takes
//! and drops the holders' slots ([`slots`](super::slots)) in that order.

use std::collections::HashSet;
use std::fmt;
use std::ops::Range;

use glam::Vec2;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};
use tungsten_core::physics::{Collider, Position, Velocity};
use tungsten_core::script::ScriptHooks;
use tungsten_core::{
    DataRegistry, Entity, Floors, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext, Time,
    Transform, World, floor_of, system,
};

use super::context::{
    self, Cells, Choice, ContextMap, LEAST_DIRECTIONS, MOST_DIRECTIONS, Rect, Writes, directions,
};
use super::detail::{AiBand, AiDetail};
use super::influence::{INFLUENCE_KIND, Influence, InfluenceEntry};
use super::mind::{Mind, entry_of, holds};
use super::neighbours::{Neighbours, ensure_crowd};
use super::slots::{Anchor, FORMATION, SURROUND, SlotKind, Slots, register_slots, slot_of};
use crate::chemistry::tiles::{TileStatuses, tags_of};
use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, RPG, SHOOTER, TOP_DOWN,
    describe, describe_kind, describe_shape, round_trip,
};
use crate::foundation::explain::{ExplainRecord, KitExplain};
use crate::foundation::inspect::{point, register_rows};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::rng::{KitRng, keyed_unit};
use crate::foundation::saved::order_of;
use crate::foundation::tags::{TagFilter, Tags};
use crate::foundation::{below_one, non_negative, positive};
use crate::intent::action_input::Intent;
use crate::lifecycle::hit_stop::Stopped;
use crate::motion::drive::centre_of;
use crate::motion::follow::Follow as Follower;
use crate::motion::linear::LinearMotion;
use crate::motion::orbit::Orbit;
use crate::motion::path::PathFollower;
use crate::motion::platformer::PlatformerController;
use crate::motion::slide::step_dt;
use crate::motion::steering::Steering;
use crate::motion::target::{Resolver, TARGET_SHAPE, Target, TargetDef};
use crate::motion::top_down::TopDownMover;
use crate::nav::grid::{NavGrids, Sight};
use crate::nav::navigator::{NAVIGATE, Navigator, mover_filter};
use crate::present::facing::Facing;

/// The `pattern` component's scene name.
pub(crate) const PATTERN: &str = "pattern";

/// The `patterns` data kind.
pub(crate) const PATTERNS: &str = "patterns";

/// The steering system, in the intent phase after [`NAVIGATE`].
pub const STEER: &str = "steer";

/// The `explain_steer` probe.
const EXPLAIN_STEER: &str = "explain_steer";

/// The `pattern` probe.
const PATTERN_PROBE: &str = "pattern";

/// A `patterns` entry's shape.
const PATTERN_ENTRY: &str = "pattern_entry";

/// A contributor's shape: one of its forms.
const CONTRIBUTOR: &str = "contributor";

/// An entry's most contributors.
const MOST_CONTRIBUTORS: usize = 16;

/// The most distinct filters the contributors that read neighbours name
/// over every entry: a bit each in an index entry.
const MOST_FILTERS: usize = 64;

/// A contributor's greatest weight.
const MOST_WEIGHT: f32 = 8.0;

/// The holders a worker's chunk takes, and the fewest worth forking.
const CHUNK: usize = 32;
const FORK_MIN: usize = 64;

fn one() -> f32 {
    1.0
}

/// A contributor's `weight`: 0 to 8.
fn weight_field<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    let weight = f32::deserialize(deserializer)?;
    if weight.is_finite() && (0.0..=MOST_WEIGHT).contains(&weight) {
        Ok(weight)
    } else {
        Err(serde::de::Error::custom(format!(
            "weight: {weight}, 0 to {MOST_WEIGHT}"
        )))
    }
}

/// `wander`'s `spread`: 0 to 360 degrees.
fn spread_field<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    let spread = f32::deserialize(deserializer)?;
    if spread.is_finite() && (0.0..=360.0).contains(&spread) {
        Ok(spread)
    } else {
        Err(serde::de::Error::custom(format!(
            "spread: {spread}, 0 to 360 degrees"
        )))
    }
}

/// `path`'s fields: its weight alone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PathFields {
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

/// `seek`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Seek {
    of: Target,
    #[serde(default, deserialize_with = "non_negative")]
    lead: f32,
    #[serde(default, deserialize_with = "non_negative")]
    arrive: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn flee_range() -> f32 {
    160.0
}

/// `flee`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Flee {
    of: Target,
    #[serde(default = "flee_range", deserialize_with = "positive")]
    range: f32,
    #[serde(default, deserialize_with = "non_negative")]
    lead: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn wander_every() -> f32 {
    1.5
}

fn full_turn() -> f32 {
    360.0
}

/// `wander`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Wander {
    #[serde(default = "wander_every", deserialize_with = "positive")]
    every: f32,
    #[serde(default = "full_turn", deserialize_with = "spread_field")]
    spread: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn range_near() -> f32 {
    96.0
}

fn range_far() -> f32 {
    160.0
}

/// `keep_range`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct KeepRange {
    of: Target,
    #[serde(default = "range_near", deserialize_with = "non_negative")]
    near: f32,
    #[serde(default = "range_far", deserialize_with = "non_negative")]
    far: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn strafe_switch() -> f32 {
    2.0
}

/// `strafe`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Strafe {
    of: Target,
    #[serde(default = "strafe_switch", deserialize_with = "positive")]
    switch: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn trail_distance() -> f32 {
    48.0
}

fn trail_arrive() -> f32 {
    24.0
}

/// `follow`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Trail {
    of: Target,
    #[serde(default = "trail_distance", deserialize_with = "non_negative")]
    distance: f32,
    #[serde(default = "trail_arrive", deserialize_with = "non_negative")]
    arrive: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn separation_radius() -> f32 {
    24.0
}

/// `separation`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Separation {
    #[serde(default, skip_serializing_if = "matches_all")]
    with: TagFilter,
    #[serde(default = "separation_radius", deserialize_with = "positive")]
    radius: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn alignment_radius() -> f32 {
    64.0
}

/// `alignment`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Alignment {
    #[serde(default, skip_serializing_if = "matches_all")]
    with: TagFilter,
    #[serde(default = "alignment_radius", deserialize_with = "positive")]
    radius: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn cohesion_radius() -> f32 {
    96.0
}

/// `cohesion`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Cohesion {
    #[serde(default, skip_serializing_if = "matches_all")]
    with: TagFilter,
    #[serde(default = "cohesion_radius", deserialize_with = "positive")]
    radius: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn queue_gap() -> f32 {
    16.0
}

/// `queue`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Queue {
    #[serde(default, skip_serializing_if = "matches_all")]
    with: TagFilter,
    #[serde(default = "queue_gap", deserialize_with = "positive")]
    gap: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn pass_reach() -> f32 {
    48.0
}

/// `pass`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Pass {
    #[serde(default, skip_serializing_if = "matches_all")]
    with: TagFilter,
    #[serde(default = "pass_reach", deserialize_with = "positive")]
    reach: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn wall_reach() -> f32 {
    32.0
}

/// `walls`' fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Walls {
    #[serde(default = "wall_reach", deserialize_with = "positive")]
    reach: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn hazard_reach() -> f32 {
    48.0
}

/// `hazards`' fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Hazards {
    with: TagFilter,
    #[serde(default = "hazard_reach", deserialize_with = "positive")]
    reach: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

/// `areas`' fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Areas {
    with: TagFilter,
    #[serde(default = "wall_reach", deserialize_with = "positive")]
    reach: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn surround_wait() -> f32 {
    200.0
}

fn slot_arrive() -> f32 {
    16.0
}

/// How far either way of `wait` a holder with no slot keeps its range, px.
const WAIT_BAND: f32 = 16.0;

/// `surround`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SurroundFields {
    of: Target,
    #[serde(default = "surround_wait", deserialize_with = "positive")]
    wait: f32,
    #[serde(default = "slot_arrive", deserialize_with = "non_negative")]
    arrive: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

/// `formation`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FormationFields {
    of: Target,
    #[serde(default = "slot_arrive", deserialize_with = "non_negative")]
    arrive: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

fn influence_reach() -> f32 {
    32.0
}

fn influence_above() -> f32 {
    0.25
}

/// `influence`'s fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct InfluenceFields {
    layer: String,
    #[serde(default = "influence_reach", deserialize_with = "positive")]
    reach: f32,
    #[serde(default = "influence_above", deserialize_with = "below_one")]
    above: f32,
    #[serde(default = "one", deserialize_with = "weight_field")]
    weight: f32,
}

/// One contributor, as data writes it: an object of one key naming its
/// form.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Contributor {
    Path(PathFields),
    Seek(Seek),
    Flee(Flee),
    Wander(Wander),
    KeepRange(KeepRange),
    Strafe(Strafe),
    Follow(Trail),
    Separation(Separation),
    Alignment(Alignment),
    Cohesion(Cohesion),
    Queue(Queue),
    Pass(Pass),
    Walls(Walls),
    Hazards(Hazards),
    Areas(Areas),
    Surround(SurroundFields),
    Formation(FormationFields),
    Influence(InfluenceFields),
}

impl Contributor {
    /// Its form's name.
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Path(_) => "path",
            Self::Seek(_) => "seek",
            Self::Flee(_) => "flee",
            Self::Wander(_) => "wander",
            Self::KeepRange(_) => "keep_range",
            Self::Strafe(_) => "strafe",
            Self::Follow(_) => "follow",
            Self::Separation(_) => "separation",
            Self::Alignment(_) => "alignment",
            Self::Cohesion(_) => "cohesion",
            Self::Queue(_) => "queue",
            Self::Pass(_) => "pass",
            Self::Walls(_) => "walls",
            Self::Hazards(_) => "hazards",
            Self::Areas(_) => "areas",
            Self::Surround(_) => "surround",
            Self::Formation(_) => "formation",
            Self::Influence(_) => "influence",
        }
    }

    /// Its weight, 0 to 8.
    pub(crate) fn weight(&self) -> f32 {
        match self {
            Self::Path(c) => c.weight,
            Self::Seek(c) => c.weight,
            Self::Flee(c) => c.weight,
            Self::Wander(c) => c.weight,
            Self::KeepRange(c) => c.weight,
            Self::Strafe(c) => c.weight,
            Self::Follow(c) => c.weight,
            Self::Separation(c) => c.weight,
            Self::Alignment(c) => c.weight,
            Self::Cohesion(c) => c.weight,
            Self::Queue(c) => c.weight,
            Self::Pass(c) => c.weight,
            Self::Walls(c) => c.weight,
            Self::Hazards(c) => c.weight,
            Self::Areas(c) => c.weight,
            Self::Surround(c) => c.weight,
            Self::Formation(c) => c.weight,
            Self::Influence(c) => c.weight,
        }
    }

    /// What it aims at: the kit's `target`.
    fn target(&self) -> Option<&Target> {
        match self {
            Self::Seek(c) => Some(&c.of),
            Self::Flee(c) => Some(&c.of),
            Self::KeepRange(c) => Some(&c.of),
            Self::Strafe(c) => Some(&c.of),
            Self::Follow(c) => Some(&c.of),
            Self::Surround(c) => Some(&c.of),
            Self::Formation(c) => Some(&c.of),
            _ => None,
        }
    }

    /// The slots it reserves (§2.7): an entry's first such contributor
    /// holds its holder's one slot.
    fn slot_kind(&self) -> Option<SlotKind> {
        match self {
            Self::Surround(_) => Some(SlotKind::Surround),
            Self::Formation(_) => Some(SlotKind::Formation),
            _ => None,
        }
    }

    /// The filter the neighbours it reads pass: a bit an index entry.
    fn member_filter(&self) -> Option<&TagFilter> {
        match self {
            Self::Separation(c) => Some(&c.with),
            Self::Alignment(c) => Some(&c.with),
            Self::Cohesion(c) => Some(&c.with),
            Self::Queue(c) => Some(&c.with),
            Self::Pass(c) => Some(&c.with),
            _ => None,
        }
    }

    /// The boxes it rays: a hazard's cells (`true`) or an area's colliders,
    /// by their filter.
    fn rect_filter(&self) -> Option<(bool, &TagFilter)> {
        match self {
            Self::Hazards(c) => Some((true, &c.with)),
            Self::Areas(c) => Some((false, &c.with)),
            _ => None,
        }
    }

    /// Whether it rays its holder's grid.
    fn reads_walls(&self) -> bool {
        matches!(self, Self::Walls(_))
    }
}

/// Whether `filter` is the empty one, which matches every neighbour.
fn matches_all(filter: &TagFilter) -> bool {
    *filter == TagFilter::default()
}

/// Checks `target`'s tags against the declared tags as its data form
/// names them (`contributors.0.seek.of.nearest.any.0`).
fn check_target(target: &Target, world: &World, field: &str) -> Result<(), MissingAsset> {
    match serde_json::to_value(target)
        .ok()
        .and_then(|value| serde_json::from_value::<TargetDef>(value).ok())
    {
        Some(def) => def.check(world, field),
        None => Ok(()),
    }
}

fn sixteen() -> u32 {
    16
}

fn twentieth() -> f32 {
    0.05
}

fn tenth() -> f32 {
    0.1
}

/// A `patterns` entry (8.14, §2.5): its directions, the mask's tolerance,
/// the inertia toward its last heading, a cheaper entry for a far holder
/// and 1 to 16 contributors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "PatternFields", into = "PatternFields")]
pub(crate) struct PatternEntry {
    pub(crate) directions: u32,
    pub(crate) tolerance: f32,
    pub(crate) inertia: f32,
    pub(crate) far: Option<String>,
    pub(crate) contributors: Vec<Contributor>,
}

impl PatternEntry {
    /// Its directions, as a table's length.
    fn n(&self) -> usize {
        (self.directions as usize).clamp(LEAST_DIRECTIONS, MOST_DIRECTIONS)
    }
}

/// A `patterns` entry as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PatternFields {
    #[serde(default = "sixteen")]
    directions: u32,
    #[serde(default = "twentieth", deserialize_with = "non_negative")]
    tolerance: f32,
    #[serde(default = "tenth", deserialize_with = "non_negative")]
    inertia: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    far: Option<String>,
    contributors: Vec<Contributor>,
}

impl TryFrom<PatternFields> for PatternEntry {
    type Error = String;

    fn try_from(fields: PatternFields) -> Result<Self, Self::Error> {
        let directions = fields.directions as usize;
        if !(LEAST_DIRECTIONS..=MOST_DIRECTIONS).contains(&directions) {
            return Err(format!(
                "directions: {directions}, {LEAST_DIRECTIONS} to {MOST_DIRECTIONS}"
            ));
        }
        let count = fields.contributors.len();
        if !(1..=MOST_CONTRIBUTORS).contains(&count) {
            return Err(format!("contributors: {count}, 1 to {MOST_CONTRIBUTORS}"));
        }
        if fields.far.as_deref() == Some("") {
            return Err("far: an empty ID".into());
        }
        for (i, contributor) in fields.contributors.iter().enumerate() {
            if let Contributor::KeepRange(range) = contributor
                && range.near > range.far
            {
                return Err(format!(
                    "contributors.{i}.keep_range: near {} past its far {}",
                    range.near, range.far
                ));
            }
        }
        Ok(Self {
            directions: fields.directions,
            tolerance: fields.tolerance,
            inertia: fields.inertia,
            far: fields.far,
            contributors: fields.contributors,
        })
    }
}

impl From<PatternEntry> for PatternFields {
    fn from(entry: PatternEntry) -> Self {
        Self {
            directions: entry.directions,
            tolerance: entry.tolerance,
            inertia: entry.inertia,
            far: entry.far,
            contributors: entry.contributors,
        }
    }
}

/// The `patterns` kind's load check: its `far` another entry, its targets'
/// and filters' tags declared, its layers `influence` entries, and the
/// distinct filters its neighbours' contributors name over every entry at
/// most 64.
fn check_entry(entry: &PatternEntry, world: &World) -> Result<(), MissingAsset> {
    let data = world.get_resource::<DataRegistry>();
    if let Some(far) = &entry.far {
        match data.and_then(|data| data.get::<PatternEntry>(far)) {
            None => return Err(MissingAsset::new("far", "patterns entry", far.as_str())),
            Some(found) if std::ptr::eq(found, entry) => {
                return Err(MissingAsset::new(
                    "far",
                    "patterns entry other than its own",
                    far.as_str(),
                ));
            }
            Some(_) => {}
        }
    }
    for (i, contributor) in entry.contributors.iter().enumerate() {
        let field = format!("contributors.{i}.{}", contributor.name());
        if let Some(target) = contributor.target() {
            check_target(target, world, &format!("{field}.of"))?;
        }
        if let Some(filter) = contributor
            .member_filter()
            .or_else(|| contributor.rect_filter().map(|(_, filter)| filter))
        {
            filter.check(world, &format!("{field}.with"))?;
        }
        if let Contributor::Influence(influence) = contributor
            && data
                .and_then(|data| data.get::<InfluenceEntry>(&influence.layer))
                .is_none()
        {
            return Err(MissingAsset::new(
                format!("{field}.layer"),
                "influence entry",
                influence.layer.as_str(),
            ));
        }
    }
    if let Some(data) = data {
        let mut filters: Vec<&TagFilter> = Vec::new();
        for (_, other) in data.entries::<PatternEntry>() {
            for filter in other
                .contributors
                .iter()
                .filter_map(Contributor::member_filter)
            {
                if !filters.contains(&filter) {
                    filters.push(filter);
                }
            }
        }
        if filters.len() > MOST_FILTERS {
            return Err(MissingAsset::new(
                "contributors",
                "neighbour filters over every patterns entry, 64 at most",
                filters.len().to_string(),
            ));
        }
    }
    Ok(())
}

fn eight() -> f32 {
    8.0
}

/// A top-down mover's pattern (8.14's first plan): its `patterns` entry,
/// whose contributors steer it each step through a context map in place of
/// any other drive, and its radius when it has no body. It writes its
/// mover's `Intent`; beside it a navigator records the heading its `path`
/// contributor reads and writes nothing.
///
/// Scene name `pattern`: `{ "pattern": "pursue", "radius": 8 }`. Refused,
/// warned once, beside any other drive (an on `Steering`, a
/// `platformer_controller`, `follow`, `orbit`, `path_follower` or
/// `linear_motion`) or without a `top_down_mover`; a held mind's holder and
/// a stopped entity are not steered. It is not saved: a load keeps the
/// pattern its prefab gives.
///
/// ```
/// use tungsten_kit::Pattern;
///
/// let mut pattern = Pattern::new("pursue").with_radius(6.0);
/// assert_eq!((pattern.entry(), pattern.radius()), ("pursue", 6.0));
/// pattern.set_entry("wander");
/// assert_eq!((pattern.entry(), pattern.heading()), ("wander", None));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "PatternDef", into = "PatternDef")]
pub struct Pattern {
    entry: String,
    radius: f32,
    /// The heading its last steer chose, kept while it stands.
    heading: Option<Vec2>,
    /// The heading its last steer's inertia read.
    read: Option<Vec2>,
    /// Its last steer's speed, 0 to 1.
    speed: f32,
}

impl Pattern {
    /// A pattern after the `patterns` entry `entry`, 8 px across without a
    /// body.
    #[must_use]
    pub fn new(entry: impl Into<String>) -> Self {
        Self {
            entry: entry.into(),
            radius: 8.0,
            heading: None,
            read: None,
            speed: 0.0,
        }
    }

    /// Its radius without a body, px.
    ///
    /// # Panics
    ///
    /// When `radius` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_radius(mut self, radius: f32) -> Self {
        assert!(
            radius.is_finite() && radius >= 0.0,
            "Pattern::with_radius: radius must be finite and >= 0 (got {radius})"
        );
        self.radius = radius;
        self
    }

    /// Its `patterns` entry's ID.
    #[must_use]
    pub fn entry(&self) -> &str {
        &self.entry
    }

    /// Switches it to the `patterns` entry `entry`, from its next steer:
    /// what a behaviour's `pattern` step does.
    pub fn set_entry(&mut self, entry: impl Into<String>) {
        self.entry = entry.into();
    }

    /// Its radius without a body, px.
    #[must_use]
    pub fn radius(&self) -> f32 {
        self.radius
    }

    /// The heading its last steer chose, a unit vector; kept while it
    /// stands, `None` before its first.
    #[must_use]
    pub fn heading(&self) -> Option<Vec2> {
        self.heading
    }

    /// Its last steer's speed, 0 to 1 of its mover's.
    #[must_use]
    pub fn speed(&self) -> f32 {
        self.speed
    }
}

/// The `pattern` component as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PatternDef {
    pattern: String,
    #[serde(default = "eight", deserialize_with = "non_negative")]
    radius: f32,
}

impl TryFrom<PatternDef> for Pattern {
    type Error = String;

    fn try_from(def: PatternDef) -> Result<Self, Self::Error> {
        if def.pattern.is_empty() {
            return Err("pattern: an empty ID".into());
        }
        Ok(Self::new(def.pattern).with_radius(def.radius))
    }
}

impl From<Pattern> for PatternDef {
    fn from(pattern: Pattern) -> Self {
        Self {
            pattern: pattern.entry,
            radius: pattern.radius,
        }
    }
}

impl Inspectable for Pattern {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        vec![
            ("pattern", self.entry.clone()),
            ("radius", format!("{:.1}", self.radius)),
            ("heading", self.heading.map_or_else(|| "none".into(), point)),
            ("speed", format!("{:.2}", self.speed)),
        ]
    }
}

/// The `pattern` component's load check: its entry there.
fn check_pattern(pattern: &Pattern, world: &World) -> Result<(), MissingAsset> {
    match world.get_resource::<DataRegistry>() {
        Some(data) if data.get::<PatternEntry>(&pattern.entry).is_none() => Err(MissingAsset::new(
            PATTERN,
            "patterns entry",
            pattern.entry.as_str(),
        )),
        _ => Ok(()),
    }
}

/// The crowd's counts (8.14's first plan), a World resource the AI plugins
/// insert: the index's members and far members at its last build, the
/// steers and stands so far, the slots held, and Step 6's refreshes.
///
/// ```
/// use tungsten_kit::CrowdCounts;
///
/// let counts = CrowdCounts::default();
/// assert_eq!((counts.members(), counts.steered(), counts.stood()), (0, 0, 0));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CrowdCounts {
    pub(crate) members: u64,
    pub(crate) far: u64,
    pub(crate) steered: u64,
    pub(crate) stood: u64,
    pub(crate) slotted: u64,
    pub(crate) refreshed: u64,
    pub(crate) deferred: u64,
}

impl CrowdCounts {
    /// The index's members at its last build.
    #[must_use]
    pub fn members(&self) -> u64 {
        self.members
    }

    /// The index's far members at its last build.
    #[must_use]
    pub fn far(&self) -> u64 {
        self.far
    }

    /// The steers that moved a holder, cumulative.
    #[must_use]
    pub fn steered(&self) -> u64 {
        self.steered
    }

    /// The steers that stood a holder, cumulative.
    #[must_use]
    pub fn stood(&self) -> u64 {
        self.stood
    }

    /// The slots held at the last steer.
    #[must_use]
    pub fn slotted(&self) -> u64 {
        self.slotted
    }

    /// The influence refreshes run, cumulative (Step 6).
    #[must_use]
    pub fn refreshed(&self) -> u64 {
        self.refreshed
    }

    /// The influence refreshes left waiting at a step's end by the step
    /// cap's share or the refreshes' budget, a waiting refresh counted each
    /// step it waits, cumulative (Step 6).
    #[must_use]
    pub fn deferred(&self) -> u64 {
        self.deferred
    }
}

/// One direction of a steer's map.
#[derive(Debug, Clone, PartialEq)]
pub struct SteerDirection {
    /// The direction, a unit vector.
    pub direction: Vec2,
    /// Its interest, summed over the contributors.
    pub interest: f32,
    /// The contributor that wrote the most of it.
    pub interest_by: Option<&'static str>,
    /// Its danger, the largest any contributor wrote, 0 to 1.
    pub danger: f32,
    /// The contributor that wrote it.
    pub danger_by: Option<&'static str>,
    /// Masked: its danger past the lowest by more than the tolerance.
    pub masked: bool,
}

/// Why a holder steers as it does (8.14's first plan), the record
/// [`explain_steer`] makes: each direction's interest and danger with the
/// contributor that wrote the most of each, the mask, the winner, heading
/// and speed.
#[derive(Debug, Clone, PartialEq)]
pub struct SteerRecord {
    /// The holder.
    pub entity: Entity,
    /// The entry it steered by: its pattern's, or that entry's `far`.
    pub pattern: String,
    /// Game seconds at the record.
    pub game: f64,
    /// The map, direction by direction.
    pub directions: Vec<SteerDirection>,
    /// The winning direction; `None` stands.
    pub winner: Option<usize>,
    /// The heading chosen, a unit vector; zero when it stands.
    pub heading: Vec2,
    /// The speed chosen, 0 to 1.
    pub speed: f32,
}

impl fmt::Display for SteerRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "steer {:?} by `{}` at {:.2}s",
            self.entity, self.pattern, self.game
        )?;
        for (i, direction) in self.directions.iter().enumerate() {
            let mark = if self.winner == Some(i) {
                ">"
            } else if direction.masked {
                "x"
            } else {
                " "
            };
            writeln!(
                f,
                "  {mark} {i:>2}  interest {:.2} {}  danger {:.2} {}",
                direction.interest,
                direction.interest_by.unwrap_or("-"),
                direction.danger,
                direction.danger_by.unwrap_or("-"),
            )?;
        }
        match self.winner {
            Some(winner) => write!(
                f,
                "  heading ({:.2}, {:.2}) speed {:.2} by direction {winner}",
                self.heading.x, self.heading.y, self.speed
            ),
            None => write!(f, "  stands: no unmasked interest"),
        }
    }
}

/// A holder's inputs, as the gather read them.
#[derive(Debug, Clone, Copy)]
struct HolderIn {
    entity: Entity,
    /// Its order key's number, its draws' key.
    key: u64,
    centre: Vec2,
    radius: f32,
    /// Its mover's speed at its last step, px/s.
    speed: f32,
    /// The entry it steers by, in the snapshot.
    entry: usize,
    path: Option<(Vec2, f32)>,
    last: Option<Vec2>,
    /// Its grid in the snapshot's `NavGrids`, for `walls`.
    grid: Option<usize>,
    /// Its targets' first slot, one a contributor.
    targets: usize,
    /// Its floor under a `Floors` table (redo 8.13): it steers by its
    /// floor's neighbours alone.
    floor: Option<i8>,
}

/// A resolved target, as the snapshot holds it.
#[derive(Debug, Clone, Copy)]
struct TargetIn {
    point: Vec2,
    velocity: Vec2,
    facing: Option<Vec2>,
    /// The point of the slot its holder holds about it, for the entry's
    /// first `surround` or `formation`.
    slot: Option<Vec2>,
}

/// A contributor's place in the step's tables: its neighbours' filter
/// bit (none for no filter; past the 64, which only an entry put in past
/// the load check reaches, a bit no member holds), its boxes' set, or its
/// layer's place in the [`Influence`].
#[derive(Debug, Clone, Copy, Default)]
struct Slot {
    bit: Option<u8>,
    rects: Option<usize>,
    layer: Option<usize>,
}

/// An entry as the steps read it, kept between steps.
#[derive(Debug, Clone)]
struct EntryRead {
    id: String,
    entry: PatternEntry,
    units: [Vec2; MOST_DIRECTIONS],
    slots: Vec<Slot>,
}

impl EntryRead {
    /// The place in `influence` of the layer each `influence` contributor
    /// reads: on the entry's first read, and again each gather, as the
    /// layers may have changed.
    fn read_layers(&mut self, influence: Option<&Influence>) {
        for (slot, contributor) in self.slots.iter_mut().zip(&self.entry.contributors) {
            if let Contributor::Influence(fields) = contributor {
                slot.layer = influence.and_then(|influence| influence.layer_of(&fields.layer));
            }
        }
    }
}

/// A hazards or areas filter's boxes this step, each with the entity it
/// belongs to (none for a cell).
#[derive(Debug, Clone)]
struct RectSet {
    hazard: bool,
    filter: TagFilter,
    rects: Vec<(Option<Entity>, Rect)>,
}

/// The step's snapshot: moved into the workers' map with the index, the
/// grids and the influence maps, and back.
#[derive(Default)]
struct Snapshot {
    index: Neighbours,
    grids: NavGrids,
    influence: Influence,
    entries: Vec<EntryRead>,
    holders: Vec<HolderIn>,
    targets: Vec<Option<TargetIn>>,
    /// The neighbours' filters, a bit each, kept between steps.
    filters: Vec<TagFilter>,
    /// Each index member's filter bits, by its place in the index.
    bits: Vec<u64>,
    sets: Vec<RectSet>,
    /// The index's largest member radius.
    most_radius: f32,
    game: f64,
    seed: u64,
}

impl Snapshot {
    fn view(&self) -> View<'_> {
        View {
            index: &self.index,
            grids: &self.grids,
            influence: &self.influence,
            entries: &self.entries,
            targets: &self.targets,
            bits: &self.bits,
            sets: &self.sets,
            most_radius: self.most_radius,
            game: self.game,
            seed: self.seed,
        }
    }
}

/// What a steer reads: the snapshot, or for [`explain_steer`] the World's
/// index, grids and influence maps beside one holder's tables.
#[derive(Clone, Copy)]
struct View<'a> {
    index: &'a Neighbours,
    grids: &'a NavGrids,
    influence: &'a Influence,
    entries: &'a [EntryRead],
    targets: &'a [Option<TargetIn>],
    bits: &'a [u64],
    sets: &'a [RectSet],
    most_radius: f32,
    game: f64,
    seed: u64,
}

/// One holder's map and choice from `view`: the steer the workers map and
/// [`explain_steer`] reads.
fn steer_one(view: &View<'_>, holder: &HolderIn) -> (ContextMap, Choice) {
    let read = &view.entries[holder.entry];
    let entry = &read.entry;
    let n = entry.n();
    let units = &read.units[..n];
    let mut map = ContextMap::new(n);
    let mut writes = Writes::default();
    for (c, contributor) in entry.contributors.iter().enumerate() {
        writes.clear();
        let target = view.targets[holder.targets + c];
        let centre = holder.centre;
        match contributor {
            Contributor::Path(_) => context::path(&mut writes, units, holder.path),
            Contributor::Seek(seek) => {
                if let Some(target) = target {
                    context::seek(
                        &mut writes,
                        units,
                        centre,
                        holder.speed,
                        target.point,
                        target.velocity,
                        seek.lead,
                        seek.arrive,
                    );
                }
            }
            Contributor::Flee(flee) => {
                if let Some(target) = target {
                    context::flee(
                        &mut writes,
                        units,
                        centre,
                        target.point,
                        target.velocity,
                        flee.range,
                        flee.lead,
                    );
                }
            }
            Contributor::Wander(wander) => {
                let angle = context::wander_angle(
                    view.game,
                    wander.every,
                    wander.spread.to_radians(),
                    |period| keyed_unit(view.seed, holder.key, period),
                );
                context::wander(&mut writes, units, angle);
            }
            Contributor::KeepRange(range) => {
                if let Some(target) = target {
                    context::keep_range(
                        &mut writes,
                        units,
                        centre,
                        target.point,
                        range.near,
                        range.far,
                    );
                }
            }
            Contributor::Strafe(strafe) => {
                if let Some(target) = target {
                    let period = (view.game / f64::from(strafe.switch)).max(0.0).floor() as u64;
                    let draw = keyed_unit(view.seed, holder.key, period);
                    context::strafe(&mut writes, units, centre, target.point, draw);
                }
            }
            Contributor::Follow(trail) => {
                if let Some(target) = target {
                    let heading = Some(target.velocity)
                        .filter(|velocity| *velocity != Vec2::ZERO)
                        .or(target.facing);
                    context::follow(
                        &mut writes,
                        units,
                        centre,
                        target.point,
                        heading,
                        trail.distance,
                        trail.arrive,
                    );
                }
            }
            Contributor::Separation(separation) => {
                let bit = read.slots[c].bit;
                let reach = separation.radius + holder.radius + view.most_radius;
                view.index
                    .within_at(centre, reach, holder.floor, |at, member| {
                        if member.entity != holder.entity && passes(view, bit, at) {
                            context::separate(
                                &mut writes,
                                units,
                                centre,
                                holder.radius,
                                member.centre,
                                member.radius,
                                separation.radius,
                            );
                        }
                    });
            }
            Contributor::Alignment(Alignment { radius, .. })
            | Contributor::Cohesion(Cohesion { radius, .. }) => {
                // The neighbours' mean velocity, or their mean centre.
                let bit = read.slots[c].bit;
                let velocities = matches!(contributor, Contributor::Alignment(_));
                let (mut sum, mut count) = (Vec2::ZERO, 0_u32);
                view.index
                    .within_at(centre, *radius, holder.floor, |at, member| {
                        if member.entity != holder.entity && passes(view, bit, at) {
                            sum += if velocities {
                                member.velocity
                            } else {
                                member.centre
                            };
                            count += 1;
                        }
                    });
                if count > 0 {
                    let mean = sum / count as f32;
                    if velocities {
                        context::align(&mut writes, units, mean, holder.speed);
                    } else {
                        context::cohere(&mut writes, units, centre, mean, *radius);
                    }
                }
            }
            // `queue` scales the speed the choice makes and `pass` reads the
            // others' interest: both below.
            Contributor::Queue(_) | Contributor::Pass(_) => continue,
            Contributor::Walls(walls) => {
                if let Some(grid) = holder.grid.and_then(|grid| view.grids.grids.get(grid)) {
                    let cells = Cells {
                        origin: grid.origin,
                        cell: grid.cell,
                        width: grid.width,
                        height: grid.height,
                        blocked: &grid.blocked,
                    };
                    context::walls(&mut writes, units, &cells, centre, walls.reach);
                }
            }
            Contributor::Hazards(Hazards { reach, .. })
            | Contributor::Areas(Areas { reach, .. }) => {
                if let Some(set) = read.slots[c].rects.and_then(|set| view.sets.get(set)) {
                    let reach = *reach;
                    let near = reach + centre.length() * 1.0e-6;
                    let rects = set
                        .rects
                        .iter()
                        .filter(|(owner, _)| *owner != Some(holder.entity))
                        .map(|&(_, rect)| rect)
                        .filter(move |&(min, max)| {
                            let closest = centre.clamp(min, max);
                            closest.distance(centre) <= near
                        });
                    context::ray_rects(&mut writes, units, centre, reach, rects);
                }
            }
            Contributor::Surround(surround) => {
                if let Some(target) = target {
                    match target.slot {
                        Some(slot) => context::seek(
                            &mut writes,
                            units,
                            centre,
                            holder.speed,
                            slot,
                            Vec2::ZERO,
                            0.0,
                            surround.arrive,
                        ),
                        None => context::keep_range(
                            &mut writes,
                            units,
                            centre,
                            target.point,
                            (surround.wait - WAIT_BAND).max(0.0),
                            surround.wait + WAIT_BAND,
                        ),
                    }
                }
            }
            Contributor::Formation(formation) => {
                if let Some(slot) = target.and_then(|target| target.slot) {
                    context::seek(
                        &mut writes,
                        units,
                        centre,
                        holder.speed,
                        slot,
                        Vec2::ZERO,
                        0.0,
                        formation.arrive,
                    );
                }
            }
            Contributor::Influence(influence) => {
                if let Some(layer) = read.slots[c].layer {
                    context::influence(
                        &mut writes,
                        units,
                        centre,
                        influence.reach,
                        influence.above,
                        |point| view.influence.level(layer, point, view.game),
                    );
                }
            }
        }
        map.add(c as u8, contributor.weight(), &writes);
    }
    pass_side(view, holder, read, &mut map, &mut writes);
    let choice = context::choose(&map, units, entry.tolerance, entry.inertia, holder.last);
    let factor = if choice.winner.is_some() {
        queue_factor(view, holder, read, choice.heading)
    } else {
        1.0
    };
    (map, choice.queued(factor))
}

/// Each `pass` contributor's interest, once the others have written: a
/// lobe about the reference, the direction of their summed interest, turned
/// to the right, as strong as the strongest head-on neighbour ahead of it
/// ([`context::pass_strength`]'s greatest).
fn pass_side(
    view: &View<'_>,
    holder: &HolderIn,
    read: &EntryRead,
    map: &mut ContextMap,
    writes: &mut Writes,
) {
    let units = &read.units[..map.n];
    let Some(reference) = map.wanted(units) else {
        return;
    };
    for (c, contributor) in read.entry.contributors.iter().enumerate() {
        let Contributor::Pass(pass) = contributor else {
            continue;
        };
        let bit = read.slots[c].bit;
        let reach = pass.reach + holder.radius + view.most_radius;
        let mut strength = 0.0_f32;
        view.index
            .within_at(holder.centre, reach, holder.floor, |at, member| {
                if member.entity != holder.entity && passes(view, bit, at) {
                    strength = strength.max(context::pass_strength(
                        reference,
                        member.centre - holder.centre,
                        holder.radius + member.radius,
                        member.velocity,
                        pass.reach,
                    ));
                }
            });
        writes.clear();
        writes.lobe(units, context::right_of(reference), strength);
        map.add(c as u8, contributor.weight(), writes);
    }
}

/// Whether the member at `at` in the index passes the filter whose bit is
/// `bit`; every member without one.
fn passes(view: &View<'_>, bit: Option<u8>, at: usize) -> bool {
    bit.is_none_or(|bit| {
        let mask = 1_u64.checked_shl(u32::from(bit)).unwrap_or(0);
        view.bits.get(at).is_some_and(|bits| bits & mask != 0)
    })
}

/// The queue's factor on `holder`'s speed along `heading`: over each
/// `queue` contributor's neighbours, the least of 1 − its weight × (1 − the
/// neighbour's factor), so at weight 1 a neighbour's own; 1 without one.
fn queue_factor(view: &View<'_>, holder: &HolderIn, read: &EntryRead, heading: Vec2) -> f32 {
    let mut factor = 1.0_f32;
    for (c, contributor) in read.entry.contributors.iter().enumerate() {
        let Contributor::Queue(queue) = contributor else {
            continue;
        };
        let bit = read.slots[c].bit;
        let reach = queue.gap + holder.radius + view.most_radius;
        view.index
            .within_at(holder.centre, reach, holder.floor, |at, member| {
                if member.entity != holder.entity && passes(view, bit, at) {
                    let own = context::queue_factor(
                        heading,
                        member.centre - holder.centre,
                        holder.radius + member.radius,
                        queue.gap,
                    );
                    factor = factor.min(1.0 - queue.weight * (1.0 - own));
                }
            });
    }
    factor.clamp(0.0, 1.0)
}

/// The workers' map: each holder of `range` steered alone.
fn steer_range(snapshot: &Snapshot, range: Range<usize>, out: &mut Vec<Choice>) {
    let view = snapshot.view();
    for holder in &snapshot.holders[range] {
        out.push(steer_one(&view, holder).1);
    }
}

/// Why `entity`'s pattern is left alone: another drive beside it, or no
/// top-down mover.
fn refused(world: &World, entity: Entity) -> Option<&'static str> {
    if !world.has::<TopDownMover>(entity) {
        Some("no top_down_mover to steer")
    } else if world.get::<Steering>(entity).is_some_and(Steering::is_on) {
        Some("beside a steering that is on")
    } else if world.has::<PlatformerController>(entity) {
        Some("beside a platformer_controller")
    } else if world.has::<Follower>(entity) {
        Some("beside a follow")
    } else if world.has::<Orbit>(entity) {
        Some("beside an orbit")
    } else if world.has::<PathFollower>(entity) {
        Some("beside a path_follower")
    } else if world.has::<LinearMotion>(entity) {
        Some("beside a linear_motion")
    } else {
        None
    }
}

/// Whether a pattern steers `entity` (8.14): it holds one beside no other
/// drive, so its navigator records the heading the pattern's `path` reads
/// and writes no intent.
pub(crate) fn steers(world: &World, entity: Entity) -> bool {
    world.has::<Pattern>(entity) && refused(world, entity).is_none()
}

/// Whether `entity`'s mind holds it: its tags pass its entry's `hold`.
fn held(world: &World, entity: Entity) -> bool {
    world
        .get::<Mind>(entity)
        .and_then(|mind| entry_of(world, mind))
        .is_some_and(|entry| holds(world, entity, entry))
}

/// The entry `entity` steers by: its pattern's, or with [`AiDetail`] and
/// far, that entry's `far` when it names one. `None` when either is gone.
fn entry_for<'w>(
    world: &'w World,
    pattern: &'w Pattern,
    band: AiBand,
) -> Option<(&'w str, &'w PatternEntry)> {
    let data = world.get_resource::<DataRegistry>()?;
    let entry = data.get::<PatternEntry>(&pattern.entry)?;
    if band == AiBand::Far
        && world.has_resource::<AiDetail>()
        && let Some(far) = &entry.far
    {
        return data
            .get::<PatternEntry>(far)
            .map(|entry| (far.as_str(), entry));
    }
    Some((pattern.entry.as_str(), entry))
}

/// The member of `index` that `entity` is, by `by_id` (entity index,
/// member place), sorted.
fn member_of<'i>(
    index: &'i Neighbours,
    by_id: &[(u32, u32)],
    entity: Entity,
) -> Option<&'i super::neighbours::Member> {
    let at = by_id
        .binary_search_by_key(&entity.id(), |&(id, _)| id)
        .ok()?;
    index
        .members()
        .get(by_id[at].1 as usize)
        .filter(|member| member.entity == entity)
}

/// A target's live velocity: its `Velocity`, else its mover's last.
fn velocity_of(world: &World, entity: Entity) -> Vec2 {
    world.get::<Velocity>(entity).map_or_else(
        || {
            world
                .get::<TopDownMover>(entity)
                .map_or(Vec2::ZERO, TopDownMover::velocity)
        },
        |velocity| velocity.0,
    )
}

/// The tables one gather fills: the step's, or [`explain_steer`]'s for one
/// holder, the slots its holders take a copy's, a new entry's layers read
/// from `influence`.
struct Tables<'a> {
    entries: &'a mut Vec<EntryRead>,
    holders: &'a mut Vec<HolderIn>,
    targets: &'a mut Vec<Option<TargetIn>>,
    filters: &'a mut Vec<TagFilter>,
    sets: &'a mut Vec<RectSet>,
    slots: &'a mut Slots,
    influence: Option<&'a Influence>,
}

impl Tables<'_> {
    /// The entry `id` in the tables, read on its first use: its place.
    /// The gather empties the tables when the registry's entries change.
    fn entry(&mut self, id: &str, entry: &PatternEntry) -> usize {
        if let Some(at) = self.entries.iter().position(|read| read.id == id) {
            return at;
        }
        // Each contributor's filter bit, the filters kept with the reads.
        let slots = entry
            .contributors
            .iter()
            .map(|contributor| Slot {
                bit: contributor.member_filter().map(|filter| {
                    let bit = self
                        .filters
                        .iter()
                        .position(|known| known == filter)
                        .unwrap_or_else(|| {
                            self.filters.push(filter.clone());
                            self.filters.len() - 1
                        });
                    u8::try_from(bit).unwrap_or(u8::MAX)
                }),
                rects: None,
                layer: None,
            })
            .collect();
        let mut read = EntryRead {
            id: id.to_owned(),
            entry: entry.clone(),
            units: directions(entry.n()),
            slots,
        };
        read.read_layers(self.influence);
        self.entries.push(read);
        self.entries.len() - 1
    }

    /// The step's box sets for each hazards and areas contributor of the
    /// entry at `at`, made on first use in the step.
    fn rects(&mut self, world: &World, at: usize, used: &mut Vec<bool>) {
        for c in 0..self.entries[at].entry.contributors.len() {
            let Some((hazard, filter)) = self.entries[at].entry.contributors[c].rect_filter()
            else {
                continue;
            };
            let set = self
                .sets
                .iter()
                .position(|set| set.hazard == hazard && set.filter == *filter)
                .unwrap_or_else(|| {
                    self.sets.push(RectSet {
                        hazard,
                        filter: filter.clone(),
                        rects: Vec::new(),
                    });
                    used.push(false);
                    self.sets.len() - 1
                });
            if !used[set] {
                used[set] = true;
                let set = &mut self.sets[set];
                set.rects.clear();
                if set.hazard {
                    hazard_rects(world, &set.filter, &mut set.rects);
                } else {
                    area_rects(world, &set.filter, &mut set.rects);
                }
            }
            self.entries[at].slots[c].rects = Some(set);
        }
    }
}

/// The cells carrying a status whose tags pass `filter`, as boxes.
fn hazard_rects(world: &World, filter: &TagFilter, out: &mut Vec<(Option<Entity>, Rect)>) {
    let Some(statuses) = world.get_resource::<TileStatuses>() else {
        return;
    };
    for (cell, instances) in &statuses.cells {
        if instances.is_empty() {
            continue;
        }
        let Some(data) = cell.data(world) else {
            continue;
        };
        let size = Vec2::new(data.tile_width as f32, data.tile_height as f32);
        let min = cell.origin() + Vec2::new(cell.col as f32, cell.row as f32) * size;
        if filter.matches(Some(&tags_of(world, cell))) {
            out.push((None, (min, min + size)));
        }
    }
}

/// The colliders of the entities whose tags pass `filter`, as boxes, in
/// the World's order.
fn area_rects(world: &World, filter: &TagFilter, out: &mut Vec<(Option<Entity>, Rect)>) {
    let start = out.len();
    out.extend(
        world
            .query::<(
                Entity,
                &Tags,
                &Collider,
                Option<&Position>,
                Option<&Transform>,
            )>()
            .filter(|(_, tags, ..)| filter.matches(Some(tags)))
            .filter_map(|(entity, _, collider, position, transform)| {
                let at = position.map(|p| p.0).or(transform.map(|t| t.position))?;
                let centre = at + collider.offset;
                let half = collider.shape.half_extents();
                Some((Some(entity), (centre - half, centre + half)))
            }),
    );
    let order = order_of(world);
    out[start..].sort_by_key(|(entity, _)| entity.map(|entity| order.key(entity)));
}

/// Gathers `entity`'s inputs into `tables`, its targets resolved by
/// `resolver` through `lookup`: `None` when its entry is gone or it has no
/// point.
#[allow(clippy::too_many_arguments)]
fn gather_one(
    world: &World,
    entity: Entity,
    band: AiBand,
    grids: Option<&NavGrids>,
    resolver: &mut Resolver,
    lookup: &dyn Fn(Entity) -> Option<Vec2>,
    tables: &mut Tables<'_>,
    used: &mut Vec<bool>,
) -> Option<HolderIn> {
    let pattern = world.get::<Pattern>(entity)?;
    let (id, entry) = entry_for(world, pattern, band)?;
    let centre = lookup(entity)?;
    let at = tables.entry(id, entry);
    tables.rects(world, at, used);
    let radius = world
        .get::<Collider>(entity)
        .map_or(pattern.radius, |collider| {
            collider.shape.half_extents().max_element()
        });
    let targets = tables.targets.len();
    // The entry's first `surround` or `formation` keeps, takes or drops
    // the holder's one slot, in the gather's order (§2.7).
    let mut reserving = true;
    let mut took = false;
    for contributor in &tables.entries[at].entry.contributors {
        let kind = contributor.slot_kind().filter(|_| reserving);
        reserving &= kind.is_none();
        let resolved = contributor.target().and_then(|target| {
            let (aimed, point) = resolver.resolve_by(world, target, entity, centre, lookup)?;
            let velocity = aimed.map_or(Vec2::ZERO, |aimed| velocity_of(world, aimed));
            let facing = aimed
                .and_then(|aimed| world.get::<Facing>(aimed))
                .map(Facing::direction)
                .filter(|facing| *facing != Vec2::ZERO);
            let slot = kind.zip(aimed).and_then(|(kind, aimed)| {
                took = true;
                let anchor = Anchor {
                    entity: aimed,
                    centre: point,
                    velocity,
                    facing,
                };
                tables.slots.take(world, entity, centre, kind, &anchor)
            });
            Some(TargetIn {
                point,
                velocity,
                facing,
                slot,
            })
        });
        tables.targets.push(resolved);
    }
    if !took {
        tables.slots.release(entity);
    }
    let walls = tables.entries[at]
        .entry
        .contributors
        .iter()
        .any(Contributor::reads_walls);
    let grid = if walls {
        grids.and_then(|grids| {
            let sight = Sight::of(&mover_filter(world, entity));
            grids
                .grids
                .iter()
                .position(|grid| grid.sight == sight && grid.cell_under(centre).is_some())
        })
    } else {
        None
    };
    Some(HolderIn {
        entity,
        key: order_of(world).key(entity).1,
        centre,
        radius,
        speed: world
            .get::<TopDownMover>(entity)
            .map_or(0.0, |mover| mover.velocity().length()),
        entry: at,
        path: world.get::<Navigator>(entity).and_then(Navigator::heading),
        last: pattern.heading,
        grid,
        targets,
        floor: world
            .has_resource::<Floors>()
            .then(|| floor_of(world, entity)),
    })
}

/// Each index member's filter bits, by its place in the index.
fn member_bits(world: &World, index: &Neighbours, filters: &[TagFilter], out: &mut Vec<u64>) {
    out.clear();
    if filters.is_empty() {
        return;
    }
    out.extend(index.members().iter().map(|member| {
        let tags = world.get::<Tags>(member.entity);
        filters
            .iter()
            .take(MOST_FILTERS)
            .enumerate()
            .fold(0_u64, |bits, (bit, filter)| {
                if filter.matches(tags) {
                    bits | 1 << bit
                } else {
                    bits
                }
            })
    }));
}

/// The [`STEER`] system's state, its storage kept between steps.
#[derive(Default)]
struct Steerer {
    holders: Vec<Entity>,
    resolver: Resolver,
    by_id: Vec<(u32, u32)>,
    snapshot: Snapshot,
    used: Vec<bool>,
    out: Vec<Choice>,
    /// The kept holders the gather dropped: their entry gone or no point.
    dropped: Vec<Entity>,
    warned: HashSet<(Entity, &'static str)>,
    step: u64,
}

impl Steerer {
    fn run(&mut self, world: &mut World) {
        if !world.has_any::<Pattern>() {
            // No holder names a slot's contributor: every slot drops.
            if let Some(slots) = world.get_resource_mut::<Slots>()
                && !slots.is_empty()
            {
                *slots = Slots::default();
                if let Some(counts) = world.get_resource_mut::<CrowdCounts>() {
                    counts.slotted = 0;
                }
            }
            return;
        }
        let dt = step_dt(world);
        if dt <= 0.0 {
            return;
        }
        self.step += 1;
        let order = order_of(world);
        self.holders.clear();
        self.holders.extend(
            world
                .query::<(Entity, &Pattern)>()
                .map(|(entity, _)| entity),
        );
        self.holders.sort_by_key(|&entity| order.key(entity));
        Stopped::of(world).drop_from(&mut self.holders);
        let slow = world
            .get_resource::<AiDetail>()
            .map(|detail| u64::from(detail.slow()));
        let mut kept = 0;
        for at in 0..self.holders.len() {
            let entity = self.holders[at];
            if let Some(why) = refused(world, entity) {
                if self.warned.insert((entity, why)) {
                    log::warn!("Pattern on {entity:?}: {why}; it is not steered");
                }
                continue;
            }
            if held(world, entity) {
                continue;
            }
            // A far holder steers every `slow`-th step, staggered by its key.
            if let Some(slow) = slow
                && band_of(world, entity) == AiBand::Far
                && !(self.step + order_of(world).key(entity).1).is_multiple_of(slow)
            {
                continue;
            }
            self.holders[kept] = entity;
            kept += 1;
        }
        self.holders.truncate(kept);
        // The grids `walls` reads: brought up to date once a step, as a
        // navigator's pass brings them, and built where a holder stands on
        // none.
        let mut taken: Option<NavGrids> = None;
        for at in 0..self.holders.len() {
            let entity = self.holders[at];
            let walls = world
                .get::<Pattern>(entity)
                .and_then(|pattern| entry_for(world, pattern, band_of(world, entity)))
                .is_some_and(|(_, entry)| entry.contributors.iter().any(Contributor::reads_walls));
            let Some(centre) = walls.then(|| centre_of(world, entity)).flatten() else {
                continue;
            };
            if taken.is_none() {
                let Some(mut grids) = world.get_resource_mut::<NavGrids>().map(std::mem::take)
                else {
                    break;
                };
                grids.refresh(world);
                grids.update_all(world);
                taken = Some(grids);
            }
            if let Some(grids) = &mut taken {
                let sight = Sight::of(&mover_filter(world, entity));
                if grids.built_at(centre, sight).is_none() {
                    grids.grid_at(world, centre, sight);
                }
            }
        }
        if let Some(grids) = taken {
            *world.resource_mut::<NavGrids>() = grids;
        }
        let taken_slots = world.get_resource_mut::<Slots>().map(std::mem::take);
        let had_slots = taken_slots.is_some();
        let mut slots = taken_slots.unwrap_or_default();
        self.gather(world, &mut slots);
        if let Some(counts) = world.get_resource_mut::<CrowdCounts>() {
            counts.slotted = slots.len() as u64;
        }
        if had_slots {
            *world.resource_mut::<Slots>() = slots;
        }
        self.stand_dropped(world);
        if self.snapshot.holders.is_empty() {
            return;
        }
        let mut snapshot = std::mem::take(&mut self.snapshot);
        let index = world.get_resource_mut::<Neighbours>().map(std::mem::take);
        let grids = world.get_resource_mut::<NavGrids>().map(std::mem::take);
        let influence = world.get_resource_mut::<Influence>().map(std::mem::take);
        let (had_index, had_grids, had_influence) =
            (index.is_some(), grids.is_some(), influence.is_some());
        snapshot.index = index.unwrap_or_default();
        snapshot.grids = grids.unwrap_or_default();
        snapshot.influence = influence.unwrap_or_default();
        self.out.clear();
        let len = snapshot.holders.len();
        let mut snapshot = tungsten_core::workers::map(
            world,
            snapshot,
            len,
            CHUNK,
            FORK_MIN,
            &mut self.out,
            steer_range,
        );
        if had_index {
            *world.resource_mut::<Neighbours>() = std::mem::take(&mut snapshot.index);
        }
        if had_grids {
            *world.resource_mut::<NavGrids>() = std::mem::take(&mut snapshot.grids);
        }
        if had_influence {
            *world.resource_mut::<Influence>() = std::mem::take(&mut snapshot.influence);
        }
        self.snapshot = snapshot;
        self.apply(world);
    }

    /// Gathers the kept holders' inputs into the snapshot, in key order,
    /// their slots kept, taken and dropped in `slots`.
    fn gather(&mut self, world: &World, slots: &mut Slots) {
        let Self {
            holders,
            resolver,
            by_id,
            snapshot,
            used,
            dropped,
            ..
        } = self;
        snapshot.holders.clear();
        snapshot.targets.clear();
        dropped.clear();
        // The reads kept between steps stand while the registry's entries
        // do: one changed or gone and the tables are made again, so the
        // filters are the live entries' alone.
        let data = world.get_resource::<DataRegistry>();
        if snapshot.entries.iter().any(|read| {
            data.and_then(|data| data.get::<PatternEntry>(&read.id)) != Some(&read.entry)
        }) {
            snapshot.entries.clear();
            snapshot.filters.clear();
            snapshot.sets.clear();
        }
        let influence = world.get_resource::<Influence>();
        for read in &mut snapshot.entries {
            read.read_layers(influence);
        }
        snapshot.game = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
        snapshot.seed = world
            .get_resource::<KitRng>()
            .map_or(KitRng::DEFAULT_SEED, KitRng::seed);
        used.clear();
        used.resize(snapshot.sets.len(), false);
        let empty = Neighbours::default();
        let index = world.get_resource::<Neighbours>().unwrap_or(&empty);
        by_id.clear();
        by_id.extend(
            index
                .members()
                .iter()
                .enumerate()
                .map(|(at, member)| (member.entity.id(), at as u32)),
        );
        by_id.sort_unstable();
        let by_id = &*by_id;
        let lookup = |entity: Entity| {
            member_of(index, by_id, entity)
                .map(|member| member.centre)
                .or_else(|| centre_of(world, entity))
        };
        // Every held slot's drops first, the stopped and held holders'
        // included (§2.7); a holder steered this step keeps, takes or
        // drops its own below.
        slots.drop_stale(world, |holder| slot_kind_of(world, index, holder));
        let grids = world.get_resource::<NavGrids>();
        resolver.begin();
        let mut tables = Tables {
            entries: &mut snapshot.entries,
            holders: &mut snapshot.holders,
            targets: &mut snapshot.targets,
            filters: &mut snapshot.filters,
            sets: &mut snapshot.sets,
            slots,
            influence,
        };
        for &entity in holders.iter() {
            let band = index.band_of(entity);
            let gathered = gather_one(
                world,
                entity,
                band,
                grids,
                resolver,
                &lookup,
                &mut tables,
                used,
            );
            if let Some(holder) = gathered {
                tables.holders.push(holder);
            } else {
                // It stands: a slot it holds goes to another.
                tables.slots.release(entity);
                dropped.push(entity);
            }
        }
        member_bits(world, index, &snapshot.filters, &mut snapshot.bits);
        snapshot.most_radius = index
            .members()
            .iter()
            .map(|member| member.radius)
            .fold(0.0, f32::max);
    }

    /// The kept holders the gather dropped stand, each warned once, so none
    /// slides on its last intent.
    fn stand_dropped(&mut self, world: &mut World) {
        for &entity in &self.dropped {
            if let Some(intent) = world.get_mut::<Intent>(entity) {
                intent.set_movement(Vec2::ZERO);
            }
            if let Some(pattern) = world.get_mut::<Pattern>(entity) {
                pattern.speed = 0.0;
            }
            if self.warned.insert((entity, "dropped")) {
                log::warn!(
                    "Pattern on {entity:?}: its entry or that entry's far is gone, or it has \
                     no point; it stands"
                );
            }
        }
        if let Some(counts) = world.get_resource_mut::<CrowdCounts>() {
            counts.stood += self.dropped.len() as u64;
        }
    }

    /// The outputs applied in key order: each holder's intent, its last
    /// heading and the counts.
    fn apply(&mut self, world: &mut World) {
        let (mut steered, mut stood) = (0, 0);
        for (holder, choice) in self.snapshot.holders.iter().zip(&self.out) {
            let entity = holder.entity;
            if !world.has::<Intent>(entity) {
                world.insert(entity, Intent::default());
            }
            if let Some(intent) = world.get_mut::<Intent>(entity) {
                intent.set_movement(choice.movement());
            }
            if let Some(pattern) = world.get_mut::<Pattern>(entity) {
                pattern.read = holder.last;
                if choice.winner.is_some() {
                    pattern.heading = Some(choice.heading);
                }
                pattern.speed = choice.speed;
            }
            if choice.winner.is_some() {
                steered += 1;
            } else {
                stood += 1;
            }
        }
        if let Some(counts) = world.get_resource_mut::<CrowdCounts>() {
            counts.steered += steered;
            counts.stood += stood;
        }
    }
}

/// The slots `holder`'s entry reserves now, by its band: its first
/// `surround` or `formation`; `None` without a pattern, its entry or one.
fn slot_kind_of(world: &World, index: &Neighbours, holder: Entity) -> Option<SlotKind> {
    let pattern = world.get::<Pattern>(holder)?;
    let (_, entry) = entry_for(world, pattern, index.band_of(holder))?;
    entry.contributors.iter().find_map(Contributor::slot_kind)
}

/// `entity`'s band at the index's last build: near without it.
fn band_of(world: &World, entity: Entity) -> AiBand {
    world
        .get_resource::<Neighbours>()
        .map_or(AiBand::Near, |index| index.band_of(entity))
}

/// `entity`'s steer as its last step made it (8.14's first plan): its map
/// from the index's snapshot and the heading its inertia last read, a
/// target that is no member read live; reserving and recording nothing in
/// the World but, when it holds [`KitExplain`], the record. `None` without
/// a pattern, its entry or a point.
#[must_use]
pub fn explain_steer(world: &World, entity: Entity) -> Option<SteerRecord> {
    let pattern = world.get::<Pattern>(entity)?;
    let band = band_of(world, entity);
    let empty = Neighbours::default();
    let index = world.get_resource::<Neighbours>().unwrap_or(&empty);
    let mut by_id: Vec<(u32, u32)> = index
        .members()
        .iter()
        .enumerate()
        .map(|(at, member)| (member.entity.id(), at as u32))
        .collect();
    by_id.sort_unstable();
    let lookup = |entity: Entity| {
        member_of(index, &by_id, entity)
            .map(|member| member.centre)
            .or_else(|| centre_of(world, entity))
    };
    let no_grids = NavGrids::default();
    let grids = world.get_resource::<NavGrids>();
    let no_influence = Influence::default();
    let (mut entries, mut holders, mut targets, mut filters, mut sets) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // A copy's slots, dropped as a gather drops them: the record takes the
    // slot its steer would and the World's stay as they are.
    let mut slots = world.get_resource::<Slots>().cloned().unwrap_or_default();
    slots.drop_stale(world, |holder| slot_kind_of(world, index, holder));
    let mut tables = Tables {
        entries: &mut entries,
        holders: &mut holders,
        targets: &mut targets,
        filters: &mut filters,
        sets: &mut sets,
        slots: &mut slots,
        influence: world.get_resource::<Influence>(),
    };
    let mut resolver = Resolver::default();
    resolver.begin();
    let mut used = Vec::new();
    let mut holder = gather_one(
        world,
        entity,
        band,
        grids,
        &mut resolver,
        &lookup,
        &mut tables,
        &mut used,
    )?;
    holder.last = pattern.read;
    let mut bits = Vec::new();
    member_bits(world, index, &filters, &mut bits);
    let view = View {
        index,
        grids: grids.unwrap_or(&no_grids),
        influence: world.get_resource::<Influence>().unwrap_or(&no_influence),
        entries: &entries,
        targets: &targets,
        bits: &bits,
        sets: &sets,
        most_radius: index
            .members()
            .iter()
            .map(|member| member.radius)
            .fold(0.0, f32::max),
        game: world.get_resource::<Time>().map_or(0.0, Time::elapsed),
        seed: world
            .get_resource::<KitRng>()
            .map_or(KitRng::DEFAULT_SEED, KitRng::seed),
    };
    let (map, choice) = steer_one(&view, &holder);
    let read = &entries[holder.entry];
    let name = |by: Option<(u8, f32)>| {
        by.and_then(|(c, _)| read.entry.contributors.get(usize::from(c)))
            .map(Contributor::name)
    };
    let directions = (0..map.n)
        .map(|i| SteerDirection {
            direction: read.units[i],
            interest: map.interest[i],
            interest_by: name(map.interest_by[i]),
            danger: map.danger[i],
            danger_by: name(map.danger_by[i]),
            masked: choice.masked & (1 << i) != 0,
        })
        .collect();
    let record = SteerRecord {
        entity,
        pattern: read.id.clone(),
        game: view.game,
        directions,
        winner: choice.winner,
        heading: choice.heading,
        speed: choice.speed,
    };
    if let Some(explain) = world.get_resource::<KitExplain>() {
        explain.push(ExplainRecord::Steer(record.clone()));
    }
    Some(record)
}

/// Sets `entity`'s pattern to the `patterns` entry `entry`: what a
/// behaviour's `pattern` step does. False without a `pattern`.
pub(crate) fn set_pattern(world: &mut World, entity: Entity, entry: &str) -> bool {
    match world.get_mut::<Pattern>(entity) {
        Some(pattern) => {
            if pattern.entry != entry {
                entry.clone_into(&mut pattern.entry);
            }
            true
        }
        None => false,
    }
}

/// The probes' holder: a slot number among the pattern holders, or the
/// first by entity of those holding a tag.
fn holder_arg(world: &World, args: &Value) -> Result<Entity, String> {
    let named = &args["entity"];
    if let Some(slot) = named.as_u64() {
        return world
            .query::<(Entity, &Pattern)>()
            .map(|(entity, _)| entity)
            .find(|entity| u64::from(entity.id()) == slot)
            .ok_or_else(|| format!("no pattern in slot {slot}"));
    }
    if let Some(tag) = named.as_str() {
        return world
            .query::<(Entity, &Tags, &Pattern)>()
            .filter(|(_, tags, _)| tags.has(tag))
            .map(|(entity, ..)| entity)
            .min_by_key(|entity| entity.id())
            .ok_or_else(|| format!("no pattern holder holds `{tag}`"));
    }
    Err("`entity`: a slot number or a tag".to_owned())
}

/// Registers the `explain_steer` and `pattern` probes, once.
fn register_probes(world: &mut World) {
    if world
        .get_resource::<ScriptHooks>()
        .is_some_and(|hooks| hooks.has_probe(EXPLAIN_STEER))
    {
        return;
    }
    world.add_script_probe(
        EXPLAIN_STEER,
        "A pattern holder's steer as its last step made it: `{\"entity\": slot or tag}`, the record's text; null without a pattern.",
        |world, args| {
            let entity = holder_arg(world, args)?;
            Ok(explain_steer(world, entity).map_or(Value::Null, |record| json!(record.to_string())))
        },
    );
    world.add_script_probe(
        PATTERN_PROBE,
        "A pattern holder's pattern, band, heading, speed and slot: `{\"entity\": slot or tag}`.",
        |world, args| {
            let entity = holder_arg(world, args)?;
            let pattern = world
                .get::<Pattern>(entity)
                .ok_or_else(|| "no pattern".to_owned())?;
            let band = match band_of(world, entity) {
                AiBand::Near => "near",
                AiBand::Far => "far",
            };
            let slot = slot_of(world, entity).map_or(Value::Null, |held| {
                json!({
                    "anchor": held.anchor().id(),
                    "of": match held.kind() {
                        SlotKind::Surround => SURROUND,
                        SlotKind::Formation => FORMATION,
                    },
                    "ring": held.ring(),
                    "slot": held.slot(),
                    "point": [held.point().x, held.point().y],
                })
            });
            Ok(json!({
                "pattern": pattern.entry,
                "band": band,
                "heading": pattern.heading.map(|heading| [heading.x, heading.y]),
                "speed": pattern.speed,
                "slot": slot,
            }))
        },
    );
}

/// The pattern's plugin (8.14's first plan): the `pattern`, `surround` and
/// `formation` components, the `patterns` kind, [`CrowdCounts`],
/// [`Slots`], the probes and [`STEER`] in the intent phase after the
/// navigators, idle without a pattern. It calls the index and queue's
/// setup once.
pub struct PatternPlugin;

impl Plugin for PatternPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        ensure_crowd(schedule, world);
        register_rows::<Pattern>(world, "Pattern");
        register_slots(world);
        world.register_data_kind_with_assets::<PatternEntry>(PATTERNS, check_entry);
        describe_patterns(world);
        world.register_component_with_assets(
            PATTERN,
            check_pattern,
            |pattern: Pattern, _: &SpawnContext<'_>| (pattern, Intent::default()),
        );
        register_probes(world);
        let mut steerer = Steerer::default();
        schedule.add(
            Phase::Intent.stage(),
            Phase::Intent
                .join(system(STEER, move |world: &mut World| steerer.run(world)))
                .after_if_present(NAVIGATE),
        );
    }
}

/// The component's, the kind's and the shapes' descriptions.
fn describe_patterns(world: &mut World) {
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
    let weight = || {
        FieldDescription::new(
            "weight",
            FieldType::F32 {
                min: Bound::Inclusive(0.0),
                max: Bound::Inclusive(MOST_WEIGHT),
            },
            "its writes' weight; danger stops at 1 after it",
        )
        .default("1.0")
    };
    let of = || {
        FieldDescription::new(
            "of",
            FieldType::Shape(TARGET_SHAPE),
            "what it aims at: the source, the nearest by tags within a range, or a point",
        )
    };
    describe(
        world,
        ComponentDescription::new(
            PATTERN,
            "A top-down mover steered by context: its `patterns` entry's contributors write interest and danger over its directions and it moves along the unmasked direction of most interest.",
        )
        .field(FieldDescription::new(
            "pattern",
            FieldType::Data(PATTERNS),
            "its `patterns` entry's ID",
        ))
        .field(
            number(
                "radius",
                Bound::Inclusive(0.0),
                "px, its size without a body: its gap to neighbours",
            )
            .default("8.0"),
        )
        .genre(TOP_DOWN)
        .genre(RPG)
        .genre(SHOOTER)
        .genre(ARPG)
        .sample(r#"{ "pattern": "pursue" }"#)
        .roundtrip(round_trip::<Pattern>),
    );
    describe_kind(
        world,
        PATTERNS,
        "A `pattern_entry`: a pattern's directions, tolerance, inertia, far entry and contributors.",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            PATTERN_ENTRY,
            "How a pattern steers: interest summed and danger at its largest over the contributors, a direction past the lowest danger by more than the tolerance masked, the unmasked direction of most interest chosen with inertia toward the last heading.",
        )
        .field(
            FieldDescription::new(
                "directions",
                FieldType::U32 {
                    min: Some(LEAST_DIRECTIONS as u32),
                    max: Some(MOST_DIRECTIONS as u32),
                },
                "the directions it weighs, evenly about it from east",
            )
            .default("16"),
        )
        .field(
            number(
                "tolerance",
                Bound::Inclusive(0.0),
                "danger past the lowest a direction may carry and stay open",
            )
            .default("0.05"),
        )
        .field(
            number(
                "inertia",
                Bound::Inclusive(0.0),
                "interest added, for the choice alone, to the direction nearest its last heading",
            )
            .default("0.1"),
        )
        .field(
            FieldDescription::new(
                "far",
                FieldType::Data(PATTERNS),
                "the entry a far holder steers by under the level of detail; not its own",
            )
            .default("null"),
        )
        .field(FieldDescription::new(
            "contributors",
            FieldType::List(Box::new(FieldType::Shape(CONTRIBUTOR))),
            "1 to 16",
        ))
        .sample(r#"{ "contributors": [{ "path": {} }, { "walls": {} }] }"#)
        .roundtrip(round_trip::<PatternEntry>),
    );
    let form = |name: &'static str, what: &'static str| {
        FieldDescription::new(name, FieldType::Shape(form_shape(name)), what)
    };
    describe_shape(
        world,
        ComponentDescription::new(
            CONTRIBUTOR,
            "One contributor of a pattern: exactly one of its forms, each with a weight.",
        )
        .one_of()
        .field(form(
            "path",
            "interest toward its navigator's heading at its pace",
        ))
        .field(form(
            "seek",
            "interest toward a target, led by its velocity, easing within `arrive`",
        ))
        .field(form(
            "flee",
            "within `range` of a target, interest away and danger toward",
        ))
        .field(form(
            "wander",
            "interest toward a heading drawn each period, eased",
        ))
        .field(form(
            "keep_range",
            "interest toward a target past `far`, away inside `near`, along its tangents between",
        ))
        .field(form(
            "strafe",
            "interest along a tangent about a target, drawn each `switch`",
        ))
        .field(form(
            "follow",
            "interest toward the point `distance` behind a target",
        ))
        .field(form(
            "separation",
            "danger toward each neighbour closer than `radius`",
        ))
        .field(form(
            "alignment",
            "interest along the mean velocity of its neighbours within `radius`",
        ))
        .field(form(
            "cohesion",
            "interest toward the mean centre of its neighbours within `radius`",
        ))
        .field(form(
            "queue",
            "its speed cut behind a neighbour ahead closer than `gap`",
        ))
        .field(form(
            "pass",
            "interest to the right of what its other contributors want while a neighbour ahead within `reach` comes against it",
        ))
        .field(form(
            "walls",
            "danger toward the blocked cells of its grid within `reach`",
        ))
        .field(form(
            "hazards",
            "danger toward the cells whose statuses pass `with` within `reach`",
        ))
        .field(form(
            "areas",
            "danger toward the colliders whose tags pass `with` within `reach`",
        ))
        .field(form(
            "surround",
            "interest toward the slot it holds about a target's `surround`, else its range kept at `wait`",
        ))
        .field(form(
            "formation",
            "interest toward the slot it holds in an anchor's `formation`",
        ))
        .field(form(
            "influence",
            "danger along each direction where an `influence` layer's level passes `above`",
        ))
        .sample(r#"{ "walls": {} }"#)
        .roundtrip(round_trip::<Contributor>),
    );
    describe_shape(
        world,
        ComponentDescription::new(form_shape("path"), "`path`: its weight alone.")
            .field(weight())
            .sample("{}")
            .roundtrip(round_trip::<PathFields>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("seek"),
            "`seek`: interest toward the target's point plus its velocity times the lead or the time to reach it, whichever is less.",
        )
        .field(of())
        .field(number("lead", Bound::Inclusive(0.0), "seconds of the target's velocity led at most").default("0.0"))
        .field(number("arrive", Bound::Inclusive(0.0), "px within which interest eases to 0").default("0.0"))
        .field(weight())
        .sample(r#"{ "of": { "source": {} } }"#)
        .roundtrip(round_trip::<Seek>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("flee"),
            "`flee`: within its range of the target's led point, interest away and danger toward, both 1 − distance / range.",
        )
        .field(of())
        .field(number("range", Bound::Exclusive(0.0), "px it flees within").default("160.0"))
        .field(number("lead", Bound::Inclusive(0.0), "seconds of the target's velocity led").default("0.0"))
        .field(weight())
        .sample(r#"{ "of": { "source": {} } }"#)
        .roundtrip(round_trip::<Flee>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("wander"),
            "`wander`: interest toward a heading drawn each period within its spread of east by the holder's key, eased from one to the next.",
        )
        .field(number("every", Bound::Exclusive(0.0), "seconds a period").default("1.5"))
        .field(
            FieldDescription::new(
                "spread",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Inclusive(360.0),
                },
                "degrees about east the heading is drawn within",
            )
            .default("360.0"),
        )
        .field(weight())
        .sample("{}")
        .roundtrip(round_trip::<Wander>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("keep_range"),
            "`keep_range`: interest toward the target past `far`, away inside `near`, along both tangents at half strength between.",
        )
        .field(of())
        .field(number("near", Bound::Inclusive(0.0), "px inside which it backs away").default("96.0"))
        .field(number("far", Bound::Inclusive(0.0), "px past which it closes").default("160.0"))
        .field(weight())
        .sample(r#"{ "of": { "source": {} } }"#)
        .roundtrip(round_trip::<KeepRange>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("strafe"),
            "`strafe`: interest along the tangent about the target that a draw by the holder's key picks each `switch` seconds.",
        )
        .field(of())
        .field(number("switch", Bound::Exclusive(0.0), "seconds between draws").default("2.0"))
        .field(weight())
        .sample(r#"{ "of": { "source": {} } }"#)
        .roundtrip(round_trip::<Strafe>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("follow"),
            "`follow`: interest toward the point `distance` behind the target along its heading (velocity, else facing), easing within `arrive`.",
        )
        .field(of())
        .field(number("distance", Bound::Inclusive(0.0), "px behind the target").default("48.0"))
        .field(number("arrive", Bound::Inclusive(0.0), "px within which interest eases to 0").default("24.0"))
        .field(weight())
        .sample(r#"{ "of": { "source": {} } }"#)
        .roundtrip(round_trip::<Trail>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("separation"),
            "`separation`: danger toward each neighbour passing `with` whose gap, its distance less both radii, is under `radius`: 1 − gap / radius.",
        )
        .field(
            FieldDescription::new("with", FieldType::Filter, "the neighbours it keeps apart from; every one without it")
                .default("null"),
        )
        .field(number("radius", Bound::Exclusive(0.0), "px of gap it keeps").default("24.0"))
        .field(weight())
        .sample("{}")
        .roundtrip(round_trip::<Separation>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("alignment"),
            "`alignment`: interest along the mean velocity of the neighbours passing `with` within `radius`, its strength that mean's length over the holder's speed, at most 1.",
        )
        .field(
            FieldDescription::new("with", FieldType::Filter, "the neighbours it aligns with; every one without it")
                .default("null"),
        )
        .field(number("radius", Bound::Exclusive(0.0), "px it reads neighbours within").default("64.0"))
        .field(weight())
        .sample("{}")
        .roundtrip(round_trip::<Alignment>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("cohesion"),
            "`cohesion`: interest toward the mean centre of the neighbours passing `with` within `radius`, its strength the distance to it over `radius`.",
        )
        .field(
            FieldDescription::new("with", FieldType::Filter, "the neighbours it keeps with; every one without it")
                .default("null"),
        )
        .field(number("radius", Bound::Exclusive(0.0), "px it reads neighbours within").default("96.0"))
        .field(weight())
        .sample("{}")
        .roundtrip(round_trip::<Cohesion>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("queue"),
            "`queue`: a neighbour passing `with` within 45° of the heading and closer than `gap` past both radii cuts the speed to its gap over `gap`, whatever its own speed; the weight scales the cut.",
        )
        .field(
            FieldDescription::new("with", FieldType::Filter, "the neighbours it queues behind; every one without it")
                .default("null"),
        )
        .field(number("gap", Bound::Exclusive(0.0), "px it keeps behind the one ahead").default("16.0"))
        .field(weight())
        .sample("{}")
        .roundtrip(round_trip::<Queue>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("pass"),
            "`pass`: interest in a lobe to the right (y down) of its reference, the direction of the other contributors' summed interest, as strong as the strongest of the neighbours passing `with` ahead of the reference and coming against it, each 1 − gap / `reach` times the cosine of its bearing.",
        )
        .field(
            FieldDescription::new("with", FieldType::Filter, "the neighbours it passes; every one without it")
                .default("null"),
        )
        .field(number("reach", Bound::Exclusive(0.0), "px past both radii it reads oncoming neighbours within").default("48.0"))
        .field(weight())
        .sample("{}")
        .roundtrip(round_trip::<Pass>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("walls"),
            "`walls`: along each direction, 1 − distance / reach to the first blocked cell of its grid.",
        )
        .field(number("reach", Bound::Exclusive(0.0), "px it looks along each direction").default("32.0"))
        .field(weight())
        .sample("{}")
        .roundtrip(round_trip::<Walls>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("hazards"),
            "`hazards`: as `walls`, over the cells whose statuses pass `with`; from inside one, the way out the least dangerous.",
        )
        .field(FieldDescription::new("with", FieldType::Filter, "the cells' status tags it avoids"))
        .field(number("reach", Bound::Exclusive(0.0), "px it looks along each direction").default("48.0"))
        .field(weight())
        .sample(r#"{ "with": { "any": ["burning"] } }"#)
        .roundtrip(round_trip::<Hazards>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("areas"),
            "`areas`: as `walls`, over the colliders of the entities whose tags pass `with` (a telegraphed area, a trap's zone); from inside one, the way out the least dangerous.",
        )
        .field(FieldDescription::new("with", FieldType::Filter, "the areas' tags it avoids"))
        .field(number("reach", Bound::Exclusive(0.0), "px it looks along each direction").default("32.0"))
        .field(weight())
        .sample(r#"{ "with": { "any": ["telegraph"] } }"#)
        .roundtrip(round_trip::<Areas>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("surround"),
            "`surround`: the slot its holder holds about the target's `surround`, else the free one nearest it, ties to the inner ring and then the lower index; interest toward its point, easing within `arrive`. With no free slot or no `surround`, its range kept within 16 px of `wait`, as `keep_range`.",
        )
        .field(of())
        .field(number("wait", Bound::Exclusive(0.0), "px it keeps from the target with no slot").default("200.0"))
        .field(number("arrive", Bound::Inclusive(0.0), "px within which interest eases to 0").default("16.0"))
        .field(weight())
        .sample(r#"{ "of": { "source": {} } }"#)
        .roundtrip(round_trip::<SurroundFields>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("formation"),
            "`formation`: the slot its holder holds in the target's `formation`, else the free one nearest it, ties to the lower index; interest toward its point, easing within `arrive`; nothing without one.",
        )
        .field(of())
        .field(number("arrive", Bound::Inclusive(0.0), "px within which interest eases to 0").default("16.0"))
        .field(weight())
        .sample(r#"{ "of": { "source": {} } }"#)
        .roundtrip(round_trip::<FormationFields>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            form_shape("influence"),
            "`influence`: along each direction, the `influence` layer's level (its value over its `most`) `reach` px ahead, past `above`, as (level − above) / (1 − above).",
        )
        .field(FieldDescription::new("layer", FieldType::Data(INFLUENCE_KIND), "the `influence` entry it reads"))
        .field(number("reach", Bound::Exclusive(0.0), "px ahead it reads the layer along each direction").default("32.0"))
        .field(
            FieldDescription::new(
                "above",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Exclusive(1.0),
                },
                "the level under which it writes no danger",
            )
            .default("0.25"),
        )
        .field(weight())
        .sample(r#"{ "layer": "threat" }"#)
        .roundtrip(round_trip::<InfluenceFields>),
    );
}

/// A contributor form's shape name.
fn form_shape(form: &'static str) -> &'static str {
    match form {
        "path" => "path_contributor",
        "seek" => "seek_contributor",
        "flee" => "flee_contributor",
        "wander" => "wander_contributor",
        "keep_range" => "keep_range_contributor",
        "strafe" => "strafe_contributor",
        "follow" => "follow_contributor",
        "separation" => "separation_contributor",
        "alignment" => "alignment_contributor",
        "cohesion" => "cohesion_contributor",
        "queue" => "queue_contributor",
        "pass" => "pass_contributor",
        "walls" => "walls_contributor",
        "hazards" => "hazards_contributor",
        "surround" => "surround_contributor",
        "formation" => "formation_contributor",
        "influence" => "influence_contributor",
        _ => "areas_contributor",
    }
}

#[cfg(test)]
#[path = "../tests/pattern.rs"]
mod tests;
