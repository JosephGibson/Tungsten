//! Volleys: the `volley` payload, a pattern of rounds one run of a use
//! spawns from its user, fanned across an arc or ringed, turned each run by
//! a spin or centred at a fixed world angle, with a random spread, a
//! pierce, a chain and a fork; and the counts a skill's sheet sets for it
//! (redo 8.2's third plan: P8-13's pattern payload and the ARPG design's
//! PA-14 and PA-15). A run's rounds fly as a family
//! ([`overlap::family`](crate::overlap::family)).

use glam::Vec2;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tungsten_core::{
    CommandBuffer, ComponentRegistry, Entity, MissingAsset, PrefabRegistry, PreparedComponent,
    SpawnContext, Transform, World,
};

use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, round_trip,
};
use crate::foundation::rng::KitRng;
use crate::foundation::source::on_floor_of;
use crate::foundation::stats::Stats;
use crate::foundation::trace::{TraceKind, trace};
use crate::foundation::{finite, non_negative, positive};
use crate::intent::ability::{ABILITY, LINEAR_MOTION, NO_COMMANDS, NO_PREFAB, skip};
use crate::intent::sheet::{Delivery, Sheet};
use crate::lifecycle::cap::admit;
use crate::motion::drive::{centre_of, prefab_centre, prefab_motion};
use crate::motion::linear::LinearMotion;
use crate::overlap::family::{self, FAMILY_BOUND, Lineage};

/// The `volley` payload's shape.
pub(crate) const VOLLEY_PAYLOAD: &str = "volley_payload";
/// The scene component a volley's pierce replaces on its rounds.
const PROJECTILE: &str = "projectile";
/// The most rounds a volley's run spawns.
const MAX_COUNT: u32 = 256;
/// The greatest pierce a volley gives its rounds.
const MAX_PIERCE: u32 = 255;
/// The most new targets a volley's rounds chain to.
const MAX_CHAIN: u32 = 16;
/// The most times a volley's rounds fork.
const MAX_FORK: u32 = 3;
/// World pixels a chain looks for its next target within, by default.
const CHAIN_RANGE: f32 = 240.0;
/// Degrees either side of a forking round's heading its children fly, by
/// default.
const FORK_ANGLE: f32 = 30.0;

