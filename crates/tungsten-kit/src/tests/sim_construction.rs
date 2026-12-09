use super::*;
use crate::ItemsPlugin;
use crate::ai::behaviour::end_use;
use crate::ai::mind::tests::{declare, insert_behaviour, insert_mind, rig_with, step, steps};
use crate::ai::smart::{
    Advert, SmartObject, Work, begin_use, release_object, release_place, reservation_of, reserve,
    work_source_of,
};
use crate::foundation::stats::{Modifier, StatId, StatLine, Stats};
use crate::items::ground::GroundItem;
use crate::sim::hauling::tests::lying;
use crate::sim::hauling::{Delivery, Hauling, HaulingPlugin, drop_cargo, drop_point, pick_up};
use crate::sim::{SimClock, SimState};
use crate::story::condition::Condition;
use serde_json::json;
use tungsten_core::physics::Position;
use tungsten_core::save::{self as saves, capture_world, restore_world};
use tungsten_core::{EMPTY_TILE, LayerKind, PrefabRegistry, TilemapData};

/// What a restore's spawns take.
#[derive(Debug, Clone, Copy)]
struct Restored;

/// A world minute in world milliseconds: one step at the rig's ratio.
const MINUTE: u64 = 60_000;

/// The minds' rig with the sim clock (ratio 3600 from 08:00, so a step is
/// a world minute), items, hauling and construction: the log (stacks of 5,
/// laid on `log_pile`); `progress`, 0 to 1 at `build_rate` an hour with a
/// band at 1 granting `construction.built`, `build_rate` and the skill
/// `building`; the `near` mind and the `haul` and `build` behaviours.
fn build_rig() -> (World, Schedule) {
    let (mut world, mut schedule) = rig_with(true);
    let mut prefabs = PrefabRegistry::new();
    let pile = json!({ "tag": "log_pile", "components": { "ground_item": { "item": "log" } } });
    prefabs.insert("log_pile".to_owned(), serde_json::from_value(pile).unwrap());
    world.insert_resource(prefabs);
    ItemsPlugin.build(&mut schedule, &mut world);
    HaulingPlugin.build(&mut schedule, &mut world);
    ConstructionPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": 8 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("days", calendar);
    let log: ItemBase = serde_json::from_value(json!({
        "name": "Log", "icon": "log", "tags": ["item.log"], "stack": 5, "ground": "log_pile"
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("log", log);
    declare(
        &mut world,
        json!({
            "progress": {
                "min": 0, "max": 1, "rate": "build_rate",
                "bands": [{ "above": 1, "grant": ["construction.built"] }]
            },
            "build_rate": { "min": 0, "max": 100 },
            "building": { "min": 0, "max": 5 }
        }),
    );
    insert_mind(
        &mut world,
        "near",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
    insert_behaviour(
        &mut world,
        "build",
        json!({ "steps": [{ "go": "spot" }, { "use": {} }, { "wait": "rethink" }] }),
    );
    (world, schedule)
}

/// A wall's blueprint at `at` needing `logs` logs (none at 0): progress 0,
/// offering `build` while framed, 0.5 an hour by `building`.
fn wall(world: &mut World, at: Vec2, logs: u32) -> Entity {
    let framed: Condition =
        serde_json::from_value(json!({ "tags": { "all": ["construction.frame"] } })).unwrap();
    let mut blueprint = Blueprint::new("walls", "rock");
    if logs > 0 {
        blueprint = blueprint.with_need(TagFilter::new().all(["item.log"]), logs);
    }
    let build = Advert::new("build", "build")
        .with_capacity(2)
        .with_when(framed)
        .with_work(Work::new("progress", 0.5).with_skill("building"));
    world.spawn_with((
        Position(at),
        blueprint,
        SimState::new(),
        Stats::new().with("progress", 0.0).with("build_rate", 0.0),
        SmartObject::new([build]),
    ))
}

/// A builder at `at`, its `building` skill `skill` (none without).
fn builder(world: &mut World, at: Vec2, skill: Option<f32>) -> Entity {
    let stats = skill.map_or_else(Stats::new, |skill| Stats::new().with("building", skill));
    world.spawn_with((Position(at), stats))
}

/// `holder` holds a place on `object`'s build and its use begins.
fn work_on(world: &mut World, holder: Entity, object: Entity) {
    assert!(reserve(world, object, "build", holder).is_some());
    assert_eq!(begin_use(world, holder, object, 0), Ok(None));
}

/// The lines on `object`'s `build_rate`: each source and amount.
fn work_lines(world: &World, object: Entity) -> Vec<(String, f32)> {
    world
        .get::<Stats>(object)
        .unwrap()
        .lines_on("build_rate")
        .filter_map(|line| match line {
            StatLine::Modifier(source, Modifier::Add(amount)) => Some((source.to_owned(), amount)),
            _ => None,
        })
        .collect()
}

/// The source of the line `holder`'s use holds.
fn source(world: &World, holder: Entity) -> String {
    work_source_of(world, holder).expect("a work held")
}

/// `object`'s progress at the clock's now, from its span: its stats
/// mirror the span only at its events.
fn progress(world: &World, object: Entity) -> f64 {
    world
        .get::<SimState>(object)
        .unwrap()
        .span_of(StatId::of("progress"))
        .unwrap()
        .value_at(now(world))
}

fn tagged(world: &World, entity: Entity, tag: &str) -> bool {
    world.get::<Tags>(entity).is_some_and(|tags| tags.has(tag))
}

fn now(world: &World) -> u64 {
    world.resource::<SimClock>().now()
}

/// The ground items lying, but those leaving: each one's count and point.
fn ground(world: &World) -> Vec<(u32, Vec2)> {
    world
        .query::<(Entity, &GroundItem)>()
        .filter(|&(entity, _)| !leaving(world, entity))
        .map(|(entity, ground)| (ground.item().count(), centre_of(world, entity).unwrap()))
        .collect()
}

/// A 4 × 3 map of 16 px cells, `yard`, at the origin: a collision layer
/// `walls` and the tiles `ground` and `rock`.
fn yard(world: &mut World) {
    let mut map = TilemapData::new(16, 16, 4, 3);
    map.add_tile("ground");
    map.add_tile("rock");
    map.add_layer("walls", LayerKind::Collision);
    world
        .resource_mut::<TilemapRegistry>()
        .insert("yard".into(), map);
    let placed = world.spawn();
    world.insert(placed, TilemapInstance::new("yard", Vec2::ZERO));
}

fn tile_at(world: &World, col: u32, row: u32) -> Option<TileIndex> {
    world
        .resource::<TilemapRegistry>()
        .get("yard")
        .unwrap()
        .tile_at(0, col, row)
}

#[test]
fn a_blueprint_loads_its_needs_and_refuses_a_bad_count() {
    let wall: Blueprint = serde_json::from_value(json!({
        "tile": { "layer": "walls", "tile": "rock" },
        "needs": [{ "tags": { "all": ["item.log"] }, "count": 2 }],
        "delivered": [1]
    }))
    .unwrap();
    assert_eq!(
        (wall.layer(), wall.tile(), wall.needs()),
        ("walls", "rock", 1)
    );
    assert_eq!((wall.delivered(0), wall.short(0), wall.short(1)), (1, 1, 0));
    let fresh = Blueprint::new("walls", "rock").with_need(TagFilter::new(), 3);
    let written = serde_json::to_value(&fresh).unwrap();
    assert!(
        written.get("delivered").is_none(),
        "nothing delivered: none written"
    );
    for (bad, why) in [
        (
            json!({ "tile": { "layer": "walls", "tile": "rock" }, "needs": [{ "count": 0 }] }),
            "count",
        ),
        (
            json!({ "tile": { "layer": "walls", "tile": "rock" }, "needs": [{ "count": 2 }], "delivered": [3] }),
            "delivered.0",
        ),
        (
            json!({ "tile": { "layer": "walls", "tile": "rock" }, "needs": [{ "count": 2 }], "delivered": [0, 0] }),
            "delivered",
        ),
        (json!({ "tile": { "layer": "", "tile": "rock" } }), "layer"),
    ] {
        let error = serde_json::from_value::<Blueprint>(bad)
            .unwrap_err()
            .to_string();
        assert!(error.contains(why), "{why}: {error}");
    }
}

#[test]
fn deliveries_count_down_and_consume_their_cargo() {
    let (mut world, _) = build_rig();
    let wall = wall(&mut world, Vec2::new(100.0, 0.0), 2);
    let hauler = world.spawn_with((Position(Vec2::ZERO),));
    let log = lying(&mut world, Vec2::new(0.0, 16.0), "log", 1);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    assert_eq!(
        world.resource::<Hauls>().deliveries,
        [Delivery {
            holder: hauler,
            blueprint: wall,
            need: 0,
            count: 1
        }]
    );
    assert_eq!(drop_point(&world, hauler), Some(Vec2::new(100.0, 0.0)));
    assert_eq!(drop_cargo(&mut world, hauler), Ok(()));
    let blueprint = world.get::<Blueprint>(wall).unwrap();
    assert_eq!((blueprint.delivered(0), blueprint.short(0)), (1, 1));
    assert!(ground(&world).is_empty(), "the cargo taken in");
    assert!(!world.has::<Hauling>(hauler));
    assert!(world.resource::<Hauls>().deliveries.is_empty());
    let log = lying(&mut world, Vec2::new(0.0, 16.0), "log", 1);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    assert_eq!(drop_cargo(&mut world, hauler), Ok(()));
    assert!(world.get::<Blueprint>(wall).unwrap().met());
    // A drop whose blueprint went fails, its cargo kept for the end's lay.
    let other = self::wall(&mut world, Vec2::new(60.0, 0.0), 1);
    let log = lying(&mut world, Vec2::new(0.0, 16.0), "log", 1);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    world.despawn(other);
    assert_eq!(drop_cargo(&mut world, hauler), Err("no blueprint"));
    assert!(world.has::<Hauling>(hauler));
}

#[test]
fn the_frame_is_tagged_at_the_last_delivery() {
    let (mut world, mut schedule) = build_rig();
    let wall = wall(&mut world, Vec2::new(100.0, 0.0), 2);
    let bare = self::wall(&mut world, Vec2::new(200.0, 0.0), 0);
    let hauler = world.spawn_with((Position(Vec2::ZERO),));
    let log = lying(&mut world, Vec2::new(0.0, 16.0), "log", 1);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    assert_eq!(drop_cargo(&mut world, hauler), Ok(()));
    step(&mut world, &mut schedule);
    assert!(!tagged(&world, wall, "construction.frame"), "one of two");
    assert!(
        tagged(&world, bare, "construction.frame"),
        "needing nothing"
    );
    let log = lying(&mut world, Vec2::new(0.0, 16.0), "log", 1);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    assert_eq!(drop_cargo(&mut world, hauler), Ok(()));
    step(&mut world, &mut schedule);
    assert!(tagged(&world, wall, "construction.frame"));
}

#[test]
fn a_work_line_comes_from_its_users_skill_while_it_holds_the_place() {
    let (mut world, mut schedule) = build_rig();
    step(&mut world, &mut schedule);
    let wall = wall(&mut world, Vec2::new(100.0, 0.0), 0);
    step(&mut world, &mut schedule);
    let ann = builder(&mut world, Vec2::ZERO, Some(2.0));
    work_on(&mut world, ann, wall);
    assert_eq!(
        work_lines(&world, wall),
        [(source(&world, ann), 1.0)],
        "0.5 × 2"
    );
    // A second use replaces its line.
    assert_eq!(begin_use(&mut world, ann, wall, 0), Ok(None));
    assert_eq!(work_lines(&world, wall), [(source(&world, ann), 1.0)]);
    step(&mut world, &mut schedule);
    assert_eq!(work_lines(&world, wall).len(), 1, "held while its place is");
}

#[test]
fn two_builders_add_two_lines_and_one_without_the_skill_reads_1() {
    let (mut world, mut schedule) = build_rig();
    step(&mut world, &mut schedule);
    let wall = wall(&mut world, Vec2::new(100.0, 0.0), 0);
    step(&mut world, &mut schedule);
    let ann = builder(&mut world, Vec2::ZERO, Some(2.0));
    let bo = builder(&mut world, Vec2::new(0.0, 20.0), None);
    work_on(&mut world, ann, wall);
    work_on(&mut world, bo, wall);
    assert_eq!(
        work_lines(&world, wall),
        [(source(&world, ann), 1.0), (source(&world, bo), 0.5)]
    );
    assert_eq!(
        world.get::<Stats>(wall).unwrap().get("build_rate"),
        Some(1.5)
    );
}

#[test]
fn a_work_line_ends_with_its_use_and_with_its_place() {
    let (mut world, mut schedule) = build_rig();
    step(&mut world, &mut schedule);
    let wall = wall(&mut world, Vec2::new(100.0, 0.0), 0);
    step(&mut world, &mut schedule);
    let ann = builder(&mut world, Vec2::ZERO, Some(2.0));
    let bo = builder(&mut world, Vec2::new(0.0, 20.0), None);
    work_on(&mut world, ann, wall);
    work_on(&mut world, bo, wall);
    // Its behaviour's end, its `release` or a switch: `end_use`.
    end_use(&mut world, ann);
    assert_eq!(work_lines(&world, wall), [(source(&world, bo), 0.5)]);
    // A place let go any other way: at the next step.
    assert!(release_place(&mut world, bo));
    assert_eq!(work_lines(&world, wall).len(), 1);
    step(&mut world, &mut schedule);
    assert!(work_lines(&world, wall).is_empty());
    assert_eq!(
        world.get::<Stats>(wall).unwrap().get("build_rate"),
        Some(0.0)
    );
}

#[test]
fn progress_crosses_1_by_the_spans_arithmetic() {
    let (mut world, mut schedule) = build_rig();
    step(&mut world, &mut schedule);
    let wall = wall(&mut world, Vec2::new(100.0, 0.0), 0);
    step(&mut world, &mut schedule);
    let ann = builder(&mut world, Vec2::ZERO, Some(2.0));
    let bo = builder(&mut world, Vec2::new(0.0, 20.0), None);
    work_on(&mut world, ann, wall);
    work_on(&mut world, bo, wall);
    let begun = now(&world);
    // 1.5 an hour: half done at 20 world minutes, done at 40.
    steps(&mut world, &mut schedule, 20);
    assert_eq!(now(&world) - begun, 20 * MINUTE);
    assert!((progress(&world, wall) - 0.5).abs() < 1e-6);
    let mut built = None;
    for _ in 0..30 {
        step(&mut world, &mut schedule);
        if tagged(&world, wall, "construction.built") {
            built = Some(now(&world) - begun);
            break;
        }
    }
    assert_eq!(built, Some(40 * MINUTE));
    assert_eq!(progress(&world, wall), 1.0);
}

#[test]
fn a_built_blueprint_writes_its_tile_and_goes() {
    let (mut world, mut schedule) = build_rig();
    yard(&mut world);
    step(&mut world, &mut schedule);
    // Cell (2, 1) of the yard.
    let wall = wall(&mut world, Vec2::new(40.0, 24.0), 0);
    step(&mut world, &mut schedule);
    let ann = builder(&mut world, Vec2::ZERO, Some(2.0));
    work_on(&mut world, ann, wall);
    assert_eq!(tile_at(&world, 2, 1), Some(EMPTY_TILE));
    let mut steps_taken = 0;
    while !leaving(&world, wall) {
        step(&mut world, &mut schedule);
        steps_taken += 1;
        assert!(steps_taken <= 61, "built within the hour");
    }
    assert_eq!(steps_taken, 60, "1 an hour");
    assert_eq!(tile_at(&world, 2, 1), Some(1), "`rock`");
    assert!(reservation_of(&world, ann).is_none(), "its place dropped");
    step(&mut world, &mut schedule);
    assert!(!world.is_alive(wall), "despawned with the step");
    assert_eq!(
        world
            .resource::<TilemapRegistry>()
            .edited_cells("yard")
            .count(),
        1
    );
}

#[test]
fn a_save_mid_build_keeps_its_counts_and_progress_which_stand_until_a_builder_resumes() {
    let (mut world, mut schedule) = build_rig();
    step(&mut world, &mut schedule);
    let wall = wall(&mut world, Vec2::new(100.0, 0.0), 2);
    saves::name(&mut world, wall, None, "wall").unwrap();
    let hauler = world.spawn_with((Position(Vec2::ZERO),));
    for _ in 0..2 {
        let log = lying(&mut world, Vec2::new(0.0, 16.0), "log", 1);
        assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
        assert_eq!(drop_cargo(&mut world, hauler), Ok(()));
    }
    step(&mut world, &mut schedule);
    let ann = builder(&mut world, Vec2::ZERO, Some(2.0));
    work_on(&mut world, ann, wall);
    steps(&mut world, &mut schedule, 15);
    let at_save = progress(&world, wall);
    assert!((at_save - 0.25).abs() < 1e-6, "{at_save}");
    let saved = capture_world(&world).unwrap();
    restore_world(&mut world, &saved, &(Restored,)).unwrap();
    let blueprint = world.get::<Blueprint>(wall).unwrap();
    assert_eq!((blueprint.delivered(0), blueprint.met()), (2, true));
    assert!(
        work_lines(&world, wall).is_empty(),
        "the restore took its line"
    );
    assert!((progress(&world, wall) - at_save).abs() < 1e-9);
    steps(&mut world, &mut schedule, 30);
    assert!(
        (progress(&world, wall) - at_save).abs() < 1e-9,
        "no builder: it stands"
    );
    let bo = builder(&mut world, Vec2::ZERO, None);
    work_on(&mut world, bo, wall);
    steps(&mut world, &mut schedule, 30);
    assert!((progress(&world, wall) - (at_save + 0.25)).abs() < 1e-6);
}

#[test]
#[ignore = "known issue: a skip or a catch-up never builds a finished blueprint"]
fn a_skip_builds_a_finished_blueprint_and_its_builder_moves_on() {
    use crate::ai::mind::Mind;
    use crate::sim::pass::SimRuntime;
    use crate::sim::residents::DaySchedule;
    use crate::sim::skip;
    // Two met walls of 2 h of work each and one builder on a work block to
    // 18:00, through an 8 h skip: lived, the first is built 2 h in, the
    // builder moves on and both stand by 4 h.
    let (mut world, mut schedule) = build_rig();
    yard(&mut world);
    world.register_data_kind::<DaySchedule>("schedules");
    let shift: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 8, "to": 18, "at": "yard.site", "activity": "work" }
    ] }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("shift", shift);
    step(&mut world, &mut schedule);
    // Cells (2, 1) and (1, 1) of the yard.
    let walls = [
        wall(&mut world, Vec2::new(40.0, 24.0), 0),
        wall(&mut world, Vec2::new(24.0, 24.0), 0),
    ];
    step(&mut world, &mut schedule);
    assert!(
        walls
            .iter()
            .all(|&wall| tagged(&world, wall, "construction.frame"))
    );
    world.spawn_with((
        Position(Vec2::ZERO),
        Mind::new("near").with_schedule("shift"),
        SimState::new(),
        Stats::new(),
    ));
    let begun = now(&world);
    skip(&mut world, begun + 480 * MINUTE, &[]).unwrap();
    let last = world.resource::<SimRuntime>().last;
    assert!(last.commits >= 1, "it built in the skip: {last:?}");
    let done = walls.map(|wall| progress(&world, wall));
    let granted = walls.map(|wall| tagged(&world, wall, "construction.built"));
    // The first live step builds what the skip left granted.
    step(&mut world, &mut schedule);
    assert_eq!(
        (tile_at(&world, 2, 1), tile_at(&world, 1, 1)),
        (Some(1), Some(1)),
        "4 h of work in an 8 h skip builds both walls; at its end their progress was {done:?} and `construction.built` {granted:?}, over {last:?}"
    );
}

#[test]
fn a_build_left_with_its_area_stands_on_the_return_until_a_builder_holds_a_place() {
    use tungsten_core::SaveId;
    use tungsten_core::assets::prefab::PrefabData;
    use tungsten_core::assets::room::Room;
    use tungsten_core::save::{SaveState, enter_area};
    // A site whose one object is a blueprint that needs nothing, so met.
    let (mut world, mut schedule) = build_rig();
    let plan = json!({ "tag": "plan", "components": {
        "blueprint": { "tile": { "layer": "walls", "tile": "rock" } },
        "sim": {},
        "stats": { "progress": 0, "build_rate": 0 },
        "smart_object": { "adverts": [{
            "id": "build", "behaviour": "build", "capacity": 2,
            "when": { "tags": { "all": ["construction.frame"] } },
            "work": { "stat": "progress", "skill": "building", "rate": 0.5 }
        }] }
    } });
    world.resource_mut::<PrefabRegistry>().insert(
        "plan".to_owned(),
        serde_json::from_value::<PrefabData>(plan).unwrap(),
    );
    let site = json!({ "version": 1, "cell": [16, 16], "size": [8, 8],
        "objects": [{ "id": "wall", "prefab": "plan", "at": [2, 2] }] });
    world
        .insert_room("site", Room::from_json(&site.to_string()).unwrap())
        .unwrap();
    let enter = |world: &mut World| {
        world.spawn_room("site", Vec2::ZERO, &(Restored,)).unwrap();
        enter_area(world, "site", &(Restored,)).unwrap();
        world
            .resource::<SaveState>()
            .named_entity(SaveId::authored("site.wall"))
            .unwrap()
    };
    step(&mut world, &mut schedule);
    let wall = enter(&mut world);
    step(&mut world, &mut schedule);
    assert!(tagged(&world, wall, "construction.frame"), "met");
    // A builder outside the site's record, a quarter of the wall done.
    let ann = builder(&mut world, Vec2::ZERO, Some(2.0));
    work_on(&mut world, ann, wall);
    steps(&mut world, &mut schedule, 15);
    let left = progress(&world, wall);
    assert!((left - 0.25).abs() < 1e-6, "{left}");
    // The site left for five world minutes and entered again.
    world.unload_room("site").unwrap();
    steps(&mut world, &mut schedule, 5);
    assert!(reservation_of(&world, ann).is_none(), "its place went");
    assert_eq!(work_source_of(&world, ann), None, "and its work");
    let wall = enter(&mut world);
    steps(&mut world, &mut schedule, 15);
    assert!(
        (progress(&world, wall) - left).abs() < 1e-9,
        "no builder holds a place: it stands at {left}, not at {} under {:?}",
        progress(&world, wall),
        work_lines(&world, wall)
    );
}

#[test]
fn a_blueprint_no_map_holds_warns_once_and_stays() {
    let (mut world, _) = build_rig();
    let wall = wall(&mut world, Vec2::new(500.0, 500.0), 0);
    world.insert(wall, Tags::new(["construction.built"]));
    let mut builder = Builder::default();
    for _ in 0..3 {
        builder.run(&mut world);
    }
    assert_eq!(builder.warned, [wall], "warned once");
    assert!(!leaving(&world, wall), "it stays");
    // A map that lacks its layer warns too, and it stays.
    yard(&mut world);
    world.get_mut::<Position>(wall).unwrap().0 = Vec2::new(8.0, 8.0);
    let other = self::wall(&mut world, Vec2::new(24.0, 8.0), 0);
    world.insert(other, Tags::new(["construction.built"]));
    world.get_mut::<Blueprint>(other).unwrap().tile.layer = "roof".to_owned();
    builder.run(&mut world);
    assert_eq!(builder.warned, [wall, other]);
    assert!(leaving(&world, wall), "a map holds it now: built");
    assert!(!leaving(&world, other));
}

#[test]
fn a_gone_users_work_ends_without_the_line_of_the_user_in_its_slot() {
    let (mut world, mut schedule) = build_rig();
    step(&mut world, &mut schedule);
    let wall = wall(&mut world, Vec2::new(100.0, 0.0), 0);
    step(&mut world, &mut schedule);
    let ann = builder(&mut world, Vec2::ZERO, Some(2.0));
    work_on(&mut world, ann, wall);
    world.despawn(ann);
    let bo = builder(&mut world, Vec2::ZERO, None);
    assert_eq!(bo.id(), ann.id(), "ann's slot");
    work_on(&mut world, bo, wall);
    assert_eq!(
        work_lines(&world, wall),
        [(source(&world, ann), 1.0), (source(&world, bo), 0.5)]
    );
    // The step drops ann's place and ends its work.
    step(&mut world, &mut schedule);
    assert_eq!(work_lines(&world, wall), [(source(&world, bo), 0.5)]);
}

#[test]
fn work_adds_the_rate_its_object_lacks_at_0() {
    let (mut world, mut schedule) = build_rig();
    step(&mut world, &mut schedule);
    let wall = wall(&mut world, Vec2::new(100.0, 0.0), 0);
    world.insert(wall, Stats::new().with("progress", 0.0));
    step(&mut world, &mut schedule);
    let ann = builder(&mut world, Vec2::ZERO, Some(2.0));
    work_on(&mut world, ann, wall);
    let stats = world.get::<Stats>(wall).unwrap();
    assert_eq!(stats.base("build_rate"), Some(0.0));
    assert_eq!(stats.get("build_rate"), Some(1.0));
    let begun = now(&world);
    steps(&mut world, &mut schedule, 30);
    assert_eq!(now(&world) - begun, 30 * MINUTE);
    assert!((progress(&world, wall) - 0.5).abs() < 1e-6);
}

#[test]
fn a_users_next_work_ends_its_last_and_a_skill_below_0_reads_0() {
    let (mut world, mut schedule) = build_rig();
    step(&mut world, &mut schedule);
    let wall = wall(&mut world, Vec2::new(100.0, 0.0), 0);
    let gate = self::wall(&mut world, Vec2::new(200.0, 0.0), 0);
    step(&mut world, &mut schedule);
    let ann = builder(&mut world, Vec2::ZERO, Some(-1.0));
    work_on(&mut world, ann, wall);
    assert_eq!(work_lines(&world, wall), [(source(&world, ann), 0.0)]);
    world
        .get_mut::<Stats>(ann)
        .unwrap()
        .set_base("building", 2.0);
    work_on(&mut world, ann, gate);
    assert!(work_lines(&world, wall).is_empty(), "its last work ended");
    assert_eq!(work_lines(&world, gate), [(source(&world, ann), 1.0)]);
    // An object that goes takes its works with it.
    release_object(&mut world, gate);
    assert_eq!(work_source_of(&world, ann), None);
}

#[test]
fn a_blueprint_short_of_its_needs_is_not_built_whatever_its_tags() {
    let (mut world, _) = build_rig();
    yard(&mut world);
    let wall = wall(&mut world, Vec2::new(40.0, 24.0), 2);
    world.insert(wall, Tags::new(["construction.built"]));
    let mut builder = Builder::default();
    builder.run(&mut world);
    assert!(!leaving(&world, wall), "two logs short");
    assert_eq!(tile_at(&world, 2, 1), Some(EMPTY_TILE));
    world.get_mut::<Blueprint>(wall).unwrap().deliver(0, 2);
    builder.run(&mut world);
    assert!(leaving(&world, wall), "met: built");
    assert_eq!(tile_at(&world, 2, 1), Some(1));
}
