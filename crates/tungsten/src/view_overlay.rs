//! The `view` overlay (redo 8.12, `D-333`): under the isometric view, where
//! each drawn sprite stands and each standing tile's foot, with the z each
//! sorts at, so a frame's draw order reads off the screen.
//!
//! It follows the physics overlay: a resource with `enabled` and an emit at
//! the extract's start, before the world labels and the debug drain, so its
//! marks draw the frame they are made. No system joins a schedule, and it
//! has no key (F1 to F11 are bound): a script's `overlay {"view": true}`
//! and `tungsten render --overlay view` turn it on, as a game's own code
//! may. An orthogonal frame reads the World's orientation and nothing more.
//!
//! A mark is a cross on the ground, two lines along the ground's axes
//! through the point, which the debug drain draws through the view, and a
//! world label with the z above it. A sprite's point is its `Transform`'s,
//! shifted as a parallax layer draws it, its `DrawHeight` aside, and its z
//! its `z_order`; a standing tile's foot and z are the default tile
//! extract's own (`standing_foot`, `standing_depth`), for each tile whose
//! sprite resolves, as that extract draws it. Only points the view holds
//! are marked, the view taken at 1280 x 720 before the first surface as the
//! tile extract takes it, and labels stop at the labels' cap.
//!
//! Under a `Floors` table (redo 8.13) a mark stands where its floor draws
//! it, lifted by the floor's lift: a sprite's floor is its `Floor`'s, a
//! tile's its layer's. Its label names the floor beside the z (`74 f1`),
//! and a mark the view hides, on a floor above the focus's under `hide` or
//! over a cutaway under `cut`, is left out, as the extracts leave out what
//! it marks.

use glam::Vec2;
use tungsten_core::assets::{LayerKind, TilemapRegistry};
use tungsten_core::text::TextOutline;
use tungsten_core::{
    AssetRegistry, CameraState, DebugDraw, Floor, Orientation, ParallaxLayer, ScaleFactor, Sprite,
    TilemapInstance, Transform, Visibility, World, WorldLabel, WorldLabels,
    parallax_world_position,
};

use crate::engine_font::ENGINE_FONT_ID;
use crate::sprite_extract::view_box;
use crate::tilemap_extract::{FloorView, standing_depth, standing_foot};

/// The crosses' colours, linear RGBA: a sprite's and a standing tile's.
const SPRITE: [f32; 4] = [1.0, 0.75, 0.2, 0.95];
const TILE: [f32; 4] = [0.25, 0.8, 1.0, 0.95];
/// The labels' colours, sRGB, and the outline under each.
const SPRITE_LABEL: [u8; 4] = [255, 215, 120, 255];
const TILE_LABEL: [u8; 4] = [150, 225, 255, 255];
const LABEL_OUTLINE: [u8; 4] = [0, 0, 0, 220];
/// The labels' size, in UI units.
const LABEL_SIZE: f32 = 11.0;
/// A cross's arm along each ground axis and its lines' width, in OS-logical
/// pixels over the camera's zoom, so a cross is as large on screen at any.
const ARM: f32 = 6.0;
const THICKNESS: f32 = 1.5;

/// The `view` overlay's switch (redo 8.12): off by default. While it is on
/// under the isometric view, each frame marks every drawn sprite's ground
/// point and every standing tile's foot in view with a cross on the ground
/// and a label of the z it sorts at; under orthogonal it draws nothing.
/// Under a `Floors` table (redo 8.13) each mark is lifted by its floor's
/// lift, its label names its floor, and a hidden floor's marks are left
/// out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ViewOverlay {
    /// The marks are drawn.
    pub enabled: bool,
}

/// One mark: a ground point, the z it sorts at, and whether it is a
/// standing tile's foot rather than a sprite's point; under a `Floors`
/// table its floor, the point lifted by its lift (redo 8.13).
struct Mark {
    at: Vec2,
    z: i32,
    tile: bool,
    floor: Option<i8>,
}

/// Emits the overlay's crosses into [`DebugDraw`] and its labels into
/// [`WorldLabels`], before the extract drains them: every drawn sprite's
/// point first, then each map's standing tiles' feet, layer by layer and
/// row by row. A label goes out while the labels pushed this frame are
/// under their cap. Nothing under orthogonal, or while the overlay is off.
pub(crate) fn view_overlay_emit(world: &mut World) {
    if !Orientation::of(world).is_isometric()
        || !world
            .get_resource::<ViewOverlay>()
            .is_some_and(|overlay| overlay.enabled)
    {
        return;
    }
    let zoom = world
        .get_resource::<CameraState>()
        .map_or(1.0, |camera| camera.zoom.max(f32::EPSILON));
    let os = world
        .get_resource::<ScaleFactor>()
        .map_or(1.0, ScaleFactor::os);
    let (arm, thickness) = (ARM * os / zoom, THICKNESS * os / zoom);
    let marks = gather(world, arm);
    if marks.is_empty() {
        return;
    }
    if let Some(debug) = world.get_resource_mut::<DebugDraw>() {
        for mark in &marks {
            let color = if mark.tile { TILE } else { SPRITE };
            for axis in [Vec2::new(arm, 0.0), Vec2::new(0.0, arm)] {
                debug.draw_line(mark.at - axis, mark.at + axis, color, thickness);
            }
        }
    }
    if let Some(labels) = world.get_resource_mut::<WorldLabels>() {
        for mark in &marks {
            if labels.len() >= labels.cap() {
                break;
            }
            let color = if mark.tile { TILE_LABEL } else { SPRITE_LABEL };
            let text = match mark.floor {
                Some(floor) => format!("{} f{floor}", mark.z),
                None => mark.z.to_string(),
            };
            labels.push(
                WorldLabel::new(text, mark.at, ENGINE_FONT_ID, LABEL_SIZE)
                    .with_offset(Vec2::new(0.0, -(ARM * 0.5 + 1.0)))
                    .with_color(color)
                    .with_outline(TextOutline::new(LABEL_OUTLINE, 1.0)),
            );
        }
    }
}

