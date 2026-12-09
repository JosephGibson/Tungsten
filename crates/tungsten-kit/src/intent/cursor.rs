//! The cursor in world space.

use glam::Vec2;
use tungsten_core::camera::view_floor;
use tungsten_core::{CameraState, Floors, InputState, Orientation, WindowSize, World};

/// The world point under the cursor: `InputState::cursor_position`, in
/// physical pixels from the window's top-left, through
/// [`CameraState::screen_to_world`], so a moved, zoomed or rotated camera
/// maps it. `None` without a cursor position, an `InputState` or a
/// `CameraState`. It does not check `pointer_in_window`: after the pointer
/// leaves, it maps the last position. Under the isometric view
/// ([`Orientation`], redo 8.12) it is the ground point drawn there,
/// [`Orientation::ground_at`]. Under a `Floors` table (redo 8.13) it points
/// on the focus floor's plane, `cursor_floor`'s: the view point lowered by
/// that floor's lift, then taken to the ground.
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::{CameraState, InputState, World};
/// use tungsten_kit::cursor_to_world;
///
/// let mut world = World::new();
/// let mut camera = CameraState::new();
/// camera.position = Vec2::new(100.0, 50.0);
/// camera.zoom = 2.0;
/// world.insert_resource(camera);
/// world.insert_resource(InputState::new());
/// assert_eq!(cursor_to_world(&world), None);
///
/// world.resource_mut::<InputState>().update_cursor_position(60.0, 40.0);
/// assert_eq!(cursor_to_world(&world), Some(Vec2::new(130.0, 70.0)));
/// ```
#[must_use]
pub fn cursor_to_world(world: &World) -> Option<Vec2> {
    let (x, y) = world.get_resource::<InputState>()?.cursor_position()?;
    let camera = world.get_resource::<CameraState>()?;
    let mut view = camera.screen_to_world(Vec2::new(x, y));
    if let Some(floors) = world.get_resource::<Floors>() {
        view.y += floors.lift(cursor_floor(world));
    }
    Some(Orientation::of(world).to_ground(view))
}

/// The floor the cursor points on (redo 8.13, `D-321`): the focus floor,
/// the floor of the visible view focus drawn nearest the view's centre at
/// the `WindowSize` (1280 x 720 without one), as the extracts pick it
/// ([`view_floor`]). 0 without a `Floors` table or a visible focus.
#[must_use]
pub fn cursor_floor(world: &World) -> i8 {
    if !world.has_resource::<Floors>() {
        return 0;
    }
    let camera = world
        .get_resource::<CameraState>()
        .copied()
        .unwrap_or_default();
    let (width, height) = world
        .get_resource::<WindowSize>()
        .map_or((1280.0, 720.0), |size| {
            (size.width as f32, size.height as f32)
        });
    let (min, max) = camera.visible_world_aabb(width, height);
    view_floor(world, (min + max) * 0.5).map_or(0, |(floor, _)| floor)
}

#[cfg(test)]
#[path = "../tests/cursor.rs"]
mod tests;