/// A volley payload (P8-13's pattern payload): `count` rounds of a prefab
/// spawned in one run of a use, each with its centre on the user's centre
/// ([`centre_of`](crate::centre_of)) plus `offset` along its own direction,
/// its [`LinearMotion`]'s velocity `speed` along that direction, the
/// prefab's acceleration kept (0 leaves the prefab's own motion). The
/// rounds sit evenly across `arc` degrees centred on the use's direction,
/// the `i`-th at `−arc/2 + i·arc/(count−1)`, or at an arc of 360 ring
/// `360/count` apart, the first on the direction; each run turns the
/// pattern `spin` degrees further than the run before; a `fixed` angle in
/// degrees (0 right, 90 down, as an [`Orbit`](crate::Orbit)'s) centres it
/// in the world instead, so it needs no direction; `spread` turns each
/// round by one draw from the kit's random stream within that many degrees
/// either side, none at 0; and `pierce` replaces the rounds' projectile's.
/// Each round takes its cap's leave, a refused round skipped, and carries
/// the use's [`Delivery`](crate::Delivery). A skill's sheet sets the counts:
/// [`Stats::PROJECTILE_COUNT`] from `count`, [`Stats::PIERCE`] from
/// `pierce`, else 0, [`Stats::CHAIN`] from `chain` and [`Stats::FORK`] from
/// `fork`, each with its lines at the use, clamped to 1–32, 0–16, 0–16 and
/// 0–3 and floored, the pierce then every round's.
///
/// A run's rounds of a skill, or of a volley that chains or forks, fly as a
/// family: between them, with the children they fork, they strike a target
/// once. Past each strike a family round with pierce left passes, its hits
/// marked `delivery.pierced` from then on; else with a fork left it ends
/// there and two children of its prefab fly from its point `fork_angle`
/// either side of its heading at its speed, a fork fewer, its chains kept
/// and no pierce, its state tags kept and marked `delivery.forked`; else
/// with a chain left it turns to the nearest target within `chain_range`
/// its hitbox would strike that the family has not struck and no other
/// round of it has claimed (ties by entity ID), a chain fewer, marked
/// `delivery.chained`; else, or with nothing in range, it ends. A family
/// holds at most 64 rounds alive, those queued counted, and a fork past
/// that ends its parent without children, traced; families are unsaved, so
/// a restored round hits as a plain one. Rounds of a plain volley each
/// strike.
///
/// Data form, the `volley` payload: `{ "prefab": "pellet", "speed": 520,
/// "offset": 10, "count": 8, "arc": 20, "spread": 4, "spin": 0, "fixed":
/// 90, "pierce": 1, "chain": 2, "fork": 0, "chain_range": 240,
/// "fork_angle": 30 }`, `prefab` needed: `count` 1 to 256 (1 by default),
/// at most 64 with a chain or a fork, `arc` 0 to 360, `spread` at least 0,
/// `chain` 0 to 16, `fork` 0 to 3, `chain_range` above 0 (240 by default),
/// `fork_angle` above 0 to 90 (30 by default), `speed`, `offset`, `spin`,
/// `chain` and `fork` 0 and `fixed` and `pierce` none by default; the load
/// checks the prefab, its `linear_motion` with a speed and its
/// `projectile` with a pierce.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Ability, Payload, Volley};
///
/// let fan = Volley::new("pellet").with_speed(520.0).with_count(8).with_arc(20.0).with_spread(4.0);
/// assert_eq!((fan.count(), fan.arc(), fan.spread()), (8, 20.0, 4.0));
/// let scatter = Ability::new().with_payload(Payload::Volley(Box::new(fan)));
/// let data = serde_json::to_value(&scatter).unwrap();
/// assert_eq!(data["payload"][0]["volley"]["count"], 8);
/// let ring = Volley::new("shard").with_count(12).with_arc(360.0).fixed_at(0.0).with_spin(15.0);
/// assert_eq!((ring.fixed(), ring.spin()), (Some(0.0), 15.0));
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Volley {
    pub(crate) prefab: String,
    pub(crate) speed: f32,
    pub(crate) offset: f32,
    pub(crate) count: u32,
    pub(crate) arc: f32,
    pub(crate) spread: f32,
    pub(crate) spin: f32,
    pub(crate) fixed: Option<f32>,
    pub(crate) pierce: Option<u32>,
    pub(crate) chain: u32,
    pub(crate) fork: u32,
    pub(crate) chain_range: f32,
    pub(crate) fork_angle: f32,
}

impl Volley {
    /// One round of `prefab` along the direction, from the user's centre,
    /// with the prefab's own motion.
    #[must_use]
    pub fn new(prefab: impl Into<String>) -> Self {
        Self {
            prefab: prefab.into(),
            speed: 0.0,
            offset: 0.0,
            count: 1,
            arc: 0.0,
            spread: 0.0,
            spin: 0.0,
            fixed: None,
            pierce: None,
            chain: 0,
            fork: 0,
            chain_range: CHAIN_RANGE,
            fork_angle: FORK_ANGLE,
        }
    }

