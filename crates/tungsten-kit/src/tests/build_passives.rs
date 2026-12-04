use serde_json::{Value, json};
use tungsten_core::save::{capture_world, name, restore_world};
use tungsten_core::{CommandBuffer, PrefabData, PrefabRegistry, Stage, Time};

use super::*;
use crate::KitPlugins;
use crate::build::BuildPlugins;
use crate::damage::health::Health;
use crate::foundation::stats::{Modifier, StatBoundsList, StatsPlugin};
use crate::foundation::tags::TagsPlugin;
use crate::intent::ability::AbilitiesPlugin;
use crate::react::counters::CountersPlugin;
use crate::sim::{SimPlugin, SimState};

const STEP: f32 = 1.0 / 60.0;
/// World milliseconds in a world hour.
const HOUR: u64 = 3_600_000;

/// §4.5's shape: `root` the start; `spellcraft` and `grit` off it; `focus`
/// off spellcraft; `tough` off grit; `ember` off focus, adding fire to
/// skills.
fn tree() -> Value {
    json!({
        "start": ["root"],
        "nodes": {
            "root": {},
            "spellcraft": {
                "links": ["root"],
                "lines": [{ "stat": "damage", "modifier": { "pct": 0.4 }, "with": { "all": ["skill.spell"] } }]
            },
            "focus": { "links": ["spellcraft"], "lines": [{ "stat": "mana", "modifier": { "add": 10 } }] },
            "ember": { "links": ["focus"], "lines": [{ "added": { "damage.fire": [1, 2] } }] },
            "grit": { "links": ["root"] },
            "tough": { "links": ["grit"], "lines": [{ "stat": "max_health", "modifier": { "add": 50 } }] }
        }
    })
}

/// A World with the kit's and the build's sets, `skill.spell` and
/// `damage.fire` declared and the tree `main`.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(PrefabRegistry::new());
    let mut schedule = Schedule::new();
    KitPlugins::set()
        .without::<TagsPlugin>()
        .with(TagsPlugin::new().with_tags(["skill.spell", "damage.fire"]))
        .build(&mut schedule, &mut world);
    BuildPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "damage.fire": {} })).unwrap();
    world.resource_mut::<DataRegistry>().insert("types", types);
    insert_tree(&mut world, tree());
    (world, schedule)
}

fn insert_tree(world: &mut World, tree: Value) {
    let tree: PassiveTree = serde_json::from_value(tree).unwrap();
    world.resource_mut::<DataRegistry>().insert("main", tree);
}

/// What a restored spawn takes.
#[derive(Debug, Clone, Copy)]
struct Loaded;

/// One fixed step, then the frame's command flush.
fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(STEP);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

/// A holder of `main` with `points` points, mana 100 and `zap` owned.
fn holder(world: &mut World, points: i64) -> Entity {
    world.spawn_with((
        Passives::new("main").with_points("passive_points"),
        Counters::new().with("passive_points", points),
        Stats::new().with("mana", 100.0),
        Abilities::new().with(DataRef::by_id("zap")),
    ))
}

fn allocated(world: &World, entity: Entity) -> Vec<&str> {
    world
        .get::<Passives>(entity)
        .unwrap()
        .allocated()
        .iter()
        .map(String::as_str)
        .collect()
}

#[test]
fn a_tree_loads_and_refuses_bad_links_starts_and_islands() {
    let (world, _) = rig();
    let tree: PassiveTree = serde_json::from_value(tree()).unwrap();
    assert_eq!(tree.start(), ["root"]);
    assert!(tree.linked("spellcraft", "root") && tree.linked("root", "spellcraft"));
    assert!(!tree.linked("root", "focus"));
    assert_eq!(tree.nodes().count(), 6);
    let back = serde_json::to_value(&tree).unwrap();
    assert_eq!(serde_json::from_value::<PassiveTree>(back).unwrap(), tree);
    assert_eq!(DataRef::inline(tree).check(&world, "main"), Ok(()));
    let refused = |value: Value| {
        serde_json::from_value::<PassiveTree>(value)
            .unwrap_err()
            .to_string()
    };
    for (bad, message) in [
        (
            json!({ "start": ["root"], "nodes": { "root": { "links": ["nope"] } } }),
            "nodes.root.links.0: `nope` is no node",
        ),
        (
            json!({ "start": ["root"], "nodes": { "root": { "links": ["root"] } } }),
            "nodes.root.links.0: a node links to itself",
        ),
        (
            json!({ "start": ["gate"], "nodes": { "root": {} } }),
            "start.0: `gate` is no node",
        ),
        (
            json!({ "start": [], "nodes": { "root": {} } }),
            "start: a tree needs a start",
        ),
        (
            json!({ "start": ["root"], "nodes": { "root": {}, "a": { "links": ["b"] }, "b": {} } }),
            "no start reaches it",
        ),
        (
            json!({ "start": ["root"], "nodes": { "root": {} }, "spare": 1 }),
            "unknown field `spare`",
        ),
    ] {
        assert!(refused(bad.clone()).contains(message), "{bad}");
    }
    // A line's stat and tags are the load's.
    let undeclared: PassiveTree = serde_json::from_value(json!({
        "start": ["root"],
        "nodes": { "root": { "lines": [{ "stat": "damage", "modifier": { "pct": 0.1 }, "with": { "all": ["skill.unknown"] } }] } }
    }))
    .unwrap();
    let missing = DataRef::inline(undeclared).check(&world, "t").unwrap_err();
    assert!(
        missing.field.starts_with("t.nodes.root.lines.0"),
        "{missing:?}"
    );
}

