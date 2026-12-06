use crate::components::{Light, LightKind, Transform};
use crate::ecs::World;
use crate::lighting::{
    AmbientLight, LIGHT_CAP, MIN_LIGHT_RADIUS, light_at, light_from, light_level, luma,
};
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

const LIT_SPRITE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/shaders/lit_sprite.wgsl"
));

#[test]
fn light_cap_is_sixteen() {
    assert_eq!(LIGHT_CAP, 16);
    let len: usize = LIT_SPRITE
        .split_once("array<GpuLight,")
        .and_then(|(_, rest)| rest.split_once('>'))
        .expect("lit_sprite.wgsl declares array<GpuLight, N>")
        .0
        .trim()
        .parse()
        .expect("array<GpuLight, N> has a literal N");
    assert_eq!(len, LIGHT_CAP);
}

fn lamp(world: &mut World, at: Vec2, light: Light) {
    world.spawn_with((Transform::from_position(at), light));
}

fn assert_near(actual: Vec3, expected: Vec3, what: &str) {
    assert!(
        (actual - expected).abs().max_element() <= 1e-6,
        "{what}: {actual} != {expected}"
    );
}

#[test]
fn the_light_at_a_point_sums_each_light_as_the_lit_shader_does() {
    let mut world = World::new();
    let mut point = Light::point(Vec3::new(1.0, 0.5, 0.25), 100.0);
    point.intensity = 2.0;
    lamp(&mut world, Vec2::ZERO, point);
    let full = Vec3::new(2.0, 1.0, 0.5);
    assert_near(light_at(&world, Vec2::ZERO), full, "centre");
    let fifty = full * 0.25 * 50.0 / 5000.0_f32.sqrt();
    assert_near(light_at(&world, Vec2::new(50.0, 0.0)), fifty, "50 px");
    assert_near(light_at(&world, Vec2::new(0.0, -50.0)), fifty, "50 px down");
    for past in [100.0, 100.5, 250.0, 1e6] {
        assert_eq!(
            light_at(&world, Vec2::new(past, 0.0)),
            Vec3::ZERO,
            "{past} px"
        );
    }

    // A directional light adds 1/√2 a channel everywhere.
    let mut both = World::new();
    lamp(&mut both, Vec2::ZERO, point);
    lamp(
        &mut both,
        Vec2::new(-500.0, 40.0),
        Light::directional(Vec3::ONE, 0.7),
    );
    let half = Vec3::splat(std::f32::consts::FRAC_1_SQRT_2);
    assert_near(
        light_at(&both, Vec2::new(900.0, 900.0)),
        half,
        "directional",
    );
    // Two lights add.
    assert_near(
        light_at(&both, Vec2::new(50.0, 0.0)),
        fifty + half,
        "two lights",
    );

    // Ambient adds nothing, nor does a light without a Transform.
    both.insert_resource(AmbientLight(Vec3::splat(0.3)));
    let bare = both.spawn();
    both.insert(bare, Light::point(Vec3::ONE, 1000.0));
    assert_near(
        light_at(&both, Vec2::new(50.0, 0.0)),
        fifty + half,
        "ambient, bare",
    );

    // Radii the shader clamps: finite, gone 1e-4 px out, its value at the light.
    for radius in [0.0, -5.0, 1e-6] {
        let mut tiny = World::new();
        lamp(&mut tiny, Vec2::ZERO, Light::point(Vec3::ONE, radius));
        let at = light_at(&tiny, Vec2::ZERO);
        assert!(at.is_finite(), "radius {radius}: {at}");
        assert_near(at, Vec3::ONE, "clamped radius at its light");
        for out in [MIN_LIGHT_RADIUS, 2e-4, 1.0] {
            let reading = light_at(&tiny, Vec2::new(out, 0.0));
            assert_eq!(reading, Vec3::ZERO, "radius {radius}, {out} px out");
        }
    }

    // A contribution that is not finite counts as none.
    let mut odd = World::new();
    let mut hot = Light::point(Vec3::ONE, 100.0);
    hot.intensity = f32::INFINITY;
    lamp(&mut odd, Vec2::ZERO, hot);
    lamp(&mut odd, Vec2::ZERO, Light::point(Vec3::NAN, 100.0));
    lamp(
        &mut odd,
        Vec2::ZERO,
        Light::directional(Vec3::ONE, f32::NAN),
    );
    assert_eq!(light_at(&odd, Vec2::new(10.0, 0.0)), Vec3::ZERO);
}

