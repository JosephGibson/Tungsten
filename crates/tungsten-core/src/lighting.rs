//! M29 lighting resources and constants, and the light at a point (redo
//! 7.10b).
//!
//! `LIGHT_CAP` mirrors `tungsten_render::LIT_LIGHT_CAP`: the lights a
//! `LightUbo` holds, and the default of `render.light_cap`, which a game
//! raises as far as [`MAX_LIGHT_CAP`] (`D-310`).
//!
//! [`light_at`] reads, on the CPU, what the lit shader
//! (`assets/shaders/lit_sprite.wgsl`) gives a flat white sprite at a point:
//! no albedo, no ambient, no 16-light cap and no view, so a fixed-step read
//! never follows the camera. A test reads the shader's light lines and fails
//! when they change.
//!
//! Under the isometric view (redo 8.12, `D-333`) it keeps the ground's
//! math: the shader's reach and beam, measured on the view offset with its
//! y doubled, equal the ground's, and a cone's turned facing, a view angle,
//! names the ground heading drawn there ([`Orientation::ground_angle`]),
//! which [`light_at`] turns it to.

use glam::{Vec2, Vec3};

use crate::camera::Orientation;
use crate::components::{Light, LightKind, Transform};
use crate::ecs::World;
use crate::floors::{Floor, Floors};

/// The lights the per-frame `LightUbo` holds, and the default of
/// `render.light_cap`. Raising this requires a UBO resize and a matching
/// shader literal change; a game that wants more lights raises the key.
pub const LIGHT_CAP: usize = 16;

/// The most `render.light_cap` allows (`D-310`): the lights past
/// [`LIGHT_CAP`] ride a buffer beside the block, and each screen tile holds
/// a bit a packed light.
pub const MAX_LIGHT_CAP: usize = 256;

/// The least radius a point light is taken at, as the lit shader clamps it.
pub const MIN_LIGHT_RADIUS: f32 = 1e-4;

/// Scene-wide ambient light contribution. Default `Vec3::ONE` keeps the lit
/// path output equal to albedo when no lights are present.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmbientLight(pub Vec3);

impl Default for AmbientLight {
    fn default() -> Self {
        Self(Vec3::ONE)
    }
}

/// What a flat white lit sprite at `point` gets from one `light` at
/// `position`, as the lit shader computes it.
///
/// A point light gives `color · intensity · a² · h / √(d² + h²)`: `d` the
/// distance from `position`, `r` its radius taken as at least
/// [`MIN_LIGHT_RADIUS`], `a = clamp(1 − d / r, 0, 1)` and `h = r / 2`, the
/// height the shader floats it at. A cone gives its point term times
/// `smoothstep(cos s, cos(0.75 s), u · (cos f, sin f))`: `u` the unit
/// vector from `position` to `point`, `f` its facing and `s` half its
/// spread, both decoded from their steps as the shader decodes them, and 1
/// within [`MIN_LIGHT_RADIUS`] of its own point; a cone turns only through
/// [`Light::turned`]. A directional light gives `color · intensity / √2`, a
/// flat normal's share of its `(cos, sin, 1)` direction. A contribution
/// that is not finite, or a directional light whose angle is not, counts
/// as none.
///
/// ```
/// use glam::{Vec2, Vec3};
/// use tungsten_core::{Light, lighting::light_from};
///
/// let lamp = Light::point(Vec3::ONE, 100.0);
/// assert_eq!(light_from(&lamp, Vec2::ZERO, Vec2::ZERO), Vec3::ONE);
/// assert_eq!(light_from(&lamp, Vec2::ZERO, Vec2::new(100.0, 0.0)), Vec3::ZERO);
/// ```
#[must_use]
pub fn light_from(light: &Light, position: Vec2, point: Vec2) -> Vec3 {
    let rgb = light.color * light.intensity;
    let contribution = match light.kind {
        LightKind::Point { radius } => point_term(rgb, radius, position, point),
        LightKind::Cone {
            radius,
            facing,
            spread,
        } => point_term(rgb, radius, position, point) * beam(facing, spread, position, point),
        LightKind::Directional { angle } => {
            if !angle.is_finite() {
                return Vec3::ZERO;
            }
            rgb * std::f32::consts::FRAC_1_SQRT_2
        }
    };
    if contribution.is_finite() {
        contribution
    } else {
        Vec3::ZERO
    }
}

/// A point light's term at `point`, `rgb` its colour times its intensity.
fn point_term(rgb: Vec3, radius: f32, position: Vec2, point: Vec2) -> Vec3 {
    let radius = radius.max(MIN_LIGHT_RADIUS);
    let height = radius * 0.5;
    let distance = (point - position).length();
    let attenuation = (1.0 - distance / radius).clamp(0.0, 1.0);
    let n_dot_l = height / (distance * distance + height * height).sqrt();
    rgb * (attenuation * attenuation * n_dot_l)
}

