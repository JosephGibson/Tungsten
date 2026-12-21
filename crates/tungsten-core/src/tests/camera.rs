use super::*;
use std::f32::consts::FRAC_PI_2;

fn assert_vec2_close(actual: Vec2, expected: Vec2) {
    let delta = (actual - expected).abs();
    assert!(
        delta.x <= 1e-5 && delta.y <= 1e-5,
        "expected {expected:?}, got {actual:?}, delta={delta:?}"
    );
}

#[test]
fn default_matches_pre_m10_ortho() {
    // Pre-M10 default ortho compatibility.
    let cam = CameraState::new();
    let got = cam.view_projection(1280.0, 720.0);
    let expected =
        glam::camera::rh::proj::directx::orthographic(0.0, 1280.0, 720.0, 0.0, -1.0, 1.0);
    assert_eq!(got, expected);
}

#[test]
fn translation_shifts_view() {
    let mut cam = CameraState::new();
    cam.position = Vec2::new(100.0, 50.0);
    let (min, max) = cam.visible_world_aabb(800.0, 600.0);
    assert_eq!(min, Vec2::new(100.0, 50.0));
    assert_eq!(max, Vec2::new(900.0, 650.0));
}

#[test]
fn zoom_shrinks_visible_area() {
    let mut cam = CameraState::new();
    cam.zoom = 2.0;
    let (min, max) = cam.visible_world_aabb(800.0, 600.0);
    assert_eq!(min, Vec2::ZERO);
    assert_eq!(max, Vec2::new(400.0, 300.0));
}

#[test]
fn zero_zoom_does_not_panic() {
    let mut cam = CameraState::new();
    cam.zoom = 0.0;
    let _ = cam.view_projection(800.0, 600.0);
    let _ = cam.visible_world_aabb(800.0, 600.0);
}

#[test]
fn rotated_visible_world_aabb_over_covers_rotated_view() {
    let mut cam = CameraState::new();
    cam.position = Vec2::new(10.0, 20.0);
    cam.rotation = FRAC_PI_2;
    let (min, max) = cam.visible_world_aabb(4.0, 2.0);
    assert_vec2_close(min, Vec2::new(8.0, 20.0));
    assert_vec2_close(max, Vec2::new(10.0, 24.0));
}

#[test]
fn screen_to_world_inverts_view_projection() {
    let (width, height) = (800.0, 600.0);
    for rotation in [0.0, 0.5] {
        let cam = CameraState {
            position: Vec2::new(100.0, 50.0),
            zoom: 2.0,
            rotation,
            ..CameraState::new()
        };
        let view_projection = cam.view_projection(width, height);
        for screen in [
            Vec2::ZERO,
            Vec2::new(71.83, 6.34),
            Vec2::new(400.0, 300.0),
            Vec2::new(799.0, 599.0),
        ] {
            let world = cam.screen_to_world(screen);
            let ndc = view_projection.project_point3(Vec3::new(world.x, world.y, 0.0));
            // NDC is y-up with its origin at the centre; pixels are y-down from the top-left.
            let back = (Vec2::new(ndc.x, -ndc.y) + Vec2::ONE) * 0.5 * Vec2::new(width, height);
            let delta = (back - screen).abs();
            assert!(
                delta.x <= 1e-3 && delta.y <= 1e-3,
                "rotation {rotation}: {screen:?} maps to {world:?}, drawn at {back:?}"
            );
        }
    }
    // The drawn point of (130, 70) under the rotated camera maps back to it.
    let cam = CameraState {
        position: Vec2::new(100.0, 50.0),
        zoom: 2.0,
        rotation: 0.5,
        ..CameraState::new()
    };
    let world = cam.screen_to_world(Vec2::new(71.83, 6.34));
    assert!(
        (world - Vec2::new(130.0, 70.0)).abs().max_element() <= 1e-2,
        "{world:?}"
    );
}

#[test]
fn world_to_screen_inverts_screen_to_world() {
    for (rotation, zoom) in [(0.0, 1.0), (0.5, 2.0), (-2.0, 0.75)] {
        let cam = CameraState {
            position: Vec2::new(100.0, 50.0),
            zoom,
            rotation,
            ..CameraState::new()
        };
        for screen in [
            Vec2::ZERO,
            Vec2::new(71.83, 6.34),
            Vec2::new(400.0, 300.0),
            Vec2::new(-20.0, 799.0),
        ] {
            let back = cam.world_to_screen(cam.screen_to_world(screen));
            assert!(
                (back - screen).abs().max_element() <= 1e-3,
                "rotation {rotation}, zoom {zoom}: {screen:?} comes back as {back:?}"
            );
        }
    }
    // Unrotated: an offset from the top-left times the zoom.
    let cam = CameraState {
        position: Vec2::new(100.0, 50.0),
        zoom: 2.0,
        rotation: 0.0,
        ..CameraState::new()
    };
    assert_vec2_close(
        cam.world_to_screen(Vec2::new(150.0, 80.0)),
        Vec2::new(100.0, 60.0),
    );
}

