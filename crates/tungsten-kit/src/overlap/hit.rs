//! Hit shapes: hitboxes that hit the hurtboxes their shapes meet over each
//! step's motion, each target once per activation, through the damage
//! pipeline; and the data forms the kit's overlap items share.

use std::collections::BTreeMap;
use std::fmt;

use glam::Vec2;
use serde::de::{Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use tungsten_core::physics::Shape;
use tungsten_core::save::{RefCodec, RefReader, RefWriter, SaveOptions};
use tungsten_core::{
    CheckContext, Entity, Floors, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext,
    SystemDesc, Time, With, Without, World, floor_of, system,
};

use crate::count_down;
use crate::damage::kinds::{
    CONVERSION_RULE, Conversion, ConversionDef, Penetration, PenetrationDef, check_type,
};
use crate::damage::pipeline::{DamagePart, DamageRequest};
use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, PLATFORMER, RPG, SHOOTER,
    TOP_DOWN, describe, describe_shape, round_trip,
};
use crate::foundation::inspect::{point, register_rows};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::order_of;
use crate::foundation::tags::{TagFilter, TagFilterDef, Tags, check_declared, valid_tag};
use crate::foundation::{non_negative, optional_positive};
use crate::lifecycle::despawn::DESPAWN_OUTSIDE;
use crate::lifecycle::ended::Despawning;
use crate::lifecycle::hit_stop::Stopped;
use crate::motion::stay_in_view::STAY_IN_VIEW;
use crate::motion::wrap::WRAP;
use crate::overlap::contact::{is_on, switched_on};
use crate::overlap::grid::{
    Blow, HitGrid, Sweep, ensure_emitter, first_contact, hit_grid, spares, strike, sweep_of,
};
use crate::overlap::projectile::Projectile;
use crate::present::facing::Facing;

/// The overlap systems' grid of hurtboxes, rebuilt first in the overlap
/// phase each step; each of [`HitPlugin`],
/// [`ContactDamagePlugin`](crate::ContactDamagePlugin),
/// [`ProjectilePlugin`](crate::ProjectilePlugin) and
/// [`PickupPlugin`](crate::PickupPlugin) adds it when the schedule lacks it.
pub const HIT_GRID: &str = "hit_grid";

/// [`HitPlugin`]'s system that runs the hitboxes, in the overlap phase.
pub const HITBOX_TICK: &str = "hitbox_tick";

/// The scene components the plugin registers, and the shape they share.
const HITBOX: &str = "hitbox";
const HURTBOX: &str = "hurtbox";
const HIT_SHAPE: &str = "hit_shape";

/// The largest size a hit shape takes and the farthest its offset reaches,
/// in world pixels, as a `rigid_body`'s.
pub(crate) const MAX_EXTENT: f32 = 16_384.0;

/// A circle or a box, which each overlap item places at its entity's point
/// plus the item's offset. Its sizes are finite and in `(0, 16384]`, as a
/// `rigid_body`'s.
///
/// Data form, one field: `{ "circle": 8 }`, the radius, or
/// `{ "aabb": [6, 3] }`, the half extents.
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::physics::Shape;
/// use tungsten_kit::HitShape;
///
/// let blade = HitShape::aabb(Vec2::new(6.0, 3.0));
/// assert_eq!(blade.shape(), Shape::Aabb { half_extents: Vec2::new(6.0, 3.0) });
/// let read: HitShape = serde_json::from_str(r#"{ "circle": 8 }"#).unwrap();
/// assert_eq!(read, HitShape::circle(8.0));
/// assert!(serde_json::from_str::<HitShape>(r#"{ "circle": 0 }"#).is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "HitShapeDef", into = "HitShapeDef")]
pub struct HitShape {
    shape: Shape,
}

/// A hit shape as data writes it: exactly one form, its sizes checked.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum HitShapeDef {
    Circle(#[serde(deserialize_with = "extent")] f32),
    Aabb(#[serde(with = "extents")] Vec2),
}

impl From<HitShapeDef> for HitShape {
    fn from(def: HitShapeDef) -> Self {
        match def {
            HitShapeDef::Circle(radius) => Self {
                shape: Shape::Circle { radius },
            },
            HitShapeDef::Aabb(half_extents) => Self {
                shape: Shape::Aabb { half_extents },
            },
        }
    }
}

impl From<HitShape> for HitShapeDef {
    fn from(shape: HitShape) -> Self {
        // A later shape is written as its box.
        match shape.shape {
            Shape::Circle { radius } => HitShapeDef::Circle(radius),
            other => HitShapeDef::Aabb(other.half_extents()),
        }
    }
}

/// Whether `size` is finite and in `(0, 16384]`.
fn valid_extent(size: f32) -> bool {
    size.is_finite() && size > 0.0 && size <= MAX_EXTENT
}

/// A size in `(0, 16384]`, for a shape's `deserialize_with`.
fn extent<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    let value = f32::deserialize(deserializer)?;
    if valid_extent(value) {
        Ok(value)
    } else {
        Err(D::Error::custom(format!(
            "must be finite and in (0, {MAX_EXTENT}] (got {value})"
        )))
    }
}

/// Half extents written `[x, y]`, each in `(0, 16384]`.
mod extents {
    use serde::de::Error as _;
    use serde::{Deserialize, Deserializer};

    use super::{MAX_EXTENT, Vec2, valid_extent};

    pub(crate) use crate::foundation::vec2::serialize;

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec2, D::Error> {
        let [x, y] = <[f32; 2]>::deserialize(deserializer)?;
        if valid_extent(x) && valid_extent(y) {
            Ok(Vec2::new(x, y))
        } else {
            Err(D::Error::custom(format!(
                "each half extent must be finite and in (0, {MAX_EXTENT}] (got [{x}, {y}])"
            )))
        }
    }
}

/// Whether `offset` is finite and within ±16384 on each axis.
pub(crate) fn valid_offset(offset: Vec2) -> bool {
    offset.is_finite() && offset.abs().max_element() <= MAX_EXTENT
}

/// An offset written `[x, y]`, finite and within ±16384, for a
/// `#[serde(with = "offset")]` field.
pub(crate) mod offset {
    use serde::de::Error as _;
    use serde::{Deserialize, Deserializer};

    use super::{MAX_EXTENT, Vec2, valid_offset};

    pub(crate) use crate::foundation::vec2::serialize;

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec2, D::Error> {
        let [x, y] = <[f32; 2]>::deserialize(deserializer)?;
        let value = Vec2::new(x, y);
        if valid_offset(value) {
            Ok(value)
        } else {
            Err(D::Error::custom(format!(
                "must be finite and within ±{MAX_EXTENT} (got [{x}, {y}])"
            )))
        }
    }
}

/// An optional offset, as [`offset`] checks it, for a
/// `#[serde(with = "optional_offset")]` field.
pub(crate) mod optional_offset {
    use serde::{Deserialize, Deserializer};

    use super::Vec2;

    pub(crate) use crate::foundation::optional_vec2::serialize;

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Vec2>, D::Error> {
        #[derive(Deserialize)]
        #[serde(transparent)]
        struct Checked(#[serde(with = "super::offset")] Vec2);
        Ok(Option::<Checked>::deserialize(deserializer)?.map(|checked| checked.0))
    }
}

/// `offset` checked for a builder.
#[track_caller]
pub(crate) fn checked_offset(method: &str, offset: Vec2) -> Vec2 {
    assert!(
        valid_offset(offset),
        "{method}: offset must be finite and within ±{MAX_EXTENT} (got {offset})"
    );
    offset
}

impl HitShape {
    /// A circle of `radius` world pixels.
    ///
    /// # Panics
    ///
    /// When `radius` is not finite and in `(0, 16384]`.
    #[must_use]
    #[track_caller]
    pub fn circle(radius: f32) -> Self {
        assert!(
            valid_extent(radius),
            "HitShape::circle: radius must be finite and in (0, {MAX_EXTENT}] (got {radius})"
        );
        Self {
            shape: Shape::Circle { radius },
        }
    }

