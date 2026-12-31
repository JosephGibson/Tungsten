//! The point follower (redo 8.3): a child at a named point of its parent's
//! drawn sprite, each frame after the animator shows its frame.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::{
    AssetRegistry, Entity, Floors, Inspectable, Plugin, Schedule, SpawnContext, Sprite, Transform,
    World, frame_point, sprite_spot, system,
};

use crate::foundation::describe::{
    ARPG, ComponentDescription, FieldDescription, FieldType, PLATFORMER, TOP_DOWN, describe,
    round_trip,
};
use crate::foundation::inspect::{point as show, register_rows};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::lifecycle::hit_stop::HIT_STOP_PRESENT;
use crate::overlap::hit::{MAX_EXTENT, checked_offset};
use crate::present::animation::ANIMATION_TICK;
use crate::present::character::CHARACTER_ANIMATOR;
use crate::present::depth::DEPTH_SORT;
use crate::present::looks::follow_floor;
use crate::transform::hierarchy::{Below, LocalOffset, Parent};

/// [`AtPointPlugin`]'s system, in the present phase after the animation
/// tick, the character animator and the hit stop's present, before the
/// depth sort.
pub const POINT_FOLLOW: &str = "point_follow";

/// The `at_point` scene component's name.
const AT_POINT: &str = "at_point";

/// What the point's name ends in on a frame that has it behind the body.
pub(crate) const BEHIND: &str = "_behind";

/// An entity that follows a named point of its parent's drawn sprite: a
/// child ([`Parent`]) put each frame where the parent's shown frame draws
/// the point plus its offset, both in the sprite's pixels, so they flip,
/// scale, turn and lift with the parent ([`sprite_spot`]). A frame that has
/// `<point>_behind` instead puts it there, and its
/// [`DepthSort`](crate::DepthSort) behind the parent, as a lamp hangs once
/// its bearer turns his back. The parent's own frame goes before the
/// pictures over it ([`SpriteLayers`](tungsten_core::SpriteLayers)), by
/// either name. A frame with neither puts it at the last point found;
/// before any, it stays where its parent holds it. What hangs from it
/// follows it in the same frame.
/// Under a [`Floors`] table it takes its parent's floor, so a light on it
/// lifts and hides with its parent. On an entity without a parent it does
/// nothing.
#[derive(Debug, Clone, PartialEq)]
pub struct AtPoint {
    point: String,
    offset: Vec2,
    /// The point on the last frame that had it, in the sprite's pixels, and
    /// whether it was the one behind.
    last: Option<([f32; 2], bool)>,
}

impl AtPoint {
    /// Following the parent's sprite point `point`.
    #[must_use]
    pub fn new(point: impl Into<String>) -> Self {
        Self {
            point: point.into(),
            offset: Vec2::ZERO,
            last: None,
        }
    }

    /// With `offset` sprite pixels from the point, flipped, scaled and
    /// turned with the parent.
    ///
    /// # Panics
    ///
    /// When `offset` is not finite and within ±16384 on each axis.
    #[must_use]
    #[track_caller]
    pub fn with_offset(mut self, offset: Vec2) -> Self {
        self.offset = checked_offset("AtPoint::with_offset", offset);
        self
    }

    /// The point it follows.
    #[must_use]
    pub fn point(&self) -> &str {
        &self.point
    }

    /// Its offset from the point, in the sprite's pixels.
    #[must_use]
    pub fn offset(&self) -> Vec2 {
        self.offset
    }

    /// Whether it hangs behind its parent: the last point found was the
    /// `_behind` one.
    pub(crate) fn is_behind(&self) -> bool {
        self.last.is_some_and(|(_, behind)| behind)
    }
}

/// Registers the `at_point` scene component and [`POINT_FOLLOW`] in the
/// present phase.
#[derive(Debug, Default, Clone, Copy)]
pub struct AtPointPlugin;

impl Plugin for AtPointPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<AtPoint>(world, "AtPoint");
        describe(
            world,
            ComponentDescription::new(
                AT_POINT,
                "Puts the entity, a child, where its parent's shown frame draws a named point plus an offset, each frame: both in the sprite's pixels, so they flip, scale, turn and lift with the parent; a frame with `<point>_behind` instead puts it there, and its `depth_sort` behind the parent, a frame with neither holds the last one found, what hangs from the entity follows it in the same frame, and under a floors table it takes its parent's floor.",
            )
            .field(FieldDescription::new(
                "point",
                FieldType::Text,
                "the parent's sprite point it follows, by name, not empty",
            ))
            .field(
                FieldDescription::new(
                    "offset",
                    FieldType::Vec2,
                    "sprite pixels from the point, flipped, scaled and turned with the parent, each axis within ±16384",
                )
                .default("[0.0, 0.0]"),
            )
            .genre(PLATFORMER)
            .genre(TOP_DOWN)
            .genre(ARPG)
            .sample(r#"{ "point": "hand" }"#)
            .roundtrip(round_trip::<AtPointDef>),
        );
        world.register_component_with(AT_POINT, |def: AtPointDef, _: &SpawnContext<'_>| {
            (AtPoint {
                point: def.point,
                offset: Vec2::from(def.offset),
                last: None,
            },)
        });
        let mut scratch = Follow::default();
        schedule.add(
            Phase::Present.stage(),
            Phase::Present.join(
                system(POINT_FOLLOW, move |world: &mut World| {
                    point_follow(world, &mut scratch);
                })
                .after_if_present(ANIMATION_TICK)
                .after_if_present(CHARACTER_ANIMATOR)
                .after_if_present(HIT_STOP_PRESENT)
                .before_if_present(DEPTH_SORT),
            ),
        );
    }
}