#[test]
fn light_level_is_the_luma_of_light_at() {
    let mut world = World::new();
    lamp(
        &mut world,
        Vec2::ZERO,
        Light::point(Vec3::new(1.0, 0.5, 0.25), 80.0),
    );
    lamp(
        &mut world,
        Vec2::ZERO,
        Light::directional(Vec3::new(0.0, 0.2, 1.0), 2.0),
    );
    for point in [Vec2::ZERO, Vec2::new(20.0, 10.0), Vec2::new(400.0, 0.0)] {
        let rgb = light_at(&world, point);
        let expected = 0.2126 * rgb.x + 0.7152 * rgb.y + 0.0722 * rgb.z;
        assert!(
            (light_level(&world, point) - expected).abs() <= 1e-6,
            "{point}"
        );
        assert_eq!(light_level(&world, point), luma(rgb));
    }
    assert_eq!(light_level(&World::new(), Vec2::ZERO), 0.0);
}

/// The lines of `lit_sprite.wgsl` that `light_from` mirrors: a change to
/// any of them changes what the shader draws, so `light_from` must follow
/// it and this list with it.
#[test]
fn the_query_follows_the_lit_shaders_light_lines() {
    let lines: Vec<&str> = LIT_SPRITE.lines().map(str::trim).collect();
    for expected in [
        // Directional: a flat normal's share of (cos, sin, 1).
        "let l_dir = normalize(vec3<f32>(l.position_radius.xy, 1.0));",
        "rgb = rgb + albedo.rgb * l.color_intensity.rgb * n_dot_l;",
        // Point: the clamped radius, the height at r / 2, the attenuation,
        // on the offset with its y scaled by the ground ratio: the offset
        // itself at 1, and under the isometric view the ground's distance
        // times √2, as the radius packs (redo 8.12).
        "let radius = max(l.position_radius.z, 0.0001);",
        "let reach_xy = to_light_xy * vec2<f32>(1.0, lighting.ambient.w);",
        "let light_xy = select(to_light_xy, to_light_xy * (dist_xy / max(length(to_light_xy), 1e-6)), lighting.ambient.w != 1.0);",
        "let to_light_3d = vec3<f32>(light_xy, radius * 0.5);",
        "let dist_xy = length(reach_xy);",
        "let attenuation = clamp(1.0 - dist_xy / radius, 0.0, 1.0);",
        // A fragment out of the light's reach skips its term: the one this
        // attenuation of 0 multiplied, which `light_from` reads as zero.
        "if (attenuation > 0.0) {",
        "let l_dir = normalize(to_light_3d);",
        "let n_dot_l = max(0.0, dot(n, l_dir));",
        // A cone: the point term times its beam, 1 for a point light.
        "let beam = cone_beam(l, reach_xy, dist_xy);",
        "if (l.color_intensity.w != 2.0 || dist_xy < 0.0001) {",
        "let code = u32(l.position_radius.w);",
        "let facing = f32(code >> 8u) * (6.2831855 / 65536.0);",
        "let half = f32(code & 255u) * (3.1415927 / 255.0) * 0.5;",
        "let way = -to_light_xy / dist_xy;",
        "let along = dot(way, vec2<f32>(cos(facing), sin(facing)));",
        "return smoothstep(cos(half), cos(half * 0.75), along);",
    ] {
        assert!(
            lines.contains(&expected),
            "lit_sprite.wgsl no longer reads `{expected}`: update `light_from` to match"
        );
    }
    // Both loops, the block's and the tiles', draw the point term with its
    // beam, the beam last so that a point light's product is unchanged.
    let term = "rgb = rgb + albedo.rgb * l.color_intensity.rgb * n_dot_l * attenuation * attenuation * beam;";
    assert_eq!(
        lines.iter().filter(|line| **line == term).count(),
        2,
        "lit_sprite.wgsl no longer reads `{term}` in both loops"
    );
    assert_eq!(MIN_LIGHT_RADIUS, 0.0001);
}