    /// The volley, its rounds' velocity `speed` world pixels per second
    /// along their directions; the prefab then holds a `linear_motion`.
    ///
    /// # Panics
    ///
    /// When `speed` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_speed(mut self, speed: f32) -> Self {
        assert!(
            speed.is_finite() && speed >= 0.0,
            "Volley::with_speed: must be finite and >= 0 (got {speed})"
        );
        self.speed = speed;
        self
    }

    /// The volley, each round `offset` world pixels from the user's centre
    /// along its direction.
    ///
    /// # Panics
    ///
    /// When `offset` is not finite.
    #[must_use]
    #[track_caller]
    pub fn with_offset(mut self, offset: f32) -> Self {
        assert!(
            offset.is_finite(),
            "Volley::with_offset: must be finite (got {offset})"
        );
        self.offset = offset;
        self
    }

    /// The volley, `count` rounds a run.
    ///
    /// # Panics
    ///
    /// When `count` is outside `1..=256`, or above 64 for a volley that
    /// chains or forks.
    #[must_use]
    #[track_caller]
    pub fn with_count(mut self, count: u32) -> Self {
        assert!(
            (1..=MAX_COUNT).contains(&count),
            "Volley::with_count: {count} is not in 1..=256"
        );
        self.count = count;
        self.assert_family("Volley::with_count");
        self
    }

    /// The volley, its rounds across `degrees` centred on the direction, or
    /// ringed at 360.
    ///
    /// # Panics
    ///
    /// When `degrees` is not in `[0, 360]`.
    #[must_use]
    #[track_caller]
    pub fn with_arc(mut self, degrees: f32) -> Self {
        assert!(
            (0.0..=360.0).contains(&degrees),
            "Volley::with_arc: {degrees} is not in [0, 360]"
        );
        self.arc = degrees;
        self
    }

    /// The volley, each round turned by a draw within `degrees` either
    /// side.
    ///
    /// # Panics
    ///
    /// When `degrees` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_spread(mut self, degrees: f32) -> Self {
        assert!(
            degrees.is_finite() && degrees >= 0.0,
            "Volley::with_spread: must be finite and >= 0 (got {degrees})"
        );
        self.spread = degrees;
        self
    }

    /// The volley, its pattern turned `degrees` further each run.
    ///
    /// # Panics
    ///
    /// When `degrees` is not finite.
    #[must_use]
    #[track_caller]
    pub fn with_spin(mut self, degrees: f32) -> Self {
        assert!(
            degrees.is_finite(),
            "Volley::with_spin: must be finite (got {degrees})"
        );
        self.spin = degrees;
        self
    }

    /// The volley, its pattern centred at the world angle `degrees`, 0
    /// right and 90 down, rather than on the use's direction.
    ///
    /// # Panics
    ///
    /// When `degrees` is not finite.
    #[must_use]
    #[track_caller]
    pub fn fixed_at(mut self, degrees: f32) -> Self {
        assert!(
            degrees.is_finite(),
            "Volley::fixed_at: must be finite (got {degrees})"
        );
        self.fixed = Some(degrees);
        self
    }

    /// The volley, its rounds passing `targets` targets, over the prefab's
    /// pierce; the prefab then holds a `projectile`.
    ///
    /// # Panics
    ///
    /// When `targets` is above 255.
    #[must_use]
    #[track_caller]
    pub fn with_pierce(mut self, targets: u32) -> Self {
        assert!(
            targets <= MAX_PIERCE,
            "Volley::with_pierce: {targets} is above 255"
        );
        self.pierce = Some(targets);
        self
    }

    /// The volley, each round turning to `targets` new targets in turn, one
    /// after each strike past its pierce and its forks.
    ///
    /// # Panics
    ///
    /// When `targets` is above 16, or the volley's count above 64 with a
    /// chain.
    #[must_use]
    #[track_caller]
    pub fn with_chain(mut self, targets: u32) -> Self {
        assert!(
            targets <= MAX_CHAIN,
            "Volley::with_chain: {targets} is above 16"
        );
        self.chain = targets;
        self.assert_family("Volley::with_chain");
        self
    }

    /// The volley, each round splitting in two up to `times` times, once a
    /// strike is past its pierce.
    ///
    /// # Panics
    ///
    /// When `times` is above 3, or the volley's count above 64 with a fork.
    #[must_use]
    #[track_caller]
    pub fn with_fork(mut self, times: u32) -> Self {
        assert!(times <= MAX_FORK, "Volley::with_fork: {times} is above 3");
        self.fork = times;
        self.assert_family("Volley::with_fork");
        self
    }

    /// The volley, its chains looking for their next target within `pixels`
    /// world pixels.
    ///
    /// # Panics
    ///
    /// When `pixels` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_chain_range(mut self, pixels: f32) -> Self {
        assert!(
            pixels.is_finite() && pixels > 0.0,
            "Volley::with_chain_range: must be finite and > 0 (got {pixels})"
        );
        self.chain_range = pixels;
        self
    }

    /// The volley, a forking round's children flying `degrees` either side
    /// of its heading.
    ///
    /// # Panics
    ///
    /// When `degrees` is not in `(0, 90]`.
    #[must_use]
    #[track_caller]
    pub fn with_fork_angle(mut self, degrees: f32) -> Self {
        assert!(
            degrees > 0.0 && degrees <= 90.0,
            "Volley::with_fork_angle: {degrees} is not in (0, 90]"
        );
        self.fork_angle = degrees;
        self
    }

    /// The manifest prefab ID of its rounds.
    #[must_use]
    pub fn prefab(&self) -> &str {
        &self.prefab
    }

    /// World pixels per second along each round's direction; 0 leaves the
    /// prefab's own motion.
    #[must_use]
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// World pixels from the user's centre along each round's direction.
    #[must_use]
    pub fn offset(&self) -> f32 {
        self.offset
    }

    /// The rounds a run spawns, without a sheet.
    #[must_use]
    pub fn count(&self) -> u32 {
        self.count
    }

    /// Degrees its rounds sit across.
    #[must_use]
    pub fn arc(&self) -> f32 {
        self.arc
    }

    /// Degrees either side a round's draw turns it.
    #[must_use]
    pub fn spread(&self) -> f32 {
        self.spread
    }

    /// Degrees its pattern turns each run.
    #[must_use]
    pub fn spin(&self) -> f32 {
        self.spin
    }

    /// The world angle its pattern is centred at, when fixed.
    #[must_use]
    pub fn fixed(&self) -> Option<f32> {
        self.fixed
    }

    /// The pierce its rounds take over the prefab's, when set.
    #[must_use]
    pub fn pierce(&self) -> Option<u32> {
        self.pierce
    }

    /// The new targets each round chains to, without a sheet.
    #[must_use]
    pub fn chain(&self) -> u32 {
        self.chain
    }

    /// The times each round forks, without a sheet.
    #[must_use]
    pub fn fork(&self) -> u32 {
        self.fork
    }

    /// World pixels a chain looks for its next target within.
    #[must_use]
    pub fn chain_range(&self) -> f32 {
        self.chain_range
    }

    /// Degrees either side of a forking round's heading its children fly.
    #[must_use]
    pub fn fork_angle(&self) -> f32 {
        self.fork_angle
    }

    /// Whether its rounds fly as a family without a sheet: it chains or
    /// forks.
    pub(crate) fn lineal(&self) -> bool {
        self.chain > 0 || self.fork > 0
    }

    /// Panics, as `by`, when it chains or forks with more than a family's
    /// 64 rounds.
    #[track_caller]
    fn assert_family(&self, by: &str) {
        assert!(
            !self.lineal() || self.count <= FAMILY_BOUND,
            "{by}: a volley that chains or forks spawns at most 64 rounds (got {})",
            self.count
        );
    }

    /// Whether a use needs a direction for it: unless fixed.
    pub(crate) fn needs_direction(&self) -> bool {
        self.fixed.is_none()
    }

    /// The load's check: the prefab, with a `linear_motion` for a speed
    /// and a `projectile` for a pierce.
    pub(crate) fn check(&self, world: &World, field: &str) -> Result<(), MissingAsset> {
        let field = format!("{field}.prefab");
        world.check_prefab_id(&field, &self.prefab)?;
        let holds = |component: &str| {
            world
                .get_resource::<PrefabRegistry>()
                .and_then(|prefabs| prefabs.get(&self.prefab))
                .is_some_and(|data| data.components.contains_key(component))
        };
        if self.speed > 0.0 && !holds(LINEAR_MOTION) {
            return Err(MissingAsset::new(
                field,
                "prefab with a `linear_motion`, for a volley with a speed",
                &self.prefab,
            ));
        }
        if self.pierce.is_some() && !holds(PROJECTILE) {
            return Err(MissingAsset::new(
                field,
                "prefab with a `projectile`, for a volley with a pierce",
                &self.prefab,
            ));
        }
        Ok(())
    }
}