/// A cone's share of its point term at `point`, as the lit shader's
/// `cone_beam` reads its packed steps: 1 within [`MIN_LIGHT_RADIUS`] of
/// its own point, else the smoothstep across its edge from `cos s` to
/// `cos(0.75 s)`, `s` half its spread, of the way to `point` along its
/// facing.
fn beam(facing: u16, spread: u8, position: Vec2, point: Vec2) -> f32 {
    let to_light = position - point;
    let distance = to_light.length();
    if distance < MIN_LIGHT_RADIUS {
        return 1.0;
    }
    let facing = f32::from(facing) * (std::f32::consts::TAU / 65_536.0);
    let half = f32::from(spread) * (std::f32::consts::PI / 255.0) * 0.5;
    let way = -to_light / distance;
    let along = way.dot(Vec2::new(facing.cos(), facing.sin()));
    smoothstep(half.cos(), (half * 0.75).cos(), along)
}

/// WGSL's `smoothstep`: `t² (3 − 2t)`, `t` the clamped share of the way
/// from `low` to `high`.
fn smoothstep(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The light at `point`: the sum, over every entity with a `Transform` and a
/// `Light` (as the light extract takes them), of [`light_from`] at the
/// `Transform`'s position, each light [`turned`](Light::turned) by the
/// `Transform`'s rotation. No ambient (a game adds [`AmbientLight`]
/// itself), no cap and no view.
///
/// Under the isometric view ([`Orientation`]) `point` and the positions are
/// ground points, as always, and each cone's turned facing, a screen turn,
/// is turned on to the ground heading drawn at it
/// ([`Orientation::ground_angle`]), to the nearest step, so the beam lights
/// what the drawn beam lights.
///
/// ```
/// use glam::{Vec2, Vec3};
/// use tungsten_core::{Light, Transform, World, lighting::light_at};
///
/// let mut world = World::new();
/// world.spawn_with((Transform::from_position(Vec2::ZERO), Light::point(Vec3::ONE, 100.0)));
/// assert_eq!(light_at(&world, Vec2::ZERO), Vec3::ONE);
/// ```
#[must_use]
pub fn light_at(world: &World, point: Vec2) -> Vec3 {
    if Orientation::of(world).is_isometric() {
        return world
            .query::<(&Transform, &Light)>()
            .map(|(transform, light)| {
                let light = on_the_ground(light.turned(transform.rotation));
                light_from(&light, transform.position, point)
            })
            .fold(Vec3::ZERO, |sum, rgb| sum + rgb);
    }
    world
        .query::<(&Transform, &Light)>()
        .map(|(transform, light)| {
            light_from(&light.turned(transform.rotation), transform.position, point)
        })
        .fold(Vec3::ZERO, |sum, rgb| sum + rgb)
}

/// A turned `light` under the isometric view: a cone's facing, a view
/// angle, turned on to the ground heading drawn at it
/// ([`Orientation::ground_angle`]); the other kinds as they are.
fn on_the_ground(light: Light) -> Light {
    match light.kind.cone_angles() {
        Some((facing, _)) => light.turned(Orientation::Isometric.ground_angle(facing) - facing),
        None => light,
    }
}

/// The Rec. 709 luma of a light's colour: `0.2126 r + 0.7152 g + 0.0722 b`.
#[must_use]
pub fn luma(rgb: Vec3) -> f32 {
    rgb.dot(Vec3::new(0.2126, 0.7152, 0.0722))
}

/// The light on floor `floor` at ground point `point` (redo 8.13):
/// [`light_at`]'s sum over the lights on that floor, a light without a
/// [`Floor`] on floor 0, and every directional light, which lights every
/// floor as the frame draws it; [`light_at`] itself without a [`Floors`]
/// table.
#[must_use]
pub fn light_on(world: &World, point: Vec2, floor: i8) -> Vec3 {
    if !world.has_resource::<Floors>() {
        return light_at(world, point);
    }
    let iso = Orientation::of(world).is_isometric();
    world
        .query::<(&Transform, &Light, Option<&Floor>)>()
        .filter(|(_, light, on)| {
            matches!(light.kind, LightKind::Directional { .. }) || on.map_or(0, |on| on.0) == floor
        })
        .map(|(transform, light, _)| {
            let light = light.turned(transform.rotation);
            let light = if iso { on_the_ground(light) } else { light };
            light_from(&light, transform.position, point)
        })
        .fold(Vec3::ZERO, |sum, rgb| sum + rgb)
}

/// The luma of [`light_on`] on floor 0, [`light_at`]'s without a
/// [`Floors`] table: one amount for the light at `point`.
#[must_use]
pub fn light_level(world: &World, point: Vec2) -> f32 {
    light_level_on(world, point, 0)
}

/// The luma of [`light_on`]: the light at `point` on floor `floor` (redo
/// 8.13), as an observer upstairs reads it.
#[must_use]
pub fn light_level_on(world: &World, point: Vec2, floor: i8) -> f32 {
    luma(light_on(world, point, floor))
}

#[cfg(test)]
#[path = "tests/lighting.rs"]
mod tests;
