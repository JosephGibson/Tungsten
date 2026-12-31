use super::*;

#[test]
fn transform_default_is_identity() {
    let t = Transform::default();
    assert_eq!(t.position, Vec2::ZERO);
    assert_eq!(t.rotation, 0.0);
    assert_eq!(t.scale, Vec2::ONE);
}

#[test]
fn transform_from_position_sets_position_only() {
    let t = Transform::from_position(Vec2::new(7.0, -2.0));
    assert_eq!(t.position, Vec2::new(7.0, -2.0));
    assert_eq!(t.rotation, 0.0);
    assert_eq!(t.scale, Vec2::ONE);
}

#[test]
fn sync_position_to_transform_copies_position() {
    let mut world = World::new();
    let e = world.spawn();
    world.insert(e, Position(Vec2::new(3.0, 4.0)));
    world.insert(
        e,
        Transform {
            position: Vec2::ZERO,
            rotation: 1.5,
            scale: Vec2::splat(2.0),
        },
    );

    sync_position_to_transform(&mut world);

    let t = world.get::<Transform>(e).unwrap();
    assert_eq!(t.position, Vec2::new(3.0, 4.0));
    assert_eq!(t.rotation, 1.5);
    assert_eq!(t.scale, Vec2::splat(2.0));
}

#[test]
fn sync_position_to_transform_skips_entities_missing_either() {
    let mut world = World::new();
    let only_position = world.spawn();
    world.insert(only_position, Position(Vec2::new(9.0, 9.0)));

    let only_transform = world.spawn();
    world.insert(only_transform, Transform::default());

    sync_position_to_transform(&mut world);

    assert!(world.get::<Transform>(only_position).is_none());
    assert_eq!(
        world.get::<Transform>(only_transform).unwrap().position,
        Vec2::ZERO
    );
}

#[test]
fn sync_position_to_transform_does_not_touch_position() {
    let mut world = World::new();
    let e = world.spawn();
    world.insert(e, Position(Vec2::new(1.0, 2.0)));
    world.insert(e, Transform::default());

    sync_position_to_transform(&mut world);

    world.get_mut::<Transform>(e).unwrap().position = Vec2::splat(42.0);
    assert_eq!(world.get::<Position>(e).unwrap().0, Vec2::new(1.0, 2.0));
}

#[test]
fn parallax_identity_factor_is_world_locked() {
    let authored = Vec2::new(120.0, -45.0);
    let camera = Vec2::new(900.0, 300.0);
    assert_eq!(
        parallax_world_position(authored, Vec2::ONE, camera),
        authored
    );
}

#[test]
fn parallax_zero_factor_is_screen_locked() {
    let authored = Vec2::new(10.0, 20.0);
    let camera = Vec2::new(640.0, -360.0);
    // Screen-locked: the layer rides the camera, so its on-screen offset from
    // the camera origin stays `authored` at every camera position.
    let remapped = parallax_world_position(authored, Vec2::ZERO, camera);
    assert_eq!(remapped, authored + camera);
    assert_eq!(remapped - camera, authored);
}

#[test]
fn parallax_applies_factors_per_axis() {
    let remapped = parallax_world_position(
        Vec2::new(100.0, 200.0),
        Vec2::new(0.25, 1.0),
        Vec2::new(400.0, 800.0),
    );
    assert_eq!(remapped, Vec2::new(100.0 + 400.0 * 0.75, 200.0));
}

#[test]
fn parallax_handles_negative_camera_positions() {
    let remapped = parallax_world_position(
        Vec2::new(0.0, 0.0),
        Vec2::splat(0.5),
        Vec2::new(-200.0, -100.0),
    );
    assert_eq!(remapped, Vec2::new(-100.0, -50.0));
}

fn squash(duration: f32) -> SpriteSquashStretch {
    SpriteSquashStretch {
        on: SquashTrigger::OnLand,
        amount: Vec2::new(1.25, 0.75),
        duration,
        easing: Easing::Linear,
    }
}

