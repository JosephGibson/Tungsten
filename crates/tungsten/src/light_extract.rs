//! M29 light extract.
//!
//! Pulls the `(Transform, Light)` pairs that can light the view out of the
//! world (`tungsten_render::lights_view`: a dark light, and a point light
//! or a cone whose radius ends short of the view, light no pixel of it),
//! each turned by the `Transform`'s rotation (`Light::turned`), culls by
//! camera-AABB distance with directional-first retention, caps at
//! `render.light_cap` (`LIGHT_CAP`'s 16 by default, `D-310`), and packs
//! into a `FrameLights`, the block of the first 16 and the lights past it,
//! along with the optional `AmbientLight` resource (defaults to `Vec3::ONE`
//! per `D-061`).
//!
//! Under the isometric view (redo 8.12, `D-333`) each turned light is
//! converted first (`tungsten_render::lighting::view_light`: its view
//! point, its radius × √2 and a cone's facing for the y-doubled view), then
//! culled in the view's space on the converted point and radius, and the
//! block packs a ground ratio of 2; the plain view packs 1.

use glam::Vec2;
use tungsten_core::{AmbientLight, CameraState, Entity, Light, Orientation, Transform, World};
use tungsten_render::lighting::view_light;
use tungsten_render::{FrameLights, cull_to_cap, lights_view};

/// Build the frame's lights from world state, `cap` of them at most.
#[must_use]
pub fn extract_lights(
    world: &World,
    camera: &CameraState,
    viewport_w: f32,
    viewport_h: f32,
    cap: usize,
) -> FrameLights {
    let aabb = camera.visible_world_aabb(viewport_w, viewport_h);
    let iso = Orientation::of(world).is_isometric();
    let entries: Vec<(Vec2, Light)> = if iso {
        // Each light turned, then converted for the view, then culled on
        // its view point and its packed radius, whose circle holds the
        // reach's ellipse.
        world
            .query::<(Entity, &Transform, &Light)>()
            .map(|(_, t, l)| view_light(t.position, &l.turned(t.rotation)))
            .filter(|(at, l)| lights_view(aabb, *at, l))
            .collect()
    } else {
        // Only the lights that can light the view are copied out, each
        // turned by its entity's rotation: the one place a cone's beam
        // turns.
        world
            .query::<(Entity, &Transform, &Light)>()
            .filter(|(_, t, l)| lights_view(aabb, t.position, l))
            .map(|(_, t, l)| (t.position, l.turned(t.rotation)))
            .collect()
    };
    let ambient = world
        .get_resource::<AmbientLight>()
        .copied()
        .unwrap_or_default()
        .0;
    let packed = cull_to_cap(aabb, &entries, cap);
    FrameLights::pack(&packed, ambient, if iso { 2.0 } else { 1.0 })
}

#[cfg(test)]
#[path = "tests/light_extract.rs"]
mod tests;