/// A volley as data writes it: every field but `fixed` and `pierce`, which
/// are left out when none.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "VolleyFields")]
pub(crate) struct VolleyDef {
    prefab: String,
    speed: f32,
    offset: f32,
    count: u32,
    arc: f32,
    spread: f32,
    spin: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    fixed: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pierce: Option<u32>,
    chain: u32,
    fork: u32,
    chain_range: f32,
    fork_angle: f32,
}

/// A volley's fields, before they are checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VolleyFields {
    prefab: String,
    #[serde(default, deserialize_with = "non_negative")]
    speed: f32,
    #[serde(default, deserialize_with = "finite")]
    offset: f32,
    #[serde(default = "one")]
    count: u32,
    #[serde(default, deserialize_with = "finite")]
    arc: f32,
    #[serde(default, deserialize_with = "non_negative")]
    spread: f32,
    #[serde(default, deserialize_with = "finite")]
    spin: f32,
    #[serde(default)]
    fixed: Option<f32>,
    #[serde(default)]
    pierce: Option<u32>,
    #[serde(default)]
    chain: u32,
    #[serde(default)]
    fork: u32,
    #[serde(default = "chain_range", deserialize_with = "positive")]
    chain_range: f32,
    #[serde(default = "fork_angle", deserialize_with = "finite")]
    fork_angle: f32,
}