#[test]
fn the_light_kinds_keep_their_sizes() {
    // The light extract copies a `(Vec2, Light)` a light each frame and the
    // headless guards run the whole frame, so `Light`'s size sits in every
    // guard with lights: a cone's small fields keep both (8.1's third plan).
    assert_eq!(std::mem::size_of::<LightKind>(), 8);
    assert_eq!(std::mem::size_of::<Light>(), 28);
}

/// A cone at the origin facing `facing`, 60° wide (a half-width of 30°),
/// beside the point light of its radius and colour.
fn cone_and_point(facing: f32) -> (Light, Light) {
    let mut cone = Light::cone(
        Vec3::new(1.0, 0.5, 0.25),
        100.0,
        facing,
        60_f32.to_radians(),
    );
    cone.intensity = 2.0;
    let mut point = Light::point(Vec3::new(1.0, 0.5, 0.25), 100.0);
    point.intensity = 2.0;
    (cone, point)
}

/// The point `distance` px from the origin at `degrees` from +x.
fn at_degrees(distance: f32, degrees: f32) -> Vec2 {
    Vec2::from_angle(degrees.to_radians()) * distance
}

#[test]
fn a_cone_lights_inside_its_spread_as_its_point_light_does() {
    let (cone, point) = cone_and_point(0.0);
    // Within three quarters of its half-width the beam takes the whole
    // point term.
    for (distance, degrees) in [(50.0, 0.0), (50.0, 15.0), (80.0, -20.0), (10.0, 22.0)] {
        let at = at_degrees(distance, degrees);
        assert_near(
            light_from(&cone, Vec2::ZERO, at),
            light_from(&point, Vec2::ZERO, at),
            &format!("{distance} px at {degrees}°"),
        );
    }
    // Past its radius, nothing, as the point light.
    assert_eq!(
        light_from(&cone, Vec2::ZERO, Vec2::new(100.0, 0.0)),
        Vec3::ZERO
    );
}

#[test]
fn a_cone_fades_across_its_edge() {
    let (cone, point) = cone_and_point(0.0);
    // From 22.5° to 30° the beam falls from 1 to 0 by the smoothstep of the
    // way's cosine, monotonically.
    let share = |degrees: f32| {
        let at = at_degrees(50.0, degrees);
        light_from(&cone, Vec2::ZERO, at).x / light_from(&point, Vec2::ZERO, at).x
    };
    let mut last = 1.0_f32;
    for tenth in 0..=75 {
        let degrees = 22.5 + tenth as f32 / 10.0;
        let now = share(degrees);
        assert!(now <= last + 1e-6, "{degrees}°: {now} after {last}");
        last = now;
    }
    let (low, high) = (30_f32.to_radians().cos(), 22.5_f32.to_radians().cos());
    let t = (26.25_f32.to_radians().cos() - low) / (high - low);
    let expected = t * t * (3.0 - 2.0 * t);
    assert!((share(26.25) - expected).abs() < 1e-3, "{}", share(26.25));
    assert!(share(26.25) > 0.0 && share(26.25) < 1.0);
}

#[test]
fn a_cone_lights_nothing_outside_its_spread() {
    let (cone, point) = cone_and_point(0.0);
    for degrees in [30.5, 45.0, 90.0, 180.0, -90.0, -31.0] {
        let at = at_degrees(40.0, degrees);
        assert!(
            light_from(&point, Vec2::ZERO, at).x > 0.0,
            "{degrees}°: the point lights it"
        );
        assert_eq!(light_from(&cone, Vec2::ZERO, at), Vec3::ZERO, "{degrees}°");
    }
}

