//! Population rows as kit tests (redo 8.9's second part, §2.8).

use super::*;
use serde_json::{Value, json};
use tungsten_core::assets::room::Room;
use tungsten_core::save::{capture_world, enter_area, restore_world};
use tungsten_core::{CommandBuffer, DataRef, PrefabData, PrefabRegistry, Stage, Time, Transform};

use crate::ai::mind::Choice;
use crate::ai::smart::{Advert, SmartObject};
use crate::damage::effects::{EffectRequest, EffectsPlugin};
use crate::foundation::stats::{StatBoundsList, StatsPlugin};
use crate::foundation::tags::TagsPlugin;
use crate::react::counters::CountersPlugin;
use crate::react::cues::CuesPlugin;
use crate::sim::{ResidentsPlugin, SimPlugin, SpacesPlugin, space_of};

const HOUR: u64 = 3_600_000;

/// What a room's spawn gives its entities.
#[derive(Debug, Clone, Copy)]
struct Spawned;

/// The hamlet: three villagers of the green, at home at its cottages, on
/// the villagers' day.
fn hamlet() -> Value {
    json!({ "area": "green", "groups": [
        { "prefab": "villager", "count": 3, "home": "green.cottages", "schedule": "villager" }
    ] })
}

/// A World with tags, stats, effects, the sim clock a world minute a step
/// from 08:00, the spaces, the residents and the population; the prefab
/// `villager` (food falling 0.5 an hour, simulated), rooms `green` (its
/// `cottages` and `well`), `lane` (`post`) and `barn` (its `stalls` inside
/// the `shed`, a space whose occupants are `sheltered`, and its `yard`
/// outside), the villagers' day (the well 06:00 to 18:00 at work, the
/// cottages asleep after), the status `fever` (rising 0.25 an hour, a band
/// drawn between 0.5 and 1 granting `status.cold` and taking 1 from
/// `food_rate`) and the `populations` entries `entries`.
fn rig(entries: &[(&str, Value)]) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["status.cold", "villager"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    CountersPlugin.build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    SimPlugin::new().build(&mut schedule, &mut world);
    SpacesPlugin.build(&mut schedule, &mut world);
    ResidentsPlugin::new().build(&mut schedule, &mut world);
    PopulationPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let mut prefabs = PrefabRegistry::new();
    let villager = json!({ "tag": "villager", "components": {
        "stats": { "food": 1, "food_rate": -0.5 },
        "tags": ["villager"],
        "sim": {}
    } });
    prefabs.insert(
        "villager".to_owned(),
        serde_json::from_value::<PrefabData>(villager).unwrap(),
    );
    let shed = json!({ "tag": "shed", "components": { "space": {
        "shape": { "rect": [0, 0, 64, 64] }, "occupant_statuses": ["sheltered"]
    } } });
    prefabs.insert(
        "shed".to_owned(),
        serde_json::from_value::<PrefabData>(shed).unwrap(),
    );
    world.insert_resource(prefabs);
    let barn = json!({ "version": 1, "cell": [16, 16], "size": [8, 4],
        "objects": [{ "id": "shed", "prefab": "shed", "at": [0, 0] }],
        "places": [{ "id": "stalls", "point": [1, 1] }, { "id": "yard", "point": [6, 2] }] });
    world
        .insert_room("barn", Room::from_json(&barn.to_string()).unwrap())
        .unwrap();
    for (id, places) in [
        (
            "green",
            json!([{ "id": "cottages", "point": [2, 2] }, { "id": "well", "point": [6, 2] }]),
        ),
        ("lane", json!([{ "id": "post", "point": [3, 1] }])),
    ] {
        let room = json!({ "version": 1, "cell": [16, 16], "size": [8, 4], "places": places });
        world
            .insert_room(id, Room::from_json(&room.to_string()).unwrap())
            .unwrap();
    }
    let data = world.resource_mut::<DataRegistry>();
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": 8 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    data.insert("days", calendar);
    let needs: StatBoundsList = serde_json::from_value(json!({
        "food": { "min": 0, "max": 1, "rate": "food_rate" },
        "food_rate": { "min": -10, "max": 10 }
    }))
    .unwrap();
    data.insert("needs", needs);
    let day: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 6, "to": 18, "at": "green.well", "activity": "work" },
        { "from": 18, "to": 6, "at": "green.cottages", "activity": "sleep" }
    ] }))
    .unwrap();
    data.insert("villager", day);
    let fever: Effect = serde_json::from_value(json!({
        "intensity": { "max": 1, "rate": 0.25 },
        "bands": [{ "at": { "min": 0.5, "max": 1.0 }, "grant": ["status.cold"],
                    "lines": [{ "stat": "food_rate", "modifier": { "add": -1 } }] }]
    }))
    .unwrap();
    data.insert("fever", fever);
    let sheltered: Effect =
        serde_json::from_value(json!({ "intensity": { "max": 1, "rate": 0 } })).unwrap();
    data.insert("sheltered", sheltered);
    for (id, entry) in entries {
        let entry: PopulationEntry = serde_json::from_value(entry.clone()).unwrap();
        data.insert(*id, entry);
    }
    (world, schedule)
}

