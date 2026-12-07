//! Body points (redo 8.3): named offsets from an entity's point, written
//! as drawn facing right, and [`point`], which reads one where the entity
//! stands, mirrored while its [`Facing`] faces left.

use std::collections::BTreeMap;
use std::fmt;

use glam::Vec2;
use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::{Deserialize, Serialize, Serializer};
use tungsten_core::{
    CheckContext, Entity, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext, World,
};

use crate::foundation::describe::{
    ARPG, ComponentDescription, FieldDescription, FieldType, PLATFORMER, describe, round_trip,
};
use crate::foundation::inspect::{point as show, register_rows};
use crate::motion::drive::point_of;
use crate::present::facing::Facing;

/// The `points` scene component's name.
const POINTS: &str = "points";

/// The value that reads the spawn's sprite's points.
const SPRITE: &str = "sprite";

/// The most a point's axis reaches from its entity's point, in world
/// pixels.
const MAX_OFFSET: f32 = 16_384.0;

/// The form of `points`, as the snapshot prints it.
pub(crate) const POINTS_FORM: &str = "`{ \"<name>\": [x, y] }` or `\"sprite\"`";

/// Named points on an entity's body: offsets from its point, in world
/// pixels, as drawn facing right (y down, as the world). [`point`] reads
/// one where the entity stands, mirrored while it faces left.
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::{Position, World};
/// use tungsten_kit::{BodyPoints, point};
///
/// let mut world = World::new();
/// let hero = world.spawn_with((
///     Position::new(10.0, 20.0),
///     BodyPoints::new().with("hand", Vec2::new(6.0, -4.0)),
/// ));
/// assert_eq!(point(&world, hero, "hand"), Some(Vec2::new(16.0, 16.0)));
/// assert_eq!(point(&world, hero, "foot"), None);
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BodyPoints {
    points: BTreeMap<String, Vec2>,
}

impl BodyPoints {
    /// No points.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// With point `name` at `offset` from the entity's point, as drawn
    /// facing right; a name given twice keeps the last.
    #[must_use]
    pub fn with(mut self, name: impl Into<String>, offset: Vec2) -> Self {
        self.points.insert(name.into(), offset);
        self
    }

    /// Point `name`'s offset as written, facing right; `None` without it.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<Vec2> {
        self.points.get(name).copied()
    }

    /// Each point's name and offset as written, by name.
    pub fn iter(&self) -> impl Iterator<Item = (&str, Vec2)> {
        self.points
            .iter()
            .map(|(name, offset)| (name.as_str(), *offset))
    }
}

/// Where `entity`'s point `name` is: its `Position` (its
/// `Transform.position` without one) plus the point's offset, the offset's
/// x negated while its [`Facing`] faces left, as a hitbox's `mirror` does.
/// `None` without [`BodyPoints`] naming it, or without a place. It reads
/// `Position`, so fixed-step code reads it as the step left it.
#[must_use]
pub fn point(world: &World, entity: Entity, name: &str) -> Option<Vec2> {
    let offset = world.get::<BodyPoints>(entity)?.get(name)?;
    let at = point_of(world, entity)?;
    let left = world
        .get::<Facing>(entity)
        .is_some_and(|facing| facing.direction().x < 0.0);
    Some(
        at + if left {
            Vec2::new(-offset.x, offset.y)
        } else {
            offset
        },
    )
}

/// Registers the `points` scene component and [`BodyPoints`]' inspector
/// rows. It adds no system: [`point`] reads the points where it is asked.
#[derive(Debug, Default, Clone, Copy)]
pub struct PointsPlugin;

