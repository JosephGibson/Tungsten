//! Perception (redo 8.2's first plan, §2.10, P8-9): sight, throttled and
//! staggered, by one cast a candidate past walls, cover, smoke and the dark,
//! and a memory of what it sensed that ages and forgets.

use std::collections::{HashSet, VecDeque};

use glam::Vec2;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tungsten_core::physics::{BodyKind, RigidBody, SpatialFilter, cast_ray_where};
use tungsten_core::script::ScriptHooks;
use tungsten_core::{
    AmbientLight, Entity, Floors, Inspectable, Plugin, Schedule, SpawnContext, World, floor_filter,
    floor_of, system,
};

use super::acts::{has_untold, tell_acts};
use super::detail::{AiBudget, AiQueue, AiWork, order_lane, slowed};
use super::neighbours::{HEARER, Neighbours, PERCEIVER, ensure_crowd};
use super::noise::{Noise, Noises, known};
use super::relations::{Stance, Stances, WHO_SHAPE, Who, describe_who};
use crate::TIME_EPSILON;
use crate::chemistry::tiles::status_on;
use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, PLATFORMER, RPG, SHOOTER,
    TOP_DOWN, describe, describe_shape, round_trip,
};
use crate::foundation::inspect::{point, register_rows};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::{OrderKeys, order_of};
use crate::foundation::tags::{TagFilter, Tags};
use crate::foundation::{finite_vec2, positive};
use crate::intent::aim::Aim;
use crate::items::ground::GROUND_ITEM_TICK;
use crate::motion::drive::centre_of;
use crate::motion::slide::step_dt;
use crate::present::facing::Facing;
use crate::react::cues::{HEARD, SPOTTED, SensedCue, cue_named, push_sensed_cue};

/// [`PerceptionPlugin`]'s system, in the tick phase after the ground items'.
pub const PERCEIVE: &str = "perceive";

/// The scene component and the probe.
const PERCEPTION: &str = "perception";

/// The shapes a perception's fields name.
const SIGHT_SHAPE: &str = "perception_sight";
const DARK_SHAPE: &str = "perception_dark";
const MEMORY_SHAPE: &str = "perception_memory";
const HEARING_SHAPE: &str = "perception_hearing";
const SHARE_SHAPE: &str = "perception_share";

/// The most records a memory keeps.
const MOST_SLOTS: u32 = 16;

/// How a perceiver came to know of something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Sense {
    /// It saw it.
    Seen,
    /// It heard it.
    Heard,
    /// Another perceiver told it.
    Told,
}

impl Sense {
    /// The sense's data name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Sense::Seen => "seen",
            Sense::Heard => "heard",
            Sense::Told => "told",
        }
    }
}

/// One thing a perceiver remembers: what it was, where, how it knew and how
/// long ago.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recall {
    target: Option<Entity>,
    point: Vec2,
    sense: Sense,
    age: f32,
    /// The floor it was sensed on (redo 8.13), in the padding.
    floor: i8,
}

impl Recall {
    /// What it was, while known: a seen or told target, a heard noise's
    /// source while it lives.
    #[must_use]
    pub fn target(&self) -> Option<Entity> {
        self.target
    }

    /// Where it was, world px.
    #[must_use]
    pub fn point(&self) -> Vec2 {
        self.point
    }

    /// How it knew.
    #[must_use]
    pub fn sense(&self) -> Sense {
        self.sense
    }

    /// Seconds since it last sensed it.
    #[must_use]
    pub fn age(&self) -> f32 {
        self.age
    }

    /// The floor it was sensed on under a `Floors` table, else 0 (redo
    /// 8.13): a seen target's, a heard noise's, a teller's record's.
    #[must_use]
    pub fn floor(&self) -> i8 {
        self.floor
    }
}

/// Sight's rules: how far and how wide it looks, how often, from where on
/// the body, at what, and what hides a target.
#[derive(Debug, Clone, PartialEq)]
struct SightRules {
    range: f32,
    /// The cone's full width, degrees; 360 all round.
    cone: f32,
    every: f32,
    eye: Vec2,
    see: TagFilter,
    hidden_by: Option<TagFilter>,
    smoke: Option<TagFilter>,
    dark: Option<DarkRules>,
}

/// The dark's rule: below `below` light a target is seen only within
/// `range`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DarkRules {
    #[serde(deserialize_with = "crate::foundation::non_negative")]
    below: f32,
    #[serde(deserialize_with = "crate::foundation::non_negative")]
    range: f32,
}

/// Hearing's rules: the noises it hears, by their sources' tags (every one
/// with none), and its ears' reach as a share of a noise's radius.
#[derive(Debug, Clone, PartialEq)]
struct HearingRules {
    hear: Option<TagFilter>,
    scale: f32,
}

/// Sharing's rules: how far its fresh sightings and hearings carry, and to
/// whom: by their tags and, when given, its stance toward them (redo 8.14's
/// second plan), the stance in the byte the radius leaves spare.
#[derive(Debug, Clone, PartialEq)]
struct ShareRules {
    radius: f32,
    with: TagFilter,
    stance: Stances,
}

/// Memory's rules: the seconds a record lasts and the records it keeps.
#[derive(Debug, Clone, Copy, PartialEq)]
struct MemoryRules {
    forget: f32,
    slots: u32,
}

impl Default for MemoryRules {
    fn default() -> Self {
        Self {
            forget: 6.0,
            slots: 4,
        }
    }
}

