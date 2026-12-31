//! Depth sort: a sprite's draw order taken from how low it stands, so what
//! stands lower draws in front.

use serde::{Deserialize, Serialize};
use tungsten_core::{
    Entity, Orientation, Plugin, Schedule, SpawnContext, Sprite, Transform, World, system,
};

use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, RPG, SIM, TOP_DOWN, describe,
    round_trip,
};
use crate::foundation::finite;
use crate::foundation::inspect::register_rows_with;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::present::at_point::AtPoint;
use crate::transform::hierarchy::Parent;

/// [`DepthSortPlugin`]'s system, in the present phase.
pub const DEPTH_SORT: &str = "depth_sort";

/// The scene component the plugin registers.
const DEPTH_SORT_COMPONENT: &str = "depth_sort";

/// Sorts its entity's sprite by how low it stands: in a top-down or grid
/// view, a character in front of a crate above it and behind one below.
/// Each frame [`DepthSortPlugin`]'s system sets
/// `Sprite.z_order = base + round(Transform.position.y + offset)`, clamped to
/// the `i32` range, so what stands lower draws later; the default extract
/// sorts by `(z_order, entity)` as ever. The offset is the feet's distance
/// below the drawn point, the sprite's top-left, such as its height; the
/// base lifts a layer of sorted sprites over another. It needs a `Sprite`,
/// writes nothing else, and works on children.
///
/// Under the isometric view ([`Orientation`], redo 8.12) it sorts on the
/// view's y, `Orientation::to_view(position).y`, half the ground's x + y,
/// so what stands nearer the screen's bottom draws in front; the offset is
/// then view pixels.
///
/// A child that follows a point of its parent's picture
/// ([`AtPoint`](crate::AtPoint)) stands where its parent does, however high
/// the point: it takes its parent's `z_order` and one more, or one less
/// while the point is the `_behind` one, and never changes sides. Its base
/// is then steps further the same way, under 0 as none: a lamp of base 1
/// leaves room for a flame that hangs on it. Its offset counts for nothing.
/// Under a parent without a `Sprite` it sorts as the rest do.
///
/// Scene name `depth_sort`: `{ "offset": 32, "base": 0 }`, `offset` in
/// world pixels (view pixels under the isometric view) and `base` a whole
/// number, both 0 by default. It is data: a
/// game's save can hold it.
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::{Plugin, Schedule, Sprite, SpriteAssetId, Stage, Transform, World};
/// use tungsten_kit::{DepthSort, DepthSortPlugin};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// DepthSortPlugin.build(&mut schedule, &mut world);
/// schedule.resolve().unwrap();
///
/// // A 32 px tall character, sorted on its feet, over the floor's layer.
/// let sort = DepthSort::new().with_offset(32.0).with_base(1000);
/// let hero = world.spawn_with((
///     sort,
///     Transform::from_position(Vec2::new(40.0, 100.4)),
///     Sprite::new(SpriteAssetId::new(0)),
/// ));
/// schedule.run_stage(Stage::PostUpdate, &mut world, |_, _| {});
/// assert_eq!(world.get::<Sprite>(hero).unwrap().z_order, 1132);
///
/// let saved = serde_json::to_value(sort).unwrap();
/// assert_eq!(saved, serde_json::json!({ "offset": 32.0, "base": 1000 }));
/// assert_eq!(serde_json::from_value::<DepthSort>(saved).unwrap(), sort);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "DepthSortDef", into = "DepthSortDef")]
pub struct DepthSort {
    offset: f32,
    base: i32,
}

impl Default for DepthSort {
    fn default() -> Self {
        Self::new()
    }
}

impl DepthSort {
    /// A sort on the drawn point, from a base of 0.
    #[must_use]
    pub fn new() -> Self {
        Self {
            offset: 0.0,
            base: 0,
        }
    }

    /// The sort, on the point `offset` world pixels below the drawn point
    /// (view pixels under the isometric view).
    ///
    /// # Panics
    ///
    /// When `offset` is not finite.
    #[must_use]
    #[track_caller]
    pub fn with_offset(mut self, offset: f32) -> Self {
        assert!(
            offset.is_finite(),
            "DepthSort::with_offset: offset must be finite (got {offset})"
        );
        self.offset = offset;
        self
    }

    /// The sort, from `base`: what sorts over another layer of sorted
    /// sprites.
    #[must_use]
    pub fn with_base(mut self, base: i32) -> Self {
        self.base = base;
        self
    }
}

/// Registers the `depth_sort` scene component and [`DEPTH_SORT`] in the
/// present phase. Its system sets every [`DepthSort`] sprite's `z_order`
/// once a frame.
#[derive(Debug, Default, Clone, Copy)]
pub struct DepthSortPlugin;

