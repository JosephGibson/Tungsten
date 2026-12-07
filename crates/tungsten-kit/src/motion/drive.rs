//! The kit's motion write rule: what kind of body an entity is, which kit
//! mover drives a kinematic body, and the writes a mover makes, with the
//! warning it gives once per entity and reason when it skips one.
//!
//! Movers move roots before the physics step: a bodiless or static
//! entity's `Position`, by an increment, or a kinematic or dynamic body's
//! `Velocity`; never a `Transform.position` that the sync or the hierarchy
//! writes. A kinematic body has one driver, which writes its velocity every
//! step; the adders (the oscillator's position, a knockback) add to it, or
//! drive in its place when it has none.

use std::collections::HashSet;

use glam::Vec2;
use tungsten_core::components::SpriteFlip;
use tungsten_core::physics::{BodyKind, Collider, Position, RigidBody, Velocity};
use tungsten_core::{AssetRegistry, Entity, Orientation, PrefabRegistry, Sprite, Transform, World};

use crate::motion::follow::Follow;
use crate::motion::linear::LinearMotion;
use crate::motion::orbit::Orbit;
use crate::motion::oscillator::Oscillator;
use crate::motion::path::PathFollower;
use crate::motion::platformer::PlatformerController;
use crate::motion::steering::Steering;
use crate::motion::top_down::TopDownMover;
use crate::present::looks::sprite_centre;
use crate::transform::hierarchy::Parent;

/// What a mover may write on an entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Body {
    /// A child: the hierarchy writes its drawn point after the sync.
    Child,
    /// No body: its `Position` moves, with no cast.
    Bodiless,
    /// A static body: its `Position` moves as a bodiless entity's does.
    Static,
    /// A kinematic body with a `Velocity`, which its driver writes.
    Kinematic,
    /// A dynamic body with a `Velocity`, which the solver keeps.
    Dynamic,
    /// No `Position`, or a moving body without a `Velocity`.
    Unplaced,
}

/// The kind of body `entity` is, for a mover.
pub(crate) fn body_of(world: &World, entity: Entity) -> Body {
    if world.has::<Parent>(entity) {
        return Body::Child;
    }
    if !world.has::<Position>(entity) {
        return Body::Unplaced;
    }
    let moving = world.has::<Velocity>(entity);
    match world.get::<RigidBody>(entity).map(|body| body.kind) {
        None => Body::Bodiless,
        Some(BodyKind::Static) => Body::Static,
        Some(BodyKind::Kinematic) if moving => Body::Kinematic,
        Some(BodyKind::Dynamic) if moving => Body::Dynamic,
        Some(_) => Body::Unplaced,
    }
}

/// The kit mover that drives an entity's motion each step, read from its
/// components.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Driver {
    /// None: an oscillator or a knockback drives in its place.
    None,
    /// A path follower or a linear motion, which run before the oscillator
    /// and write the velocity it adds to.
    Early,
    /// A follower or an orbit, which run after the oscillator and set a
    /// goal with its offset folded in.
    Placer,
    /// A controller, a top-down mover or a steering that is on, which run
    /// after the oscillator and set the velocity outright.
    Late,
}

/// The kit mover that drives `entity`: a placer first, since it runs last
/// of the drivers and sets the point outright. A steering switched off
/// drives nothing.
pub(crate) fn driver_of(world: &World, entity: Entity) -> Driver {
    if world.has::<Follow>(entity) || world.has::<Orbit>(entity) {
        Driver::Placer
    } else if world.has::<PlatformerController>(entity)
        || world.has::<TopDownMover>(entity)
        || world.get::<Steering>(entity).is_some_and(Steering::is_on)
    {
        Driver::Late
    } else if world.has::<PathFollower>(entity) || world.has::<LinearMotion>(entity) {
        Driver::Early
    } else {
        Driver::None
    }
}

/// Whether a kit mover wrote `entity`'s motion before the knockback this
/// step: a driver, or an oscillator with a position channel.
pub(crate) fn driven(world: &World, entity: Entity) -> bool {
    driver_of(world, entity) != Driver::None
        || world
            .get::<Oscillator>(entity)
            .is_some_and(Oscillator::moves)
}

/// How a mover writes its step into a velocity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Write {
    /// It drives: its velocity replaces the last.
    Set,
    /// It adds to what a driver wrote this step.
    Add,
}

/// Moves a bodiless or static entity's `Position` by `delta`, and writes
/// `delta / dt` into its `Velocity` when it has one, so the readers of its
/// speed see the step's move.
pub(crate) fn step_position(world: &mut World, entity: Entity, delta: Vec2, dt: f32, write: Write) {
    if let Some(position) = world.get_mut::<Position>(entity) {
        position.0 += delta;
    }
    write_velocity(world, entity, delta / dt, write);
}

