use super::*;

fn world_with(camera: CameraState) -> World {
    let mut world = World::new();
    world.insert_resource(camera);
    world.insert_resource(InputState::new());
    world
}

#[test]
fn none_without_a_cursor_an_input_state_or_a_camera() {
    let mut world = world_with(CameraState::new());
    assert_eq!(cursor_to_world(&world), None);

    world
        .resource_mut::<InputState>()
        .update_cursor_position(10.0, 20.0);
    let input = world.remove_resource::<InputState>().unwrap();
    assert_eq!(cursor_to_world(&world), None);

    world.insert_resource(input);
    world.remove_resource::<CameraState>();
    assert_eq!(cursor_to_world(&world), None);
}

#[test]
fn the_default_camera_maps_pixels_to_world_units() {
    let mut world = world_with(CameraState::new());
    world
        .resource_mut::<InputState>()
        .update_cursor_position(10.0, 20.0);
    assert_eq!(cursor_to_world(&world), Some(Vec2::new(10.0, 20.0)));
}

#[test]
fn a_moved_and_zoomed_camera_maps_through_its_inverse() {
    let mut camera = CameraState::new();
    camera.position = Vec2::new(100.0, 50.0);
    camera.zoom = 2.0;
    let mut world = world_with(camera);
    world
        .resource_mut::<InputState>()
        .update_cursor_position(60.0, 40.0);
    assert_eq!(cursor_to_world(&world), Some(Vec2::new(130.0, 70.0)));
}

#[test]
fn a_rotated_camera_inverts_where_the_platformer_copy_refused() {
    let mut camera = CameraState::new();
    camera.position = Vec2::new(100.0, 50.0);
    camera.zoom = 2.0;
    camera.rotation = 0.5;
    let mut world = world_with(camera);
    // (130, 70) draws at (71.83, 6.34) under this camera.
    world
        .resource_mut::<InputState>()
        .update_cursor_position(71.83, 6.34);
    let point = cursor_to_world(&world).unwrap();
    assert!(
        (point - Vec2::new(130.0, 70.0)).length() < 0.01,
        "{point:?}"
    );
}

#[test]
fn the_last_position_maps_after_the_pointer_leaves() {
    let mut world = world_with(CameraState::new());
    world
        .resource_mut::<InputState>()
        .update_cursor_position(5.0, 6.0);
    world.resource_mut::<InputState>().pointer_left();
    assert!(!world.resource::<InputState>().pointer_in_window());
    assert_eq!(cursor_to_world(&world), Some(Vec2::new(5.0, 6.0)));
}

#[test]
fn isometric_cursor_maps_to_the_ground_point_drawn_there() {
    let mut camera = CameraState::new();
    camera.position = Vec2::new(100.0, 50.0);
    camera.zoom = 2.0;
    let mut world = world_with(camera);
    world
        .resource_mut::<InputState>()
        .update_cursor_position(60.0, 40.0);
    // The plain view: the view point (130, 70) itself, as before.
    assert_eq!(cursor_to_world(&world), Some(Vec2::new(130.0, 70.0)));
    // Under the view: the ground point drawn there, (130 / 2 + 70,
    // 70 − 130 / 2), which draws back under the cursor.
    world.insert_resource(Orientation::Isometric);
    let ground = cursor_to_world(&world).unwrap();
    assert!((ground - Vec2::new(135.0, 5.0)).length() < 1e-4, "{ground}");
    let screen = Orientation::Isometric.screen_at(&camera, ground);
    assert!((screen - Vec2::new(60.0, 40.0)).length() < 1e-3, "{screen}");
}

/// A table with level 1 and a storey of 24 (redo 8.13), in `world`.
fn upstairs_table(world: &mut World) {
    use tungsten_core::{Above, Floors, PhysicsLayers};
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    world.insert_resource(table);
}

#[test]
fn upstairs_the_cursor_points_on_the_focus_floors_plane() {
    use tungsten_core::{Floor, Transform, ViewFocus};
    for orientation in [Orientation::Orthogonal, Orientation::Isometric] {
        let mut world = world_with(CameraState::new());
        world.insert_resource(orientation);
        world
            .resource_mut::<InputState>()
            .update_cursor_position(60.0, 40.0);
        let plain = orientation.to_ground(Vec2::new(60.0, 40.0));
        let pointed = |world: &World| (cursor_floor(world), cursor_to_world(world));
        assert_eq!(pointed(&world), (0, Some(plain)), "no table");
        upstairs_table(&mut world);
        assert_eq!(pointed(&world), (0, Some(plain)), "no focus");
        // A focus upstairs, drawn at the view's centre, and one on floor 0
        // drawn at (100, 50).
        let ground = |view: Vec2| orientation.to_ground(view);
        let up = Transform::from_position(ground(Vec2::new(640.0, 360.0 + 24.0)));
        world.spawn_with((up, ViewFocus::default(), Floor(1)));
        let down = Transform::from_position(ground(Vec2::new(100.0, 50.0)));
        world.spawn_with((down, ViewFocus::default()));
        // On floor 1's plane: the point drawn under the cursor a storey up,
        // the view point a storey lower taken to the ground.
        let upstairs = ground(Vec2::new(60.0, 64.0));
        assert_eq!(pointed(&world), (1, Some(upstairs)), "{orientation:?}");
        let drawn = orientation.to_view(upstairs) - Vec2::new(0.0, 24.0);
        assert_eq!(drawn, Vec2::new(60.0, 40.0));
        // A 200 x 100 window centres the view on the floor-0 focus.
        world.insert_resource(WindowSize {
            width: 200,
            height: 100,
        });
        assert_eq!(pointed(&world), (0, Some(plain)), "{orientation:?}");
    }
}