impl Plugin for PointsPlugin {
    fn build(&self, _: &mut Schedule, world: &mut World) {
        register_rows::<BodyPoints>(world, "BodyPoints");
        describe(
            world,
            ComponentDescription::new(
                POINTS,
                "Named points on the body, offsets from the entity's point as drawn facing right; `point` reads one mirrored while the entity faces left.",
            )
            .field(FieldDescription::new(
                POINTS,
                FieldType::Object(POINTS_FORM),
                "the value itself: each name's `[x, y]` in world pixels, y down, each axis within ±16384, at least one, names not empty; or `\"sprite\"`, every point of the sprite of the prefab or entry less its anchor (its top-left without one), times the spawn's scale, the load refusing it without a sprite",
            ))
            .genre(PLATFORMER)
            .genre(ARPG)
            .sample(r#"{ "hand": [6.0, -10.0] }"#)
            .roundtrip(round_trip::<PointsDef>),
        );
        world.register_component_with_check(POINTS, PointsDef::check, |def, at| (def.build(at),));
    }
}

/// `components.points` as a scene writes it.
#[derive(Debug, Clone, PartialEq)]
enum PointsDef {
    /// Each name's offset, as drawn facing right.
    Given(BTreeMap<String, [f32; 2]>),
    /// Every point of the spawn's sprite.
    Sprite,
}

impl PointsDef {
    /// `"sprite"` needs a sprite to read, the prefab's or the entry's.
    fn check(&self, at: &CheckContext<'_>) -> Result<(), MissingAsset> {
        if matches!(self, Self::Sprite) && at.sprite().is_none() {
            return Err(MissingAsset::new("", "sprite", SPRITE)
                .with_note(" (no sprite to read the points from)"));
        }
        Ok(())
    }

    /// The points on a spawn: as given, or the sprite's at the spawn's
    /// scale, none for a sprite without them.
    fn build(self, at: &SpawnContext<'_>) -> BodyPoints {
        let points = match self {
            Self::Given(points) => points
                .into_iter()
                .map(|(name, offset)| (name, Vec2::from(offset)))
                .collect(),
            Self::Sprite => {
                let scale = at.transform().scale;
                at.sprite_shape().map_or_else(BTreeMap::new, |shape| {
                    shape
                        .points
                        .keys()
                        .filter_map(|name| Some((name.clone(), shape.point(name, scale)?)))
                        .collect()
                })
            }
        };
        BodyPoints { points }
    }
}

impl Serialize for PointsDef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Given(points) => points.serialize(serializer),
            Self::Sprite => serializer.serialize_str(SPRITE),
        }
    }
}

impl<'de> Deserialize<'de> for PointsDef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(PointsVisitor)
    }
}

/// Reads `"sprite"` or an object of points.
struct PointsVisitor;

impl<'de> Visitor<'de> for PointsVisitor {
    type Value = PointsDef;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("`\"sprite\"` or an object of points, each `[x, y]`")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<PointsDef, E> {
        if value == SPRITE {
            Ok(PointsDef::Sprite)
        } else {
            Err(E::invalid_value(de::Unexpected::Str(value), &self))
        }
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<PointsDef, A::Error> {
        let mut points = BTreeMap::new();
        while let Some((name, offset)) = map.next_entry::<String, [f32; 2]>()? {
            if name.is_empty() {
                return Err(de::Error::custom("a point's name, not empty"));
            }
            if !offset
                .iter()
                .all(|v| v.is_finite() && v.abs() <= MAX_OFFSET)
            {
                return Err(de::Error::custom(format!(
                    "point `{name}`: each axis finite, within ±{MAX_OFFSET}"
                )));
            }
            if points.insert(name.clone(), offset).is_some() {
                return Err(de::Error::custom(format!("point `{name}` given twice")));
            }
        }
        if points.is_empty() {
            return Err(de::Error::custom(
                "no points: name at least one, or give `\"sprite\"`",
            ));
        }
        Ok(PointsDef::Given(points))
    }
}

impl Inspectable for BodyPoints {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let text = if self.points.is_empty() {
            "none".to_owned()
        } else {
            self.iter()
                .map(|(name, offset)| format!("{name} {}", show(offset)))
                .collect::<Vec<_>>()
                .join(", ")
        };
        vec![("points", text)]
    }
}

#[cfg(test)]
#[path = "../tests/points.rs"]
mod tests;
