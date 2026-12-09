use super::*;
use glam::{Vec2, Vec3};
use tungsten_core::{AmbientLight, CameraState, LIGHT_CAP, Light, Transform, World};

fn world_with_camera() -> (World, CameraState) {
    let world = World::new();
    let camera = CameraState::new();
    (world, camera)
}

#[test]
fn extract_lights_returns_ambient_when_no_lights() {
    let (world, camera) = world_with_camera();
    let ubo = extract_lights(&world, &camera, 800.0, 600.0, LIGHT_CAP).ubo;
    assert_eq!(ubo.count_pad, [0, 0, 0, 0]);
    assert_eq!(ubo.ambient, [1.0, 1.0, 1.0, 1.0]);
}

#[test]
fn extract_lights_uses_ambient_resource() {
    let (mut world, camera) = world_with_camera();
    world.insert_resource(AmbientLight(Vec3::splat(0.25)));
    let ubo = extract_lights(&world, &camera, 800.0, 600.0, LIGHT_CAP).ubo;
    assert_eq!(ubo.ambient, [0.25, 0.25, 0.25, 1.0]);
}

#[test]
fn extract_lights_packs_past_sixteen_under_a_higher_cap() {
    // Forty lamps in view, in a row from the view's corner (`D-310`).
    let (mut world, camera) = world_with_camera();
    for i in 0..40 {
        world.spawn_with((
            Transform::from_position(Vec2::splat(i as f32)),
            Light::point(Vec3::ONE, 4.0),
        ));
    }
    // A cap that holds them all: the block's sixteen, then the rest, in
    // one packed order.
    let lights = extract_lights(&world, &camera, 800.0, 600.0, 64);
    assert_eq!(lights.ubo.count_pad[0], 16);
    assert_eq!((lights.more.len(), lights.count()), (24, 40));
    assert_eq!(lights.ubo.lights[15].position_radius[0], 15.0);
    assert_eq!(lights.more[0].position_radius[0], 16.0);
    assert_eq!(lights.more[23].position_radius[0], 39.0);
    // A cap between: twenty are kept, four of them past the block.
    let lights = extract_lights(&world, &camera, 800.0, 600.0, 20);
    assert_eq!((lights.ubo.count_pad[0], lights.more.len()), (16, 4));
    // The default cap packs the block alone.
    let lights = extract_lights(&world, &camera, 800.0, 600.0, LIGHT_CAP);
    assert_eq!((lights.ubo.count_pad[0], lights.more.len()), (16, 0));
}

#[test]
fn extract_lights_keeps_directional_under_pressure() {
    let (mut world, camera) = world_with_camera();
    let dir_e = world.spawn();
    world.insert(dir_e, Transform::from_position(Vec2::new(99999.0, 99999.0)));
    world.insert(dir_e, Light::directional(Vec3::new(0.5, 0.5, 0.5), 0.0));
    for i in 0..32 {
        let e = world.spawn();
        world.insert(e, Transform::from_position(Vec2::splat(i as f32)));
        world.insert(e, Light::point(Vec3::ONE, 4.0));
    }
    let ubo = extract_lights(&world, &camera, 800.0, 600.0, LIGHT_CAP).ubo;
    assert_eq!(ubo.count_pad[0], 16);
    // Directional sorted first; first packed slot has kind_tag = 1.
    assert_eq!(
        ubo.lights[0].color_intensity[3], 1.0,
        "directional retained at slot 0"
    );
}

#[test]
fn extract_lights_packs_no_light_out_of_reach() {
    // The default camera's view at 800 x 600 is (0, 0) to (800, 600).
    let (mut world, camera) = world_with_camera();
    let mut lamp = |at: Vec2, radius: f32| {
        world.spawn_with((
            Transform::from_position(at),
            Light::point(Vec3::ONE, radius),
        ));
    };
    // Forty lamps off the view's left edge whose radii end short of it.
    for i in 0..40 {
        lamp(Vec2::new(-500.0 - i as f32, 300.0), 100.0);
    }
    // Three in the view, and one off it whose radius reaches in.
    for x in [100.0, 400.0, 700.0] {
        lamp(Vec2::new(x, 300.0), 50.0);
    }
    lamp(Vec2::new(-50.0, 300.0), 80.0);
    let ubo = extract_lights(&world, &camera, 800.0, 600.0, LIGHT_CAP).ubo;
    assert_eq!(ubo.count_pad[0], 4, "the forty take no slot");
    let mut xs: Vec<f32> = ubo.lights[..4]
        .iter()
        .map(|light| light.position_radius[0])
        .collect();
    xs.sort_by(f32::total_cmp);
    assert_eq!(xs, [-50.0, 100.0, 400.0, 700.0]);
    assert_eq!(ubo.lights[4].position_radius, [0.0; 4], "the tail is zero");
}