    /// A box of `half_extents` world pixels.
    ///
    /// # Panics
    ///
    /// When an axis is not finite and in `(0, 16384]`.
    #[must_use]
    #[track_caller]
    pub fn aabb(half_extents: Vec2) -> Self {
        assert!(
            valid_extent(half_extents.x) && valid_extent(half_extents.y),
            "HitShape::aabb: each half extent must be finite and in (0, {MAX_EXTENT}] (got {half_extents})"
        );
        Self {
            shape: Shape::Aabb { half_extents },
        }
    }

    /// The shape, as the physics queries take it.
    #[must_use]
    pub fn shape(&self) -> Shape {
        self.shape
    }

    /// The shape in a line: `circle 8` or `box 6 x 3`.
    pub(crate) fn summary(&self) -> String {
        match self.shape {
            Shape::Circle { radius } => format!("circle {radius}"),
            other => {
                let half = other.half_extents();
                format!("box {} x {}", half.x, half.y)
            }
        }
    }
}

/// Tag names as a scene writes them, each checked, kept in the written
/// order so a load's error names the index as written.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(try_from = "Vec<String>")]
pub(crate) struct TagNames(pub(crate) Vec<String>);

impl TryFrom<Vec<String>> for TagNames {
    type Error = String;

    fn try_from(names: Vec<String>) -> Result<Self, Self::Error> {
        match names.iter().find(|name| !valid_tag(name)) {
            Some(name) => Err(format!(
                "`{name}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
            )),
            None => Ok(Self(names)),
        }
    }
}

/// The load's check of an item's `tags` and `filter`: each name declared,
/// named by its field as written.
pub(crate) fn check_names(
    world: &World,
    tags: Option<&TagNames>,
    filter: &TagFilterDef,
) -> Result<(), MissingAsset> {
    for (i, name) in tags.map_or(&[][..], |tags| &tags.0[..]).iter().enumerate() {
        check_declared(world, &format!("tags.{i}"), name)?;
    }
    for (field, name) in filter.names() {
        check_declared(world, &format!("filter.{field}"), name)?;
    }
    Ok(())
}

/// `system` in the overlap phase after [`HIT_GRID`], and before
/// `despawn_outside`, `wrap` and `stay_in_view` when each is registered, so
/// it reads the step's motion before a wrap rewrites it.
pub(crate) fn after_grid(system: SystemDesc) -> SystemDesc {
    before_corrections(Phase::Overlap.join(system).after(HIT_GRID))
}

fn before_corrections(system: SystemDesc) -> SystemDesc {
    system
        .before_if_present(DESPAWN_OUTSIDE)
        .before_if_present(WRAP)
        .before_if_present(STAY_IN_VIEW)
}

/// Adds [`HIT_GRID`] when the schedule lacks it: every overlap plugin
/// calls it before its own systems.
pub(crate) fn ensure_grid(schedule: &mut Schedule) {
    if schedule.contains(HIT_GRID) {
        return;
    }
    schedule.add(
        Phase::Overlap.stage(),
        before_corrections(Phase::Overlap.join(system(HIT_GRID, hit_grid))),
    );
}

/// Hits the hurtboxes its shape meets over each step, each target once per
/// activation: a sword's swing, a bolt's head, a stomp. [`HitPlugin`]'s
/// system tests its shape, at its entity's point plus its offset, against
/// every [`Hurtbox`] that its [`TagFilter`] passes, over the step's motion
/// of both, so a fast blow skips nothing. Each hit sends [`Struck`] and,
/// when its damage is above 0, queues a
/// [`DamageRequest`](crate::DamageRequest) of its damage and tags, from
/// its entity's [`Source`](crate::Source) or the entity itself, or, with a
/// [`live credit`](Self::with_live_credit), from its source while that
/// lives and is not dead by its [`Health`](crate::Health), else from
/// nobody, pushing the target away by its knockback. A hitbox of damage 0 is a trigger: its
/// `hit` cues run and nothing is hurt. It never hits its own entity, the
/// entity that spawned it or its spawn chain's origin. An activation lasts
/// until [`rearm`](Self::rearm); a [`Projectile`](crate::Projectile)'s
/// hitbox is the projectile's to run.
///
/// A windowed hitbox ([`with_window`](Self::with_window)) starts disarmed
/// and hits only while its window runs: [`arm`](Self::arm) starts a new
/// activation and opens the window, which the system counts down at the
/// end of its run, so a window of `n` steps hits for `n` steps; an
/// ability's `hitbox` payload arms it for its seconds. A hitbox without a
/// window is always armed.
///
/// A typed hitbox ([`with_parts`](Self::with_parts)) keeps its parts, each
/// an amount with its damage types, as base parts that no stat writes: its
/// damage starts at their sum, a `damage` stat writes it as before, and
/// each hit splits it among the parts by their proportions. Its own
/// [`Penetration`] and [`Conversion`] go with each hit.
///
/// Under a [`Floors`] table it meets the hurtboxes on its own floor alone
/// (redo 8.13).
///
/// Scene name `hitbox`:
/// `{ "shape": { "aabb": [6, 3] }, "offset": [8, 0], "damage": 2, "tags": ["damage.fire"], "filter": { "all": ["team.enemy"] }, "knockback": 300 }`,
/// `offset` `[0, 0]`, `tags` none, `filter` everything and `knockback` 0 by
/// default; the load checks its tags. `damage` may instead map declared
/// damage types to amounts, one above 0, which type its parts in name order
/// and leave no room for `tags`: `{ "physical.slash": 8, "elemental.fire": 4 }`.
/// `pen`, points by damage type in `[0, 1]`, and `convert`, a list of
/// `{ "from", "to", "pct" }` rules, are its own penetration and conversion,
/// none by default; `window`, seconds above 0, makes it a windowed hitbox,
/// none by default; `facing`, `"mirror"` or `"turn"`, places its offset,
/// written for an entity facing right, by its entity's [`Facing`]
/// ([`mirrored`](Self::mirrored), [`turned`](Self::turned)), none by
/// default; `credit`, `"source"` (the default) or `"live"`, whom its hits
/// credit ([`with_live_credit`](Self::with_live_credit)). It is data, without the targets it has hit, which are
/// entities: a loaded one starts a fresh activation unless the game names
/// them again by its own IDs through
/// [`set_hit_targets`](Self::set_hit_targets), from the
/// [`hit_targets`](Self::hit_targets) it saved; a piercing projectile's
/// passed targets are its hitbox's, so a loaded bolt given them again
/// passes none twice. A save writes a typed one's parts as `parts`, a list
/// of `{ "tags", "amount" }`, beside its damage, and a windowed one's
/// `window` and `armed_left`.
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_kit::{HitShape, Hitbox, TagFilter, Tags};
///
/// let sword = Hitbox::new(HitShape::aabb(Vec2::new(6.0, 3.0)), 2.0)
///     .with_offset(Vec2::new(8.0, 0.0))
///     .with_tags(Tags::new(["damage.slash"]))
///     .with_filter(TagFilter::new().all(["team.enemy"]))
///     .with_knockback(300.0);
/// assert_eq!((sword.damage(), sword.knockback()), (2.0, 300.0));
/// assert!(sword.tags().has("damage"));
/// let saved = serde_json::to_value(&sword).unwrap();
/// assert_eq!(saved["shape"], serde_json::json!({ "aabb": [6.0, 3.0] }));
/// assert_eq!(serde_json::from_value::<Hitbox>(saved).unwrap(), sword);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "HitboxFields", into = "HitboxFields")]
pub struct Hitbox {
    shape: HitShape,
    offset: Vec2,
    damage: f32,
    tags: Tags,
    filter: TagFilter,
    knockback: f32,
    /// A typed hitbox's parts, penetration and conversion.
    typed: Option<Box<HitPayload>>,
    /// The targets hit in this activation, by index.
    hit: Vec<Entity>,
    /// Activations so far, which [`arm`](Self::arm) and
    /// [`rearm`](Self::rearm) raise: the key a save hangs the hit targets
    /// on, so a target waiting for its area is dropped once a new
    /// activation starts. Not part of the scene form or of equality.
    activation: u32,
    /// Seconds a window lasts; `None` for a hitbox that is always armed.
    window: Option<f32>,
    /// Seconds left of the open window.
    armed_left: f32,
    /// How its offset follows its entity's facing, if it does.
    facing: Option<HitFacing>,
    /// It hits: off, it hits nothing, armed or not, its activation and
    /// window kept.
    on: bool,
    /// Whom its hits credit.
    credit: Credit,
}

/// Whom a hitbox's hits credit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Credit {
    /// Its [`Source`](crate::Source), dead or alive, else its entity.
    #[default]
    Source,
    /// Its source while that lives and is not dead, else nobody.
    Live,
}