/// Writes `velocity` into `entity`'s `Velocity`, when it has one.
pub(crate) fn write_velocity(world: &mut World, entity: Entity, velocity: Vec2, write: Write) {
    if let Some(body) = world.get_mut::<Velocity>(entity) {
        match write {
            Write::Set => body.0 = velocity,
            Write::Add => body.0 += velocity,
        }
    }
}

/// Where `entity` is: its `Position`, else its `Transform.position`.
pub(crate) fn point_of(world: &World, entity: Entity) -> Option<Vec2> {
    world
        .get::<Position>(entity)
        .map(|position| position.0)
        .or_else(|| world.get::<Transform>(entity).map(|t| t.position))
}

/// Where `entity`'s centre is: its collider's centre on its body, else its
/// sprite's drawn centre (the default extract's, by its asset's size and
/// anchor, its `Transform`'s scale and turn and its flip), else its point,
/// its `Position` or its `Transform.position`; `None` for an entity with
/// none of them. A spawn `centred` on its user puts its prefab's centre here.
///
/// Under the isometric view ([`Orientation`], redo 8.12) a sprite's art
/// pixels are no ground distance: the sprite's centre is its ground point,
/// `Transform.position`, and a centred spawn lands its own there.
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::physics::{Collider, Position};
/// use tungsten_core::{Transform, World};
/// use tungsten_kit::centre_of;
///
/// let mut world = World::new();
/// let box_ = Collider::aabb(Vec2::new(8.0, 8.0)).with_offset(Vec2::new(0.0, -8.0));
/// let crate_ = world.spawn_with((Position::new(10.0, 20.0), box_));
/// assert_eq!(centre_of(&world, crate_), Some(Vec2::new(10.0, 12.0)));
/// let mark = world.spawn_with((Transform::from_position(Vec2::new(5.0, 5.0)),));
/// assert_eq!(centre_of(&world, mark), Some(Vec2::new(5.0, 5.0)), "no sprite: its point");
/// ```
#[must_use]
pub fn centre_of(world: &World, entity: Entity) -> Option<Vec2> {
    if let (Some(position), Some(collider)) =
        (world.get::<Position>(entity), world.get::<Collider>(entity))
    {
        return Some(collider.center(position.0));
    }
    let iso = Orientation::of(world).is_isometric();
    let drawn = world.get::<Transform>(entity).and_then(|transform| {
        let sprite = world.get::<Sprite>(entity)?;
        if iso {
            return Some(transform.position);
        }
        let asset = world
            .get_resource::<AssetRegistry>()?
            .sprite(sprite.asset_id)?;
        let flip = world.get::<SpriteFlip>(entity).is_some_and(|flip| flip.0);
        Some(sprite_centre(asset, transform, flip))
    });
    drawn.or_else(|| point_of(world, entity))
}

/// Where prefab `id`'s centre sits from its point: its `rigid_body`'s
/// `offset`, or its `box`'s centre (redo 8.3); else, bodiless, the offset
/// of its own shape or `box`, its `hurtbox`'s,
/// `hitbox`'s, `pickup`'s or projectile `shape`'s, the first it has, art
/// loaded or not (7.13c's foes); else its sprite's drawn centre at the
/// prefab's `scale` with no turn or flip, as a spawn places it, by its
/// registered size and anchor or, headless, those noted for it
/// ([`AssetRegistry::sprite_size`]), else none; read from its registry
/// entry. Under the isometric view the sprite's gives none, as
/// [`centre_of`] reads a sprite's centre on its ground point.
pub(crate) fn prefab_centre(world: &World, id: &str) -> Vec2 {
    prefab_centre_scaled(world, id, 1.0)
}