#[test]
fn squash_envelope_endpoints_return_base_scale() {
    let s = squash(0.2);
    let base = Vec2::new(2.0, 3.0);
    assert_eq!(s.scale_at(base, 0.0), base);
    assert_eq!(s.scale_at(base, 0.2), base);
    assert_eq!(s.scale_at(base, 5.0), base);
}

#[test]
fn squash_envelope_midpoint_hits_amount() {
    let s = squash(0.2);
    let got = s.scale_at(Vec2::ONE, 0.1);
    let delta = (got - s.amount).abs();
    assert!(delta.x <= 1e-6 && delta.y <= 1e-6, "got {got:?}");
}

#[test]
fn squash_envelope_scales_relative_to_base() {
    let s = squash(0.2);
    let base = Vec2::new(4.0, 8.0);
    let got = s.scale_at(base, 0.1);
    let expected = base * s.amount;
    let delta = (got - expected).abs();
    assert!(delta.x <= 1e-5 && delta.y <= 1e-5, "got {got:?}");
}

#[test]
fn squash_envelope_zero_duration_is_inert() {
    let base = Vec2::new(1.5, 1.5);
    assert_eq!(squash(0.0).scale_at(base, 0.0), base);
    assert_eq!(squash(0.0).scale_at(base, 0.5), base);
    assert_eq!(squash(-1.0).scale_at(base, 0.5), base);
}

// Redo 7.10p: named sprite points.

#[test]
fn sprite_point_follows_flip_scale_and_turn() {
    use crate::assets::{AssetRegistry, FilterMode, TextureHandle, UvRect};
    use std::path::PathBuf;

    let mut world = World::new();
    let mut assets = AssetRegistry::new();
    for id in ["keg", "plain"] {
        assets.register_sprite(
            id.into(),
            FilterMode::Nearest,
            16,
            32,
            PathBuf::from(format!("{id}.png")),
            TextureHandle(0),
            UvRect::FULL,
            None,
            None,
            None,
        );
        assets.set_sprite_points(id, [("fuse".to_string(), [4.0, 0.0])].into());
    }
    assets.set_sprite_frame("keg", None, Some([8.0, 32.0]));
    let keg = assets.sprite_id("keg").unwrap();
    let plain = assets.sprite_id("plain").unwrap();
    world.insert_resource(assets);
    let at = Vec2::new(100.0, 50.0);
    let spawn = |world: &mut World, sprite, rotation, scale, flip| {
        world.spawn_with((
            Transform {
                position: at,
                rotation,
                scale: Vec2::splat(scale),
            },
            Sprite::new(sprite),
            SpriteFlip(flip),
        ))
    };
    let close = |got: Option<Vec2>, want: Vec2| got.is_some_and(|got| got.distance(want) < 1e-4);
    // Anchored at its bottom centre and doubled: the fuse 8 px right of the
    // anchor's column, 64 px up.
    let upright = spawn(&mut world, keg, 0.0, 2.0, false);
    assert!(close(
        sprite_point(&world, upright, "fuse"),
        Vec2::new(92.0, -14.0)
    ));
    // Flipped, it mirrors about the anchor.
    let flipped = spawn(&mut world, keg, 0.0, 2.0, true);
    assert!(close(
        sprite_point(&world, flipped, "fuse"),
        Vec2::new(108.0, -14.0)
    ));
    // Turned a quarter, about the anchor on the entity.
    let turned = spawn(&mut world, keg, std::f32::consts::FRAC_PI_2, 2.0, false);
    assert!(close(
        sprite_point(&world, turned, "fuse"),
        Vec2::new(164.0, 42.0)
    ));
    // Without an anchor it turns about the quad's centre.
    let centred = spawn(&mut world, plain, std::f32::consts::FRAC_PI_2, 1.0, false);
    assert!(close(
        sprite_point(&world, centred, "fuse"),
        Vec2::new(124.0, 62.0)
    ));
    assert_eq!(
        sprite_point(&world, upright, "spout"),
        None,
        "no such point"
    );
    let bare = world.spawn_with((Sprite::new(keg),));
    assert_eq!(sprite_point(&world, bare, "fuse"), None, "no Transform");
    let unregistered = world.spawn_with((
        Transform::from_position(at),
        Sprite::new(SpriteAssetId::new(9)),
    ));
    assert_eq!(sprite_point(&world, unregistered, "fuse"), None);
}

