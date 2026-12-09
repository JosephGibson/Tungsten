use std::path::PathBuf;

use super::*;
use tungsten_core::assets::{FilterMode, TextureHandle, UvRect};
use tungsten_core::{CommandBuffer, Stage, Time};

use crate::{HealthPlugin, damage, heal};

const DT: f32 = 1.0 / 60.0;

/// A World with a clock, a command buffer, health and the bars, and the
/// sprites `brute` (32 × 32) and, with `white`, `engine_white`.
fn rig(white: bool) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut assets = AssetRegistry::new();
    let mut sprite = |id: &str, size: u32| {
        assets.register_sprite(
            id.to_string(),
            FilterMode::Nearest,
            size,
            size,
            PathBuf::from(format!("{id}.png")),
            TextureHandle(0),
            UvRect::FULL,
            None,
            None,
            None,
        )
    };
    sprite("brute", 32);
    if white {
        sprite("engine_white", 1);
    }
    world.insert_resource(assets);
    let mut schedule = Schedule::new();
    HealthPlugin.build(&mut schedule, &mut world);
    HealthBarPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

fn frame(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    schedule.run_stage(Stage::PostUpdate, world, |_, _| {});
    world.flush_events();
}

/// A 32 px brute at `at`, depth 5, of 10 health, with `bar`.
fn brute(world: &mut World, at: Vec2, bar: HealthBar) -> Entity {
    let sprite = world
        .resource::<AssetRegistry>()
        .sprite_id("brute")
        .unwrap();
    let mut sprite = Sprite::new(sprite);
    sprite.z_order = 5;
    world.spawn_with((
        Transform::from_position(at),
        sprite,
        Visibility::default(),
        crate::Health::new(10.0),
        bar,
    ))
}

/// The bars' parts, back before fill by depth: each one's transform,
/// colour, depth and whether it shows.
fn parts(world: &World) -> Vec<(Transform, [u8; 4], i32, bool)> {
    let white = world.resource::<AssetRegistry>().sprite_id("engine_white");
    let mut found: Vec<_> = world
        .query::<(&Transform, &Sprite, &Visibility)>()
        .filter(|(_, sprite, _)| Some(sprite.asset_id) == white)
        .map(|(transform, sprite, visibility)| {
            (*transform, sprite.color, sprite.z_order, visibility.visible)
        })
        .collect();
    found.sort_by_key(|part| part.2);
    found
}

#[test]
fn a_bar_falls_with_the_health_and_hides_at_death() {
    let (mut world, mut schedule) = rig(true);
    let brute = brute(&mut world, Vec2::new(100.0, 100.0), HealthBar::new());
    frame(&mut world, &mut schedule);
    let shown = parts(&world);
    assert_eq!(shown.len(), 2);
    let (back, back_color, back_z, back_on) = shown[0];
    let (fill, fill_color, fill_z, fill_on) = shown[1];
    // Centre (116, 116), its top at 100: the back 6 px over it, 6 tall.
    assert_eq!(
        (back.position, back.scale),
        (Vec2::new(84.0, 88.0), Vec2::new(64.0, 6.0))
    );
    assert_eq!(
        (fill.position, fill.scale),
        (Vec2::new(85.0, 89.0), Vec2::new(62.0, 4.0))
    );
    assert_eq!((back_z, fill_z), (6, 7), "over the holder's depth");
    assert!(back_on && fill_on, "shown at full health");
    assert_eq!(back_color, linear_bytes([0.05, 0.04, 0.05, 0.86]));
    assert_eq!(fill_color, linear_bytes([0.77, 0.19, 0.16, 1.0]));
    damage(&mut world, brute, 5.0);
    frame(&mut world, &mut schedule);
    assert_eq!(parts(&world)[1].0.scale, Vec2::new(31.0, 4.0), "half");
    damage(&mut world, brute, 5.0);
    frame(&mut world, &mut schedule);
    assert!(
        parts(&world).iter().all(|part| !part.3),
        "hidden while dead"
    );
    world.despawn(brute);
    frame(&mut world, &mut schedule);
    assert!(parts(&world).is_empty(), "gone with its holder");
}