/// What an entity senses (redo 8.2, P8-9): sight, which looks every `every`
/// seconds of game time, the n-th perceiver to start waiting n steps,
/// modulo the steps of its interval, before its first, so a crowd's looks
/// spread over the interval; and a memory of what it sensed, each record
/// aging by the step and going at `forget`, at most `slots` kept, the
/// oldest replaced first.
///
/// A look sees each entity whose tags pass `see`, within `range` of its eye
/// (its centre plus `eye`, x mirrored when its [`Facing`](crate::Facing)
/// points left) and inside its `cone` about its facing, else its aim, all
/// round with neither, past which one ray from the eye to the target's
/// centre meets no tile, no static body and no body whose tags pass
/// `hidden_by`; and crosses no cell whose tags pass `smoke`; and finds the
/// target's light (the ambient's luma plus the lights') at least
/// `dark.below`, or the target within `dark.range`. A sighting refreshes
/// its target's record; a target its last look did not see pushes the cue
/// event `spotted` (the target the other, at its point). A navigator's
/// `remembered` goal walks to its freshest record.
///
/// Under a [`Floors`] table it sees, hears and tells on its own floor
/// alone: its rays cast on that floor, a target's light is its floor's, a
/// noise is heard on the floor it was made on, and each record keeps the
/// floor it was sensed on ([`Recall::floor`]) (redo 8.13).
///
/// Scene name `perception`: `{ "sight": { "range": 320, "cone": 100,
/// "every": 0.2, "eye": [0, -6], "see": { "any": ["team.player"] },
/// "hidden_by": { "any": ["cover"] }, "smoke": { "any": ["tile.smoke"] },
/// "dark": { "below": 0.2, "range": 48 } }, "memory": { "forget": 6,
/// "slots": 4 } }`. Not saved: rule data a prefab gives, its memory found
/// again by its senses.
///
/// ```
/// use tungsten_kit::{Perception, TagFilter};
///
/// let guard = Perception::new().with_sight(320.0, TagFilter::new().any(["team.player"]));
/// assert!(guard.memory().is_empty() && guard.freshest().is_none());
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Perception {
    sight: Option<SightRules>,
    hearing: Option<HearingRules>,
    share: Option<ShareRules>,
    memory: MemoryRules,
    /// Its sight's stance beside `see` (redo 8.14's second plan): kept here,
    /// in a byte the component leaves spare, so the stance costs no room.
    see_stance: Stances,
    /// What it remembers, oldest first.
    records: Vec<Recall>,
    /// The targets its last look saw.
    saw: Vec<Entity>,
    /// Seconds to its next look; `None` before its first pass.
    next_look: Option<f32>,
    /// Its due look waits in the queue's look lane.
    pub(crate) waiting: bool,
    /// Its waiting look was served this pass: it looks at its place.
    cleared: bool,
}

impl Default for Perception {
    fn default() -> Self {
        Self::new()
    }
}

impl Perception {
    /// Its sight's range and its eye's offset from its centre, px; `None`
    /// without sight: how far past its centre a witness can see (§2.8).
    pub(crate) fn sight_reach(&self) -> Option<(f32, f32)> {
        self.sight
            .as_ref()
            .map(|sight| (sight.range, sight.eye.length()))
    }

    /// A perception with no senses and a memory of 4 records lasting 6 s.
    #[must_use]
    pub fn new() -> Self {
        Self {
            sight: None,
            hearing: None,
            share: None,
            memory: MemoryRules::default(),
            see_stance: Stances::ANY,
            records: Vec::new(),
            saw: Vec::new(),
            next_look: None,
            waiting: false,
            cleared: false,
        }
    }