#[test]
fn extract_lights_leads_with_the_directional_among_lights_out_of_reach() {
    let (mut world, camera) = world_with_camera();
    for i in 0..40 {
        world.spawn_with((
            Transform::from_position(Vec2::new(-500.0 - i as f32, 300.0)),
            Light::point(Vec3::ONE, 100.0),
        ));
    }
    world.spawn_with((
        Transform::from_position(Vec2::new(400.0, 300.0)),
        Light::point(Vec3::ONE, 50.0),
    ));
    // The directional light's transform is far from the view: it has no
    // reach to end.
    world.spawn_with((
        Transform::from_position(Vec2::splat(99999.0)),
        Light::directional(Vec3::splat(0.5), 0.0),
    ));
    let ubo = extract_lights(&world, &camera, 800.0, 600.0, LIGHT_CAP).ubo;
    assert_eq!(ubo.count_pad[0], 2);
    assert_eq!(ubo.lights[0].color_intensity[3], 1.0, "directional first");
    assert_eq!(ubo.lights[1].position_radius[..2], [400.0, 300.0]);
}

#[test]
fn extract_lights_keeps_a_priority_light_past_the_cap() {
    // The view is (0, 0) to (800, 600), its centre (400, 300).
    let (mut world, camera) = world_with_camera();
    for i in 0..40 {
        world.spawn_with((
            Transform::from_position(Vec2::new(380.0 + i as f32, 300.0)),
            Light::point(Vec3::ONE, 50.0),
        ));
    }
    let lantern = world.spawn_with((
        Transform::from_position(Vec2::new(10.0, 10.0)),
        Light::point(Vec3::new(1.0, 0.0, 0.0), 50.0).with_priority(1),
    ));
    let packed = |world: &World| {
        let ubo = extract_lights(world, &camera, 800.0, 600.0, LIGHT_CAP).ubo;
        assert_eq!(ubo.count_pad[0], 16);
        ubo.lights
            .iter()
            .any(|light| light.position_radius[..2] == [10.0, 10.0])
    };
    assert!(packed(&world), "the priority light keeps its slot");
    // The control: at the lamps' priority the forty nearer the centre win.
    world.get_mut::<Light>(lantern).unwrap().priority = 0;
    assert!(!packed(&world));
}

#[test]
fn extract_lights_gives_a_dark_light_no_slot() {
    let (mut world, camera) = world_with_camera();
    let mut dark = Light::point(Vec3::ONE, 200.0).with_priority(5);
    dark.intensity = 0.0;
    world.spawn_with((Transform::from_position(Vec2::new(400.0, 300.0)), dark));
    world.spawn_with((
        Transform::from_position(Vec2::new(100.0, 100.0)),
        Light::point(Vec3::ONE, 50.0),
    ));
    let ubo = extract_lights(&world, &camera, 800.0, 600.0, LIGHT_CAP).ubo;
    assert_eq!(ubo.count_pad[0], 1, "under the cap too");
    assert_eq!(ubo.lights[0].position_radius[..2], [100.0, 100.0]);
}