#[test]
fn a_bar_waits_for_a_hurt_without_full() {
    let (mut world, mut schedule) = rig(true);
    let brute = brute(
        &mut world,
        Vec2::ZERO,
        HealthBar::new()
            .with_size(Vec2::new(40.0, 4.0))
            .with_rise(2.0)
            .with_inset(0.0)
            .hidden_at_full(),
    );
    let showing = |world: &World| parts(world).iter().all(|part| part.3);
    frame(&mut world, &mut schedule);
    assert!(!showing(&world), "hidden at full health");
    damage(&mut world, brute, 2.5);
    frame(&mut world, &mut schedule);
    assert!(showing(&world), "shown once hurt");
    let fill = parts(&world)[1].0;
    // Centre (16, 16), its top at 0: the back 2 px over it, 4 tall.
    assert_eq!(
        (fill.position, fill.scale),
        (Vec2::new(-4.0, -6.0), Vec2::new(30.0, 4.0))
    );
    heal(&mut world, brute, 2.5);
    frame(&mut world, &mut schedule);
    assert!(!showing(&world), "hidden again when whole");
    // The scene form and its checks.
    let def: HealthBarDef =
        serde_json::from_value(serde_json::json!({ "full": false, "size": [40, 4] })).unwrap();
    let bar = HealthBar::from(def);
    assert_eq!((bar.size(), bar.full()), (Vec2::new(40.0, 4.0), false));
    for refused in [
        serde_json::json!({ "size": [0, 4] }),
        serde_json::json!({ "rise": -1 }),
        serde_json::json!({ "fill": [1, 1, 1] }),
        serde_json::json!({ "height": 4 }),
    ] {
        assert!(
            serde_json::from_value::<HealthBarDef>(refused.clone()).is_err(),
            "{refused}"
        );
    }
}

#[test]
fn a_bar_warns_once_without_engine_white() {
    let (mut world, mut schedule) = rig(false);
    brute(&mut world, Vec2::ZERO, HealthBar::new());
    brute(&mut world, Vec2::new(100.0, 0.0), HealthBar::new());
    let mut bars = Bars::default();
    bars.early(&mut world);
    assert!(bars.warned, "warned at the first holder");
    assert!(bars.parts.is_empty(), "and nothing spawned");
    bars.early(&mut world);
    assert!(bars.parts.is_empty());
    // The passes draw none either.
    frame(&mut world, &mut schedule);
    frame(&mut world, &mut schedule);
    assert_eq!(world.query::<&Sprite>().count(), 2, "the brutes alone");
}

#[test]
fn a_health_bar_takes_a_mirrored_offset() {
    let (mut world, mut schedule) = rig(true);
    let brute = brute(
        &mut world,
        Vec2::new(100.0, 100.0),
        HealthBar::new().with_offset(Vec2::new(10.0, -4.0)),
    );
    let back = |world: &World| parts(world)[0].0.position;
    // Centre (116, 116) plus (10, -4): its top at 96, the back 6 px over it.
    frame(&mut world, &mut schedule);
    assert_eq!(back(&world), Vec2::new(94.0, 84.0));
    let fill = parts(&world)[1].0;
    assert_eq!(
        (fill.position, fill.scale),
        (Vec2::new(95.0, 85.0), Vec2::new(62.0, 4.0))
    );
    // Its x mirrored by the drawn flip.
    world.insert(brute, tungsten_core::components::SpriteFlip(true));
    frame(&mut world, &mut schedule);
    assert_eq!(back(&world), Vec2::new(74.0, 84.0));
    // Drawn unflipped, by the side of a facing that neither turns nor
    // flips it, its last side kept while it points straight down.
    world.insert(brute, tungsten_core::components::SpriteFlip(false));
    world.insert(brute, crate::Facing::new());
    for (direction, x) in [
        (Vec2::NEG_X, 74.0),
        (Vec2::Y, 74.0),
        (Vec2::X, 94.0),
        (Vec2::NEG_Y, 94.0),
    ] {
        world
            .get_mut::<crate::Facing>(brute)
            .unwrap()
            .face(direction);
        frame(&mut world, &mut schedule);
        assert_eq!(back(&world), Vec2::new(x, 84.0), "{direction}");
    }
    // The scene form.
    let def: HealthBarDef =
        serde_json::from_value(serde_json::json!({ "offset": [10, 0] })).unwrap();
    assert_eq!(
        HealthBar::from(def),
        HealthBar::new().with_offset(Vec2::new(10.0, 0.0))
    );
    assert!(serde_json::from_value::<HealthBarDef>(serde_json::json!({ "offset": [10] })).is_err());
}