/// The follower's scratch, kept between frames.
#[derive(Default)]
struct Follow {
    found: Vec<(Entity, Entity)>,
    below: Below,
    /// The name asked for behind the body.
    name: String,
}

/// Puts each [`AtPoint`] child at its parent's point, as 01's lamps hang
/// from their owners: its [`LocalOffset`], which the next propagation
/// holds it at, and its `Transform` and its own children's for this frame,
/// the propagation having run. The result does not hang on the order the
/// followers come in: one below another is placed from wherever its holder
/// stands and moved with it. A World with none runs no query (`D-247`).
fn point_follow(world: &mut World, scratch: &mut Follow) {
    if !world.has_any::<AtPoint>() {
        return;
    }
    let floored = world.has_resource::<Floors>();
    let Follow { found, below, name } = scratch;
    found.clear();
    found.extend(
        world
            .query::<(Entity, &AtPoint, &Parent)>()
            .map(|(child, _, parent)| (child, parent.entity())),
    );
    for &(child, holder) in found.iter() {
        let shown = world.get::<AtPoint>(child).and_then(|at| {
            let own = |name: &str| own_point(world, holder, name);
            let point = own(&at.point).map(|point| (point, false)).or_else(|| {
                name.clear();
                name.extend([&at.point, BEHIND]);
                own(name)
                    .map(|point| (point, true))
                    .or_else(|| Some((frame_point(world, holder, &at.point)?, false)))
                    .or_else(|| Some((frame_point(world, holder, name)?, true)))
            });
            let ([x, y], _) = point.or(at.last)?;
            let place = sprite_spot(world, holder, [x + at.offset.x, y + at.offset.y])?;
            Some((point, place))
        });
        if let Some((point, place)) = shown {
            if let (Some(point), Some(at)) = (point, world.get_mut::<AtPoint>(child)) {
                at.last = Some(point);
            }
            let origin = world
                .get::<Transform>(holder)
                .map_or(place, |transform| transform.position);
            if let Some(local) = world.get_mut::<LocalOffset>(child) {
                local.0 = place - origin;
            }
            if let Some(transform) = world.get_mut::<Transform>(child) {
                transform.position = place;
            }
            below.place(world, child);
        }
        follow_floor(world, floored, holder, child);
    }
}

/// The point `name` of `holder`'s own frame alone, not of a picture over it.
fn own_point(world: &World, holder: Entity, name: &str) -> Option<[f32; 2]> {
    let shown = world.get::<Sprite>(holder)?.asset_id;
    let assets = world.get_resource::<AssetRegistry>()?;
    assets.sprite(shown)?.point(name)
}

/// `components.at_point` as a scene writes it.
#[derive(Serialize, Deserialize)]
#[serde(try_from = "AtPointScene")]
struct AtPointDef {
    point: String,
    offset: [f32; 2],
}

/// `components.at_point` before its rules.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AtPointScene {
    point: String,
    #[serde(default)]
    offset: [f32; 2],
}

impl TryFrom<AtPointScene> for AtPointDef {
    type Error = String;

    fn try_from(scene: AtPointScene) -> Result<Self, Self::Error> {
        if scene.point.is_empty() {
            return Err("`point`: a sprite point's name, not empty".to_owned());
        }
        if !scene
            .offset
            .iter()
            .all(|v| v.is_finite() && v.abs() <= MAX_EXTENT)
        {
            let [x, y] = scene.offset;
            return Err(format!(
                "`offset`: each axis finite and within ±{MAX_EXTENT} (got [{x}, {y}])"
            ));
        }
        Ok(Self {
            point: scene.point,
            offset: scene.offset,
        })
    }
}

impl Inspectable for AtPoint {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        vec![(
            "at_point",
            format!("{} + {}", self.point, show(self.offset)),
        )]
    }
}

#[cfg(test)]
#[path = "../tests/at_point.rs"]
mod tests;