    /// The perception seeing what passes `see` within `range` px, all
    /// round, a look every 0.2 s, from its centre, at any stance.
    ///
    /// # Panics
    ///
    /// When `range` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_sight(mut self, range: f32, see: TagFilter) -> Self {
        assert!(
            range.is_finite() && range > 0.0,
            "Perception::with_sight: range must be finite and > 0 (got {range})"
        );
        self.sight = Some(SightRules {
            range,
            cone: 360.0,
            every: 0.2,
            eye: Vec2::ZERO,
            see,
            hidden_by: None,
            smoke: None,
            dark: None,
        });
        self.see_stance = Stances::ANY;
        self
    }

    /// Its sight's cone, `degrees` wide in all, about its facing.
    ///
    /// # Panics
    ///
    /// With no sight, or `degrees` not finite, above 0 and at most 360.
    #[must_use]
    #[track_caller]
    pub fn with_cone(mut self, degrees: f32) -> Self {
        assert!(
            degrees.is_finite() && degrees > 0.0 && degrees <= 360.0,
            "Perception::with_cone: degrees must be finite, > 0 and <= 360 (got {degrees})"
        );
        self.sight_mut("with_cone").cone = degrees;
        self
    }

    /// Its sight looking every `seconds` of game time.
    ///
    /// # Panics
    ///
    /// With no sight, or `seconds` not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_look_every(mut self, seconds: f32) -> Self {
        assert!(
            seconds.is_finite() && seconds > 0.0,
            "Perception::with_look_every: seconds must be finite and > 0 (got {seconds})"
        );
        self.sight_mut("with_look_every").every = seconds;
        self
    }

    /// Its sight's eye `offset` from its centre, x mirrored facing left.
    ///
    /// # Panics
    ///
    /// With no sight, or an offset that is not finite.
    #[must_use]
    #[track_caller]
    pub fn with_eye(mut self, offset: Vec2) -> Self {
        assert!(
            offset.is_finite(),
            "Perception::with_eye: the offset must be finite"
        );
        self.sight_mut("with_eye").eye = offset;
        self
    }

    /// Its sight hidden from a target by bodies whose tags pass `filter`.
    ///
    /// # Panics
    ///
    /// With no sight.
    #[must_use]
    #[track_caller]
    pub fn hidden_by(mut self, filter: TagFilter) -> Self {
        self.sight_mut("hidden_by").hidden_by = Some(filter);
        self
    }

    /// Its sight hidden by tile cells whose tags pass `filter`: smoke.
    ///
    /// # Panics
    ///
    /// With no sight.
    #[must_use]
    #[track_caller]
    pub fn with_smoke(mut self, filter: TagFilter) -> Self {
        self.sight_mut("with_smoke").smoke = Some(filter);
        self
    }

    /// Its sight seeing a target in light below `below` only within
    /// `range` px.
    ///
    /// # Panics
    ///
    /// With no sight, or either not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_dark(mut self, below: f32, range: f32) -> Self {
        assert!(
            below.is_finite() && below >= 0.0 && range.is_finite() && range >= 0.0,
            "Perception::with_dark: below and range must be finite and >= 0"
        );
        self.sight_mut("with_dark").dark = Some(DarkRules { below, range });
        self
    }

    /// The perception hearing each noise within its radius times `scale` of
    /// its centre whose source's tags pass `hear`; with no filter, every
    /// noise, a sourceless one among them.
    ///
    /// # Panics
    ///
    /// When `scale` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_hearing(mut self, hear: Option<TagFilter>, scale: f32) -> Self {
        assert!(
            scale.is_finite() && scale > 0.0,
            "Perception::with_hearing: scale must be finite and > 0 (got {scale})"
        );
        self.hearing = Some(HearingRules { hear, scale });
        self
    }

    /// The perception telling, at each look, its sightings and hearings
    /// younger than its look's interval to each other perceiver within
    /// `radius` px whose tags pass `with`.
    ///
    /// # Panics
    ///
    /// When `radius` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_share(mut self, radius: f32, with: TagFilter) -> Self {
        assert!(
            radius.is_finite() && radius > 0.0,
            "Perception::with_share: radius must be finite and > 0 (got {radius})"
        );
        self.share = Some(ShareRules {
            radius,
            with,
            stance: Stances::ANY,
        });
        self
    }

    /// Its sight seeing, beside `see`'s tags, only what it stands at
    /// `stance` toward (redo 8.14's second plan), or at a stance added
    /// before.
    ///
    /// # Panics
    ///
    /// With no sight.
    #[must_use]
    #[track_caller]
    pub fn with_sight_stance(mut self, stance: Stance) -> Self {
        assert!(
            self.sight.is_some(),
            "Perception::with_sight_stance: it has no sight"
        );
        self.see_stance = self.see_stance.with(stance);
        self
    }

    /// Its sharing telling, beside `with`'s tags, only those it stands at
    /// `stance` toward, or at a stance added before.
    ///
    /// # Panics
    ///
    /// With no sharing.
    #[must_use]
    #[track_caller]
    pub fn with_share_stance(mut self, stance: Stance) -> Self {
        let Some(share) = self.share.as_mut() else {
            panic!("Perception::with_share_stance: it has no sharing");
        };
        share.stance = share.stance.with(stance);
        self
    }

    /// Its memory keeping `slots` records, each lasting `forget` seconds.
    ///
    /// # Panics
    ///
    /// When `forget` is not finite and above 0, or `slots` not 1 to 16.
    #[must_use]
    #[track_caller]
    pub fn with_memory(mut self, forget: f32, slots: u32) -> Self {
        assert!(
            forget.is_finite() && forget > 0.0 && (1..=MOST_SLOTS).contains(&slots),
            "Perception::with_memory: forget must be finite and > 0, slots 1 to {MOST_SLOTS}"
        );
        self.memory = MemoryRules { forget, slots };
        self
    }

    #[track_caller]
    fn sight_mut(&mut self, method: &str) -> &mut SightRules {
        match &mut self.sight {
            Some(sight) => sight,
            None => panic!("Perception::{method}: the perception has no sight"),
        }
    }

    /// What it remembers, oldest first.
    #[must_use]
    pub fn memory(&self) -> &[Recall] {
        &self.records
    }

    /// Whether its last look saw `entity`.
    #[must_use]
    pub fn sees(&self, entity: Entity) -> bool {
        self.saw.contains(&entity)
    }

    /// Its freshest record: the one it sensed last.
    #[must_use]
    pub fn freshest(&self) -> Option<&Recall> {
        self.records.iter().min_by(|a, b| a.age.total_cmp(&b.age))
    }

    /// The point of its freshest record younger than `within` seconds, of
    /// `sense` when given: what a navigator's `remembered` goal walks to.
    pub(crate) fn recall(&self, within: f32, sense: Option<Sense>) -> Option<Vec2> {
        self.records
            .iter()
            .filter(|record| record.age < within && sense.is_none_or(|sense| record.sense == sense))
            .min_by(|a, b| a.age.total_cmp(&b.age))
            .map(|record| record.point)
    }

    /// Whether it hears noises.
    pub(crate) fn hears(&self) -> bool {
        self.hearing.is_some()
    }

    /// As [`remember_on`](Self::remember_on), on floor 0.
    pub(crate) fn remember(&mut self, target: Option<Entity>, point: Vec2, sense: Sense, age: f32) {
        self.remember_on(target, point, sense, age, 0);
    }

    /// Remembers `target` at `point` on `floor` by `sense`, `age` seconds
    /// old: its record replaced, but never by an older one, and a sighting
    /// kept over a hearing or a telling as fresh; past its slots the oldest
    /// replaced.
    pub(crate) fn remember_on(
        &mut self,
        target: Option<Entity>,
        point: Vec2,
        sense: Sense,
        age: f32,
        floor: i8,
    ) {
        if let Some(record) = self
            .records
            .iter_mut()
            .find(|record| target.is_some() && record.target == target)
        {
            if age < record.age || (age <= record.age && sense == Sense::Seen) {
                *record = Recall {
                    target,
                    point,
                    sense,
                    age,
                    floor,
                };
            }
            return;
        }
        if self.records.len() >= self.memory.slots as usize
            && let Some(oldest) = self
                .records
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.age.total_cmp(&b.age))
                .map(|(at, _)| at)
        {
            self.records.remove(oldest);
        }
        self.records.push(Recall {
            target,
            point,
            sense,
            age,
            floor,
        });
    }
}

impl Inspectable for Perception {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let freshest = self.freshest().map_or_else(
            || "none".to_string(),
            |record| {
                format!(
                    "{} {} {:.1}s",
                    record.sense.name(),
                    point(record.point),
                    record.age
                )
            },
        );
        vec![
            ("records", self.records.len().to_string()),
            ("freshest", freshest),
            ("sees", self.saw.len().to_string()),
        ]
    }
}

/// What the kit's perception did, counted since the resource was made: a
/// resource [`PerceptionPlugin`] inserts, for a game's meters and the
/// benches' guards.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PerceptionCounts {
    looks: u64,
    heard: u64,
}

impl PerceptionCounts {
    /// The looks taken, cumulative.
    #[must_use]
    pub fn looks(&self) -> u64 {
        self.looks
    }

    /// The noises heard, each by each perceiver that heard it, cumulative.
    #[must_use]
    pub fn heard(&self) -> u64 {
        self.heard
    }
}

/// `components.perception` as a scene writes it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PerceptionDef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sight: Option<SightDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hearing: Option<HearingDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    share: Option<ShareDef>,
    #[serde(default)]
    memory: MemoryDef,
}

/// `perception.hearing` as a scene writes it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HearingDef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hear: Option<TagFilter>,
    #[serde(default = "whole", deserialize_with = "positive")]
    scale: f32,
}

fn whole() -> f32 {
    1.0
}

/// `perception.share` as a scene writes it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShareDef {
    #[serde(deserialize_with = "positive")]
    radius: f32,
    with: Who,
}

/// `perception.sight` as a scene writes it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SightDef {
    #[serde(deserialize_with = "positive")]
    range: f32,
    #[serde(default = "all_round", deserialize_with = "cone_field")]
    cone: f32,
    #[serde(default = "every_fifth", deserialize_with = "positive")]
    every: f32,
    #[serde(default, with = "finite_vec2")]
    eye: Vec2,
    see: Who,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hidden_by: Option<TagFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    smoke: Option<TagFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dark: Option<DarkRules>,
}

