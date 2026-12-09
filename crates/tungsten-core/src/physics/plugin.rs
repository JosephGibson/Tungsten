//! The physics plugin: the snapshot and the step at the fixed stage, the
//! one-way, interpolating sync to `Transform` after update, the collision
//! and sensor event queues and the `rigid_body` scene component. A plugin
//! whose every need is met by core, so it lives here (the kit's shape,
//! `D-007`).

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::assets::BoxShape;
use crate::component_registry::{CheckContext, MissingAsset, SpawnContext};
use crate::components::Transform;
use crate::ecs::World;
use crate::physics::{
    Collider, CollisionEvent, PhysicsBuffers, PhysicsLayers, PhysicsMaterials, Position,
    PrevPosition, RigidBody, RigidBodyBundle, SensorEntered, SensorExited, Shape, Spin, Velocity,
    physics_step,
};
use crate::save::SaveOptions;
use crate::schedule::{Plugin, Schedule, Stage, system};
use crate::time::Time;

/// `physics_prev_snapshot` in `FixedUpdate`, before `physics_step`.
pub const PHYSICS_PREV_SNAPSHOT: &str = "physics_prev_snapshot";
/// `physics_step` in `FixedUpdate`.
pub const PHYSICS_STEP: &str = "physics_step";
/// [`physics_sync`] in `PostUpdate`, before every other engine system there.
pub const PHYSICS_SYNC: &str = "physics_sync";

/// Registers [`PHYSICS_PREV_SNAPSHOT`] and [`PHYSICS_STEP`] after it in
/// `FixedUpdate`, [`PHYSICS_SYNC`] in `PostUpdate`,
/// `EventQueue<CollisionEvent>`, `EventQueue<SensorEntered>`,
/// `EventQueue<SensorExited>`, the saved components `position`, `velocity`
/// and `spin` (each through a saved form of its own), and the
/// `rigid_body` scene component, which
/// spawns a [`RigidBodyBundle`] at the entry's position
/// ([`component_registry`](crate::component_registry)), its layer and
/// material names checked against the World's [`PhysicsLayers`] and
/// [`PhysicsMaterials`]. The snapshot is
/// registered first, so it heads the stage ahead of a game's fixed systems,
/// which `DefaultPlugins` builds before. `PhysicsConfig` stays the app's
/// resource, so a game edits it before or after adding the plugin.
/// [`ContactBegan`](crate::physics::ContactBegan) and
/// [`ContactEnded`](crate::physics::ContactEnded) are the game's to
/// register: the step keeps the contact record only while either queue
/// exists.
#[derive(Debug, Default, Clone, Copy)]
pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        world.register_event::<CollisionEvent>();
        world.register_event::<SensorEntered>();
        world.register_event::<SensorExited>();
        world.register_component_with_check(RIGID_BODY, check_rigid_body, spawn_rigid_body);
        world.register_saved_with("position", SaveOptions::<Position>::form::<SavedVec>());
        world.register_saved_with("velocity", SaveOptions::<Velocity>::form::<SavedVec>());
        world.register_saved_with("spin", SaveOptions::<Spin>::form::<SavedSpin>());
        schedule.add(
            Stage::FixedUpdate,
            system(PHYSICS_PREV_SNAPSHOT, physics_prev_snapshot),
        );
        schedule.add(
            Stage::FixedUpdate,
            system(PHYSICS_STEP, physics_step).after(PHYSICS_PREV_SNAPSHOT),
        );
        schedule.add(Stage::PostUpdate, system(PHYSICS_SYNC, physics_sync));
    }
}

/// Copies each body's `Position` into its [`PrevPosition`], and, once a
/// step has turned a spinner, each [`Spin`]'s angle into its `prev_angle`:
/// the history a fixed step starts from. `PhysicsPlugin` runs it first in `fixed_update` under
/// [`PHYSICS_PREV_SNAPSHOT`], so a step's history spans whatever moves the
/// body in that step, gameplay's writes and the solve.
pub fn physics_prev_snapshot(world: &mut World) {
    world
        .query_mut_slices::<(&mut PrevPosition, &Position)>()
        .for_each(|(_, (prevs, positions))| {
            prevs
                .iter_mut()
                .zip(positions)
                .for_each(|(prev, position)| prev.0 = position.0);
        });
    if spinning(world) {
        for spin in world.query_mut::<&mut Spin>() {
            spin.prev_angle = spin.angle;
        }
    }
}