#[test]
fn bounds_clamp_pins_camera_to_world_rect() {
    let bounds = CameraBounds {
        min: Vec2::ZERO,
        max: Vec2::new(100.0, 80.0),
    };
    let clamped = bounds.clamp_position(Vec2::new(90.0, 70.0), 40.0, 20.0, 1.0, 0.0);
    assert_eq!(clamped, Vec2::new(60.0, 60.0));
}

#[test]
fn controller_default_shake_is_inert() {
    let c = CameraController::default();
    assert_eq!(c.shake_trauma, 0.0);
    assert_eq!(c.shake_decay, 1.0);
    assert_eq!(c.shake_max_offset, Vec2::ZERO);
    assert_eq!(c.shake_offset(), Vec2::ZERO);
}

#[test]
fn add_trauma_accumulates_and_saturates() {
    let mut c = CameraController::default();
    c.add_trauma(0.3);
    assert!((c.shake_trauma - 0.3).abs() <= 1e-6);
    c.add_trauma(0.4);
    assert!((c.shake_trauma - 0.7).abs() <= 1e-6);
    c.add_trauma(5.0);
    assert_eq!(c.shake_trauma, 1.0);
    c.add_trauma(-10.0);
    assert_eq!(c.shake_trauma, 0.0);
}

#[test]
fn shake_offset_reproduces_pre_m30_sine_at_zero_trauma() {
    let c = CameraController {
        shake_amplitude: Vec2::new(6.0, 4.0),
        shake_phase: 0.9,
        shake_max_offset: Vec2::splat(100.0),
        ..Default::default()
    };
    // Pre-M30 expression, verbatim.
    let expected = Vec2::new(
        c.shake_amplitude.x * c.shake_phase.sin(),
        c.shake_amplitude.y * (c.shake_phase + FRAC_PI_2).sin(),
    );
    assert_eq!(c.shake_offset(), expected);
}

#[test]
fn shake_offset_trauma_falloff_is_quadratic() {
    let mut c = CameraController {
        shake_max_offset: Vec2::new(16.0, 16.0),
        shake_phase: FRAC_PI_2,
        shake_trauma: 1.0,
        ..Default::default()
    };
    let full = c.shake_offset().x;
    c.shake_trauma = 0.5;
    let half = c.shake_offset().x;
    assert!((full - 16.0).abs() <= 1e-5, "full={full}");
    // Trauma-squared: half trauma is a quarter of the offset.
    assert!((half - 4.0).abs() <= 1e-5, "half={half}");
}

#[test]
fn shake_offset_scales_max_offset_per_axis() {
    let mut c = CameraController {
        shake_max_offset: Vec2::new(10.0, 40.0),
        shake_trauma: 1.0,
        shake_phase: FRAC_PI_2,
        ..Default::default()
    };
    let offset = c.shake_offset();
    // sin(PI/2) == 1 on x, sin(PI) == 0 on y.
    assert_vec2_close(offset, Vec2::new(10.0, 0.0));
    c.shake_phase = 0.0;
    assert_vec2_close(c.shake_offset(), Vec2::new(0.0, 40.0));
}

#[test]
fn shake_offset_adds_trauma_to_amplitude() {
    let c = CameraController {
        shake_amplitude: Vec2::new(2.0, 0.0),
        shake_max_offset: Vec2::new(8.0, 0.0),
        shake_trauma: 1.0,
        shake_phase: FRAC_PI_2,
        ..Default::default()
    };
    assert_vec2_close(c.shake_offset(), Vec2::new(10.0, 0.0));
}

#[test]
fn shake_offset_clamps_out_of_range_trauma() {
    let mut c = CameraController {
        shake_max_offset: Vec2::new(10.0, 0.0),
        shake_phase: FRAC_PI_2,
        shake_trauma: 4.0,
        ..Default::default()
    };
    assert_vec2_close(c.shake_offset(), Vec2::new(10.0, 0.0));
    c.shake_trauma = -1.0;
    assert_vec2_close(c.shake_offset(), Vec2::ZERO);
}

#[test]
fn nan_rotation_or_bounds_leave_the_position_unclamped() {
    // A NaN reaches `f32::clamp` as a bound, whose assert panicked every
    // frame; every other zoom path here is already guarded.
    let bounds = CameraBounds {
        min: Vec2::ZERO,
        max: Vec2::new(1000.0, 1000.0),
    };
    let position = Vec2::new(50.0, 60.0);
    assert_eq!(
        bounds.clamp_position(position, 800.0, 600.0, 1.0, f32::NAN),
        position
    );
    let nan_bounds = CameraBounds {
        min: Vec2::new(f32::NAN, 0.0),
        max: Vec2::new(1000.0, f32::NAN),
    };
    let clamped = nan_bounds.clamp_position(Vec2::new(-5.0, -5.0), 800.0, 600.0, 1.0, 0.0);
    assert_eq!(clamped.x, -5.0);
    assert!(clamped.y.is_finite());
    // Finite input clamps as before, half-open bounds included.
    assert_eq!(
        bounds.clamp_position(Vec2::new(-5.0, 900.0), 800.0, 600.0, 1.0, 0.0),
        Vec2::new(0.0, 400.0)
    );
    let open = CameraBounds {
        min: Vec2::new(f32::NEG_INFINITY, 0.0),
        max: Vec2::new(100.0, f32::INFINITY),
    };
    assert_eq!(
        open.clamp_position(Vec2::new(-1e9, 1e9), 800.0, 600.0, 1.0, 0.0),
        Vec2::new(-1e9, 1e9)
    );
}

