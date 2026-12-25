//! Abilities: what an entity can do on a trigger, at a cost, with a
//! cooldown and charges, at a target: a spawn, an effect, an impulse or a
//! hitbox window; the `abilities` data kind, the `abilities` scene
//! component and [`use_ability`].

use std::fmt::Write as _;
use std::sync::Arc;

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::physics::{
    BodyKind, Collider, PhysicsConfig, Position, RigidBody, Shape, SpatialFilter, Velocity, overlap,
};
use tungsten_core::save::{RefCodec, RefReader, RefWriter, SaveOptions};
use tungsten_core::{
    AssetRegistry, CommandBuffer, ComponentRegistry, DataRef, DataRegistry, Entity, EventQueue,
    Inspectable, MissingAsset, Plugin, PrefabRegistry, PreparedComponent, Schedule, SpawnContext,
    Time, Transform, World, floor_filter, system,
};

use crate::build::handlers::{queue_use, use_calls};
use crate::build::supports::Support;
use crate::count_down;
use crate::damage::defense::Resist;
use crate::damage::effects::{EFFECTS, Effect, EffectRequest};
use crate::damage::health::Health;
use crate::damage::pipeline::{
    DamagePart, DamageRequest, check_hit_prep, hit_prep, refuse_hit_prep,
};
use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, PLATFORMER, RPG, SHOOTER,
    TOP_DOWN, describe, describe_kind, describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::rng::KitRng;
use crate::foundation::saved::order_of;
use crate::foundation::source::on_floor_of;
use crate::foundation::stats::{Stats, tail_back};
use crate::foundation::tags::{TagFilter, Tags, check_declared, valid_tag};
use crate::foundation::trace::{TraceKind, trace};
use crate::foundation::{non_negative, positive};
use crate::intent::action_input::{ACTION_INPUT, Intent};
use crate::intent::aim::{AIM, Aim};
use crate::intent::sheet::{
    DELIVERY, Sheet, Skill, SkillLine, delivery_saved, describe_skills, resolve as resolve_sheet,
};
use crate::intent::volley::{
    Run, VOLLEY_PAYLOAD, Volley, VolleyDef, describe_volley, fire as fire_volley, rounds,
};
use crate::intent::weapon::{
    HOLD_SLACK, Pending, WEAPON, Weapon, WeaponDef, WeaponState, describe_weapon, run_burst,
};
use crate::items::inventory::worn_block;
use crate::lifecycle::cap::{Tally, admit, refuses};
use crate::lifecycle::ended::Despawning;
use crate::lifecycle::hit_stop::Stopped;
use crate::motion::drive::{
    PrefabMotion, centre_of, point_of, prefab_centre_scaled, prefab_motion,
};
use crate::motion::knockback::knock_back;
use crate::motion::linear::LinearMotion;
use crate::motion::platformer::PlatformerController;
use crate::motion::target::describe_target;
use crate::nav::navigator::Navigator;
use crate::overlap::cone::{CONE_PAYLOAD, Cone, ConeDef, describe_cone, fire as fire_cone, widen};
use crate::overlap::hit::{Hitbox, MAX_EXTENT};
use crate::present::character::{
    CLIPS_FORM, CharacterAnimator, Clips, DEFAULT_MIN_SPEED, check_clips, own_velocity,
};
use crate::react::cues::{
    ABILITY_HELD, ABILITY_READY, ABILITY_REFUSED, ABILITY_RELEASED, KitCue, cue_named,
    push_kit_cue, reason_of,
};

/// [`AbilitiesPlugin`]'s system that counts cooldowns, refills and
/// intervals and fires the triggers, in the intent phase after
/// [`ACTION_INPUT`](crate::ACTION_INPUT) and [`AIM`](crate::AIM) when they
/// are registered.
pub const ABILITY_TICK: &str = "ability_tick";

/// The data kind of abilities, and the scene component.
pub(crate) const ABILITIES: &str = "abilities";
/// The scene components a sheet's area reads on a spawned prefab.
const HITBOX: &str = "hitbox";
const PROJECTILE: &str = "projectile";
/// The shapes an ability's fields refer to.
pub(crate) const ABILITY: &str = "ability";
const ABILITY_TRIGGER: &str = "ability_trigger";
const ABILITY_COST: &str = "ability_cost";
const ABILITY_CHARGES: &str = "ability_charges";
const ABILITY_TARGET: &str = "ability_target";
pub(crate) const ABILITY_PAYLOAD: &str = "ability_payload";
const SPAWN_PAYLOAD: &str = "spawn_payload";
const LOB: &str = "lob";
const PLACE_PAYLOAD: &str = "place_payload";
const CONDUCT_PAYLOAD: &str = "conduct_payload";
/// The most chains a World runs at once.
const MAX_CHAINS: usize = 64;
/// The name a save holds the chains in flight under.
const CONDUCTIONS: &str = "conductions";
const SKILL: &str = "skill";
const SKILL_BASES: &str = "skill_bases";
const SKILL_LINE: &str = "skill_line";
/// The target's `nearest` shape, which [`describe_target`] describes.
const NEAREST_SHAPE: &str = "nearest";
/// The scene component the spawn payload's prefab must hold with a speed.
pub(crate) const LINEAR_MOTION: &str = "linear_motion";

/// Whether `name` is a stat name, as `Stats` reads one.
fn valid_stat(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|first| first.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// What fires an ability. A match outside this crate needs a wildcard arm,
/// since later forms are additions.
///
/// Data form, one field: `{ "action": "attack" }`, an [`Intent`] slot
/// pressed; `{ "held": "fire" }`, a slot held, a use each step its cooldown
/// and charges allow; `{ "held_moving": "dash" }`, the same on the steps its
/// holder goes; `{ "interval": 1.5 }`, seconds of game time between uses; or
/// `{ "manual": {} }`, [`use_ability`] and the `ability` cue action alone.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Trigger {
    /// [`use_ability`] and the `ability` cue action alone.
    Manual,
    /// The intent slot of this name, when pressed.
    Action(String),
    /// Every this many seconds of game time, at most once a step.
    Interval(f32),
    /// The intent slot of this name, each step it is held: its cooldown and
    /// charges gate the uses, so a 0.1 s cooldown fires every 0.1 s.
    Held(String),
    /// The intent slot of this name, as [`Held`](Self::Held), each step its
    /// holder goes: its intent moves it or its [`Navigator`] is on its way,
    /// and it moves by itself at 10 px/s or more, the speed a
    /// [`CharacterAnimator`] walks from by default, across alone for a
    /// platformer in the air; one with no `Velocity`, which nothing stops,
    /// goes as it means to. A step it stands, leans on a wall or waits on a
    /// stalled path is no use and no refusal. The slot is down while held
    /// or pressed, so a tap let go between two steps, which `Held` drops,
    /// counts once. The load refuses it a [`Weapon`] that charges or spins
    /// up, which wait on `Held`.
    HeldMoving(String),
}

/// Which direction a use takes. A match outside this crate needs a
/// wildcard arm, since later forms are additions.
///
/// Data form: `"direction": "movement"` or `"direction": "away"`; `aim`,
/// the default, is left out. `aim` and `movement` steer a `self` or `aim`
/// target's use, and a `nearest` or `random` target's use points at its
/// target with either; `away` turns an `aim`, `nearest` or `random`
/// target's use round.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Direction {
    /// The entity's [`Aim`], else its [`Intent`]'s aim.
    #[default]
    Aim,
    /// The [`Intent`]'s movement, else the aim's: a dodge along the move
    /// stick while the entity aims elsewhere.
    Movement,
    /// Away from the target: a `nearest` or `random` target's use from its
    /// target's point to the entity, an `aim` target's against the aim. A
    /// `self` target has no point to turn from: its use has no direction,
    /// and the load refuses the pair.
    Away,
}

/// What an ability aims at. A match outside this crate needs a wildcard
/// arm, since later forms are additions.
///
/// Data form, one field: `{ "self": {} }`, `{ "aim": {} }`,
/// `{ "nearest": { "all": ["team.enemy"], "range": 320 } }` or
/// `{ "random": { "all": ["team.enemy"], "range": 320 } }`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum AbilityTarget {
    /// The entity itself, at its point, in the direction its [`Aim`] or its
    /// [`Intent`] gives, when either does.
    Itself,
    /// The entity itself, in the direction its [`Aim`] or its [`Intent`]
    /// gives; no direction, no use.
    Aim,
    /// The nearest live entity whose tags pass the filter, within the
    /// range.
    Nearest {
        /// The tags it carries; names an `all` or an `any` tag.
        filter: TagFilter,
        /// World pixels from the entity; any distance when `None`.
        range: Option<f32>,
    },
    /// One of the live entities whose tags pass the filter, within the
    /// range, drawn from the kit's random stream.
    Random {
        /// The tags it carries; names an `all` or an `any` tag.
        filter: TagFilter,
        /// World pixels from the entity; any distance when `None`.
        range: Option<f32>,
    },
}

/// One thing a use does. A match outside this crate needs a wildcard arm,
/// since later payloads are additions.
///
/// Data form, one field: `{ "spawn": { "prefab": "bolt", "speed": 420, "offset": 12 } }`,
/// `{ "volley": { "prefab": "pellet", "speed": 520, "count": 8, "arc": 20 } }`,
/// `{ "effect": "swift" }`, `{ "impulse": 600 }` or `{ "hitbox": 0.2 }`. A
/// spawn with `"centred": true` or a `"lob": { "speed": 600, "time": [0.3,
/// 1.2] }` in place of a `speed` reads as a [`SpawnWith`], boxed so every
/// payload stays as small as a plain spawn.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Payload {
    /// A prefab spawned from the entity at its point plus `offset` along
    /// the direction, with its [`LinearMotion`]'s velocity `speed` along it
    /// when `speed` is above 0, its acceleration kept (the prefab then holds
    /// a `linear_motion`, which the load checks).
    Spawn {
        /// The manifest prefab ID.
        prefab: String,
        /// World pixels per second along the direction; 0 leaves the
        /// prefab's own motion.
        speed: f32,
        /// World pixels from the entity's point along the direction.
        offset: f32,
    },
    /// A spawn placed by its centre or lobbed onto the aim's point.
    SpawnWith(Box<SpawnWith>),
    /// A pattern of rounds spawned in one run ([`Volley`]).
    Volley(Box<Volley>),
    /// Rays fanned about the direction, hitting and pushing what they meet,
    /// at once or as a widening front ([`Cone`]).
    Cone(Box<Cone>),
    /// A strike on the target that jumps on, one receiver a step, weaker
    /// each jump ([`Conduct`]); for a `nearest` or `random` target.
    Conduct(Box<Conduct>),
    /// A prefab set down by its centre at the aim's point ([`Place`]),
    /// refused before anything is spent with no point, no room or at its
    /// cap.
    Place(Box<Place>),
    /// An effect queued on the target entity, from the entity.
    Effect(DataRef<Effect>),
    /// The entity pushed along the direction at this speed, through its
    /// [`Knockback`](crate::Knockback); a negative speed pushes it against
    /// the direction, a recoil.
    Impulse(f32),
    /// The entity's own [`Hitbox`] armed for this many seconds.
    Hitbox(f32),
}

impl Payload {
    /// Whether it needs a direction.
    fn needs_direction(&self) -> bool {
        match self {
            Payload::Spawn { speed, .. } => *speed > 0.0,
            Payload::SpawnWith(spawn) => spawn.speed > 0.0,
            Payload::Volley(volley) => volley.needs_direction(),
            Payload::Impulse(_) | Payload::Cone(_) => true,
            Payload::Effect(_) | Payload::Hitbox(_) | Payload::Conduct(_) | Payload::Place(_) => {
                false
            }
        }
    }

    /// A spawn's lob and whether it is centred: what needs the aim's point.
    fn lob(&self) -> Option<(&Lob, bool)> {
        match self {
            Payload::SpawnWith(spawn) => spawn.lob.as_ref().map(|lob| (lob, spawn.centred)),
            _ => None,
        }
    }

    /// A spawn's prefab, speed, offset, centring and lob, in either form.
    fn spawn(&self) -> Option<(&str, f32, f32, bool, Option<&Lob>)> {
        match self {
            Payload::Spawn {
                prefab,
                speed,
                offset,
            } => Some((prefab, *speed, *offset, false, None)),
            Payload::SpawnWith(spawn) => Some((
                &spawn.prefab,
                spawn.speed,
                spawn.offset,
                spawn.centred,
                spawn.lob.as_ref(),
            )),
            _ => None,
        }
    }
}

/// A spawn payload with its options: a [`Payload::Spawn`]'s prefab, speed
/// and offset, and its prefab's centre (its `rigid_body`'s offset, else a
/// bodiless one's hurtbox, hitbox, pickup or projectile shape offset, else
/// its sprite's drawn centre) placed on the entity's centre
/// ([`centre_of`](crate::centre_of)) rather than its point on the entity's
/// point, or a [`Lob`] in place of its speed. Its data form is the `spawn`
/// payload's with `centred` or `lob`.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Ability, Lob, Payload, SpawnWith};
///
/// let flask = SpawnWith::new("flask").centred().with_lob(Lob::new(600.0, [0.3, 1.2]));
/// assert!(flask.is_centred() && flask.lob().is_some());
/// let throw = Ability::new().with_payload(Payload::SpawnWith(Box::new(flask)));
/// let data = serde_json::to_value(&throw).unwrap();
/// assert_eq!(data["payload"][0]["spawn"]["centred"], true);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct SpawnWith {
    prefab: String,
    speed: f32,
    offset: f32,
    centred: bool,
    lob: Option<Lob>,
}

impl SpawnWith {
    /// A spawn of the manifest prefab `prefab`, at the entity's point, its
    /// own motion left.
    #[must_use]
    pub fn new(prefab: impl Into<String>) -> Self {
        Self {
            prefab: prefab.into(),
            speed: 0.0,
            offset: 0.0,
            centred: false,
            lob: None,
        }
    }

    /// The spawn, its `LinearMotion`'s velocity `speed` along the direction.
    ///
    /// # Panics
    ///
    /// When `speed` is not finite and at least 0, or the spawn lobs.
    #[must_use]
    #[track_caller]
    pub fn with_speed(mut self, speed: f32) -> Self {
        assert!(
            speed.is_finite() && speed >= 0.0,
            "SpawnWith::with_speed: speed must be finite and >= 0 (got {speed})"
        );
        assert!(
            self.lob.is_none() || speed == 0.0,
            "SpawnWith::with_speed: a lob takes the speed's place"
        );
        self.speed = speed;
        self
    }

    /// The spawn, `offset` world pixels on along the direction.
    ///
    /// # Panics
    ///
    /// When `offset` is not finite.
    #[must_use]
    #[track_caller]
    pub fn with_offset(mut self, offset: f32) -> Self {
        assert!(
            offset.is_finite(),
            "SpawnWith::with_offset: offset must be finite (got {offset})"
        );
        self.offset = offset;
        self
    }

    /// The spawn, its prefab's centre on the entity's centre.
    #[must_use]
    pub fn centred(mut self) -> Self {
        self.centred = true;
        self
    }

    /// The spawn, lobbed onto the aim's point by `lob`.
    ///
    /// # Panics
    ///
    /// When the spawn has a speed.
    #[must_use]
    #[track_caller]
    pub fn with_lob(mut self, lob: Lob) -> Self {
        assert!(
            self.speed == 0.0,
            "SpawnWith::with_lob: a lob takes the speed's place (got speed {})",
            self.speed
        );
        self.lob = Some(lob);
        self
    }

    /// The manifest prefab ID.
    #[must_use]
    pub fn prefab(&self) -> &str {
        &self.prefab
    }

    /// World pixels per second along the direction; 0 leaves the prefab's
    /// own motion.
    #[must_use]
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// World pixels from the entity's point along the direction.
    #[must_use]
    pub fn offset(&self) -> f32 {
        self.offset
    }

    /// Whether its prefab's centre lands on the entity's centre.
    #[must_use]
    pub fn is_centred(&self) -> bool {
        self.centred
    }

    /// Its lob, when it lobs.
    #[must_use]
    pub fn lob(&self) -> Option<&Lob> {
        self.lob.as_ref()
    }
}

/// A spawn's lob: the launch that lands its prefab on the aim's point, a
/// flight of `distance / speed` seconds clamped to `time` and rounded to
/// whole fixed steps, by the body its prefab gives: a dynamic body's
/// `Velocity` under the physics' gravity times its `gravity_scale`, else
/// its `linear_motion`'s velocity under that motion's acceleration. The
/// aim's point is a `nearest` or `random` target's point (its centre for a
/// centred spawn), else the entity's [`Aim::point`]; a use without one is
/// refused before anything is spent.
///
/// Data form: `{ "speed": 600, "time": [0.3, 1.2] }`.
///
/// # Examples
///
/// ```
/// use tungsten_kit::Lob;
///
/// let throw = Lob::new(600.0, [0.3, 1.2]);
/// assert_eq!((throw.speed(), throw.time()), (600.0, [0.3, 1.2]));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lob {
    speed: f32,
    time: [f32; 2],
}

impl Lob {
    /// A lob at `speed` world pixels per second over the ground, its flight
    /// at least `time[0]` and at most `time[1]` seconds.
    ///
    /// # Panics
    ///
    /// Unless `speed` is finite and above 0 and `0 < time[0] <= time[1]`,
    /// both finite.
    #[must_use]
    #[track_caller]
    pub fn new(speed: f32, time: [f32; 2]) -> Self {
        assert!(
            speed.is_finite() && speed > 0.0,
            "Lob::new: speed must be finite and > 0 (got {speed})"
        );
        assert!(
            time.iter().all(|t| t.is_finite()) && 0.0 < time[0] && time[0] <= time[1],
            "Lob::new: time must be finite with 0 < min <= max (got {time:?})"
        );
        Self { speed, time }
    }

    /// World pixels per second over the ground.
    #[must_use]
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// The flight's least and greatest seconds.
    #[must_use]
    pub fn time(&self) -> [f32; 2] {
        self.time
    }

    /// The flight from `from` to `to` in whole steps of `step` seconds:
    /// the distance over the speed, clamped to its time, at least a step.
    fn flight(&self, from: Vec2, to: Vec2, step: f32) -> f32 {
        let seconds = (from.distance(to) / self.speed).clamp(self.time[0], self.time[1]);
        (seconds / step).round().max(1.0) * step
    }
}

/// The launch velocity that carries a body from `from` to `to` in `time`
/// seconds under a constant `gravity`, an acceleration: `(to − from) / time
/// − ½ gravity · time`. It is exact for a [`LinearMotion`], whose step
/// moves by its mean velocity; a dynamic body, which adds its gravity before
/// it moves in each physics substep `h`, needs `½ gravity · h` less, which a
/// spawn's [`Lob`] takes off.
///
/// # Panics
///
/// When `time` is not finite and above 0.
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_kit::lob_velocity;
///
/// let launch = lob_velocity(Vec2::ZERO, Vec2::new(300.0, 0.0), 0.5, Vec2::new(0.0, 800.0));
/// assert_eq!(launch, Vec2::new(600.0, -200.0));
/// ```
#[must_use]
#[track_caller]
pub fn lob_velocity(from: Vec2, to: Vec2, time: f32, gravity: Vec2) -> Vec2 {
    assert!(
        time.is_finite() && time > 0.0,
        "lob_velocity: time must be finite and > 0 (got {time})"
    );
    (to - from) / time - gravity * (0.5 * time)
}

/// A prefab set down by its centre at the aim's point: a `nearest` or
/// `random` target's centre, else the entity's [`Aim::point`], within
/// `range` of the entity's centre when given. A use is refused before
/// anything is spent with no point or one past the range
/// ([`Used::NoTarget`]), with the prefab's body there meeting a solid tile
/// or a body that is not dynamic, the entity's own aside, in any layer,
/// sensors and one-way tiles left out ([`Used::NoRoom`]; a prefab without a
/// body always has room), or with its [`Cap`](crate::Cap) refusing it, the
/// use's earlier spawns and places into its group counted
/// ([`Used::Capped`]). It spawns from the entity, with the sheet's delivery
/// when the ability has one.
///
/// Data form: `{ "place": { "prefab": "salt", "range": 240 } }`, `range`
/// left out for any distance.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Ability, Payload, Place};
///
/// let salt = Place::new("salt").within(240.0);
/// assert_eq!((salt.prefab(), salt.range()), ("salt", Some(240.0)));
/// let ward = Ability::new().with_payload(Payload::Place(Box::new(salt)));
/// let data = serde_json::to_value(&ward).unwrap();
/// assert_eq!(data["payload"][0]["place"]["range"], 240.0);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    prefab: String,
    range: Option<f32>,
}

impl Place {
    /// A place of the manifest prefab `prefab`, at any distance.
    #[must_use]
    pub fn new(prefab: impl Into<String>) -> Self {
        Self {
            prefab: prefab.into(),
            range: None,
        }
    }

    /// The place, within `range` world pixels of the entity's centre.
    ///
    /// # Panics
    ///
    /// When `range` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn within(mut self, range: f32) -> Self {
        assert!(
            range.is_finite() && range > 0.0,
            "Place::within: range must be finite and > 0 (got {range})"
        );
        self.range = Some(range);
        self
    }

    /// The manifest prefab ID.
    #[must_use]
    pub fn prefab(&self) -> &str {
        &self.prefab
    }

    /// World pixels from the entity's centre; any distance when `None`.
    #[must_use]
    pub fn range(&self) -> Option<f32> {
        self.range
    }
}

/// The substeps a physics step of `step` seconds runs, as
/// [`PhysicsConfig::substeps`] documents it: its count, or in a World with a
/// kinematic body with a collider, `clamp(⌈count · step · 60 − 0.001⌉,
/// count, 2 · count)`.
fn substeps_of(world: &World, config: &PhysicsConfig, step: f32) -> u32 {
    let count = config.substeps.max(1);
    let kinematic = world
        .query::<(&RigidBody, &Collider)>()
        .any(|(body, _)| body.kind == BodyKind::Kinematic);
    if !kinematic {
        return count;
    }
    let wanted = (count as f32 * step * 60.0 - 0.001).ceil();
    (wanted as u32).clamp(count, count.saturating_mul(2))
}

/// A lob's launch, by the body its prefab gives.
enum Launch {
    /// A dynamic body's `Velocity`.
    Body(Vec2),
    /// A `linear_motion` with its velocity and kept acceleration.
    Linear(LinearMotion),
}

/// The launch that lands a prefab moving as `motion` says on `to` from
/// `from`; `None` for a prefab with neither a dynamic body nor a
/// `linear_motion`, which the load refuses.
fn launch(
    world: &World,
    motion: Option<&PrefabMotion>,
    from: Vec2,
    to: Vec2,
    lob: &Lob,
) -> Option<Launch> {
    let motion = motion?;
    let step = world
        .get_resource::<Time>()
        .map_or(1.0 / 60.0, Time::fixed_step);
    let time = lob.flight(from, to, step);
    if motion.dynamic {
        let config = world.get_resource::<PhysicsConfig>();
        let gravity = config.map_or(Vec2::ZERO, |config| config.gravity) * motion.gravity_scale;
        let substeps = config.map_or(1, |config| substeps_of(world, config, step));
        let h = step / substeps as f32;
        return Some(Launch::Body(
            lob_velocity(from, to, time, gravity) - gravity * (0.5 * h),
        ));
    }
    let acceleration = motion.acceleration?;
    Some(Launch::Linear(
        LinearMotion::new(lob_velocity(from, to, time, acceleration))
            .with_acceleration(acceleration),
    ))
}