// The reference is serde's `skip_serializing_if` signature.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_source_credit(credit: &Credit) -> bool {
    *credit == Credit::Source
}

/// How a hitbox's offset, written for an entity facing right, follows its
/// entity's [`Facing`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum HitFacing {
    /// Its x negated while the facing points left.
    Mirror,
    /// Rotated by the facing's angle, a box's half extents swapped while
    /// the facing is nearer vertical.
    Turn,
}

/// The shape and offset `hitbox` hits with on `entity`: as written, or by
/// the entity's [`Facing`] as its `facing` asks; the hit runner and the
/// debug draw place it alike.
pub(crate) fn placed(world: &World, entity: Entity, hitbox: &Hitbox) -> (Shape, Vec2) {
    let shape = hitbox.shape.shape();
    let (Some(mode), Some(facing)) = (hitbox.facing, world.get::<Facing>(entity)) else {
        return (shape, hitbox.offset);
    };
    let direction = facing.direction();
    match mode {
        HitFacing::Mirror if direction.x < 0.0 => {
            (shape, Vec2::new(-hitbox.offset.x, hitbox.offset.y))
        }
        HitFacing::Mirror => (shape, hitbox.offset),
        HitFacing::Turn => {
            let shape = match shape {
                Shape::Aabb { half_extents } if direction.y.abs() > direction.x.abs() => {
                    Shape::Aabb {
                        half_extents: Vec2::new(half_extents.y, half_extents.x),
                    }
                }
                other => other,
            };
            (
                shape,
                Vec2::from_angle(direction.to_angle()).rotate(hitbox.offset),
            )
        }
    }
}

/// A typed hit item's base parts, penetration and conversion, which an
/// untyped item goes without.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct HitPayload {
    pub(crate) parts: Vec<DamagePart>,
    pub(crate) penetration: Option<Penetration>,
    pub(crate) conversion: Option<Conversion>,
}

impl HitPayload {
    /// A hit of `damage` on `target`: the parts split to `damage` by their
    /// proportions, in `f64`, clamped, and as they are when it is their
    /// sum; one part of it without parts; with the penetration and the
    /// conversion.
    pub(crate) fn request(&self, target: Entity, damage: f32) -> DamageRequest {
        let mut request = if self.parts.is_empty() {
            DamageRequest::new(target, damage)
        } else if sum_of(&self.parts) == damage {
            DamageRequest::from_parts(target, self.parts.iter().cloned())
        } else {
            let total: f64 = self.parts.iter().map(|part| f64::from(part.amount())).sum();
            let scale = f64::from(damage) / total;
            DamageRequest::from_parts(
                target,
                self.parts.iter().map(|part| {
                    let amount = (f64::from(part.amount()) * scale).min(f64::from(f32::MAX));
                    DamagePart::new(amount as f32).with_tags(part.tags().clone())
                }),
            )
        };
        if let Some(penetration) = &self.penetration {
            request = request.with_penetration(penetration.clone());
        }
        if let Some(conversion) = &self.conversion {
            request = request.with_conversion(conversion.clone());
        }
        request
    }
}

/// The total of a typed item's `parts`, in `f64`, clamped to `f32::MAX`.
///
/// # Panics
///
/// When there is no part or every part is 0.
#[track_caller]
pub(crate) fn parts_total(method: &str, parts: &[DamagePart]) -> f32 {
    assert!(
        parts.iter().any(|part| part.amount() > 0.0),
        "{method}: the parts must hold one above 0 (got {parts:?})"
    );
    sum_of(parts)
}

fn sum_of(parts: &[DamagePart]) -> f32 {
    let sum: f64 = parts.iter().map(|part| f64::from(part.amount())).sum();
    sum.min(f64::from(f32::MAX)) as f32
}

/// A typed item's base part as a save writes it.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SavedPart {
    #[serde(default)]
    tags: Tags,
    amount: f32,
}

/// A save's `parts`, `pen` and `convert` as an item's payload: `None` for
/// none of them; the parts each finite and at least 0, one above 0.
pub(crate) fn payload_from_save(
    parts: Vec<SavedPart>,
    penetration: Option<Penetration>,
    conversion: Option<Conversion>,
) -> Result<Option<Box<HitPayload>>, String> {
    if let Some(part) = parts
        .iter()
        .find(|part| !(part.amount.is_finite() && part.amount >= 0.0))
    {
        return Err(format!(
            "parts: each amount must be finite and >= 0 (got {})",
            part.amount
        ));
    }
    if !parts.is_empty() && parts.iter().all(|part| part.amount == 0.0) {
        return Err("parts: one must be above 0".to_string());
    }
    if parts.is_empty() && penetration.is_none() && conversion.is_none() {
        return Ok(None);
    }
    Ok(Some(Box::new(HitPayload {
        parts: parts
            .into_iter()
            .map(|part| DamagePart::new(part.amount).with_tags(part.tags))
            .collect(),
        penetration,
        conversion,
    })))
}

/// An item's payload as a save writes it: `parts`, `pen` and `convert`.
pub(crate) fn payload_to_save(
    typed: Option<Box<HitPayload>>,
) -> (Vec<SavedPart>, Option<Penetration>, Option<Conversion>) {
    match typed {
        None => (Vec::new(), None, None),
        Some(payload) => {
            let HitPayload {
                parts,
                penetration,
                conversion,
            } = *payload;
            let parts = parts
                .into_iter()
                .map(|part| SavedPart {
                    amount: part.amount(),
                    tags: part.tags().clone(),
                })
                .collect();
            (parts, penetration, conversion)
        }
    }
}

/// The parts of a typed item in a line: `elemental.fire 4, physical.slash
/// 8`.
pub(crate) fn parts_summary(parts: &[DamagePart]) -> String {
    let parts: Vec<String> = parts
        .iter()
        .map(|part| {
            let types: Vec<&str> = part.tags().iter().collect();
            let types = if types.is_empty() {
                "untyped".to_string()
            } else {
                types.join(" + ")
            };
            format!("{types} {}", part.amount())
        })
        .collect();
    parts.join(", ")
}

/// A hitbox as a save writes it, before its values are checked.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HitboxFields {
    shape: HitShape,
    #[serde(default, with = "offset")]
    offset: Vec2,
    damage: f32,
    #[serde(default)]
    tags: Tags,
    #[serde(default)]
    filter: TagFilter,
    #[serde(default)]
    knockback: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    parts: Vec<SavedPart>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pen: Option<Penetration>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    convert: Option<Conversion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    window: Option<f32>,
    #[serde(default, skip_serializing_if = "is_zero")]
    armed_left: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    facing: Option<HitFacing>,
    #[serde(default = "switched_on", skip_serializing_if = "is_on")]
    on: bool,
    #[serde(default, skip_serializing_if = "is_source_credit")]
    credit: Credit,
}

// The reference is serde's `skip_serializing_if` signature.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(value: &f32) -> bool {
    *value == 0.0
}

impl TryFrom<HitboxFields> for Hitbox {
    type Error = String;

    fn try_from(fields: HitboxFields) -> Result<Self, Self::Error> {
        for (field, value) in [
            ("damage", fields.damage),
            ("knockback", fields.knockback),
            ("armed_left", fields.armed_left),
        ] {
            if !(value.is_finite() && value >= 0.0) {
                return Err(format!("{field}: must be finite and >= 0 (got {value})"));
            }
        }
        if let Some(window) = fields.window
            && !(window.is_finite() && window > 0.0)
        {
            return Err(format!("window: must be finite and > 0 (got {window})"));
        }
        Ok(Self {
            shape: fields.shape,
            offset: fields.offset,
            damage: fields.damage,
            tags: fields.tags,
            filter: fields.filter,
            knockback: fields.knockback,
            typed: payload_from_save(fields.parts, fields.pen, fields.convert)?,
            hit: Vec::new(),
            activation: 0,
            window: fields.window,
            armed_left: if fields.window.is_some() {
                fields.armed_left
            } else {
                0.0
            },
            facing: fields.facing,
            on: fields.on,
            credit: fields.credit,
        })
    }
}