fn one() -> u32 {
    1
}

fn chain_range() -> f32 {
    CHAIN_RANGE
}

fn fork_angle() -> f32 {
    FORK_ANGLE
}

impl TryFrom<VolleyFields> for VolleyDef {
    type Error = String;

    fn try_from(fields: VolleyFields) -> Result<Self, Self::Error> {
        if !(1..=MAX_COUNT).contains(&fields.count) {
            return Err(format!("count: {} is not in 1..=256", fields.count));
        }
        if !(0.0..=360.0).contains(&fields.arc) {
            return Err(format!("arc: {} is not in [0, 360]", fields.arc));
        }
        if let Some(fixed) = fields.fixed
            && !fixed.is_finite()
        {
            return Err(format!("fixed: must be finite (got {fixed})"));
        }
        if let Some(pierce) = fields.pierce
            && pierce > MAX_PIERCE
        {
            return Err(format!("pierce: {pierce} is above 255"));
        }
        if fields.chain > MAX_CHAIN {
            return Err(format!("chain: {} is above 16", fields.chain));
        }
        if fields.fork > MAX_FORK {
            return Err(format!("fork: {} is above 3", fields.fork));
        }
        if !(fields.fork_angle > 0.0 && fields.fork_angle <= 90.0) {
            return Err(format!(
                "fork_angle: {} is not in (0, 90]",
                fields.fork_angle
            ));
        }
        if (fields.chain > 0 || fields.fork > 0) && fields.count > FAMILY_BOUND {
            return Err(format!(
                "count: a volley that chains or forks spawns at most 64 rounds, its family's bound (got {})",
                fields.count
            ));
        }
        Ok(Self {
            prefab: fields.prefab,
            speed: fields.speed,
            offset: fields.offset,
            count: fields.count,
            arc: fields.arc,
            spread: fields.spread,
            spin: fields.spin,
            fixed: fields.fixed,
            pierce: fields.pierce,
            chain: fields.chain,
            fork: fields.fork,
            chain_range: fields.chain_range,
            fork_angle: fields.fork_angle,
        })
    }
}

impl From<VolleyDef> for Volley {
    fn from(def: VolleyDef) -> Self {
        Self {
            prefab: def.prefab,
            speed: def.speed,
            offset: def.offset,
            count: def.count,
            arc: def.arc,
            spread: def.spread,
            spin: def.spin,
            fixed: def.fixed,
            pierce: def.pierce,
            chain: def.chain,
            fork: def.fork,
            chain_range: def.chain_range,
            fork_angle: def.fork_angle,
        }
    }
}

impl From<Volley> for VolleyDef {
    fn from(volley: Volley) -> Self {
        Self {
            prefab: volley.prefab,
            speed: volley.speed,
            offset: volley.offset,
            count: volley.count,
            arc: volley.arc,
            spread: volley.spread,
            spin: volley.spin,
            fixed: volley.fixed,
            pierce: volley.pierce,
            chain: volley.chain,
            fork: volley.fork,
            chain_range: volley.chain_range,
            fork_angle: volley.fork_angle,
        }
    }
}