/// An ability's charges: a use takes one, time gives them back.
#[derive(Debug, Clone, PartialEq)]
struct Charges {
    max: u32,
    refill: f32,
    all: bool,
    /// The intent slot whose press reloads the magazine; only with `all`.
    reload: Option<String>,
}

/// An ability's definition: what fires it, what it costs, how long it waits
/// between uses, its charges, what it aims at and what a use does. The
/// `abilities` kind's entry or an ability in place in an entity's
/// `abilities` list.
///
/// Data form:
///
/// ```json
/// {
///   "trigger": { "action": "attack" },
///   "cost": { "stat": "mana", "amount": 10 },
///   "cooldown": 0.8,
///   "charges": { "max": 6, "refill": 1.5, "all": false },
///   "target": { "nearest": { "all": ["team.enemy"], "range": 320 } },
///   "payload": [{ "spawn": { "prefab": "bolt", "speed": 420, "offset": 12 } }, { "effect": "swift" }]
/// }
/// ```
///
/// `trigger` `manual`, `cost` none, `cooldown` 0, `charges` none,
/// `target` `self` and `direction` `aim` by default (`"direction":
/// "movement"` points a `self` or `aim` target's use along the intent's
/// movement, else the aim, and `"away"` turns an `aim`, `nearest` or
/// `random` target's use round); `payload` at least one, run in order. A
/// cost's optional `scale` names a stat whose value for the user multiplies
/// the amount ([`cost_for`](Self::cost_for)). The load checks each prefab (with a `linear_motion` when it spawns with a
/// speed, a dynamic body or a `linear_motion` when it lobs), each effect and each target's tags.
/// A `weapon` block adds a bloom, a burst, a spin-up and charge levels
/// ([`Weapon`]), and `charges`' `reload` names a slot that reloads the
/// magazine. `"blocked_by": ["status.overheated"]` refuses a use while its
/// user carries any of those tags ([`Used::Blocked`]).
///
/// # Examples
///
/// ```
/// use tungsten_core::DataRef;
/// use tungsten_kit::{Ability, AbilityTarget, Payload, TagFilter, Trigger};
///
/// let wand = Ability::new()
///     .with_trigger(Trigger::Interval(0.5))
///     .with_cost("mana", 2.0)
///     .with_cooldown(0.2)
///     .with_charges(3, 1.5, false)
///     .with_target(AbilityTarget::Nearest {
///         filter: TagFilter::new().all(["team.enemy"]),
///         range: Some(320.0),
///     })
///     .with_payload(Payload::Spawn { prefab: "bolt".to_string(), speed: 420.0, offset: 12.0 })
///     .with_payload(Payload::Effect(DataRef::by_id("swift")));
/// assert_eq!(wand.cooldown(), 0.2);
/// assert_eq!(wand.charges(), Some((3, 1.5, false)));
/// assert_eq!(wand.payload().len(), 2);
/// let data = serde_json::to_value(&wand).unwrap();
/// assert_eq!(data["trigger"], serde_json::json!({ "interval": 0.5 }));
/// assert_eq!(serde_json::from_value::<Ability>(data).unwrap(), wand);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "AbilityDef", into = "AbilityDef")]
pub struct Ability {
    trigger: Trigger,
    cost: Option<(String, f32)>,
    /// The stat whose value multiplies the cost; only with a cost.
    cost_scale: Option<String>,
    cooldown: f32,
    charges: Option<Charges>,
    target: AbilityTarget,
    /// The direction a `self` or `aim` target's use takes.
    direction: Direction,
    payload: Vec<Payload>,
    /// Its context, `skill.*` by convention; sorted.
    tags: Vec<String>,
    /// Its skill sheet, when it has one.
    skill: Option<Box<Skill>>,
    /// Its weapon block, when it has one.
    weapon: Option<Box<Weapon>>,
    /// What few abilities have, shared: the ticker's clone of an inline
    /// ability copies the pointer.
    shared: Option<Arc<AbilityShared>>,
}

/// An ability's parts behind its one pointer: the sprite a bar shows, the
/// clip a use plays and the tags on its user that block it (Sexton's step
/// 8).
#[derive(Debug, Clone, Default, PartialEq)]
struct AbilityShared {
    icon: Option<String>,
    clip: Option<Clips>,
    /// Sorted, each once.
    blocked_by: Vec<String>,
}

impl Default for Ability {
    /// [`new`](Self::new).
    fn default() -> Self {
        Self::new()
    }
}

impl Ability {
    /// A manual ability with no cost, no cooldown, no charges, aimed at the
    /// entity itself, doing nothing.
    #[must_use]
    pub fn new() -> Self {
        Self {
            trigger: Trigger::Manual,
            cost: None,
            cost_scale: None,
            cooldown: 0.0,
            charges: None,
            target: AbilityTarget::Itself,
            direction: Direction::Aim,
            payload: Vec::new(),
            tags: Vec::new(),
            skill: None,
            weapon: None,
            shared: None,
        }
    }

    /// Its shared parts, to change.
    fn shared_mut(&mut self) -> &mut AbilityShared {
        Arc::make_mut(self.shared.get_or_insert_with(Arc::default))
    }

    /// The ability, with `icon`, a manifest sprite ID, for a bar to show
    /// ([`Abilities::icon`]); the load checks it.
    #[must_use]
    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.shared_mut().icon = Some(icon.into());
        self
    }

    /// The ability, playing `clips` once on its user's
    /// [`CharacterAnimator`] after a use's payloads
    /// ([`play`](CharacterAnimator::play)).
    #[must_use]
    pub fn with_clip(mut self, clips: impl Into<Clips>) -> Self {
        self.shared_mut().clip = Some(clips.into());
        self
    }

    /// The ability, blocked while its user carries any of `tags` too
    /// (Sexton's step 8): a use is refused [`Used::Blocked`] before its
    /// cooldown is asked, and spends nothing. A burst or a wind-up already
    /// begun runs on.
    ///
    /// # Panics
    ///
    /// When a name is not a tag name.
    ///
    /// # Examples
    ///
    /// ```
    /// use tungsten_core::{DataRef, Plugin, Schedule, World};
    /// use tungsten_kit::{Abilities, AbilitiesPlugin, Ability, Payload, Tags, Used, use_ability};
    ///
    /// let mut world = World::new();
    /// let mut schedule = Schedule::new();
    /// AbilitiesPlugin.build(&mut schedule, &mut world);
    /// let blow = Ability::new()
    ///     .with_blocked_by(["status.overheated"])
    ///     .with_payload(Payload::Hitbox(0.2));
    /// let smith = world.spawn_with((
    ///     Abilities::new().with(DataRef::inline(blow)),
    ///     Tags::new(["status.overheated"]),
    /// ));
    /// assert_eq!(use_ability(&mut world, smith, "#0"), Used::Blocked);
    /// world.get_mut::<Tags>(smith).unwrap().remove("status.overheated");
    /// assert_eq!(use_ability(&mut world, smith, "#0"), Used::Used);
    /// ```
    #[must_use]
    #[track_caller]
    pub fn with_blocked_by(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut names: Vec<String> = tags.into_iter().map(Into::into).collect();
        for tag in &names {
            assert!(
                valid_tag(tag),
                "Ability::with_blocked_by: `{tag}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
            );
        }
        names.extend_from_slice(self.blocked_by());
        names.sort();
        names.dedup();
        if !names.is_empty() {
            self.shared_mut().blocked_by = names;
        }
        self
    }

    /// Its icon, a manifest sprite ID, when it has one.
    #[must_use]
    pub fn icon(&self) -> Option<&str> {
        self.shared.as_ref()?.icon.as_deref()
    }

    /// The clip a use plays on its user, when it has one.
    #[must_use]
    pub fn clip(&self) -> Option<&Clips> {
        self.shared.as_ref()?.clip.as_ref()
    }

    /// The tags on its user that block it, sorted.
    #[must_use]
    pub fn blocked_by(&self) -> &[String] {
        self.shared
            .as_ref()
            .map_or(&[], |shared| shared.blocked_by.as_slice())
    }

    /// The ability, in the context `tags` (`skill.spell`), which a skill's
    /// sheet and its hits read; sorted and deduplicated.
    ///
    /// # Panics
    ///
    /// When a name is not a tag name.
    #[must_use]
    #[track_caller]
    pub fn with_tags(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tags.extend(tags.into_iter().map(Into::into));
        for tag in &self.tags {
            assert!(
                valid_tag(tag),
                "Ability::with_tags: `{tag}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
            );
        }
        self.tags.sort();
        self.tags.dedup();
        self
    }

    /// The ability, a skill: a use resolves `skill`'s sheet before its
    /// cost, the sheet's cost and cooldown replace its own, and each
    /// payload carries the sheet's [`Delivery`](crate::Delivery).
    #[must_use]
    pub fn with_skill(mut self, skill: Skill) -> Self {
        self.skill = Some(Box::new(skill));
        self
    }

    /// Its context tags, sorted.
    #[must_use]
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// Its skill sheet, when it is a skill.
    #[must_use]
    pub fn skill(&self) -> Option<&Skill> {
        self.skill.as_deref()
    }

    /// The ability, fired by `trigger`.
    ///
    /// # Panics
    ///
    /// When an interval is not finite and above 0, or an action is not an
    /// event name (`[a-z][a-z0-9_]*`).
    #[must_use]
    #[track_caller]
    pub fn with_trigger(mut self, trigger: Trigger) -> Self {
        match &trigger {
            Trigger::Interval(seconds) => assert!(
                seconds.is_finite() && *seconds > 0.0,
                "Ability::with_trigger: the interval must be finite and > 0 (got {seconds})"
            ),
            Trigger::Action(slot) | Trigger::Held(slot) | Trigger::HeldMoving(slot) => assert!(
                valid_stat(slot),
                "Ability::with_trigger: `{slot}` is not a slot name (`[a-z][a-z0-9_]*`)"
            ),
            Trigger::Manual => {}
        }
        self.trigger = trigger;
        self
    }

    /// The ability, spending `amount` of the stat `stat`'s base per use; a
    /// base below it refuses the use.
    ///
    /// # Panics
    ///
    /// When `stat` is not `[a-z][a-z0-9_]*` or `amount` is not finite and
    /// at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_cost(mut self, stat: &str, amount: f32) -> Self {
        assert!(
            valid_stat(stat),
            "Ability::with_cost: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
        );
        assert!(
            amount.is_finite() && amount >= 0.0,
            "Ability::with_cost: amount must be finite and >= 0 (got {amount})"
        );
        self.cost = Some((stat.to_owned(), amount));
        self
    }

    /// The ability, its cost scaled by its user's value of the stat
    /// `stat`: 2 spends twice the amount, 0 nothing; a user without it pays
    /// the amount.
    ///
    /// # Panics
    ///
    /// When `stat` is not `[a-z][a-z0-9_]*` or the ability has no cost.
    #[must_use]
    #[track_caller]
    pub fn with_cost_scale(mut self, stat: &str) -> Self {
        assert!(
            valid_stat(stat),
            "Ability::with_cost_scale: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
        );
        assert!(
            self.cost.is_some(),
            "Ability::with_cost_scale: the ability has no cost to scale; call `with_cost` first"
        );
        self.cost_scale = Some(stat.to_owned());
        self
    }

    /// The ability, waiting `seconds` between uses, counted at the
    /// entity's `cooldown_rate` stat's rate.
    ///
    /// # Panics
    ///
    /// When `seconds` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_cooldown(mut self, seconds: f32) -> Self {
        assert!(
            seconds.is_finite() && seconds >= 0.0,
            "Ability::with_cooldown: seconds must be finite and >= 0 (got {seconds})"
        );
        self.cooldown = seconds;
        self
    }

    /// The ability, with `max` charges, a use taking one: one comes back
    /// every `refill` seconds of game time, or, with `all`, every one
    /// `refill` seconds after the last runs out.
    ///
    /// # Panics
    ///
    /// When `max` is 0 or `refill` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_charges(mut self, max: u32, refill: f32, all: bool) -> Self {
        assert!(max >= 1, "Ability::with_charges: max must be at least 1");
        assert!(
            refill.is_finite() && refill > 0.0,
            "Ability::with_charges: refill must be finite and > 0 (got {refill})"
        );
        // A reload slot set before stays while the charges still come back
        // together.
        let reload = self
            .charges
            .take()
            .filter(|_| all)
            .and_then(|charges| charges.reload);
        self.charges = Some(Charges {
            max,
            refill,
            all,
            reload,
        });
        self
    }

    /// The ability, a press of intent slot `slot` reloading its magazine:
    /// emptying it and starting its refill, as when its last charge is
    /// spent; a full or reloading magazine ignores it, and a use meanwhile
    /// is refused `no_charge`. [`Abilities::reload`] and the cue `ability`
    /// action's `reload` op do the same.
    ///
    /// # Panics
    ///
    /// When the ability has no charges that come back together (`all`).
    #[must_use]
    #[track_caller]
    pub fn with_reload(mut self, slot: impl Into<String>) -> Self {
        let Some(charges) = self.charges.as_mut().filter(|charges| charges.all) else {
            panic!("Ability::with_reload: a reload refills a magazine, charges with `all`");
        };
        charges.reload = Some(slot.into());
        self
    }

    /// The ability, aimed at `target`.
    ///
    /// # Panics
    ///
    /// When a `nearest` or `random` filter names no `all` and no `any` tag,
    /// or its range is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_target(mut self, target: AbilityTarget) -> Self {
        if let AbilityTarget::Nearest { filter, range } | AbilityTarget::Random { filter, range } =
            &target
        {
            assert!(
                !filter.matches(None),
                "Ability::with_target: the filter names no `all` or `any` tag, so untagged entities would pass it"
            );
            if let Some(range) = range {
                assert!(
                    range.is_finite() && *range > 0.0,
                    "Ability::with_target: range must be finite and > 0 (got {range})"
                );
            }
        }
        self.target = target;
        self
    }

    /// The ability, its use taking `direction`: for a `self` or `aim`
    /// target the aim's by default, or the intent's movement, else the
    /// aim's; or [`Direction::Away`], turned round from its target. Like a
    /// conduction's target, the pair the load refuses, `away` with a `self`
    /// target, is not checked here: that use has no direction.
    #[must_use]
    pub fn with_direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }

    /// The ability, doing `payload` after its earlier payloads.
    ///
    /// # Panics
    ///
    /// When a spawn's speed or offset is not finite, its speed is below 0,
    /// an impulse is not finite, or a hitbox window is not finite and
    /// above 0.
    #[must_use]
    #[track_caller]
    pub fn with_payload(mut self, payload: Payload) -> Self {
        assert_payload(&payload, "Ability::with_payload");
        self.payload.push(payload);
        self
    }

    /// The ability with `weapon`'s bloom, burst, spin-up and charge levels
    /// ([`Weapon`]); the load checks a bloom's volley, a spin-up's and a
    /// charge's `held` trigger and a charge's empty payload.
    #[must_use]
    pub fn with_weapon(mut self, weapon: Weapon) -> Self {
        self.weapon = Some(Box::new(weapon));
        self
    }

    /// What fires it.
    #[must_use]
    pub fn trigger(&self) -> &Trigger {
        &self.trigger
    }

    /// The stat and amount a use spends, when it costs: the data's amount,
    /// before any [scale](Self::with_cost_scale).
    #[must_use]
    pub fn cost(&self) -> Option<(&str, f32)> {
        self.cost
            .as_ref()
            .map(|(stat, amount)| (stat.as_str(), *amount))
    }

    /// The stat its cost scales by, when it has one.
    #[must_use]
    pub fn cost_scale(&self) -> Option<&str> {
        self.cost_scale.as_deref()
    }

    /// The stat and amount a use by an entity with `stats` spends, which
    /// [`use_ability`] checks and takes: the amount times the entity's
    /// value of the [scale](Self::with_cost_scale) stat, at least 0, or
    /// the amount when it lacks the stat or there is no scale.
    #[must_use]
    pub fn cost_for(&self, stats: Option<&Stats>) -> Option<(&str, f32)> {
        let (stat, amount) = self.cost()?;
        let factor = self
            .cost_scale
            .as_deref()
            .and_then(|scale| stats?.get(scale))
            .unwrap_or(1.0);
        Some((stat, (amount * factor).max(0.0)))
    }

    /// Seconds between uses.
    #[must_use]
    pub fn cooldown(&self) -> f32 {
        self.cooldown
    }

    /// The speed of its first payload that flies at one, its own list
    /// before its charge levels': a spawn's (not a lob's) or a volley's,
    /// what a sheet's record starts `projectile_speed` from.
    pub(crate) fn first_speed(&self) -> Option<f32> {
        let levels = self
            .weapon
            .iter()
            .flat_map(|weapon| weapon.level_payloads())
            .flat_map(|(_, payloads)| payloads);
        self.payload.iter().chain(levels).find_map(|payload| {
            let speed = match payload {
                Payload::Volley(volley) => volley.speed,
                _ => payload.spawn()?.1,
            };
            (speed > 0.0).then_some(speed)
        })
    }

    /// Its first volley, walked as `first_speed`: a sheet's `pierce` base.
    pub(crate) fn first_volley(&self) -> Option<&Volley> {
        let levels = self.weapon.iter().flat_map(|w| w.level_payloads());
        let mut payloads = self.payload.iter().chain(levels.flat_map(|(_, list)| list));
        payloads.find_map(|payload| match payload {
            Payload::Volley(volley) => Some(&**volley),
            _ => None,
        })
    }

    /// Its charges, refill and whether they refill together, when it has
    /// charges.
    #[must_use]
    pub fn charges(&self) -> Option<(u32, f32, bool)> {
        self.charges.as_ref().map(|c| (c.max, c.refill, c.all))
    }

    /// The intent slot whose press reloads its magazine, when it has one.
    #[must_use]
    pub fn reload_slot(&self) -> Option<&str> {
        self.charges.as_ref().and_then(|c| c.reload.as_deref())
    }

    /// What it aims at.
    #[must_use]
    pub fn target(&self) -> &AbilityTarget {
        &self.target
    }

    /// The direction a `self` or `aim` target's use takes.
    #[must_use]
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// What a use does, in order.
    #[must_use]
    pub fn payload(&self) -> &[Payload] {
        &self.payload
    }

    /// Its weapon block, when it has one.
    #[must_use]
    pub fn weapon(&self) -> Option<&Weapon> {
        self.weapon.as_deref()
    }

    /// The load's check: each payload's prefab (with a `linear_motion`
    /// when it spawns with a speed) and effect, and each target's tags.
    pub(crate) fn check(&self, world: &World) -> Result<(), MissingAsset> {
        if let AbilityTarget::Nearest { filter, .. } | AbilityTarget::Random { filter, .. } =
            &self.target
        {
            let form = match self.target {
                AbilityTarget::Random { .. } => "random",
                _ => "nearest",
            };
            for (field, name) in filter_names(filter) {
                check_declared(world, &format!("target.{form}.{field}"), &name)?;
            }
        }
        let levels = self
            .weapon
            .iter()
            .flat_map(|weapon| weapon.level_payloads());
        let lists = std::iter::once((String::from("payload"), self.payload.as_slice()))
            .chain(levels.map(|(j, payloads)| (format!("weapon.charge.{j}.payload"), payloads)));
        for (list, payloads) in lists {
            for (i, payload) in payloads.iter().enumerate() {
                match payload {
                    Payload::Spawn { .. } | Payload::SpawnWith(_) => {
                        let (prefab, speed, _, _, lob) = payload.spawn().unwrap();
                        let field = format!("{list}.{i}.spawn.prefab");
                        world.check_prefab_id(&field, prefab)?;
                        let moves = world
                            .get_resource::<PrefabRegistry>()
                            .and_then(|prefabs| prefabs.get(prefab))
                            .is_some_and(|data| data.components.contains_key(LINEAR_MOTION));
                        if speed > 0.0 && !moves {
                            return Err(MissingAsset::new(
                                field,
                                "prefab with a `linear_motion`, for a spawn with a speed",
                                prefab,
                            ));
                        }
                        let launches = prefab_motion(world, prefab)
                            .is_some_and(|motion| motion.dynamic || motion.acceleration.is_some());
                        if lob.is_some() && !launches {
                            return Err(MissingAsset::new(
                                field,
                                "prefab with a dynamic `rigid_body` or a `linear_motion`, for a lob",
                                prefab,
                            ));
                        }
                    }
                    Payload::Volley(volley) => {
                        volley.check(world, &format!("{list}.{i}.volley"))?;
                    }
                    Payload::Effect(effect) => {
                        effect.check(world, &format!("{list}.{i}.effect"))?;
                    }
                    Payload::Cone(cone) => cone.check(world, &format!("{list}.{i}.cone"))?,
                    Payload::Conduct(conduct) => {
                        conduct.check(world, &format!("{list}.{i}.conduct"))?;
                    }
                    Payload::Place(place) => {
                        world
                            .check_prefab_id(&format!("{list}.{i}.place.prefab"), &place.prefab)?;
                    }
                    Payload::Impulse(_) | Payload::Hitbox(_) => {}
                }
            }
        }
        for (i, tag) in self.tags.iter().enumerate() {
            check_declared(world, &format!("tags.{i}"), tag)?;
        }
        for (i, tag) in self.blocked_by().iter().enumerate() {
            check_declared(world, &format!("blocked_by.{i}"), tag)?;
        }
        if let Some(skill) = &self.skill {
            skill.check(world, "skill")?;
        }
        if let Some(icon) = self.icon() {
            let interned = world
                .get_resource::<AssetRegistry>()
                .is_none_or(|assets| assets.sprite_id(icon).is_some());
            if !interned {
                return Err(MissingAsset::new("icon", "sprite", icon));
            }
        }
        if let Some(clips) = self.clip() {
            check_clips(world, "clip", clips)?;
        }
        Ok(())
    }
}

/// Panics as `by` when `payload`'s values are out of range: a spawn's
/// speed or offset not finite or its speed below 0, an impulse not finite,
/// a hitbox window not finite and above 0.
#[track_caller]
pub(crate) fn assert_payload(payload: &Payload, by: &str) {
    match payload {
        Payload::Spawn { speed, offset, .. } => assert!(
            speed.is_finite() && *speed >= 0.0 && offset.is_finite(),
            "{by}: a spawn's speed must be finite and >= 0 and its offset finite (got {speed}, {offset})"
        ),
        Payload::Impulse(speed) => assert!(
            speed.is_finite(),
            "{by}: an impulse must be finite (got {speed})"
        ),
        Payload::Hitbox(seconds) => assert!(
            seconds.is_finite() && *seconds > 0.0,
            "{by}: a hitbox window must be finite and > 0 (got {seconds})"
        ),
        // A spawn with options, a volley, a cone, a conduction and a
        // place were checked by their builders.
        Payload::SpawnWith(_)
        | Payload::Volley(_)
        | Payload::Cone(_)
        | Payload::Conduct(_)
        | Payload::Place(_)
        | Payload::Effect(_) => {}
    }
}