impl PartialEq for Hitbox {
    /// Every field but the activation count, a save's bookkeeping.
    fn eq(&self, other: &Self) -> bool {
        self.shape == other.shape
            && self.offset == other.offset
            && self.damage == other.damage
            && self.tags == other.tags
            && self.filter == other.filter
            && self.knockback == other.knockback
            && self.typed == other.typed
            && self.hit == other.hit
            && self.window == other.window
            && self.armed_left == other.armed_left
            && self.facing == other.facing
            && self.on == other.on
            && self.credit == other.credit
    }
}

/// A [`Hitbox`] in a save: its scene form and its activation count; the
/// codec writes the activation's targets under it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HitboxSave {
    hitbox: Hitbox,
    #[serde(default)]
    activation: u32,
}

impl From<&Hitbox> for HitboxSave {
    fn from(hitbox: &Hitbox) -> Self {
        Self {
            hitbox: hitbox.clone(),
            activation: hitbox.activation,
        }
    }
}

impl From<HitboxSave> for Hitbox {
    fn from(saved: HitboxSave) -> Self {
        Self {
            activation: saved.activation,
            ..saved.hitbox
        }
    }
}

/// `Hitbox` saved with its activation, its targets by save ID under it.
fn hitbox_saved() -> SaveOptions<Hitbox> {
    SaveOptions::<Hitbox>::form::<HitboxSave>().refs(RefCodec {
        save: |hitbox, out: &mut RefWriter<'_>| {
            let key = hitbox.activation.to_string();
            for &target in &hitbox.hit {
                out.put(&key, target);
            }
        },
        load: |hitbox, refs: &RefReader<'_>| {
            let targets = refs.get(&hitbox.activation.to_string()).to_vec();
            for target in targets {
                if !hitbox.hit.contains(&target) {
                    hitbox.hit.push(target);
                }
            }
        },
        keys: |hitbox| vec![hitbox.activation.to_string()],
    })
}

impl From<Hitbox> for HitboxFields {
    fn from(hitbox: Hitbox) -> Self {
        let (parts, pen, convert) = payload_to_save(hitbox.typed);
        Self {
            shape: hitbox.shape,
            offset: hitbox.offset,
            damage: hitbox.damage,
            tags: hitbox.tags,
            filter: hitbox.filter,
            knockback: hitbox.knockback,
            parts,
            pen,
            convert,
            window: hitbox.window,
            armed_left: hitbox.armed_left,
            facing: hitbox.facing,
            on: hitbox.on,
            credit: hitbox.credit,
        }
    }
}