/// Whether the last step turned a spinner, so `Spin`s need their history and
/// their drawing: a world without one never queries them.
fn spinning(world: &World) -> bool {
    world
        .get_resource::<PhysicsBuffers>()
        .is_some_and(PhysicsBuffers::has_spins)
}

/// Draws each body: writes `Transform.position` as
/// `prev + (cur - prev) * alpha` ([`Time::alpha`]) for an entity with a
/// [`PrevPosition`] while [`Time::interpolate`] is on, and as its `Position`
/// otherwise and in a world without `Time`; and, once a step has turned a
/// spinner, `Transform.rotation` from a [`Spin`] the same way, its
/// `prev_angle` to its `angle`. Never writes `Position` or `Spin` (`D-033`).
pub fn physics_sync(world: &mut World) {
    let alpha = world
        .get_resource::<Time>()
        .filter(|time| time.interpolate())
        .map(Time::alpha);
    // The slice form with `for_each` at both levels keeps the row loop in
    // registers (`D-135`); whether the history column exists is per
    // archetype.
    world
        .query_mut_slices::<(&mut Transform, &Position, Option<&PrevPosition>)>()
        .for_each(|(_, (transforms, positions, prevs))| match (alpha, prevs) {
            (Some(alpha), Some(prevs)) => transforms.iter_mut().zip(positions).zip(prevs).for_each(
                |((transform, position), prev)| {
                    transform.position = prev.0 + (position.0 - prev.0) * alpha;
                },
            ),
            _ => transforms
                .iter_mut()
                .zip(positions)
                .for_each(|(transform, position)| transform.position = position.0),
        });
    if spinning(world) {
        for (transform, spin) in world.query_mut::<(&mut Transform, &Spin)>() {
            transform.rotation = match alpha {
                Some(alpha) => spin.prev_angle + (spin.angle - spin.prev_angle) * alpha,
                None => spin.angle,
            };
        }
    }
}

/// The scene component [`PhysicsPlugin`] registers.
const RIGID_BODY: &str = "rigid_body";

/// `Position` and `Velocity` in a save: `[x, y]`.
#[derive(Serialize, Deserialize)]
struct SavedVec([f32; 2]);

impl From<&Position> for SavedVec {
    fn from(position: &Position) -> Self {
        Self(position.0.to_array())
    }
}

impl From<SavedVec> for Position {
    fn from(saved: SavedVec) -> Self {
        Self(Vec2::from_array(saved.0))
    }
}

impl From<&Velocity> for SavedVec {
    fn from(velocity: &Velocity) -> Self {
        Self(velocity.0.to_array())
    }
}

impl From<SavedVec> for Velocity {
    fn from(saved: SavedVec) -> Self {
        Self(Vec2::from_array(saved.0))
    }
}

/// `Spin` in a save, its history included, so a restore draws no jump.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedSpin {
    angle: f32,
    angular_velocity: f32,
    prev_angle: f32,
}

impl From<&Spin> for SavedSpin {
    fn from(spin: &Spin) -> Self {
        Self {
            angle: spin.angle,
            angular_velocity: spin.angular_velocity,
            prev_angle: spin.prev_angle,
        }
    }
}

impl From<SavedSpin> for Spin {
    fn from(saved: SavedSpin) -> Self {
        Self {
            angle: saved.angle,
            angular_velocity: saved.angular_velocity,
            prev_angle: saved.prev_angle,
        }
    }
}

/// The largest collider size and offset a scene names, in pixels: with the
/// transform's ±2^24, a scene's bodies stay inside the broadphase's `i32`
/// cells.
const MAX_BODY_EXTENT: f32 = 16_384.0;

/// `rigid_body.kind`.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum SceneBodyKind {
    Dynamic,
    Static,
    Kinematic,
    Sensor,
}

/// `rigid_body.shape`.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum SceneShape {
    Aabb { half_extents: [f32; 2] },
    Circle { radius: f32 },
}