/// The `volley` payload's description.
pub(crate) fn describe_volley() -> ComponentDescription {
    let degrees = |min: Bound, max: Bound| FieldType::F32 { min, max };
    ComponentDescription::new(
        VOLLEY_PAYLOAD,
        "A pattern of rounds a run of a use spawns, each with its centre on the user's centre plus the offset along its own direction: evenly across the arc about the direction, or ringed at 360; turned each run by the spin, or centred at a fixed world angle; each turned by a draw within the spread; each taking its cap's leave and carrying the use's delivery. A skill's sheet sets the count from `projectile_count` (1 to 32), every round's pierce from `pierce` (0 to 16), its chain from `chain` (0 to 16) and its fork from `fork` (0 to 3), each from the volley's value with its lines, floored. A skill's rounds, or a chaining or forking volley's, fly as a family that strikes a target once, at most 64 alive: past each strike a round passes while it has pierce, else forks while it has forks, else chains while it has chains and a target in range, else ends.",
    )
    .field(FieldDescription::new(
        "prefab",
        FieldType::Prefab,
        "the manifest prefab of each round; the load checks the ID, a `linear_motion` on it with a speed and a `projectile` with a pierce",
    ))
    .field(
        FieldDescription::new(
            "speed",
            FieldType::F32 {
                min: Bound::Inclusive(0.0),
                max: Bound::Open,
            },
            "world pixels per second along each round's direction, as its `linear_motion`'s velocity, its acceleration kept; 0 leaves the prefab's own",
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
            "world pixels from the user's centre along each round's direction",
        )
        .default("0.0"),
    )
    .field(
        FieldDescription::new(
            "count",
            FieldType::U32 {
                min: Some(1),
                max: Some(MAX_COUNT),
            },
            "the rounds a run spawns; a sheet's `projectile_count` starts from it",
        )
        .default("1"),
    )
    .field(
        FieldDescription::new(
            "arc",
            degrees(Bound::Inclusive(0.0), Bound::Inclusive(360.0)),
            "degrees the rounds sit evenly across, centred on the direction, the `i`-th at `−arc/2 + i·arc/(count−1)`; at 360 they ring `360/count` apart, the first on the direction",
        )
        .default("0.0"),
    )
    .field(
        FieldDescription::new(
            "spread",
            degrees(Bound::Inclusive(0.0), Bound::Open),
            "degrees either side each round turns by one draw from the kit's random stream; none at 0",
        )
        .default("0.0"),
    )
    .field(
        FieldDescription::new(
            "spin",
            degrees(Bound::Open, Bound::Open),
            "degrees the pattern turns further each run: the entry's runs so far times it, counted unsaved",
        )
        .default("0.0"),
    )
    .field(
        FieldDescription::new(
            "fixed",
            degrees(Bound::Open, Bound::Open),
            "the world angle in degrees the pattern is centred at, 0 right and 90 down, so the use needs no direction; the use's direction when left out",
        )
        .default("null"),
    )
    .field(
        FieldDescription::new(
            "pierce",
            FieldType::U32 {
                min: None,
                max: Some(MAX_PIERCE),
            },
            "the targets each round passes, over its prefab's `projectile`'s; a sheet's `pierce` starts from it, else from 0; the prefab's when left out",
        )
        .default("null"),
    )
    .field(
        FieldDescription::new(
            "chain",
            FieldType::U32 {
                min: None,
                max: Some(MAX_CHAIN),
            },
            "the new targets each round turns to in turn, one after each strike past its pierce and its forks: the nearest within `chain_range` its hitbox would strike that its family has not struck and no other round of it claimed, its hits `delivery.chained` from then on; a sheet's `chain` starts from it; with a fork, at most 64 rounds",
        )
        .default("0"),
    )
    .field(
        FieldDescription::new(
            "fork",
            FieldType::U32 {
                min: None,
                max: Some(MAX_FORK),
            },
            "the times each round splits once a strike is past its pierce: it ends there and two children of its prefab fly from it `fork_angle` either side of its heading at its speed, a fork fewer, its chains kept, no pierce, its state tags kept and `delivery.forked`; a fork past the family's 64 rounds alive ends it without children; a sheet's `fork` starts from it",
        )
        .default("0"),
    )
    .field(
        FieldDescription::new(
            "chain_range",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "world pixels from a chaining round a target may be",
        )
        .default("240.0"),
    )
    .field(
        FieldDescription::new(
            "fork_angle",
            degrees(Bound::Exclusive(0.0), Bound::Inclusive(90.0)),
            "degrees either side of a forking round's heading its children fly",
        )
        .default("30.0"),
    )
    .sample(r#"{ "prefab": "bolt", "count": 3, "arc": 30 }"#)
    .roundtrip(round_trip::<VolleyDef>)
}

/// One run of a use, as its volleys read it.
pub(crate) struct Run<'a> {
    /// The user.
    pub(crate) user: Entity,
    /// The user's point.
    pub(crate) at: Vec2,
    /// The use's direction, when it has one.
    pub(crate) direction: Option<Vec2>,
    /// The use's sheet, for a skill.
    pub(crate) sheet: Option<&'a Sheet>,
    /// The runs of the entry's payload list before this one.
    pub(crate) runs: u32,
    /// Degrees its weapon's bloom widens the spread by.
    pub(crate) bloom: f32,
}