#[test]
fn the_unshaken_view_takes_the_shake_off() {
    let shaken = CameraState {
        position: Vec2::new(105.0, 47.0),
        zoom: 2.0,
        rotation: 0.25,
        shake: Vec2::new(5.0, -3.0),
        pixel_snap: false,
    };
    let view = shaken.unshaken();
    assert_eq!(view.position, Vec2::new(100.0, 50.0));
    assert_eq!(view.shake, Vec2::ZERO);
    assert_eq!((view.zoom, view.rotation), (2.0, 0.25));
    assert_eq!(view.unshaken(), view, "an unshaken view stays");
    assert_eq!(
        shaken.visible_world_aabb(800.0, 600.0).0 - view.visible_world_aabb(800.0, 600.0).0,
        Vec2::new(5.0, -3.0)
    );
}

/// Whether `build` panics.
fn refuses(build: impl FnOnce() + std::panic::UnwindSafe) -> bool {
    std::panic::catch_unwind(build).is_err()
}

#[test]
fn a_rig_refuses_values_out_of_range() {
    let rig = CameraRig::default();
    for height in [0.0, -720.0, f32::NAN, f32::INFINITY] {
        assert!(
            refuses(move || {
                let _ = rig.with_view_height(height);
            }),
            "{height}"
        );
    }
    for zoom in [0.0, -1.0, f32::NAN] {
        assert!(
            refuses(move || {
                let _ = rig.with_zoom(zoom);
            }),
            "{zoom}"
        );
    }
    assert!(refuses(move || {
        let _ = rig.with_blend(RigBlend {
            time: -0.5,
            ease: Easing::Linear,
        });
    }));
    assert!(refuses(|| {
        let _ = RigBlend::over(f32::NAN);
    }));
    assert!(refuses(move || {
        let _ = rig.with_bounds(CameraBounds {
            min: Vec2::new(10.0, 0.0),
            max: Vec2::new(0.0, 10.0),
        });
    }));
    assert!(refuses(move || {
        let _ = rig.with_bounds(CameraBounds {
            min: Vec2::new(f32::NAN, 0.0),
            max: Vec2::splat(10.0),
        });
    }));
    let follow = FollowRig::default();
    for smoothing in [Vec2::new(1.5, 0.5), Vec2::new(0.5, -0.1), Vec2::NAN] {
        assert!(
            refuses(move || {
                let _ = follow.with_smoothing(smoothing);
            }),
            "{smoothing}"
        );
    }
    assert!(refuses(move || {
        let _ = follow.with_dead_zone(Vec2::new(-1.0, 0.0));
    }));
    assert!(refuses(move || {
        let _ = follow.with_offset(Vec2::new(0.0, f32::INFINITY));
    }));
    assert!(refuses(|| {
        let _ = RigLead::velocity(-1.0, 0.5);
    }));
    assert!(refuses(|| {
        let _ = RigLead::velocity(96.0, f32::NAN);
    }));
    assert!(refuses(|| {
        let _ = RigLead::aim(96.0).with_smoothing(2.0);
    }));
    let lead = RigLead {
        from: LeadFrom::Aim,
        max: f32::NAN,
        time: 0.0,
        smoothing: 0.1,
    };
    assert!(refuses(move || {
        let _ = follow.with_lead(lead);
    }));
    assert!(refuses(|| {
        let _ = CameraRig::fixed(FixedRig::At(Vec2::NAN));
    }));
    assert!(refuses(|| {
        let _ = CameraRig::fixed(FixedRig::Rect(CameraBounds {
            min: Vec2::ZERO,
            max: Vec2::new(100.0, 0.0),
        }));
    }));
    assert!(refuses(|| {
        let _ = CameraRig::scripted(Vec2::new(f32::INFINITY, 0.0));
    }));
    let mut scripted = CameraRig::scripted(Vec2::ZERO);
    assert!(refuses(move || scripted.set_point(Vec2::NAN)));
    let mut controller = CameraController::default();
    assert!(refuses(move || controller.cut_to(Vec2::new(0.0, f32::NAN))));

    // In range, each builder keeps its value; an infinite bound stays open.
    let rig = rig
        .with_view_height(720.0)
        .with_zoom(2.0)
        .with_priority(-3)
        .with_blend(RigBlend::over(0.4).with_ease(Easing::BackIn))
        .with_bounds(CameraBounds::new(
            Vec2::new(f32::NEG_INFINITY, 0.0),
            Vec2::new(100.0, f32::INFINITY),
        ));
    assert_eq!(rig.view_height, Some(720.0));
    assert_eq!((rig.zoom, rig.priority, rig.blend.time), (2.0, -3, 0.4));
    assert_eq!(rig.blend.ease, Easing::BackIn);
    assert!(rig.is_live());
    assert!(!rig.lowered().is_live());
    let follow = follow
        .with_smoothing(Vec2::new(0.0, 1.0))
        .with_dead_zone(Vec2::new(640.0, 0.0))
        .with_lead(RigLead::aim(96.0).with_smoothing(1.0));
    assert_eq!(follow.lead.map(|lead| lead.max), Some(96.0));
}

