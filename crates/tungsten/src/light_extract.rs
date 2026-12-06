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
//!
//! Under a `Floors` table (redo 8.13, `D-321`) the frame sends the point
//! lights and cones on the focus's floor (`FloorView`; a light without a
//! `Floor` is on 0), each at its point lifted by its floor's lift, and
//! every directional light; with no focus, every light, lifted. The shader
//! knows no floor, so the focus floor's lights also reach the floors below
//! near them on the screen.

use glam::Vec2;
use tungsten_core::{
    AmbientLight, CameraState, Entity, Light, LightKind, Orientation, Transform, World, floor_of,
};
use tungsten_render::lighting::view_light;
use tungsten_render::{FrameLights, cull_to_cap, lights_view};

use crate::tilemap_extract::FloorView;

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
    // The floors' view, one resource lookup without a table (redo 8.13).
    let floors = FloorView::of(world);
    let floors = floors.as_ref();
    let entries: Vec<(Vec2, Light)> = if iso {
        // Each light turned, then converted for the view, then culled on
        // its view point and its packed radius, whose circle holds the
        // reach's ellipse.
        world
            .query::<(Entity, &Transform, &Light)>()
            .filter_map(|(entity, t, l)| {
                let lift = floor_lift(world, floors, entity, l)?;
                let (at, l) = view_light(t.position, &l.turned(t.rotation));
                Some((at - Vec2::new(0.0, lift), l))
            })
            .filter(|(at, l)| lights_view(aabb, *at, l))
            .collect()
    } else {
        // Only the lights that can light the view are copied out, each
        // turned by its entity's rotation: the one place a cone's beam
        // turns.
        world
            .query::<(Entity, &Transform, &Light)>()
            .filter_map(|(entity, t, l)| {
                let at = t.position - Vec2::new(0.0, floor_lift(world, floors, entity, l)?);
                lights_view(aabb, at, l).then(|| (at, l.turned(t.rotation)))
            })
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

/// How far up the screen `light`, `entity`'s, draws this frame, `None` for
/// one the frame leaves out (redo 8.13): without a table, 0; a directional
/// light, 0; a point light or a cone on the focus's floor, or on any floor
/// with no focus, its floor's lift. The floor is read under a table alone,
/// so a World without one queries the lights as before.
fn floor_lift(
    world: &World,
    floors: Option<&FloorView>,
    entity: Entity,
    light: &Light,
) -> Option<f32> {
    let Some(floors) = floors else {
        return Some(0.0);
    };
    if matches!(light.kind, LightKind::Directional { .. }) {
        return Some(0.0);
    }
    let floor = floor_of(world, entity);
    (floors.focus.is_none_or(|focus| focus == floor)).then(|| floors.lift(floor))
}

#[cfg(test)]
#[path = "tests/light_extract.rs"]
mod tests;