/// A filter's lists as its data form writes them: `all`, `any` and
/// `none`, each sorted.
pub(crate) fn filter_lists(filter: &TagFilter) -> [Vec<String>; 3] {
    let data = serde_json::to_value(filter).unwrap_or_default();
    ["all", "any", "none"].map(|list| {
        data.get(list)
            .and_then(|values| values.as_array())
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// A filter's names with the field that holds each (`all.0`), for a load's
/// check.
fn filter_names(filter: &TagFilter) -> Vec<(String, String)> {
    let [all, any, none] = filter_lists(filter);
    [("all", all), ("any", any), ("none", none)]
        .into_iter()
        .flat_map(|(list, names)| {
            names
                .into_iter()
                .enumerate()
                .map(move |(i, name)| (format!("{list}.{i}"), name))
        })
        .collect()
}

/// An ability as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AbilityDef {
    #[serde(default)]
    trigger: TriggerDef,
    #[serde(default)]
    cost: Option<CostDef>,
    #[serde(default, deserialize_with = "non_negative")]
    cooldown: f32,
    #[serde(default)]
    charges: Option<ChargesDef>,
    #[serde(default)]
    target: TargetDef,
    #[serde(default, skip_serializing_if = "DirectionDef::is_aim")]
    direction: DirectionDef,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    payload: Vec<PayloadDef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    skill: Option<Skill>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    weapon: Option<WeaponDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    clip: Option<Clips>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    blocked_by: Vec<String>,
}

/// `{}`: a form that takes no value.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

/// A trigger as data writes it: exactly one field.
#[derive(Serialize, Deserialize)]
#[serde(
    rename_all = "snake_case",
    deny_unknown_fields,
    try_from = "TriggerForm"
)]
enum TriggerDef {
    Manual(Empty),
    Action(String),
    Interval(f32),
    Held(String),
    HeldMoving(String),
}

/// A trigger's form, before its value is checked.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum TriggerForm {
    Manual(Empty),
    Action(String),
    Interval(#[serde(deserialize_with = "positive")] f32),
    Held(String),
    HeldMoving(String),
}

impl TryFrom<TriggerForm> for TriggerDef {
    type Error = String;

    fn try_from(form: TriggerForm) -> Result<Self, Self::Error> {
        Ok(match form {
            TriggerForm::Manual(empty) => TriggerDef::Manual(empty),
            TriggerForm::Action(slot) => {
                if !valid_stat(&slot) {
                    return Err(format!(
                        "action: `{slot}` is not a slot name (`[a-z][a-z0-9_]*`)"
                    ));
                }
                TriggerDef::Action(slot)
            }
            TriggerForm::Interval(seconds) => TriggerDef::Interval(seconds),
            TriggerForm::Held(slot) => {
                if !valid_stat(&slot) {
                    return Err(format!(
                        "held: `{slot}` is not a slot name (`[a-z][a-z0-9_]*`)"
                    ));
                }
                TriggerDef::Held(slot)
            }
            TriggerForm::HeldMoving(slot) => {
                if !valid_stat(&slot) {
                    return Err(format!(
                        "held_moving: `{slot}` is not a slot name (`[a-z][a-z0-9_]*`)"
                    ));
                }
                TriggerDef::HeldMoving(slot)
            }
        })
    }
}

impl Default for TriggerDef {
    fn default() -> Self {
        TriggerDef::Manual(Empty {})
    }
}

/// A direction as data writes it, `aim` left out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum DirectionDef {
    #[default]
    Aim,
    Movement,
    Away,
}

impl DirectionDef {
    #[allow(clippy::trivially_copy_pass_by_ref)]
    fn is_aim(&self) -> bool {
        *self == DirectionDef::Aim
    }
}

/// A cost as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "CostFields")]
struct CostDef {
    stat: String,
    amount: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scale: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CostFields {
    stat: String,
    #[serde(deserialize_with = "non_negative")]
    amount: f32,
    #[serde(default)]
    scale: Option<String>,
}

impl TryFrom<CostFields> for CostDef {
    type Error = String;

    fn try_from(fields: CostFields) -> Result<Self, Self::Error> {
        if !valid_stat(&fields.stat) {
            return Err(format!(
                "stat: `{}` is not a stat name (`[a-z][a-z0-9_]*`)",
                fields.stat
            ));
        }
        if let Some(scale) = &fields.scale
            && !valid_stat(scale)
        {
            return Err(format!(
                "scale: `{scale}` is not a stat name (`[a-z][a-z0-9_]*`)"
            ));
        }
        Ok(Self {
            stat: fields.stat,
            amount: fields.amount,
            scale: fields.scale,
        })
    }
}

/// Charges as data writes them.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChargesDef {
    #[serde(deserialize_with = "at_least_one")]
    max: u32,
    #[serde(deserialize_with = "positive")]
    refill: f32,
    #[serde(default)]
    all: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reload: Option<String>,
}

/// A whole number of at least 1, for `deserialize_with`.
fn at_least_one<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    use serde::de::Error as _;
    let value = u32::deserialize(deserializer)?;
    if value >= 1 {
        Ok(value)
    } else {
        Err(D::Error::custom(format!(
            "must be at least 1 (got {value})"
        )))
    }
}

/// A `nearest` or `random` target's filter and range as data writes them,
/// as the motion targets' `nearest` shape.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "NearestFields")]
struct NearestDef {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    all: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    any: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    none: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    range: Option<f32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NearestFields {
    #[serde(default)]
    all: Vec<String>,
    #[serde(default)]
    any: Vec<String>,
    #[serde(default)]
    none: Vec<String>,
    #[serde(default)]
    range: Option<f32>,
}

impl TryFrom<NearestFields> for NearestDef {
    type Error = String;

    fn try_from(fields: NearestFields) -> Result<Self, Self::Error> {
        for (list, names) in [
            ("all", &fields.all),
            ("any", &fields.any),
            ("none", &fields.none),
        ] {
            if let Some(name) = names.iter().find(|name| !valid_tag(name)) {
                return Err(format!(
                    "{list}: `{name}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
                ));
            }
        }
        if fields.all.is_empty() && fields.any.is_empty() {
            return Err(
                "names no `all` or `any` tag, so untagged entities would pass it".to_string(),
            );
        }
        if let Some(range) = fields.range
            && !(range.is_finite() && range > 0.0)
        {
            return Err(format!("range: must be finite and > 0 (got {range})"));
        }
        Ok(Self {
            all: fields.all,
            any: fields.any,
            none: fields.none,
            range: fields.range,
        })
    }
}

impl NearestDef {
    fn into_filter(self) -> (TagFilter, Option<f32>) {
        (
            TagFilter::new().all(self.all).any(self.any).none(self.none),
            self.range,
        )
    }

    fn from_filter(filter: &TagFilter, range: Option<f32>) -> Self {
        let [all, any, none] = filter_lists(filter);
        Self {
            all,
            any,
            none,
            range,
        }
    }
}

/// A target as data writes it: exactly one field.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum TargetDef {
    #[serde(rename = "self")]
    Itself(Empty),
    Aim(Empty),
    Nearest(NearestDef),
    Random(NearestDef),
}

impl Default for TargetDef {
    fn default() -> Self {
        TargetDef::Itself(Empty {})
    }
}

/// A payload as data writes it: exactly one field.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum PayloadDef {
    Spawn(SpawnDef),
    Volley(VolleyDef),
    Cone(ConeDef),
    Conduct(ConductDef),
    Place(PlaceDef),
    Effect(DataRef<Effect>),
    Impulse(#[serde(deserialize_with = "crate::foundation::finite")] f32),
    Hitbox(#[serde(deserialize_with = "positive")] f32),
}

/// A spawn payload as data writes it, `centred` and `lob` left out at
/// their defaults so a saved ability in place keeps its bytes.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SpawnDef {
    prefab: String,
    #[serde(default, deserialize_with = "non_negative")]
    speed: f32,
    #[serde(default, deserialize_with = "crate::foundation::finite")]
    offset: f32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    centred: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lob: Option<LobDef>,
}

/// The spawn payload's description round trip: `centred`, left out at
/// `false`, written as its described default.
fn spawn_round_trip(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let mut out = round_trip::<SpawnDef>(value)?;
    if let Some(object) = out.as_object_mut() {
        object
            .entry("centred")
            .or_insert(serde_json::Value::Bool(false));
    }
    Ok(out)
}

/// A place payload as data writes it, `range` left out when any distance.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlaceDef {
    prefab: String,
    #[serde(
        default,
        deserialize_with = "crate::foundation::optional_positive",
        skip_serializing_if = "Option::is_none"
    )]
    range: Option<f32>,
}

/// A lob as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "LobFields")]
struct LobDef {
    speed: f32,
    time: [f32; 2],
}

/// A lob's fields, before its time is checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LobFields {
    #[serde(deserialize_with = "positive")]
    speed: f32,
    time: [f32; 2],
}

impl TryFrom<LobFields> for LobDef {
    type Error = String;

    fn try_from(fields: LobFields) -> Result<Self, Self::Error> {
        let [min, max] = fields.time;
        if !(min.is_finite() && max.is_finite() && 0.0 < min && min <= max) {
            return Err(format!(
                "time: [min, max] finite with 0 < min <= max (got [{min}, {max}])"
            ));
        }
        Ok(Self {
            speed: fields.speed,
            time: fields.time,
        })
    }
}

/// A payload as the data writes it, as an [`Ability`] holds it.
pub(crate) fn payload_of(def: PayloadDef) -> Payload {
    match def {
        PayloadDef::Spawn(spawn) if spawn.centred || spawn.lob.is_some() => {
            Payload::SpawnWith(Box::new(SpawnWith {
                prefab: spawn.prefab,
                speed: spawn.speed,
                offset: spawn.offset,
                centred: spawn.centred,
                lob: spawn.lob.map(|lob| Lob {
                    speed: lob.speed,
                    time: lob.time,
                }),
            }))
        }
        PayloadDef::Spawn(spawn) => Payload::Spawn {
            prefab: spawn.prefab,
            speed: spawn.speed,
            offset: spawn.offset,
        },
        PayloadDef::Volley(volley) => Payload::Volley(Box::new(Volley::from(volley))),
        PayloadDef::Cone(cone) => Payload::Cone(Box::new(Cone::from(cone))),
        PayloadDef::Conduct(conduct) => Payload::Conduct(Box::new(Conduct::from(conduct))),
        PayloadDef::Place(place) => Payload::Place(Box::new(Place {
            prefab: place.prefab,
            range: place.range,
        })),
        PayloadDef::Effect(effect) => Payload::Effect(effect),
        PayloadDef::Impulse(speed) => Payload::Impulse(speed),
        PayloadDef::Hitbox(seconds) => Payload::Hitbox(seconds),
    }
}

/// A payload as an [`Ability`] holds it, as the data writes it.
pub(crate) fn payload_def(payload: Payload) -> PayloadDef {
    match payload {
        Payload::Spawn {
            prefab,
            speed,
            offset,
        } => PayloadDef::Spawn(SpawnDef {
            prefab,
            speed,
            offset,
            centred: false,
            lob: None,
        }),
        Payload::Volley(volley) => PayloadDef::Volley(VolleyDef::from(*volley)),
        Payload::Cone(cone) => PayloadDef::Cone(ConeDef::from(*cone)),
        Payload::Conduct(conduct) => PayloadDef::Conduct(ConductDef::from(*conduct)),
        Payload::Place(place) => PayloadDef::Place(PlaceDef {
            prefab: place.prefab,
            range: place.range,
        }),
        Payload::SpawnWith(spawn) => PayloadDef::Spawn(SpawnDef {
            prefab: spawn.prefab,
            speed: spawn.speed,
            offset: spawn.offset,
            centred: spawn.centred,
            lob: spawn.lob.map(|lob| LobDef {
                speed: lob.speed,
                time: lob.time,
            }),
        }),
        Payload::Effect(effect) => PayloadDef::Effect(effect),
        Payload::Impulse(speed) => PayloadDef::Impulse(speed),
        Payload::Hitbox(seconds) => PayloadDef::Hitbox(seconds),
    }
}

/// The load's checks on a weapon beside its ability: a charge or a
/// spin-up needs a `held` trigger and not both, a bloom a `volley`, and a
/// level's payloads pass the payload list's own.
fn check_weapon(weapon: &Weapon, def: &AbilityDef) -> Result<(), String> {
    let held = matches!(def.trigger, TriggerDef::Held(_));
    if weapon.charged() && !held {
        return Err("weapon.charge: a charge waits for a `held` trigger's release".to_string());
    }
    if weapon.spin_up() > 0.0 && !held {
        return Err("weapon.spin_up: a spin-up holds a `held` trigger's first use".to_string());
    }
    if weapon.charged() && weapon.spin_up() > 0.0 {
        return Err("weapon: a charge and a spin-up both wait on the hold; take one".to_string());
    }
    let volley = |payload: &Payload| matches!(payload, Payload::Volley(_));
    if weapon.bloom().is_some()
        && !def
            .payload
            .iter()
            .any(|payload| matches!(payload, PayloadDef::Volley(_)))
        && !weapon
            .level_payloads()
            .any(|(_, payloads)| payloads.iter().any(volley))
    {
        return Err(
            "weapon.bloom: a bloom widens a `volley`'s spread, and the ability has none"
                .to_string(),
        );
    }
    for (j, payloads) in weapon.level_payloads() {
        if let Some(i) = payloads
            .iter()
            .position(|payload| matches!(payload, Payload::Conduct(_)))
            && matches!(def.target, TargetDef::Itself(_) | TargetDef::Aim(_))
        {
            return Err(format!(
                "weapon.charge.{j}.payload.{i}.conduct: a conduction's first strike needs a `nearest` or `random` target"
            ));
        }
        if let Some(i) = payloads.iter().position(|payload| {
            matches!(payload, Payload::SpawnWith(spawn) if spawn.lob.is_some() && spawn.speed > 0.0)
        }) {
            return Err(format!(
                "weapon.charge.{j}.payload.{i}.spawn: a `lob` takes the `speed`'s place, so a speed above 0 beside it is refused"
            ));
        }
    }
    Ok(())
}

impl TryFrom<AbilityDef> for Ability {
    type Error = String;

    fn try_from(mut def: AbilityDef) -> Result<Self, Self::Error> {
        let weapon = def.weapon.take().map(Weapon::from);
        let charged = weapon.as_ref().is_some_and(Weapon::charged);
        if def.payload.is_empty() && !charged {
            return Err("payload: at least one".to_string());
        }
        if charged && !def.payload.is_empty() {
            return Err(
                "payload: a charge's levels hold its payloads, so the ability's own stays empty"
                    .to_string(),
            );
        }
        if let Some(weapon) = &weapon {
            check_weapon(weapon, &def)?;
        }
        if def
            .charges
            .as_ref()
            .is_some_and(|charges| charges.reload.is_some() && !charges.all)
        {
            return Err(
                "charges.reload: a reload refills a magazine, charges with `all`".to_string(),
            );
        }
        for (field, names) in [("tags", &def.tags), ("blocked_by", &def.blocked_by)] {
            if let Some(name) = names.iter().find(|name| !valid_tag(name)) {
                return Err(format!(
                    "{field}: `{name}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
                ));
            }
        }
        if let Some(i) = def
            .payload
            .iter()
            .position(|payload| matches!(payload, PayloadDef::Conduct(_)))
            && matches!(def.target, TargetDef::Itself(_) | TargetDef::Aim(_))
        {
            return Err(format!(
                "payload.{i}.conduct: a conduction's first strike needs a `nearest` or `random` target"
            ));
        }
        if let Some(i) = def.payload.iter().position(|payload| {
            matches!(payload, PayloadDef::Spawn(spawn) if spawn.lob.is_some() && spawn.speed > 0.0)
        }) {
            return Err(format!(
                "payload.{i}.spawn: a `lob` takes the `speed`'s place, so a speed above 0 beside it is refused"
            ));
        }
        if def.direction == DirectionDef::Away && matches!(def.target, TargetDef::Itself(_)) {
            return Err(
                "direction: `away` turns from the target's point, which a `self` target has not"
                    .to_string(),
            );
        }
        let mut tags = def.tags;
        tags.sort();
        tags.dedup();
        let mut shared = AbilityShared {
            icon: def.icon,
            clip: def.clip,
            blocked_by: def.blocked_by,
        };
        shared.blocked_by.sort();
        shared.blocked_by.dedup();
        Ok(Self {
            tags,
            shared: (shared != AbilityShared::default()).then(|| Arc::new(shared)),
            skill: def.skill.map(Box::new),
            trigger: match def.trigger {
                TriggerDef::Manual(_) => Trigger::Manual,
                TriggerDef::Action(slot) => Trigger::Action(slot),
                TriggerDef::Interval(seconds) => Trigger::Interval(seconds),
                TriggerDef::Held(slot) => Trigger::Held(slot),
                TriggerDef::HeldMoving(slot) => Trigger::HeldMoving(slot),
            },
            direction: match def.direction {
                DirectionDef::Aim => Direction::Aim,
                DirectionDef::Movement => Direction::Movement,
                DirectionDef::Away => Direction::Away,
            },
            cost_scale: def.cost.as_ref().and_then(|cost| cost.scale.clone()),
            cost: def.cost.map(|cost| (cost.stat, cost.amount)),
            cooldown: def.cooldown,
            charges: def.charges.map(|c| Charges {
                max: c.max,
                refill: c.refill,
                all: c.all,
                reload: c.reload,
            }),
            weapon: weapon.map(Box::new),
            target: match def.target {
                TargetDef::Itself(_) => AbilityTarget::Itself,
                TargetDef::Aim(_) => AbilityTarget::Aim,
                TargetDef::Nearest(nearest) => {
                    let (filter, range) = nearest.into_filter();
                    AbilityTarget::Nearest { filter, range }
                }
                TargetDef::Random(nearest) => {
                    let (filter, range) = nearest.into_filter();
                    AbilityTarget::Random { filter, range }
                }
            },
            payload: def.payload.into_iter().map(payload_of).collect(),
        })
    }
}

impl From<Ability> for AbilityDef {
    fn from(ability: Ability) -> Self {
        let shared = ability.shared.map_or_else(Default::default, |shared| {
            Arc::try_unwrap(shared).unwrap_or_else(|shared| (*shared).clone())
        });
        Self {
            trigger: match ability.trigger {
                Trigger::Manual => TriggerDef::Manual(Empty {}),
                Trigger::Action(slot) => TriggerDef::Action(slot),
                Trigger::Interval(seconds) => TriggerDef::Interval(seconds),
                Trigger::Held(slot) => TriggerDef::Held(slot),
                Trigger::HeldMoving(slot) => TriggerDef::HeldMoving(slot),
            },
            direction: match ability.direction {
                Direction::Aim => DirectionDef::Aim,
                Direction::Movement => DirectionDef::Movement,
                Direction::Away => DirectionDef::Away,
            },
            cost: ability.cost.map(|(stat, amount)| CostDef {
                stat,
                amount,
                scale: ability.cost_scale,
            }),
            cooldown: ability.cooldown,
            charges: ability.charges.map(|c| ChargesDef {
                max: c.max,
                refill: c.refill,
                all: c.all,
                reload: c.reload,
            }),
            target: match &ability.target {
                AbilityTarget::Itself => TargetDef::Itself(Empty {}),
                AbilityTarget::Aim => TargetDef::Aim(Empty {}),
                AbilityTarget::Nearest { filter, range } => {
                    TargetDef::Nearest(NearestDef::from_filter(filter, *range))
                }
                AbilityTarget::Random { filter, range } => {
                    TargetDef::Random(NearestDef::from_filter(filter, *range))
                }
            },
            payload: ability.payload.into_iter().map(payload_def).collect(),
            tags: ability.tags,
            skill: ability.skill.map(|skill| *skill),
            weapon: ability.weapon.map(|weapon| WeaponDef::from(*weapon)),
            icon: shared.icon,
            clip: shared.clip,
            blocked_by: shared.blocked_by,
        }
    }
}

/// One ability an entity owns, with its state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "EntryFields", into = "EntryFields")]
struct Entry {
    name: String,
    ability: DataRef<Ability>,
    cooldown_left: f32,
    /// `None` for an ability without charges.
    charges: Option<u32>,
    /// Game seconds to the next charge, while one is missing.
    refill_left: f32,
    /// Game seconds to the next use of an interval trigger.
    interval_left: f32,
    /// Whether a held trigger's slot was down at its last tick; unsaved, so
    /// a load sees a held slot's hold begin again.
    held: bool,
}

/// An entry as a save writes it, before its values are checked.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryFields {
    name: String,
    ability: DataRef<Ability>,
    #[serde(default)]
    cooldown_left: f32,
    #[serde(default)]
    charges: Option<u32>,
    #[serde(default)]
    refill_left: f32,
    #[serde(default)]
    interval_left: f32,
}

impl TryFrom<EntryFields> for Entry {
    type Error = String;

    fn try_from(fields: EntryFields) -> Result<Self, Self::Error> {
        if !valid_name(&fields.name) {
            return Err(format!(
                "name: `{}` is not an entry ID or `#<index>`",
                fields.name
            ));
        }
        for (field, value) in [
            ("cooldown_left", fields.cooldown_left),
            ("refill_left", fields.refill_left),
            ("interval_left", fields.interval_left),
        ] {
            if !(value.is_finite() && value >= 0.0) {
                return Err(format!("{field}: must be finite and >= 0 (got {value})"));
            }
        }
        Ok(Self {
            name: fields.name,
            ability: fields.ability,
            cooldown_left: fields.cooldown_left,
            charges: fields.charges,
            refill_left: fields.refill_left,
            interval_left: fields.interval_left,
            held: false,
        })
    }
}

impl From<Entry> for EntryFields {
    fn from(entry: Entry) -> Self {
        Self {
            name: entry.name,
            ability: entry.ability,
            cooldown_left: entry.cooldown_left,
            charges: entry.charges,
            refill_left: entry.refill_left,
            interval_left: entry.interval_left,
        }
    }
}

/// Whether `name` is an ability's name: an entry ID, or `#<index>`.
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && (name
            .strip_prefix('#')
            .is_some_and(|index| !index.is_empty() && index.bytes().all(|b| b.is_ascii_digit()))
            || !name.starts_with('#'))
}

