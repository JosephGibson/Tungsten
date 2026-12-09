use super::*;
use crate::ai::detail::{AiBudget, AiQueue, AiWork};
use crate::foundation::tags::{Tags, TagsPlugin};
use crate::motion::top_down::{TopDownMover, TopDownMoverPlugin};
use serde_json::json;
use tungsten_core::physics::{PhysicsPlugin, Position};
use tungsten_core::{CommandBuffer, Stage, TilemapData, TilemapInstance, TilemapRegistry, Time};

const DT: f32 = 1.0 / 60.0;

/// The kit's influence over 16 px cells, with the tags the tests declare.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    TagsPlugin::new()
        .with_tags(["enemy", "friend"])
        .build(&mut schedule, &mut world);
    TopDownMoverPlugin.build(&mut schedule, &mut world);
    InfluencePlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

/// One fixed step, its commands flushed.
fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

/// Steps until `refreshed` refreshes have run in all, at most a second.
fn until_refreshed(world: &mut World, schedule: &mut Schedule, refreshed: u64) {
    for _ in 0..60 {
        if world.resource::<CrowdCounts>().refreshed() >= refreshed {
            return;
        }
        step(world, schedule);
    }
    panic!("no refresh {refreshed} within a second");
}

/// The `influence` entry `id`.
fn layer(world: &mut World, id: &str, value: serde_json::Value) {
    let entry: InfluenceEntry = serde_json::from_value(value).unwrap();
    world.resource_mut::<DataRegistry>().insert(id, entry);
}

/// The map `id` of `cols` × `rows` 16 px cells, placed at `origin`.
fn floor(world: &mut World, id: &str, origin: Vec2, cols: u32, rows: u32) -> Entity {
    world
        .resource_mut::<TilemapRegistry>()
        .insert(id.into(), TilemapData::new(16, 16, cols, rows));
    let placed = world.spawn();
    world.insert(placed, TilemapInstance::new(id, origin));
    placed
}

/// A bodiless mover at `at` tagged `tag`: an index member.
fn source(world: &mut World, at: Vec2, tag: &str) -> Entity {
    world.spawn_with((Position(at), TopDownMover::new(60.0), Tags::new([tag])))
}

fn read(world: &World, x: f32, y: f32) -> f32 {
    influence_at(world, "threat", Vec2::new(x, y))
}

fn now(world: &World) -> f64 {
    world.resource::<Time>().elapsed()
}

#[test]
fn an_entry_takes_its_defaults_and_refuses_past_its_bounds() {
    let entry: InfluenceEntry =
        serde_json::from_value(json!({ "from": { "any": ["enemy"] } })).unwrap();
    assert_eq!(
        (
            entry.radius,
            entry.strength,
            entry.most,
            entry.half_life,
            entry.every
        ),
        (96.0, 1.0, 1.0, 2.0, 0.25)
    );
    for (field, value) in [
        ("radius", 0.0),
        ("strength", -1.0),
        ("most", 0.0),
        ("half_life", 0.0),
        ("every", 0.0),
    ] {
        let mut value_json = json!({ "from": { "any": ["enemy"] } });
        value_json[field] = json!(value);
        assert!(
            serde_json::from_value::<InfluenceEntry>(value_json).is_err(),
            "{field} {value}"
        );
    }
    assert!(serde_json::from_value::<InfluenceEntry>(json!({ "from": {}, "reach": 1 })).is_err());
    assert!(serde_json::from_value::<InfluenceEntry>(json!({})).is_err());
    // The load check: its filter's tags declared.
    let (world, _) = rig();
    let undeclared: InfluenceEntry =
        serde_json::from_value(json!({ "from": { "any": ["zzz"] } })).unwrap();
    assert_eq!(check_layer(&undeclared, &world).unwrap_err().id, "zzz");
    assert!(check_layer(&entry, &world).is_ok());
}

#[test]
fn a_source_falls_off_with_distance_to_nothing_at_its_radius() {
    let (mut world, mut schedule) = rig();
    floor(&mut world, "floor", Vec2::ZERO, 8, 8);
    layer(
        &mut world,
        "threat",
        json!({ "from": { "any": ["enemy"] }, "radius": 32 }),
    );
    source(&mut world, Vec2::new(40.0, 40.0), "enemy");
    // A source the filter refuses adds nothing.
    source(&mut world, Vec2::new(104.0, 104.0), "friend");
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<CrowdCounts>().refreshed(), 1);
    // Its own cell, anywhere in it, then a cell 16 px off and one a
    // diagonal off.
    assert_eq!(read(&world, 40.0, 40.0), 1.0);
    assert_eq!(read(&world, 33.0, 47.0), 1.0);
    assert!((read(&world, 56.0, 40.0) - 0.5).abs() < 1e-6);
    let diagonal = 1.0 - 512.0_f32.sqrt() / 32.0;
    assert!((read(&world, 56.0, 56.0) - diagonal).abs() < 1e-6);
    // At its radius and past it, off the map and under the friend: none.
    assert_eq!(read(&world, 72.0, 40.0), 0.0);
    assert_eq!(read(&world, -8.0, 40.0), 0.0);
    assert_eq!(read(&world, 104.0, 104.0), 0.0);
    assert_eq!(influence_at(&world, "nowhere", Vec2::new(40.0, 40.0)), 0.0);
}