/// One entry of `rigid_body.layers` or `rigid_body.mask`: a layer number,
/// 0 to 31, or a physics layer's name ([`PhysicsLayers`]).
enum SceneLayer {
    Number(u32),
    Name(String),
}

impl<'de> Deserialize<'de> for SceneLayer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Entry;

        impl serde::de::Visitor<'_> for Entry {
            type Value = SceneLayer;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a layer number 0 to 31 or a physics layer name")
            }

            fn visit_u64<E: serde::de::Error>(self, layer: u64) -> Result<SceneLayer, E> {
                if layer < u64::from(u32::BITS) {
                    Ok(SceneLayer::Number(layer as u32))
                } else {
                    Err(E::custom(format_args!(
                        "a layer must be 0 to 31 (got {layer})"
                    )))
                }
            }

            fn visit_i64<E: serde::de::Error>(self, layer: i64) -> Result<SceneLayer, E> {
                match u64::try_from(layer) {
                    Ok(layer) => self.visit_u64(layer),
                    Err(_) => Err(E::invalid_value(
                        serde::de::Unexpected::Signed(layer),
                        &self,
                    )),
                }
            }

            fn visit_str<E: serde::de::Error>(self, name: &str) -> Result<SceneLayer, E> {
                Ok(SceneLayer::Name(name.to_owned()))
            }
        }

        deserializer.deserialize_any(Entry)
    }
}

/// `rigid_body.layers` or `rigid_body.mask` as written: the bits of its
/// numbers, and its names with their places in the list, which resolve at
/// spawn.
struct SceneLayers {
    bits: u32,
    names: Vec<(usize, String)>,
}

impl<'de> Deserialize<'de> for SceneLayers {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct List;

        impl<'de> serde::de::Visitor<'de> for List {
            type Value = SceneLayers;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a sequence")
            }

            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<SceneLayers, A::Error> {
                // The numbers take the buffer a list of `u32` would, sized as
                // serde sizes one, so a list of numbers allocates as it did
                // before names were read.
                const MAX_PREALLOC_BYTES: usize = 1024 * 1024;
                let capacity = seq
                    .size_hint()
                    .unwrap_or(0)
                    .min(MAX_PREALLOC_BYTES / size_of::<u32>());
                let mut numbers: Vec<u32> = Vec::with_capacity(capacity);
                let mut names = Vec::new();
                let mut at = 0;
                while let Some(entry) = seq.next_element::<SceneLayer>()? {
                    match entry {
                        SceneLayer::Number(layer) => numbers.push(layer),
                        SceneLayer::Name(name) => names.push((at, name)),
                    }
                    at += 1;
                }
                let bits = numbers.iter().fold(0, |bits, layer| bits | 1 << layer);
                Ok(SceneLayers { bits, names })
            }
        }

        deserializer.deserialize_seq(List)
    }
}

/// `components.rigid_body` as written.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RigidBodyFields {
    kind: SceneBodyKind,
    #[serde(default)]
    shape: Option<SceneShape>,
    /// One of the named boxes of the prefab's or entry's sprite, in place
    /// of `shape` and `offset` (redo 8.3).
    #[serde(default, rename = "box")]
    sprite_box: Option<String>,
    #[serde(default)]
    offset: Option<[f32; 2]>,
    /// A dynamic body's mass, 1 when missing; a kinematic body's reaction
    /// mass, which keeps its push ([`take_push`](super::take_push)), none
    /// when missing.
    mass: Option<f32>,
    /// The entry's own coefficients, over its material's; each 0 without
    /// either.
    restitution: Option<f32>,
    friction: Option<f32>,
    rolling: Option<f32>,
    /// A physics material's name ([`PhysicsMaterials`]).
    material: Option<String>,
    velocity: Option<[f32; 2]>,
    /// The layers the body is in; `[0]` when missing.
    layers: Option<SceneLayers>,
    /// The layers it meets; every layer when missing.
    mask: Option<SceneLayers>,
    /// A dynamic body's share of gravity; 1 when missing.
    gravity_scale: Option<f32>,
    /// A dynamic circle that rolls, spawned with a `Spin`.
    #[serde(default)]
    rolls: bool,
    /// A sensor swept over its step's move.
    #[serde(default)]
    swept: bool,
}