impl Hitbox {
    /// A hitbox of `shape` dealing `damage`, at its entity's point, of no
    /// damage tag, hitting everything and pushing nothing.
    ///
    /// # Panics
    ///
    /// When `damage` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn new(shape: HitShape, damage: f32) -> Self {
        assert!(
            damage.is_finite() && damage >= 0.0,
            "Hitbox::new: damage must be finite and >= 0 (got {damage})"
        );
        Self {
            shape,
            offset: Vec2::ZERO,
            damage,
            tags: Tags::default(),
            filter: TagFilter::new(),
            knockback: 0.0,
            typed: None,
            hit: Vec::new(),
            activation: 0,
            window: None,
            armed_left: 0.0,
            facing: None,
            on: true,
            credit: Credit::Source,
        }
    }

    /// The hitbox, its hits credited to its [`Source`](crate::Source) only
    /// while that lives and, holding [`Health`](crate::Health), is not
    /// dead, else to nobody, never to its own entity: a snowball whose
    /// thrower died hurts from no one.
    #[must_use]
    pub fn with_live_credit(mut self) -> Self {
        self.credit = Credit::Live;
        self
    }

    /// Whether its hits credit a live source alone
    /// ([`with_live_credit`](Self::with_live_credit)).
    #[must_use]
    pub fn credits_live(&self) -> bool {
        self.credit == Credit::Live
    }

    /// Whether it hits: on unless switched off.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Switches it on or off: an off hitbox hits nothing, armed or not, its
    /// activation and its window kept for when it is on again. A death
    /// policy's `disarm` switches it off.
    pub fn set_on(&mut self, on: bool) {
        self.on = on;
    }

    /// The hitbox, its offset written for an entity facing right and
    /// mirrored, its x negated, while its entity's [`Facing`] points left: a
    /// side-view swing. Without a facing the offset stands.
    #[must_use]
    pub fn mirrored(mut self) -> Self {
        self.facing = Some(HitFacing::Mirror);
        self
    }

    /// The hitbox, its offset written for an entity facing right and turned
    /// by its entity's [`Facing`]'s angle, a box's half extents swapped
    /// while the facing is nearer vertical: a top-down swing. Without a
    /// facing the offset stands.
    #[must_use]
    pub fn turned(mut self) -> Self {
        self.facing = Some(HitFacing::Turn);
        self
    }

    /// The hitbox, windowed: disarmed until [`arm`](Self::arm) opens its
    /// window of `seconds`, hitting only while it runs.
    ///
    /// # Panics
    ///
    /// When `seconds` is not finite and above 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use tungsten_kit::{HitShape, Hitbox};
    ///
    /// let mut pulse = Hitbox::new(HitShape::circle(40.0), 1.0).with_window(0.2);
    /// assert!(!pulse.is_armed(), "disarmed until armed");
    /// pulse.arm();
    /// assert!(pulse.is_armed() && pulse.window() == Some(0.2));
    /// assert!(Hitbox::new(HitShape::circle(4.0), 1.0).is_armed(), "no window: always");
    /// ```
    #[must_use]
    #[track_caller]
    pub fn with_window(mut self, seconds: f32) -> Self {
        assert!(
            seconds.is_finite() && seconds > 0.0,
            "Hitbox::with_window: seconds must be finite and > 0 (got {seconds})"
        );
        self.window = Some(seconds);
        self.armed_left = 0.0;
        self
    }

    /// The hitbox, typed: `parts` as its base parts, which no stat writes,
    /// and their sum as its damage. Each hit splits its damage among them by
    /// their proportions, so a `damage` stat scales them; a part without
    /// types takes the hitbox's [`with_tags`](Self::with_tags).
    ///
    /// # Panics
    ///
    /// When there is no part, or every part is 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use tungsten_kit::{Conversion, DamagePart, HitShape, Hitbox, Penetration, Tags};
    ///
    /// let spellblade = Hitbox::new(HitShape::circle(12.0), 0.0)
    ///     .with_parts([
    ///         DamagePart::new(8.0).with_tags(Tags::new(["physical.slash"])),
    ///         DamagePart::new(4.0).with_tags(Tags::new(["elemental.fire"])),
    ///     ])
    ///     .with_penetration(Penetration::new().with_points("elemental.fire", 0.25))
    ///     .with_conversion(Conversion::new().with_rule("physical.slash", "elemental.cold", 0.5));
    /// assert_eq!((spellblade.damage(), spellblade.parts().len()), (12.0, 2));
    /// assert!(spellblade.penetration().is_some() && spellblade.conversion().is_some());
    /// assert!(Hitbox::new(HitShape::circle(4.0), 1.0).parts().is_empty(), "one number");
    /// ```
    #[must_use]
    #[track_caller]
    pub fn with_parts(mut self, parts: impl IntoIterator<Item = DamagePart>) -> Self {
        let parts: Vec<DamagePart> = parts.into_iter().collect();
        self.damage = parts_total("Hitbox::with_parts", &parts);
        self.typed.get_or_insert_default().parts = parts;
        self
    }

    /// The hitbox, with its own `penetration`, before its source's.
    #[must_use]
    pub fn with_penetration(mut self, penetration: Penetration) -> Self {
        self.typed.get_or_insert_default().penetration = Some(penetration);
        self
    }

    /// The hitbox, with its own `conversion`, before its source's.
    #[must_use]
    pub fn with_conversion(mut self, conversion: Conversion) -> Self {
        self.typed.get_or_insert_default().conversion = Some(conversion);
        self
    }

    /// Its base parts; empty for a hitbox of one number.
    #[must_use]
    pub fn parts(&self) -> &[DamagePart] {
        self.typed.as_ref().map_or(&[], |typed| &typed.parts)
    }

    /// Its own penetration, when it has one.
    #[must_use]
    pub fn penetration(&self) -> Option<&Penetration> {
        self.typed.as_ref()?.penetration.as_ref()
    }

    /// Its own conversion, when it has one.
    #[must_use]
    pub fn conversion(&self) -> Option<&Conversion> {
        self.typed.as_ref()?.conversion.as_ref()
    }

    /// A typed hitbox's parts, penetration and conversion, for a
    /// projectile's hits.
    pub(crate) fn payload(&self) -> Option<&HitPayload> {
        self.typed.as_deref()
    }

    /// The hitbox, its shape at `offset` world pixels from its entity's
    /// point.
    ///
    /// # Panics
    ///
    /// When `offset` is not finite and within ±16384 on each axis.
    #[must_use]
    #[track_caller]
    pub fn with_offset(mut self, offset: Vec2) -> Self {
        self.offset = checked_offset("Hitbox::with_offset", offset);
        self
    }

    /// The hitbox, its damage of the types `tags` (`damage.fire`), which a
    /// [`Resist`](crate::Resist) reads: a typed hitbox's untyped parts'.
    #[must_use]
    pub fn with_tags(mut self, tags: Tags) -> Self {
        self.tags = tags;
        self
    }

    /// The hitbox, hitting only the hurtboxes whose entity's [`Tags`] pass
    /// `filter`.
    #[must_use]
    pub fn with_filter(mut self, filter: TagFilter) -> Self {
        self.filter = filter;
        self
    }

    /// The hitbox, pushing each target it hurts away from it at `speed`
    /// world pixels per second, through its
    /// [`Knockback`](crate::Knockback).
    ///
    /// # Panics
    ///
    /// When `speed` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_knockback(mut self, speed: f32) -> Self {
        assert!(
            speed.is_finite() && speed >= 0.0,
            "Hitbox::with_knockback: speed must be finite and >= 0 (got {speed})"
        );
        self.knockback = speed;
        self
    }

    /// Its shape.
    #[must_use]
    pub fn shape(&self) -> HitShape {
        self.shape
    }

    /// Its shape's offset from its entity's point.
    #[must_use]
    pub fn offset(&self) -> Vec2 {
        self.offset
    }

    /// Each hit's damage, which a `damage` stat writes: one number, or a
    /// typed hitbox's total.
    #[must_use]
    pub fn damage(&self) -> f32 {
        self.damage
    }

    /// Its damage types.
    #[must_use]
    pub fn tags(&self) -> &Tags {
        &self.tags
    }

    /// What it hits.
    #[must_use]
    pub fn filter(&self) -> &TagFilter {
        &self.filter
    }

    /// The push it gives, in world pixels per second.
    #[must_use]
    pub fn knockback(&self) -> f32 {
        self.knockback
    }

    /// Whether it has hit `target` in this activation.
    #[must_use]
    pub fn has_hit(&self, target: Entity) -> bool {
        self.hit.contains(&target)
    }

    /// The targets it has hit in this activation, in the order it hit
    /// them: what a game's save holds by its own IDs.
    #[must_use]
    pub fn hit_targets(&self) -> &[Entity] {
        &self.hit
    }

    /// Replaces the targets it has hit in this activation, each once: a
    /// loaded activation, given its targets again by the game's IDs, hits
    /// none of them twice.
    pub fn set_hit_targets(&mut self, targets: impl IntoIterator<Item = Entity>) {
        self.hit.clear();
        for target in targets {
            if !self.hit.contains(&target) {
                self.hit.push(target);
            }
        }
    }

    /// Records a hit on `target` in this activation.
    pub(crate) fn mark_hit(&mut self, target: Entity) {
        self.hit.push(target);
    }

    /// Starts a new activation: every target may be hit once more.
    pub fn rearm(&mut self) {
        self.hit.clear();
        self.activation = self.activation.wrapping_add(1);
    }

    /// Starts a new activation and opens the window of a windowed hitbox;
    /// [`rearm`](Self::rearm) for one without a window.
    pub fn arm(&mut self) {
        self.rearm();
        self.armed_left = self.window.unwrap_or(0.0);
    }

    /// The activations so far: 0 until [`arm`](Self::arm) or
    /// [`rearm`](Self::rearm) starts the first after its spawn.
    #[must_use]
    pub fn activation(&self) -> u32 {
        self.activation
    }

    /// Whether it hits: always without a window, else while the window
    /// runs.
    #[must_use]
    pub fn is_armed(&self) -> bool {
        self.window.is_none() || self.armed_left > 0.0
    }

    /// Its window's seconds, when it has one.
    #[must_use]
    pub fn window(&self) -> Option<f32> {
        self.window
    }

    /// Starts a new activation with a window of `seconds`: an ability's
    /// `hitbox` payload.
    pub(crate) fn arm_for(&mut self, seconds: f32) {
        self.rearm();
        self.window = Some(seconds);
        self.armed_left = seconds;
    }

    /// Counts the open window down by `dt`.
    fn count_window(&mut self, dt: f32) {
        if self.window.is_some() && self.armed_left > 0.0 {
            self.armed_left = count_down(self.armed_left, dt);
        }
    }

    /// Sets the damage a `damage` stat gives; one that is not finite and at
    /// least 0 is ignored.
    pub(crate) fn set_damage(&mut self, damage: f32) {
        if damage.is_finite() && damage >= 0.0 {
            self.damage = damage;
        }
    }
}

/// What hitboxes, contact damage and pickups meet: a circle or a box at
/// its entity's point plus its offset. A hurtbox whose entity is dead by
/// its [`Health`](crate::Health), or being despawned by the kit, is met by
/// nothing.
///
/// Scene name `hurtbox`: `{ "shape": { "circle": 8 }, "offset": [0, 0] }`,
/// `offset` `[0, 0]` by default. It is data.
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_kit::{HitShape, Hurtbox};
///
/// let body = Hurtbox::new(HitShape::circle(8.0)).with_offset(Vec2::new(0.0, -4.0));
/// assert_eq!(body.offset(), Vec2::new(0.0, -4.0));
/// let read: Hurtbox = serde_json::from_str(r#"{ "shape": { "circle": 8 }, "offset": [0, -4] }"#).unwrap();
/// assert_eq!(read, body);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "HurtboxDef", into = "HurtboxDef")]
pub struct Hurtbox {
    shape: HitShape,
    offset: Vec2,
}

impl Hurtbox {
    /// A hurtbox of `shape` at its entity's point.
    #[must_use]
    pub fn new(shape: HitShape) -> Self {
        Self {
            shape,
            offset: Vec2::ZERO,
        }
    }

    /// The hurtbox, at `offset` world pixels from its entity's point.
    ///
    /// # Panics
    ///
    /// When `offset` is not finite and within ±16384 on each axis.
    #[must_use]
    #[track_caller]
    pub fn with_offset(mut self, offset: Vec2) -> Self {
        self.offset = checked_offset("Hurtbox::with_offset", offset);
        self
    }

    /// Its shape.
    #[must_use]
    pub fn shape(&self) -> HitShape {
        self.shape
    }

    /// Its offset from its entity's point.
    #[must_use]
    pub fn offset(&self) -> Vec2 {
        self.offset
    }
}

/// A hit item's shape as a scene writes it: its own shape and offset, or
/// one of its sprite's boxes in their place (redo 8.3), the prefab's or
/// the entry's, which the spawn resolves at its scale.
#[derive(Clone, Serialize)]
#[serde(untagged)]
enum ItemShape {
    Given {
        shape: HitShape,
        #[serde(with = "offset")]
        offset: Vec2,
    },
    Box {
        #[serde(rename = "box")]
        name: String,
    },
}

