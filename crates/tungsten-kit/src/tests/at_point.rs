use std::path::PathBuf;

use super::*;
use glam::Vec3;
use serde_json::json;
use tungsten_core::assets::{AnimationData, AnimationFrame, FilterMode, TextureHandle, UvRect};
use tungsten_core::components::{SpriteFlip, SpriteLayer, SpriteLayers};
use tungsten_core::{
    Above, AnimationRegistry, AnimationState, AssetRegistry, ComponentRegistry, Floor,
    PhysicsLayers, Sprite, Stage, Time, sprite_point,
};

use crate::{AnimationPlugin, DepthSort, DepthSortPlugin, HierarchyPlugin, spawn_child};

/// A World with a clock, the 16 × 16 sprites `lamp_0`, `lamp_1` and
/// `lamp_2`, each anchored at its feet (8, 16), the first two with an
/// `orb` point, (4, 2) and (12, 6), the third with none; the looping clip
/// `swing` over the three, 100 ms a frame; the depth sort's, animation,
/// hierarchy and follower plugins.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    let mut assets = AssetRegistry::new();
    let mut frames = Vec::new();
    for (n, orb) in [Some([4.0, 2.0]), Some([12.0, 6.0]), None]
        .into_iter()
        .enumerate()
    {
        let id = format!("lamp_{n}");
        let sprite = assets.register_sprite(
            id.clone(),
            FilterMode::Nearest,
            16,
            16,
            PathBuf::from(format!("{id}.png")),
            TextureHandle(0),
            UvRect::FULL,
            None,
            None,
            None,
        );
        assets.set_sprite_frame(&id, None, Some([8.0, 16.0]));
        if let Some(orb) = orb {
            assets.set_sprite_points(&id, [("orb".to_owned(), orb)].into());
        }
        frames.push(AnimationFrame {
            sprite,
            duration_ms: 100,
            sound: None,
        });
    }
    world.insert_resource(assets);
    let mut clips = AnimationRegistry::new();
    clips.insert(
        "swing".to_owned(),
        AnimationData {
            looping: true,
            frames,
        },
    );
    world.insert_resource(clips);
    let mut schedule = Schedule::new();
    DepthSortPlugin.build(&mut schedule, &mut world);
    AnimationPlugin.build(&mut schedule, &mut world);
    HierarchyPlugin.build(&mut schedule, &mut world);
    AtPointPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

/// One frame of `seconds`: the clock, then `post_update`.
fn frame(world: &mut World, schedule: &mut Schedule, seconds: f32) {
    world.resource_mut::<Time>().advance_frame(seconds);
    schedule.run_stage(Stage::PostUpdate, world, |_, _| {});
}

/// A holder at (100, 50) playing `swing`, and its child following `orb`
/// at `offset`, a light on it.
fn holder_and_child(world: &mut World, offset: Vec2) -> (Entity, Entity) {
    let first = world
        .resource::<AssetRegistry>()
        .sprite_id("lamp_0")
        .unwrap();
    let holder = world.spawn_with((
        Transform::from_position(Vec2::new(100.0, 50.0)),
        Sprite::new(first),
        AnimationState::new("swing"),
    ));
    let child = spawn_child(
        world,
        holder,
        Vec2::ZERO,
        (
            Transform::default(),
            AtPoint::new("orb").with_offset(offset),
            tungsten_core::Light::point(Vec3::ONE, 40.0),
        ),
    );
    (holder, child)
}

fn at(world: &World, child: Entity) -> (Vec2, Vec2) {
    (
        world.get::<Transform>(child).unwrap().position,
        world.get::<LocalOffset>(child).unwrap().0,
    )
}