fn all_round() -> f32 {
    360.0
}

fn every_fifth() -> f32 {
    0.2
}

/// A cone's width: finite, above 0 and at most 360.
fn cone_field<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    let cone = f32::deserialize(deserializer)?;
    if cone.is_finite() && cone > 0.0 && cone <= 360.0 {
        Ok(cone)
    } else {
        Err(serde::de::Error::custom(format!(
            "must be finite, > 0 and <= 360 (got {cone})"
        )))
    }
}

/// `perception.memory` as a scene writes it.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MemoryDef {
    #[serde(default = "forget_after", deserialize_with = "positive")]
    forget: f32,
    #[serde(default = "four_slots", deserialize_with = "slots_field")]
    slots: u32,
}

impl Default for MemoryDef {
    fn default() -> Self {
        Self {
            forget: forget_after(),
            slots: four_slots(),
        }
    }
}

fn forget_after() -> f32 {
    6.0
}

fn four_slots() -> u32 {
    4
}

/// A memory's slots: 1 to 16.
fn slots_field<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    let slots = u32::deserialize(deserializer)?;
    if (1..=MOST_SLOTS).contains(&slots) {
        Ok(slots)
    } else {
        Err(serde::de::Error::custom(format!(
            "must be 1 to {MOST_SLOTS} (got {slots})"
        )))
    }
}

impl From<PerceptionDef> for Perception {
    fn from(def: PerceptionDef) -> Self {
        let mut perception = Perception::new();
        perception.sight = def.sight.map(|sight| {
            let (see, stance) = sight.see.into_parts();
            perception.see_stance = stance;
            SightRules {
                range: sight.range,
                cone: sight.cone,
                every: sight.every,
                eye: sight.eye,
                see,
                hidden_by: sight.hidden_by,
                smoke: sight.smoke,
                dark: sight.dark,
            }
        });
        perception.hearing = def.hearing.map(|hearing| HearingRules {
            hear: hearing.hear,
            scale: hearing.scale,
        });
        perception.share = def.share.map(|share| {
            let (with, stance) = share.with.into_parts();
            ShareRules {
                radius: share.radius,
                with,
                stance,
            }
        });
        perception.memory = MemoryRules {
            forget: def.memory.forget,
            slots: def.memory.slots,
        };
        perception
    }
}

/// Checks a perception's tag names against the declared tags.
fn check_perception(def: &PerceptionDef, world: &World) -> Result<(), tungsten_core::MissingAsset> {
    if let Some(sight) = &def.sight {
        sight.see.check(world, "sight.see")?;
        for (field, filter) in [
            ("sight.hidden_by", &sight.hidden_by),
            ("sight.smoke", &sight.smoke),
        ] {
            if let Some(filter) = filter {
                filter.check(world, field)?;
            }
        }
    }
    if let Some(hear) = def
        .hearing
        .as_ref()
        .and_then(|hearing| hearing.hear.as_ref())
    {
        hear.check(world, "hearing.hear")?;
    }
    if let Some(share) = &def.share {
        share.with.check(world, "share.with")?;
    }
    Ok(())
}

/// Registers the `perception` scene component, its shapes, the
/// [`PerceptionCounts`] resource, the `perception` script probe and
/// [`PERCEIVE`] in the tick phase, after the ground items' tick, so the
/// intent phase reads this step's memory. The system returns before any
/// query in a World with no perceiver.
#[derive(Debug, Default, Clone, Copy)]
pub struct PerceptionPlugin;

impl Plugin for PerceptionPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<Perception>(world, "Perception");
        if !world.has_resource::<PerceptionCounts>() {
            world.insert_resource(PerceptionCounts::default());
        }
        if !world.has_resource::<Noises>() {
            world.insert_resource(Noises::default());
        }
        describe_perception(world);
        ensure_crowd(schedule, world);
        world.register_component_with_assets(
            PERCEPTION,
            check_perception,
            |def: PerceptionDef, _: &SpawnContext<'_>| (Perception::from(def),),
        );
        register_probe(world);
        let mut runner = Runner::default();
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(PERCEIVE, move |world: &mut World| runner.run(world)))
                .after_if_present(GROUND_ITEM_TICK),
        );
    }
}