#[test]
fn a_cone_light_turns_with_its_transform_at_extract() {
    use tungsten_core::LightKind;
    let (mut world, camera) = world_with_camera();
    // A cone facing +x on an entity turned a quarter turn: packed facing
    // +y, 16,384 steps; a point light beside it keeps its packing.
    let mut turned = Transform::from_position(Vec2::new(100.0, 100.0));
    turned.rotation = std::f32::consts::FRAC_PI_2;
    world.spawn_with((turned, Light::cone(Vec3::ONE, 60.0, 0.0, 1.0)));
    let mut spun = Transform::from_position(Vec2::new(120.0, 100.0));
    spun.rotation = 1.0;
    world.spawn_with((spun, Light::point(Vec3::ONE, 60.0)));
    let lights = extract_lights(&world, &camera, 800.0, 600.0, LIGHT_CAP).ubo;
    assert_eq!(lights.count_pad[0], 2);
    let cone = lights.lights[..2]
        .iter()
        .find(|light| light.color_intensity[3] == 2.0)
        .unwrap();
    let Some((_, spread)) = Light::cone(Vec3::ONE, 60.0, 0.0, 1.0).kind.cone_angles() else {
        panic!("a cone's angles");
    };
    let steps = (spread / std::f32::consts::PI * 255.0).round() as u32;
    assert_eq!(
        cone.position_radius,
        [100.0, 100.0, 60.0, (16_384 * 256 + steps) as f32]
    );
    let point = lights.lights[..2]
        .iter()
        .find(|light| light.color_intensity[3] == 0.0)
        .unwrap();
    assert_eq!(point.position_radius, [120.0, 100.0, 60.0, 0.0]);
    // The world's light is unturned: the extract turns its copy.
    assert!(
        world
            .query::<&Light>()
            .any(|light| matches!(light.kind, LightKind::Cone { facing: 0, .. }))
    );
}

// The isometric view (redo 8.12): each light converted, culled in the
// view's space and packed with a ground ratio of 2.

/// A World under the isometric view.
fn isometric_world() -> World {
    let mut world = World::new();
    world.insert_resource(tungsten_core::Orientation::Isometric);
    world
}

/// The packed light whose kind lane is `kind`: 0 a point, 2 a cone.
fn packed_of(ubo: &tungsten_render::LightUbo, kind: f32) -> tungsten_render::GpuLight {
    let count = ubo.count_pad[0] as usize;
    *ubo.lights[..count]
        .iter()
        .find(|light| light.color_intensity[3] == kind)
        .expect("a light of that kind")
}

#[test]
fn a_light_packs_its_view_point_radius_and_facing_through_the_view() {
    use std::f32::consts::{SQRT_2, TAU};
    let mut world = isometric_world();
    // The default camera at 800 x 600 shows the view (0, 0) to (800, 600).
    world.spawn_with((
        Transform::from_position(Vec2::new(400.0, 200.0)),
        Light::point(Vec3::ONE, 50.0),
    ));
    let cone = Light::cone(Vec3::ONE, 40.0, 0.6, 1.0);
    world.spawn_with((Transform::from_position(Vec2::new(500.0, 300.0)), cone));
    let ubo = extract_lights(&world, &CameraState::new(), 800.0, 600.0, LIGHT_CAP).ubo;
    assert_eq!(ubo.count_pad[0], 2);
    assert_eq!(ubo.ambient, [1.0, 1.0, 1.0, 2.0], "the ground ratio");
    // Ground (400, 200) draws at (200, 300), its reach √2 times as long.
    assert_eq!(
        packed_of(&ubo, 0.0).position_radius,
        [200.0, 300.0, 50.0 * SQRT_2, 0.0]
    );
    // Ground (500, 300) draws at (200, 400); the screen facing θ packs as
    // atan2(2 sin θ, cos θ), to its steps, the spread as it was.
    let packed = packed_of(&ubo, 2.0);
    assert_eq!(packed.position_radius[..3], [200.0, 400.0, 40.0 * SQRT_2]);
    let (theta, _) = cone.kind.cone_angles().unwrap();
    let code = packed.position_radius[3] as u32;
    let facing = (code >> 8) as f32 * (TAU / 65_536.0);
    let doubled = (2.0 * theta.sin()).atan2(theta.cos());
    assert!((facing - doubled).abs() <= 1.5 * TAU / 65_536.0, "{facing}");
    let tungsten_core::LightKind::Cone { spread, .. } = cone.kind else {
        panic!("a cone");
    };
    assert_eq!(code & 255, u32::from(spread));
}