#[test]
fn a_child_follows_each_frames_point_mirrored_and_holds_the_last_without_one() {
    let (mut world, mut schedule) = rig();
    let (holder, child) = holder_and_child(&mut world, Vec2::new(2.0, 0.0));
    // Frame 0: the orb (4, 2) and the offset, less the feet (8, 16), from
    // (100, 50).
    frame(&mut world, &mut schedule, 0.01);
    assert_eq!(
        at(&world, child),
        (Vec2::new(98.0, 36.0), Vec2::new(-2.0, -14.0))
    );
    // Frame 1, shown after 100 ms: the orb at (12, 6).
    frame(&mut world, &mut schedule, 0.1);
    assert_eq!(at(&world, child).0, Vec2::new(106.0, 40.0));
    // The holder drawn flipped: the orb and its offset mirrored on the
    // frame, (2, 6), from the mirrored feet (8, 16).
    world.insert(holder, SpriteFlip(true));
    frame(&mut world, &mut schedule, 0.0);
    assert_eq!(at(&world, child).0, Vec2::new(94.0, 40.0));
    // Frame 2 has no orb: the child holds the last one, and moves with
    // its holder.
    frame(&mut world, &mut schedule, 0.1);
    assert_eq!(
        sprite_point(&world, holder, "orb"),
        None,
        "the third frame shows"
    );
    assert_eq!(at(&world, child).0, Vec2::new(94.0, 40.0));
    world.get_mut::<Transform>(holder).unwrap().position = Vec2::new(110.0, 50.0);
    frame(&mut world, &mut schedule, 0.0);
    assert_eq!(
        at(&world, child),
        (Vec2::new(104.0, 40.0), Vec2::new(-6.0, -10.0))
    );
    // Turned back on that frame, the last orb turns with it.
    world.insert(holder, SpriteFlip(false));
    frame(&mut world, &mut schedule, 0.0);
    assert_eq!(at(&world, child).0, Vec2::new(116.0, 40.0));
    // Back on frame 0: (6, 2) less the feet.
    frame(&mut world, &mut schedule, 0.1);
    assert_eq!(at(&world, child).0, Vec2::new(108.0, 36.0));
}

#[test]
fn the_offset_scales_and_turns_with_the_holder() {
    let (mut world, mut schedule) = rig();
    let (holder, child) = holder_and_child(&mut world, Vec2::new(2.0, 0.0));
    let transform = world.get_mut::<Transform>(holder).unwrap();
    transform.scale = Vec2::splat(2.0);
    transform.rotation = std::f32::consts::FRAC_PI_2;
    frame(&mut world, &mut schedule, 0.01);
    // The orb and its offset, (6, 2), less the feet (8, 16), doubled, (−4,
    // −28), turned a quarter about the feet: (28, −4) from (100, 50).
    let place = at(&world, child).0;
    assert!(
        (place - Vec2::new(128.0, 46.0)).abs().max_element() < 1e-3,
        "{place}"
    );
}

#[test]
fn what_hangs_below_a_follower_follows_it_in_the_same_frame() {
    let (mut world, mut schedule) = rig();
    let (_, outer) = holder_and_child(&mut world, Vec2::ZERO);
    // The follower draws `lamp_1`, whose orb is at (12, 6): one more
    // follower on it, and a child 4 px above it.
    let lamp = world
        .resource::<AssetRegistry>()
        .sprite_id("lamp_1")
        .unwrap();
    world.insert(outer, Sprite::new(lamp));
    let inner = spawn_child(
        &mut world,
        outer,
        Vec2::ZERO,
        (Transform::default(), AtPoint::new("orb")),
    );
    let spark = spawn_child(
        &mut world,
        outer,
        Vec2::new(0.0, -4.0),
        (Transform::default(),),
    );
    let position = |world: &World, entity| world.get::<Transform>(entity).unwrap().position;
    frame(&mut world, &mut schedule, 0.01);
    assert_eq!(position(&world, outer), Vec2::new(96.0, 36.0));
    assert_eq!(position(&world, inner), Vec2::new(100.0, 26.0));
    assert_eq!(position(&world, spark), Vec2::new(96.0, 32.0));
    // The holder's frame 1 moves its orb 8 px right and 4 down: both move
    // with the follower in the frame that moves it.
    frame(&mut world, &mut schedule, 0.1);
    assert_eq!(position(&world, outer), Vec2::new(104.0, 40.0));
    assert_eq!(position(&world, inner), Vec2::new(108.0, 30.0));
    assert_eq!(position(&world, spark), Vec2::new(104.0, 36.0));
}