/// The frame's marks: each visible sprite's point and each standing tile's
/// foot whose view point lies in the view, grown by the reach of a cross
/// whose ground arm is `arm`; under a `Floors` table each lifted by its
/// floor's lift, a hidden one left out (redo 8.13).
fn gather(world: &World, arm: f32) -> Vec<Mark> {
    const ISO: Orientation = Orientation::Isometric;
    let camera = world
        .get_resource::<CameraState>()
        .copied()
        .unwrap_or_default();
    let floors = FloorView::of(world);
    // The ground point the view draws where floor `floor` lifts `at`.
    let lifted = |at: Vec2, floor: i8| match &floors {
        Some(floors) => ISO.to_ground(ISO.to_view(at) - Vec2::new(0.0, floors.lift(floor))),
        None => at,
    };
    // A ground arm reaches (arm, arm / 2) in the view.
    let reach = Vec2::new(arm, arm * 0.5);
    let (min, max) = view_box(world).unwrap_or_else(|| camera.visible_world_aabb(1280.0, 720.0));
    let (min, max) = (min - reach, max + reach);
    let in_view = |at: Vec2| {
        let at = ISO.to_view(at);
        at.x >= min.x && at.y >= min.y && at.x <= max.x && at.y <= max.y
    };
    let mut marks = Vec::new();
    for (transform, sprite, visibility, parallax, floor) in world.query::<(
        &Transform,
        &Sprite,
        &Visibility,
        Option<&ParallaxLayer>,
        Option<&Floor>,
    )>() {
        // Where the sprite extract draws it: a parallax layer shifts its
        // view point by the camera.
        let at = match parallax {
            Some(layer) => ISO.to_ground(parallax_world_position(
                ISO.to_view(transform.position),
                layer.scroll_factor,
                camera.position,
            )),
            None => transform.position,
        };
        // Its floor's lift and hiding, as the sprite extract reads them.
        let floor = floor.map_or(0, |floor| floor.0);
        if floors
            .as_ref()
            .is_some_and(|floors| floors.hidden(floor, transform.position))
        {
            continue;
        }
        let at = lifted(at, floor);
        if visibility.visible && in_view(at) {
            marks.push(Mark {
                at,
                z: sprite.z_order,
                tile: false,
                floor: floors.as_ref().map(|_| floor),
            });
        }
    }
    let (Some(tilemaps), Some(assets)) = (
        world.get_resource::<TilemapRegistry>(),
        world.get_resource::<AssetRegistry>(),
    ) else {
        return marks;
    };
    for instance in world.query::<&TilemapInstance>() {
        let Some(data) = tilemaps.get(&instance.id) else {
            continue;
        };
        if data.tile_width == 0 {
            continue;
        }
        let c = data.tile_width as f32;
        let origin = instance.origin;
        let width = data.width as usize;
        for (index, layer) in data.layers.iter().enumerate() {
            let draw = data.layer_draw(index);
            let Some(z) = draw.z else {
                continue;
            };
            if layer.kind != LayerKind::Render {
                continue;
            }
            // Its floor's (redo 8.13): a floor the view hides whole marks
            // nothing, and a lifted one's cells are those whose lifted foot
            // the view holds.
            let floor = floors.as_ref().map_or(0, |_| draw.floor);
            if floors
                .as_ref()
                .is_some_and(|floors| floors.hides_all(floor))
            {
                continue;
            }
            let lift = Vec2::new(
                0.0,
                floors.as_ref().map_or(0.0, |floors| floors.lift(floor)),
            );
            // The cells whose foot, their ground centre, the view can hold.
            let (ground_min, ground_max) = ISO.ground_rect(min + lift, max + lift);
            let low = ((ground_min - origin) / c - 0.5).ceil().max(Vec2::ZERO);
            let high = (((ground_max - origin) / c - 0.5).floor() + 1.0).max(Vec2::ZERO);
            let (cols, rows) = (
                low.x as u32..(high.x as u32).min(data.width),
                low.y as u32..(high.y as u32).min(data.height),
            );
            for row in rows.clone() {
                for col in cols.clone() {
                    let cell = row as usize * width + col as usize;
                    // A tile the extract draws: one whose sprite resolves.
                    let drawn = layer.tiles.get(cell).is_some_and(|&tile| {
                        usize::try_from(tile).is_ok_and(|tile| {
                            data.tileset
                                .get(tile)
                                .is_some_and(|sprite| assets.get_sprite(sprite).is_some())
                        })
                    });
                    if !drawn {
                        continue;
                    }
                    let foot = standing_foot(origin, c, col, row);
                    if floors
                        .as_ref()
                        .is_some_and(|floors| floors.hidden(floor, foot))
                    {
                        continue;
                    }
                    let at = lifted(foot, floor);
                    if in_view(at) {
                        marks.push(Mark {
                            at,
                            z: standing_depth(z, foot),
                            tile: true,
                            floor: floors.as_ref().map(|_| floor),
                        });
                    }
                }
            }
        }
    }
    marks
}