#[test]
fn lights_are_culled_on_their_view_points_and_radii_through_the_view() {
    let iso = tungsten_core::Orientation::Isometric;
    // A camera whose view is centred on the origin: (−640, −360) to (640,
    // 360) at 1280 x 720.
    let mut camera = CameraState::new();
    camera.position = Vec2::new(-640.0, -360.0);
    let lit = |at: Vec2, radius: f32| {
        let mut world = isometric_world();
        world.spawn_with((
            Transform::from_position(at),
            Light::point(Vec3::ONE, radius),
        ));
        extract_lights(&world, &camera, 1280.0, 720.0, LIGHT_CAP)
            .ubo
            .count_pad[0]
            == 1
    };
    // Ground (0, 600) is past the view's box on the ground, yet draws at
    // (−600, 300), inside the view.
    assert!(lit(iso.to_ground(Vec2::new(-600.0, 300.0)), 10.0));
    // Ground (400, −300) lies inside it on the ground, yet draws at (700,
    // 50), 60 px right of the view.
    assert!(!lit(Vec2::new(400.0, -300.0), 10.0));
    // There a ground radius of 50 reaches 70.7 view px across, into the
    // view; one of 40 reaches 56.6, short of it.
    assert!(lit(Vec2::new(400.0, -300.0), 50.0));
    assert!(!lit(Vec2::new(400.0, -300.0), 40.0));
}

#[test]
fn ambient_w_is_one_in_the_plain_view_and_two_through_the_view() {
    let lamp = |world: &mut World| {
        world.spawn_with((
            Transform::from_position(Vec2::new(400.0, 200.0)),
            Light::point(Vec3::ONE, 50.0),
        ));
    };
    let camera = CameraState::new();
    let mut world = World::new();
    lamp(&mut world);
    world.insert_resource(AmbientLight(Vec3::splat(0.5)));
    let plain = extract_lights(&world, &camera, 800.0, 600.0, LIGHT_CAP).ubo;
    assert_eq!(plain.ambient, [0.5, 0.5, 0.5, 1.0]);
    assert_eq!(plain.lights[0].position_radius, [400.0, 200.0, 50.0, 0.0]);
    // An orthogonal World that holds the resource packs the same.
    world.insert_resource(tungsten_core::Orientation::Orthogonal);
    let named = extract_lights(&world, &camera, 800.0, 600.0, LIGHT_CAP).ubo;
    assert_eq!(named.ambient, plain.ambient);
    assert_eq!(named.count_pad, plain.count_pad);
    assert_eq!(
        named.lights[0].position_radius,
        plain.lights[0].position_radius
    );
    world.insert_resource(tungsten_core::Orientation::Isometric);
    let iso = extract_lights(&world, &camera, 800.0, 600.0, LIGHT_CAP).ubo;
    assert_eq!(iso.ambient, [0.5, 0.5, 0.5, 2.0]);
}

/// What the lit shader's point term gives a flat normal at view point `at`
/// from packed light `l` beside the block's `ratio`, as far as lit or dark
/// goes: the attenuation on the offset with its y scaled by the ratio, and
/// the beam, `cone_beam` replayed on the packed steps.
fn packed_term(l: &tungsten_render::GpuLight, ratio: f32, at: Vec2) -> f32 {
    use std::f32::consts::{PI, TAU};
    let [x, y, radius, code] = l.position_radius;
    let reach = (Vec2::new(x, y) - at) * Vec2::new(1.0, ratio);
    let distance = reach.length();
    let attenuation = (1.0 - distance / radius.max(1e-4)).clamp(0.0, 1.0);
    if attenuation <= 0.0 {
        return 0.0;
    }
    if l.color_intensity[3] != 2.0 || distance < 1e-4 {
        return attenuation * attenuation;
    }
    let code = code as u32;
    let facing = (code >> 8) as f32 * (TAU / 65_536.0);
    let half = (code & 255) as f32 * (PI / 255.0) * 0.5;
    let along = (-reach / distance).dot(Vec2::from_angle(facing));
    let t = ((along - half.cos()) / ((half * 0.75).cos() - half.cos())).clamp(0.0, 1.0);
    attenuation * attenuation * t * t * (3.0 - 2.0 * t)
}