// Redo 8.12: `DrawHeight` and named points under the isometric view.

/// A World holding `keg`, 16 × 32 anchored at its bottom centre, and
/// `plain`, unanchored, each with a `fuse` point at [4, 0], in `orientation`
/// when one is given.
fn draw_height_world(orientation: Option<crate::camera::Orientation>) -> World {
    use crate::assets::{AssetRegistry, FilterMode, TextureHandle, UvRect};
    use std::path::PathBuf;

    let mut world = World::new();
    let mut assets = AssetRegistry::new();
    for id in ["keg", "plain"] {
        assets.register_sprite(
            id.into(),
            FilterMode::Nearest,
            16,
            32,
            PathBuf::from(format!("{id}.png")),
            TextureHandle(0),
            UvRect::FULL,
            None,
            None,
            None,
        );
        assets.set_sprite_points(id, [("fuse".to_string(), [4.0, 0.0])].into());
    }
    assets.set_sprite_frame("keg", None, Some([8.0, 32.0]));
    world.insert_resource(assets);
    if let Some(orientation) = orientation {
        world.insert_resource(orientation);
    }
    world
}

fn draw_height_spawn(
    world: &mut World,
    id: &str,
    (rotation, scale, flip): (f32, f32, bool),
    height: Option<f32>,
) -> Entity {
    let sprite = world
        .resource::<crate::assets::AssetRegistry>()
        .sprite_id(id)
        .unwrap();
    let entity = world.spawn_with((
        Transform {
            position: Vec2::new(100.0, 50.0),
            rotation,
            scale: Vec2::splat(scale),
        },
        Sprite::new(sprite),
        SpriteFlip(flip),
    ));
    if let Some(height) = height {
        world.insert(entity, DrawHeight(height));
    }
    entity
}

#[test]
fn draw_height_lifts_a_named_point_up_the_screen() {
    let mut world = draw_height_world(None);
    assert_eq!(DrawHeight::default(), DrawHeight(0.0));
    let flat = draw_height_spawn(&mut world, "keg", (0.0, 2.0, false), None);
    let lifted = draw_height_spawn(&mut world, "keg", (0.0, 2.0, false), Some(24.0));
    let zero = draw_height_spawn(&mut world, "keg", (0.0, 2.0, false), Some(0.0));
    let flat_at = sprite_point(&world, flat, "fuse").unwrap();
    assert_eq!(flat_at, Vec2::new(92.0, -14.0));
    assert_eq!(
        sprite_point(&world, lifted, "fuse"),
        Some(flat_at - Vec2::new(0.0, 24.0)),
        "24 view pixels up a y-down screen"
    );
    assert_eq!(sprite_point(&world, zero, "fuse"), Some(flat_at));
}

#[test]
fn draw_height_sprite_point_under_the_view_lands_on_the_drawn_point() {
    use crate::camera::Orientation;
    use std::f32::consts::FRAC_PI_2;

    let iso = Orientation::Isometric;
    let mut world = draw_height_world(Some(iso));
    let close = |got: Vec2, want: Vec2| got.distance(want) < 1e-4;
    // Lifted 24, flipped, doubled and turned a quarter: its anchor draws at
    // to_view(100, 50) = (50, 75), 24 up; the mirrored fuse sits 8 right
    // and 64 up of the anchor, which the quarter turn makes 64 right and 8
    // down.
    let keg = draw_height_spawn(&mut world, "keg", (FRAC_PI_2, 2.0, true), Some(24.0));
    let drawn = Vec2::new(50.0, 51.0) + Vec2::new(64.0, 8.0);
    let ground = sprite_point(&world, keg, "fuse").unwrap();
    assert!(close(iso.to_view(ground), drawn), "{ground}");
    assert!(close(ground, Vec2::new(116.0, 2.0)), "{ground}");
    // Unanchored and upright, the quad's top-left draws at the view point:
    // the fuse 4 px right of it, back on the ground.
    let plain = draw_height_spawn(&mut world, "plain", (0.0, 1.0, false), None);
    let ground = sprite_point(&world, plain, "fuse").unwrap();
    assert!(
        close(iso.to_view(ground), Vec2::new(54.0, 75.0)),
        "{ground}"
    );
}