impl Plugin for DepthSortPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows_with(world, "DepthSort", |world: &World, entity: Entity| {
            let Some(sort) = world.get::<DepthSort>(entity) else {
                return Vec::new();
            };
            let z_order = world.get::<Sprite>(entity).map_or_else(
                || "no sprite".to_string(),
                |sprite| sprite.z_order.to_string(),
            );
            vec![
                ("offset", format!("{:.1}", sort.offset)),
                ("base", sort.base.to_string()),
                ("z_order", z_order),
            ]
        });
        describe(
            world,
            ComponentDescription::new(
                DEPTH_SORT_COMPONENT,
                "Sorts the entity's sprite by how low it stands: z_order = base + round(y + offset), y how far down the screen its point draws (under the isometric view, half its ground x + y), so what stands lower draws in front; a child on a point of its parent's picture (`at_point`) draws one step in front of its parent instead, or behind it from the `_behind` point.",
            )
            .field(
                FieldDescription::new(
                    "offset",
                    FieldType::F32 {
                        min: Bound::Open,
                        max: Bound::Open,
                    },
                    "world pixels from the drawn point down to the feet, such as the sprite's height; view pixels under the isometric view",
                )
                .default("0.0"),
            )
            .field(
                FieldDescription::new(
                    "base",
                    FieldType::I64 {
                        min: Some(i64::from(i32::MIN)),
                        max: Some(i64::from(i32::MAX)),
                    },
                    "added to the sort, lifting a layer over another; for a child on a point, more steps from its parent, under 0 as none",
                )
                .default("0"),
            )
            .genre(TOP_DOWN)
            .genre(RPG)
            .genre(ARPG)
            .genre(SIM)
            .sample("{}")
            .roundtrip(round_trip::<DepthSortDef>),
        );
        world.register_component_with(
            DEPTH_SORT_COMPONENT,
            |def: DepthSortDef, _: &SpawnContext<'_>| {
                (DepthSort::new().with_offset(def.offset).with_base(def.base),)
            },
        );
        let mut hung = Vec::new();
        schedule.add(
            Phase::Present.stage(),
            Phase::Present.join(system(DEPTH_SORT, move |world: &mut World| {
                depth_sort(world, &mut hung);
            })),
        );
    }
}

/// `components.depth_sort` as a scene and a save write it.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DepthSortDef {
    #[serde(default, deserialize_with = "finite")]
    offset: f32,
    #[serde(default)]
    base: i32,
}

impl From<DepthSortDef> for DepthSort {
    fn from(def: DepthSortDef) -> Self {
        Self {
            offset: def.offset,
            base: def.base,
        }
    }
}

impl From<DepthSort> for DepthSortDef {
    fn from(sort: DepthSort) -> Self {
        Self {
            offset: sort.offset,
            base: sort.base,
        }
    }
}

/// Sets every depth-sorted sprite's `z_order` from how low it stands: on
/// the view's y under the isometric view. Then those on a point of their
/// parent's picture, `hung` with the steps between, take the parent's: once
/// each, and again while a parent that hangs itself has moved, so the order
/// they come in is all one.
fn depth_sort(world: &mut World, hung: &mut Vec<(Entity, Entity, i32)>) {
    let orientation = Orientation::of(world);
    for (sort, transform, sprite) in world.query_mut::<(&DepthSort, &Transform, &mut Sprite)>() {
        // The plain view's y is the ground's own.
        let y = orientation.to_view(transform.position).y;
        let depth = f64::from(sort.base) + (f64::from(y) + f64::from(sort.offset)).round();
        sprite.z_order = depth.clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32;
    }
    hung.clear();
    // Few Worlds hang what they sort; the others run no query more for it.
    if world.has_any::<DepthSort>() && world.has_any::<AtPoint>() {
        let found = world.query::<(Entity, &DepthSort, &AtPoint, &Parent)>();
        hung.extend(found.map(|(child, sort, at, parent)| {
            let steps = sort.base.max(0).saturating_add(1);
            let steps = if at.is_behind() { -steps } else { steps };
            (child, parent.entity(), steps)
        }));
    }
    for _ in 0..hung.len() {
        let mut moved = false;
        for &(child, holder, steps) in hung.iter() {
            let holder = world.get::<Sprite>(holder).map(|sprite| sprite.z_order);
            if let (Some(z), Some(sprite)) = (holder, world.get_mut::<Sprite>(child)) {
                let z = z.saturating_add(steps);
                moved |= sprite.z_order != z;
                sprite.z_order = z;
            }
        }
        if !moved {
            break;
        }
    }
}

#[cfg(test)]
#[path = "../tests/depth.rs"]
mod tests;