#[test]
fn orientation_maps_ground_to_view_and_back_exactly() {
    let iso = Orientation::Isometric;
    for gx in -8..=8 {
        for gy in -8..=8 {
            let ground = Vec2::new(gx as f32 * 16.0, gy as f32 * 16.0);
            let view = iso.to_view(ground);
            assert_eq!(
                view,
                Vec2::new(((gx - gy) * 16) as f32, ((gx + gy) * 8) as f32)
            );
            assert_eq!(iso.to_ground(view), ground, "{ground}");
            // And from the view's side: every view point is some ground's.
            let point = Vec2::new(gx as f32 * 16.0, gy as f32 * 8.0);
            assert_eq!(iso.to_view(iso.to_ground(point)), point, "{point}");
        }
    }
    // A cell of side 32 draws as a 64 × 32 diamond.
    assert_eq!(iso.to_view(Vec2::new(32.0, 0.0)), Vec2::new(32.0, 16.0));
    assert_eq!(iso.to_view(Vec2::new(0.0, 32.0)), Vec2::new(-32.0, 16.0));
    assert_eq!(iso.to_view(Vec2::new(32.0, 32.0)), Vec2::new(0.0, 32.0));
}

#[test]
fn orientation_orthogonal_returns_its_input() {
    let ortho = Orientation::Orthogonal;
    let camera = CameraState {
        position: Vec2::new(30.0, -12.0),
        zoom: 2.0,
        ..CameraState::new()
    };
    for point in [Vec2::ZERO, Vec2::new(17.25, -3.5), Vec2::new(-1e6, 1e-3)] {
        assert_eq!(ortho.to_view(point), point);
        assert_eq!(ortho.to_ground(point), point);
        assert_eq!(
            ortho.ground_at(&camera, point),
            camera.screen_to_world(point)
        );
        assert_eq!(
            ortho.screen_at(&camera, point),
            camera.world_to_screen(point)
        );
    }
    let (min, max) = (Vec2::new(-4.0, 2.0), Vec2::new(9.0, 11.0));
    assert_eq!(ortho.view_rect(min, max), (min, max));
    assert_eq!(ortho.ground_rect(min, max), (min, max));
    for angle in [0.0, 0.3, -2.0, std::f32::consts::PI] {
        assert_eq!(ortho.ground_angle(angle), angle);
    }
}

#[test]
fn orientation_view_rect_and_ground_rect_hold_the_converted_corners() {
    let iso = Orientation::Isometric;
    // A 2 × 1 block of 32-unit cells draws in the AABB of its diamond.
    let (min, max) = iso.view_rect(Vec2::ZERO, Vec2::new(64.0, 32.0));
    assert_eq!((min, max), (Vec2::new(-32.0, 0.0), Vec2::new(64.0, 48.0)));
    // A view rect's ground AABB holds every ground point drawn in it.
    let (view_min, view_max) = (Vec2::new(-100.0, 20.0), Vec2::new(260.0, 200.0));
    let (ground_min, ground_max) = iso.ground_rect(view_min, view_max);
    for x in 0..=36 {
        for y in 0..=18 {
            let view = view_min + Vec2::new(x as f32, y as f32) * 10.0;
            let ground = iso.to_ground(view);
            assert!(
                ground.cmpge(ground_min).all() && ground.cmple(ground_max).all(),
                "{view} -> {ground} outside {ground_min}..{ground_max}"
            );
        }
    }
    // Its corners are the ground's of the view's corners.
    assert_eq!(ground_min, Vec2::new(-30.0, -110.0));
    assert_eq!(ground_max, Vec2::new(330.0, 250.0));
}

#[test]
fn orientation_ground_angle_names_the_screens_eight_headings() {
    let iso = Orientation::Isometric;
    for step in 0..8 {
        let screen = step as f32 * std::f32::consts::FRAC_PI_4;
        let ground = iso.ground_angle(screen);
        let drawn = iso.to_view(Vec2::from_angle(ground));
        let back = drawn.y.atan2(drawn.x);
        let delta = (back - screen).rem_euclid(std::f32::consts::TAU);
        assert!(
            delta < 1e-5 || std::f32::consts::TAU - delta < 1e-5,
            "screen {screen}: ground {ground} draws at {back}"
        );
    }
    // Screen east is ground (1, -1); screen south (y down) is ground (1, 1).
    assert!((iso.ground_angle(0.0) + std::f32::consts::FRAC_PI_4).abs() < 1e-6);
    assert!((iso.ground_angle(FRAC_PI_2) - std::f32::consts::FRAC_PI_4).abs() < 1e-6);
}