#[test]
fn draw_height_orthogonal_sprite_point_is_as_before() {
    use crate::camera::Orientation;
    use std::f32::consts::FRAC_PI_2;

    // The values the named-point test above pins, with the orthogonal
    // resource absent and inserted alike.
    let cases = [
        ("keg", (0.0, 2.0, false), Vec2::new(92.0, -14.0)),
        ("keg", (0.0, 2.0, true), Vec2::new(108.0, -14.0)),
        ("keg", (FRAC_PI_2, 2.0, false), Vec2::new(164.0, 42.0)),
        ("plain", (FRAC_PI_2, 1.0, false), Vec2::new(124.0, 62.0)),
    ];
    let mut points = Vec::new();
    for orientation in [None, Some(Orientation::Orthogonal)] {
        let mut world = draw_height_world(orientation);
        for (id, pose, want) in cases {
            let entity = draw_height_spawn(&mut world, id, pose, None);
            let got = sprite_point(&world, entity, "fuse").unwrap();
            assert!(got.distance(want) < 1e-4, "{id} {pose:?}: {got}");
            points.push(got);
        }
    }
    let (absent, inserted) = points.split_at(cases.len());
    assert_eq!(absent, inserted, "bit for bit");
}

#[test]
fn view_focus_defaults_to_a_48_by_64_box_and_a_fade_of_0_35() {
    let focus = ViewFocus::default();
    assert_eq!(focus.size, Vec2::new(48.0, 64.0));
    assert!((focus.fade - 0.35).abs() < f32::EPSILON);
}

// Named points on a stack's pictures.

#[test]
fn a_point_is_found_on_a_layers_picture() {
    use crate::assets::{AssetRegistry, FilterMode, TextureHandle, UvRect};

    let mut world = draw_height_world(None);
    let assets = world.resource_mut::<AssetRegistry>();
    let [gun, flag] = [
        ("gun", [("fuse", [0.0, 0.0]), ("muzzle", [9.0, 2.0])]),
        ("flag", [("muzzle", [1.0, 1.0]), ("tip", [3.0, 0.0])]),
    ]
    .map(|(id, points)| {
        let sprite = assets.register_sprite(
            id.into(),
            FilterMode::Nearest,
            10,
            6,
            format!("{id}.png").into(),
            TextureHandle(0),
            UvRect::FULL,
            None,
            None,
            None,
        );
        let points = points.map(|(name, at)| (name.to_string(), at));
        assets.set_sprite_points(id, points.into());
        sprite
    });
    let [body, turned] =
        [false, true].map(|flip| draw_height_spawn(&mut world, "keg", (0.0, 2.0, flip), None));
    assert_eq!(frame_point(&world, body, "muzzle"), None, "no picture yet");
    let at = |sprite, at| SpriteLayer {
        at,
        ..SpriteLayer::new(sprite)
    };
    // The first is not loaded: it has no point, and hides none behind it.
    let stack = SpriteLayers(vec![
        at(SpriteAssetId::new(99), [0, 0]),
        at(gun, [5, -3]),
        at(flag, [1, 2]),
    ]);
    world.insert(body, stack.clone());
    world.insert(turned, stack);
    // The frame's own, else the first picture's that has it, from where
    // that picture stands.
    let found = |name: &str| frame_point(&world, body, name);
    assert_eq!(found("fuse"), Some([4.0, 0.0]));
    assert_eq!(found("muzzle"), Some([14.0, -1.0]));
    assert_eq!(found("tip"), Some([4.0, 2.0]));
    assert_eq!(found("spout"), None);
    // Drawn where the frame's own would be: twice the size from its corner
    // at (84, -14), and turned over with the frame.
    let drawn = |entity| sprite_point(&world, entity, "muzzle");
    assert_eq!(drawn(body), Some(Vec2::new(112.0, -16.0)));
    assert_eq!(drawn(turned), Some(Vec2::new(88.0, -16.0)));
}