/// The abilities an entity owns, by name: an entry's ID, or `#<index>` in
/// the list for an ability written in place. Names are unique in one
/// component: [`with`](Self::with) of an owned name replaces that entry,
/// and a scene list naming an ID twice fails the load. Each holds its
/// cooldown, its charges and its interval, which [`ABILITY_TICK`] counts;
/// it is data, saved with that state.
///
/// Scene name `abilities`: `["wand", { "trigger": { "action": "dash" }, "payload": [{ "impulse": 600 }] }]`.
///
/// # Examples
///
/// ```
/// use tungsten_core::DataRef;
/// use tungsten_kit::{Abilities, Ability, Payload};
///
/// let dash = Ability::new().with_cooldown(0.8).with_charges(2, 1.0, false).with_payload(Payload::Impulse(600.0));
/// let abilities = Abilities::new().with(DataRef::by_id("wand")).with(DataRef::inline(dash));
/// assert_eq!(abilities.names().collect::<Vec<_>>(), ["wand", "#1"]);
/// assert!(abilities.ready("wand") && abilities.ready("#1"));
/// assert_eq!(abilities.charges("#1"), None, "full, counted at the first tick");
/// assert_eq!(abilities.cooldown_left("#1"), Some(0.0));
/// assert_eq!(abilities.cooldown_left("sword"), None, "not owned");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "AbilitiesSave", into = "AbilitiesSave")]
pub struct Abilities {
    /// In list order.
    entries: Vec<Entry>,
    /// The skills' levels and lines, when there are any.
    skills: Option<Box<SkillState>>,
}

/// The entries' levels, the lines placed on skills, the supports linked
/// to them and their weapon state.
#[derive(Debug, Clone, Default, PartialEq)]
struct SkillState {
    /// An entry's level, by name, where it is not 1.
    levels: Vec<(String, u32)>,
    /// Skill-local lines: the entry they reach, their source, the line.
    lines: Vec<(String, String, SkillLine)>,
    /// Lines that reach every skill the holder uses, by source.
    holder: Vec<(String, SkillLine)>,
    /// Each entry's weapon state, by name: its spin's count, its bloom, its
    /// hold and a burst in flight; unsaved, so a load starts each over.
    weapons: Vec<(String, WeaponState)>,
    /// Supports linked to an entry, in link order: the entry, the
    /// `supports` ID (redo 8.7). Boxed, allocated only by a holder with
    /// links.
    #[allow(
        clippy::box_collection,
        reason = "one word in every holder's side box, a link list only in a linking holder's (redo 8.7, Q1)"
    )]
    links: Option<Box<Vec<(String, String)>>>,
}

impl SkillState {
    fn is_empty(&self) -> bool {
        self.levels.is_empty()
            && self.lines.is_empty()
            && self.holder.is_empty()
            && self.weapons.is_empty()
            && self.links.is_none()
    }
}

/// An ability's look, read for a bar.
impl<'a> Abilities {
    /// The icon of ability `name`, a manifest sprite ID for a bar to show:
    /// read through its entry and `data` at each call, nothing cached, so an
    /// entry's ID reads before its first tick and a reload shows on the
    /// next read. `None` when `name` is not owned, its entry is missing or
    /// it has no icon.
    #[must_use]
    pub fn icon(&'a self, data: &'a DataRegistry, name: &str) -> Option<&'a str> {
        self.find(name)?.ability.resolve(data)?.icon()
    }

    /// The clip a use of ability `name` plays on its user, read as
    /// [`icon`](Self::icon) is.
    #[must_use]
    pub fn clip(&'a self, data: &'a DataRegistry, name: &str) -> Option<&'a Clips> {
        self.find(name)?.ability.resolve(data)?.clip()
    }
}

/// The component as a save writes it.
#[derive(Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct AbilitiesSave {
    entries: Vec<Entry>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    levels: Vec<(String, u32)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    skill_lines: Vec<(String, String, SkillLine)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    lines: Vec<(String, SkillLine)>,
    /// Supports linked to an entry, relinked by ID at a load.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    links: Vec<(String, String)>,
}

impl TryFrom<AbilitiesSave> for Abilities {
    type Error = String;

    fn try_from(save: AbilitiesSave) -> Result<Self, Self::Error> {
        for (i, entry) in save.entries.iter().enumerate() {
            if save.entries[..i]
                .iter()
                .any(|other| other.name == entry.name)
            {
                return Err(format!("entries.{i}: `{}` is named twice", entry.name));
            }
        }
        if let Some((name, level)) = save
            .levels
            .iter()
            .find(|(_, level)| !(1..=40).contains(level))
        {
            return Err(format!("levels: {name}: {level} is not in 1..=40"));
        }
        let skills = SkillState {
            levels: save.levels,
            lines: save.skill_lines,
            holder: save.lines,
            weapons: Vec::new(),
            links: (!save.links.is_empty()).then(|| Box::new(save.links)),
        };
        Ok(Self {
            entries: save.entries,
            skills: (!skills.is_empty()).then(|| Box::new(skills)),
        })
    }
}

impl From<Abilities> for AbilitiesSave {
    fn from(abilities: Abilities) -> Self {
        let skills = abilities.skills.map(|skills| *skills).unwrap_or_default();
        Self {
            entries: abilities.entries,
            levels: skills.levels,
            skill_lines: skills.lines,
            lines: skills.holder,
            links: skills.links.map(|links| *links).unwrap_or_default(),
        }
    }
}

impl Abilities {
    /// No abilities.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The abilities, with `ability` [`add`](Self::add)ed.
    #[must_use]
    pub fn with(mut self, ability: DataRef<Ability>) -> Self {
        self.add(ability);
        self
    }

    /// Adds `ability` under its entry's ID, or `#<index>` for one written
    /// in place, ready to use with every charge; an owned name's entry is
    /// replaced, its weapon state starting over.
    pub fn add(&mut self, ability: DataRef<Ability>) {
        let name = ability
            .id()
            .map_or_else(|| format!("#{}", self.entries.len()), str::to_owned);
        let entry = Entry {
            name,
            ability,
            cooldown_left: 0.0,
            charges: None,
            refill_left: 0.0,
            interval_left: 0.0,
            held: false,
        };
        if let Some(skills) = self.skills.as_mut() {
            skills.weapons.retain(|(name, _)| *name != entry.name);
            if skills.is_empty() {
                self.skills = None;
            }
        }
        match self.entries.iter().position(|e| e.name == entry.name) {
            Some(at) => self.entries[at] = entry,
            None => self.entries.push(entry),
        }
    }

    /// The names, in list order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|entry| entry.name.as_str())
    }

    /// Whether `name` is owned, its cooldown has passed, a charge is left,
    /// no burst of its weapon is in flight and no timed use holds the owner
    /// ([`busy`](Self::busy)). A timed entry also waits for another
    /// entry's burst, and an ability may be blocked by a tag its owner
    /// carries ([`Ability::with_blocked_by`]): this read, with neither the
    /// definitions nor the World, sees neither.
    #[must_use]
    pub fn ready(&self, name: &str) -> bool {
        self.find(name).is_some_and(|entry| {
            entry.cooldown_left <= 0.0 && entry.charges.is_none_or(|charges| charges > 0)
        }) && self
            .weapon_state(name)
            .is_none_or(|state| state.burst.is_none())
            && !self.busy()
    }

    /// Whether a timed use holds its owner: a skill's `use_time`, through
    /// its wind-up, its payloads and its recovery (redo 8.7). Meanwhile
    /// every entry refuses [`Used::NotReady`], and a game's controller may
    /// root the owner; cooldowns and refills run on.
    #[must_use]
    pub fn busy(&self) -> bool {
        self.skills.as_ref().is_some_and(|skills| {
            skills
                .weapons
                .iter()
                .any(|(_, state)| state.burst.as_ref().is_some_and(|pending| pending.holds))
        })
    }

    /// Whether an entry other than `name` has a burst in flight, which a
    /// timed use waits for.
    fn bursting_besides(&self, name: &str) -> bool {
        self.skills.as_ref().is_some_and(|skills| {
            skills
                .weapons
                .iter()
                .any(|(entry, state)| entry != name && state.burst.is_some())
        })
    }

    /// Seconds of cooldown left on `name`; `None` when not owned.
    #[must_use]
    pub fn cooldown_left(&self, name: &str) -> Option<f32> {
        self.find(name).map(|entry| entry.cooldown_left)
    }

    /// The charges left on `name`; `None` when not owned, without
    /// charges, or full and not yet counted: an entry reads its definition's
    /// charges at its first tick or use, and after a
    /// [`refill`](Self::refill).
    #[must_use]
    pub fn charges(&self, name: &str) -> Option<u32> {
        self.find(name).and_then(|entry| entry.charges)
    }

    /// Game seconds until `name`'s next charge comes back, while a refill
    /// runs: a HUD's reload sweep reads it against the refill time. `None`
    /// when not owned, without charges, with every charge, or for an `all`
    /// magazine with charges left, whose refill waits for its last.
    #[must_use]
    pub fn refill_left(&self, name: &str) -> Option<f32> {
        self.find(name)
            .filter(|entry| entry.charges.is_some() && entry.refill_left > 0.0)
            .map(|entry| entry.refill_left)
    }

    /// Makes `name` ready now: every charge back and its cooldown cleared;
    /// whether it is owned.
    pub fn refill(&mut self, name: &str) -> bool {
        let Some(entry) = self.find_mut(name) else {
            return false;
        };
        entry.cooldown_left = 0.0;
        entry.refill_left = 0.0;
        entry.charges = None;
        true
    }

    /// The abilities, `name`'s level set to `level`.
    ///
    /// # Panics
    ///
    /// When `level` is outside `1..=40`.
    #[must_use]
    #[track_caller]
    pub fn with_level(mut self, name: &str, level: u32) -> Self {
        self.set_level(name, level);
        self
    }

    /// Sets `name`'s level, from 1 to 40, which its skill reads.
    ///
    /// # Panics
    ///
    /// When `level` is outside `1..=40`.
    #[track_caller]
    pub fn set_level(&mut self, name: &str, level: u32) {
        assert!(
            (1..=40).contains(&level),
            "Abilities::set_level: {level} is not in 1..=40"
        );
        let skills = self.skills.get_or_insert_with(Box::default);
        skills.levels.retain(|(entry, _)| entry != name);
        if level != 1 {
            skills.levels.push((name.to_owned(), level));
        }
        self.drop_empty_skills();
    }

    /// `name`'s level, 1 unless set; `None` when not owned.
    #[must_use]
    pub fn level(&self, name: &str) -> Option<u32> {
        self.find(name)?;
        Some(
            self.skills
                .iter()
                .flat_map(|skills| &skills.levels)
                .find(|(entry, _)| entry == name)
                .map_or(1, |&(_, level)| level),
        )
    }

    /// Places `lines` on the skill `entry` alone, from `source` (a
    /// support's `support:<id>`), after its earlier ones.
    ///
    /// # Panics
    ///
    /// When a line waits for the hit on what a use spends; see
    /// [`SkillLine`].
    #[track_caller]
    pub fn add_skill_lines(
        &mut self,
        entry: &str,
        source: &str,
        lines: impl IntoIterator<Item = SkillLine>,
    ) {
        let skills = self.skills.get_or_insert_with(Box::default);
        for line in lines {
            skills
                .lines
                .push((entry.to_owned(), source.to_owned(), line));
        }
        self.drop_empty_skills();
    }

    /// Takes back every line `source` placed on the skill `entry`; how
    /// many.
    pub fn remove_skill_lines(&mut self, entry: &str, source: &str) -> usize {
        let Some(skills) = &mut self.skills else {
            return 0;
        };
        let before = skills.lines.len();
        skills
            .lines
            .retain(|(name, from, _)| !(name == entry && from == source));
        let removed = before - skills.lines.len();
        self.drop_empty_skills();
        removed
    }

    /// Places `lines` on every skill the holder uses, from `source` (an
    /// item's `item:<uid>`): the `added` and `pen` lines that are no stat's.
    #[track_caller]
    pub fn add_lines(&mut self, source: &str, lines: impl IntoIterator<Item = SkillLine>) {
        let skills = self.skills.get_or_insert_with(Box::default);
        for line in lines {
            skills.holder.push((source.to_owned(), line));
        }
        self.drop_empty_skills();
    }

    /// How many holder-wide lines stand before the first `source` placed,
    /// for [`put_lines_back`](Self::put_lines_back); none when it placed
    /// none.
    pub(crate) fn lines_before(&self, source: &str) -> Option<usize> {
        let skills = self.skills.as_deref()?;
        skills.holder.iter().position(|(from, _)| from == source)
    }

    /// Puts the holder-wide lines `source` has just placed again after the
    /// first `before`, where its earlier ones stood (Sexton's step 8).
    pub(crate) fn put_lines_back(&mut self, source: &str, before: usize) {
        if let Some(skills) = &mut self.skills {
            tail_back(&mut skills.holder, before, |(from, _)| from == source);
        }
    }

    /// Takes back every holder-wide line `source` placed; how many.
    pub fn remove_lines(&mut self, source: &str) -> usize {
        let Some(skills) = &mut self.skills else {
            return 0;
        };
        let before = skills.holder.len();
        skills.holder.retain(|(from, _)| from != source);
        let removed = before - skills.holder.len();
        self.drop_empty_skills();
        removed
    }

    /// Links the support `id` to the skill `entry`, after its earlier
    /// links (redo 8.7). Nothing is checked: a use reads an ID the
    /// `supports` kind lacks as inert, `unknown`, and one linked twice as
    /// two links.
    pub fn link(&mut self, entry: &str, id: &str) {
        self.skills
            .get_or_insert_with(Box::default)
            .links
            .get_or_insert_with(Box::default)
            .push((entry.to_owned(), id.to_owned()));
    }

    /// Takes the support `id`'s first link off the skill `entry`, the
    /// rest keeping their order; whether it was linked.
    pub fn unlink(&mut self, entry: &str, id: &str) -> bool {
        let Some(skills) = &mut self.skills else {
            return false;
        };
        let Some(links) = &mut skills.links else {
            return false;
        };
        let Some(at) = links
            .iter()
            .position(|(name, linked)| name == entry && linked == id)
        else {
            return false;
        };
        links.remove(at);
        if links.is_empty() {
            skills.links = None;
        }
        self.drop_empty_skills();
        true
    }

    /// The supports linked to the skill `entry`, in link order.
    pub fn links<'s>(&'s self, entry: &'s str) -> impl Iterator<Item = &'s str> {
        self.skills
            .iter()
            .filter_map(|skills| skills.links.as_deref())
            .flatten()
            .filter(move |(name, _)| name == entry)
            .map(|(_, id)| id.as_str())
    }

    /// The lines placed on the skill `entry`, with their sources.
    pub(crate) fn skill_lines<'s>(
        &'s self,
        entry: &'s str,
    ) -> impl Iterator<Item = (&'s str, &'s SkillLine)> {
        self.skills
            .iter()
            .flat_map(|skills| &skills.lines)
            .filter(move |(name, _, _)| name == entry)
            .map(|(_, source, line)| (source.as_str(), line))
    }

    /// The holder-wide lines, with their sources.
    pub(crate) fn holder_lines(&self) -> impl Iterator<Item = (&str, &SkillLine)> {
        self.skills
            .iter()
            .flat_map(|skills| &skills.holder)
            .map(|(source, line)| (source.as_str(), line))
    }

    /// The runs of `name`'s payload list so far, while its volley spins.
    #[cfg(test)]
    pub(crate) fn runs(&self, name: &str) -> u32 {
        self.weapon_state(name).map_or(0, |state| state.runs)
    }

    /// `name`'s weapon state, while it keeps one.
    pub(crate) fn weapon_state(&self, name: &str) -> Option<&WeaponState> {
        self.skills
            .as_ref()
            .and_then(|skills| state_of(&skills.weapons, name))
    }

    /// `name`'s weapon state, while it keeps one, to change.
    pub(crate) fn weapon_state_mut(&mut self, name: &str) -> Option<&mut WeaponState> {
        state_mut(&mut self.skills, name)
    }

    /// `name`'s weapon state, kept from now on; `None` when `name` is not
    /// owned.
    pub(crate) fn weapon_state_kept(&mut self, name: &str) -> Option<&mut WeaponState> {
        self.find(name)?;
        Some(state_in(&mut self.skills, name))
    }

    /// `name`'s definition and charges left, for a burst's later run.
    pub(crate) fn entry_of(&self, name: &str) -> Option<(&DataRef<Ability>, Option<u32>)> {
        self.find(name).map(|entry| (&entry.ability, entry.charges))
    }

    /// Seconds `name`'s `held` slot has been down, for a charge bar or a
    /// spin-up; 0 while up, `None` when not owned.
    #[must_use]
    pub fn held_for(&self, name: &str) -> Option<f32> {
        self.find(name)?;
        Some(self.weapon_state(name).map_or(0.0, |state| state.hold))
    }

    /// Reloads `name`'s magazine at its next tick: empties it and starts its
    /// refill, as when its last charge is spent, while its charges come back
    /// together (`all`) with some spent and some left; a full or reloading
    /// magazine ignores it, and a use meanwhile is refused `no_charge`.
    /// Whether it is owned.
    pub fn reload(&mut self, name: &str) -> bool {
        match self.weapon_state_kept(name) {
            Some(state) => {
                state.reload = true;
                true
            }
            None => false,
        }
    }

    fn drop_empty_skills(&mut self) {
        if self.skills.as_ref().is_some_and(|skills| skills.is_empty()) {
            self.skills = None;
        }
    }

    fn find(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.name == name)
    }

    /// The name of the entry at `index` in list order.
    pub(crate) fn name_at(&self, index: usize) -> Option<&str> {
        self.entries.get(index).map(|entry| entry.name.as_str())
    }

    /// `name`'s index in list order.
    fn index_of(&self, name: &str) -> Option<usize> {
        self.entries.iter().position(|entry| entry.name == name)
    }

    fn find_mut(&mut self, name: &str) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|entry| entry.name == name)
    }
}

/// The weapon state kept for entry `name` in `weapons`.
fn state_of<'a>(weapons: &'a [(String, WeaponState)], name: &str) -> Option<&'a WeaponState> {
    weapons
        .iter()
        .find(|(entry, _)| entry == name)
        .map(|(_, state)| state)
}

/// The weapon state kept for entry `name` in `skills`, to change.
fn state_mut<'a>(
    skills: &'a mut Option<Box<SkillState>>,
    name: &str,
) -> Option<&'a mut WeaponState> {
    skills
        .as_mut()?
        .weapons
        .iter_mut()
        .find(|(entry, _)| entry == name)
        .map(|(_, state)| state)
}

/// The weapon state for entry `name` in `skills`, added when missing.
fn state_in<'a>(skills: &'a mut Option<Box<SkillState>>, name: &str) -> &'a mut WeaponState {
    let weapons = &mut skills.get_or_insert_with(Box::default).weapons;
    let at = if let Some(at) = weapons.iter().position(|(entry, _)| entry == name) {
        at
    } else {
        weapons.push((name.to_owned(), WeaponState::default()));
        weapons.len() - 1
    };
    &mut weapons[at].1
}

/// Empties an entry's magazine, its `charges` left, and starts its
/// `refill_left`, as when its last charge is spent, while its charges come
/// back together with some spent and some left.
fn reload_entry(charges: &mut Option<u32>, refill_left: &mut f32, c: &Charges) {
    if c.all
        && let Some(left) = *charges
        && left > 0
        && left < c.max
    {
        *charges = Some(0);
        *refill_left = c.refill;
    }
}

/// `components.abilities` as a scene writes it: the entries, names unique.
#[derive(Serialize, Deserialize)]
#[serde(try_from = "Vec<EntryDef>")]
struct AbilitiesDef(Vec<EntryDef>);

impl TryFrom<Vec<EntryDef>> for AbilitiesDef {
    type Error = String;

    fn try_from(list: Vec<EntryDef>) -> Result<Self, Self::Error> {
        for (i, entry) in list.iter().enumerate() {
            if let Some(id) = entry.ability.id()
                && list[..i].iter().any(|other| other.ability.id() == Some(id))
            {
                return Err(format!("{i}: `{id}` is named twice"));
            }
        }
        Ok(Self(list))
    }
}

impl AbilitiesDef {
    fn check(&self, world: &World) -> Result<(), MissingAsset> {
        for (i, entry) in self.0.iter().enumerate() {
            entry.ability.check(world, &i.to_string())?;
            // A link names a `supports` entry, as an entry names an
            // ability; without the build's set, no kind holds one.
            for (j, id) in entry.supports.iter().enumerate() {
                DataRef::<Support>::by_id(id.clone()).check(world, &format!("{i}.supports.{j}"))?;
            }
        }
        Ok(())
    }
}

/// One entry as a scene writes it: an `abilities` entry's ID or an ability
/// in place, or an ID with its level and the supports it links,
/// `{ "id": "cinder_volley", "level": 10, "supports": ["threefold"] }`.
struct EntryDef {
    ability: DataRef<Ability>,
    level: Option<u32>,
    supports: Vec<String>,
}

/// The links an entry's object form takes, at most.
const MAX_LINKS: usize = 8;

/// The object form of an [`EntryDef`].
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LeveledDef {
    id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    level: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    supports: Vec<String>,
}

impl Serialize for EntryDef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.ability.id() {
            Some(id) if self.level.is_some() || !self.supports.is_empty() => LeveledDef {
                id: id.to_owned(),
                level: self.level,
                supports: self.supports.clone(),
            }
            .serialize(serializer),
            _ => self.ability.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for EntryDef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error as _;
        let value = serde_json::Value::deserialize(deserializer)?;
        if value.get("id").is_some() {
            let leveled: LeveledDef = serde_json::from_value(value).map_err(D::Error::custom)?;
            if let Some(level) = leveled.level
                && !(1..=40).contains(&level)
            {
                return Err(D::Error::custom(format!("level: {level} is not in 1..=40")));
            }
            if leveled.supports.len() > MAX_LINKS {
                return Err(D::Error::custom(format!(
                    "supports: {} links, past {MAX_LINKS}",
                    leveled.supports.len()
                )));
            }
            // A support without a group would apply twice.
            for (j, id) in leveled.supports.iter().enumerate() {
                if leveled.supports[..j].contains(id) {
                    return Err(D::Error::custom(format!(
                        "supports.{j}: `{id}` is linked twice"
                    )));
                }
            }
            return Ok(Self {
                ability: DataRef::by_id(leveled.id),
                level: leveled.level,
                supports: leveled.supports,
            });
        }
        let ability = DataRef::<Ability>::deserialize(value).map_err(D::Error::custom)?;
        Ok(Self {
            ability,
            level: None,
            supports: Vec::new(),
        })
    }
}

/// What [`use_ability`] did. A match outside this crate needs a wildcard
/// arm, since later outcomes are additions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Used {
    /// The cost, a charge and the cooldown were spent and the payloads ran.
    Used,
    /// The cooldown has not passed.
    NotReady,
    /// No charge is left.
    NoCharge,
    /// The cost's stat is missing or its base is below the amount, as
    /// [`Ability::cost_for`] scales it.
    NoCost,
    /// Nothing to aim at, or no direction for a payload that needs one, or
    /// no point (or one past its range) for a lob or a [`Place`].
    NoTarget,
    /// A [`Place`]'s prefab would meet a solid tile or a body that is not
    /// dynamic at its point.
    NoRoom,
    /// A [`Place`]'s prefab is refused at its [`Cap`](crate::Cap).
    Capped,
    /// The entity carries a tag the ability is blocked by
    /// ([`Ability::with_blocked_by`]), asked before everything else.
    Blocked,
    /// The entity does not own an ability of that name, or its entry is
    /// missing.
    NoAbility,
}