#[test]
fn allocation_needs_a_start_or_an_allocated_neighbour_and_a_point() {
    let (mut world, _) = rig();
    let entity = holder(&mut world, 3);
    assert_eq!(unspent(&world, entity), Some(3));
    assert_eq!(allocatable(&world, entity), ["root"]);
    assert_eq!(
        allocate(&mut world, entity, "spellcraft"),
        Err(PassiveRefusal::NotNext)
    );
    assert_eq!(
        allocate(&mut world, entity, "nope"),
        Err(PassiveRefusal::Unknown)
    );
    assert_eq!(allocate(&mut world, entity, "root"), Ok(()));
    assert_eq!(
        allocate(&mut world, entity, "root"),
        Err(PassiveRefusal::Allocated)
    );
    assert_eq!(allocatable(&world, entity), ["grit", "spellcraft"]);
    assert_eq!(allocate(&mut world, entity, "spellcraft"), Ok(()));
    assert_eq!(allocate(&mut world, entity, "focus"), Ok(()));
    assert_eq!(unspent(&world, entity), Some(0));
    assert!(allocatable(&world, entity).is_empty());
    assert_eq!(
        allocate(&mut world, entity, "grit"),
        Err(PassiveRefusal::NoPoints)
    );
    assert_eq!(PassiveRefusal::NoPoints.to_string(), "no_points");
    // A point earned: the counter is the tree's to read, never to write.
    world
        .get_mut::<Counters>(entity)
        .unwrap()
        .add("passive_points", 1);
    assert_eq!(allocate(&mut world, entity, "grit"), Ok(()));
    assert_eq!(
        world.get::<Counters>(entity).unwrap().get("passive_points"),
        4
    );
    assert_eq!(
        allocated(&world, entity),
        ["root", "spellcraft", "focus", "grit"]
    );
    // Without points nothing limits it; without passives nothing is held.
    let free = world.spawn_with((Passives::new("main"),));
    assert_eq!(unspent(&world, free), None);
    assert_eq!(allocate(&mut world, free, "root"), Ok(()));
    let bare = world.spawn_with((Stats::new(),));
    assert_eq!(
        allocate(&mut world, bare, "root"),
        Err(PassiveRefusal::NoPassives)
    );
    assert!(allocatable(&world, bare).is_empty());
}

#[test]
fn a_refund_that_disconnects_is_refused() {
    let (mut world, _) = rig();
    let entity = holder(&mut world, 9);
    for node in ["root", "spellcraft", "focus", "grit"] {
        allocate(&mut world, entity, node).unwrap();
    }
    for node in ["root", "spellcraft"] {
        assert_eq!(
            refund(&mut world, entity, node),
            Err(PassiveRefusal::Disconnects),
            "{node}"
        );
    }
    assert_eq!(
        refund(&mut world, entity, "tough"),
        Err(PassiveRefusal::NotAllocated)
    );
    assert_eq!(refund(&mut world, entity, "focus"), Ok(()));
    assert_eq!(refund(&mut world, entity, "spellcraft"), Ok(()));
    assert_eq!(refund(&mut world, entity, "grit"), Ok(()));
    assert_eq!(refund(&mut world, entity, "root"), Ok(()));
    assert!(allocated(&world, entity).is_empty());
    assert_eq!(unspent(&world, entity), Some(9));
    // The data changes under the build with no restore, `tough` gone: a
    // refund is judged on the nodes the tree still has.
    for node in ["root", "grit", "tough"] {
        allocate(&mut world, entity, node).unwrap();
    }
    let mut tree = tree();
    tree["nodes"].as_object_mut().unwrap().remove("tough");
    insert_tree(&mut world, tree);
    assert_eq!(refund(&mut world, entity, "grit"), Ok(()));
}