impl ItemShape {
    /// The shape of its fields as written: `shape` with its `offset`, or
    /// `box` alone.
    fn of(
        shape: Option<HitShape>,
        offset: Option<Vec2>,
        name: Option<String>,
    ) -> Result<Self, String> {
        match (shape, name) {
            (Some(_), Some(_)) => {
                Err("`box` takes the place of `shape`: give one of them".to_owned())
            }
            (None, None) => Err("missing field `shape`, or `box` in its place".to_owned()),
            (None, Some(_)) if offset.is_some() => {
                Err("`offset` is a `shape`'s: a `box` sits where its sprite draws it".to_owned())
            }
            (None, Some(name)) => Ok(Self::Box { name }),
            (Some(shape), None) => Ok(Self::Given {
                shape,
                offset: offset.unwrap_or(Vec2::ZERO),
            }),
        }
    }

    /// The load's check: a box against the prefab's sprite.
    fn check(&self, at: &CheckContext<'_>) -> Result<(), MissingAsset> {
        match self {
            Self::Given { .. } => Ok(()),
            Self::Box { name } => at.check_box("box", name),
        }
    }

    /// The shape and offset it spawns with: a box's half its size at its
    /// centre less the sprite's anchor, times the spawn's scale, held
    /// within a hit shape's bounds.
    fn resolve(&self, at: &SpawnContext<'_>) -> (HitShape, Vec2) {
        match self {
            Self::Given { shape, offset } => (*shape, *offset),
            Self::Box { name } => {
                let found = at.sprite_box(name).expect("the check found the box");
                let bound = Vec2::splat(MAX_EXTENT);
                (
                    HitShape::aabb(
                        found
                            .half_extents
                            .clamp(Vec2::splat(f32::MIN_POSITIVE), bound),
                    ),
                    found.offset.clamp(-bound, bound),
                )
            }
        }
    }
}

/// `components.hurtbox` as a scene writes it: its shape, or a box of the
/// prefab's sprite (redo 8.3).
#[derive(Serialize, Deserialize)]
#[serde(try_from = "HurtboxFields")]
struct HurtboxScene {
    #[serde(flatten)]
    shape: ItemShape,
}

/// `components.hurtbox` as written, before the shape's rule.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HurtboxFields {
    #[serde(default)]
    shape: Option<HitShape>,
    #[serde(default, with = "optional_offset")]
    offset: Option<Vec2>,
    #[serde(default, rename = "box")]
    sprite_box: Option<String>,
}

impl TryFrom<HurtboxFields> for HurtboxScene {
    type Error = String;

    fn try_from(fields: HurtboxFields) -> Result<Self, String> {
        Ok(Self {
            shape: ItemShape::of(fields.shape, fields.offset, fields.sprite_box)?,
        })
    }
}

/// A hurtbox as a save writes it.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HurtboxDef {
    shape: HitShape,
    #[serde(default, with = "offset")]
    offset: Vec2,
}

impl From<HurtboxDef> for Hurtbox {
    fn from(def: HurtboxDef) -> Self {
        Self {
            shape: def.shape,
            offset: def.offset,
        }
    }
}

impl From<Hurtbox> for HurtboxDef {
    fn from(hurtbox: Hurtbox) -> Self {
        Self {
            shape: hurtbox.shape,
            offset: hurtbox.offset,
        }
    }
}

/// A hitbox, a projectile or a contact damage met a target: the cue event
/// `hit`, whose subject is the hitting entity and whose other is the
/// target. Sent once per hit, whatever its damage. Build one with
/// [`Struck::new`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Struck {
    /// The hitting entity: a hitbox's, a contact damage's or a
    /// projectile's.
    pub entity: Entity,
    /// The entity whose hurtbox it met.
    pub target: Entity,
    /// The hitting shape's centre where they met.
    pub position: Vec2,
    /// The damage the hit carried, before the target's resistances; 0 for a
    /// trigger.
    pub amount: f32,
}

impl Struck {
    /// An event with these fields, as the overlap items send one.
    #[must_use]
    pub fn new(entity: Entity, target: Entity, position: Vec2, amount: f32) -> Self {
        Self {
            entity,
            target,
            position,
            amount,
        }
    }
}

/// A hit item's `damage` as a scene writes it: a number, or declared damage
/// types to amounts with one above 0, read by a visitor that keeps the field
/// path in its errors.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum DamageDef {
    Number(f32),
    Typed(BTreeMap<String, f32>),
}

impl DamageDef {
    /// The damage it gives: the number, or the map's sum.
    pub(crate) fn total(&self) -> f32 {
        match self {
            DamageDef::Number(damage) => *damage,
            DamageDef::Typed(parts) => {
                let sum: f64 = parts.values().map(|&amount| f64::from(amount)).sum();
                sum.min(f64::from(f32::MAX)) as f32
            }
        }
    }

    /// A map's parts, in type-name order; `None` for a number.
    pub(crate) fn parts(&self) -> Option<Vec<DamagePart>> {
        match self {
            DamageDef::Number(_) => None,
            DamageDef::Typed(parts) => Some(
                parts
                    .iter()
                    .map(|(name, &amount)| {
                        DamagePart::new(amount).with_tags(Tags::new([name.as_str()]))
                    })
                    .collect(),
            ),
        }
    }

    /// The load's check: each of a map's keys a declared damage type.
    pub(crate) fn check(&self, world: &World) -> Result<(), MissingAsset> {
        if let DamageDef::Typed(parts) = self {
            for name in parts.keys() {
                check_type(world, &format!("damage.{name}"), name, false)?;
            }
        }
        Ok(())
    }

    /// The scene's pairing rule: a map's keys type every part, so `tags`
    /// may not sit beside it.
    pub(crate) fn beside(&self, tags: &TagNames) -> Result<(), String> {
        match self {
            DamageDef::Typed(_) if !tags.0.is_empty() => Err(
                "tags: a `damage` map's keys type its parts, so `tags` may not sit beside it"
                    .to_string(),
            ),
            _ => Ok(()),
        }
    }
}

impl Serialize for DamageDef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            DamageDef::Number(damage) => serializer.serialize_f32(*damage),
            DamageDef::Typed(parts) => parts.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for DamageDef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(DamageVisitor)
    }
}

/// A part's amount, finite and at least 0, checked where it is read so an
/// error names its key.
#[derive(Deserialize)]
#[serde(transparent)]
struct Amount(#[serde(deserialize_with = "non_negative")] f32);

/// Reads either form of a `damage`.
struct DamageVisitor;

impl DamageVisitor {
    fn number<E: serde::de::Error>(value: f64) -> Result<DamageDef, E> {
        let damage = value as f32;
        if damage.is_finite() && damage >= 0.0 {
            Ok(DamageDef::Number(damage))
        } else {
            Err(E::custom(format!("must be finite and >= 0 (got {value})")))
        }
    }
}

impl<'de> Visitor<'de> for DamageVisitor {
    type Value = DamageDef;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a number, or an object of damage types to amounts")
    }

    fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<DamageDef, E> {
        Self::number(value)
    }

    fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<DamageDef, E> {
        Self::number(value as f64)
    }

    fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<DamageDef, E> {
        Self::number(value as f64)
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<DamageDef, A::Error> {
        let mut parts = BTreeMap::new();
        while let Some(name) = map.next_key::<String>()? {
            if !valid_tag(&name) {
                return Err(A::Error::custom(format!(
                    "`{name}` is not a damage type (`[a-z][a-z0-9_]*` segments joined by dots)"
                )));
            }
            let Amount(amount) = map.next_value()?;
            if parts.insert(name.clone(), amount).is_some() {
                return Err(A::Error::custom(format!("`{name}` given twice")));
            }
        }
        if !parts.values().any(|&amount| amount > 0.0) {
            return Err(A::Error::custom(
                "a damage map holds a damage type of an amount above 0",
            ));
        }
        Ok(DamageDef::Typed(parts))
    }
}

/// `components.hitbox` as a scene writes it, before the pairing rule and
/// the shape's.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HitboxScene {
    #[serde(default)]
    shape: Option<HitShape>,
    #[serde(default, with = "optional_offset")]
    offset: Option<Vec2>,
    #[serde(default, rename = "box")]
    sprite_box: Option<String>,
    damage: DamageDef,
    #[serde(default)]
    tags: TagNames,
    #[serde(default)]
    pen: PenetrationDef,
    #[serde(default)]
    convert: ConversionDef,
    #[serde(default)]
    filter: TagFilterDef,
    #[serde(default, deserialize_with = "non_negative")]
    knockback: f32,
    #[serde(default, deserialize_with = "optional_positive")]
    window: Option<f32>,
    #[serde(default)]
    facing: Option<HitFacing>,
    #[serde(default = "switched_on")]
    on: bool,
    #[serde(default)]
    credit: Credit,
}