#[test]
fn a_cone_lights_its_own_point() {
    let (cone, point) = cone_and_point(FRAC_PI_2);
    // At the light, and within 1e-4 px of it, the beam takes 1 whatever
    // the way: no direction to read.
    for at in [Vec2::ZERO, Vec2::new(-5e-5, 0.0), Vec2::new(0.0, -9e-5)] {
        assert_near(
            light_from(&cone, Vec2::ZERO, at),
            light_from(&point, Vec2::ZERO, at),
            &format!("{at}"),
        );
    }
    assert_near(
        light_from(&cone, Vec2::ZERO, Vec2::ZERO),
        Vec3::new(2.0, 1.0, 0.5),
        "whole",
    );
}

#[test]
fn a_cone_turns_with_its_entity() {
    // Radians to steps: a quarter turn back is 49,152; a spread past π is
    // π (255), one under a step is a step (1), a facing that is no number 0.
    let quarter_back = Light::cone(Vec3::ONE, 50.0, -FRAC_PI_2, 7.0).kind;
    assert_eq!(
        quarter_back,
        LightKind::Cone {
            radius: 50.0,
            facing: 49_152,
            spread: 255
        }
    );
    let narrow = Light::cone(Vec3::ONE, 50.0, f32::NAN, 1e-6).kind;
    assert_eq!(
        narrow,
        LightKind::Cone {
            radius: 50.0,
            facing: 0,
            spread: 1
        }
    );
    let (facing, spread) = quarter_back.cone_angles().unwrap();
    assert!((facing - 1.5 * PI).abs() < 1e-6 && (spread - PI).abs() < 1e-6);
    assert_eq!(Light::point(Vec3::ONE, 5.0).kind.cone_angles(), None);
    // `turned` adds the rotation's steps; other kinds stand.
    let cone = Light::cone(Vec3::ONE, 50.0, 0.0, 1.0);
    assert_eq!(
        cone.turned(FRAC_PI_2).kind,
        Light::cone(Vec3::ONE, 50.0, FRAC_PI_2, 1.0).kind
    );
    assert_eq!(cone.turned(f32::INFINITY), cone);
    let point = Light::point(Vec3::ONE, 50.0);
    assert_eq!(point.turned(1.0), point);
    // `light_at` turns each light by its `Transform`'s rotation: facing +x,
    // a quarter turn lights +y and leaves +x dark.
    let mut world = World::new();
    let mut transform = Transform::from_position(Vec2::new(10.0, 10.0));
    transform.rotation = FRAC_PI_2;
    world.spawn_with((transform, cone));
    assert!(light_at(&world, Vec2::new(10.0, 40.0)).x > 0.0);
    assert_eq!(light_at(&world, Vec2::new(40.0, 10.0)), Vec3::ZERO);
}