#[test]
fn node_lines_go_on_stats_and_abilities_under_their_source() {
    let (mut world, _) = rig();
    let entity = holder(&mut world, 9);
    for node in ["root", "spellcraft", "focus", "ember"] {
        allocate(&mut world, entity, node).unwrap();
    }
    let stats = world.get::<Stats>(entity).unwrap();
    assert_eq!(stats.get("mana"), Some(110.0), "focus's unscoped add");
    let spellcraft: Vec<(&str, Modifier)> = stats
        .lines_on("damage")
        .map(|line| (line.source(), line.modifier()))
        .collect();
    assert_eq!(spellcraft, [("passive:spellcraft", Modifier::Pct(0.4))]);
    let skill: Vec<(&str, &SkillLine)> = world
        .get::<Abilities>(entity)
        .unwrap()
        .holder_lines()
        .collect();
    assert_eq!(
        skill,
        [("passive:ember", &SkillLine::added("damage.fire", 1.0, 2.0))]
    );
    // A refund takes its node's lines off, and the rest stay.
    refund(&mut world, entity, "ember").unwrap();
    refund(&mut world, entity, "focus").unwrap();
    let stats = world.get::<Stats>(entity).unwrap();
    assert_eq!(stats.get("mana"), Some(100.0));
    assert_eq!(stats.lines_on("damage").count(), 1);
    assert_eq!(
        world
            .get::<Abilities>(entity)
            .unwrap()
            .holder_lines()
            .count(),
        0
    );
    // Another source's lines are never a node's.
    world.get_mut::<Stats>(entity).unwrap().add_line(
        "mana",
        "item:7",
        Line::new(Modifier::Add(5.0)),
    );
    allocate(&mut world, entity, "focus").unwrap();
    assert_eq!(world.get::<Stats>(entity).unwrap().get("mana"), Some(115.0));
}

#[test]
fn a_prefabs_allocation_reaches_its_health_max_in_its_first_step() {
    let (mut world, mut schedule) = rig();
    let prefab: PrefabData = serde_json::from_value(json!({
        "components": {
            "stats": { "max_health": 100 },
            "health": { "max": 100 },
            "passives": { "tree": "main", "allocated": ["root", "grit", "tough"] }
        }
    }))
    .unwrap();
    world
        .resource_mut::<PrefabRegistry>()
        .insert("knight".to_string(), prefab);
    let knight = world.spawn_prefab("knight", [0.0, 0.0]).unwrap();
    assert_eq!(world.get::<Health>(knight).unwrap().max(), 100.0);
    step(&mut world, &mut schedule);
    assert_eq!(world.get::<Health>(knight).unwrap().max(), 150.0);
    assert_eq!(
        world.get::<Stats>(knight).unwrap().get("max_health"),
        Some(150.0)
    );
    // The next step leaves it as it is.
    step(&mut world, &mut schedule);
    assert_eq!(world.get::<Health>(knight).unwrap().max(), 150.0);
    // The load checks the allocation: a node no allocated start reaches.
    let components = world.resource::<tungsten_core::ComponentRegistry>();
    let check = |value: Value| components.check_in(PASSIVES, &value, &world);
    assert!(check(json!({ "tree": "main", "allocated": ["root", "grit"] })).is_ok());
    for bad in [
        json!({ "tree": "nope" }),
        json!({ "tree": "main", "allocated": ["grit"] }),
        json!({ "tree": "main", "allocated": ["root", "nope"] }),
        json!({ "tree": "main", "allocated": ["root", "root"] }),
    ] {
        assert!(check(bad.clone()).is_err(), "{bad}");
    }
}