#[test]
fn a_cones_drawn_beam_and_light_at_agree_through_the_view() {
    use std::f32::consts::PI;
    use tungsten_core::lighting::light_at;
    let iso = tungsten_core::Orientation::Isometric;
    let mut world = isometric_world();
    // A holder turned to the view angle of ground +x: its cone faces it.
    let holder = Vec2::new(500.0, 100.0);
    let east = iso.to_view(Vec2::X);
    let mut transform = Transform::from_position(holder);
    transform.rotation = east.y.atan2(east.x);
    let cone = Light::cone(Vec3::ONE, 120.0, 0.0, 60_f32.to_radians());
    world.spawn_with((transform, cone));
    let ubo = extract_lights(&world, &CameraState::new(), 800.0, 600.0, LIGHT_CAP).ubo;
    assert_eq!(ubo.count_pad[0], 1);
    let packed = ubo.lights[0];
    let (_, spread) = cone.kind.cone_angles().unwrap();
    let half = spread * 0.5;
    // Ground headings off +x: inside, outside, and 0.01 rad either side of
    // each edge.
    let headings = [
        0.0,
        0.4 * half,
        -0.7 * half,
        half - 0.01,
        half + 0.01,
        -(half - 0.01),
        -(half + 0.01),
        half + 0.4,
        -1.5,
        PI,
    ];
    let (mut lit, mut dark) = (0, 0);
    for heading in headings {
        for distance in [15.0, 60.0, 115.0, 125.0] {
            let ground = holder + Vec2::from_angle(heading) * distance;
            let drawn = packed_term(&packed, ubo.ambient[3], iso.to_view(ground));
            let read = light_at(&world, ground).x;
            assert_eq!(
                drawn > 0.0,
                read > 0.0,
                "{heading} rad, {distance} px: drawn {drawn}, read {read}"
            );
            if read > 0.0 {
                lit += 1;
            } else {
                dark += 1;
            }
        }
    }
    // Five headings lie inside the beam, at the three distances within
    // its radius.
    assert_eq!((lit, dark), (15, 25));
}

/// A World under a table with level 1 and a storey of 24: a red point
/// light on floor 0 and a green one on floor 1, both at ground (100, 100),
/// a blue directional light on floor 1, and a focus on floor `focus`, or
/// none.
fn upstairs_lights(focus: Option<i8>) -> World {
    use tungsten_core::{Above, Floor, Floors, PhysicsLayers, ViewFocus};
    let mut world = World::new();
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    world.insert_resource(table);
    let at = Transform::from_position(Vec2::new(100.0, 100.0));
    world.spawn_with((at, Light::point(Vec3::X, 50.0)));
    world.spawn_with((at, Light::point(Vec3::Y, 50.0), Floor(1)));
    world.spawn_with((at, Light::directional(Vec3::Z, 0.0), Floor(1)));
    if let Some(floor) = focus {
        world.spawn_with((
            Transform::from_position(Vec2::new(120.0, 100.0)),
            ViewFocus::default(),
            Floor(floor),
        ));
    }
    world
}

/// The frame's packed lights: each one's colour lanes and its point.
fn sent(world: &World) -> Vec<([f32; 3], [f32; 2])> {
    let ubo = extract_lights(world, &CameraState::new(), 800.0, 600.0, LIGHT_CAP).ubo;
    let count = ubo.count_pad[0] as usize;
    (ubo.lights[..count].iter())
        .map(|light| {
            let [red, green, blue, _] = light.color_intensity;
            let [x, y, _, _] = light.position_radius;
            ([red, green, blue], [x, y])
        })
        .collect()
}

/// The point of the light whose colour lane `lane` is lit, if sent.
fn lit(lights: &[([f32; 3], [f32; 2])], lane: usize) -> Option<[f32; 2]> {
    (lights.iter())
        .find(|(color, _)| color[lane] > 0.0)
        .map(|&(_, at)| at)
}

#[test]
fn upstairs_the_frame_sends_the_focus_floors_lights_lifted_and_every_directional() {
    // The focus upstairs: the green light a storey up, and the
    // directional one; not the red.
    let lights = sent(&upstairs_lights(Some(1)));
    assert_eq!(lights.len(), 2);
    assert_eq!(lit(&lights, 1), Some([100.0, 76.0]));
    assert!(lit(&lights, 2).is_some(), "the directional light");
    assert_eq!(lit(&lights, 0), None);
    // The focus downstairs: the red one where it stands, and the
    // directional one.
    let lights = sent(&upstairs_lights(Some(0)));
    assert_eq!(lights.len(), 2);
    assert_eq!(lit(&lights, 0), Some([100.0, 100.0]));
    assert_eq!(lit(&lights, 1), None);
}

#[test]
fn upstairs_with_no_focus_every_light_is_sent_lifted() {
    let lights = sent(&upstairs_lights(None));
    assert_eq!(lights.len(), 3);
    assert_eq!(lit(&lights, 0), Some([100.0, 100.0]));
    assert_eq!(lit(&lights, 1), Some([100.0, 76.0]));
}