#[test]
fn under_a_floors_table_the_child_takes_its_holders_floor() {
    let (mut world, mut schedule) = rig();
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    world.insert_resource(Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap());
    let (holder, child) = holder_and_child(&mut world, Vec2::ZERO);
    world.insert(holder, Floor(1));
    frame(&mut world, &mut schedule, 0.01);
    assert_eq!(world.get::<Floor>(child), Some(&Floor(1)));
    // Its point stays the holder's unlifted one: the extract lifts both.
    assert_eq!(at(&world, child).0, Vec2::new(96.0, 36.0));
    world.insert(holder, Floor(0));
    frame(&mut world, &mut schedule, 0.0);
    assert_eq!(world.get::<Floor>(child), Some(&Floor(0)));
}

#[test]
fn the_follower_runs_in_post_update_and_a_root_follows_nothing() {
    let (mut world, mut schedule) = rig();
    assert_eq!(schedule.stage_of(POINT_FOLLOW), Some(Stage::PostUpdate));
    frame(&mut world, &mut schedule, 0.01);
    // On a root, with no parent, it stays where it is.
    let root = world.spawn_with((
        Transform::from_position(Vec2::new(5.0, 5.0)),
        AtPoint::new("orb"),
    ));
    frame(&mut world, &mut schedule, 0.01);
    assert_eq!(
        world.get::<Transform>(root).unwrap().position,
        Vec2::splat(5.0)
    );
}

#[test]
fn the_scene_form_names_a_point_and_its_offset() {
    let (world, _) = rig();
    let registry = world.resource::<ComponentRegistry>();
    let check = |value: serde_json::Value| {
        registry
            .check_in(AT_POINT, &value, &world)
            .map_err(|e| e.to_string())
    };
    assert_eq!(check(json!({ "point": "orb", "offset": [2, -1] })), Ok(()));
    for (value, wanted) in [
        (json!({ "point": "" }), "not empty"),
        (
            json!({ "point": "orb", "offset": [16385, 0] }),
            "within ±16384",
        ),
        (json!({ "offset": [0, 0] }), "missing field `point`"),
        (json!({ "point": "orb", "at": 1 }), "unknown field `at`"),
    ] {
        let error = check(value.clone()).unwrap_err();
        assert!(error.contains(wanted), "{value}: {error}");
    }
    assert_eq!(
        AtPoint::new("orb")
            .with_offset(Vec2::new(2.0, -1.0))
            .inspect_rows(),
        [("at_point", "orb + (2.00, -1.00)".to_owned())]
    );
}

#[test]
fn a_follower_finds_its_point_on_a_layer() {
    let (mut world, mut schedule) = rig();
    let assets = world.resource_mut::<AssetRegistry>();
    let lamp = assets.sprite_id("lamp_0").unwrap();
    let gun = assets.register_sprite(
        "gun".to_owned(),
        FilterMode::Nearest,
        10,
        6,
        PathBuf::from("gun.png"),
        TextureHandle(0),
        UvRect::FULL,
        None,
        None,
        None,
    );
    assets.set_sprite_points("gun", [("muzzle".to_owned(), [9.0, 2.0])].into());
    let holder = world.spawn_with((
        Transform::from_position(Vec2::new(100.0, 50.0)),
        Sprite::new(lamp),
        SpriteFlip(false),
        SpriteLayers::default(),
    ));
    let muzzle = (Transform::default(), AtPoint::new("muzzle"));
    let child = spawn_child(&mut world, holder, Vec2::new(3.0, 4.0), muzzle);
    let mut follow = |world: &mut World, layers: &[[i32; 2]]| {
        let layers = layers.iter().map(|&at| SpriteLayer {
            at,
            ..SpriteLayer::new(gun)
        });
        world.insert(holder, SpriteLayers(layers.collect()));
        frame(world, &mut schedule, 0.0);
        at(world, child).0
    };
    // No picture has the point yet: the child stays where it was put.
    assert_eq!(follow(&mut world, &[]), Vec2::new(103.0, 54.0));
    // On the gun, 13 px along the frame and 5 down, its anchor at (8, 16);
    // then where the hand takes it, and turned over with its holder.
    assert_eq!(follow(&mut world, &[[4, 3]]), Vec2::new(105.0, 39.0));
    assert_eq!(follow(&mut world, &[[-2, 1]]), Vec2::new(99.0, 37.0));
    world.insert(holder, SpriteFlip(true));
    assert_eq!(follow(&mut world, &[[-2, 1]]), Vec2::new(101.0, 37.0));
}