/// The rounds a run of `volley` spawns: its count, or with a sheet its
/// `projectile_count`.
pub(crate) fn rounds(volley: &Volley, sheet: Option<&Sheet>) -> u32 {
    match sheet {
        Some(sheet) => sheet.count(Stats::PROJECTILE_COUNT, volley.count),
        None => volley.count,
    }
}

/// The pierce a run's rounds take: with a sheet its `pierce`, from the
/// volley's, else 0; else the volley's, when set.
fn pierce_of(volley: &Volley, sheet: Option<&Sheet>) -> Option<u32> {
    match sheet {
        Some(sheet) => Some(sheet.count(Stats::PIERCE, volley.pierce.unwrap_or(0))),
        None => volley.pierce,
    }
}

/// The turn in degrees of the `i`-th of `count` rounds about the pattern's
/// centre: evenly across `arc`, or ringed at 360.
pub(crate) fn round_turn(arc: f32, count: u32, i: u32) -> f32 {
    if count <= 1 {
        0.0
    } else if arc >= 360.0 {
        i as f32 * 360.0 / count as f32
    } else {
        -arc / 2.0 + i as f32 * arc / (count - 1) as f32
    }
}

/// The turn in degrees `spin` gives the run after `runs` runs, within a
/// turn, counted in `f64` so a long run keeps its step.
pub(crate) fn spin_turn(spin: f32, runs: u32) -> f32 {
    if spin == 0.0 {
        return 0.0;
    }
    ((f64::from(spin) * f64::from(runs)) % 360.0) as f32
}

/// `direction` turned by `degrees`, y down: exact at 0.
pub(crate) fn turned(direction: Vec2, degrees: f32) -> Vec2 {
    if degrees == 0.0 {
        direction
    } else {
        direction.rotate(Vec2::from_angle(degrees.to_radians()))
    }
}

/// Prefab `prefab`'s `projectile` as its data writes it, its pierce
/// replaced by `pierce`; `None` for a prefab without one.
pub(crate) fn pierced(world: &World, prefab: &str, pierce: u32) -> Option<Value> {
    let mut projectile = world
        .get_resource::<PrefabRegistry>()?
        .get(prefab)?
        .components
        .get(PROJECTILE)?
        .clone();
    projectile
        .as_object_mut()?
        .insert("pierce".to_owned(), Value::from(pierce));
    Some(projectile)
}

/// Spawns the rounds of one run of `volley`, as [`Volley`] says, each with
/// its family's lineage when the run flies as one.
pub(crate) fn fire(world: &mut World, volley: &Volley, run: &Run<'_>) {
    if !world.has_resource::<CommandBuffer>() {
        skip(world, run.user, "spawn", NO_COMMANDS);
        return;
    }
    let centre = volley
        .fixed
        .map(|degrees| Vec2::from_angle(degrees.to_radians()))
        .or(run.direction)
        .unwrap_or(Vec2::X);
    let count = rounds(volley, run.sheet);
    let turn = spin_turn(volley.spin, run.runs);
    let spread = volley.spread + run.bloom;
    if spread > 0.0 && !world.has_resource::<KitRng>() {
        world.insert_resource(KitRng::default());
    }
    let shift = prefab_centre(world, &volley.prefab);
    let from = centre_of(world, run.user).unwrap_or(run.at);
    let acceleration = prefab_motion(world, &volley.prefab)
        .and_then(|motion| motion.acceleration)
        .unwrap_or(Vec2::ZERO);
    let projectile =
        pierce_of(volley, run.sheet).and_then(|pierce| pierced(world, &volley.prefab, pierce));
    // Its rounds fly at its speed with the sheet's `projectile_speed` lines
    // (redo 8.7); its forks and chains fly on from them.
    let speed = run
        .sheet
        .map_or(volley.speed, |sheet| sheet.speed(volley.speed));
    let delivery = run.sheet.map(|sheet| &sheet.delivery);
    let lineage = family::start(world, volley, run.sheet);
    for i in 0..count {
        let mut degrees = round_turn(volley.arc, count, i) + turn;
        if spread > 0.0 {
            let draw = world.resource_mut::<KitRng>().unit();
            degrees += spread * (2.0 * draw - 1.0);
        }
        let along = turned(centre, degrees);
        let position = from - shift + along * volley.offset;
        let motion = (volley.speed > 0.0)
            .then(|| LinearMotion::new(along * speed).with_acceleration(acceleration));
        let queued = spawn_round(
            world,
            Round {
                user: run.user,
                prefab: &volley.prefab,
                position,
                motion,
                delivery,
                projectile: projectile.as_ref(),
                lineage,
                by: ABILITY,
            },
        );
        if queued && let Some(lineage) = lineage {
            family::queued(world, lineage.family);
        }
    }
}