/// Uses the ability `name` of `entity` now, as a trigger or the `ability`
/// cue action uses it: refused while the entity carries a tag it is
/// [blocked by](Ability::with_blocked_by), then its target is resolved
/// (`nearest` and `random` over the live, undespawned entities whose tags
/// pass the filter within range, not dead by a [`Health`]; `aim` and a
/// `spawn` with a speed or an `impulse` need a direction, from the entity's
/// [`Aim`], else its [`Intent`]'s aim, or with [`Direction::Movement`] the
/// intent's movement first), and nothing is spent without one. Then the
/// cost, as [`Ability::cost_for`] scales it, comes off the stat's base, a
/// charge and the cooldown are spent, the payloads run in order, [`AbilityUsed`] goes out and the trace records
/// `ability_used`. A payload that cannot run (no `CommandBuffer` for a
/// spawn, no [`Knockback`](crate::Knockback) for an impulse, no [`Hitbox`]
/// for a window, no effects queue) is traced and skipped. A refused use
/// spends nothing and, in a World that registers it, goes out as
/// [`AbilityRefused`].
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRef, EventQueue, Plugin, Schedule, World};
/// use tungsten_kit::{Abilities, AbilitiesPlugin, Ability, AbilityUsed, Payload, Stats, Used, use_ability};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// AbilitiesPlugin.build(&mut schedule, &mut world);
/// let shout = Ability::new().with_cost("mana", 3.0).with_cooldown(1.0).with_payload(Payload::Hitbox(0.2));
/// let bard = world.spawn_with((
///     Abilities::new().with(DataRef::inline(shout)),
///     Stats::new().with("mana", 5.0),
/// ));
/// assert_eq!(use_ability(&mut world, bard, "#0"), Used::Used, "no hitbox to arm, still a use");
/// assert_eq!(world.get::<Stats>(bard).unwrap().base("mana"), Some(2.0));
/// assert_eq!(use_ability(&mut world, bard, "#0"), Used::NotReady);
/// assert_eq!(use_ability(&mut world, bard, "lute"), Used::NoAbility);
/// assert_eq!(world.resource::<EventQueue<AbilityUsed>>().iter().count(), 1);
/// ```
pub fn use_ability(world: &mut World, entity: Entity, name: &str) -> Used {
    let mut scratch = Scratch::default();
    use_with(world, entity, name, &mut scratch)
}

/// An ability used, sent once [`AbilitiesPlugin`] has registered its
/// queue: the cue event `ability_used`, whose other entity is the target.
/// Build one with [`AbilityUsed::new`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AbilityUsed {
    /// The entity that used it.
    pub entity: Entity,
    /// The ability's name in the entity's [`Abilities`].
    pub name: String,
    /// The entity it aimed at: the target of `nearest` and `random`, the
    /// entity itself otherwise.
    pub target: Option<Entity>,
    /// The entity's point at the use.
    pub position: Vec2,
}

impl AbilityUsed {
    /// An event with these fields and no target.
    #[must_use]
    pub fn new(entity: Entity, name: impl Into<String>, position: Vec2) -> Self {
        Self {
            entity,
            name: name.into(),
            target: None,
            position,
        }
    }

    /// The event, aimed at `target`.
    #[must_use]
    pub fn with_target(mut self, target: Entity) -> Self {
        self.target = Some(target);
        self
    }
}

/// A use refused of an ability the entity owns, by whatever asked for it: a
/// trigger, the `ability` cue action or [`use_ability`]. An event a game opts
/// into by registering it, `world.register_event::<AbilityRefused>()`:
/// [`AbilitiesPlugin`] does not, and a World without its queue builds none.
///
/// A `held` trigger asks each step its slot is down, so one it refuses sends
/// an event a step. The cue event `ability_refused` tells the same, whose
/// rule's `min_interval` spaces what is shown.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRef, EventCursor, EventQueue, Plugin, Schedule, World};
/// use tungsten_kit::{
///     Abilities, AbilitiesPlugin, Ability, AbilityRefused, Payload, Stats, use_ability,
/// };
///
/// let mut world = World::new();
/// AbilitiesPlugin.build(&mut Schedule::new(), &mut world);
/// world.register_event::<AbilityRefused>();
/// let shout = Ability::new().with_cost("mana", 3.0).with_payload(Payload::Hitbox(0.2));
/// let bard = world.spawn_with((
///     Abilities::new().with(DataRef::inline(shout)),
///     Stats::new().with("mana", 1.0),
/// ));
/// let mut cursor = EventCursor::<AbilityRefused>::new();
/// use_ability(&mut world, bard, "#0");
/// let queue = world.resource::<EventQueue<AbilityRefused>>();
/// let wanted: Vec<_> = cursor.read(queue).map(|refused| refused.stat.as_deref()).collect();
/// assert_eq!(wanted, [Some("mana")]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AbilityRefused {
    /// The entity that asked for it.
    pub entity: Entity,
    /// The ability's name in the entity's [`Abilities`].
    pub name: String,
    /// Why: any [`Used`] but [`Used::Used`] and [`Used::NoAbility`].
    pub reason: Used,
    /// The stat its cost wanted, for [`Used::NoCost`].
    pub stat: Option<String>,
    /// For [`Used::Blocked`], the first by name of the tags the entity
    /// carries that [block it](Ability::with_blocked_by).
    pub tag: Option<String>,
}

/// An entry turned ready, sent once [`AbilitiesPlugin`] has registered its
/// queue: in the step whose counting makes it ready, its cooldown run out
/// with a charge left or a charge back from none, before that step's uses,
/// whether or not a cue names `ability_ready`. An entry ready from its
/// spawn, or made ready by a refill, sends none.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AbilityReady {
    /// The entity that owns it.
    pub entity: Entity,
    /// The ability's name in the entity's [`Abilities`].
    pub name: String,
}

/// A conduction: a strike of `damage` on the use's target, which jumps on
/// one receiver a step from its last receiver to the nearest live receiver
/// within `reach`, centre to centre, not yet in the chain, ties by save
/// order, its damage times `keep` each jump, at most `jumps` jumps, each
/// jump sending [`Conducted`]. A receiver whose `Resist` factor for the
/// damage's types is 0, or whose tags pass `stop`, takes no strike and ends
/// it, or with `stop_struck` takes its strike, then ends it. Each strike is
/// a blast's hit: a damage request from the user at the receiver's centre,
/// on a receiver with live health alone, in its `context`, its game's
/// preparation run on it (`prepare`), then its crit rolled from the user's
/// stats; a conduction whose preparation no game registered is refused,
/// with one warning. A World runs at most 64 chains, a use past them
/// striking its target alone, traced; the chains save by save ID
/// (`conductions`), and one ends as soon as its user is gone or
/// despawning, or its last receiver is, unless with `past_gone` it jumps on
/// from that receiver's centre at its strike.
/// It is a [`Payload::Conduct`], for a `nearest` or `random` target, which
/// the load checks, and a game's code starts one at a receiver with
/// [`conduct_from`].
///
/// Data form: `{ "damage": 30, "tags": ["damage.lightning"], "reach": 256,
/// "keep": 0.7, "jumps": 6, "receivers": { "all": ["conductive"] },
/// "stop": { "any": ["status.frozen"] }, "context": ["hit.spell"],
/// "prepare": "armour", "stop_struck": true, "past_gone": true }`,
/// `damage`, `reach` and `receivers` needed.
#[derive(Debug, Clone, PartialEq)]
pub struct Conduct {
    damage: f32,
    tags: Vec<String>,
    reach: f32,
    keep: f32,
    jumps: u32,
    receivers: TagFilter,
    stop: TagFilter,
    context: Vec<String>,
    prepare: Option<String>,
    stop_struck: bool,
    past_gone: bool,
}

impl Conduct {
    /// A conduction of `damage`, jumping within `reach` to the entities
    /// whose tags pass `receivers`, keeping 0.7 a jump, six jumps at most.
    ///
    /// # Panics
    ///
    /// Unless `damage` is finite and at least 0, `reach` finite and above
    /// 0, and `receivers` names an `all` or an `any` tag.
    #[must_use]
    #[track_caller]
    pub fn new(damage: f32, reach: f32, receivers: TagFilter) -> Self {
        assert!(
            damage.is_finite() && damage >= 0.0,
            "Conduct::new: damage must be finite and >= 0 (got {damage})"
        );
        assert!(
            reach.is_finite() && reach > 0.0,
            "Conduct::new: reach must be finite and > 0 (got {reach})"
        );
        assert!(
            !receivers.matches(None),
            "Conduct::new: the receivers' filter names no `all` or `any` tag"
        );
        Self {
            damage,
            tags: Vec::new(),
            reach,
            keep: 0.7,
            jumps: 6,
            receivers,
            stop: TagFilter::new(),
            context: Vec::new(),
            prepare: None,
            stop_struck: false,
            past_gone: false,
        }
    }

    /// The conduction, of the damage types `tags`.
    #[must_use]
    pub fn with_tags(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.tags = tags.into_iter().map(Into::into).collect();
        self
    }

    /// The conduction, keeping `share` of its damage each jump.
    ///
    /// # Panics
    ///
    /// Unless `share` is in (0, 1].
    #[must_use]
    #[track_caller]
    pub fn with_keep(mut self, share: f32) -> Self {
        assert!(
            share > 0.0 && share <= 1.0,
            "Conduct::with_keep: share must be in (0, 1] (got {share})"
        );
        self.keep = share;
        self
    }

    /// The conduction, jumping at most `jumps` times.
    #[must_use]
    pub fn with_jumps(mut self, jumps: u32) -> Self {
        self.jumps = jumps;
        self
    }

    /// The conduction, ended at a receiver whose tags pass `stop`.
    #[must_use]
    pub fn with_stop(mut self, stop: TagFilter) -> Self {
        self.stop = stop;
        self
    }

    /// The conduction, its strikes in the context `tags` (`hit.spell`),
    /// which the receivers' scoped resistances and `damage_taken` lines and
    /// the user's `damage_dealt` lines read.
    ///
    /// # Panics
    ///
    /// When a tag is not a tag name.
    #[must_use]
    #[track_caller]
    pub fn with_context(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let tags: Vec<String> = tags.into_iter().map(Into::into).collect();
        if let Some(tag) = tags.iter().find(|tag| !valid_tag(tag)) {
            panic!("Conduct::with_context: `{tag}` is not a tag name");
        }
        self.context = tags;
        self
    }

    /// The conduction, running the game's hit preparation `name`
    /// ([`add_hit_prep`](crate::add_hit_prep)) on each strike before its
    /// crit; started while no preparation holds the name, it is refused with
    /// one warning.
    ///
    /// # Panics
    ///
    /// When `name` is not `[a-z][a-z0-9_]*`.
    #[must_use]
    #[track_caller]
    pub fn with_prepare(mut self, name: impl Into<String>) -> Self {
        let name = name.into();
        assert!(
            crate::foundation::stats::valid_stat(&name),
            "Conduct::with_prepare: `{name}` is not a preparation name"
        );
        self.prepare = Some(name);
        self
    }

    /// The conduction, striking an immune or stopping receiver before it
    /// ends there when `struck`, rather than ending unstruck.
    #[must_use]
    pub fn with_stop_struck(mut self, struck: bool) -> Self {
        self.stop_struck = struck;
        self
    }

    /// The conduction, jumping on past a last receiver gone or despawning
    /// when `past`, from that receiver's centre at its strike, rather than
    /// ending.
    #[must_use]
    pub fn with_past_gone(mut self, past: bool) -> Self {
        self.past_gone = past;
        self
    }

    /// The load's check: its tags, its filters' names and its context
    /// declared, and its preparation registered.
    fn check(&self, world: &World, field: &str) -> Result<(), MissingAsset> {
        for (i, tag) in self.tags.iter().enumerate() {
            check_declared(world, &format!("{field}.tags.{i}"), tag)?;
        }
        for (list, filter) in [("receivers", &self.receivers), ("stop", &self.stop)] {
            for (name_at, name) in filter_names(filter) {
                check_declared(world, &format!("{field}.{list}.{name_at}"), &name)?;
            }
        }
        for (i, tag) in self.context.iter().enumerate() {
            check_declared(world, &format!("{field}.context.{i}"), tag)?;
        }
        if let Some(name) = &self.prepare {
            check_hit_prep(world, &format!("{field}.prepare"), name)?;
        }
        Ok(())
    }

    /// Whether `receiver` ends its chain: its `Resist` factor for the
    /// damage's `types` 0, or its tags passing the stop.
    fn stops(&self, world: &World, receiver: Entity, types: &Tags) -> bool {
        let immune = world
            .get::<Resist>(receiver)
            .is_some_and(|resist| !self.tags.is_empty() && resist.factor(types) == 0.0);
        immune || (self.stop.matches(world.get::<Tags>(receiver)) && !self.stop.matches(None))
    }

    /// Whether it may strike: no preparation, or one a game registered;
    /// else refused, with one warning a name.
    fn prepares(&self, world: &mut World) -> bool {
        match self.prepare.as_deref() {
            Some(name) if hit_prep(world, name).is_none() => {
                refuse_hit_prep(world, "a conduction", name);
                false
            }
            _ => true,
        }
    }

    /// Its damage's types.
    fn types(&self) -> Tags {
        Tags::new(self.tags.iter().map(String::as_str))
    }
}

/// A conduction as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "ConductFields")]
pub(crate) struct ConductDef {
    damage: f32,
    tags: Vec<String>,
    reach: f32,
    keep: f32,
    jumps: u32,
    receivers: TagFilter,
    stop: TagFilter,
    context: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    prepare: Option<String>,
    stop_struck: bool,
    past_gone: bool,
}

fn default_keep() -> f32 {
    0.7
}

fn default_jumps() -> u32 {
    6
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConductFields {
    #[serde(deserialize_with = "non_negative")]
    damage: f32,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(deserialize_with = "positive")]
    reach: f32,
    #[serde(default = "default_keep")]
    keep: f32,
    #[serde(default = "default_jumps")]
    jumps: u32,
    receivers: TagFilter,
    #[serde(default)]
    stop: TagFilter,
    #[serde(default)]
    context: Vec<String>,
    #[serde(default)]
    prepare: Option<String>,
    #[serde(default)]
    stop_struck: bool,
    #[serde(default)]
    past_gone: bool,
}

impl TryFrom<ConductFields> for ConductDef {
    type Error = String;

    fn try_from(fields: ConductFields) -> Result<Self, Self::Error> {
        if !(fields.keep > 0.0 && fields.keep <= 1.0) {
            return Err(format!("keep: must be in (0, 1] (got {})", fields.keep));
        }
        if fields.receivers.matches(None) {
            return Err(
                "receivers: names no `all` or `any` tag, so untagged entities would pass it"
                    .to_string(),
            );
        }
        for (field, list) in [("tags", &fields.tags), ("context", &fields.context)] {
            if let Some(name) = list.iter().find(|name| !valid_tag(name)) {
                return Err(format!(
                    "{field}: `{name}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
                ));
            }
        }
        if let Some(name) = &fields.prepare
            && !crate::foundation::stats::valid_stat(name)
        {
            return Err(format!(
                "prepare: `{name}` is not a preparation name (`[a-z][a-z0-9_]*`)"
            ));
        }
        Ok(Self {
            damage: fields.damage,
            tags: fields.tags,
            reach: fields.reach,
            keep: fields.keep,
            jumps: fields.jumps,
            receivers: fields.receivers,
            stop: fields.stop,
            context: fields.context,
            prepare: fields.prepare,
            stop_struck: fields.stop_struck,
            past_gone: fields.past_gone,
        })
    }
}

impl From<ConductDef> for Conduct {
    fn from(def: ConductDef) -> Self {
        Self {
            damage: def.damage,
            tags: def.tags,
            reach: def.reach,
            keep: def.keep,
            jumps: def.jumps,
            receivers: def.receivers,
            stop: def.stop,
            context: def.context,
            prepare: def.prepare,
            stop_struck: def.stop_struck,
            past_gone: def.past_gone,
        }
    }
}

impl From<Conduct> for ConductDef {
    fn from(conduct: Conduct) -> Self {
        Self {
            damage: conduct.damage,
            tags: conduct.tags,
            reach: conduct.reach,
            keep: conduct.keep,
            jumps: conduct.jumps,
            receivers: conduct.receivers,
            stop: conduct.stop,
            context: conduct.context,
            prepare: conduct.prepare,
            stop_struck: conduct.stop_struck,
            past_gone: conduct.past_gone,
        }
    }
}

/// A conduction's jump to a receiver, sent at each jump by
/// [`ABILITY_TICK`]: its user and the receiver, the point it left (its last
/// receiver's centre, or that receiver's centre at its strike once it is
/// gone), the receiver's centre, its number from 1, its damage, and whether
/// it struck, false where an immune or stopping receiver ended the chain
/// unstruck. A struck receiver without live health takes no request.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Conducted {
    /// The conduction's user.
    pub user: Entity,
    /// The receiver it jumped to.
    pub receiver: Entity,
    /// The point it left.
    pub from: Vec2,
    /// The receiver's centre, where it struck.
    pub to: Vec2,
    /// The jump's number in its chain, from 1.
    pub jump: u32,
    /// The jump's damage, its chain's times its keep, before the receiver's
    /// resistances and the crit.
    pub damage: f32,
    /// Whether it struck the receiver.
    pub struck: bool,
}

/// A conduction in flight, as [`conductions`] reads it: its user, its last
/// receiver, the receivers it struck or was started past, its damage now
/// (its last strike's, which its next jump times its keep) and its jumps
/// left.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Conduction {
    /// The conduction's user.
    pub user: Entity,
    /// Its last receiver, which its next jump leaves;
    /// [`Entity::PLACEHOLDER`] once a load found it gone, which a chain
    /// past a gone receiver jumps on from its kept point.
    pub last: Entity,
    /// The receivers it struck or was started past, in order.
    pub chained: Vec<Entity>,
    /// Its damage now.
    pub damage: f32,
    /// Its jumps left.
    pub jumps: u32,
}

/// A conduction in flight: its user, its last receiver and every one it
/// struck, the last receiver's centre at its strike, its damage now, its
/// jumps left and its rule.
#[derive(Debug)]
struct Chain {
    user: Entity,
    last: Entity,
    chained: Vec<Entity>,
    /// Where it jumps from past a gone last receiver.
    from: Vec2,
    damage: f32,
    jumps: u32,
    conduct: Conduct,
}

/// The chains in flight, a World resource the first conduction inserts,
/// which [`ABILITY_TICK`] jumps once each step, saved as `conductions`
/// ([`chains_saved`]).
#[derive(Debug, Default)]
struct Chains(Vec<Chain>);

/// A chain in a save: its last receiver's centre at its strike, its
/// damage, its jumps left and its conduction's data form; its user, last
/// receiver and chained receivers by reference.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChainSave {
    from: [f32; 2],
    damage: f32,
    jumps: u32,
    conduct: ConductDef,
}

/// The chains in a save, in their order.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChainsSave {
    chains: Vec<ChainSave>,
}

impl From<&Chains> for ChainsSave {
    fn from(chains: &Chains) -> Self {
        Self {
            chains: chains
                .0
                .iter()
                .map(|chain| ChainSave {
                    from: chain.from.to_array(),
                    damage: chain.damage,
                    jumps: chain.jumps,
                    conduct: ConductDef::from(chain.conduct.clone()),
                })
                .collect(),
        }
    }
}

impl From<ChainsSave> for Chains {
    /// Each chain's references the placeholder until the load's reference
    /// pass sets them; a damage that is not finite and at least 0 reads as
    /// 0, a point that is not finite as the origin.
    fn from(saved: ChainsSave) -> Self {
        Self(
            saved
                .chains
                .into_iter()
                .map(|chain| Chain {
                    user: Entity::PLACEHOLDER,
                    last: Entity::PLACEHOLDER,
                    chained: Vec::new(),
                    from: Some(Vec2::from_array(chain.from))
                        .filter(|from| from.is_finite())
                        .unwrap_or_default(),
                    damage: if chain.damage.is_finite() {
                        chain.damage.max(0.0)
                    } else {
                        0.0
                    },
                    jumps: chain.jumps,
                    conduct: Conduct::from(chain.conduct),
                })
                .collect(),
        )
    }
}

/// Each chain's user, last receiver and chained receivers, by key, in
/// order.
fn chain_refs(chains: &Chains) -> impl Iterator<Item = (String, Entity)> + '_ {
    chains.0.iter().enumerate().flat_map(|(index, chain)| {
        [
            (format!("chains.{index}.user"), chain.user),
            (format!("chains.{index}.last"), chain.last),
        ]
        .into_iter()
        .chain(
            chain
                .chained
                .iter()
                .map(move |&receiver| (format!("chains.{index}.chained"), receiver)),
        )
    })
}

/// The chains, saved so a conduction in flight jumps on after a load: each
/// one's user, last receiver and chained receivers by save ID, its kept
/// point, its damage, its jumps left and its conduction, in their order.
/// The load drops a chain whose user did not load, a chained receiver that
/// did not load from its chain's list, and a chain whose last receiver did
/// not load unless it jumps past a gone one (`past_gone`), from its kept
/// point; at most [`MAX_CHAINS`] load. A World that never conducted saves
/// none.
fn chains_saved() -> SaveOptions<Chains> {
    SaveOptions::<Chains>::form::<ChainsSave>().refs(RefCodec {
        save: |chains, out: &mut RefWriter<'_>| {
            for (key, entity) in chain_refs(chains) {
                out.put(&key, entity);
            }
        },
        load: |chains, refs: &RefReader<'_>| {
            let saved = std::mem::take(&mut chains.0);
            for (index, mut chain) in saved.into_iter().enumerate() {
                let Some(user) = refs.first(&format!("chains.{index}.user")) else {
                    continue;
                };
                chain.user = user;
                chain.chained = refs.get(&format!("chains.{index}.chained")).to_vec();
                match refs.first(&format!("chains.{index}.last")) {
                    Some(last) => chain.last = last,
                    None if chain.conduct.past_gone => {}
                    None => continue,
                }
                if chain.jumps > 0 && chains.0.len() < MAX_CHAINS {
                    chains.0.push(chain);
                }
            }
        },
        keys: |chains| chain_refs(chains).map(|(key, _)| key).collect(),
    })
}

/// Whether a strike reaches `receiver` with a request: it holds
/// [`Health`], alive, and is not being despawned.
fn lives(world: &World, receiver: Entity) -> bool {
    world
        .get::<Health>(receiver)
        .is_some_and(|health| !health.is_dead())
        && !world.has::<Despawning>(receiver)
}

/// Strikes `receiver` at `at` for `damage` of `conduct`'s `types` from
/// `user`, as a blast's hit: a request on a receiver with live health alone,
/// in the conduction's context, its preparation run on it, then its crit
/// rolled from the user's stats.
fn conduct_strike(
    world: &mut World,
    user: Entity,
    receiver: Entity,
    at: Vec2,
    damage: f32,
    conduct: &Conduct,
    types: Tags,
) {
    if !lives(world, receiver) {
        return;
    }
    let mut request =
        DamageRequest::from_parts(receiver, [DamagePart::new(damage).with_tags(types)])
            .with_context(Tags::new(conduct.context.iter().map(String::as_str)))
            .with_source(user)
            .with_position(at);
    if let Some(prep) = conduct
        .prepare
        .as_deref()
        .and_then(|name| hit_prep(world, name))
    {
        prep(world, &mut request);
    }
    request.roll_crit(world).queue(world);
}