/// The rig, with `porter_0` to `_3`, 16 × 32 and anchored at the feet
/// (8, 30): the first has the point `hand`, (12, 10), the second
/// `hand_behind` alone, (4, 10), the third neither and the fourth both.
fn porters() -> (World, Schedule) {
    let (mut world, schedule) = rig();
    let assets = world.resource_mut::<AssetRegistry>();
    let (hand, behind) = (("hand", [12.0, 10.0]), ("hand_behind", [4.0, 10.0]));
    let hands: [&[(&str, [f32; 2])]; 4] = [&[hand], &[behind], &[], &[hand, behind]];
    for (n, hands) in hands.into_iter().enumerate() {
        let id = format!("porter_{n}");
        assets.register_sprite(
            id.clone(),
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
        assets.set_sprite_frame(&id, None, Some([8.0, 30.0]));
        let points = hands.iter().map(|&(name, at)| (name.to_owned(), at));
        assets.set_sprite_points(&id, points.collect());
    }
    (world, schedule)
}

/// A porter at (40, 90) with a lamp at his hand, sorted from `base`, and a
/// flame at the lamp's orb. A query meets their kinds as `order` has them,
/// 0 the porter's, 1 the lamp's and 2 the flame's: one of each is spawned
/// so first, and gone again.
fn hang(world: &mut World, order: [usize; 3], base: i32) -> [Entity; 3] {
    let assets = world.resource::<AssetRegistry>();
    let [porter, lamp] = ["porter_0", "lamp_0"].map(|id| assets.sprite_id(id).unwrap());
    let place = Transform::from_position(Vec2::new(40.0, 90.0));
    let sort = DepthSort::new();
    let spawn = |world: &mut World, which: usize, holder: Entity| match which {
        0 => world.spawn_with((place, Sprite::new(porter), sort)),
        1 => {
            // What it would sort from by itself: far below his feet.
            let sort = sort.with_base(base).with_offset(500.0);
            let light = tungsten_core::Light::point(Vec3::ONE, 40.0);
            let lamp = (Sprite::new(lamp), AtPoint::new("hand"), sort, light);
            spawn_child(world, holder, Vec2::ZERO, lamp)
        }
        _ => {
            let flame = (Sprite::new(lamp), AtPoint::new("orb"), sort);
            spawn_child(world, holder, Vec2::ZERO, flame)
        }
    };
    let post = world.spawn_with((Transform::default(),));
    for which in order {
        let first = spawn(world, which, post);
        world.despawn(first);
    }
    world.despawn(post);
    let porter = spawn(world, 0, post);
    let lamp = spawn(world, 1, porter);
    let flame = spawn(world, 2, lamp);
    [porter, lamp, flame]
}

/// Shows `porter` as `porter_<n>` and runs a frame.
fn turn(world: &mut World, schedule: &mut Schedule, porter: Entity, n: usize) {
    let assets = world.resource::<AssetRegistry>();
    let shown = assets.sprite_id(&format!("porter_{n}")).unwrap();
    world.get_mut::<Sprite>(porter).unwrap().asset_id = shown;
    frame(world, schedule, 0.0);
}

fn z(world: &World, entity: Entity) -> i32 {
    world.get::<Sprite>(entity).unwrap().z_order
}

/// Each base with the steps it stands from its holder.
const STEPS: [(i32, i32); 5] = [(0, 1), (3, 4), (-3, 1), (i32::MAX, i32::MAX), (i32::MIN, 1)];

#[test]
fn a_follower_sorts_one_step_before_its_holder() {
    for order in [[0, 1, 2], [1, 0, 2]] {
        for (base, steps) in STEPS {
            let (mut world, mut schedule) = porters();
            let [porter, lamp, _] = hang(&mut world, order, base);
            // The frame without the hand keeps it there, and its side; one
            // with both has it in the hand.
            for n in [0, 2, 3] {
                turn(&mut world, &mut schedule, porter, n);
                assert_eq!(at(&world, lamp).0, Vec2::new(44.0, 70.0));
                assert_eq!(z(&world, porter), 90);
                let want = 90_i32.saturating_add(steps);
                assert_eq!(z(&world, lamp), want, "{order:?}, base {base}, frame {n}");
            }
            // Its holder draws nothing: it sorts from where it is.
            world.remove_component::<Sprite>(porter);
            frame(&mut world, &mut schedule, 0.0);
            let want = 570_i32.saturating_add(base);
            assert_eq!(z(&world, lamp), want, "{order:?}, base {base}, alone");
        }
    }
}

#[test]
fn a_point_named_behind_puts_its_follower_behind() {
    for order in [[0, 1, 2], [1, 0, 2]] {
        for (base, steps) in STEPS {
            let (mut world, mut schedule) = porters();
            let [porter, lamp, _] = hang(&mut world, order, base);
            for n in [1, 2] {
                turn(&mut world, &mut schedule, porter, n);
                assert_eq!(at(&world, lamp).0, Vec2::new(36.0, 70.0));
                let want = 90 - steps;
                assert_eq!(z(&world, lamp), want, "{order:?}, base {base}, frame {n}");
            }
            // He turns about, and it is before him again.
            turn(&mut world, &mut schedule, porter, 0);
            assert_eq!(at(&world, lamp).0, Vec2::new(44.0, 70.0));
            let want = 90_i32.saturating_add(steps);
            assert_eq!(z(&world, lamp), want, "{order:?}, base {base}, about");
        }
    }
}

#[test]
fn a_holders_own_frame_says_where_his_hand_is_before_what_he_wears() {
    let (mut world, mut schedule) = porters();
    let assets = world.resource_mut::<AssetRegistry>();
    // Each names a hand of its own on every frame, the mitten behind him.
    let [glove, mitten] =
        [("glove", "hand", 10.0), ("mitten", "hand_behind", 6.0)].map(|(id, point, x)| {
            let sprite = assets.register_sprite(
                id.to_owned(),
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
            assets.set_sprite_points(id, [(point.to_owned(), [x, 10.0])].into());
            SpriteLayer::new(sprite)
        });
    let [porter, lamp, _] = hang(&mut world, [0, 1, 2], 0);
    for (worn, n, want) in [
        // His own hand, before him or behind, whatever a glove has.
        (vec![mitten, glove], 0, (44.0, 91)),
        (vec![glove, mitten], 1, (36.0, 89)),
        // None of his own: the glove's, else the mitten's.
        (vec![mitten, glove], 2, (42.0, 91)),
        (vec![mitten], 2, (38.0, 89)),
    ] {
        world.insert(porter, SpriteLayers(worn));
        turn(&mut world, &mut schedule, porter, n);
        let hung = (at(&world, lamp).0.x, z(&world, lamp));
        assert_eq!(hung, want, "porter_{n}");
    }
}

#[test]
fn a_followers_own_follower_asks_its_holder_first() {
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let (mut world, mut schedule) = porters();
        let hung = hang(&mut world, order, 1);
        for (n, want) in [(0, [90, 92, 93]), (1, [90, 88, 89])] {
            turn(&mut world, &mut schedule, hung[0], n);
            let sorted = hung.map(|entity| z(&world, entity));
            assert_eq!(sorted, want, "{order:?}, frame {n}");
        }
    }
}