/// The back's point and the fill's, by depth.
fn bar_points(world: &World) -> (Vec2, Vec2) {
    let shown = parts(world);
    (shown[0].0.position, shown[1].0.position)
}

#[test]
fn an_orthogonal_holders_draw_height_raises_its_health_bar() {
    let (mut world, mut schedule) = rig(true);
    let brute = brute(&mut world, Vec2::new(100.0, 100.0), HealthBar::new());
    frame(&mut world, &mut schedule);
    assert_eq!(
        bar_points(&world),
        (Vec2::new(84.0, 88.0), Vec2::new(85.0, 89.0)),
        "no height: as before"
    );
    // Drawn 20 px up the screen, its bar rides 20 px higher.
    world.insert(brute, tungsten_core::DrawHeight(20.0));
    frame(&mut world, &mut schedule);
    assert_eq!(
        bar_points(&world),
        (Vec2::new(84.0, 68.0), Vec2::new(85.0, 69.0))
    );
}

#[test]
fn isometric_health_bar_draws_above_its_holder() {
    use tungsten_core::Orientation;
    let iso = Orientation::Isometric;
    let (mut world, mut schedule) = rig(true);
    world.insert_resource(iso);
    let brute = brute(&mut world, Vec2::new(100.0, 100.0), HealthBar::new());
    frame(&mut world, &mut schedule);
    // Ground (100, 100) draws at (0, 100): the drawn centre (16, 116), its
    // top at 100, the back's top-left 6 px over it at (−16, 88), its fill
    // 1 px inside. Each part's point is the ground point drawn there.
    let (back, fill) = bar_points(&world);
    let near = |a: Vec2, b: Vec2| (a - b).length() < 1e-4;
    assert!(near(back, Vec2::new(80.0, 96.0)), "{back}");
    assert!(near(iso.to_view(back), Vec2::new(-16.0, 88.0)), "{back}");
    assert!(near(iso.to_view(fill), Vec2::new(-15.0, 89.0)), "{fill}");
    assert_eq!(parts(&world)[0].0.scale, Vec2::new(64.0, 6.0));
    // Lifted 20 px up the screen, the bar draws 20 px higher with it.
    world.insert(brute, tungsten_core::DrawHeight(20.0));
    frame(&mut world, &mut schedule);
    let (back, _) = bar_points(&world);
    assert!(near(iso.to_view(back), Vec2::new(-16.0, 68.0)), "{back}");
    // The plain view, without the height, as before.
    world.remove_component::<tungsten_core::DrawHeight>(brute);
    world.insert_resource(Orientation::Orthogonal);
    frame(&mut world, &mut schedule);
    assert_eq!(
        bar_points(&world),
        (Vec2::new(84.0, 88.0), Vec2::new(85.0, 89.0))
    );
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
fn upstairs_a_health_bar_is_on_its_holders_floor() {
    use tungsten_core::{Floor, set_floor};
    let (mut world, mut schedule) = rig(true);
    upstairs_table(&mut world);
    let brute = brute(&mut world, Vec2::new(100.0, 100.0), HealthBar::new());
    set_floor(&mut world, brute, 1);
    frame(&mut world, &mut schedule);
    // Each part's floor: the white sprites'.
    let floors = |world: &World| -> Vec<Option<i8>> {
        let white = world.resource::<AssetRegistry>().sprite_id("engine_white");
        world
            .query::<(&Sprite, Option<&Floor>)>()
            .filter(|(sprite, _)| Some(sprite.asset_id) == white)
            .map(|(_, floor)| floor.map(|floor| floor.0))
            .collect()
    };
    assert_eq!(floors(&world), [Some(1), Some(1)]);
    // At the points they take on floor 0: the extract lifts them with
    // their holder.
    let shown = parts(&world);
    assert_eq!(
        (shown[0].0.position, shown[1].0.position),
        (Vec2::new(84.0, 88.0), Vec2::new(85.0, 89.0))
    );
    set_floor(&mut world, brute, 0);
    frame(&mut world, &mut schedule);
    assert_eq!(floors(&world), [Some(0), Some(0)], "down with it");
}