/// Starts a chain of `conduct` from `user` at `first`, its receivers
/// `chained` and `first`, its damage and jumps the conduction's, its first
/// jump at the next step's [`ABILITY_TICK`]; false, pushing nothing, past
/// [`MAX_CHAINS`], traced on `user` as `why`.
fn push_chain(
    world: &mut World,
    user: Entity,
    first: Entity,
    chained: &[Entity],
    conduct: &Conduct,
    why: &'static str,
) -> bool {
    let from = centre_of(world, first).unwrap_or_default();
    if !world.has_resource::<Chains>() {
        world.insert_resource(Chains::default());
    }
    let chains = world.resource_mut::<Chains>();
    if chains.0.len() >= MAX_CHAINS {
        skip(world, user, "conduct", why);
        return false;
    }
    let mut struck = chained.to_vec();
    if !struck.contains(&first) {
        struck.push(first);
    }
    chains.0.push(Chain {
        user,
        last: first,
        chained: struck,
        from,
        damage: conduct.damage,
        jumps: conduct.jumps,
        conduct: conduct.clone(),
    });
    true
}

/// Starts a conduction from `user` at `first`, unstruck, as a
/// [`Payload::Conduct`]'s chain after its strike: `chained` and `first` its
/// receivers already struck, which it never jumps to, its damage and jumps
/// the conduction's, its first jump at the next step's [`ABILITY_TICK`],
/// from `first`'s centre. False, pushing nothing, with `first` gone,
/// despawning or dead, immune to the conduction's types or its tags
/// passing the stop, with no jumps, with its preparation unregistered (one
/// warning a name), or with 64 chains running (traced on `user`).
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::{Plugin, Schedule, Transform, World};
/// use tungsten_kit::{AbilitiesPlugin, Conduct, TagFilter, Tags, conduct_from, conductions};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// AbilitiesPlugin.build(&mut schedule, &mut world);
/// let rod = |world: &mut World, x: f32| {
///     world.spawn_with((Tags::new(["conductive"]), Transform::from_position(Vec2::new(x, 0.0))))
/// };
/// let (caster, first) = (rod(&mut world, 0.0), rod(&mut world, 100.0));
/// let bolt = Conduct::new(40.0, 256.0, TagFilter::new().all(["conductive"]));
/// assert!(conduct_from(&mut world, caster, first, &bolt, &[caster]));
/// let chains = conductions(&world);
/// assert_eq!(chains[0].chained, [caster, first], "it never jumps back to either");
/// assert!(!conduct_from(&mut world, caster, first, &bolt.clone().with_jumps(0), &[]));
/// ```
pub fn conduct_from(
    world: &mut World,
    user: Entity,
    first: Entity,
    conduct: &Conduct,
    chained: &[Entity],
) -> bool {
    if !conduct.prepares(world) {
        return false;
    }
    if !world.is_alive(first)
        || world.has::<Despawning>(first)
        || world.get::<Health>(first).is_some_and(Health::is_dead)
        || conduct.stops(world, first, &conduct.types())
        || conduct.jumps == 0
    {
        return false;
    }
    push_chain(world, user, first, chained, conduct, NO_CHAIN_STARTED)
}

/// Each conduction in flight, in the order its chains jump: its user, its
/// last receiver, its chained receivers, its damage now and its jumps left.
/// None in a World that never conducted.
#[must_use]
pub fn conductions(world: &World) -> Vec<Conduction> {
    world
        .get_resource::<Chains>()
        .map_or_else(Vec::new, |chains| {
            chains
                .0
                .iter()
                .map(|chain| Conduction {
                    user: chain.user,
                    last: chain.last,
                    chained: chain.chained.clone(),
                    damage: chain.damage,
                    jumps: chain.jumps,
                })
                .collect()
        })
}

/// Jumps each chain once: to the nearest live receiver within its reach of
/// its last, not yet chained, ties by save order, striking it for its damage
/// times its keep and sending [`Conducted`]; a chain ends at its jumps, with
/// no receiver in reach, at an immune or stopping receiver (struck with
/// `stop_struck`), with its user gone or despawning, with its last receiver
/// gone or despawning unless it jumps past it (`past_gone`), or with its
/// preparation unregistered. A World with no chain does nothing.
fn jump_chains(world: &mut World) {
    let Some(chains) = world.get_resource_mut::<Chains>() else {
        return;
    };
    if chains.0.is_empty() {
        return;
    }
    let mut chains = std::mem::take(&mut chains.0);
    chains.retain_mut(|chain| jump_chain(world, chain));
    let list = world.resource_mut::<Chains>();
    chains.append(&mut list.0);
    list.0 = chains;
}

/// Jumps `chain` once, as [`jump_chains`] says; false when it ends.
fn jump_chain(world: &mut World, chain: &mut Chain) -> bool {
    let gone =
        |world: &World, entity: Entity| !world.is_alive(entity) || world.has::<Despawning>(entity);
    if gone(world, chain.user) {
        return false;
    }
    let from = match (gone(world, chain.last), chain.conduct.past_gone) {
        (false, past) => match centre_of(world, chain.last) {
            Some(centre) => centre,
            None if past => chain.from,
            None => return false,
        },
        (true, true) => chain.from,
        (true, false) => return false,
    };
    if !chain.conduct.prepares(world) {
        return false;
    }
    let reach = chain.conduct.reach * chain.conduct.reach;
    let order = order_of(world);
    let next = world
        .query::<(Entity, &Tags)>()
        .filter(|(entity, tags)| {
            chain.conduct.receivers.matches(Some(tags))
                && !chain.chained.contains(entity)
                && !world.has::<Despawning>(*entity)
                && !world.get::<Health>(*entity).is_some_and(Health::is_dead)
        })
        .filter_map(|(entity, _)| {
            let centre = centre_of(world, entity)?;
            let distance = centre.distance_squared(from);
            (distance <= reach).then_some((entity, centre, distance))
        })
        .min_by(|a, b| {
            a.2.total_cmp(&b.2)
                .then_with(|| order.key(a.0).cmp(&order.key(b.0)))
        })
        .map(|(entity, centre, _)| (entity, centre));
    let Some((next, to)) = next else {
        return false;
    };
    chain.damage *= chain.conduct.keep;
    let types = chain.conduct.types();
    let stopped = chain.conduct.stops(world, next, &types);
    let struck = !stopped || chain.conduct.stop_struck;
    if struck {
        conduct_strike(
            world,
            chain.user,
            next,
            to,
            chain.damage,
            &chain.conduct,
            types,
        );
    }
    if let Some(queue) = world.get_resource_mut::<EventQueue<Conducted>>() {
        queue.send(Conducted {
            user: chain.user,
            receiver: next,
            from,
            to,
            jump: chain.conduct.jumps.saturating_sub(chain.jumps) + 1,
            damage: chain.damage,
            struck,
        });
    }
    if stopped {
        return false;
    }
    chain.chained.push(next);
    chain.last = next;
    chain.from = to;
    chain.jumps -= 1;
    chain.jumps > 0
}

/// Why a use or a payload did not run, for the trace.
pub(crate) const NO_COMMANDS: &str = "the World has no CommandBuffer";
const NO_KNOCKBACK: &str = "the entity has no Knockback, or is dead";
const NO_HITBOX: &str = "the entity has no Hitbox";
const NO_ANIMATOR: &str = "the entity has no CharacterAnimator";
const NO_EFFECTS: &str = "the World has no EffectsPlugin queue";
pub(crate) const NO_PREFAB: &str = "the prefab does not prepare";
const NO_RECEIVER: &str = "a conduction needs a target other than its user";
const TOO_MANY_CHAINS: &str = "64 chains run; this one strikes its target alone";
const NO_CHAIN_STARTED: &str = "64 chains run; this one does not start";

/// Traces why `action` of the ability did not run on `entity`.
pub(crate) fn skip(world: &mut World, entity: Entity, action: &'static str, why: &'static str) {
    trace(world, entity, || TraceKind::Skipped {
        event: "ability",
        action,
        why,
    });
}

/// `ability`'s definition: the one in place, or the entry the World's data
/// holds now.
pub(crate) fn definition<'a>(
    world: &'a World,
    ability: &'a DataRef<Ability>,
) -> Option<&'a Ability> {
    match world.get_resource::<DataRegistry>() {
        Some(data) => ability.resolve(data),
        None => ability.as_inline(),
    }
}

/// The scratch a use or a tick keeps between calls: the matches of each
/// distinct filter this run, and the entities to use this step.
#[derive(Default)]
pub(crate) struct Scratch {
    /// Each filter's eligible matches, gathered once per run.
    filters: Vec<(TagFilter, Vec<(Entity, Vec2)>)>,
    used: usize,
    /// The entities with abilities this step, in index order.
    entities: Vec<Entity>,
    /// The names to use this step for one entity.
    uses: Vec<String>,
    /// The named ability cue events of one entity's tick: each event and
    /// its entry's index.
    cues: Vec<(&'static str, u16)>,
    /// The entries of one entity's tick that turned ready, by name.
    ready: Vec<String>,
    /// The entries of one entity's tick whose burst runs again, by name.
    bursts: Vec<String>,
}

impl Scratch {
    /// Starts a run: the last run's matches are dropped, their storage
    /// kept.
    fn begin(&mut self) {
        self.used = 0;
    }