#[test]
fn a_cells_sum_stops_at_most_and_its_level_is_the_value_over_most() {
    let (mut world, mut schedule) = rig();
    floor(&mut world, "floor", Vec2::ZERO, 8, 8);
    layer(
        &mut world,
        "threat",
        json!({ "from": { "any": ["enemy"] }, "radius": 32, "most": 1.2 }),
    );
    source(&mut world, Vec2::new(40.0, 40.0), "enemy");
    source(&mut world, Vec2::new(56.0, 40.0), "enemy");
    step(&mut world, &mut schedule);
    // 1 + 0.5 under each source stops at 1.2; 0.5 + 0 west of them.
    assert!((read(&world, 40.0, 40.0) - 1.2).abs() < 1e-6);
    assert!((read(&world, 56.0, 40.0) - 1.2).abs() < 1e-6);
    assert!((read(&world, 24.0, 40.0) - 0.5).abs() < 1e-6);
    let level = level_at(&world, "threat", Vec2::new(24.0, 40.0));
    assert!((level - 0.5 / 1.2).abs() < 1e-6);
    assert_eq!(level_at(&world, "threat", Vec2::new(40.0, 40.0)), 1.0);
}

#[test]
fn a_cell_keeps_the_larger_of_its_sum_and_its_old_value_decayed() {
    let (mut world, mut schedule) = rig();
    floor(&mut world, "floor", Vec2::ZERO, 8, 8);
    layer(
        &mut world,
        "threat",
        json!({ "from": { "any": ["enemy"] }, "radius": 32 }),
    );
    let enemy = source(&mut world, Vec2::new(40.0, 40.0), "enemy");
    step(&mut world, &mut schedule);
    let first = now(&world);
    world.get_mut::<Position>(enemy).unwrap().0 = Vec2::new(56.0, 40.0);
    until_refreshed(&mut world, &mut schedule, 2);
    let age = now(&world) - first;
    assert!(age > 0.2, "{age}");
    // Its old cell: 1 decayed beats the new 0.5; its new cell: the new 1
    // beats 0.5 decayed.
    let kept = decayed(1.0, age, 2.0);
    assert!(kept > 0.5);
    assert!((read(&world, 40.0, 40.0) - kept).abs() < 1e-6);
    assert_eq!(read(&world, 56.0, 40.0), 1.0);
}

#[test]
fn a_read_halves_each_half_life_since_its_write() {
    let (mut world, mut schedule) = rig();
    floor(&mut world, "floor", Vec2::ZERO, 8, 8);
    layer(
        &mut world,
        "threat",
        json!({ "from": { "any": ["enemy"] }, "radius": 32, "half_life": 0.5 }),
    );
    let enemy = source(&mut world, Vec2::new(40.0, 40.0), "enemy");
    step(&mut world, &mut schedule);
    let written = now(&world);
    // Off every map: its refreshes touch nothing, and the cell decays.
    world.get_mut::<Position>(enemy).unwrap().0 = Vec2::new(1000.0, 1000.0);
    for _ in 0..30 {
        step(&mut world, &mut schedule);
    }
    let age = now(&world) - written;
    let value = read(&world, 40.0, 40.0);
    assert!(
        (value - 0.5_f32.powf(age as f32 / 0.5)).abs() < 1e-5,
        "{value}"
    );
    assert!((value - 0.5).abs() < 1e-3, "{value} after {age}");
    for _ in 0..30 {
        step(&mut world, &mut schedule);
    }
    assert!((read(&world, 40.0, 40.0) - 0.25).abs() < 1e-3);
    assert!(world.resource::<CrowdCounts>().refreshed() >= 4);
}