/// The component's and its shapes' descriptions.
fn describe_perception(world: &mut World) {
    describe_who(world);
    let number = |name: &'static str, min: Bound, max: Bound, what: &'static str| {
        FieldDescription::new(name, FieldType::F32 { min, max }, what)
    };
    describe(
        world,
        ComponentDescription::new(
            PERCEPTION,
            "What an entity senses: sight, throttled and staggered, past walls, cover, smoke and the dark; hearing of noises within reach; a memory that ages and forgets; and sharing within reach; a sighting pushes `spotted`, a noise heard `heard`.",
        )
        .field(
            FieldDescription::new(
                "sight",
                FieldType::Shape(SIGHT_SHAPE),
                "how it sees; with none it sees nothing",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "hearing",
                FieldType::Shape(HEARING_SHAPE),
                "how it hears noises; with none it hears nothing",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "share",
                FieldType::Shape(SHARE_SHAPE),
                "how far its fresh sightings and hearings are told, and to whom",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "memory",
                FieldType::Shape(MEMORY_SHAPE),
                "how long and how much it remembers",
            )
            .default(r#"{ "forget": 6.0, "slots": 4 }"#),
        )
        .genre(PLATFORMER)
        .genre(TOP_DOWN)
        .genre(RPG)
        .genre(SHOOTER)
        .genre(ARPG)
        .sample(r#"{ "sight": { "range": 320, "see": { "any": ["team.player"] } } }"#)
        .roundtrip(round_trip::<PerceptionDef>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            SIGHT_SHAPE,
            "A perceiver's sight: its range and cone, how often it looks, its eye, what it looks at, and what hides a target.",
        )
        .field(number(
            "range",
            Bound::Exclusive(0.0),
            Bound::Open,
            "world pixels from its eye it sees to",
        ))
        .field(
            number(
                "cone",
                Bound::Exclusive(0.0),
                Bound::Inclusive(360.0),
                "the cone's full width in degrees about its facing, else its aim; 360 all round",
            )
            .default("360.0"),
        )
        .field(
            number(
                "every",
                Bound::Exclusive(0.0),
                Bound::Open,
                "seconds of game time between its looks, a crowd's staggered over them",
            )
            .default("0.2"),
        )
        .field(
            FieldDescription::new(
                "eye",
                FieldType::Vec2,
                "its eye's offset from its centre, x mirrored facing left",
            )
            .default("[0.0, 0.0]"),
        )
        .field(FieldDescription::new(
            "see",
            FieldType::Shape(WHO_SHAPE),
            "the entities it looks at, by their tags and, when given, its stance toward them; the load checks its tags",
        ))
        .field(
            FieldDescription::new(
                "hidden_by",
                FieldType::Filter,
                "the bodies that hide a target besides static ones, by their tags",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "smoke",
                FieldType::Filter,
                "the tile cells that hide a target, by their tags: a material and its statuses' grants",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "dark",
                FieldType::Shape(DARK_SHAPE),
                "how near a target in the dark must be",
            )
            .default("null"),
        )
        .sample(r#"{ "range": 320, "see": { "any": ["team.player"] } }"#)
        .roundtrip(round_trip::<SightDef>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            DARK_SHAPE,
            "The dark: a target whose light is below `below` is seen only within `range`.",
        )
        .field(number(
            "below",
            Bound::Inclusive(0.0),
            Bound::Open,
            "the light, the ambient's luma plus the lights', below which a target stands in the dark",
        ))
        .field(number(
            "range",
            Bound::Inclusive(0.0),
            Bound::Open,
            "world pixels within which a target in the dark is seen",
        ))
        .sample(r#"{ "below": 0.2, "range": 48 }"#)
        .roundtrip(round_trip::<DarkRules>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            HEARING_SHAPE,
            "A perceiver's hearing: the noises it hears by their sources' tags and its ears' reach; walls are not read.",
        )
        .field(
            FieldDescription::new(
                "hear",
                FieldType::Filter,
                "the noises it hears, by their sources' tags as they were made; with none every noise, a sourceless one too",
            )
            .default("null"),
        )
        .field(
            number(
                "scale",
                Bound::Exclusive(0.0),
                Bound::Open,
                "its reach as a share of a noise's radius",
            )
            .default("1.0"),
        )
        .sample("{}")
        .roundtrip(round_trip::<HearingDef>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            SHARE_SHAPE,
            "A perceiver's sharing: at each look, its sightings and hearings younger than its interval told to the perceivers within reach whose tags pass; a told record is told on to no one.",
        )
        .field(number(
            "radius",
            Bound::Exclusive(0.0),
            Bound::Open,
            "world pixels within which it tells",
        ))
        .field(FieldDescription::new(
            "with",
            FieldType::Shape(WHO_SHAPE),
            "the perceivers it tells, by their tags and, when given, its stance toward them; the load checks its tags",
        ))
        .sample(r#"{ "radius": 320, "with": { "any": ["team.enemy"] } }"#)
        .roundtrip(round_trip::<ShareDef>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            MEMORY_SHAPE,
            "A perceiver's memory: how long a record lasts and how many it keeps, the oldest replaced first.",
        )
        .field(
            number(
                "forget",
                Bound::Exclusive(0.0),
                Bound::Open,
                "seconds a record lasts unless sensed again",
            )
            .default("6.0"),
        )
        .field(
            FieldDescription::new(
                "slots",
                FieldType::U32 {
                    min: Some(1),
                    max: Some(MOST_SLOTS),
                },
                "the records it keeps at most",
            )
            .default("4"),
        )
        .sample("{}")
        .roundtrip(round_trip::<MemoryDef>),
    );
}

/// The `perception` probe: the first entity holding a tag with a
/// perception, and its records.
fn register_probe(world: &mut World) {
    if world
        .get_resource::<ScriptHooks>()
        .is_some_and(|hooks| hooks.has_probe(PERCEPTION))
    {
        return;
    }
    world.add_script_probe(
        PERCEPTION,
        "The first entity holding `{\"tag\": t}` with a perception: `{records: [{point: [x, y], sense, age}, ..]}`, oldest first, each with its `floor` under a `Floors` table; null for none.",
        |world, args| {
            let tag = args
                .get("tag")
                .and_then(Value::as_str)
                .ok_or("`tag` is required")?;
            let found = world
                .query::<(Entity, &Tags, &Perception)>()
                .filter(|(_, tags, _)| tags.has(tag))
                .min_by_key(|(entity, _, _)| entity.id());
            let floored = world.has_resource::<Floors>();
            Ok(found.map_or(Value::Null, |(_, _, perception)| {
                let records: Vec<Value> = perception
                    .records
                    .iter()
                    .map(|record| {
                        let mut out = json!({
                            "point": [record.point.x, record.point.y],
                            "sense": record.sense.name(),
                            "age": record.age,
                        });
                        if floored {
                            out["floor"] = json!(record.floor);
                        }
                        out
                    })
                    .collect();
                json!({ "records": records })
            }))
        },
    );
}

/// The look lane's room in one pass: what is left of its allowance
/// (`None`: unbounded) and the looks served.
struct Room {
    left: Option<u32>,
    served: u32,
}

impl Room {
    /// One look served.
    fn take(&mut self) {
        if let Some(left) = &mut self.left {
            *left -= 1;
        }
        self.served += 1;
    }
}

/// Frees every perceiver's waiting look, the look lane emptied by a
/// restore: each falls due again at its next pass.
pub(crate) fn unqueue_looks(world: &mut World) {
    if !world.has_any::<Perception>() {
        return;
    }
    for perception in world.query_mut::<&mut Perception>() {
        perception.waiting = false;
        perception.cleared = false;
    }
}

/// A perceiver's view for one look (A3): its eye, the centre plus `eye`
/// mirrored by its facing; its axis, its facing's or else its aim's; the
/// cone's half in radians; and the ambient light.
struct View {
    eye: Vec2,
    axis: Option<Vec2>,
    half_cone: f32,
    ambient: f32,
}

impl View {
    /// `entity`'s view through `sight` from `centre`.
    fn of(world: &World, entity: Entity, sight: &SightRules, centre: Vec2) -> Self {
        let facing = world.get::<Facing>(entity).map(Facing::direction);
        let left = facing.is_some_and(|direction| direction.x < 0.0);
        let eye = centre + Vec2::new(if left { -sight.eye.x } else { sight.eye.x }, sight.eye.y);
        let axis = facing
            .or_else(|| world.get::<Aim>(entity).and_then(Aim::direction))
            .filter(|axis| axis.length_squared() > 0.0);
        let ambient = world.get_resource::<AmbientLight>().map_or(0.0, |ambient| {
            ambient.0.dot(glam::Vec3::new(0.2126, 0.7152, 0.0722))
        });
        Self {
            eye,
            axis,
            half_cone: (sight.cone * 0.5).to_radians(),
            ambient,
        }
    }

    /// The ray from the eye to `point` and its length, when `point` lies
    /// within `sight`'s range and cone.
    fn reaches(&self, sight: &SightRules, point: Vec2) -> Option<(Vec2, f32)> {
        let to = point - self.eye;
        let distance = to.length();
        if distance > sight.range {
            return None;
        }
        if sight.cone < 360.0
            && let Some(axis) = self.axis
            && distance > 0.0
            && axis.angle_to(to).abs() > self.half_cone
        {
            return None;
        }
        Some((to, distance))
    }

    /// Whether nothing hides `target` at `point` along `ray`, the eye's
    /// ray to it and its length: no static body or body `hidden_by` names
    /// on it but the target, no `smoke` between, no dark past its range.
    fn clear(
        &self,
        world: &World,
        sight: &SightRules,
        filter: &SpatialFilter,
        (target, point): (Entity, Vec2),
        (to, distance): (Vec2, f32),
    ) -> bool {
        if distance > 0.0 {
            let hidden = cast_ray_where(world, self.eye, to / distance, distance, filter, |hit| {
                let Some(met) = hit.entity else {
                    return true;
                };
                met != target
                    && (world
                        .get::<RigidBody>(met)
                        .is_some_and(|body| body.kind == BodyKind::Static)
                        || sight
                            .hidden_by
                            .as_ref()
                            .is_some_and(|hiding| hiding.matches(world.get::<Tags>(met))))
            });
            if hidden.is_some() {
                return false;
            }
        }
        if let Some(smoke) = &sight.smoke
            && status_on(world, self.eye, point, smoke)
        {
            return false;
        }
        !sight.dark.is_some_and(|dark| {
            // Under a `Floors` table, the light on the target's floor.
            let light = if world.has_resource::<Floors>() {
                tungsten_core::lighting::light_level_on(world, point, floor_of(world, target))
            } else {
                tungsten_core::light_level(world, point)
            };
            self.ambient + light < dark.below && distance > dark.range
        })
    }
}

/// Whether `entity`'s sight sees `target` at `point` (redo 8.14's second
/// plan, §2.8): its look's own test, range, cone, walls and hiding bodies,
/// smoke and the dark, without its `see` filter or stance; under a
/// [`Floors`] table, on its floor alone (redo 8.13). False without sight or
/// a centre.
pub(crate) fn sees(world: &World, entity: Entity, target: Entity, point: Vec2) -> bool {
    let Some(sight) = world
        .get::<Perception>(entity)
        .and_then(|perception| perception.sight.as_ref())
    else {
        return false;
    };
    let Some(centre) = centre_of(world, entity) else {
        return false;
    };
    if world.has_resource::<Floors>() && floor_of(world, entity) != floor_of(world, target) {
        return false;
    }
    let view = View::of(world, entity, sight, centre);
    view.reaches(sight, point).is_some_and(|ray| {
        view.clear(
            world,
            sight,
            &floor_filter(world, entity, SpatialFilter::new().excluding(entity)),
            (target, point),
            ray,
        )
    })
}

/// The system's state between steps.
#[derive(Default)]
struct Runner {
    perceivers: Vec<Entity>,
    /// The step's sort keys beside their entities, kept ([`Order::sort`]).
    keys: OrderKeys,
    /// The pass's distinct `see` filters and their candidates, sorted by the
    /// World's order; past `used`, storage kept.
    candidates: Vec<(TagFilter, Vec<(Entity, Vec2)>)>,
    used: usize,
    /// The perceivers started so far, for the stagger.
    started: u64,
    /// A look's sightings, reused.
    saw: Vec<(Entity, Vec2)>,
    /// A telling's records and listeners, reused.
    told: Vec<Recall>,
    listeners: Vec<Entity>,
    /// The step's hearings from the neighbour index: each hearer's index,
    /// the noise's place in the step's noises and the hearer, sorted by
    /// hearer and then noise.
    pairs: Vec<(u32, usize, Entity)>,
    /// A hearing's noises: their living sources ([`Entity::PLACEHOLDER`]
    /// for none, so the floor fits), points and floors, reused.
    heard: Vec<(Entity, Vec2, i8)>,
    warned: HashSet<Entity>,
    /// Whether the missing index was warned of.
    warned_index: bool,
}

impl Runner {
    fn run(&mut self, world: &mut World) {
        if !world.has_any::<Perception>() {
            // No one to hear them: the step's noises go unheard.
            if let Some(noises) = world.get_resource_mut::<Noises>() {
                noises.waiting.clear();
            }
            return;
        }
        let dt = step_dt(world);
        if dt <= 0.0 {
            return;
        }
        let order = order_of(world);
        self.perceivers.clear();
        self.perceivers.extend(
            world
                .query::<(Entity, &Perception)>()
                .map(|(entity, _)| entity),
        );
        order.sort(&mut self.perceivers, &mut self.keys);
        self.used = 0;
        let mut noises = world
            .get_resource_mut::<Noises>()
            .map(|noises| std::mem::take(&mut noises.waiting))
            .unwrap_or_default();
        self.listen(world, &noises);
        // Every memory aged first, so a record told this step keeps its
        // teller's age whichever of the two comes first.
        for &entity in &self.perceivers {
            if let Some(perception) = world.get_mut::<Perception>(entity) {
                let forget = perception.memory.forget;
                for record in &mut perception.records {
                    record.age += dt;
                }
                perception.records.retain(|record| record.age < forget);
            }
        }
        let mut room = Self::serve_waiting(world);
        for at in 0..self.perceivers.len() {
            let entity = self.perceivers[at];
            self.perceive(world, entity, dt, &noises, &mut room);
        }
        if room.served > 0
            && let Some(queue) = world.get_resource_mut::<AiQueue>()
        {
            queue.count(AiWork::Look, room.served);
        }
        noises.clear();
        if let Some(waiting) = world.get_resource_mut::<Noises>() {
            // Noises made meanwhile wait on; the storage is kept.
            noises.append(&mut waiting.waiting);
            waiting.waiting = noises;
        }
    }

    /// The look lane's room this pass, the waiting looks served first in
    /// the lane's order and cleared to look at their places in the pass.
    fn serve_waiting(world: &mut World) -> Room {
        let looks = world
            .get_resource::<AiBudget>()
            .copied()
            .unwrap_or_default()
            .looks();
        let Some(queue) = world.get_resource::<AiQueue>() else {
            // No queue to wait in: every due look runs.
            return Room {
                left: None,
                served: 0,
            };
        };
        let mut room = Room {
            left: queue.allowance(AiWork::Look, looks),
            served: 0,
        };
        if queue.waiting(AiWork::Look) == 0 {
            return room;
        }
        order_lane(world, AiWork::Look);
        while room.left.is_none_or(|left| left > 0) {
            let Some(entity) = world.resource_mut::<AiQueue>().pop(AiWork::Look) else {
                break;
            };
            let Some(perception) = world.get_mut::<Perception>(entity) else {
                continue;
            };
            if !perception.waiting {
                continue;
            }
            perception.waiting = false;
            // A perceiver whose sight went meanwhile takes no room.
            if perception.sight.is_some() {
                perception.cleared = true;
                room.take();
            }
        }
        room
    }

    /// One perceiver's step, its memory aged: the step's noises heard, and
    /// a look when one is due and the look lane has room, else its look
    /// waiting in the lane, so a look tells what was heard since the last.
    /// A far perceiver looks [`AiDetail::slow`](crate::AiDetail::slow)
    /// times rarer.
    fn perceive(
        &mut self,
        world: &mut World,
        entity: Entity,
        dt: f32,
        noises: &VecDeque<Noise>,
        room: &mut Room,
    ) {
        if !noises.is_empty() {
            self.hear(world, entity, noises);
        }
        let slow = slowed(world, entity);
        let key = order_of(world).key(entity);
        let Some(perception) = world.get_mut::<Perception>(entity) else {
            return;
        };
        let Some(every) = perception.sight.as_ref().map(|sight| sight.every * slow) else {
            return;
        };
        let left = if let Some(left) = perception.next_look {
            left
        } else {
            // The n-th to start waits n steps, modulo its interval's.
            let steps = (every / dt).round().max(1.0) as u64;
            let wait = (self.started % steps) as f32 * dt;
            self.started += 1;
            wait
        };
        let due = left <= TIME_EPSILON;
        let next = if due { left + every } else { left };
        perception.next_look = Some(next - dt);
        let look = if std::mem::take(&mut perception.cleared) {
            true
        } else if !due || perception.waiting {
            false
        } else if room.left.is_none_or(|left| left > 0) {
            room.take();
            true
        } else {
            perception.waiting = true;
            if let Some(queue) = world.get_resource_mut::<AiQueue>() {
                queue.push(AiWork::Look, entity, key);
            }
            false
        };
        if look {
            self.look(world, entity);
        }
    }

    /// One look: each candidate seen recorded, `spotted` pushed for each its
    /// last look did not see.
    fn look(&mut self, world: &mut World, entity: Entity) {
        let Some((sight, see_stance)) = world
            .get::<Perception>(entity)
            .and_then(|perception| Some((perception.sight.as_ref()?, perception.see_stance)))
        else {
            return;
        };
        let Some(centre) = centre_of(world, entity) else {
            if self.warned.insert(entity) {
                log::warn!("Perception on {entity:?}: no point to look from; it sees nothing");
            }
            return;
        };
        let view = View::of(world, entity, sight, centre);
        let slot = self.candidates_for(world, &sight.see);
        self.saw.clear();
        // Under a `Floors` table, its floor's candidates alone, its rays
        // cast on its floor (redo 8.13).
        let floor = world
            .has_resource::<Floors>()
            .then(|| floor_of(world, entity));
        let filter = floor_filter(world, entity, SpatialFilter::new().excluding(entity));
        for at in 0..self.candidates[slot].1.len() {
            let (target, point) = self.candidates[slot].1[at];
            if target == entity || floor.is_some_and(|floor| floor_of(world, target) != floor) {
                continue;
            }
            let Some(ray) = view.reaches(sight, point) else {
                continue;
            };
            if !see_stance.passes(world, entity, target)
                || !view.clear(world, sight, &filter, (target, point), ray)
            {
                continue;
            }
            self.saw.push((target, point));
        }
        let Some(perception) = world.get_mut::<Perception>(entity) else {
            return;
        };
        let mut fresh = Vec::new();
        for &(target, point) in &self.saw {
            if !perception.saw.contains(&target) {
                fresh.push((target, point));
            }
            perception.remember_on(Some(target), point, Sense::Seen, 0.0, floor.unwrap_or(0));
        }
        perception.saw.clear();
        perception
            .saw
            .extend(self.saw.iter().map(|&(target, _)| target));
        if let Some(counts) = world.get_resource_mut::<PerceptionCounts>() {
            counts.looks += 1;
        }
        self.tell(world, entity);
        if !fresh.is_empty() && cue_named(world, entity, SPOTTED) {
            for (target, point) in fresh {
                push_sensed_cue(
                    world,
                    SensedCue {
                        event: SPOTTED,
                        subject: entity,
                        other: Some(target),
                        at: point,
                        act: None,
                    },
                );
            }
        }
    }

    /// Tells `entity`'s sightings and hearings younger than its look's
    /// interval to each other perceiver within its share's radius whose
    /// tags pass its filter, in the World's order, their ages kept: a told
    /// record, never over a fresher one, and told on to no one; and the
    /// acts it witnessed and has not told on, once, each to a listener
    /// that keeps none (§2.8, Q24).
    fn tell(&mut self, world: &mut World, entity: Entity) {
        let Some(perception) = world.get::<Perception>(entity) else {
            return;
        };
        let (Some(share), Some(every)) = (
            perception.share.as_ref(),
            perception.sight.as_ref().map(|sight| sight.every),
        ) else {
            return;
        };
        self.told.clear();
        self.told.extend(
            perception
                .records
                .iter()
                .filter(|record| record.sense != Sense::Told && record.age < every)
                .copied(),
        );
        let acts = has_untold(world, entity);
        if self.told.is_empty() && !acts {
            return;
        }
        let Some(centre) = centre_of(world, entity) else {
            return;
        };
        self.listeners_of(world, entity, centre, share);
        for &other in &self.listeners {
            if let Some(listener) = world.get_mut::<Perception>(other) {
                for record in &self.told {
                    listener.remember_on(
                        record.target,
                        record.point,
                        Sense::Told,
                        record.age,
                        record.floor,
                    );
                }
            }
        }
        if acts {
            tell_acts(world, entity, &self.listeners);
        }
    }

    /// `entity`'s hearing of the step's `noises`: each within its reach
    /// whose source's kept tags pass its filter recorded, a sighting as
    /// fresh kept over it, `heard` pushed with the living source as the
    /// other.
    fn hear(&mut self, world: &mut World, entity: Entity, noises: &VecDeque<Noise>) {
        self.heard.clear();
        self.listed(world, entity, noises);
        if self.heard.is_empty() {
            return;
        }
        if let Some(perception) = world.get_mut::<Perception>(entity) {
            for &(source, point, floor) in &self.heard {
                perception.remember_on(known(source), point, Sense::Heard, 0.0, floor);
            }
        }
        if let Some(counts) = world.get_resource_mut::<PerceptionCounts>() {
            counts.heard += self.heard.len() as u64;
        }
        if cue_named(world, entity, HEARD) {
            for &(source, point, _) in &self.heard {
                push_sensed_cue(
                    world,
                    SensedCue {
                        event: HEARD,
                        subject: entity,
                        other: known(source),
                        at: point,
                        act: None,
                    },
                );
            }
        }
    }

    /// The other perceivers within `share`'s radius of `centre` whose tags
    /// pass its filter, on its floor under a `Floors` table, from the
    /// neighbour index, in the World's order, in `listeners`.
    fn listeners_of(&mut self, world: &World, entity: Entity, centre: Vec2, share: &ShareRules) {
        self.listeners.clear();
        #[cfg(test)]
        if world.has_resource::<tests::ByScan>() {
            tests::listeners_by_scan(self, world, entity, centre, share);
            return;
        }
        let Some(index) = self.index(world) else {
            return;
        };
        let floor = world
            .has_resource::<Floors>()
            .then(|| floor_of(world, entity));
        index.within(centre, share.radius, floor, |member| {
            if member.flags & PERCEIVER != 0
                && member.entity != entity
                && share.with.matches(world.get::<Tags>(member.entity))
                && share.stance.passes(world, entity, member.entity)
            {
                self.listeners.push(member.entity);
            }
        });
        let order = order_of(world);
        self.listeners
            .sort_unstable_by_key(|&other| order.key(other));
    }

    /// The step's hearings, before any perceiver's: each noise's hearers
    /// within its radius at the largest hearing scale from the neighbour
    /// index, on the noise's floor under a `Floors` table, each by its own
    /// scale and filter, sorted by hearer and then
    /// the noise's place, so each hears its noises oldest first at its
    /// place in the pass.
    fn listen(&mut self, world: &World, noises: &VecDeque<Noise>) {
        self.pairs.clear();
        if noises.is_empty() {
            return;
        }
        let most = self
            .perceivers
            .iter()
            .filter_map(|&entity| world.get::<Perception>(entity)?.hearing.as_ref())
            .map(|hearing| hearing.scale)
            .fold(0.0_f32, f32::max);
        if most <= 0.0 {
            return;
        }
        let Some(index) = self.index(world) else {
            return;
        };
        let floored = world.has_resource::<Floors>();
        for (at, noise) in noises.iter().enumerate() {
            let floor = floored.then_some(noise.floor);
            index.within(noise.point, noise.radius * most, floor, |member| {
                let entity = member.entity;
                if member.flags & HEARER == 0 || noise.source == Some(entity) {
                    return;
                }
                let Some(hearing) = world
                    .get::<Perception>(entity)
                    .and_then(|perception| perception.hearing.as_ref())
                else {
                    return;
                };
                if noise.point.distance(member.centre) > noise.radius * hearing.scale {
                    return;
                }
                let heard = match &hearing.hear {
                    None => true,
                    Some(filter) => noise
                        .tags
                        .as_ref()
                        .is_some_and(|tags| filter.matches(Some(tags))),
                };
                if heard {
                    self.pairs.push((entity.id(), at, entity));
                }
            });
        }
        // A live entity's index is its own, so the pairs' order is one.
        self.pairs.sort_unstable_by_key(|&(id, at, _)| (id, at));
    }

    /// `entity`'s noises this step, its pairs from [`Runner::listen`], their
    /// living sources and points, in `heard`.
    fn listed(&mut self, world: &World, entity: Entity, noises: &VecDeque<Noise>) {
        #[cfg(test)]
        if world.has_resource::<tests::ByScan>() {
            tests::hear_by_scan(self, world, entity, noises);
            return;
        }
        let first = self.pairs.partition_point(|&(id, _, _)| id < entity.id());
        for &(_, at, hearer) in &self.pairs[first..] {
            if hearer != entity {
                break;
            }
            let noise = &noises[at];
            let source = noise
                .source
                .filter(|&source| world.is_alive(source))
                .unwrap_or(Entity::PLACEHOLDER);
            self.heard.push((source, noise.point, noise.floor));
        }
    }

    /// The step's [`Neighbours`]; its absence warned of once.
    fn index<'w>(&mut self, world: &'w World) -> Option<&'w Neighbours> {
        let index = world.get_resource::<Neighbours>();
        if index.is_none() && !self.warned_index {
            self.warned_index = true;
            log::warn!("Perception: no Neighbours index; sharing and hearing reach no one");
        }
        index
    }

    /// The slot of `filter`'s candidates this pass: the entities whose tags
    /// pass it, with their centres, sorted by the World's order, gathered at
    /// the first look that names it.
    fn candidates_for(&mut self, world: &World, filter: &TagFilter) -> usize {
        if let Some(found) = self.candidates[..self.used]
            .iter()
            .position(|(known, _)| known == filter)
        {
            return found;
        }
        if self.used == self.candidates.len() {
            self.candidates.push((filter.clone(), Vec::new()));
        } else {
            self.candidates[self.used].0.clone_from(filter);
        }
        let order = order_of(world);
        let found = &mut self.candidates[self.used].1;
        found.clear();
        found.extend(
            world
                .query::<(Entity, &Tags)>()
                .filter(|(_, tags)| filter.matches(Some(tags)))
                .filter_map(|(entity, _)| Some((entity, centre_of(world, entity)?))),
        );
        found.sort_by_key(|&(entity, _)| order.key(entity));
        self.used += 1;
        self.used - 1
    }
}

#[cfg(test)]
#[path = "../tests/perception.rs"]
mod tests;