/// `components.rigid_body`, checked: the bundle's parts beside the entry's
/// position, and the names that resolve against the World at spawn.
#[derive(Deserialize)]
#[serde(try_from = "RigidBodyFields")]
struct RigidBodyDef {
    velocity: Option<Velocity>,
    collider: ColliderDef,
    /// The body with its numbered layers and its own coefficients.
    body: RigidBody,
    /// It rolls, so its spawn puts a `Spin`.
    rolls: bool,
    /// The layer names of `layers` and of `mask`, with their places.
    layer_names: Vec<(usize, String)>,
    mask_names: Vec<(usize, String)>,
    material: Option<String>,
    /// The entry's own coefficients, which its material's do not replace.
    restitution: Option<f32>,
    friction: Option<f32>,
    rolling: Option<f32>,
}

/// A body's collider as written: its own shape and offset, or a box of the
/// spawn's sprite, which the spawn sizes by its scale.
enum ColliderDef {
    Given(Collider),
    Box(String),
}

impl TryFrom<RigidBodyFields> for RigidBodyDef {
    type Error = String;

    fn try_from(fields: RigidBodyFields) -> Result<Self, String> {
        let size = |v: f32| v > 0.0 && v <= MAX_BODY_EXTENT;
        let collider = match (fields.shape, fields.sprite_box) {
            (Some(_), Some(_)) => {
                return Err("`box` takes the place of `shape`: give one of them".to_owned());
            }
            (None, None) => {
                return Err("missing field `shape`, or `box` in its place".to_owned());
            }
            (None, Some(name)) => {
                if fields.offset.is_some() {
                    return Err(
                        "`offset` is a `shape`'s: a `box` sits where its sprite draws it"
                            .to_owned(),
                    );
                }
                ColliderDef::Box(name)
            }
            (Some(shape), None) => {
                let shape = match shape {
                    SceneShape::Aabb {
                        half_extents: [x, y],
                    } => {
                        if !(size(x) && size(y)) {
                            return Err(format!(
                                "`shape.half_extents` must be in (0, {MAX_BODY_EXTENT}] (got [{x}, {y}])"
                            ));
                        }
                        Shape::Aabb {
                            half_extents: Vec2::new(x, y),
                        }
                    }
                    SceneShape::Circle { radius } => {
                        if !size(radius) {
                            return Err(format!(
                                "`shape.radius` must be in (0, {MAX_BODY_EXTENT}] (got {radius})"
                            ));
                        }
                        Shape::Circle { radius }
                    }
                };
                let [ox, oy] = fields.offset.unwrap_or_default();
                if !(ox.abs() <= MAX_BODY_EXTENT && oy.abs() <= MAX_BODY_EXTENT) {
                    return Err(format!(
                        "`offset` must be within ±{MAX_BODY_EXTENT} (got [{ox}, {oy}])"
                    ));
                }
                ColliderDef::Given(Collider {
                    shape,
                    offset: Vec2::new(ox, oy),
                })
            }
        };
        if let Some(restitution) = fields.restitution
            && !(0.0..=1.0).contains(&restitution)
        {
            return Err(format!(
                "`restitution` must be in 0..=1 (got {restitution})"
            ));
        }
        for (field, value) in [("friction", fields.friction), ("rolling", fields.rolling)] {
            if let Some(value) = value
                && !(value.is_finite() && value >= 0.0)
            {
                return Err(format!(
                    "`{field}` must be finite and at least 0 (got {value})"
                ));
            }
        }
        let velocity = match fields.velocity {
            Some([x, y]) if !(x.is_finite() && y.is_finite()) => {
                return Err(format!("`velocity` must be finite (got [{x}, {y}])"));
            }
            velocity => velocity.map(|[x, y]| Velocity::new(x, y)),
        };
        if fields.mass.is_some()
            && !matches!(
                fields.kind,
                SceneBodyKind::Dynamic | SceneBodyKind::Kinematic
            )
        {
            return Err("`mass` is for dynamic and kinematic bodies only".to_owned());
        }
        let mass = fields.mass.unwrap_or(1.0);
        if !(mass.is_finite() && mass > 0.0 && (1.0 / mass).is_finite()) {
            return Err(format!(
                "`mass` must be finite and > 0 with a finite inverse (got {mass})"
            ));
        }
        if mass > RigidBody::MAX_MASS {
            return Err(format!(
                "`mass` must be at most {:e} (got {mass:e})",
                RigidBody::MAX_MASS
            ));
        }
        let gravity_scale = match fields.gravity_scale {
            Some(_) if !matches!(fields.kind, SceneBodyKind::Dynamic) => {
                return Err("`gravity_scale` is for dynamic bodies only".to_owned());
            }
            Some(scale) if !scale.is_finite() => {
                return Err(format!("`gravity_scale` must be finite (got {scale})"));
            }
            scale => scale.unwrap_or(1.0),
        };
        if fields.rolls
            && !(matches!(fields.kind, SceneBodyKind::Dynamic)
                && matches!(
                    collider,
                    ColliderDef::Given(Collider {
                        shape: Shape::Circle { .. },
                        ..
                    })
                ))
        {
            return Err("`rolls` is for dynamic circles only".to_owned());
        }
        if fields.swept && !matches!(fields.kind, SceneBodyKind::Sensor) {
            return Err("`swept` is for sensors only".to_owned());
        }
        // `restitution`, `friction`, `rolling` and `material` are accepted on
        // every kind and do nothing on a sensor, which has no contacts.
        let (body, velocity) = match fields.kind {
            SceneBodyKind::Dynamic => (
                RigidBody::dynamic().with_mass(mass),
                Some(velocity.unwrap_or_default()),
            ),
            SceneBodyKind::Static => (RigidBody::r#static(), velocity),
            // A kinematic body's mass is its reaction mass alone; without
            // one it keeps no push.
            SceneBodyKind::Kinematic => {
                let body = RigidBody::kinematic();
                let body = if fields.mass.is_some() {
                    body.with_mass(mass)
                } else {
                    body
                };
                (body, Some(velocity.unwrap_or_default()))
            }
            SceneBodyKind::Sensor => {
                let sensor = RigidBody::sensor();
                let sensor = if fields.swept {
                    sensor.with_swept()
                } else {
                    sensor
                };
                (sensor, Some(velocity.unwrap_or_default()))
            }
        };
        let (layers, layer_names) = fields
            .layers
            .map_or((RigidBody::DEFAULT_LAYERS, Vec::new()), |list| {
                (list.bits, list.names)
            });
        let (mask, mask_names) = fields
            .mask
            .map_or((RigidBody::ALL_LAYERS, Vec::new()), |list| {
                (list.bits, list.names)
            });
        Ok(Self {
            velocity,
            collider,
            body: body
                .with_restitution(fields.restitution.unwrap_or(0.0))
                .with_friction(fields.friction.unwrap_or(0.0))
                .with_rolling(fields.rolling.unwrap_or(0.0))
                .with_layers(layers)
                .with_mask(mask)
                .with_gravity_scale(gravity_scale),
            rolls: fields.rolls,
            layer_names,
            mask_names,
            material: fields.material,
            restitution: fields.restitution,
            friction: fields.friction,
            rolling: fields.rolling,
        })
    }
}

impl PhysicsPlugin {
    /// A `rigid_body` value as the level rules read it (redo 7.12): its
    /// body and collider, its layer names' bits resolved through `layers`
    /// and added as a spawn adds them, a `box` through `sprite_box` as the
    /// spawn's sprite gives it (redo 8.3).
    pub(crate) fn read_rigid_body(
        value: &serde_json::Value,
        layers: Option<&PhysicsLayers>,
        sprite_box: &dyn Fn(&str) -> Option<BoxShape>,
    ) -> Result<(RigidBody, Collider), String> {
        read_rigid_body(value, layers, sprite_box)
    }
}

fn read_rigid_body(
    value: &serde_json::Value,
    layers: Option<&PhysicsLayers>,
    sprite_box: &dyn Fn(&str) -> Option<BoxShape>,
) -> Result<(RigidBody, Collider), String> {
    let def: RigidBodyDef = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    let bits = |names: &[(usize, String)]| -> Result<u32, String> {
        names.iter().try_fold(0, |bits, (_, name)| {
            layers
                .and_then(|layers| layers.bit(name))
                .map(|bit| bits | bit)
                .ok_or_else(|| format!("unknown physics layer `{name}`"))
        })
    };
    let mut body = def.body;
    body.layers |= bits(&def.layer_names)?;
    body.mask |= bits(&def.mask_names)?;
    let collider = match def.collider {
        ColliderDef::Given(collider) => collider,
        ColliderDef::Box(name) => box_collider(
            sprite_box(&name).ok_or_else(|| format!("unknown box `{name}` of its sprite"))?,
        ),
    };
    Ok((body, collider))
}

/// The collider of a sprite's box: an AABB at its offset, held within the
/// bounds a `shape` and an `offset` take, whatever the spawn's scale.
fn box_collider(sprite_box: BoxShape) -> Collider {
    let bound = Vec2::splat(MAX_BODY_EXTENT);
    Collider {
        shape: Shape::Aabb {
            half_extents: sprite_box
                .half_extents
                .clamp(Vec2::splat(f32::MIN_POSITIVE), bound),
        },
        offset: sprite_box.offset.clamp(-bound, bound),
    }
}

/// `rigid_body`'s World check: each layer name in the World's
/// [`PhysicsLayers`] and the material in its [`PhysicsMaterials`].
fn check_rigid_body(def: &RigidBodyDef, at: &CheckContext<'_>) -> Result<(), MissingAsset> {
    if let ColliderDef::Box(name) = &def.collider {
        at.check_box("box", name)?;
    }
    let world = at.world();
    let layers = world.get_resource::<PhysicsLayers>();
    for (field, names) in [("layers", &def.layer_names), ("mask", &def.mask_names)] {
        for (at, name) in names {
            if layers.and_then(|layers| layers.bit(name)).is_none() {
                return Err(MissingAsset::new(
                    format!("{field}[{at}]"),
                    "physics layer",
                    name,
                ));
            }
        }
    }
    if let Some(name) = &def.material
        && world
            .get_resource::<PhysicsMaterials>()
            .and_then(|materials| materials.get(name))
            .is_none()
    {
        return Err(MissingAsset::new("material", "physics material", name));
    }
    Ok(())
}

/// `rigid_body`'s spawn: a [`RigidBodyBundle`] at the entry's position, so
/// `Position` and `PrevPosition` start there; the transform's scale sizes a
/// box's collider and no shape's. Its layer names add their bits, and its
/// material's coefficients stand where the entry gives none of its own.
fn spawn_rigid_body(def: RigidBodyDef, at: &SpawnContext<'_>) -> RigidBodyBundle {
    let RigidBodyDef {
        velocity,
        collider,
        mut body,
        rolls,
        layer_names,
        mask_names,
        material,
        restitution,
        friction,
        rolling,
    } = def;
    if !(layer_names.is_empty() && mask_names.is_empty()) {
        let layers = at
            .world()
            .get_resource::<PhysicsLayers>()
            .expect("the check found the physics layers");
        let bits = |names: &[(usize, String)]| {
            layers
                .bits(names.iter().map(|(_, name)| name.as_str()))
                .expect("the check found every layer name")
        };
        body.layers |= bits(&layer_names);
        body.mask |= bits(&mask_names);
    }
    if let Some(name) = material {
        let material = at
            .world()
            .get_resource::<PhysicsMaterials>()
            .and_then(|materials| materials.get(&name))
            .expect("the check found the physics material");
        body = body.with_material(material);
        if let Some(restitution) = restitution {
            body = body.with_restitution(restitution);
        }
        if let Some(friction) = friction {
            body = body.with_friction(friction);
        }
        if let Some(rolling) = rolling {
            body = body.with_rolling(rolling);
        }
    }
    body.rolls = rolls;
    let collider = match collider {
        ColliderDef::Given(collider) => collider,
        ColliderDef::Box(name) => {
            box_collider(at.sprite_box(&name).expect("the check found the box"))
        }
    };
    RigidBodyBundle {
        position: Position(at.transform().position),
        velocity,
        collider,
        body,
    }
}

#[cfg(test)]
#[path = "../tests/physics/plugin.rs"]
mod tests;