/// A frame of one fixed step: the residents' tick, the clock's step, the
/// commands flushed.
fn frame(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
    schedule.run_stage(Stage::PreUpdate, world, |_, _| {});
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

fn now(world: &World) -> u64 {
    world.resource::<SimClock>().now()
}

fn until(world: &mut World, schedule: &mut Schedule, t: u64) {
    while now(world) < t {
        frame(world, schedule);
    }
}

/// `room` spawned at `origin` and entered.
fn enter(world: &mut World, room: &str, origin: Vec2) {
    world.spawn_room(room, origin, &(Spawned,)).unwrap();
    enter_area(world, room, &(Spawned,)).unwrap();
}

/// The live members, by key.
fn members(world: &World) -> Vec<(String, Entity)> {
    let mut all: Vec<(String, Entity)> = world
        .query::<(Entity, &Member)>()
        .map(|(entity, member)| (member.key().to_owned(), entity))
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

/// The live member `key`.
fn member(world: &World, key: &str) -> Entity {
    members(world)
        .into_iter()
        .find(|(held, _)| held == key)
        .map_or_else(|| panic!("`{key}` is live"), |(_, entity)| entity)
}

fn table(world: &World) -> &Population {
    world.resource::<Population>()
}

/// Applies `fever` to `entity` at 0.2, now; its serial.
fn fever(world: &mut World, entity: Entity) -> u64 {
    EffectRequest::new(entity, DataRef::by_id("fever"))
        .with_amount(0.2)
        .apply(world);
    world
        .get::<Effects>(entity)
        .unwrap()
        .instances()
        .find(|instance| instance.effect().id() == Some("fever"))
        .unwrap()
        .serial()
}

/// What a save holds of `entity`'s simulation: its `SimState`, its effects
/// and its tags, as text.
fn held(world: &World, entity: Entity) -> (String, String, Vec<String>) {
    (
        serde_json::to_string(world.get::<SimState>(entity).unwrap()).unwrap(),
        serde_json::to_string(world.get::<Effects>(entity).unwrap()).unwrap(),
        world
            .get::<Tags>(entity)
            .unwrap()
            .iter()
            .map(str::to_owned)
            .collect(),
    )
}

#[test]
fn an_unloads_capture_holds_no_member_and_a_reload_yields_one_entity_a_row() {
    let (mut world, mut schedule) = rig(&[("hamlet", hamlet())]);
    frame(&mut world, &mut schedule);
    enter(&mut world, "green", Vec2::ZERO);
    let keys: Vec<String> = members(&world).into_iter().map(|(key, _)| key).collect();
    assert_eq!(keys, ["green.0.0", "green.0.1", "green.0.2"]);
    until(&mut world, &mut schedule, 9 * HOUR);
    world.unload_room("green").unwrap();
    assert!(members(&world).is_empty(), "taken out");
    assert_eq!(table(&world).len(), 3);
    assert_eq!(table(&world).departed("green"), Some(9 * HOUR));
    // The green's kept record holds no spawn of them: the hook took them
    // before the capture.
    let save = serde_json::to_value(capture_world(&world).unwrap()).unwrap();
    assert_eq!(save["areas"]["green"]["spawns"], json!([]));
    assert_eq!(
        save["resources"]["population"]["keys"],
        json!(["green.0.0", "green.0.1", "green.0.2"])
    );
    // Back in: one entity a row, the table empty.
    enter(&mut world, "green", Vec2::ZERO);
    let again: Vec<String> = members(&world).into_iter().map(|(key, _)| key).collect();
    assert_eq!(again, keys);
    assert!(table(&world).is_empty());
    assert_eq!(world.query::<(&Member, &SimState)>().count(), 3);
}

#[test]
fn a_promotion_restores_the_state_statuses_tags_and_activity() {
    let (mut world, mut schedule) = rig(&[("hamlet", hamlet())]);
    frame(&mut world, &mut schedule);
    enter(&mut world, "green", Vec2::ZERO);
    let first = member(&world, "green.0.0");
    // Its first activity: the block at 08:00, the well's work to 18:00.
    let made = world.get::<Member>(first).unwrap();
    assert_eq!(
        (made.activity(), made.until()),
        (Some("work"), Some(18 * HOUR))
    );
    let serial = fever(&mut world, first);
    until(&mut world, &mut schedule, 10 * HOUR);
    // Mid-use of a meal: its advert's status, bound to an hour.
    let table_object = world.spawn_with((SmartObject::new([Advert::new("meal", "eat")]),));
    let second = member(&world, "green.0.1");
    let eating = fever(&mut world, second);
    crate::sim::pass::bound_status(&mut world, second, eating, 1.0);
    let mut mind = Mind::new("villager");
    mind.run.choice = Some(Choice::advert(table_object, 0));
    mind.run.using = Some(eating);
    world.insert(second, mind);
    crate::sim::settle(&mut world, first);
    crate::sim::settle(&mut world, second);
    let before = held(&world, first);
    let drawn: Vec<(u32, f64)> = world
        .get::<SimState>(first)
        .unwrap()
        .drawn(serial)
        .collect();
    assert_eq!(drawn.len(), 1);
    let ends = world
        .get::<SimState>(second)
        .unwrap()
        .status_of(eating)
        .unwrap()
        .end;
    assert_eq!(ends, 11 * HOUR);
    world.unload_room("green").unwrap();
    enter(&mut world, "green", Vec2::ZERO);
    let first = member(&world, "green.0.0");
    assert_eq!(held(&world, first), before, "its state, serials and tags");
    let state = world.get::<SimState>(first).unwrap();
    assert_eq!(
        state.drawn(serial).collect::<Vec<_>>(),
        drawn,
        "nothing redrawn"
    );
    let made = world.get::<Member>(first).unwrap();
    assert_eq!(
        (made.activity(), made.until()),
        (Some("work"), Some(18 * HOUR))
    );
    let second = world.get::<Member>(member(&world, "green.0.1")).unwrap();
    assert_eq!(
        (second.activity(), second.until()),
        (Some("meal"), Some(11 * HOUR)),
        "the advert it used"
    );
    // At the well, its block's place in the green: (6, 2) cells, centred.
    let at = world.get::<Transform>(first).unwrap().position;
    assert_eq!(at, Vec2::new(6.0 * 16.0, 2.0 * 16.0));
}

#[test]
fn a_holder_demoted_and_promoted_mid_status_runs_on_bit_for_bit() {
    let run = |away: bool| {
        let (mut world, mut schedule) = rig(&[("hamlet", hamlet())]);
        frame(&mut world, &mut schedule);
        enter(&mut world, "green", Vec2::ZERO);
        let first = member(&world, "green.0.0");
        let serial = fever(&mut world, first);
        until(&mut world, &mut schedule, 8 * HOUR + HOUR / 2);
        if away {
            // Out before its drawn band's crossing, back after it: the
            // crossing runs at its own time once the row is promoted.
            world.unload_room("green").unwrap();
            until(&mut world, &mut schedule, 11 * HOUR);
            enter(&mut world, "green", Vec2::ZERO);
        }
        until(&mut world, &mut schedule, 13 * HOUR);
        let first = member(&world, "green.0.0");
        crate::sim::settle(&mut world, first);
        let state = world.get::<SimState>(first).unwrap();
        let level = state.drawn(serial).next().unwrap().1;
        (held(&world, first), level, state.draws())
    };
    let (stayed, level, draws) = run(false);
    assert!(
        stayed.2.contains(&"status.cold".to_owned()),
        "the band crossed"
    );
    assert!((0.5..=1.0).contains(&level));
    assert_eq!(draws, 1);
    assert_eq!(run(true), (stayed, level, draws), "bit for bit");
}

#[test]
fn a_first_load_generates_and_a_second_does_not() {
    let (mut world, mut schedule) = rig(&[("hamlet", hamlet())]);
    frame(&mut world, &mut schedule);
    assert!(!table(&world).generated("green"));
    enter(&mut world, "green", Vec2::ZERO);
    assert!(table(&world).generated("green"));
    let ids: Vec<u64> = members(&world)
        .iter()
        .map(|&(_, entity)| world.get::<Saved>(entity).unwrap().id().0)
        .collect();
    world.unload_room("green").unwrap();
    enter(&mut world, "green", Vec2::ZERO);
    assert_eq!(members(&world).len(), 3, "promoted, not made again");
    let again: Vec<u64> = members(&world)
        .iter()
        .map(|&(_, entity)| world.get::<Saved>(entity).unwrap().id().0)
        .collect();
    assert!(again.iter().all(|id| !ids.contains(id)), "new spawns");
    // A fresh villager's seed is its first save ID, kept across its rows.
    let seeds: Vec<u64> = members(&world)
        .iter()
        .map(|&(_, entity)| world.get::<SimState>(entity).unwrap().seed())
        .collect();
    assert_eq!(seeds, ids);
}

#[test]
fn a_never_loaded_area_holds_none() {
    let lane = json!({ "area": "lane", "groups": [
        { "prefab": "villager", "count": 2, "home": "lane.post" }
    ] });
    let (mut world, mut schedule) = rig(&[("hamlet", hamlet()), ("lane_folk", lane)]);
    frame(&mut world, &mut schedule);
    enter(&mut world, "green", Vec2::ZERO);
    world.unload_room("green").unwrap();
    assert!(!table(&world).generated("lane"));
    assert!(table(&world).keys().all(|key| key.starts_with("green.")));
    assert_eq!(table(&world).len(), 3);
    // Its first load makes its two, at the post with no schedule.
    enter(&mut world, "lane", Vec2::new(0.0, 128.0));
    let lane: Vec<(String, Entity)> = members(&world);
    assert_eq!(lane.len(), 2);
    let at = world.get::<Transform>(lane[0].1).unwrap().position;
    assert_eq!(at, Vec2::new(3.0 * 16.0, 128.0 + 16.0));
    assert_eq!(world.get::<Member>(lane[0].1).unwrap().activity(), None);
}

#[test]
fn keys_are_unique() {
    let more = json!({ "area": "green", "groups": [
        { "prefab": "villager", "count": 2, "home": "green.well" },
        { "prefab": "villager", "count": 1, "home": "green.cottages" }
    ] });
    let (mut world, mut schedule) = rig(&[("hamlet", hamlet()), ("hamlet_more", more)]);
    frame(&mut world, &mut schedule);
    enter(&mut world, "green", Vec2::ZERO);
    world.unload_room("green").unwrap();
    let keys: Vec<&str> = table(&world).keys().collect();
    assert_eq!(
        keys,
        [
            "green.0.0",
            "green.0.1",
            "green.0.2",
            "green.1.0",
            "green.1.1",
            "green.2.0"
        ]
    );
    // A save naming a key twice is refused.
    let mut save = serde_json::to_value(table(&world)).unwrap();
    save["keys"][1] = json!("green.0.0");
    let err = serde_json::from_value::<Population>(save).unwrap_err();
    assert!(err.to_string().contains("twice"), "{err}");
}

#[test]
fn twenty_thousand_rows_capture_and_load_bit_for_bit() {
    let (mut world, mut schedule) = rig(&[("hamlet", hamlet())]);
    frame(&mut world, &mut schedule);
    enter(&mut world, "green", Vec2::ZERO);
    let first = member(&world, "green.0.0");
    fever(&mut world, first);
    until(&mut world, &mut schedule, 9 * HOUR);
    world.unload_room("green").unwrap();
    let mut rows = world.resource_mut::<Population>().take_area("green");
    let template = rows.remove(0);
    assert!(
        template
            .kept
            .as_ref()
            .is_some_and(|kept| kept.sim.is_some())
    );
    let population = world.resource_mut::<Population>();
    for n in 0..20_000 {
        let mut row = template.clone();
        row.key = format!("green.0.{n}");
        population.push(row);
    }
    let text = serde_json::to_string(table(&world)).unwrap();
    let save = capture_world(&world).unwrap();
    let (mut loaded, _) = rig(&[("hamlet", hamlet())]);
    restore_world(&mut loaded, &save, &(Spawned,)).unwrap();
    assert_eq!(table(&loaded).len(), 20_000);
    assert_eq!(serde_json::to_string(table(&loaded)).unwrap(), text);
}

#[test]
fn a_hundred_thousand_rows_and_their_bytes_a_row() {
    let crowd = json!({ "area": "green", "groups": [
        { "prefab": "villager", "count": 100_000, "home": "green.cottages", "schedule": "villager" }
    ] });
    let (mut world, mut schedule) = rig(&[("crowd", crowd)]);
    frame(&mut world, &mut schedule);
    let at = now(&world);
    generate(&mut world, "green", at);
    let rows = table(&world).len();
    assert_eq!(rows, 100_000);
    let a_row = table(&world).bytes() as f64 / rows as f64;
    eprintln!("population: {rows} rows, {a_row:.1} bytes a row");
    assert!(a_row < 200.0, "{a_row} bytes a row");
}

#[test]
fn an_unknown_prefab_is_warned_once_and_skipped() {
    let (mut world, mut schedule) = rig(&[("hamlet", hamlet())]);
    // Inserted past the load's check, as a reload that dropped its prefab.
    let ghosts: PopulationEntry = serde_json::from_value(json!({ "area": "green", "groups": [
        { "prefab": "ghost", "count": 2, "home": "green.well" }
    ] }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("ghosts", ghosts);
    frame(&mut world, &mut schedule);
    enter(&mut world, "green", Vec2::ZERO);
    assert_eq!(members(&world).len(), 3, "the villagers come");
    // The ghosts' entry sorts first: theirs is group 0.
    let ghosts: Vec<&str> = table(&world).keys().collect();
    assert_eq!(ghosts, ["green.0.0", "green.0.1"], "the ghosts' rows stay");
    world.unload_room("green").unwrap();
    enter(&mut world, "green", Vec2::ZERO);
    assert_eq!(table(&world).len(), 2);
    let warned: Vec<&String> = table(&world).warned.iter().collect();
    assert_eq!(warned, ["ghost"], "once");
}

#[test]
fn an_entry_is_checked_at_its_load() {
    let (world, _) = rig(&[]);
    for (entry, field) in [
        (
            json!({ "area": "green", "groups": [{ "prefab": "ghost", "count": 1, "home": "green.well" }] }),
            "groups.0.prefab",
        ),
        (
            json!({ "area": "green", "groups": [{ "prefab": "villager", "count": 1, "home": "green.pond" }] }),
            "groups.0.home",
        ),
        (
            json!({ "area": "green", "groups": [{ "prefab": "villager", "count": 1, "home": "green.well", "schedule": "nobody" }] }),
            "groups.0.schedule",
        ),
    ] {
        let entry: PopulationEntry = serde_json::from_value(entry).unwrap();
        assert_eq!(check_entry(&entry, &world).unwrap_err().field, field);
    }
    for form in [
        json!({ "area": "green", "groups": [] }),
        json!({ "area": "green", "groups": [{ "prefab": "villager", "count": 0, "home": "green.well" }] }),
        json!({ "area": "green", "groups": [{ "prefab": "villager", "count": 100_001, "home": "green.well" }] }),
        json!({ "area": "green", "groups": [{ "prefab": "villager", "count": 1, "home": "lane.post" }] }),
        json!({ "area": "green", "groups": [{ "prefab": "villager", "count": 1, "home": "well" }] }),
        json!({ "area": "green.x", "groups": [{ "prefab": "villager", "count": 1, "home": "green.well" }] }),
    ] {
        assert!(
            serde_json::from_value::<PopulationEntry>(form.clone()).is_err(),
            "{form}"
        );
    }
}

#[test]
fn a_restore_keeps_the_live_member_and_its_schedule() {
    let (mut a, mut schedule) = rig(&[("hamlet", hamlet())]);
    frame(&mut a, &mut schedule);
    enter(&mut a, "green", Vec2::ZERO);
    let live = serde_json::to_value(capture_world(&a).unwrap()).unwrap();
    a.unload_room("green").unwrap();
    let rows = serde_json::to_value(capture_world(&a).unwrap()).unwrap();
    // A save with the villagers both live in the green and rows.
    let mut both = live;
    both["resources"]["population"] = rows["resources"]["population"].clone();
    let both: tungsten_core::save::WorldSave = serde_json::from_value(both).unwrap();
    let (mut b, mut schedule) = rig(&[("hamlet", hamlet())]);
    frame(&mut b, &mut schedule);
    // Its own first load makes none: the save's members come back.
    b.resource_mut::<Population>()
        .generated
        .insert("green".to_owned());
    enter(&mut b, "green", Vec2::ZERO);
    restore_world(&mut b, &both, &(Spawned,)).unwrap();
    assert_eq!(members(&b).len(), 3, "the live ones stay");
    assert!(table(&b).is_empty());
    assert!(table(&b).generated("green"));
    // A save holds no mind: a member's follows its group's schedule again.
    let first = member(&b, "green.0.0");
    b.insert(first, Mind::new("villager"));
    on_restored(&mut b);
    assert_eq!(b.get::<Mind>(first).unwrap().schedule(), Some("villager"));
}

#[test]
fn a_member_keeps_its_space_and_its_occupant_status_once() {
    let barn = json!({ "area": "barn", "groups": [
        { "prefab": "villager", "count": 1, "home": "barn.stalls", "schedule": "barn_day" }
    ] });
    let (mut world, mut schedule) = rig(&[("barn", barn)]);
    let day: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 6, "to": 9, "at": "barn.stalls", "activity": "rest" },
        { "from": 9, "to": 18, "at": "barn.yard", "activity": "work" }
    ] }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("barn_day", day);
    let sheltered = |world: &World, entity: Entity| {
        world
            .get::<Effects>(entity)
            .unwrap()
            .instances()
            .filter(|instance| instance.effect().id() == Some("sheltered"))
            .count()
    };
    let shed = |world: &World| {
        world
            .resource::<tungsten_core::save::SaveState>()
            .named_entity(tungsten_core::SaveId::authored("barn.shed"))
            .unwrap()
    };
    frame(&mut world, &mut schedule);
    enter(&mut world, "barn", Vec2::ZERO);
    frame(&mut world, &mut schedule);
    let first = member(&world, "barn.0.0");
    assert_eq!(space_of(&world, first), Some(shed(&world)), "in the shed");
    assert_eq!(sheltered(&world, first), 1);
    // Out and back in the shed's block: its shed found again, its status
    // kept, not applied twice.
    until(&mut world, &mut schedule, 8 * HOUR + 10 * 60_000);
    world.unload_room("barn").unwrap();
    until(&mut world, &mut schedule, 8 * HOUR + 20 * 60_000);
    enter(&mut world, "barn", Vec2::ZERO);
    let again = member(&world, "barn.0.0");
    assert_eq!(space_of(&world, again), Some(shed(&world)));
    frame(&mut world, &mut schedule);
    assert_eq!(sheltered(&world, again), 1, "once");
    // Back at 09:30, its block names the yard outside: it leaves the shed,
    // its status ended.
    world.unload_room("barn").unwrap();
    until(&mut world, &mut schedule, 9 * HOUR + 30 * 60_000);
    enter(&mut world, "barn", Vec2::ZERO);
    let out = member(&world, "barn.0.0");
    frame(&mut world, &mut schedule);
    assert_ne!(space_of(&world, out), Some(shed(&world)));
    assert_eq!(sheltered(&world, out), 0, "ended on leaving");
}

#[test]
#[ignore = "kit-debug-pass E4"]
fn a_member_demoted_in_a_space_keeps_its_plain_occupant_status() {
    // A fold whose cote's occupants take a plain status, no sim status: the
    // spaces tests' own `in_enclosed`.
    let fold = json!({ "area": "fold", "groups": [
        { "prefab": "villager", "count": 1, "home": "fold.pens" }
    ] });
    let (mut world, mut schedule) = rig(&[("fold", fold)]);
    let in_enclosed: Effect = serde_json::from_value(json!({ "grant": ["in.enclosed"] })).unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("in_enclosed", in_enclosed);
    let cote = json!({ "tag": "cote", "components": { "space": {
        "shape": { "rect": [0, 0, 64, 64] }, "occupant_statuses": ["in_enclosed"]
    } } });
    world.resource_mut::<PrefabRegistry>().insert(
        "cote".to_owned(),
        serde_json::from_value::<PrefabData>(cote).unwrap(),
    );
    let room = json!({ "version": 1, "cell": [16, 16], "size": [8, 4],
        "objects": [{ "id": "cote", "prefab": "cote", "at": [0, 0] }],
        "places": [{ "id": "pens", "point": [1, 1] }] });
    world
        .insert_room("fold", Room::from_json(&room.to_string()).unwrap())
        .unwrap();
    let enclosed = |world: &World, entity: Entity| {
        world.get::<Effects>(entity).map_or(0, |effects| {
            effects
                .instances()
                .filter(|instance| instance.effect().id() == Some("in_enclosed"))
                .count()
        })
    };
    let cote = |world: &World| {
        world
            .resource::<tungsten_core::save::SaveState>()
            .named_entity(tungsten_core::SaveId::authored("fold.cote"))
            .unwrap()
    };
    frame(&mut world, &mut schedule);
    enter(&mut world, "fold", Vec2::ZERO);
    frame(&mut world, &mut schedule);
    let first = member(&world, "fold.0.0");
    assert_eq!(space_of(&world, first), Some(cote(&world)), "in the cote");
    assert_eq!(enclosed(&world, first), 1);
    assert!(world.get::<Tags>(first).unwrap().has("in.enclosed"));
    // Out and back at its home in the cote: its cote found again, and the
    // cote's status on it, as on any holder inside.
    until(&mut world, &mut schedule, 8 * HOUR + 10 * 60_000);
    world.unload_room("fold").unwrap();
    until(&mut world, &mut schedule, 8 * HOUR + 20 * 60_000);
    enter(&mut world, "fold", Vec2::ZERO);
    let again = member(&world, "fold.0.0");
    assert_eq!(space_of(&world, again), Some(cote(&world)));
    frame(&mut world, &mut schedule);
    assert_eq!(space_of(&world, again), Some(cote(&world)));
    assert_eq!(
        enclosed(&world, again),
        1,
        "an occupant status it holds is neither lost nor applied twice"
    );
    assert!(world.get::<Tags>(again).unwrap().has("in.enclosed"));
}

#[test]
#[ignore = "kit-debug-pass E5"]
fn a_promoted_members_sited_status_keeps_its_site() {
    use crate::damage::effects::{end_effect_serial, impairment};
    use crate::sim::body::{BodyPlan, BodyPlugin, capacity, site_index};
    // A limper of the green: a villager with a body and a `moving` its
    // foot shares in, and a sprain, a sim status with a line that impairs
    // its site.
    let limpers = json!({ "area": "green", "groups": [
        { "prefab": "limper", "count": 1, "home": "green.cottages" }
    ] });
    let (mut world, mut schedule) = rig(&[("limpers", limpers)]);
    BodyPlugin.build(&mut schedule, &mut world);
    let limper = json!({ "tag": "limper", "components": {
        "stats": { "food": 1, "food_rate": -0.5, "moving": 1 },
        "tags": ["villager"],
        "body": { "plan": "biped" },
        "sim": {}
    } });
    world.resource_mut::<PrefabRegistry>().insert(
        "limper".to_owned(),
        serde_json::from_value::<PrefabData>(limper).unwrap(),
    );
    let plan: BodyPlan = serde_json::from_value(json!({ "sites": {
        "torso": { "cover": 0.9 },
        "foot.left": { "cover": 0.1, "capacity": { "moving": 0.25 } }
    } }))
    .unwrap();
    let capacities: StatBoundsList = serde_json::from_value(json!({
        "moving": { "min": 0, "max": 1, "from": { "capacity": "moving" } }
    }))
    .unwrap();
    let sprain: Effect = serde_json::from_value(json!({
        "intensity": { "max": 1, "rate": 0 }, "impair": 1,
        "modifiers": [{ "stat": "food_rate", "modifier": { "add": -0.25 } }]
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("biped", plan);
    data.insert("capacities", capacities);
    data.insert("sprain", sprain);
    frame(&mut world, &mut schedule);
    enter(&mut world, "green", Vec2::ZERO);
    let first = member(&world, "green.0.0");
    let foot = site_index(&world, first, "foot.left");
    assert_ne!(foot, 0, "the plan has the site");
    EffectRequest::new(first, DataRef::by_id("sprain"))
        .at_site_index(foot)
        .apply(&mut world);
    let serial = world
        .get::<Effects>(first)
        .unwrap()
        .instances()
        .find(|instance| instance.effect().id() == Some("sprain"))
        .unwrap()
        .serial();
    frame(&mut world, &mut schedule);
    // What `from: { "capacity": "moving" }` reads, to a millionth.
    let moving = |world: &World, entity: Entity| {
        let now = capacity(world, entity, "moving", |serial| {
            impairment(world, entity, serial)
        });
        (now * 1e6).round() / 1e6
    };
    let lines = |world: &World, entity: Entity| -> Vec<String> {
        world
            .get::<Stats>(entity)
            .unwrap()
            .lines_on("food_rate")
            .map(|line| line.source().to_owned())
            .collect()
    };
    let sited = [format!("effect#{serial}@foot.left")];
    assert_eq!(moving(&world, first), 0.75, "the foot's share lost");
    assert_eq!(lines(&world, first), sited);
    // Out and back: the sprain still sits at its foot, and its end takes
    // its line.
    until(&mut world, &mut schedule, 9 * HOUR);
    world.unload_room("green").unwrap();
    enter(&mut world, "green", Vec2::ZERO);
    let again = member(&world, "green.0.0");
    assert_eq!(lines(&world, again), sited, "its line and serial kept");
    let back = moving(&world, again);
    assert!(end_effect_serial(&mut world, again, serial), "there to end");
    assert_eq!(
        (back, lines(&world, again)),
        (0.75, Vec::new()),
        "the row keeps the sprain's site: its capacity lost, its line gone at its end"
    );
}

#[test]
#[ignore = "kit-debug-pass E9"]
fn a_first_loads_rows_take_their_block_on_the_worlds_calendar_before_the_first_step() {
    // A 20-hour day starting on day 2 at 08:00, world hour 28, and the
    // green loaded before the clock's first step.
    let (mut world, _) = rig(&[("hamlet", hamlet())]);
    let short: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 3600, "hours_per_day": 20, "start": { "day": 2, "hour": 8 },
        "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("days", short);
    enter(&mut world, "green", Vec2::ZERO);
    let made = world.get::<Member>(member(&world, "green.0.0")).unwrap();
    // The block at 08:00: the well's work to 18:00 of day 2, hour 38.
    assert_eq!(
        (made.activity(), made.until()),
        (Some("work"), Some(38 * HOUR)),
        "its block at 08:00 of the calendar the World will run on"
    );
}