#[test]
fn an_allocation_between_sim_events_settles_and_marks_its_holder() {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new().build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    CountersPlugin.build(&mut schedule, &mut world);
    AbilitiesPlugin.build(&mut schedule, &mut world);
    SimPlugin::new().build(&mut schedule, &mut world);
    PassivesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let declared: StatBoundsList = serde_json::from_value(json!({
        "food": { "min": 0, "max": 1, "rate": "food_rate" },
        "food_rate": { "min": -10, "max": 10 }
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("sim", declared);
    insert_tree(
        &mut world,
        json!({
            "start": ["root"],
            "nodes": {
                "root": {},
                "frugal": { "links": ["root"], "lines": [{ "stat": "food_rate", "modifier": { "pct": -0.5 } }] }
            }
        }),
    );
    let stats = Stats::new()
        .with("food", 1.0)
        .with_bounds("food", 0.0, 1.0)
        .with("food_rate", -0.5)
        .with_bounds("food_rate", -10.0, 10.0);
    let entity = world.spawn_with((
        stats,
        SimState::new(),
        Passives::new("main").with_allocated(["root"]),
    ));
    step(&mut world, &mut schedule);
    for _ in 0..1800 {
        step(&mut world, &mut schedule);
    }
    let now = |world: &World| world.resource::<crate::sim::SimClock>().now();
    let at = now(&world);
    assert_eq!(at, HOUR / 2);
    allocate(&mut world, entity, "frugal").unwrap();
    let state = |world: &World| world.get::<SimState>(entity).unwrap().clone();
    assert_eq!(
        state(&world).pending(),
        Some(at),
        "marked at its world time"
    );
    step(&mut world, &mut schedule);
    assert_eq!(state(&world).pending(), None);
    for _ in 0..3599 {
        step(&mut world, &mut schedule);
    }
    assert_eq!(now(&world), at + HOUR);
    let food = state(&world).value("food", now(&world)).unwrap();
    assert_eq!(food, 0.5, "0.75 at the allocation, less an hour at 0.25");
}

#[test]
fn a_restore_rebuilds_from_the_data_of_the_day_without_doubling() {
    let (mut world, mut schedule) = rig();
    let entity = holder(&mut world, 9);
    name(&mut world, entity, None, "hero").unwrap();
    for node in ["root", "spellcraft", "focus", "grit"] {
        allocate(&mut world, entity, node).unwrap();
    }
    // A build on a tree the data lacks keeps its nodes, applying none.
    let ghost = world.spawn_with((Passives::new("gone").with_allocated(["root", "grit"]),));
    name(&mut world, ghost, None, "ghost").unwrap();
    step(&mut world, &mut schedule);
    let saved = capture_world(&world).unwrap();
    // The data of the day: spellcraft is gone, focus hangs off tough,
    // which is not allocated, and grit gives 20 mana.
    let mut tree = tree();
    tree["nodes"].as_object_mut().unwrap().remove("spellcraft");
    tree["nodes"]["focus"]["links"] = json!(["tough"]);
    tree["nodes"]["grit"]["lines"] = json!([{ "stat": "mana", "modifier": { "add": 20 } }]);
    insert_tree(&mut world, tree);
    let report = restore_world(&mut world, &saved, &(Loaded,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    let on = |world: &World, tree: &str| {
        world
            .query::<(Entity, &Passives)>()
            .find(|(_, passives)| passives.tree() == tree)
            .unwrap()
            .0
    };
    assert_eq!(allocated(&world, on(&world, "gone")), ["root", "grit"]);
    let restored = on(&world, "main");
    assert_eq!(allocated(&world, restored), ["root", "grit"]);
    let stats = world.get::<Stats>(restored).unwrap();
    assert_eq!(stats.get("mana"), Some(120.0), "grit's 20, focus refunded");
    assert_eq!(stats.lines_on("damage").count(), 0, "spellcraft gone");
    // Restored again on the same data, nothing doubles.
    restore_world(&mut world, &saved, &(Loaded,)).unwrap();
    let restored = on(&world, "main");
    step(&mut world, &mut schedule);
    assert_eq!(
        world.get::<Stats>(restored).unwrap().get("mana"),
        Some(120.0)
    );
}

#[test]
fn passives_round_trip_their_save() {
    let passives = Passives::new("main")
        .with_allocated(["root", "grit"])
        .with_points("passive_points");
    let saved = serde_json::to_value(&passives).unwrap();
    assert_eq!(
        saved,
        json!({ "tree": "main", "allocated": ["root", "grit"], "points": "passive_points" })
    );
    let loaded: Passives = serde_json::from_value(saved).unwrap();
    assert_eq!(loaded, passives);
    assert!(
        !loaded.applied,
        "a load puts its lines on at its first step"
    );
    assert_eq!(
        serde_json::to_value(Passives::new("main")).unwrap(),
        json!({ "tree": "main", "allocated": [] })
    );
    let (mut world, _) = rig();
    let entity = holder(&mut world, 2);
    allocate(&mut world, entity, "root").unwrap();
    assert!(world.get::<Passives>(entity).unwrap().applied);
    let rows = world.get::<Passives>(entity).unwrap().inspect_rows();
    assert_eq!(
        rows,
        [
            ("tree", "main".to_owned()),
            ("allocated", "root".to_owned()),
            ("points", "passive_points".to_owned())
        ]
    );
}