    /// The live entities whose tags pass `filter`, with their points,
    /// sorted by index, `seeker` left out: alive, not despawning, not dead
    /// by a [`Health`], gathered at the run's first call for the filter.
    fn matches(&mut self, world: &World, filter: &TagFilter) -> &[(Entity, Vec2)] {
        let index = if let Some(index) = self.filters[..self.used]
            .iter()
            .position(|(known, _)| known == filter)
        {
            index
        } else {
            if self.used == self.filters.len() {
                self.filters.push((filter.clone(), Vec::new()));
            } else {
                self.filters[self.used].0.clone_from(filter);
            }
            let found = &mut self.filters[self.used].1;
            found.clear();
            found.extend(
                world
                    .query::<(
                        Entity,
                        &Tags,
                        Option<&Position>,
                        Option<&Transform>,
                        Option<&Health>,
                    )>()
                    .filter(|(entity, tags, _, _, health)| {
                        filter.matches(Some(tags))
                            && !world.has::<Despawning>(*entity)
                            && !health.is_some_and(Health::is_dead)
                    })
                    .filter_map(|(entity, _, position, transform, _)| {
                        let at = position.map(|p| p.0).or(transform.map(|t| t.position))?;
                        Some((entity, at))
                    }),
            );
            let order = order_of(world);
            found.sort_by_key(|&(entity, _)| order.key(entity));
            self.used += 1;
            self.used - 1
        };
        &self.filters[index].1
    }
}

/// The direction `entity` aims in: its [`Aim`]'s, else its [`Intent`]'s
/// aim, normalized.
fn aimed(world: &World, entity: Entity) -> Option<Vec2> {
    world
        .get::<Aim>(entity)
        .and_then(Aim::direction)
        .or_else(|| {
            world
                .get::<Intent>(entity)
                .and_then(Intent::aim)
                .and_then(Vec2::try_normalize)
        })
}

/// The direction `entity` moves in: its [`Intent`]'s movement, normalized;
/// `None` at rest.
fn moving(world: &World, entity: Entity) -> Option<Vec2> {
    world
        .get::<Intent>(entity)
        .map(Intent::movement)
        .and_then(Vec2::try_normalize)
}

/// The direction a `self` or `aim` target's use takes: the aim's, or with
/// [`Direction::Movement`] the movement's, else the aim's, or with
/// [`Direction::Away`] against the aim.
fn pointed(world: &World, entity: Entity, direction: Direction) -> Option<Vec2> {
    match direction {
        Direction::Aim => aimed(world, entity),
        Direction::Movement => moving(world, entity).or_else(|| aimed(world, entity)),
        Direction::Away => aimed(world, entity).map(|direction| -direction),
    }
}

/// The direction from `at` to a target at `point`, or with
/// [`Direction::Away`] from it to `at`.
fn toward(at: Vec2, point: Vec2, direction: Direction) -> Option<Vec2> {
    match direction {
        Direction::Away => (at - point).try_normalize(),
        _ => (point - at).try_normalize(),
    }
}

/// What a use aims at: the target entity (the entity itself for `self` and
/// `aim`) and the direction, when there is one.
pub(crate) fn resolve_target(
    world: &mut World,
    entity: Entity,
    at: Vec2,
    ability: &Ability,
    scratch: &mut Scratch,
) -> Option<(Entity, Option<Vec2>)> {
    match &ability.target {
        // A `self` target has no point to turn away from.
        AbilityTarget::Itself if ability.direction == Direction::Away => Some((entity, None)),
        AbilityTarget::Itself => Some((entity, pointed(world, entity, ability.direction))),
        AbilityTarget::Aim => {
            pointed(world, entity, ability.direction).map(|direction| (entity, Some(direction)))
        }
        AbilityTarget::Nearest { filter, range } => {
            let limit = range.map_or(f32::INFINITY, |range| range * range);
            let mut nearest: Option<(Entity, Vec2, f32)> = None;
            for &(other, point) in scratch.matches(world, filter) {
                let distance = point.distance_squared(at);
                if other != entity
                    && distance <= limit
                    && nearest.is_none_or(|(_, _, best)| distance < best)
                {
                    nearest = Some((other, point, distance));
                }
            }
            let (other, point, _) = nearest?;
            Some((other, toward(at, point, ability.direction)))
        }
        AbilityTarget::Random { filter, range } => {
            let limit = range.map_or(f32::INFINITY, |range| range * range);
            let mut rng = world.remove_resource::<KitRng>().unwrap_or_default();
            let picked = {
                let within: Vec<(Entity, Vec2)> = scratch
                    .matches(world, filter)
                    .iter()
                    .copied()
                    .filter(|&(other, point)| {
                        other != entity && point.distance_squared(at) <= limit
                    })
                    .collect();
                if within.is_empty() {
                    None
                } else {
                    Some(within[rng.index(within.len())])
                }
            };
            world.insert_resource(rng);
            let (other, point) = picked?;
            Some((other, toward(at, point, ability.direction)))
        }
    }
}

/// Prefab `id`'s body shape, from its `rigid_body`'s `shape`, or its
/// sprite's box at its scale (redo 8.3); `None` for one without a body.
fn prefab_shape(world: &World, id: &str) -> Option<Shape> {
    let data = world.get_resource::<PrefabRegistry>()?.get(id)?;
    let body = data.components.get("rigid_body")?;
    if let Some(name) = body.get("box").and_then(serde_json::Value::as_str) {
        return Some(Shape::Aabb {
            half_extents: data.sprite_box(world, name)?.half_extents,
        });
    }
    let shape = body.get("shape")?;
    match shape.get("kind")?.as_str()? {
        "aabb" => {
            let half: [f32; 2] = serde_json::from_value(shape.get("half_extents")?.clone()).ok()?;
            Some(Shape::Aabb {
                half_extents: Vec2::from(half),
            })
        }
        "circle" => Some(Shape::Circle {
            radius: shape.get("radius")?.as_f64()? as f32,
        }),
        _ => None,
    }
}

/// Whether prefab `id`'s body, centred on `point`, meets no solid tile and
/// no body that is not dynamic there, `user`'s aside, at the last physics
/// step's positions: core's overlap under the default filter, every layer,
/// no sensors, on `user`'s floor under a `Floors` table (redo 8.13). A
/// prefab without a body always has room.
fn room_for(world: &World, id: &str, point: Vec2, user: Entity) -> bool {
    let Some(shape) = prefab_shape(world, id) else {
        return true;
    };
    let mut met = Vec::new();
    overlap(
        world,
        shape,
        point,
        &floor_filter(world, user, SpatialFilter::new().excluding(user)),
        &mut met,
    );
    met.iter().all(|hit| {
        hit.is_some_and(|entity| {
            world
                .get::<RigidBody>(entity)
                .is_some_and(|body| body.kind == BodyKind::Dynamic)
        })
    })
}

/// Where a use aims: a `nearest` or `random` target's point, its centre
/// for a `centred` spawn; else the user's [`Aim::point`].
fn aim_point(
    world: &World,
    entity: Entity,
    aimed_at: &AbilityTarget,
    target: Entity,
    centred: bool,
) -> Option<Vec2> {
    match aimed_at {
        AbilityTarget::Nearest { .. } | AbilityTarget::Random { .. } => {
            if centred {
                centre_of(world, target)
            } else {
                point_of(world, target)
            }
        }
        _ => world.get::<Aim>(entity).and_then(Aim::point),
    }
}

/// Why `run`'s points refuse it, if they do: a lob needs the aim's point;
/// a place needs a point within its range and room there, and each capped
/// spawn and place its cap's leave, in payload order, the run's earlier
/// admissions counted (a spawn refused there is only skipped). A use's
/// checks before its spend, and a burst's later run's.
pub(crate) fn refuse_points(world: &World, run: &RunOf<'_>) -> Option<Used> {
    let RunOf {
        entity,
        ability,
        payload: payloads,
        target,
        at,
        sheet,
        ..
    } = *run;
    if payloads
        .iter()
        .filter_map(Payload::lob)
        .any(|(_, centred)| aim_point(world, entity, &ability.target, target, centred).is_none())
    {
        return Some(Used::NoTarget);
    }
    if payloads
        .iter()
        .any(|payload| matches!(payload, Payload::Place(_)))
    {
        let mut tally = Tally::default();
        for payload in payloads {
            match payload {
                Payload::Place(place) => {
                    let Some(point) = aim_point(world, entity, &ability.target, target, true)
                    else {
                        return Some(Used::NoTarget);
                    };
                    let from = centre_of(world, entity).unwrap_or(at);
                    if place
                        .range
                        .is_some_and(|range| from.distance(point) > range)
                    {
                        return Some(Used::NoTarget);
                    }
                    if !room_for(world, &place.prefab, point, entity) {
                        return Some(Used::NoRoom);
                    }
                    if refuses(world, &place.prefab, entity, &mut tally) {
                        return Some(Used::Capped);
                    }
                }
                Payload::Spawn { .. } | Payload::SpawnWith(_) => {
                    let (prefab, ..) = payload.spawn().unwrap();
                    refuses(world, prefab, entity, &mut tally);
                }
                Payload::Volley(volley) => {
                    for _ in 0..rounds(volley, sheet) {
                        refuses(world, &volley.prefab, entity, &mut tally);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

/// [`use_ability`]'s work, with `scratch`: a refused use of an owned
/// ability sends [`AbilityRefused`] to a World that registers it and pushes
/// `ability_refused` with its reason when named.
fn use_with(world: &mut World, entity: Entity, name: &str, scratch: &mut Scratch) -> Used {
    let used = try_use(world, entity, name, scratch);
    let reason = reason_of(used);
    if reason != 0 && world.has_resource::<EventQueue<AbilityRefused>>() {
        tell_refused(world, entity, name, used);
    }
    if reason != 0
        && cue_named(world, entity, ABILITY_REFUSED)
        && let Some(entry) = world
            .get::<Abilities>(entity)
            .and_then(|abilities| abilities.index_of(name))
    {
        push_kit_cue(
            world,
            KitCue {
                event: ABILITY_REFUSED,
                entity,
                at: point_of(world, entity).unwrap_or(Vec2::ZERO),
                entry: entry as u16,
                reason,
            },
        );
    }
    used
}

/// Sends [`AbilityRefused`] for `entity`'s ability `name`, refused for
/// `reason`: a refusal has changed nothing since, so what it met is still
/// there to name.
fn tell_refused(world: &mut World, entity: Entity, name: &str, reason: Used) {
    let owned = world.get::<Abilities>(entity);
    let entry = owned.and_then(|abilities| abilities.find(name));
    let Some(ability) = entry.and_then(|entry| definition(world, &entry.ability)) else {
        return;
    };
    let stat = match reason {
        Used::NoCost => ability.cost().map(|(stat, _)| stat.to_owned()),
        _ => None,
    };
    let tag = match reason {
        Used::Blocked => blocking(world, entity, ability).map(str::to_owned),
        _ => None,
    };
    let refused = AbilityRefused {
        entity,
        name: name.to_owned(),
        reason,
        stat,
        tag,
    };
    if let Some(queue) = world.get_resource_mut::<EventQueue<AbilityRefused>>() {
        queue.send(refused);
    }
}

/// The first by name of the tags `entity` carries that block `ability`.
fn blocking<'a>(world: &World, entity: Entity, ability: &'a Ability) -> Option<&'a str> {
    let carried = world.get::<Tags>(entity)?;
    let mut locks = ability.blocked_by().iter();
    locks.find(|tag| carried.has(tag)).map(String::as_str)
}

/// Whether a tag `entity` carries blocks `ability` (Sexton's step 8), its
/// user settled first, so a sim status's band has granted or given back its
/// tag by the hour of the use. One no tag blocks settles nothing.
fn blocked(world: &mut World, entity: Entity, ability: &Ability) -> bool {
    if ability.blocked_by().is_empty() {
        return false;
    }
    crate::sim::settle(world, entity);
    blocking(world, entity, ability).is_some()
}

/// A use's attempt: its checks, its spending and its payloads.
fn try_use(world: &mut World, entity: Entity, name: &str, scratch: &mut Scratch) -> Used {
    if !world.is_alive(entity) || world.has::<Despawning>(entity) {
        return Used::NoAbility;
    }
    // A charge's release, taken whatever the use's outcome.
    let release = world
        .get_mut::<Abilities>(entity)
        .and_then(|abilities| abilities.weapon_state_mut(name))
        .and_then(|state| state.release.take());
    let Some(entry) = world
        .get::<Abilities>(entity)
        .and_then(|abilities| abilities.find(name))
    else {
        return Used::NoAbility;
    };
    let ability_ref = entry.ability.clone();
    let Some(ability) = definition(world, &ability_ref).cloned() else {
        return Used::NoAbility;
    };
    // Before the cooldown, so the block is the reason a player is given.
    if blocked(world, entity, &ability) {
        return Used::Blocked;
    }
    // Read past the block, whose settle may have run a status's outputs.
    let Some(abilities) = world.get::<Abilities>(entity) else {
        return Used::NoAbility;
    };
    let Some(entry) = abilities.find(name) else {
        return Used::NoAbility;
    };
    let (cooldown_left, charges) = (entry.cooldown_left, entry.charges);
    let state = abilities.weapon_state(name);
    let bursting = state.is_some_and(|state| state.burst.is_some());
    let hold = state.map_or(0.0, |state| state.hold);
    // A burst in flight holds the entry as its cooldown does; a timed use
    // holds every entry, and waits for another entry's burst (redo 8.7): a
    // use timed by its own use time, or by the weapon block its share reads
    // (redo 8.7's second plan).
    let timed = || {
        ability.skill().is_some_and(|skill| {
            skill.use_time().is_some()
                || skill
                    .weapon_slot()
                    .is_some_and(|slot| worn_block(world, entity, slot).is_some())
        })
    };
    if cooldown_left > 0.0
        || bursting
        || abilities.busy()
        || (abilities.bursting_besides(name) && timed())
    {
        return Used::NotReady;
    }
    // A charge's payload: the level its release reached, else the level
    // its hold has reached so far.
    let level = match ability.weapon().filter(|weapon| weapon.charged()) {
        Some(weapon) => match release.or_else(|| weapon.reached(hold)) {
            Some(level) => Some(level),
            None => return Used::NotReady,
        },
        None => None,
    };
    let payloads = match (level, ability.weapon()) {
        (Some(level), Some(weapon)) => weapon.level(level),
        _ => ability.payload(),
    };
    let charges = match (charges, &ability.charges) {
        (Some(left), _) => Some(left),
        (None, Some(c)) => Some(c.max),
        (None, None) => None,
    };
    if charges == Some(0) {
        return Used::NoCharge;
    }
    // A skill's sheet, before its cost: its cost and cooldown replace the
    // ability's, and its delivery rides each payload.
    let sheet = ability
        .skill()
        .map(|skill| resolve_sheet(world, entity, name, &ability, skill));
    let cost = match &sheet {
        Some(sheet) => ability
            .cost()
            .and_then(|(stat, _)| sheet.cost.map(|amount| (stat, amount))),
        None => ability.cost_for(world.get::<Stats>(entity)),
    };
    if let Some((stat, amount)) = cost {
        // A stat the sim owns pays from its settled value, the whole cost
        // above its minimum (redo 8.9).
        crate::sim::settle(world, entity);
        if !crate::sim::pass::affords(world, entity, stat, amount) {
            return Used::NoCost;
        }
    }
    let at = point_of(world, entity).unwrap_or(Vec2::ZERO);
    let Some((target, direction)) = resolve_target(world, entity, at, &ability, scratch) else {
        return Used::NoTarget;
    };
    if direction.is_none() && needs_direction(&ability.target, payloads) {
        return Used::NoTarget;
    }
    let run = RunOf {
        entity,
        name,
        ability: &ability,
        payload: payloads,
        target,
        direction,
        at,
        sheet: sheet.as_ref(),
    };
    if let Some(refused) = refuse_points(world, &run) {
        return refused;
    }
    // Its handlers, read with its sheet's links before anything is spent
    // (redo 8.7's second plan), queued once it is used: a link changed
    // after changes none of them.
    let handled = use_calls(world, entity, name, &ability);
    // Spend: a delta on a stat the sim owns, at once, so a second use this
    // step reads what the first left (redo 8.9).
    if let Some((stat, amount)) = cost
        && !crate::sim::add_delta(world, entity, stat, -f64::from(amount))
        && let Some(stats) = world.get_mut::<Stats>(entity)
        && let Some(base) = stats.base(stat)
    {
        stats.set_base(stat, base - amount);
    }
    {
        let abilities = world.get_mut::<Abilities>(entity).unwrap();
        let entry = abilities.find_mut(name).unwrap();
        entry.cooldown_left = sheet
            .as_ref()
            .map_or(ability.cooldown, |sheet| sheet.cooldown);
    }
    if let Some(left) = charges {
        spend_charge(world, entity, name, &ability, left);
    }
    // A timed use's payloads wait out its wind-up.
    let timing = sheet.as_ref().and_then(Sheet::timing);
    let winding = timing.is_some_and(|(windup, _)| windup > 0.0);
    if !winding {
        run_payloads(world, &run);
    }
    if let Some(clips) = ability.clip() {
        match world.get_mut::<CharacterAnimator>(entity) {
            Some(animator) => animator.play(clips.clone()),
            None => skip(world, entity, "clip", NO_ANIMATOR),
        }
    }
    // A burst's later runs, or a skill's repeats, at the ability tick; a
    // timed use's own run at its wind-up's end, and its recovery after the
    // last.
    let (runs, interval) = Weapon::runs_of(ability.weapon(), sheet.as_ref());
    let pending = match timing {
        Some((windup, _)) if winding => Some(Pending {
            left: runs,
            next: windup,
            interval,
            level,
            own: true,
            holds: true,
            sheet,
        }),
        Some((_, recovery)) => Some(Pending {
            left: runs - 1,
            next: if runs > 1 { interval } else { recovery },
            interval,
            level,
            own: false,
            holds: true,
            sheet: sheet.map(Sheet::repeated),
        }),
        None => (runs > 1).then(|| Pending {
            left: runs - 1,
            next: interval,
            interval,
            level,
            own: false,
            holds: false,
            sheet: sheet.map(Sheet::repeated),
        }),
    };
    if let Some(pending) = pending
        && let Some(state) = world
            .get_mut::<Abilities>(entity)
            .and_then(|abilities| abilities.weapon_state_kept(name))
    {
        state.burst = Some(Box::new(pending));
    }
    let other = (target != entity).then_some(target);
    if let Some(queue) = world.get_resource_mut::<EventQueue<AbilityUsed>>() {
        queue.send(AbilityUsed {
            entity,
            name: name.to_owned(),
            target: other,
            position: at,
        });
    }
    queue_use(world, handled, at);
    trace(world, entity, || TraceKind::Event {
        name: "ability_used",
        other,
        amount: None,
    });
    Used::Used
}

/// One run of a use: whose, which entry, its payloads and where they go.
pub(crate) struct RunOf<'a> {
    pub(crate) entity: Entity,
    pub(crate) name: &'a str,
    pub(crate) ability: &'a Ability,
    pub(crate) payload: &'a [Payload],
    pub(crate) target: Entity,
    pub(crate) direction: Option<Vec2>,
    pub(crate) at: Vec2,
    pub(crate) sheet: Option<&'a Sheet>,
}

/// One run of a use's payload list, in order: a volley turned by the
/// entry's runs before this one and widened by its bloom; then the spin's
/// count and the bloom move on.
pub(crate) fn run_payloads(world: &mut World, run: &RunOf<'_>) {
    let RunOf {
        entity,
        name,
        ability,
        payload: payloads,
        target,
        direction,
        at,
        sheet,
    } = *run;
    let state = world
        .get::<Abilities>(entity)
        .and_then(|abilities| abilities.weapon_state(name));
    let runs = state.map_or(0, |state| state.runs);
    let bloom = state.map_or(0.0, |state| state.bloom);
    // What a sheet's `area` scales a length by (redo 8.7).
    let root = sheet.map_or(1.0, Sheet::reach_scale);
    for payload in payloads {
        match payload {
            Payload::Spawn { .. } | Payload::SpawnWith(_) => {
                let (prefab, speed, offset, centred, lob) = payload.spawn().unwrap();
                if !world.has_resource::<CommandBuffer>() {
                    skip(world, entity, "spawn", NO_COMMANDS);
                    continue;
                }
                let along = direction.unwrap_or(Vec2::ZERO);
                // A centred spawn's point puts its centre on the user's, a
                // scaled hitbox's centre scaled.
                let shift = if centred {
                    prefab_centre_scaled(world, prefab, root)
                } else {
                    Vec2::ZERO
                };
                // A sheet's projectile speed scales the spawn's own, even to
                // a stop; a lob keeps its launch.
                let flies = speed > 0.0;
                let speed = match sheet {
                    Some(sheet) if flies => sheet.speed(speed),
                    _ => speed,
                };
                let from = if centred {
                    centre_of(world, entity).unwrap_or(at)
                } else {
                    at
                };
                let position = from - shift + along * offset;
                match world.prepare_prefab(prefab, [position.x, position.y]) {
                    Ok(prepared) => {
                        let motion = prefab_motion(world, prefab);
                        let prepared = if let Some(lob) = lob {
                            let to = aim_point(world, entity, &ability.target, target, centred)
                                .map_or(position, |point| point - shift);
                            match launch(world, motion.as_ref(), position, to, lob) {
                                Some(Launch::Body(velocity)) => {
                                    prepared.with((Velocity(velocity),))
                                }
                                Some(Launch::Linear(linear)) => prepared.with((linear,)),
                                None => prepared,
                            }
                        } else if flies {
                            let acceleration = motion
                                .and_then(|motion| motion.acceleration)
                                .unwrap_or(Vec2::ZERO);
                            prepared
                                .with((LinearMotion::new(along * speed)
                                    .with_acceleration(acceleration),))
                        } else {
                            prepared
                        };
                        let prepared = match &sheet {
                            Some(sheet) => prepared.with((sheet.delivery.clone(),)),
                            None => prepared,
                        };
                        let hitbox = match scaled_hitbox(world, prefab, position, root) {
                            Ok(hitbox) => hitbox,
                            Err(error) => {
                                trace(world, entity, || TraceKind::SpawnFailed {
                                    prefab: prefab.to_owned(),
                                    by: ABILITY,
                                    error,
                                });
                                skip(world, entity, "spawn", NO_PREFAB);
                                continue;
                            }
                        };
                        let prepared = match admit(world, prefab, Some(entity), prepared) {
                            Ok(prepared) => prepared,
                            Err(why) => {
                                skip(world, entity, "spawn", why);
                                continue;
                            }
                        };
                        let prepared = on_floor_of(world, entity, prepared);
                        let commands = world.resource_mut::<CommandBuffer>();
                        let pending = commands.spawn_prefab_from(entity, prepared);
                        if let Some(hitbox) = hitbox {
                            hitbox.insert_pending(commands, pending);
                        }
                        trace(world, entity, || TraceKind::Spawn {
                            prefab: prefab.to_owned(),
                            by: ABILITY,
                        });
                    }
                    Err(err) => {
                        trace(world, entity, || TraceKind::SpawnFailed {
                            prefab: prefab.to_owned(),
                            by: ABILITY,
                            error: err.to_string(),
                        });
                        skip(world, entity, "spawn", NO_PREFAB);
                    }
                }
            }
            Payload::Volley(volley) => {
                let run = Run {
                    user: entity,
                    at,
                    direction,
                    sheet,
                    runs,
                    bloom,
                };
                fire_volley(world, volley, &run);
            }
            Payload::Effect(effect) => {
                let request = EffectRequest::new(target, effect.clone()).with_source(entity);
                if !request.queue(world) {
                    skip(world, entity, "effect", NO_EFFECTS);
                }
            }
            Payload::Impulse(speed) => {
                let along = direction.unwrap_or(Vec2::ZERO);
                if !knock_back(world, entity, along * *speed) {
                    skip(world, entity, "impulse", NO_KNOCKBACK);
                }
            }
            Payload::Place(place) => {
                let prefab = place.prefab.as_str();
                if !world.has_resource::<CommandBuffer>() {
                    skip(world, entity, "place", NO_COMMANDS);
                    continue;
                }
                // Its point, room and cap were checked before the spend.
                let Some(point) = aim_point(world, entity, &ability.target, target, true) else {
                    continue;
                };
                let position = point - prefab_centre_scaled(world, prefab, root);
                let prepared = match world.prepare_prefab(prefab, [position.x, position.y]) {
                    Ok(prepared) => prepared,
                    Err(err) => {
                        trace(world, entity, || TraceKind::SpawnFailed {
                            prefab: prefab.to_owned(),
                            by: ABILITY,
                            error: err.to_string(),
                        });
                        skip(world, entity, "place", NO_PREFAB);
                        continue;
                    }
                };
                let prepared = match &sheet {
                    Some(sheet) => prepared.with((sheet.delivery.clone(),)),
                    None => prepared,
                };
                let hitbox = match scaled_hitbox(world, prefab, position, root) {
                    Ok(hitbox) => hitbox,
                    Err(error) => {
                        trace(world, entity, || TraceKind::SpawnFailed {
                            prefab: prefab.to_owned(),
                            by: ABILITY,
                            error,
                        });
                        skip(world, entity, "place", NO_PREFAB);
                        continue;
                    }
                };
                let prepared = match admit(world, prefab, Some(entity), prepared) {
                    Ok(prepared) => prepared,
                    Err(why) => {
                        skip(world, entity, "place", why);
                        continue;
                    }
                };
                let prepared = on_floor_of(world, entity, prepared);
                let commands = world.resource_mut::<CommandBuffer>();
                let pending = commands.spawn_prefab_from(entity, prepared);
                if let Some(hitbox) = hitbox {
                    hitbox.insert_pending(commands, pending);
                }
                trace(world, entity, || TraceKind::Spawn {
                    prefab: prefab.to_owned(),
                    by: ABILITY,
                });
            }
            Payload::Cone(cone) => {
                let along = direction.unwrap_or(Vec2::X);
                let delivery = sheet.map(|sheet| sheet.delivery.clone());
                if root == 1.0 {
                    fire_cone(world, entity, along, cone, delivery);
                } else {
                    // A sheet's area lengthens its reach by its root.
                    fire_cone(world, entity, along, &cone.reach_scaled(root), delivery);
                }
            }
            Payload::Conduct(conduct) => {
                if target == entity {
                    skip(world, entity, "conduct", NO_RECEIVER);
                    continue;
                }
                if !conduct.prepares(world) {
                    continue;
                }
                let types = conduct.types();
                let stopped = conduct.stops(world, target, &types);
                if stopped && !conduct.stop_struck {
                    continue;
                }
                let at = centre_of(world, target).unwrap_or_default();
                conduct_strike(world, entity, target, at, conduct.damage, conduct, types);
                if stopped || conduct.jumps == 0 {
                    continue;
                }
                push_chain(world, entity, target, &[], conduct, TOO_MANY_CHAINS);
            }
            Payload::Hitbox(seconds) => match world.get_mut::<Hitbox>(entity) {
                Some(hitbox) => {
                    hitbox.arm_for(*seconds);
                    let activation = hitbox.activation();
                    if let Some(sheet) = &sheet {
                        world.insert(entity, sheet.delivery.clone().armed(activation));
                    }
                }
                None => skip(world, entity, "hitbox", NO_HITBOX),
            },
        }
    }
    // A spinning volley's next run turns one step further, and a bloom
    // widens.
    let spins = payloads
        .iter()
        .any(|payload| matches!(payload, Payload::Volley(volley) if volley.spin != 0.0));
    let blooms = ability.weapon().and_then(Weapon::bloom);
    if (spins || blooms.is_some())
        && let Some(state) = world
            .get_mut::<Abilities>(entity)
            .and_then(|abilities| abilities.weapon_state_kept(name))
    {
        if spins {
            state.runs = state.runs.wrapping_add(1);
        }
        if let Some((add, max, _)) = blooms {
            state.bloom = (state.bloom + add).min(max);
            state.ran = true;
        }
    }
}

/// Prefab `prefab`'s `hitbox` scaled by `scale`, a sheet's √area (redo
/// 8.7): its circle's radius or its box's half extents, each held to the
/// largest extent, and its offset, prepared at `position` through the
/// registered build for the spawn to take in place of the prefab's own.
/// None at a scale of exactly 1, so a spawn reads as written, and none for
/// a prefab without a hitbox or with a `projectile`, whose own shape keeps
/// its size; an error when the scaled hitbox does not build.
fn scaled_hitbox(
    world: &World,
    prefab: &str,
    position: Vec2,
    scale: f32,
) -> Result<Option<PreparedComponent>, String> {
    if scale == 1.0 {
        return Ok(None);
    }
    let Some(data) = world
        .get_resource::<PrefabRegistry>()
        .and_then(|prefabs| prefabs.get(prefab))
    else {
        return Ok(None);
    };
    if data.components.contains_key(PROJECTILE) {
        return Ok(None);
    }
    let Some(mut hitbox) = data.components.get(HITBOX).cloned() else {
        return Ok(None);
    };
    // Each length scaled, held within the extents a hitbox accepts.
    let scaled = |value: &mut serde_json::Value| {
        if let Some(v) = value.as_f64() {
            let v = (v as f32 * scale).clamp(-MAX_EXTENT, MAX_EXTENT);
            *value = serde_json::Value::from(f64::from(v));
        }
    };
    if let Some(object) = hitbox.as_object_mut() {
        if let Some(shape) = object.get_mut("shape").and_then(|s| s.as_object_mut()) {
            if let Some(radius) = shape.get_mut("circle") {
                scaled(radius);
            }
            if let Some(half) = shape.get_mut("aabb").and_then(|h| h.as_array_mut()) {
                half.iter_mut().for_each(scaled);
            }
        }
        if let Some(offset) = object.get_mut("offset").and_then(|o| o.as_array_mut()) {
            offset.iter_mut().for_each(scaled);
        }
    }
    let registry = world
        .get_resource::<ComponentRegistry>()
        .ok_or_else(|| "no component registry".to_owned())?;
    // A `box` hitbox reads the prefab's sprite at its scale times the
    // area's, where a written shape took the lengths above (redo 8.3).
    let transform = Transform {
        position,
        scale: Vec2::from(data.scale) * scale,
        ..Transform::default()
    };
    let mut at = SpawnContext::new(world, transform);
    if let Some(sprite) = &data.sprite {
        at = at.with_sprite(&sprite.asset_id);
    }
    registry
        .prepare(HITBOX, &hitbox, &at)
        .map(Some)
        .map_err(|err| err.to_string())
}

/// Spends one of `name`'s charges, `left` before it, starting the refill as
/// a use does.
pub(crate) fn spend_charge(
    world: &mut World,
    entity: Entity,
    name: &str,
    ability: &Ability,
    left: u32,
) {
    let Some(c) = &ability.charges else {
        return;
    };
    let Some(entry) = world
        .get_mut::<Abilities>(entity)
        .and_then(|abilities| abilities.find_mut(name))
    else {
        return;
    };
    let left = left.saturating_sub(1);
    entry.charges = Some(left);
    // `all` counts from the last charge spent, whatever was left.
    if c.all {
        if left == 0 {
            entry.refill_left = c.refill;
        }
    } else if entry.refill_left <= 0.0 {
        entry.refill_left = c.refill;
    }
}

/// Whether a use at `target` doing `payload` needs a direction.
pub(crate) fn needs_direction(target: &AbilityTarget, payload: &[Payload]) -> bool {
    matches!(target, AbilityTarget::Aim) || payload.iter().any(Payload::needs_direction)
}

/// A test's switch (redo 8.11, `D-342`'s KP7): each tick clones its holder's
/// [`Abilities`] as it did, the reference the taking tick is compared with.
#[cfg(test)]
pub(crate) struct CloneAbilities;

/// A test's control (redo 8.11, `D-342`'s KP7): each tick reads its holder's
/// [`Abilities`] through the World after taking its own, and asserts they
/// are the same.
#[cfg(test)]
pub(crate) struct ReadAbilitiesMidTick;

/// Whether `entity` goes by itself this step of `dt` seconds: its intent
/// moves it or its navigator is on its way, and it is up to a character's
/// walk. In the air a platformer's fall is not its going. A holder with no
/// `Velocity` is moved with no cast, so nothing stops it.
fn goes(world: &World, entity: Entity, dt: f32) -> bool {
    let moves = |intent: &Intent| intent.movement() != Vec2::ZERO;
    let walks = |navigator: &Navigator| navigator.is_on() && !navigator.arrived();
    let meant = world.get::<Intent>(entity).is_some_and(moves)
        || world.get::<Navigator>(entity).is_some_and(walks);
    if !meant || !world.has::<Velocity>(entity) {
        return meant;
    }
    let controller = world.get::<PlatformerController>(entity);
    let mut velocity = own_velocity(world, entity, controller, dt);
    if controller.is_some_and(|controller| !controller.grounded()) {
        velocity.y = 0.0;
    }
    velocity.length() >= DEFAULT_MIN_SPEED
}

/// `entity`'s [`Abilities`] for its tick: taken, the default left in their
/// place until the tick writes them back (redo 8.11, `D-342`'s KP7), since nothing
/// between reads them through the World; cloned under [`CloneAbilities`].
fn take_abilities(world: &mut World, entity: Entity) -> Option<Abilities> {
    #[cfg(test)]
    if world.has_resource::<CloneAbilities>() {
        return world.get::<Abilities>(entity).cloned();
    }
    world.get_mut::<Abilities>(entity).map(std::mem::take)
}

/// [`ABILITY_TICK`]'s state between steps.
#[derive(Default)]
struct Ticker {
    scratch: Scratch,
}

impl Ticker {
    /// Per entity in index order: each entry's cooldown at the entity's
    /// `cooldown_rate`, its refill and its interval on the game clock,
    /// then the uses its triggers ask for; a stopped entity's wait.
    fn run(&mut self, world: &mut World) {
        let dt = world
            .get_resource::<Time>()
            .map_or(0.0, Time::delta)
            .max(0.0);
        widen(world, dt);
        if dt > 0.0 {
            jump_chains(world);
        }
        self.scratch.begin();
        self.scratch.entities.clear();
        self.scratch.entities.extend(
            world
                .query::<(Entity, &Abilities)>()
                .map(|(entity, _)| entity),
        );
        let order = order_of(world);
        self.scratch
            .entities
            .sort_by_key(|&entity| order.key(entity));
        Stopped::of(world).drop_from(&mut self.scratch.entities);
        let entities = std::mem::take(&mut self.scratch.entities);
        for &entity in &entities {
            self.tick_entity(world, entity, dt);
        }
        self.scratch.entities = entities;
    }

    fn tick_entity(&mut self, world: &mut World, entity: Entity, dt: f32) {
        let rate = world
            .get::<Stats>(entity)
            .and_then(|stats| stats.get(Stats::COOLDOWN_RATE))
            .map_or(1.0, |rate| rate.max(0.0));
        let Some(mut abilities) = take_abilities(world, entity) else {
            return;
        };
        #[cfg(test)]
        if world.has_resource::<ReadAbilitiesMidTick>() {
            assert_eq!(
                world.get::<Abilities>(entity),
                Some(&abilities),
                "a mid-tick read of the holder's abilities"
            );
        }
        self.scratch.uses.clear();
        self.scratch.bursts.clear();
        let pressed = |slot: &str| {
            world
                .get::<Intent>(entity)
                .is_some_and(|intent| intent.pressed(slot))
        };
        let held = |slot: &str| {
            world
                .get::<Intent>(entity)
                .is_some_and(|intent| intent.held(slot))
        };
        let ready = |entry: &Entry| {
            entry.cooldown_left <= 0.0 && entry.charges.is_none_or(|charges| charges > 0)
        };
        for (index, entry) in abilities.entries.iter_mut().enumerate() {
            let Some(ability) = definition(world, &entry.ability) else {
                continue;
            };
            let index = index as u16;
            let weapon = ability.weapon();
            // A reload asked for since its last tick, as if pressed then.
            if let Some(state) = state_mut(&mut abilities.skills, &entry.name)
                && std::mem::take(&mut state.reload)
                && let Some(c) = &ability.charges
            {
                reload_entry(&mut entry.charges, &mut entry.refill_left, c);
            }
            if dt > 0.0 {
                let was_ready = ready(entry);
                entry.cooldown_left = count_down(entry.cooldown_left, dt * rate);
                if let Some(c) = &ability.charges {
                    let left = entry.charges.get_or_insert(c.max);
                    if *left < c.max && (!c.all || *left == 0) {
                        if entry.refill_left <= 0.0 {
                            entry.refill_left = c.refill;
                        }
                        entry.refill_left = count_down(entry.refill_left, dt);
                        if entry.refill_left <= 0.0 {
                            *left = if c.all { c.max } else { *left + 1 };
                            if *left < c.max {
                                entry.refill_left = c.refill;
                            }
                        }
                    }
                } else {
                    entry.charges = None;
                }
                if !was_ready && ready(entry) {
                    self.scratch.ready.push(entry.name.clone());
                    if cue_named(world, entity, ABILITY_READY) {
                        self.scratch.cues.push((ABILITY_READY, index));
                    }
                }
            }
            // Its reload slot's press.
            if let Some(c) = &ability.charges
                && c.reload.as_deref().is_some_and(&pressed)
            {
                reload_entry(&mut entry.charges, &mut entry.refill_left, c);
            }
            // Its bloom falls on a step with no run; its burst counts down.
            if dt > 0.0
                && let Some(state) = state_mut(&mut abilities.skills, &entry.name)
            {
                if !std::mem::take(&mut state.ran)
                    && let Some((_, _, recover)) = weapon.and_then(Weapon::bloom)
                {
                    state.bloom = (state.bloom - recover * dt).max(0.0);
                }
                if let Some(burst) = &mut state.burst {
                    burst.next -= dt;
                    if burst.next <= 0.0 {
                        self.scratch.bursts.push(entry.name.clone());
                    }
                }
            }
            match &ability.trigger {
                Trigger::Action(slot) => {
                    if pressed(slot) {
                        self.scratch.uses.push(entry.name.clone());
                    }
                }
                // A try each step held, its cooldown and charges refusing the
                // rest; the slot's going down and up cue when named. One that
                // asks its holder to move takes a press let go since as down,
                // and tries only on a step it goes.
                Trigger::Held(slot) | Trigger::HeldMoving(slot) => {
                    let moving = matches!(ability.trigger, Trigger::HeldMoving(_));
                    let down = held(slot) || (moving && pressed(slot));
                    let released = entry.held && !down;
                    if down != entry.held {
                        entry.held = down;
                        let event = if down { ABILITY_HELD } else { ABILITY_RELEASED };
                        if cue_named(world, entity, event) {
                            self.scratch.cues.push((event, index));
                        }
                    }
                    match weapon {
                        // A charge fires at the release, at the level its
                        // hold reached.
                        Some(weapon) if !moving && weapon.charged() => {
                            if down {
                                state_in(&mut abilities.skills, &entry.name).hold += dt;
                            } else if released
                                && let Some(state) = state_mut(&mut abilities.skills, &entry.name)
                            {
                                let hold = std::mem::take(&mut state.hold);
                                if let Some(level) = weapon.reached(hold) {
                                    state.release = Some(level);
                                    self.scratch.uses.push(entry.name.clone());
                                }
                            }
                        }
                        // A spin-up holds the first use until its time.
                        Some(weapon) if !moving && weapon.spin_up() > 0.0 => {
                            if down {
                                let state = state_in(&mut abilities.skills, &entry.name);
                                state.hold += dt;
                                if state.hold + HOLD_SLACK >= weapon.spin_up() {
                                    self.scratch.uses.push(entry.name.clone());
                                }
                            } else if let Some(state) =
                                state_mut(&mut abilities.skills, &entry.name)
                            {
                                state.hold = 0.0;
                            }
                        }
                        _ => {
                            if down && (!moving || goes(world, entity, dt)) {
                                self.scratch.uses.push(entry.name.clone());
                            }
                        }
                    }
                }
                Trigger::Interval(seconds) => {
                    if dt > 0.0 {
                        if entry.interval_left <= 0.0 {
                            entry.interval_left = *seconds;
                        }
                        entry.interval_left = count_down(entry.interval_left, dt);
                        if entry.interval_left <= 0.0 {
                            entry.interval_left = *seconds;
                            self.scratch.uses.push(entry.name.clone());
                        }
                    }
                }
                Trigger::Manual => {}
            }
        }
        // An idle weapon state goes, and an emptied side box with it.
        if let Some(skills) = abilities.skills.as_mut() {
            skills.weapons.retain(|(_, state)| !state.is_idle());
        }
        abilities.drop_empty_skills();
        *world.get_mut::<Abilities>(entity).unwrap() = abilities;
        if !self.scratch.ready.is_empty() {
            match world.get_resource_mut::<EventQueue<AbilityReady>>() {
                Some(queue) => {
                    for name in self.scratch.ready.drain(..) {
                        queue.send(AbilityReady { entity, name });
                    }
                }
                None => self.scratch.ready.clear(),
            }
        }
        if !self.scratch.cues.is_empty() {
            let at = point_of(world, entity).unwrap_or(Vec2::ZERO);
            for (event, entry) in self.scratch.cues.drain(..) {
                push_kit_cue(
                    world,
                    KitCue {
                        event,
                        entity,
                        at,
                        entry,
                        reason: 0,
                    },
                );
            }
        }
        // The step's uses, then a burst's later runs: the tick's use on the
        // step of its burst's last run is refused, one run a step.
        let uses = std::mem::take(&mut self.scratch.uses);
        for name in &uses {
            use_with(world, entity, name, &mut self.scratch);
        }
        self.scratch.uses = uses;
        let bursts = std::mem::take(&mut self.scratch.bursts);
        for name in &bursts {
            run_burst(world, entity, name, &mut self.scratch);
        }
        self.scratch.bursts = bursts;
    }
}

/// Registers the `abilities` data kind and scene component,
/// `EventQueue<AbilityUsed>`, `EventQueue<AbilityReady>`,
/// `EventQueue<Conducted>`, the saved chains
/// (`conductions`) and [`ABILITY_TICK`] in the intent phase after
/// [`ACTION_INPUT`](crate::ACTION_INPUT) and [`AIM`](crate::AIM) when they
/// are registered, so a trigger reads the step's intent and aim.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Plugin, Schedule, Stage, World};
/// use tungsten_kit::{ABILITY_TICK, AbilitiesPlugin};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// AbilitiesPlugin.build(&mut schedule, &mut world);
/// schedule.resolve().unwrap();
/// assert_eq!(schedule.stage_of(ABILITY_TICK), Some(Stage::FixedUpdate));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct AbilitiesPlugin;

impl Plugin for AbilitiesPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<Abilities>(world, "Abilities");
        world.register_saved::<Abilities>(ABILITIES);
        world.register_saved_with(DELIVERY, delivery_saved());
        describe_target(world);
        describe_cone(world);
        describe_abilities(world);
        describe_skills(world, SKILL, SKILL_BASES, SKILL_LINE);
        world.register_event::<AbilityUsed>();
        world.register_event::<AbilityReady>();
        world.register_event::<Conducted>();
        world.register_saved_resource_with(CONDUCTIONS, chains_saved());
        world.register_data_kind_with_assets(ABILITIES, |ability: &Ability, world: &World| {
            ability.check(world)
        });
        world.register_component_with_assets(
            ABILITIES,
            |def: &AbilitiesDef, world: &World| def.check(world),
            |def: AbilitiesDef, _: &SpawnContext<'_>| {
                let mut abilities = Abilities::new();
                for entry in def.0 {
                    let name = entry.ability.id().map(str::to_owned);
                    abilities.add(entry.ability);
                    let Some(name) = name else {
                        continue;
                    };
                    if let Some(level) = entry.level {
                        abilities.set_level(&name, level);
                    }
                    for id in &entry.supports {
                        abilities.link(&name, id);
                    }
                }
                (abilities,)
            },
        );
        let mut ticker = Ticker::default();
        schedule.add(
            Phase::Intent.stage(),
            Phase::Intent
                .join(system(ABILITY_TICK, move |world: &mut World| {
                    ticker.run(world);
                }))
                .after_if_present(ACTION_INPUT)
                .after_if_present(AIM),
        );
    }
}

/// The descriptions of `abilities`, its shapes and the `abilities` kind.
fn describe_abilities(world: &mut World) {
    describe(
        world,
        ComponentDescription::new(
            ABILITIES,
            "The abilities the entity owns, by name: an entry's ID, or `#<index>` for one written in place.",
        )
        .field(FieldDescription::new(
            "list",
            FieldType::List(Box::new(FieldType::Data(ABILITIES))),
            "the value itself: each an `abilities` entry's ID, an ability in place, or `{ id, level, supports }` with its skill's level from 1 to 40 and at most 8 `supports` IDs it links in order, each once; names unique; the load checks each, and each link's `supports` entry",
        ))
        .event("AbilityUsed")
        .event("AbilityReady")
        .event("Conducted")
        .genre(PLATFORMER)
        .genre(TOP_DOWN)
        .genre(RPG)
        .genre(SHOOTER)
        .genre(ARPG)
        .sample(r#"["wand"]"#)
        .roundtrip(round_trip::<AbilitiesDef>),
    );
    let empty = || FieldType::Object("{}");
    let shapes = [
        ComponentDescription::new(
            ABILITY,
            "What an entity can do: fired by a trigger, at a cost, with a cooldown and charges, at a target.",
        )
        .field(
            FieldDescription::new(
                "trigger",
                FieldType::Shape(ABILITY_TRIGGER),
                "what fires it",
            )
            .default(r#"{ "manual": {} }"#),
        )
        .field(
            FieldDescription::new(
                "cost",
                FieldType::Shape(ABILITY_COST),
                "a stat's base spent per use; a base below it refuses the use",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "cooldown",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "seconds between uses, counted at the entity's `cooldown_rate`",
            )
            .default("0.0"),
        )
        .field(
            FieldDescription::new(
                "charges",
                FieldType::Shape(ABILITY_CHARGES),
                "uses in hand, refilled by time",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "target",
                FieldType::Shape(ABILITY_TARGET),
                "what it aims at; the load checks a filter's tags",
            )
            .default(r#"{ "self": {} }"#),
        )
        .field(
            FieldDescription::new(
                "direction",
                FieldType::Enum(&["aim", "movement", "away"]),
                "the direction a use takes: `aim`, the default, left out, its aim's, else its intent's aim, and `movement` its intent's movement, else the aim's, for a `self` or `aim` target, a `nearest` or `random` target's use pointing at its target; `away` turns it round, from a `nearest` or `random` target's point to the entity or against an `aim` target's aim; the load refuses `away` with a `self` target, which has no point",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "payload",
                FieldType::List(Box::new(FieldType::Shape(ABILITY_PAYLOAD))),
                "what a use does, in order; at least one, or none beside a weapon's charge, whose levels hold the payloads",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "tags",
                FieldType::List(Box::new(FieldType::Tag)),
                "its context, `skill.*` by convention, which its sheet's lines and its hits read; the load checks each",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "skill",
                FieldType::Shape(SKILL),
                "a skill sheet, resolved at a use before the cost: its cost and cooldown replace the ability's, and each payload carries its snapshot to the hits",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "weapon",
                FieldType::Shape(WEAPON),
                "a bloom, a burst, a spin-up and charge levels, its state the entry's and unsaved",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "icon",
                FieldType::Text,
                "a manifest sprite ID a bar shows (`Abilities::icon`); the load checks it",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "clip",
                FieldType::Object(CLIPS_FORM),
                "a clip played once on the user's character animator after a use's payloads; the load checks each ID",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "blocked_by",
                FieldType::List(Box::new(FieldType::Tag)),
                "tags on its user, any of which refuses a use before anything else is asked or spent; the load checks each",
            )
            .default("null"),
        )
        .sample(r#"{ "target": { "aim": {} }, "payload": [{ "effect": "swift" }] }"#)
        .roundtrip(round_trip::<AbilityDef>),
        ComponentDescription::new(ABILITY_TRIGGER, "What fires an ability.")
            .one_of()
            .field(FieldDescription::new(
                "action",
                FieldType::Text,
                "an intent slot, used when pressed",
            ))
            .field(FieldDescription::new(
                "held",
                FieldType::Text,
                "an intent slot, tried each step it is held: its cooldown and charges gate the uses; a weapon's spin-up holds its first use, and a charge waits for the release",
            ))
            .field(FieldDescription::new(
                "held_moving",
                FieldType::Text,
                "an intent slot, as `held` but tried only on a step its holder goes: its intent moves it or its navigator is on its way, and it moves by itself at 10 px/s or more, so standing, a wall, a fall and a stalled path try nothing; a tap let go between two steps counts once; a weapon that spins up or charges needs `held`",
            ))
            .field(FieldDescription::new(
                "interval",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "seconds of game time between uses, at most once a step",
            ))
            .field(FieldDescription::new(
                "manual",
                empty(),
                "`use_ability` and the `ability` cue action alone",
            ))
            .sample(r#"{ "manual": {} }"#)
            .roundtrip(round_trip::<TriggerDef>),
        ComponentDescription::new(ABILITY_COST, "A stat's base spent per use.")
            .field(FieldDescription::new(
                "stat",
                FieldType::Text,
                "the stat, `[a-z][a-z0-9_]*`; an entity without it cannot use the ability",
            ))
            .field(FieldDescription::new(
                "amount",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "taken off the base",
            ))
            .field(
                FieldDescription::new(
                    "scale",
                    FieldType::Text,
                    "a stat whose value for the user multiplies the amount, at least 0; the amount for a user without it; none when left out",
                )
                .default("null"),
            )
            .sample(r#"{ "stat": "mana", "amount": 10 }"#)
            .roundtrip(round_trip::<CostDef>),
        ComponentDescription::new(ABILITY_CHARGES, "Uses in hand, a use taking one, time giving them back.")
            .field(FieldDescription::new(
                "max",
                FieldType::U32 {
                    min: Some(1),
                    max: None,
                },
                "the charges in hand at the start and at most",
            ))
            .field(FieldDescription::new(
                "refill",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "seconds of game time per charge back, or until all come back with `all`",
            ))
            .field(
                FieldDescription::new(
                    "all",
                    FieldType::Bool,
                    "every charge comes back together, `refill` seconds after the last runs out",
                )
                .default("false"),
            )
            .field(
                FieldDescription::new(
                    "reload",
                    FieldType::Text,
                    "an intent slot whose press empties the magazine and starts its refill, as when its last charge is spent; a full or reloading magazine ignores it; the load needs `all`",
                )
                .default("null"),
            )
            .sample(r#"{ "max": 3, "refill": 1.5 }"#)
            .roundtrip(round_trip::<ChargesDef>),
        ComponentDescription::new(ABILITY_TARGET, "What an ability aims at.")
            .one_of()
            .field(FieldDescription::new(
                "self",
                empty(),
                "the entity itself, in the direction its aim or its intent gives when either does",
            ))
            .field(FieldDescription::new(
                "aim",
                empty(),
                "the entity itself, in the direction its aim or its intent gives; no direction, no use",
            ))
            .field(FieldDescription::new(
                "nearest",
                FieldType::Shape(NEAREST_SHAPE),
                "the nearest live entity whose tags pass the filter, within the range",
            ))
            .field(FieldDescription::new(
                "random",
                FieldType::Shape(NEAREST_SHAPE),
                "one of the live entities whose tags pass the filter, within the range, from the kit's random stream",
            ))
            .sample(r#"{ "self": {} }"#)
            .roundtrip(round_trip::<TargetDef>),
        ComponentDescription::new(ABILITY_PAYLOAD, "One thing a use does.")
            .one_of()
            .field(FieldDescription::new(
                "spawn",
                FieldType::Shape(SPAWN_PAYLOAD),
                "a prefab spawned from the entity",
            ))
            .field(FieldDescription::new(
                "volley",
                FieldType::Shape(VOLLEY_PAYLOAD),
                "a pattern of rounds spawned in one run, fanned across an arc or ringed, spun each run or fixed at a world angle",
            ))
            .field(FieldDescription::new(
                "effect",
                FieldType::Data(EFFECTS),
                "an effect queued on the target from the entity; the load checks it",
            ))
            .field(FieldDescription::new(
                "impulse",
                FieldType::F32 {
                    min: Bound::Open,
                    max: Bound::Open,
                },
                "world pixels per second the entity is pushed along the direction, through its knockback; a negative value pushes it against the direction, a recoil",
            ))
            .field(FieldDescription::new(
                "hitbox",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "seconds the entity's own hitbox is armed for",
            ))
            .field(FieldDescription::new(
                "cone",
                FieldType::Shape(CONE_PAYLOAD),
                "rays fanned about the direction from the entity's centre, hitting and pushing what they meet, at once or as a widening front",
            ))
            .field(FieldDescription::new(
                "conduct",
                FieldType::Shape(CONDUCT_PAYLOAD),
                "a strike on the target jumping on one receiver a step, weaker each jump; for a `nearest` or `random` target, which the load checks",
            ))
            .field(FieldDescription::new(
                "place",
                FieldType::Shape(PLACE_PAYLOAD),
                "a prefab set down by its centre at the aim's point, refused before anything is spent with no point, no room or at its cap",
            ))
            .sample(r#"{ "impulse": 600 }"#)
            .roundtrip(round_trip::<PayloadDef>),
        ComponentDescription::new(
            PLACE_PAYLOAD,
            "A prefab set down by its centre at the aim's point, a `nearest` or `random` target's centre or the entity's `aim` point, from the entity; refused before anything is spent with no point or one past the range (`no_target`), its body there meeting a solid tile or a body that is not dynamic, the entity's own aside (`no_room`), or its cap refusing it, the use's earlier spawns and places counted (`capped`).",
        )
        .field(FieldDescription::new(
            "prefab",
            FieldType::Prefab,
            "the manifest prefab; the load checks the ID",
        ))
        .field(
            FieldDescription::new(
                "range",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "world pixels from the entity's centre; any distance when left out",
            )
            .default("null"),
        )
        .sample(r#"{ "prefab": "salt" }"#)
        .roundtrip(round_trip::<PlaceDef>),
        ComponentDescription::new(SPAWN_PAYLOAD, "A prefab spawned from the entity at its point.")
            .field(FieldDescription::new(
                "prefab",
                FieldType::Prefab,
                "the manifest prefab; the load checks the ID, that it holds a `linear_motion` with a speed, and a dynamic `rigid_body` or a `linear_motion` with a lob",
            ))
            .field(
                FieldDescription::new(
                    "speed",
                    FieldType::F32 {
                        min: Bound::Inclusive(0.0),
                        max: Bound::Open,
                    },
                    "world pixels per second along the direction, as its `linear_motion`'s velocity, its acceleration kept; 0 leaves the prefab's own",
                )
                .default("0.0"),
            )
            .field(
                FieldDescription::new(
                    "offset",
                    FieldType::F32 {
                        min: Bound::Open,
                        max: Bound::Open,
                    },
                    "world pixels from the entity's point along the direction",
                )
                .default("0.0"),
            )
            .field(
                FieldDescription::new(
                    "centred",
                    FieldType::Bool,
                    "the prefab's centre, its `rigid_body`'s offset, else a bodiless one's hurtbox, hitbox, pickup or projectile shape offset, else its sprite's drawn centre, on the entity's centre plus the offset, rather than its point on the entity's point",
                )
                .default("false"),
            )
            .field(
                FieldDescription::new(
                    "lob",
                    FieldType::Shape(LOB),
                    "in place of a `speed`: the launch that lands it on the aim's point, a `nearest` or `random` target's (its centre when centred), else the entity's `aim` point; a use with none is refused before anything is spent",
                )
                .default("null"),
            )
            .sample(r#"{ "prefab": "bolt" }"#)
            .roundtrip(spawn_round_trip),
        describe_volley(),
        ComponentDescription::new(
            LOB,
            "A spawn's launch onto the aim's point, by its prefab's body: a dynamic body's velocity under gravity times its `gravity_scale`, else its `linear_motion`'s under that motion's acceleration.",
        )
        .field(FieldDescription::new(
            "speed",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "world pixels per second over the ground: the flight lasts the distance over it",
        ))
        .field(FieldDescription::new(
            "time",
            FieldType::Object("[min, max]"),
            "the flight's least and greatest seconds, finite, 0 < min <= max; rounded to whole fixed steps",
        ))
        .sample(r#"{ "speed": 600, "time": [0.3, 1.2] }"#)
        .roundtrip(round_trip::<LobDef>),
        ComponentDescription::new(
            CONDUCT_PAYLOAD,
            "A strike on the use's target that jumps on, one receiver a step, from its last receiver to the nearest live receiver within reach, not yet struck, weaker each jump, each jump sending `Conducted`; an immune or stopping receiver ends it unstruck, or struck with `stop_struck`; each strike a blast's hit, in its context, its preparation run before its crit.",
        )
        .field(FieldDescription::new(
            "damage",
            FieldType::F32 {
                min: Bound::Inclusive(0.0),
                max: Bound::Open,
            },
            "the first strike's damage, a request from the user at the receiver's centre, on a receiver with live health alone",
        ))
        .field(
            FieldDescription::new(
                "tags",
                FieldType::List(Box::new(FieldType::Tag)),
                "the damage's types; a receiver whose `resist` factor for them is 0 ends it; the load checks each",
            )
            .default("[]"),
        )
        .field(FieldDescription::new(
            "reach",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "world pixels a jump spans, centre to centre",
        ))
        .field(
            FieldDescription::new(
                "keep",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Inclusive(1.0),
                },
                "the share of its damage each jump keeps",
            )
            .default("0.7"),
        )
        .field(
            FieldDescription::new(
                "jumps",
                FieldType::U32 {
                    min: None,
                    max: None,
                },
                "the most jumps after the first strike",
            )
            .default("6"),
        )
        .field(FieldDescription::new(
            "receivers",
            FieldType::Filter,
            "what it jumps to, by tags; names an `all` or an `any` tag; the load checks its tags",
        ))
        .field(
            FieldDescription::new(
                "stop",
                FieldType::Filter,
                "a receiver whose tags pass it ends the chain unstruck; none by default",
            )
            .default("{}"),
        )
        .field(
            FieldDescription::new(
                "context",
                FieldType::List(Box::new(FieldType::Tag)),
                "the strikes' context tags (`hit.spell`), which the receivers' scoped resistances and lines read; the load checks each",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "prepare",
                FieldType::Text,
                "the game's hit preparation run on each strike before its crit, `[a-z][a-z0-9_]*`; the load checks a preparation holds it; none when left out",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "stop_struck",
                FieldType::Bool,
                "an immune or stopping receiver takes its strike, then ends the chain",
            )
            .default("false"),
        )
        .field(
            FieldDescription::new(
                "past_gone",
                FieldType::Bool,
                "with its last receiver gone or despawning, the chain jumps on from that receiver's centre at its strike, rather than ending",
            )
            .default("false"),
        )
        .sample(r#"{ "damage": 30, "reach": 256, "receivers": { "all": ["conductive"] } }"#)
        .roundtrip(round_trip::<ConductDef>),
    ];
    for shape in shapes.into_iter().chain(describe_weapon()) {
        describe_shape(world, shape);
    }
    describe_kind(
        world,
        ABILITIES,
        "An `ability`: what an entity's `abilities` list owns, a trigger or the `ability` cue action uses.",
    );
}

impl Inspectable for Abilities {
    /// Each ability in a line: its name, its cooldown and its charges.
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        self.entries
            .iter()
            .map(|entry| {
                let mut line = entry.name.clone();
                if entry.cooldown_left > 0.0 {
                    let _ = write!(line, ", {:.2} s", entry.cooldown_left);
                } else {
                    line.push_str(", ready");
                }
                if let Some(charges) = entry.charges {
                    let _ = write!(line, ", {charges} charges");
                }
                ("ability", line)
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "../tests/ability.rs"]
mod tests;