#[test]
fn light_at_turns_a_cone_to_its_ground_facing_through_the_view() {
    use crate::camera::Orientation;
    // A cone 60° wide on a holder turned a quarter turn: a screen turn down
    // the screen.
    let holder = |world: &mut World| {
        let mut transform = Transform::from_position(Vec2::new(10.0, 10.0));
        transform.rotation = FRAC_PI_2;
        let cone = Light::cone(Vec3::ONE, 100.0, 0.0, 60_f32.to_radians());
        world.spawn_with((transform, cone));
    };
    let at = |degrees: f32| Vec2::new(10.0, 10.0) + at_degrees(40.0, degrees);
    // The plain view's, as today: it lights ground +y and not 45° off it.
    let mut plain = World::new();
    holder(&mut plain);
    assert!(light_at(&plain, at(90.0)).x > 0.0);
    for degrees in [45.0, 135.0, 0.0] {
        assert_eq!(light_at(&plain, at(degrees)), Vec3::ZERO, "{degrees}°");
    }
    // Under the view, down the screen is ground (1, 1), 45°: lit, its
    // whole point term at the beam's centre; ground +y, 45° off it, dark.
    let mut iso = World::new();
    iso.insert_resource(Orientation::Isometric);
    holder(&mut iso);
    assert_near(
        light_at(&iso, at(45.0)),
        light_at(&plain, at(90.0)),
        "the beam's centre",
    );
    for degrees in [90.0, 0.0, -45.0, 225.0] {
        assert_eq!(light_at(&iso, at(degrees)), Vec3::ZERO, "{degrees}°");
    }
    // An unturned cone faces the screen's east, ground (1, −1): −45°.
    let mut east = World::new();
    east.insert_resource(Orientation::Isometric);
    east.spawn_with((
        Transform::from_position(Vec2::new(10.0, 10.0)),
        Light::cone(Vec3::ONE, 100.0, 0.0, 60_f32.to_radians()),
    ));
    assert!(light_at(&east, at(-45.0)).x > 0.0);
    assert_eq!(light_at(&east, at(0.0)), Vec3::ZERO);
    // A point light reads the same in both views.
    let mut lamp_plain = World::new();
    lamp(&mut lamp_plain, Vec2::ZERO, Light::point(Vec3::ONE, 80.0));
    let mut lamp_iso = World::new();
    lamp_iso.insert_resource(Orientation::Isometric);
    lamp(&mut lamp_iso, Vec2::ZERO, Light::point(Vec3::ONE, 80.0));
    for point in [Vec2::new(30.0, 0.0), Vec2::new(-20.0, 25.0)] {
        assert_eq!(light_at(&lamp_iso, point), light_at(&lamp_plain, point));
    }
}

/// A World under a [`crate::floors::Floors`] table with level 1, a red
/// point light on floor 0, a green one on floor 1 and a blue directional
/// light on floor 1, all at the origin.
fn upstairs_world() -> World {
    use crate::floors::{Above, Floor, Floors};
    use crate::physics::PhysicsLayers;
    let mut world = World::new();
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(0.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    world.insert_resource(table);
    world.spawn_with((
        Transform::from_position(Vec2::ZERO),
        Light::point(Vec3::X, 100.0),
    ));
    world.spawn_with((
        Transform::from_position(Vec2::ZERO),
        Light::point(Vec3::Y, 100.0),
        Floor(1),
    ));
    world.spawn_with((
        Transform::from_position(Vec2::ZERO),
        Light::directional(Vec3::Z, 0.0),
        Floor(1),
    ));
    world
}

#[test]
fn upstairs_light_on_sums_the_lights_on_its_floor_and_every_directional() {
    use crate::floors::Floors;
    use crate::lighting::light_on;
    let mut world = upstairs_world();
    let directional = light_at(&world, Vec2::ZERO).z;
    assert!(directional > 0.0);
    // Floor 0: its red light and the directional; floor 1: its green one.
    assert_eq!(
        light_on(&world, Vec2::ZERO, 0),
        Vec3::new(1.0, 0.0, directional)
    );
    assert_eq!(
        light_on(&world, Vec2::ZERO, 1),
        Vec3::new(0.0, 1.0, directional)
    );
    assert_eq!(
        light_on(&world, Vec2::ZERO, 2),
        Vec3::new(0.0, 0.0, directional)
    );
    // Without a table, every light on every floor.
    world.remove_resource::<Floors>();
    assert_eq!(
        light_on(&world, Vec2::ZERO, 2),
        light_at(&world, Vec2::ZERO)
    );
}

#[test]
fn upstairs_light_level_reads_the_light_on_a_floor() {
    use crate::lighting::{light_level_on, light_on};
    let world = upstairs_world();
    assert_eq!(
        light_level(&world, Vec2::ZERO),
        luma(light_on(&world, Vec2::ZERO, 0))
    );
    assert_eq!(
        light_level_on(&world, Vec2::ZERO, 1),
        luma(light_on(&world, Vec2::ZERO, 1))
    );
    // Green weighs more than red in the luma: floor 1 reads brighter.
    assert!(light_level_on(&world, Vec2::ZERO, 1) > light_level(&world, Vec2::ZERO));
}