/// `components.hitbox`, checked.
#[derive(Serialize, Deserialize)]
#[serde(try_from = "HitboxScene")]
struct HitboxDef {
    #[serde(flatten)]
    shape: ItemShape,
    damage: DamageDef,
    tags: TagNames,
    pen: PenetrationDef,
    convert: ConversionDef,
    filter: TagFilterDef,
    knockback: f32,
    window: Option<f32>,
    facing: Option<HitFacing>,
    on: bool,
    credit: Credit,
}

impl TryFrom<HitboxScene> for HitboxDef {
    type Error = String;

    fn try_from(scene: HitboxScene) -> Result<Self, Self::Error> {
        scene.damage.beside(&scene.tags)?;
        Ok(Self {
            shape: ItemShape::of(scene.shape, scene.offset, scene.sprite_box)?,
            damage: scene.damage,
            tags: scene.tags,
            pen: scene.pen,
            convert: scene.convert,
            filter: scene.filter,
            knockback: scene.knockback,
            window: scene.window,
            facing: scene.facing,
            on: scene.on,
            credit: scene.credit,
        })
    }
}

impl HitboxDef {
    /// The hitbox it spawns, its shape resolved at `at`: a box's from the
    /// spawn's sprite at its scale.
    fn build(self, at: &SpawnContext<'_>) -> Hitbox {
        let def = self;
        let (shape, offset) = def.shape.resolve(at);
        let mut hitbox = Hitbox::new(shape, def.damage.total())
            .with_offset(offset)
            .with_tags(Tags::new(def.tags.0))
            .with_filter(def.filter.into())
            .with_knockback(def.knockback);
        if let Some(window) = def.window {
            hitbox = hitbox.with_window(window);
        }
        if let Some(parts) = def.damage.parts() {
            hitbox = hitbox.with_parts(parts);
        }
        if !def.pen.is_empty() {
            hitbox = hitbox.with_penetration(def.pen.into());
        }
        if !def.convert.is_empty() {
            hitbox = hitbox.with_conversion(def.convert.into());
        }
        hitbox.facing = def.facing;
        hitbox.on = def.on;
        hitbox.credit = def.credit;
        hitbox
    }
}

/// The `damage` field of a hitting item.
pub(crate) fn damage_field() -> FieldDescription {
    FieldDescription::new(
        "damage",
        FieldType::Damage,
        "each hit's damage, which a `damage` stat writes; a map of declared damage types to amounts gives its typed parts, in name order, which the stat scales; 0 is a trigger whose `hit` cues run",
    )
}

/// The description of `hit_shape`, which the hit items' fields name.
pub(crate) fn describe_hit_shape(world: &mut World) {
    describe_shape(
        world,
        ComponentDescription::new(
            HIT_SHAPE,
            "A circle or a box, placed at its entity's point plus its item's offset.",
        )
        .one_of()
        .field(FieldDescription::new(
            "circle",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Inclusive(MAX_EXTENT),
            },
            "the radius, in world pixels",
        ))
        .field(FieldDescription::new(
            "aabb",
            FieldType::Vec2,
            "the half extents [x, y], each in (0, 16384]",
        ))
        .sample(r#"{ "circle": 8 }"#)
        .roundtrip(round_trip::<HitShapeDef>),
    );
}

/// The `shape` and `offset` fields of a hit item.
fn shape_fields(description: ComponentDescription, doc: &'static str) -> ComponentDescription {
    description
        .field(FieldDescription::new(
            "shape",
            FieldType::Shape(HIT_SHAPE),
            doc,
        ))
        .field(
            FieldDescription::new(
                "offset",
                FieldType::Vec2,
                "from the entity's point, each axis within ±16384",
            )
            .default("[0.0, 0.0]"),
        )
}

/// [`shape_fields`] for an item one of its sprite's boxes may shape in
/// their place (redo 8.3).
fn box_shape_fields(description: ComponentDescription, doc: &'static str) -> ComponentDescription {
    description
        .field(FieldDescription::new("shape", FieldType::Shape(HIT_SHAPE), doc).default("null"))
        .field(
            FieldDescription::new(
                "offset",
                FieldType::Vec2,
                "from the entity's point, each axis within ±16384; a `shape`'s",
            )
            .default("[0.0, 0.0]"),
        )
        .field(
            FieldDescription::new(
                "box",
                FieldType::Text,
                "in place of `shape` and `offset`: one of the boxes of the prefab's or entry's sprite, a box half its size at its centre less the sprite's anchor (its top-left without one), both times the spawn's scale and held within ±16384; the load checks it against the sprite",
            )
            .default("null"),
        )
}

/// The `tags`, `pen`, `convert`, `filter` and `knockback` fields of a
/// hitting item.
pub(crate) fn hit_fields(description: ComponentDescription) -> ComponentDescription {
    description
        .field(
            FieldDescription::new(
                "tags",
                FieldType::List(Box::new(FieldType::Tag)),
                "the damage's types, such as `damage.fire`, which `resist` reads; the load checks them; refused beside a `damage` map",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "pen",
                FieldType::Object("damage type → points in [0, 1]"),
                "the hit's own penetration, before its source's `penetration`; each a declared damage type or an ancestor of one",
            )
            .default("{}"),
        )
        .field(
            FieldDescription::new(
                "convert",
                FieldType::List(Box::new(FieldType::Shape(CONVERSION_RULE))),
                "the hit's own conversion rules, before its source's `conversion`",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "filter",
                FieldType::Filter,
                "the hurtboxes it hits, by their entity's tags; the load checks its tags",
            )
            .default("{}"),
        )
        .field(
            FieldDescription::new(
                "knockback",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "world pixels per second, pushing a target it hurts away from it",
            )
            .default("0.0"),
        )
}

/// The `shape` and `offset` fields of a pickup, as a hurtbox's.
pub(crate) fn pickup_shape_fields(description: ComponentDescription) -> ComponentDescription {
    shape_fields(
        description,
        "its circle or box, which a collector's hurtbox meets",
    )
}

/// Registers `EventQueue<Struck>`, the `hitbox` and `hurtbox` scene
/// components with the `hit_shape` they share, and in the overlap phase,
/// after `physics_step`, [`HIT_GRID`] when the schedule lacks it and then
/// [`HITBOX_TICK`], both before `despawn_outside`, `wrap` and
/// `stay_in_view` when each is registered, so they read the step's motion
/// before a wrap rewrites it.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Plugin, Schedule, Stage, World};
/// use tungsten_kit::{HIT_GRID, HITBOX_TICK, HitPlugin};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// HitPlugin.build(&mut schedule, &mut world);
/// schedule.resolve().unwrap();
/// let order: Vec<&str> = schedule.names(Stage::FixedUpdate).collect();
/// let at = |name: &str| order.iter().position(|n| *n == name).unwrap();
/// assert!(at("kit_overlap") < at(HIT_GRID) && at(HIT_GRID) < at(HITBOX_TICK));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct HitPlugin;