#[test]
fn orientation_ground_at_inverts_screen_at() {
    let iso = Orientation::Isometric;
    let camera = CameraState {
        position: Vec2::new(-320.0, 40.0),
        zoom: 2.0,
        rotation: 0.0,
        shake: Vec2::ZERO,
        pixel_snap: false,
    };
    for ground in [
        Vec2::ZERO,
        Vec2::new(128.0, 64.0),
        Vec2::new(-40.0, 300.0),
        Vec2::new(17.5, -9.25),
    ] {
        let screen = iso.screen_at(&camera, ground);
        assert_eq!(screen, camera.world_to_screen(iso.to_view(ground)));
        assert_vec2_close(iso.ground_at(&camera, screen), ground);
    }
    // The window's top-left shows the camera's view point.
    assert_vec2_close(
        iso.ground_at(&camera, Vec2::ZERO),
        iso.to_ground(camera.position),
    );
}

#[test]
fn orientation_of_a_world_is_its_resource_and_orthogonal_without_one() {
    let mut world = World::new();
    assert_eq!(Orientation::of(&world), Orientation::Orthogonal);
    assert!(!Orientation::of(&world).is_isometric());
    world.insert_resource(Orientation::Isometric);
    assert_eq!(Orientation::of(&world), Orientation::Isometric);
    assert!(Orientation::of(&world).is_isometric());
    // Its JSON names are snake case.
    assert_eq!(
        serde_json::to_string(&Orientation::Isometric).unwrap(),
        "\"isometric\""
    );
    let ortho: Orientation = serde_json::from_str("\"orthogonal\"").unwrap();
    assert_eq!(ortho, Orientation::Orthogonal);
    assert!(serde_json::from_str::<Orientation>("\"staggered\"").is_err());
}

// Rigs through the isometric view (redo 8.12): they live in the view's
// space, so a follow converts its target's point and its lead.

/// An 800 × 600 window.
const WINDOW: Vec2 = Vec2::new(800.0, 600.0);
const DT: f32 = 1.0 / 60.0;

/// A World with a camera and its controller, under the isometric view.
fn isometric_camera() -> World {
    let mut world = World::new();
    world.insert_resource(Orientation::Isometric);
    world.insert_resource(CameraState::new());
    world.insert_resource(CameraController::default());
    world
}

fn base_rig(world: &mut World) -> &mut CameraRig {
    &mut world.resource_mut::<CameraController>().rig
}

/// The winner's lead this frame: its led point less its anchor.
fn led_by(world: &World) -> Vec2 {
    let frame = world.resource::<CameraController>().frame();
    frame.lead.unwrap() - frame.anchor.unwrap()
}