#[test]
fn a_layer_keeps_a_map_a_placement_its_sources_stand_on() {
    let (mut world, mut schedule) = rig();
    floor(&mut world, "west", Vec2::ZERO, 4, 4);
    let east = floor(&mut world, "east", Vec2::new(100.0, 0.0), 4, 4);
    floor(&mut world, "north", Vec2::new(0.0, -200.0), 4, 4);
    layer(
        &mut world,
        "threat",
        json!({ "from": { "any": ["enemy"] } }),
    );
    source(&mut world, Vec2::new(24.0, 24.0), "enemy");
    let far = source(&mut world, Vec2::new(124.0, 24.0), "enemy");
    // A source off every placement makes no map.
    source(&mut world, Vec2::new(500.0, 500.0), "enemy");
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<Influence>().maps("threat"), 2);
    assert_eq!(read(&world, 24.0, 24.0), 1.0);
    assert_eq!(read(&world, 124.0, 24.0), 1.0);
    // A source adds to its own placement's cells alone: the west map's
    // edge reads the west source only, 32 px off.
    assert!((read(&world, 56.0, 24.0) - (1.0 - 32.0 / 96.0)).abs() < 1e-6);
    assert_eq!(read(&world, 8.0, -190.0), 0.0);
    // A placement moved: its map goes and one is made where it stands.
    world.get_mut::<TilemapInstance>(east).unwrap().origin = Vec2::new(300.0, 0.0);
    world.get_mut::<Position>(far).unwrap().0 = Vec2::new(324.0, 24.0);
    until_refreshed(&mut world, &mut schedule, 2);
    assert_eq!(world.resource::<Influence>().maps("threat"), 2);
    assert_eq!(read(&world, 124.0, 24.0), 0.0);
    assert_eq!(read(&world, 324.0, 24.0), 1.0);
}

#[test]
fn refreshes_wait_their_turn_under_a_budget_oldest_first() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(AiBudget::new().with_refreshes(1));
    floor(&mut world, "floor", Vec2::ZERO, 8, 8);
    for id in ["a", "b", "c"] {
        layer(&mut world, id, json!({ "from": { "any": ["enemy"] } }));
    }
    source(&mut world, Vec2::new(40.0, 40.0), "enemy");
    let maps = |world: &World| {
        let influence = world.resource::<Influence>();
        [
            influence.maps("a"),
            influence.maps("b"),
            influence.maps("c"),
        ]
    };
    let counts = |world: &World| {
        let counts = world.resource::<CrowdCounts>();
        (counts.refreshed(), counts.deferred())
    };
    step(&mut world, &mut schedule);
    assert_eq!((maps(&world), counts(&world)), ([1, 0, 0], (1, 2)));
    step(&mut world, &mut schedule);
    assert_eq!((maps(&world), counts(&world)), ([1, 1, 0], (2, 3)));
    step(&mut world, &mut schedule);
    assert_eq!((maps(&world), counts(&world)), ([1, 1, 1], (3, 3)));
    let queue = world.resource::<AiQueue>();
    assert_eq!(
        (
            queue.served(AiWork::Refresh),
            queue.waiting(AiWork::Refresh)
        ),
        (3, 0)
    );
}

#[test]
fn a_step_cap_defers_refreshes_to_their_share() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(AiBudget::new().with_cap(1));
    floor(&mut world, "floor", Vec2::ZERO, 8, 8);
    for id in ["a", "b"] {
        layer(&mut world, id, json!({ "from": { "any": ["enemy"] } }));
    }
    source(&mut world, Vec2::new(40.0, 40.0), "enemy");
    // Due in the step, past the cap's split: the first step's cap went to
    // the looks' lane, so both wait.
    step(&mut world, &mut schedule);
    let counts = |world: &World| {
        let counts = world.resource::<CrowdCounts>();
        (counts.refreshed(), counts.deferred())
    };
    assert_eq!(counts(&world), (0, 2));
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world), (1, 3));
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world), (2, 3));
    assert_eq!(world.resource::<Influence>().maps("b"), 1);
}

#[test]
fn a_restore_clears_the_maps_and_every_layer_falls_due_again() {
    use tungsten_core::save::{capture_world, restore_world};

    #[derive(Debug, Clone, Copy)]
    struct Marker;

    let (mut world, mut schedule) = rig();
    world.insert_resource(AiBudget::new().with_refreshes(1));
    floor(&mut world, "floor", Vec2::ZERO, 8, 8);
    for id in ["a", "b"] {
        layer(&mut world, id, json!({ "from": { "any": ["enemy"] } }));
    }
    source(&mut world, Vec2::new(40.0, 40.0), "enemy");
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<Influence>().maps("a"), 1);
    assert_eq!(world.resource::<AiQueue>().waiting(AiWork::Refresh), 1);
    let saved = capture_world(&world).unwrap();
    restore_world(&mut world, &saved, &(Marker,)).unwrap();
    let influence = world.resource::<Influence>();
    assert_eq!((influence.maps("a"), influence.maps("b")), (0, 0));
    assert!(
        influence
            .layers
            .iter()
            .all(|layer| !layer.waiting && layer.due == f64::NEG_INFINITY)
    );
    assert_eq!(world.resource::<AiQueue>().waiting(AiWork::Refresh), 0);
    assert_eq!(influence_at(&world, "a", Vec2::new(40.0, 40.0)), 0.0);
}