/// One round to spawn: its user, prefab and point, its motion, the
/// delivery, a projectile in place of the prefab's, its family's lineage,
/// and what spawns it, for the trace.
pub(crate) struct Round<'a> {
    pub(crate) user: Entity,
    pub(crate) prefab: &'a str,
    pub(crate) position: Vec2,
    pub(crate) motion: Option<LinearMotion>,
    pub(crate) delivery: Option<&'a Delivery>,
    pub(crate) projectile: Option<&'a Value>,
    pub(crate) lineage: Option<Lineage>,
    pub(crate) by: &'static str,
}

/// Spawns `round`'s prefab at its point from its user: its motion, the
/// delivery, its lineage, its cap's leave, and its projectile in place of
/// the prefab's; whether it was queued.
pub(crate) fn spawn_round(world: &mut World, round: Round<'_>) -> bool {
    let Round {
        user,
        prefab,
        position,
        motion,
        delivery,
        projectile,
        lineage,
        by,
    } = round;
    let prepared = match world.prepare_prefab(prefab, [position.x, position.y]) {
        Ok(prepared) => prepared,
        Err(err) => {
            trace(world, user, || TraceKind::SpawnFailed {
                prefab: prefab.to_owned(),
                by,
                error: err.to_string(),
            });
            skip(world, user, "spawn", NO_PREFAB);
            return false;
        }
    };
    let prepared = match motion {
        Some(motion) => prepared.with((motion,)),
        None => prepared,
    };
    let prepared = match delivery {
        Some(delivery) => prepared.with((delivery.clone(),)),
        None => prepared,
    };
    let prepared = match lineage {
        Some(lineage) => prepared.with((lineage,)),
        None => prepared,
    };
    let pierced = match projectile.map(|value| prepare_pierced(world, value, position)) {
        Some(Ok(pierced)) => Some(pierced),
        Some(Err(error)) => {
            trace(world, user, || TraceKind::SpawnFailed {
                prefab: prefab.to_owned(),
                by,
                error,
            });
            skip(world, user, "spawn", NO_PREFAB);
            return false;
        }
        None => None,
    };
    let prepared = match admit(world, prefab, Some(user), prepared) {
        Ok(prepared) => prepared,
        Err(why) => {
            skip(world, user, "spawn", why);
            return false;
        }
    };
    let prepared = on_floor_of(world, user, prepared);
    let commands = world.resource_mut::<CommandBuffer>();
    let pending = commands.spawn_prefab_from(user, prepared);
    if let Some(pierced) = pierced {
        pierced.insert_pending(commands, pending);
    }
    trace(world, user, || TraceKind::Spawn {
        prefab: prefab.to_owned(),
        by,
    });
    true
}

/// `projectile`, a prefab's own with a run's pierce, prepared at
/// `position` through the registered build, so its layer names resolve as
/// the prefab's own do.
fn prepare_pierced(
    world: &World,
    projectile: &Value,
    position: Vec2,
) -> Result<PreparedComponent, String> {
    let registry = world
        .get_resource::<ComponentRegistry>()
        .ok_or_else(|| "no component registry".to_owned())?;
    let at = SpawnContext::new(world, Transform::from_position(position));
    registry
        .prepare(PROJECTILE, projectile, &at)
        .map_err(|err| err.to_string())
}

#[cfg(test)]
#[path = "../tests/volley.rs"]
mod tests;