fn assert_near(actual: Vec2, expected: Vec2, within: f32) {
    assert!(
        (actual - expected).length() <= within,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn a_follow_frames_its_targets_drawn_point_through_the_view() {
    let mut world = isometric_camera();
    let target = world.spawn_with((Transform::from_position(Vec2::new(1000.0, 500.0)),));
    *base_rig(&mut world) = CameraRig::follow(FollowRig::of(target));
    let camera = update(&mut world, WINDOW, DT).unwrap();
    // Ground (1000, 500) draws at (500, 750): the view centres that.
    assert_eq!(camera.position, Vec2::new(500.0 - 400.0, 750.0 - 300.0));
    let frame = world.resource::<CameraController>().frame();
    assert_eq!(frame.anchor, Some(Vec2::new(500.0, 750.0)));
    // An offset is in view units.
    *base_rig(&mut world) =
        CameraRig::follow(FollowRig::of(target).with_offset(Vec2::new(40.0, -20.0)));
    let camera = update(&mut world, WINDOW, DT).unwrap();
    assert_eq!(camera.position, Vec2::new(140.0, 430.0));
    // Orthogonal, as today: the ground point itself.
    world.remove_resource::<Orientation>();
    *base_rig(&mut world) = CameraRig::follow(FollowRig::of(target));
    let camera = update(&mut world, WINDOW, DT).unwrap();
    assert_eq!(camera.position, Vec2::new(600.0, 200.0));
}

#[test]
fn a_velocity_lead_runs_along_the_drawn_velocity_through_the_view() {
    let mut world = isometric_camera();
    let start = Vec2::new(640.0, 360.0);
    let runner = world.spawn_with((
        Transform::from_position(start),
        Velocity(Vec2::new(400.0, 0.0)),
    ));
    let ahead = RigLead::velocity(1000.0, 0.25).with_smoothing(1.0);
    *base_rig(&mut world) = CameraRig::follow(FollowRig::of(runner).with_lead(ahead));
    update(&mut world, WINDOW, DT);
    // Ground (400, 0) a second draws as (400, 200): a quarter second of it.
    let anchor = Orientation::Isometric.to_view(start);
    let frame = world.resource::<CameraController>().frame();
    assert_eq!(frame.anchor, Some(anchor));
    assert_near(led_by(&world), Vec2::new(100.0, 50.0), 1e-4);
    // Without a Velocity, the drawn point's change, already in the view:
    // ground (0, 6) a frame draws as (−6, 3), (−360, 180) a second.
    world.remove_component::<Velocity>(runner);
    for _ in 0..3 {
        world.get_mut::<Transform>(runner).unwrap().position.y += 6.0;
        update(&mut world, WINDOW, DT);
    }
    assert_near(led_by(&world), Vec2::new(-90.0, 45.0), 1e-2);
}

#[test]
fn a_point_lead_holds_across_a_change_of_orientation_through_the_view() {
    // A lead from the point's change, with no Velocity: the point stands
    // still while the World turns isometric, so the lead stays at rest.
    let mut world = isometric_camera();
    world.insert_resource(Orientation::Orthogonal);
    let still = world.spawn_with((Transform::from_position(Vec2::new(500.0, 500.0)),));
    let ahead = RigLead::velocity(1000.0, 0.25).with_smoothing(1.0);
    *base_rig(&mut world) = CameraRig::follow(FollowRig::of(still).with_lead(ahead));
    update(&mut world, WINDOW, DT);
    world.insert_resource(Orientation::Isometric);
    update(&mut world, WINDOW, DT);
    assert_near(led_by(&world), Vec2::ZERO, 1e-4);
    // Moving on, its change converts: ground (0, 6) a frame draws as
    // (−6, 3), a quarter second of (−360, 180) a second.
    world.get_mut::<Transform>(still).unwrap().position.y += 6.0;
    update(&mut world, WINDOW, DT);
    assert_near(led_by(&world), Vec2::new(-90.0, 45.0), 1e-2);
}

#[test]
fn an_aim_lead_runs_along_the_drawn_aim_renormalised_through_the_view() {
    let mut world = isometric_camera();
    let gunner = world.spawn_with((Transform::from_position(Vec2::new(200.0, 100.0)),));
    *base_rig(&mut world) =
        CameraRig::follow(FollowRig::of(gunner).with_lead(RigLead::aim(96.0).with_smoothing(1.0)));
    world.insert_resource(CameraAim(|_, _| Some(Vec2::X)));
    update(&mut world, WINDOW, DT);
    // Ground +x draws along (1, 0.5): 96 view units that way.
    let along = Vec2::new(1.0, 0.5).normalize();
    assert_near(led_by(&world), along * 96.0, 1e-4);
}

#[test]
fn the_frames_boxes_land_on_their_view_rects_through_the_view() {
    use crate::debug_draw::DebugShape;
    let mut world = isometric_camera();
    world.insert_resource(DebugDraw::new());
    let runner = world.spawn_with((Transform::from_position(Vec2::new(900.0, 300.0)),));
    let bounds = CameraBounds::new(Vec2::new(-1000.0, -800.0), Vec2::new(3000.0, 2000.0));
    *base_rig(&mut world) =
        CameraRig::follow(FollowRig::of(runner).with_dead_zone(Vec2::new(200.0, 100.0)))
            .with_bounds(bounds);
    world.resource_mut::<CameraController>().draw_shapes = true;
    update(&mut world, WINDOW, DT);
    let frame = world.resource::<CameraController>().frame();
    let zone = frame.dead_zone.unwrap();
    let anchor = frame.anchor.unwrap();
    // Lines alone, which the debug drain draws between their ends' view
    // points: there they are the boxes' edges and the anchor's cross.
    let iso = Orientation::Isometric;
    let drawn: Vec<(Vec2, Vec2)> = world
        .resource::<DebugDraw>()
        .commands()
        .iter()
        .map(|command| match command.shape {
            DebugShape::Line { a, b } => (iso.to_view(a), iso.to_view(b)),
            other => panic!("{other:?} under the view"),
        })
        .collect();
    let edges = |min: Vec2, max: Vec2| {
        let corners = [min, Vec2::new(max.x, min.y), max, Vec2::new(min.x, max.y)];
        (0..4).map(move |i| (corners[i], corners[(i + 1) % 4]))
    };
    let cross = [
        (
            anchor - Vec2::new(CROSS, 0.0),
            anchor + Vec2::new(CROSS, 0.0),
        ),
        (
            anchor - Vec2::new(0.0, CROSS),
            anchor + Vec2::new(0.0, CROSS),
        ),
    ];
    let expected: Vec<(Vec2, Vec2)> = edges(zone.min, zone.max)
        .chain(edges(bounds.min, bounds.max))
        .chain(cross)
        .collect();
    assert_eq!(drawn.len(), expected.len());
    for ((a, b), (from, to)) in drawn.iter().zip(&expected) {
        assert_near(*a, *from, 1e-3);
        assert_near(*b, *to, 1e-3);
    }
    // The zone stands on this frame's view, centred.
    let camera = *world.resource::<CameraState>();
    assert_near(
        zone.min,
        camera.position + (WINDOW - Vec2::new(200.0, 100.0)) * 0.5,
        1e-3,
    );
}

/// A table with level 1 and a storey of 24, in `world`.
fn upstairs_table(world: &mut World) {
    use crate::floors::{Above, Floors};
    use crate::physics::PhysicsLayers;
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    world.insert_resource(table);
}

#[test]
fn upstairs_a_follow_rises_with_its_targets_lift() {
    use crate::floors::Floor;
    let mut world = isometric_camera();
    upstairs_table(&mut world);
    let target = world.spawn_with((Transform::from_position(Vec2::new(1000.0, 500.0)),));
    *base_rig(&mut world) = CameraRig::follow(FollowRig::of(target));
    let camera = update(&mut world, WINDOW, DT).unwrap();
    // On floor 0 the drawn point is the view point, (500, 750).
    assert_eq!(camera.position, Vec2::new(100.0, 450.0));
    // On floor 1 it is a storey, 24, higher: the camera rises with it.
    world.insert(target, Floor(1));
    let camera = update(&mut world, WINDOW, DT).unwrap();
    assert_eq!(camera.position, Vec2::new(100.0, 426.0));
    assert_eq!(
        world.resource::<CameraController>().frame().anchor,
        Some(Vec2::new(500.0, 726.0))
    );
}

#[test]
fn upstairs_the_view_floor_is_the_nearest_visible_focuss() {
    use crate::components::{ViewFocus, Visibility};
    use crate::floors::Floor;
    let mut world = World::new();
    let focus = |at: Vec2| (Transform::from_position(at), ViewFocus::default());
    world.spawn_with(focus(Vec2::new(0.0, 0.0)));
    let upstairs = world.spawn_with(focus(Vec2::new(100.0, 124.0)));
    world.insert(upstairs, Floor(1));
    // Without a table there is no view floor.
    assert_eq!(view_floor(&world, Vec2::new(100.0, 100.0)), None);
    upstairs_table(&mut world);
    // The upstairs focus draws at (100, 100), a storey up from its ground
    // point: it is the nearest to a centre there.
    assert_eq!(
        view_floor(&world, Vec2::new(100.0, 100.0)),
        Some((1, Vec2::new(100.0, 124.0)))
    );
    assert_eq!(
        view_floor(&world, Vec2::new(10.0, 0.0)),
        Some((0, Vec2::ZERO))
    );
    // A hidden focus does not count.
    world.insert(upstairs, Visibility { visible: false });
    assert_eq!(
        view_floor(&world, Vec2::new(100.0, 100.0)),
        Some((0, Vec2::ZERO))
    );
}

// Sexton's look: `render.pixel_snap`, the drawn top-left on whole screen
// pixels.

/// Whether `value`, a screen coordinate, is a whole number to within float
/// rounding.
fn whole(value: f32) -> bool {
    (value - value.round()).abs() < 2e-3
}

/// The square scene's camera in Sexton's look plan: a fractional top-left
/// at zoom 3, snapped or not.
fn fractional(pixel_snap: bool) -> CameraState {
    CameraState {
        position: Vec2::new(-639.25, 1944.375),
        zoom: 3.0,
        pixel_snap,
        ..CameraState::new()
    }
}

#[test]
fn pixel_snap_parses_off_by_default_and_on() {
    assert!(!crate::config::RenderConfig::default().pixel_snap);
    let parsed: crate::config::RenderConfig = serde_json::from_str("{}").unwrap();
    assert!(!parsed.pixel_snap);
    let parsed: crate::config::RenderConfig =
        serde_json::from_str(r#"{ "pixel_snap": true }"#).unwrap();
    assert!(parsed.pixel_snap);
    assert!(!CameraState::new().pixel_snap);
}

#[test]
fn pixel_snap_on_draws_from_whole_screen_pixels() {
    let camera = fractional(true);
    let drawn = camera.drawn_position();
    assert!(whole(drawn.x * 3.0) && whole(drawn.y * 3.0), "{drawn}");
    assert!((drawn - camera.position).abs().max_element() <= 0.5 / 3.0 + 1e-4);
    // The follow's own position stays as written.
    assert_eq!(camera.position, Vec2::new(-639.25, 1944.375));
    // The matrix's translation is on the grid: the drawn top-left is the
    // window's corner, and a snapped point lands on a whole pixel.
    let (width, height) = (1280.0, 720.0);
    let view_projection = camera.view_projection(width, height);
    let screen_of = |point: Vec2| {
        let ndc = view_projection.project_point3(point.extend(0.0));
        Vec2::new(
            f32::midpoint(ndc.x, 1.0) * width,
            f32::midpoint(1.0, -ndc.y) * height,
        )
    };
    let corner = screen_of(drawn);
    assert!(corner.abs().max_element() < 1e-2, "{corner}");
    for offset in [Vec2::new(100.1, 50.2), Vec2::new(321.7, 201.3)] {
        let point = camera.position + offset;
        let snapped = camera.snap(point);
        assert!((snapped - point).abs().max_element() <= 0.5 / 3.0 + 1e-4);
        let screen = screen_of(snapped);
        assert!(
            whole(screen.x) && whole(screen.y),
            "{point} draws at {screen}"
        );
        let mapped = camera.world_to_screen(snapped);
        assert!(whole(mapped.x) && whole(mapped.y), "{mapped}");
        assert!((camera.screen_to_world(mapped) - snapped).length() < 1e-3);
    }
    let (min, max) = camera.visible_world_aabb(width, height);
    assert_eq!(min, drawn);
    assert_eq!(max, drawn + Vec2::new(width, height) / 3.0);
}

#[test]
fn pixel_snap_off_is_todays_camera_bit_for_bit() {
    let camera = fractional(false);
    let point = Vec2::new(10.1, 20.2);
    assert_eq!(camera.snap(point), point);
    assert_eq!(camera.drawn_position(), camera.position);
    let (width, height) = (1280.0, 720.0);
    let expected = glam::camera::rh::proj::directx::orthographic(
        -639.25,
        -639.25 + width / 3.0,
        1944.375 + height / 3.0,
        1944.375,
        -1.0,
        1.0,
    );
    assert_eq!(camera.view_projection(width, height), expected);
    let screen = Vec2::new(100.0, 50.0);
    assert_eq!(
        camera.screen_to_world(screen),
        camera.position + screen / 3.0
    );
}

#[test]
fn pixel_snap_a_pixel_on_either_side_of_a_cells_drawn_edge_maps_into_the_cell_drawn_there() {
    // A top-left 0.45 of a screen pixel past the grid on each axis, which
    // the snap takes back: a mapping through the unrounded top-left would
    // put the pixel just outside the edge inside it.
    let camera = CameraState {
        position: Vec2::new(10.15, 20.15),
        zoom: 3.0,
        pixel_snap: true,
        ..CameraState::new()
    };
    let iso = Orientation::Isometric;
    // Cell (20, 30) of 32 px cells: its diamond's top-left edge runs from
    // its left vertex, ground (640, 992), to its top, ground (640, 960),
    // both drawn where the snapped camera puts them.
    let vertex = |ground: Vec2| camera.world_to_screen(camera.snap(iso.to_view(ground)));
    let (left, top) = (
        vertex(Vec2::new(640.0, 992.0)),
        vertex(Vec2::new(640.0, 960.0)),
    );
    assert!(whole(left.x) && whole(left.y) && whole(top.x) && whole(top.y));
    let middle = ((left + top) * 0.5).round();
    let cell = |screen: Vec2| (iso.ground_at(&camera, screen) / 32.0).floor();
    // The two pixel centres nearest the edge, half a pixel's step across
    // it on either side: the one below it is the cell's, the one above
    // its neighbour's across x 640.
    assert_eq!(cell(middle + Vec2::new(-0.5, 0.5)), Vec2::new(20.0, 30.0));
    assert_eq!(cell(middle + Vec2::new(0.5, -0.5)), Vec2::new(19.0, 30.0));
    // Unsnapped, the mapping runs 0.45 of a pixel off the drawing.
    let loose = CameraState {
        pixel_snap: false,
        ..camera
    };
    let unsnapped = (iso.ground_at(&loose, middle + Vec2::new(0.5, -0.5)) / 32.0).floor();
    assert_eq!(unsnapped, Vec2::new(20.0, 30.0));
}

#[test]
fn pixel_snap_survives_consecutive_follow_updates() {
    let mut world = isometric_camera();
    world.resource_mut::<CameraState>().pixel_snap = true;
    let target = world.spawn_with((Transform::from_position(Vec2::new(1000.3, 500.7)),));
    *base_rig(&mut world) = CameraRig::follow(FollowRig::of(target));
    for _ in 0..3 {
        let camera = update(&mut world, WINDOW, DT).unwrap();
        assert!(camera.pixel_snap);
        assert!(world.resource::<CameraState>().pixel_snap);
    }
    // The follow writes its own unrounded corner.
    let camera = *world.resource::<CameraState>();
    let centre = Orientation::Isometric.to_view(Vec2::new(1000.3, 500.7));
    assert_near(camera.position, centre - WINDOW * 0.5, 1e-3);
    assert_ne!(camera.drawn_position(), camera.position);
    // Off stays off.
    world.resource_mut::<CameraState>().pixel_snap = false;
    assert!(!update(&mut world, WINDOW, DT).unwrap().pixel_snap);
}

#[test]
fn pixel_snap_quads_that_meet_still_meet_and_whole_sizes_keep_theirs() {
    // Two 16 px cells side by side at zoom 1.1, 17.6 screen px each.
    let camera = CameraState {
        position: Vec2::new(0.37, 0.0),
        zoom: 1.1,
        pixel_snap: true,
        ..CameraState::new()
    };
    for x in [3.3, 3.71, 4.05] {
        let (a, a_size) = camera.snap_rect(Vec2::new(x, 0.0), Vec2::splat(16.0));
        let (b, _) = camera.snap_rect(Vec2::new(x + 16.0, 0.0), Vec2::splat(16.0));
        let (right, left) = (
            camera.world_to_screen(a + a_size),
            camera.world_to_screen(b),
        );
        assert!((right.x - left.x).abs() < 2e-3, "{right} and {left}");
        assert!(whole(right.x) && whole(left.x));
    }
    // A frame of whole pixels keeps its size wherever it stands: a
    // 192-texel frame at a third scale is 192 px at zoom 3.
    let camera = fractional(true);
    let frame = Vec2::new(192.0, 240.0) * (1.0 / 3.0);
    for x in [0.1, 0.25, 0.5, 1.0 / 6.0, -0.5 / 3.0, 1234.567] {
        let (_, size) = camera.snap_rect(Vec2::new(x, -x), frame);
        let pixels = size * 3.0;
        assert!(
            (pixels - Vec2::new(192.0, 240.0)).abs().max_element() < 2e-3,
            "{pixels}"
        );
    }
    // Off, as given.
    let off = fractional(false);
    let quad = (Vec2::new(0.1, 0.2), Vec2::new(3.3, 4.4));
    assert_eq!(off.snap_rect(quad.0, quad.1), quad);
}