/// [`prefab_centre`] for a spawn whose `hitbox` a sheet's area scales by
/// `hitbox` (√area, redo 8.7): a centre that comes from the hitbox's offset,
/// on a prefab with no `projectile`, scales with it, so the hitbox's centre
/// stays on the point.
pub(crate) fn prefab_centre_scaled(world: &World, id: &str, hitbox: f32) -> Vec2 {
    let Some(data) = world
        .get_resource::<PrefabRegistry>()
        .and_then(|prefabs| prefabs.get(id))
    else {
        return Vec2::ZERO;
    };
    // A `box` item sits at its sprite's box, at the prefab's scale (redo 8.3).
    let offset = |item: &serde_json::Value| {
        if let Some(name) = item.get("box").and_then(serde_json::Value::as_str) {
            return data
                .sprite_box(world, name)
                .map_or(Vec2::ZERO, |found| found.offset);
        }
        item.get("offset")
            .and_then(|offset| serde_json::from_value::<[f32; 2]>(offset.clone()).ok())
            .map_or(Vec2::ZERO, Vec2::from)
    };
    if let Some(body) = data.components.get("rigid_body") {
        return offset(body);
    }
    let shaped = ["hurtbox", "hitbox", "pickup"]
        .iter()
        .find_map(|name| data.components.get(*name))
        .or_else(|| {
            data.components.get("projectile").filter(|projectile| {
                projectile
                    .get("shape")
                    .is_some_and(|shape| !shape.is_null())
            })
        });
    if let Some(shape) = shaped {
        let from_hitbox = data
            .components
            .get("hitbox")
            .is_some_and(|hitbox| std::ptr::eq(hitbox, shape))
            && !data.components.contains_key("projectile");
        return if from_hitbox {
            offset(shape) * hitbox
        } else {
            offset(shape)
        };
    }
    if Orientation::of(world).is_isometric() {
        return Vec2::ZERO;
    }
    data.sprite
        .as_ref()
        .and_then(|sprite| {
            let assets = world.get_resource::<AssetRegistry>()?;
            let id = assets.sprite_id(&sprite.asset_id)?;
            Some((assets.sprite_size(id)?, assets.sprite_anchor(id)))
        })
        .map_or(Vec2::ZERO, |((width, height), anchor)| {
            // At the prefab's own scale, unturned and unflipped, as its
            // spawn draws it: the anchor on the point, else the top-left.
            let scale = Vec2::from(data.scale);
            let size = Vec2::new(width as f32, height as f32) * scale;
            size * 0.5 - anchor.map_or(Vec2::ZERO, |anchor| Vec2::from(anchor) * scale)
        })
}

/// What prefab `id`'s registry entry says moves it: its `rigid_body`'s
/// kind and `gravity_scale` (1 when left out), and its `linear_motion`'s
/// acceleration when it has one.
pub(crate) struct PrefabMotion {
    pub(crate) dynamic: bool,
    pub(crate) gravity_scale: f32,
    pub(crate) acceleration: Option<Vec2>,
}

/// Prefab `id`'s [`PrefabMotion`]; `None` when it is not registered.
pub(crate) fn prefab_motion(world: &World, id: &str) -> Option<PrefabMotion> {
    let data = world.get_resource::<PrefabRegistry>()?.get(id)?;
    let body = data.components.get("rigid_body");
    let dynamic = body
        .and_then(|body| body.get("kind"))
        .and_then(|kind| kind.as_str())
        == Some("dynamic");
    let gravity_scale = body
        .and_then(|body| body.get("gravity_scale"))
        .and_then(serde_json::Value::as_f64)
        .map_or(1.0, |scale| scale as f32);
    let acceleration = data.components.get("linear_motion").map(|motion| {
        motion
            .get("acceleration")
            .and_then(|acceleration| serde_json::from_value::<[f32; 2]>(acceleration.clone()).ok())
            .map_or(Vec2::ZERO, Vec2::from)
    });
    Some(PrefabMotion {
        dynamic,
        gravity_scale,
        acceleration,
    })
}

/// Where `entity`'s movers leave it at the end of this step of `dt`: a
/// kinematic or dynamic body's `Position` plus its `Velocity` times the
/// step, since the step integrates those two kinds; a static body's or a
/// bodiless entity's `Position`, which the step leaves; else its
/// `Transform.position`.
pub(crate) fn placed_point(world: &World, entity: Entity, dt: f32) -> Option<Vec2> {
    let Some(position) = world.get::<Position>(entity) else {
        return world.get::<Transform>(entity).map(|t| t.position);
    };
    let integrated = world
        .get::<RigidBody>(entity)
        .is_some_and(|body| matches!(body.kind, BodyKind::Kinematic | BodyKind::Dynamic));
    match world.get::<Velocity>(entity) {
        Some(velocity) if integrated => Some(position.0 + velocity.0 * dt),
        _ => Some(position.0),
    }
}

/// Why a mover skipped an entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Skip {
    Child,
    Unplaced,
    Static,
    Dynamic,
    LateDriver,
}

impl Skip {
    fn why(self) -> &'static str {
        match self {
            Skip::Child => "a child, whose point its parent's offset places",
            Skip::Unplaced => "no Position, or a moving body without a Velocity",
            Skip::Static => "a static body",
            Skip::Dynamic => "a dynamic body, which keeps its own velocity",
            Skip::LateDriver => {
                "a kinematic body whose controller, top-down mover or steering sets its velocity after it"
            }
        }
    }
}

/// The skips a system has warned about, once per entity and reason.
#[derive(Debug, Default)]
pub(crate) struct Warned(HashSet<(Entity, Skip)>);

impl Warned {
    /// Warns that `item` skipped `entity`, the first time for that reason.
    pub(crate) fn skip(&mut self, item: &str, entity: Entity, skip: Skip) {
        if self.0.insert((entity, skip)) {
            log::warn!("{item} on {entity:?}: {}; skipped", skip.why());
        }
    }
}