#[test]
fn a_changed_entry_makes_its_layer_again_and_the_index_builds_for_a_layer() {
    let (mut world, mut schedule) = rig();
    floor(&mut world, "floor", Vec2::ZERO, 8, 8);
    source(&mut world, Vec2::new(40.0, 40.0), "enemy");
    // No reader: the index stays empty and the system idles.
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<CrowdCounts>().members(), 0);
    assert!(world.resource::<Influence>().is_empty());
    layer(
        &mut world,
        "threat",
        json!({ "from": { "any": ["enemy"] }, "radius": 64 }),
    );
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<CrowdCounts>().members(), 1);
    assert_eq!(world.resource::<Influence>().len(), 1);
    assert!((read(&world, 56.0, 40.0) - 0.75).abs() < 1e-6);
    assert!((read(&world, 88.0, 40.0) - 0.25).abs() < 1e-6);
    // Its entry edited: the layer is made again, due at once, its old
    // maps gone with the cells the new radius misses.
    layer(
        &mut world,
        "threat",
        json!({ "from": { "any": ["enemy"] }, "radius": 32 }),
    );
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<CrowdCounts>().refreshed(), 2);
    assert!((read(&world, 56.0, 40.0) - 0.5).abs() < 1e-6);
    assert_eq!(read(&world, 88.0, 40.0), 0.0);
}

#[test]
fn a_layer_gone_leaves_no_refresh_waiting_in_the_lane() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(AiBudget::new().with_refreshes(1));
    floor(&mut world, "floor", Vec2::ZERO, 8, 8);
    for id in ["a", "b"] {
        layer(&mut world, id, json!({ "from": { "any": ["enemy"] } }));
    }
    source(&mut world, Vec2::new(40.0, 40.0), "enemy");
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<AiQueue>().waiting(AiWork::Refresh), 1);
    // Every entry gone, as a registry made again leaves them: the layers
    // go, and with them the refresh still waiting.
    world.insert_resource(DataRegistry::new());
    world.register_data_kind::<InfluenceEntry>(INFLUENCE_KIND);
    step(&mut world, &mut schedule);
    assert!(world.resource::<Influence>().is_empty());
    assert_eq!(world.resource::<AiQueue>().waiting(AiWork::Refresh), 0);
}

#[test]
fn a_faction_layer_counts_its_members() {
    use crate::ai::relations::Relations;
    let (mut world, mut schedule) = rig();
    floor(&mut world, "floor", Vec2::ZERO, 8, 8);
    layer(
        &mut world,
        "threat",
        json!({ "from": { "any": ["enemy"] }, "faction": "brigands", "radius": 32 }),
    );
    let brigand = source(&mut world, Vec2::new(40.0, 40.0), "enemy");
    world.insert(brigand, Relations::new("brigands"));
    let watchman = source(&mut world, Vec2::new(104.0, 104.0), "enemy");
    world.insert(watchman, Relations::new("watch"));
    source(&mut world, Vec2::new(40.0, 104.0), "enemy");
    let friend = source(&mut world, Vec2::new(104.0, 40.0), "friend");
    world.insert(friend, Relations::new("brigands"));
    step(&mut world, &mut schedule);
    assert_eq!(read(&world, 40.0, 40.0), 1.0, "the faction's member");
    assert_eq!(read(&world, 104.0, 104.0), 0.0, "another faction's");
    assert_eq!(read(&world, 40.0, 104.0), 0.0, "no faction");
    assert_eq!(read(&world, 104.0, 40.0), 0.0, "its tags refused");
    let entry: InfluenceEntry =
        serde_json::from_value(json!({ "from": { "any": ["enemy"] }, "faction": "brigands" }))
            .unwrap();
    assert_eq!(entry.faction.as_deref(), Some("brigands"));
    // The load checks it names a `factions` entry, once relations are built.
    let misspelt: InfluenceEntry =
        serde_json::from_value(json!({ "from": { "any": ["enemy"] }, "faction": "brigand" }))
            .unwrap();
    assert!(check_layer(&misspelt, &world).is_ok(), "no relations built");
    crate::ai::relations::tests::bare_relations(&mut world);
    assert!(check_layer(&entry, &world).is_ok());
    let missing = check_layer(&misspelt, &world).unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.kind, missing.id.as_str()),
        ("faction", "factions", "brigand")
    );
}