impl Plugin for HitPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<Hitbox>(world, "Hitbox");
        world.register_saved_with(HITBOX, hitbox_saved());
        register_rows::<Hurtbox>(world, "Hurtbox");
        describe_hit_shape(world);
        describe(
            world,
            hit_fields(
                box_shape_fields(
                    ComponentDescription::new(
                        HITBOX,
                        "Hits the hurtboxes its shape meets over each step, each target once per activation, through the damage pipeline.",
                    ),
                    "its circle or box",
                )
                .field(damage_field()),
            )
            .field(
                FieldDescription::new(
                    "window",
                    FieldType::F32 {
                        min: Bound::Exclusive(0.0),
                        max: Bound::Open,
                    },
                    "seconds it hits for once armed, by `arm` or an ability's `hitbox` payload; always armed when left out",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "facing",
                    FieldType::Enum(&["mirror", "turn"]),
                    "its offset, written for an entity facing right, follows the entity's facing: `mirror` negates its x while it faces left, `turn` rotates it by the facing's angle, a box's half extents swapped while it faces nearer vertical; as written without a facing",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "on",
                    FieldType::Bool,
                    "it hits; off, it hits nothing, armed or not, its activation and window kept, as a death policy's `disarm` leaves it",
                )
                .default("true"),
            )
            .field(
                FieldDescription::new(
                    "credit",
                    FieldType::Enum(&["source", "live"]),
                    "whom its hits credit: `source` its source, dead or alive, else its entity; `live` its source while that lives and is not dead, else nobody",
                )
                .default("\"source\""),
            )
            .event("Struck")
            .genre(PLATFORMER)
            .genre(TOP_DOWN)
            .genre(RPG)
            .genre(SHOOTER)
            .genre(ARPG)
            .sample(r#"{ "shape": { "circle": 4 }, "damage": 1 }"#)
            .roundtrip(round_trip::<HitboxDef>),
        );
        describe(
            world,
            box_shape_fields(
                ComponentDescription::new(
                    HURTBOX,
                    "What hitboxes, contact damage and pickups meet: a circle or a box at the entity's point.",
                ),
                "its circle or box",
            )
            .genre(PLATFORMER)
            .genre(TOP_DOWN)
            .genre(RPG)
            .genre(SHOOTER)
            .genre(ARPG)
            .sample(r#"{ "shape": { "circle": 8 } }"#)
            .roundtrip(round_trip::<HurtboxScene>),
        );
        world.register_event::<Struck>();
        world.register_component_with_check(
            HITBOX,
            |def: &HitboxDef, at: &CheckContext<'_>| {
                def.shape.check(at)?;
                let world = at.world();
                check_names(world, Some(&def.tags), &def.filter)?;
                def.damage.check(world)?;
                def.pen.check(world, "pen.")?;
                def.convert.check(world, "convert.")
            },
            |def: HitboxDef, at: &SpawnContext<'_>| (def.build(at),),
        );
        world.register_component_with_check(
            HURTBOX,
            |def: &HurtboxScene, at: &CheckContext<'_>| def.shape.check(at),
            |def: HurtboxScene, at: &SpawnContext<'_>| {
                let (shape, offset) = def.shape.resolve(at);
                (Hurtbox::new(shape).with_offset(offset),)
            },
        );
        ensure_emitter(world);
        ensure_grid(schedule);
        let mut runner = HitboxRunner::default();
        schedule.add(
            Phase::Overlap.stage(),
            after_grid(system(HITBOX_TICK, move |world: &mut World| {
                runner.run(world);
            })),
        );
    }
}

/// [`HITBOX_TICK`]'s state between steps: the step's hitboxes, a query's
/// candidates and a hitbox's hits, kept so a step allocates nothing once
/// warm.
#[derive(Default)]
struct HitboxRunner {
    hitters: Vec<Entity>,
    candidates: Vec<u32>,
    /// (t, grid entry), in sweep order once sorted.
    hits: Vec<(f32, u32)>,
}

impl HitboxRunner {
    /// Runs every armed hitbox but a projectile's, in entity order, against
    /// the step's grid, then counts each window down by the step; a stopped
    /// entity's waits, striking nothing.
    fn run(&mut self, world: &mut World) {
        let Some(grid) = world.remove_resource::<HitGrid>() else {
            return;
        };
        self.hitters.clear();
        self.hitters
            .extend(world.query_filtered::<Entity, (With<Hitbox>, Without<Projectile>)>());
        let order = order_of(world);
        self.hitters.sort_by_key(|&entity| order.key(entity));
        Stopped::of(world).drop_from(&mut self.hitters);
        for i in 0..self.hitters.len() {
            let hitter = self.hitters[i];
            if let Some(sweep) = self.collect(world, &grid, hitter) {
                self.land(world, &grid, hitter, &sweep);
            }
        }
        world.insert_resource(grid);
        let dt = world
            .get_resource::<Time>()
            .map_or(0.0, Time::delta)
            .max(0.0);
        if dt > 0.0 {
            for &hitter in &self.hitters {
                if let Some(hitbox) = world.get_mut::<Hitbox>(hitter)
                    && hitbox.on
                {
                    hitbox.count_window(dt);
                }
            }
        }
    }

    /// `hitter`'s sweep, with the entries it meets this step in `hits`, in
    /// sweep order: (t, target index); `None` for a hitter being despawned,
    /// disarmed or unplaced.
    fn collect(&mut self, world: &World, grid: &HitGrid, hitter: Entity) -> Option<Sweep> {
        self.hits.clear();
        if world.has::<Despawning>(hitter) {
            return None;
        }
        let hitbox = world.get::<Hitbox>(hitter)?;
        if !hitbox.is_armed() || !hitbox.on {
            return None;
        }
        let (shape, offset) = placed(world, hitter, hitbox);
        let sweep = sweep_of(world, hitter, shape, offset)?;
        let (min, max) = sweep.bounds();
        grid.candidates(min, max, &mut self.candidates);
        // Under a `Floors` table, a hurtbox on another floor is out of its
        // reach (redo 8.13).
        let floor = world
            .has_resource::<Floors>()
            .then(|| floor_of(world, hitter));
        for &index in &self.candidates {
            let entry = &grid.entries()[index as usize];
            if hitbox.has_hit(entry.entity)
                || floor.is_some_and(|floor| floor_of(world, entry.entity) != floor)
                || spares(world, hitter, entry.entity)
                || !hitbox.filter.matches(world.get::<Tags>(entry.entity))
            {
                continue;
            }
            if let Some(t) = first_contact(&sweep, &entry.sweep) {
                self.hits.push((t, index));
            }
        }
        self.hits
            .sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        Some(sweep)
    }

    /// Lands `hits` in order, each marked so the activation hits it once.
    fn land(&mut self, world: &mut World, grid: &HitGrid, hitter: Entity, sweep: &Sweep) {
        if self.hits.is_empty() {
            return;
        }
        let (damage, tags, knockback, typed) = {
            let hitbox = world.get::<Hitbox>(hitter).unwrap();
            (
                hitbox.damage,
                hitbox.tags.clone(),
                hitbox.knockback,
                hitbox.typed.clone(),
            )
        };
        for &(t, index) in &self.hits {
            let entry = grid.entries()[index as usize];
            world
                .get_mut::<Hitbox>(hitter)
                .unwrap()
                .mark_hit(entry.entity);
            strike(
                world,
                &Blow {
                    hitter,
                    target: entry.entity,
                    hitter_at: sweep.at(t),
                    target_at: entry.sweep.at(t),
                    relative: (sweep.end - sweep.start) - (entry.sweep.end - entry.sweep.start),
                    damage,
                    tags: &tags,
                    typed: typed.as_deref(),
                    knockback,
                },
            );
        }
    }
}

impl Inspectable for Hitbox {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        vec![
            (
                "hitbox",
                format!("{} at {}", self.shape.summary(), point(self.offset)),
            ),
            ("damage", damage_row(self.damage, self.parts())),
            (
                "hit",
                match self.window {
                    Some(window) if self.armed_left > 0.0 => format!(
                        "{} targets, armed {:.2} of {window:.2} s",
                        self.hit.len(),
                        self.armed_left
                    ),
                    Some(window) => format!(
                        "{} targets, disarmed ({window:.2} s window)",
                        self.hit.len()
                    ),
                    None => format!("{} targets", self.hit.len()),
                },
            ),
        ]
    }
}

/// A hit item's damage row: its damage, with a typed item's parts.
pub(crate) fn damage_row(damage: f32, parts: &[DamagePart]) -> String {
    if parts.is_empty() {
        format!("{damage}")
    } else {
        format!("{damage} of {}", parts_summary(parts))
    }
}

impl Inspectable for Hurtbox {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        vec![(
            "hurtbox",
            format!("{} at {}", self.shape.summary(), point(self.offset)),
        )]
    }
}

#[cfg(test)]
#[path = "../tests/hit.rs"]
mod tests;
