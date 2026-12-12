//! The kit's saved components, references and resources through a capture
//! and a restore into another World.

use std::collections::BTreeSet;

use glam::Vec2;
use serde_json::{Value, json};
use tungsten_core::physics::Position;
use tungsten_core::save::{
    self, SaveId, SaveRegistry, SaveState, WorldSave, capture_world, enter_area, restore_world,
};
use tungsten_core::{
    CommandBuffer, DataRef, DataRegistry, Entity, PrefabRegistry, Schedule, Stage, Tag, Time,
    Transform, World,
};

use super::*;
use crate::{
    Ability, ContactDamage, ContactTouch, Counters, Curve, DamageRequest, Effect, EffectRequest,
    Effects, Flags, HealRequest, Health, HitShape, Hitbox, KitDescriptions, KitPlugins, KitRng,
    Lifetime, Modifier, Quest, Source, SpawnChildren, Spawner, Stats, TagsPlugin,
};

const DT: f32 = 1.0 / 60.0;

/// What a restored spawn takes, as a state's marker.
#[derive(Debug, Clone, Copy)]
struct Probe;

/// A World with every kit and sim plugin built, the tags the samples name
/// declared, a clock, a command buffer, and the prefabs and data the
/// samples name.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(PrefabRegistry::new());
    let mut schedule = Schedule::new();
    KitPlugins::set()
        .without::<TagsPlugin>()
        .with(TagsPlugin::new().with_tags([
            "team.player",
            "damage.fire",
            "door.locked",
            "casting",
            "item.log",
        ]))
        .build(&mut schedule, &mut world);
    crate::sim::SimPlugins::set().build(&mut schedule, &mut world);
    crate::build::BuildPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    for (id, value) in [
        ("slime", json!({ "tag": "slime" })),
        ("glow", json!({ "tag": "glow" })),
        ("bolt", json!({ "tag": "bolt" })),
        (
            "villager_near",
            json!({ "components": { "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [6, 6] } } } }),
        ),
    ] {
        prefab(&mut world, id, value);
    }
    if !world.has_resource::<DataRegistry>() {
        world.insert_resource(DataRegistry::new());
    }
    let data = world.resource_mut::<DataRegistry>();
    data.insert(
        "humanoid",
        serde_json::from_value::<crate::sim::BodyPlan>(
            json!({ "sites": { "torso": { "cover": 1 } } }),
        )
        .unwrap(),
    );
    data.insert("wand", Ability::new());
    data.insert("regen", Effect::new().with_duration(2.0));
    data.insert("hero_xp", Curve::new([(1.0, 0.0), (2.0, 10.0)]));
    data.insert(
        "oil_flask",
        serde_json::from_value::<crate::ItemBase>(
            json!({ "name": "Oil Flask", "icon": "flask", "stack": 5 }),
        )
        .unwrap(),
    );
    data.insert(
        "lamplight",
        serde_json::from_value::<Quest>(
            json!({ "title": "Lamplight", "start": "light", "stages": { "light": { "journal": "Light it." } } }),
        )
        .unwrap(),
    );
    data.insert(
        "talents",
        serde_json::from_value::<crate::build::PassiveTree>(
            json!({ "start": ["root"], "nodes": { "root": {} } }),
        )
        .unwrap(),
    );
    data.insert(
        "rare",
        serde_json::from_value::<crate::build::MonsterRarityEntry>(
            json!({ "weight": 8, "counts": [[2, 1]] }),
        )
        .unwrap(),
    );
    (world, schedule)
}

fn prefab(world: &mut World, id: &str, value: Value) {
    world
        .resource_mut::<PrefabRegistry>()
        .insert(id.to_owned(), serde_json::from_value(value).unwrap());
}

/// One fixed step, its commands flushed and its events rotated.
fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    flush(world);
    world.flush_events();
}

fn flush(world: &mut World) {
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

/// Spawns `count` entities and despawns two in three, so later spawns take
/// other indices.
fn churn(world: &mut World, count: usize) {
    let spawned: Vec<Entity> = (0..count).map(|_| world.spawn()).collect();
    for (index, entity) in spawned.into_iter().enumerate() {
        if index % 3 != 1 {
            world.despawn(entity);
        }
    }
}

fn named(world: &mut World, entity: Entity, area: Option<&str>, name: &str) -> Entity {
    save::name(world, entity, area, name).unwrap();
    entity
}

fn entity_named(world: &World, name: &str) -> Entity {
    world
        .resource::<SaveState>()
        .named_entity(SaveId::authored(name))
        .unwrap()
}

fn id_of(world: &World, entity: Entity) -> Option<SaveId> {
    world.get::<save::Saved>(entity).map(save::Saved::id)
}

fn text(save: &WorldSave) -> String {
    serde_json::to_string(save).unwrap()
}

fn restore(world: &mut World, save: &WorldSave) {
    let report = restore_world(world, save, &(Probe,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
}

fn tagged(world: &World, tag: &str) -> usize {
    world.query::<&Tag>().filter(|t| t.name == tag).count()
}

/// The described components the registry saves, by name.
fn saved_described(world: &World) -> Vec<&'static str> {
    let registry = world.resource::<SaveRegistry>();
    let saved: BTreeSet<&str> = registry.component_names().collect();
    world
        .resource::<KitDescriptions>()
        .iter()
        .map(crate::ComponentDescription::name)
        .filter(|name| saved.contains(name))
        .collect()
}

/// A prefab per saved described component, holding its sample.
fn probes(world: &mut World) -> Vec<&'static str> {
    let names = saved_described(world);
    for name in &names {
        let sample = world
            .resource::<KitDescriptions>()
            .get(name)
            .and_then(crate::ComponentDescription::sample_json)
            .unwrap();
        let sample: Value = serde_json::from_str(sample).unwrap();
        prefab(
            world,
            &format!("probe_{name}"),
            json!({ "components": { *name: sample } }),
        );
    }
    names
}

#[test]
fn each_saved_kit_component_round_trips_through_a_capture() {
    let (mut a, mut schedule) = rig();
    let names = probes(&mut a);
    assert_eq!(
        names.len() + UNSAVED_COMPONENTS.len(),
        a.resource::<KitDescriptions>().iter().count()
    );
    let source = a.spawn_with((Transform::from_position(Vec2::ZERO),));
    named(&mut a, source, None, "source");
    for name in &names {
        let prepared = a
            .prepare_prefab(&format!("probe_{name}"), [8.0, 8.0])
            .unwrap_or_else(|err| panic!("{name}: {err}"));
        a.resource_mut::<CommandBuffer>()
            .spawn_prefab_from(source, prepared);
    }
    flush(&mut a);
    // Six steps move each clock, timer and phase off its spawn's.
    for _ in 0..6 {
        step(&mut a, &mut schedule);
    }
    let saved = capture_world(&a).unwrap();
    let spawns = serde_json::to_value(&saved).unwrap()["global"]["spawns"].clone();
    for name in &names {
        assert!(
            spawns
                .as_array()
                .unwrap()
                .iter()
                .any(|spawn| spawn["components"].get(*name).is_some()),
            "{name} is in the save"
        );
    }

    let (mut b, _) = rig();
    probes(&mut b);
    churn(&mut b, 40);
    let source = b.spawn_with((Transform::from_position(Vec2::ZERO),));
    named(&mut b, source, None, "source");
    restore(&mut b, &saved);
    assert_eq!(
        text(&capture_world(&b).unwrap()),
        text(&saved),
        "every saved component as it was"
    );
}

/// A World of the probes, `each` spawns of every one from a named source,
/// stepped six times and captured.
fn probed(each: usize) -> (WorldSave, Vec<&'static str>) {
    let (mut world, mut schedule) = rig();
    let names = probes(&mut world);
    let source = world.spawn_with((Transform::from_position(Vec2::ZERO),));
    named(&mut world, source, None, "source");
    for name in &names {
        for _ in 0..each {
            let prepared = world
                .prepare_prefab(&format!("probe_{name}"), [8.0, 8.0])
                .unwrap_or_else(|err| panic!("{name}: {err}"));
            world
                .resource_mut::<CommandBuffer>()
                .spawn_prefab_from(source, prepared);
        }
    }
    flush(&mut world);
    for _ in 0..6 {
        step(&mut world, &mut schedule);
    }
    (capture_world(&world).unwrap(), names)
}

#[test]
fn sixteen_spawns_of_a_probe_are_a_table_of_its_record() {
    // Sixteen spawns of each probe prefab: a table a prefab (save format
    // 2), whose rows expand to the record one spawn of it saves.
    let (one, names) = probed(1);
    let one = serde_json::to_value(&one).unwrap()["global"]["spawns"].clone();
    let record_of = |prefab: &str| -> &Value {
        let mut records = one.as_array().unwrap().iter();
        records
            .find(|record| record["prefab"] == json!(prefab))
            .unwrap_or_else(|| panic!("{prefab}: no record of one spawn"))
    };
    let (saved, _) = probed(16);
    let mut held = serde_json::to_value(&saved).unwrap();
    assert_eq!(held["format"], json!(2));
    for name in &names {
        let prefab = format!("probe_{name}");
        let of_it: Vec<&Value> = held["global"]["spawns"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|spawn| spawn["prefab"] == json!(prefab))
            .collect();
        assert_eq!(of_it.len(), 1, "{name}: one table");
        assert_eq!(
            of_it[0]["rows"].as_array().map(Vec::len),
            Some(16),
            "{name}: sixteen rows"
        );
        assert!(of_it[0]["columns"].get(*name).is_some(), "{name}: a column");
    }
    save::expand_tables(&mut held).unwrap();
    let expanded = held["global"]["spawns"].as_array().unwrap();
    assert_eq!(expanded.len(), 16 * names.len());
    // A sim holder's seed is its save ID, which its keyed draws read, so it
    // is the one field a row and the lone spawn's record hold apart.
    let keyed = |record: &Value| -> Value {
        let mut components = record["components"].clone();
        if let Some(sim) = components.get_mut("sim") {
            assert_eq!(sim["seed"], record["id"], "a holder's seed is its save ID");
            sim["seed"] = Value::Null;
        }
        components
    };
    // A reference to a run's spawn names its save ID, which the two worlds'
    // spawn orders set apart (a sim holder's space, the outdoors spawned
    // after the probes), so it reads as the prefab of the spawn it names.
    let refs_of = |record: &Value, spawns: &[Value]| -> Value {
        let mut refs = record.get("refs").cloned().unwrap_or(Value::Null);
        for fields in refs
            .as_object_mut()
            .into_iter()
            .flat_map(|map| map.values_mut())
        {
            for ids in fields.as_object_mut().unwrap().values_mut() {
                for id in ids.as_array_mut().unwrap() {
                    if let Some(spawn) = spawns.iter().find(|spawn| spawn["id"] == *id) {
                        *id = json!({ "prefab": spawn["prefab"] });
                    }
                }
            }
        }
        refs
    };
    let lone_spawns = one.as_array().unwrap().clone();
    for record in expanded {
        let prefab = record["prefab"].as_str().unwrap();
        let alone = record_of(prefab);
        assert_eq!(keyed(record), keyed(alone), "{prefab}");
        assert_eq!(
            refs_of(record, expanded),
            refs_of(alone, &lone_spawns),
            "{prefab}"
        );
    }

    // And the tables restore: a World with other allocations captures the
    // same save.
    let (mut b, _) = rig();
    probes(&mut b);
    churn(&mut b, 40);
    let source = b.spawn_with((Transform::from_position(Vec2::ZERO),));
    named(&mut b, source, None, "source");
    restore(&mut b, &saved);
    assert_eq!(text(&capture_world(&b).unwrap()), text(&saved));
}

#[test]
fn a_lifetime_and_a_spawner_keep_their_time() {
    let level = |world: &mut World| -> (Entity, Entity) {
        let candle = world.spawn_with((Lifetime::new(1.0),));
        let nest = world.spawn_with((
            Position(Vec2::ZERO),
            Spawner::new("slime", 0.25).with_count(3),
        ));
        (
            named(world, candle, None, "candle"),
            named(world, nest, None, "nest"),
        )
    };
    let (mut a, mut schedule_a) = rig();
    let (candle_a, nest_a) = level(&mut a);
    for _ in 0..18 {
        step(&mut a, &mut schedule_a);
    }
    assert_eq!(tagged(&a, "slime"), 1);
    let saved = capture_world(&a).unwrap();

    let (mut b, mut schedule_b) = rig();
    churn(&mut b, 30);
    let (candle_b, nest_b) = level(&mut b);
    restore(&mut b, &saved);
    let lifetime = |world: &World, candle| world.get::<Lifetime>(candle).unwrap().timer().elapsed();
    assert_eq!(lifetime(&b, candle_b), lifetime(&a, candle_a));
    let spawner = |world: &World, nest| {
        let spawner = world.get::<Spawner>(nest).unwrap();
        (spawner.timer().elapsed(), spawner.remaining())
    };
    assert_eq!(spawner(&b, nest_b), spawner(&a, nest_a));
    assert_eq!(spawner(&b, nest_b).1, Some(2));
    assert_eq!(tagged(&b, "slime"), 1, "the spawned slime came back");

    for frame in 0..60 {
        step(&mut a, &mut schedule_a);
        step(&mut b, &mut schedule_b);
        assert_eq!(
            (a.is_alive(candle_a), tagged(&a, "slime")),
            (b.is_alive(candle_b), tagged(&b, "slime")),
            "frame {frame}"
        );
    }
    assert!(!b.is_alive(candle_b));
    assert_eq!(tagged(&b, "slime"), 3);
}

/// A mage, a golem, a sword, spikes and a hero, all named.
fn cast(world: &mut World) -> [Entity; 5] {
    let mage = world.spawn_with((Transform::from_position(Vec2::ZERO),));
    let golem = world.spawn_with((Health::new(10.0),));
    let sword = world.spawn_with((Hitbox::new(HitShape::circle(4.0), 1.0),));
    let spikes = world.spawn_with((ContactDamage::new(1.0).with_interval(0.5),));
    let hero = world.spawn_with((Health::new(10.0),));
    [
        named(world, mage, None, "mage"),
        named(world, golem, None, "golem"),
        named(world, sword, None, "sword"),
        named(world, spikes, None, "spikes"),
        named(world, hero, None, "hero"),
    ]
}

#[test]
fn references_come_back_by_save_id() {
    let (mut a, _) = rig();
    let [mage, golem, sword, spikes, hero] = cast(&mut a);
    let burn = DataRef::inline(
        Effect::new()
            .with_duration(4.0)
            .with_period(0.5)
            .with_damage(1.0),
    );
    EffectRequest::new(golem, burn)
        .with_source(mage)
        .apply(&mut a);
    a.get_mut::<Hitbox>(sword).unwrap().set_hit_targets([golem]);
    a.get_mut::<ContactDamage>(spikes)
        .unwrap()
        .set_touches([ContactTouch::new(hero, 0.25, 0.0)]);
    let bolt = a.prepare_prefab("bolt", [0.0, 0.0]).unwrap();
    a.resource_mut::<CommandBuffer>()
        .spawn_prefab_from(mage, bolt);
    flush(&mut a);
    let saved = capture_world(&a).unwrap();
    assert_eq!(saved.dropped_refs(), 0);

    let (mut b, _) = rig();
    churn(&mut b, 50);
    let [mage, golem, sword, spikes, hero] = cast(&mut b);
    restore(&mut b, &saved);
    let instance = b
        .get::<Effects>(golem)
        .unwrap()
        .instances()
        .next()
        .unwrap()
        .clone();
    assert_eq!(instance.source(), Some(mage), "an effect's source");
    assert_eq!(
        b.get::<Hitbox>(sword).unwrap().hit_targets(),
        [golem],
        "a hitbox's targets"
    );
    let touch = b
        .get::<ContactDamage>(spikes)
        .unwrap()
        .touches()
        .next()
        .unwrap();
    assert_eq!(
        (touch.target(), touch.since_hit(), touch.since_met()),
        (hero, 0.25, 0.0),
        "a contact's touch with its times"
    );
    let bolt = b
        .query::<(Entity, &Tag)>()
        .find(|(_, tag)| tag.name == "bolt")
        .unwrap()
        .0;
    assert_eq!(b.get::<Source>(bolt).unwrap().entity(), mage, "a `Source`");
    assert_eq!(id_of(&b, mage), Some(SaveId::authored("mage")));
}

#[test]
fn kit_resources_restore_whole() {
    let (mut a, _) = rig();
    for _ in 0..5 {
        a.resource_mut::<KitRng>().next_u32();
    }
    a.resource_mut::<Counters>().add("coins", 7);
    a.resource_mut::<Flags>().set("door.locked", true);
    let saved = capture_world(&a).unwrap();

    let (mut b, _) = rig();
    restore(&mut b, &saved);
    assert_eq!(b.resource::<KitRng>(), a.resource::<KitRng>());
    assert_eq!(b.resource::<Counters>(), a.resource::<Counters>());
    assert_eq!(b.resource::<Flags>(), a.resource::<Flags>());
    assert_eq!(
        b.resource_mut::<KitRng>().next_u32(),
        a.resource_mut::<KitRng>().next_u32(),
        "the stream continues"
    );
}

#[test]
fn queued_damage_heal_and_effect_requests_resolve_once_after_a_load() {
    let level = |world: &mut World| -> (Entity, Entity) {
        let golem = world.spawn_with((Health::new(10.0),));
        let hero = world.spawn();
        (
            named(world, golem, None, "golem"),
            named(world, hero, None, "hero"),
        )
    };
    let (mut a, mut schedule_a) = rig();
    let (golem, hero) = level(&mut a);
    step(&mut a, &mut schedule_a);
    // Queued after the step's resolve, as a cue queues them in `React`.
    assert!(
        DamageRequest::new(golem, 3.0)
            .with_source(hero)
            .queue(&mut a)
    );
    assert!(HealRequest::new(golem, 1.0).queue(&mut a));
    let chill = DataRef::inline(Effect::new().with_duration(2.0));
    assert!(
        EffectRequest::new(golem, chill)
            .with_source(hero)
            .queue(&mut a)
    );
    let saved = capture_world(&a).unwrap();

    let (mut b, mut schedule_b) = rig();
    churn(&mut b, 25);
    let (golem_b, _) = level(&mut b);
    restore(&mut b, &saved);
    let state = |world: &World, golem| {
        let effects = world
            .get::<Effects>(golem)
            .map_or(0, |e| e.instances().count());
        (world.get::<Health>(golem).unwrap().current(), effects)
    };
    for (world, schedule, golem) in [
        (&mut a, &mut schedule_a, golem),
        (&mut b, &mut schedule_b, golem_b),
    ] {
        step(world, schedule);
        assert_eq!(state(world, golem), (8.0, 1), "each landed once");
        step(world, schedule);
        assert_eq!(state(world, golem), (8.0, 1), "and once only");
    }
}

/// The step's landed parts as `(amount, crit)` and heals as `(amount,
/// source)`, each in send order.
type Landed = (Vec<(f32, bool)>, Vec<(f32, Option<Entity>)>);

fn landed(world: &World) -> Landed {
    let parts = world
        .resource::<tungsten_core::EventQueue<crate::DamagedPart>>()
        .iter()
        .map(|part| (part.amount, part.crit))
        .collect();
    let heals = world
        .resource::<tungsten_core::EventQueue<crate::Healed>>()
        .iter()
        .map(|healed| (healed.amount, healed.source))
        .collect();
    (parts, heals)
}

#[test]
fn a_queued_split_hit_sheet_hit_and_sourced_heal_come_back_whole() {
    let level = |world: &mut World| -> (Entity, Entity) {
        let golem = world.spawn_with((Health::new(100.0),));
        let hero = world.spawn();
        (
            named(world, golem, None, "golem"),
            named(world, hero, None, "hero"),
        )
    };
    // A sheet that always crits on a fixed 10: a plain hit by its sourceless
    // stats never would.
    let zap = Ability::new().with_skill(
        crate::Skill::new()
            .with_damage("damage.fire", 10.0, 10.0)
            .with_crit_chance(1.0),
    );
    let (mut a, mut schedule_a) = rig();
    let (golem, hero) = level(&mut a);
    step(&mut a, &mut schedule_a);
    let delivery =
        crate::intent::sheet::resolve(&a, hero, "zap", &zap, zap.skill().unwrap()).delivery;
    let fire = crate::DamagePart::new(2.0).with_tags(crate::Tags::new(["damage.fire"]));
    assert!(
        DamageRequest::from_parts(golem, [fire, crate::DamagePart::new(3.0)])
            .with_source(hero)
            .queue(&mut a)
    );
    assert!(DamageRequest::from_delivery(&a, golem, &delivery).queue(&mut a));
    assert!(HealRequest::new(golem, 1.0).with_source(hero).queue(&mut a));
    let saved = capture_world(&a).unwrap();

    let (mut b, mut schedule_b) = rig();
    churn(&mut b, 25);
    let (_, hero_b) = level(&mut b);
    restore(&mut b, &saved);
    step_keeping_events(&mut a, &mut schedule_a);
    step_keeping_events(&mut b, &mut schedule_b);
    // Two parts of the split hit, the sheet's crit (10 × 1.5), then the
    // heal by its source.
    let want = |hero| -> Landed {
        (
            vec![(2.0, false), (3.0, false), (15.0, true)],
            vec![(1.0, Some(hero))],
        )
    };
    assert_eq!(landed(&a), want(hero), "uninterrupted");
    assert_eq!(landed(&b), want(hero_b), "after the load");

    // Amounts a save holds that are not finite and at least 0 read as 0:
    // the split hit's parts and the heal land nothing.
    let mut edited = serde_json::to_value(&saved).unwrap();
    let requests = &mut edited["resources"]["damage_requests"];
    requests["damage"][0]["parts"][0]["amount"] = json!(1e39);
    requests["damage"][0]["parts"][1]["amount"] = json!(-3.0);
    requests["heals"][0]["amount"] = json!(1e39);
    let edited: WorldSave = serde_json::from_value(edited).unwrap();
    let (mut c, mut schedule_c) = rig();
    let (golem_c, _) = level(&mut c);
    restore(&mut c, &edited);
    step_keeping_events(&mut c, &mut schedule_c);
    assert_eq!(
        landed(&c),
        (vec![(15.0, true)], vec![]),
        "only the sheet hit"
    );
    assert_eq!(c.get::<Health>(golem_c).unwrap().current(), 85.0);
}

#[test]
fn a_queued_requests_context_and_direction_come_back_with_it() {
    let level = |world: &mut World| -> Entity {
        let mut stats = Stats::new().with(Stats::DAMAGE_TAKEN, 1.0);
        let blasts = crate::TagFilter::new().all(["hit.blast"]);
        let rear = crate::TagFilter::new().all(["side.rear"]);
        stats.add_line(
            "damage_taken",
            "base",
            crate::Line::new(Modifier::Mul(0.5)).with(blasts),
        );
        stats.add_line(
            "damage_taken",
            "base",
            crate::Line::new(Modifier::Mul(3.0)).with(rear),
        );
        let aim: crate::Aim = serde_json::from_value(json!({ "direction": [1.0, 0.0] })).unwrap();
        let knight = world.spawn_with((Health::new(100.0), stats, aim));
        named(world, knight, None, "knight")
    };
    let (mut a, mut schedule_a) = rig();
    let knight = level(&mut a);
    step(&mut a, &mut schedule_a);
    assert!(
        DamageRequest::new(knight, 8.0)
            .with_context(crate::Tags::new(["hit.blast"]))
            .with_direction(Vec2::X)
            .queue(&mut a)
    );
    let saved = capture_world(&a).unwrap();

    let (mut b, mut schedule_b) = rig();
    churn(&mut b, 25);
    let knight_b = level(&mut b);
    restore(&mut b, &saved);
    for (world, schedule, knight) in [
        (&mut a, &mut schedule_a, knight),
        (&mut b, &mut schedule_b, knight_b),
    ] {
        step(world, schedule);
        assert_eq!(
            world.get::<Health>(knight).unwrap().current(),
            88.0,
            "a blast from behind: 8 × 0.5 × 3"
        );
    }
}

#[test]
fn a_queued_hits_crit_waits_for_the_resolve_after_a_load_and_a_decided_one_holds() {
    let level = |world: &mut World| -> (Entity, Entity) {
        let ace = world.spawn_with((Stats::new()
            .with(Stats::CRIT_CHANCE, 1.0)
            .with(Stats::CRIT_MULTIPLIER, 3.0),));
        let golem = world.spawn_with((Health::new(100.0),));
        (
            named(world, ace, None, "ace"),
            named(world, golem, None, "golem"),
        )
    };
    let (mut a, mut schedule_a) = rig();
    let (ace, golem) = level(&mut a);
    step(&mut a, &mut schedule_a);
    let hit = || DamageRequest::new(golem, 2.0).with_source(ace);
    assert!(hit().queue(&mut a));
    assert!(hit().with_crit(false).queue(&mut a));
    let saved = capture_world(&a).unwrap();
    let draws = |world: &World| world.resource::<KitRng>().draws();
    let before = draws(&a);

    let (mut b, mut schedule_b) = rig();
    churn(&mut b, 25);
    let (_, golem_b) = level(&mut b);
    restore(&mut b, &saved);
    assert_eq!(draws(&b), before, "the stream came back where it was");
    for (world, schedule, golem) in [
        (&mut a, &mut schedule_a, golem),
        (&mut b, &mut schedule_b, golem_b),
    ] {
        step(world, schedule);
        assert_eq!(
            world.get::<Health>(golem).unwrap().current(),
            92.0,
            "the open one crit at the resolve (6), the decided one did not (2)"
        );
        assert_eq!(draws(world), before + 1, "one draw, the open one's");
    }
}

#[test]
fn a_saved_parents_children_come_back_once() {
    let level = |world: &mut World| -> Entity {
        let children: SpawnChildren =
            serde_json::from_value(json!([{ "prefab": "glow" }])).unwrap();
        let parent = world.spawn_with((Transform::from_position(Vec2::new(4.0, 4.0)), children));
        named(world, parent, None, "lamp")
    };
    let (mut a, mut schedule_a) = rig();
    level(&mut a);
    step(&mut a, &mut schedule_a);
    assert_eq!(tagged(&a, "glow"), 1);
    let saved = capture_world(&a).unwrap();
    assert_eq!(
        serde_json::to_value(&saved).unwrap()["global"]["spawns"],
        json!([]),
        "the child is no save's"
    );

    let (mut b, mut schedule_b) = rig();
    level(&mut b);
    restore(&mut b, &saved);
    for _ in 0..3 {
        step(&mut b, &mut schedule_b);
    }
    assert_eq!(tagged(&b, "glow"), 1, "from the parent's fresh spawn, once");
}

#[test]
fn a_stat_modifier_added_in_play_keeps_a_retuned_base() {
    let hero = |world: &mut World, base: f32| -> Entity {
        prefab(
            world,
            "hero",
            json!({ "components": { "stats": { "move_speed": base } } }),
        );
        let hero = world.spawn_prefab("hero", [0.0, 0.0]).unwrap();
        named(world, hero, None, "hero")
    };
    let (mut a, _) = rig();
    let entity = hero(&mut a, 160.0);
    assert!(a.get_mut::<Stats>(entity).unwrap().add_modifier(
        "move_speed",
        "boots",
        Modifier::Add(30.0)
    ));
    let saved = capture_world(&a).unwrap();

    let (mut b, _) = rig();
    let entity = hero(&mut b, 200.0);
    restore(&mut b, &saved);
    let stats = b.get::<Stats>(entity).unwrap();
    assert_eq!(stats.base("move_speed"), Some(200.0), "the retuned base");
    assert_eq!(
        stats.get("move_speed"),
        Some(230.0),
        "with the run's modifier"
    );
}

#[test]
fn kept_stat_lines_come_back_through_a_capture() {
    let hero = |world: &mut World| -> Entity {
        prefab(
            world,
            "hero",
            json!({ "components": { "stats": { "damage_taken": { "base": 1, "lines": [
                { "modifier": { "mul": 0.5 }, "with": { "all": ["damage.fire"] } }
            ] } } } }),
        );
        let hero = world.spawn_prefab("hero", [0.0, 0.0]).unwrap();
        named(world, hero, None, "hero")
    };
    let (mut a, _) = rig();
    let entity = hero(&mut a);
    let casting = crate::TagFilter::new().all(["casting"]);
    a.get_mut::<Stats>(entity).unwrap().add_line(
        "cost",
        "passive:frugal",
        crate::Line::new(Modifier::Mul(0.5)).while_holder(casting),
    );
    let saved = capture_world(&a).unwrap();

    let (mut b, _) = rig();
    let entity = hero(&mut b);
    restore(&mut b, &saved);
    assert_eq!(text(&capture_world(&b).unwrap()), text(&saved));
    let stats = b.get::<Stats>(entity).unwrap();
    let fire = [crate::TagSet::Name("damage.fire")];
    assert_eq!(
        stats.read("damage_taken", &crate::Read::new(&fire)),
        Some(0.5)
    );
    let sources: Vec<(&str, &str)> = stats
        .lines()
        .map(|(stat, source, _)| (stat, source))
        .collect();
    assert_eq!(
        sources,
        [("cost", "passive:frugal"), ("damage_taken", "base")]
    );
}

#[test]
fn a_pending_hit_target_drops_once_its_hitbox_rearms() {
    let north = |world: &mut World| -> Entity {
        let sword = world.spawn_with((Hitbox::new(HitShape::circle(4.0), 1.0),));
        named(world, sword, Some("north"), "sword")
    };
    let south = |world: &mut World| -> Entity {
        let bat = world.spawn_with((Health::new(5.0),));
        named(world, bat, Some("south"), "bat")
    };
    let (mut a, _) = rig();
    let sword = north(&mut a);
    let bat = south(&mut a);
    a.get_mut::<Hitbox>(sword).unwrap().set_hit_targets([bat]);
    let saved = capture_world(&a).unwrap();

    // Its area not loaded, the target waits; a capture writes it as it came.
    let (mut kept, _) = rig();
    let sword = north(&mut kept);
    restore(&mut kept, &saved);
    assert!(kept.get::<Hitbox>(sword).unwrap().hit_targets().is_empty());
    assert_eq!(text(&capture_world(&kept).unwrap()), text(&saved));

    // Rearmed before a second capture: the capture leaves it out.
    kept.get_mut::<Hitbox>(sword).unwrap().rearm();
    let again = serde_json::to_value(capture_world(&kept).unwrap()).unwrap();
    assert_eq!(again["areas"]["north"]["named"]["sword"].get("refs"), None);

    // Rearmed before the entry: the entry drops it.
    let (mut rearmed, _) = rig();
    let sword = north(&mut rearmed);
    restore(&mut rearmed, &saved);
    rearmed.get_mut::<Hitbox>(sword).unwrap().rearm();
    south(&mut rearmed);
    enter_area(&mut rearmed, "south", &(Probe,)).unwrap();
    assert!(
        rearmed
            .get::<Hitbox>(sword)
            .unwrap()
            .hit_targets()
            .is_empty()
    );

    // Not rearmed, the entry resolves it.
    let (mut entered, _) = rig();
    let sword = north(&mut entered);
    restore(&mut entered, &saved);
    let bat = south(&mut entered);
    enter_area(&mut entered, "south", &(Probe,)).unwrap();
    assert_eq!(entered.get::<Hitbox>(sword).unwrap().hit_targets(), [bat]);
    assert_eq!(entity_named(&entered, "bat"), bat);
}

/// Two names, the first's save ID above the second's.
fn high_then_low() -> [&'static str; 2] {
    let [a, b] = ["ember", "frost"];
    if SaveId::authored(a) > SaveId::authored(b) {
        [a, b]
    } else {
        [b, a]
    }
}

/// One fixed step whose events stay readable: commands flushed, events not
/// rotated.
fn step_keeping_events(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    flush(world);
}

/// Two sources hitting one golem in one step, the first by the lower
/// index; named when `saving`, the first under the higher save ID.
fn two_hits(saving: bool) -> (Vec<Option<Entity>>, [Entity; 2]) {
    let (mut world, mut schedule) = rig();
    let golem = world.spawn_with((Health::new(100.0),));
    let first = world.spawn();
    let second = world.spawn();
    assert!(first.id() < second.id());
    if saving {
        let [high, low] = high_then_low();
        named(&mut world, golem, None, "golem");
        named(&mut world, first, None, high);
        named(&mut world, second, None, low);
    }
    DamageRequest::new(golem, 1.0)
        .with_source(first)
        .queue(&mut world);
    DamageRequest::new(golem, 2.0)
        .with_source(second)
        .queue(&mut world);
    step_keeping_events(&mut world, &mut schedule);
    let sources = world
        .resource::<tungsten_core::EventQueue<crate::Damaged>>()
        .iter()
        .map(|damaged| damaged.source)
        .collect();
    (sources, [first, second])
}

#[test]
fn same_step_hits_resolve_in_save_id_order_while_saving() {
    let (sources, [first, second]) = two_hits(true);
    assert_eq!(
        sources,
        [Some(second), Some(first)],
        "the lower save ID first, though its index is higher"
    );
}

#[test]
fn without_save_state_the_order_is_by_entity_index() {
    let (sources, [first, second]) = two_hits(false);
    assert_eq!(sources, [Some(first), Some(second)]);
}

#[test]
fn while_saving_a_contact_finds_its_touch_and_a_held_effect_stays_held() {
    let (mut world, mut schedule) = rig();
    let spikes = world.spawn_with((
        Position(Vec2::ZERO),
        ContactDamage::new(1.0)
            .with_interval(0.5)
            .with_shape(HitShape::circle(16.0), Vec2::ZERO),
    ));
    let hero = |world: &mut World, x: f32| {
        world.spawn_with((
            Position(Vec2::new(x, 0.0)),
            crate::Hurtbox::new(HitShape::circle(4.0)),
            Health::new(10.0),
            crate::Tags::new(["casting"]),
        ))
    };
    let first = hero(&mut world, 4.0);
    let second = hero(&mut world, -4.0);
    let [high, low] = high_then_low();
    named(&mut world, spikes, None, "spikes");
    named(&mut world, first, None, high);
    named(&mut world, second, None, low);
    let held = DataRef::inline(
        Effect::new()
            .with_duration(1.0)
            .with_period(0.25)
            .with_damage(1.0)
            .with_suppressed_by(["casting"]),
    );
    for target in [first, second] {
        EffectRequest::new(target, held.clone()).apply(&mut world);
    }
    let left = |world: &World, target| {
        world
            .get::<Effects>(target)
            .unwrap()
            .instances()
            .next()
            .unwrap()
            .left()
    };
    for _ in 0..20 {
        step(&mut world, &mut schedule);
    }
    for target in [first, second] {
        assert_eq!(
            world.get::<Health>(target).unwrap().current(),
            9.0,
            "one touch at once, the next due at 0.5 s: its touch was found"
        );
        assert_eq!(left(&world, target), Some(1.0), "held: no time, no payload");
    }
}

/// Spawns `count` entities and despawns them all, highest index first, so
/// the next spawns take the lowest free indices in turn.
fn churn_up(world: &mut World, count: usize) {
    let spawned: Vec<Entity> = (0..count).map(|_| world.spawn()).collect();
    for entity in spawned.into_iter().rev() {
        world.despawn(entity);
    }
}

/// Whether `first`'s entity has the lower index of the two named.
fn first_is_lower(world: &World, [first, second]: [&str; 2]) -> bool {
    entity_named(world, first).id() < entity_named(world, second).id()
}

/// Spawners due in one step, built in `order`.
fn spawners(world: &mut World, order: [&str; 2]) {
    for name in order {
        let spawner = world.spawn_with((Position(Vec2::ZERO), Spawner::new("slime", 0.5)));
        named(world, spawner, None, name);
    }
}

/// Each run's spawn's save ID with its source's.
fn spawned_by(world: &World) -> BTreeSet<(SaveId, Option<SaveId>)> {
    world
        .query::<(&save::Saved, &Source)>()
        .filter(|(saved, _)| saved.prefab().is_some())
        .map(|(saved, source)| (saved.id(), id_of(world, source.entity())))
        .collect()
}

#[test]
fn simultaneous_spawners_give_their_spawns_the_same_ids_after_a_churned_load() {
    let (mut a, mut schedule_a) = rig();
    spawners(&mut a, ["east", "west"]);
    for _ in 0..10 {
        step(&mut a, &mut schedule_a);
    }
    let saved = capture_world(&a).unwrap();

    let (mut b, mut schedule_b) = rig();
    churn_up(&mut b, 30);
    spawners(&mut b, ["west", "east"]);
    assert!(first_is_lower(&a, ["east", "west"]) && first_is_lower(&b, ["west", "east"]));
    restore(&mut b, &saved);
    for _ in 0..25 {
        step(&mut a, &mut schedule_a);
        step(&mut b, &mut schedule_b);
    }
    assert_eq!(spawned_by(&a).len(), 2, "both due in one step");
    assert_eq!(spawned_by(&b), spawned_by(&a));
}

/// Bells whose cooldowns, without jitter, elapse in one step, each cue
/// spawning a glow, built in `order`.
fn bells(world: &mut World, order: [&str; 2]) {
    prefab(
        world,
        "bell",
        json!({ "components": {
            "cooldown": { "seconds": 0.5 },
            "cues": { "cooldown_elapsed": [{ "prefab": "glow" }] } } }),
    );
    for name in order {
        let bell = world.spawn_prefab("bell", [0.0, 0.0]).unwrap();
        named(world, bell, None, name);
    }
}

#[test]
fn two_cooldowns_whose_cues_spawn_give_the_same_ids_after_a_churned_load() {
    let (mut a, mut schedule_a) = rig();
    bells(&mut a, ["east", "west"]);
    for _ in 0..10 {
        step(&mut a, &mut schedule_a);
    }
    let saved = capture_world(&a).unwrap();

    let (mut b, mut schedule_b) = rig();
    churn_up(&mut b, 30);
    bells(&mut b, ["west", "east"]);
    assert!(first_is_lower(&a, ["east", "west"]) && first_is_lower(&b, ["west", "east"]));
    restore(&mut b, &saved);
    for _ in 0..25 {
        step(&mut a, &mut schedule_a);
        step(&mut b, &mut schedule_b);
    }
    assert_eq!(tagged(&a, "glow"), 2, "both elapsed in one step");
    assert_eq!(spawned_by(&a).len(), 2);
    assert_eq!(spawned_by(&b), spawned_by(&a));
}

#[test]
fn a_spawn_captured_before_its_spawners_next_tick_keeps_its_owner() {
    use crate::lifecycle::spawner::Spawned;
    let level = |world: &mut World| -> Entity {
        let nest = world.spawn_with((
            Position(Vec2::ZERO),
            Spawner::new("slime", 0.25).with_alive(1).with_first(0.0),
        ));
        named(world, nest, None, "nest")
    };
    let (mut a, mut schedule_a) = rig();
    let nest_a = level(&mut a);
    // The first step queues the slime and its flush spawns it: a capture
    // now comes before the spawner's next tick.
    step(&mut a, &mut schedule_a);
    assert_eq!(tagged(&a, "slime"), 1);
    let saved = capture_world(&a).unwrap();
    assert!(text(&saved).contains("spawned"), "its owner saved");

    let (mut b, mut schedule_b) = rig();
    churn(&mut b, 30);
    let nest_b = level(&mut b);
    restore(&mut b, &saved);
    let owner = |world: &World| {
        world
            .query::<(&Tag, &Spawned)>()
            .find(|(tag, _)| tag.name == "slime")
            .and_then(|(_, spawned)| spawned.by())
    };
    assert_eq!(owner(&a), Some(nest_a));
    assert_eq!(
        owner(&b),
        Some(nest_b),
        "the restored spawn names its spawner"
    );
    for frame in 0..60 {
        step(&mut a, &mut schedule_a);
        step(&mut b, &mut schedule_b);
        assert_eq!(
            (tagged(&a, "slime"), tagged(&b, "slime")),
            (1, 1),
            "frame {frame}: held at one either way"
        );
    }
}

/// [`rig`]'s plugins with the physics, so a body saves its point.
fn physics_rig() -> (World, Schedule) {
    use tungsten_core::Plugin;
    use tungsten_core::physics::PhysicsPlugin;
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(PrefabRegistry::new());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    KitPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

#[test]
fn a_carried_body_survives_a_load_and_drops_without_its_carrier() {
    use tungsten_core::physics::{BodyKind, Collider, RigidBody, RigidBodyBundle, Velocity};

    use crate::motion::carry::Carried;
    use crate::{Hold, LinearMotion, TagFilter, Tags, carried_by, carry, release};

    let offset = Vec2::new(8.0, -30.0);
    let crate_at = |world: &mut World| {
        let body = world.spawn_with(RigidBodyBundle::dynamic(
            Position(Vec2::ZERO),
            Collider::aabb(Vec2::splat(6.0)),
        ));
        named(world, body, None, "crate")
    };
    // A bodiless carrier walking right, and its crate, both named.
    let level = |world: &mut World| -> [Entity; 2] {
        let carrier = world.spawn_with((
            Position(Vec2::new(100.0, 100.0)),
            LinearMotion::new(Vec2::new(60.0, 0.0)),
            Tags::new(Vec::<String>::new()),
        ));
        [named(world, carrier, None, "carrier"), crate_at(world)]
    };
    let at = |world: &World, entity: Entity| world.get::<Position>(entity).unwrap().0;
    let kind = |world: &World, entity: Entity| world.get::<RigidBody>(entity).unwrap().kind;
    let hold = Hold::new(offset).with_drop(TagFilter::new().any(["door.locked"]));

    let (mut a, mut schedule_a) = physics_rig();
    let [carrier_a, crate_a] = level(&mut a);
    assert!(carry(&mut a, carrier_a, crate_a, hold));
    for _ in 0..10 {
        step(&mut a, &mut schedule_a);
    }
    let saved = capture_world(&a).unwrap();
    assert!(text(&saved).contains("carried"), "the hold saved");

    let (mut b, mut schedule_b) = physics_rig();
    churn(&mut b, 30);
    let [carrier_b, crate_b] = level(&mut b);
    restore(&mut b, &saved);
    assert_eq!(
        kind(&b, crate_b),
        BodyKind::Dynamic,
        "a save holds no body: the fresh spawn's until its first step"
    );
    for frame in 0..20 {
        step(&mut a, &mut schedule_a);
        step(&mut b, &mut schedule_b);
        assert_eq!(
            at(&b, crate_b),
            at(&a, crate_a),
            "frame {frame}: as the uninterrupted run"
        );
        assert_eq!(at(&b, crate_b), at(&b, carrier_b) + offset, "frame {frame}");
    }
    assert_eq!(carried_by(&b, carrier_b), Some(crate_b));
    assert_eq!(kind(&b, crate_b), BodyKind::Sensor);
    // The drop filter came back: the locked carrier lets go in both runs.
    for (world, carrier) in [(&mut a, carrier_a), (&mut b, carrier_b)] {
        world
            .get_mut::<Tags>(carrier)
            .unwrap()
            .insert("door.locked");
    }
    step(&mut a, &mut schedule_a);
    step(&mut b, &mut schedule_b);
    for (world, carrier, body) in [(&a, carrier_a, crate_a), (&b, carrier_b, crate_b)] {
        assert_eq!(carried_by(world, carrier), None);
        assert_eq!(kind(world, body), BodyKind::Dynamic, "its own body back");
    }
    assert_eq!(at(&b, crate_b), at(&a, crate_a));

    // A carrier with no save ID: its reference drops, and the load's first
    // step drops the crate at rest where the save held it.
    let (mut c, mut schedule_c) = physics_rig();
    let porter = c.spawn_with((Position(Vec2::new(40.0, 40.0)),));
    let crate_c = crate_at(&mut c);
    assert!(carry(&mut c, porter, crate_c, Hold::new(offset)));
    step(&mut c, &mut schedule_c);
    let orphan = capture_world(&c).unwrap();
    assert_eq!(orphan.dropped_refs(), 1, "the carrier is not saved");
    let held = at(&c, crate_c);

    let (mut d, mut schedule_d) = physics_rig();
    let crate_d = crate_at(&mut d);
    restore(&mut d, &orphan);
    assert!(d.has::<Carried>(crate_d), "the hold came back");
    step(&mut d, &mut schedule_d);
    assert!(!d.has::<Carried>(crate_d), "dropped at its first step");
    assert_eq!(kind(&d, crate_d), BodyKind::Dynamic);
    assert_eq!(d.get::<Velocity>(crate_d).unwrap().0, Vec2::ZERO, "at rest");
    assert_eq!(at(&d, crate_d), held, "where the save held it");
    assert_eq!(release(&mut d, porter, Vec2::ZERO), None);
}

#[test]
fn a_split_hit_list_never_hits_its_loaded_target_again_before_the_entry() {
    // `D-257`: a sword in area `north` hit the golem (`north`) and the bat
    // (`south`) in one activation. Restored with `south` kept, the golem's
    // hit loads at the restore and the bat's waits for the area's entry, so
    // the golem standing in the sword's reach in that window is not hit
    // again; a sword whose save names the bat alone hits it there.
    use tungsten_core::physics::PrevPosition;
    let at = |world: &mut World, x: f32, max: f32| -> Entity {
        world.spawn_with((
            Position(Vec2::new(x, 0.0)),
            PrevPosition(Vec2::new(x, 0.0)),
            crate::Hurtbox::new(HitShape::circle(4.0)),
            Health::new(max),
        ))
    };
    let sword = |world: &mut World| -> Entity {
        let sword = world.spawn_with((
            Position(Vec2::ZERO),
            PrevPosition(Vec2::ZERO),
            Hitbox::new(HitShape::circle(8.0), 1.0),
        ));
        named(world, sword, Some("north"), "sword")
    };
    let golem = |world: &mut World| -> Entity {
        let golem = at(world, 4.0, 10.0);
        named(world, golem, Some("north"), "golem")
    };
    let bat = |world: &mut World| -> Entity {
        let bat = at(world, 400.0, 5.0);
        named(world, bat, Some("south"), "bat")
    };
    let saved = |hit_golem: bool| -> WorldSave {
        let (mut a, _) = rig();
        let (s, g, b) = (sword(&mut a), golem(&mut a), bat(&mut a));
        let targets = if hit_golem { vec![g, b] } else { vec![b] };
        a.get_mut::<Hitbox>(s).unwrap().set_hit_targets(targets);
        capture_world(&a).unwrap()
    };
    // The window: the restore, then five steps of hit detection, `south`
    // kept; the golem's health after it, and the sword's targets.
    let window = |save: &WorldSave| -> (f32, Vec<Entity>, World, Entity, Entity) {
        let (mut world, mut schedule) = rig();
        let (s, g) = (sword(&mut world), golem(&mut world));
        restore(&mut world, save);
        for _ in 0..5 {
            step(&mut world, &mut schedule);
        }
        let health = world.get::<Health>(g).unwrap().current();
        let targets = world.get::<Hitbox>(s).unwrap().hit_targets().to_vec();
        (health, targets, world, s, g)
    };

    let (health, targets, mut world, s, g) = window(&saved(true));
    assert_eq!(
        (health, targets),
        (10.0, vec![g]),
        "the loaded target, not hit again"
    );
    let b = bat(&mut world);
    enter_area(&mut world, "south", &(Probe,)).unwrap();
    assert_eq!(
        world.get::<Hitbox>(s).unwrap().hit_targets(),
        [g, b],
        "two calls, each in saved order"
    );

    let (health, targets, ..) = window(&saved(false));
    assert_eq!(
        (health, targets),
        (9.0, vec![g]),
        "hit detection runs in the window"
    );
}

#[test]
fn a_storyteller_restores_whole_and_draws_on_as_its_capture() {
    use crate::react::world_cues::WorldCueActions;
    use crate::sim::storyteller::run_check;
    use crate::sim::{Storyteller, StorytellerEntry, start_storyteller};

    // A point a check, `raid` at 2 and `calm` free, each counting alarms.
    let data = |world: &mut World| {
        let entry: StorytellerEntry = serde_json::from_value(json!({
            "every": 1,
            "points": { "per_day": 24 },
            "events": [
                { "id": "raid", "cost": 2, "weight": 3, "cue": "alarm" },
                { "id": "calm", "cost": 0, "cue": "alarm" }
            ]
        }))
        .unwrap();
        let cue: WorldCueActions = serde_json::from_value(
            json!([{ "counter": { "name": "alarms", "add": 1, "target": "game" } }]),
        )
        .unwrap();
        let registry = world.resource_mut::<DataRegistry>();
        registry.insert("raids", entry);
        registry.insert("alarm", cue);
    };
    let (mut a, mut schedule) = rig();
    data(&mut a);
    step(&mut a, &mut schedule);
    assert!(start_storyteller(&mut a, "raids", 11));
    for _ in 0..6 {
        run_check(&mut a).unwrap();
    }
    let events = |world: &World| -> Vec<String> {
        let teller = world.resource::<Storyteller>();
        teller
            .log()
            .map(|firing| firing.event().to_owned())
            .collect()
    };
    assert_eq!(events(&a), ["calm", "raid", "calm", "calm", "raid", "raid"]);
    let saved = capture_world(&a).unwrap();

    let (mut b, _) = rig();
    data(&mut b);
    restore(&mut b, &saved);
    assert_eq!(b.resource::<Storyteller>(), a.resource::<Storyteller>());
    for _ in 0..8 {
        assert_eq!(run_check(&mut b), run_check(&mut a), "the draws continue");
    }
    assert_eq!(b.resource::<Storyteller>(), a.resource::<Storyteller>());
    assert_eq!(events(&b).len(), 14, "{:?}", events(&b));
}

#[test]
fn a_population_and_its_members_restore_whole() {
    use crate::sim::{Member, Population};

    // A row of the green out of the World, its state as a save holds it,
    // and a live member.
    let table = json!({
        "strings": ["green", "villager", "green.cottages", "villager_day", "work", "status.cold"],
        "keys": ["green.0.0"],
        "area": [0],
        "prefab": [1],
        "home": [2],
        "schedule": [3],
        "activity": [4],
        "until": [64_800_000],
        "departed": [32_400_000],
        "kept": [{ "sim": { "started": true, "seed": 7, "draws": 1, "next": 36_000_000 } }],
        "tags": [[5]],
        "generated": ["green"],
        "left": { "green": 32_400_000 }
    });
    let member = json!({ "key": "green.0.1", "activity": "work", "until": 64_800_000 });
    let level = |world: &mut World| {
        let villager = world.spawn();
        named(world, villager, None, "villager")
    };
    let (mut a, _) = rig();
    a.insert_resource(serde_json::from_value::<Population>(table.clone()).unwrap());
    let villager = level(&mut a);
    a.insert(villager, serde_json::from_value::<Member>(member).unwrap());
    let saved = capture_world(&a).unwrap();
    assert!(
        text(&saved).contains(r#""member":{"activity":"work","key":"green.0.1","until":64800000}"#),
        "{}",
        text(&saved)
    );

    let (mut b, _) = rig();
    let villager_b = level(&mut b);
    restore(&mut b, &saved);
    let population = serde_json::to_value(b.resource::<Population>()).unwrap();
    assert_eq!(population, table, "every column as it was");
    assert_eq!(b.get::<Member>(villager_b), a.get::<Member>(villager));
    assert_eq!(
        b.resource::<Population>().departed("green"),
        Some(32_400_000)
    );
}

/// A World that saves, whose save order is not its entity order: `count`
/// entities, the even ones named in reverse (an authored ID is its name's
/// hash), the odd ones unsaved; then every third from the second despawned,
/// saved and unsaved alike, and three spawned on freed indices. The list
/// holds the `count`, dead and alive, then the three new ones, so dead and
/// live entities share keys.
fn keyed_world(count: usize) -> (World, Vec<Entity>) {
    let mut world = World::new();
    let first: Vec<Entity> = (0..count).map(|_| world.spawn()).collect();
    for (at, &entity) in first.iter().enumerate().rev() {
        if at % 2 == 0 {
            save::name(&mut world, entity, None, &format!("keyed_{at}")).unwrap();
        }
    }
    for at in (1..count).step_by(3) {
        world.despawn(first[at]);
    }
    let mut list = first;
    list.extend((0..3).map(|_| world.spawn()));
    (world, list)
}

#[test]
fn keyed_order_sorts_as_sort_by_key_on_worlds_that_save_and_that_do_not() {
    // Lists on each side of `SHORT_ORDER`, one scratch kept across them.
    let mut cases = Vec::new();
    for count in [12, 40, 80] {
        let (world, list) = keyed_world(count);
        assert!(saving(&world));
        let order = order_of(&world);
        let distinct: BTreeSet<(bool, u64)> =
            list.iter().map(|&entity| order.key(entity)).collect();
        assert!(
            distinct.len() < list.len(),
            "the dead share keys with the live"
        );
        cases.push((world, list));
    }
    assert!(cases[0].1.len() <= SHORT_ORDER && cases[1].1.len() > SHORT_ORDER);
    for count in [9, 40] {
        let mut plain = World::new();
        let mut plain_list: Vec<Entity> = (0..count).map(|_| plain.spawn()).collect();
        plain.despawn(plain_list[4]);
        plain_list.push(plain.spawn());
        assert!(!saving(&plain));
        cases.push((plain, plain_list));
    }
    let mut keys = OrderKeys::default();
    for (world, list) in &cases {
        let order = order_of(world);
        // Each rotation of the list and of its reverse, so every entity
        // starts everywhere and each tie meets both orders.
        for flip in [false, true] {
            for turn in 0..list.len() {
                let mut sorted = list.clone();
                if flip {
                    sorted.reverse();
                }
                sorted.rotate_left(turn);
                let mut reference = sorted.clone();
                reference.sort_by_key(|&entity| order.key(entity));
                order.sort(&mut sorted, &mut keys);
                assert_eq!(sorted, reference, "flip {flip}, turn {turn}");
            }
        }
    }
}

#[test]
fn keyed_order_two_live_entities_never_share_a_key() {
    let (mut world, _) = keyed_world(40);
    // More churn: spawns on freed indices, and a name taken again by a new
    // entity once its holder died.
    let more: Vec<Entity> = (0..20).map(|_| world.spawn()).collect();
    for &entity in more.iter().step_by(3) {
        world.despawn(entity);
    }
    let named = world.spawn();
    save::name(&mut world, named, None, "keyed_again").unwrap();
    world.despawn(named);
    let again = world.spawn();
    save::name(&mut world, again, None, "keyed_again").unwrap();
    let order = order_of(&world);
    let live: Vec<Entity> = world.query::<Entity>().collect();
    let keys: BTreeSet<(bool, u64)> = live.iter().map(|&entity| order.key(entity)).collect();
    assert!(live.len() > 20);
    assert_eq!(
        keys.len(),
        live.len(),
        "each live entity has a key of its own"
    );
}

#[test]
fn keyed_order_a_short_list_fills_no_scratch_and_a_long_one_twice_its_room() {
    // The counter guards' windows see a scratch that grows: a short list
    // takes none, and a long one's room outlasts one more doubling.
    let (world, list) = keyed_world(80);
    let order = order_of(&world);
    let mut keys = OrderKeys::default();
    let mut short = list[..SHORT_ORDER].to_vec();
    order.sort(&mut short, &mut keys);
    assert_eq!(keys.triples.capacity(), 0, "a short list sorts in place");
    let mut long = Vec::with_capacity(42);
    long.extend_from_slice(&list[..42]);
    order.sort(&mut long, &mut keys);
    let room = keys.triples.capacity();
    assert!(room >= 2 * long.capacity(), "room {room}");
    long.extend_from_slice(&list[42..]);
    assert!(
        long.len() > 42 && long.capacity() <= room,
        "the list doubled"
    );
    order.sort(&mut long, &mut keys);
    assert_eq!(
        keys.triples.capacity(),
        room,
        "a list that doubled still fits"
    );
}

/// A saving World for the kept order (S4): `dead`, despawned, then
/// `named`, saved on its index, then `count` unsaved entities; the list
/// holds `dead`, `named` and the rest in spawn order, its keys unique:
/// `named` first, then the rest by index, `dead` on index 0 first of them.
fn kept_world(count: usize) -> (World, Vec<Entity>) {
    let mut world = World::new();
    let dead = world.spawn();
    world.despawn(dead);
    let named = world.spawn();
    assert_eq!(named.id(), dead.id(), "the named takes the dead's index");
    save::name(&mut world, named, None, "kept_named").unwrap();
    let mut list = vec![dead, named];
    list.extend((0..count).map(|_| world.spawn()));
    assert!(saving(&world) && list.len() > SHORT_ORDER);
    (world, list)
}

#[test]
fn keyed_order_a_list_seen_again_keeps_its_last_order_while_its_keys_ascend() {
    let (world, list) = kept_world(40);
    let order = order_of(&world);
    let mut keys = OrderKeys::default();
    let mut sorted = list.clone();
    order.sort(&mut sorted, &mut keys);
    assert_eq!(keys.kept, 0, "the first sort sorts");
    assert_eq!((sorted[0], sorted[1]), (list[1], list[0]));
    let room = keys.triples.capacity();
    for again in 1..=3 {
        let mut seen = list.clone();
        order.sort(&mut seen, &mut keys);
        assert_eq!(seen, sorted);
        assert_eq!(keys.kept, again, "the list seen again keeps its order");
    }
    assert_eq!(
        keys.triples.capacity(),
        room,
        "a kept order allocates nothing"
    );
    // Another order of the same entities sorts, and is then kept itself.
    let mut turned = list.clone();
    turned.rotate_left(5);
    let mut seen = turned.clone();
    order.sort(&mut seen, &mut keys);
    assert_eq!((seen.as_slice(), keys.kept), (sorted.as_slice(), 3));
    let mut seen = turned;
    order.sort(&mut seen, &mut keys);
    assert_eq!((seen.as_slice(), keys.kept), (sorted.as_slice(), 4));
    // A short list, and a World that does not save, keep nothing.
    let mut short = list[..SHORT_ORDER].to_vec();
    order.sort(&mut short, &mut keys);
    order.sort(&mut short, &mut keys);
    let mut plain = World::new();
    let mut plain_list: Vec<Entity> = (0..40).map(|_| plain.spawn()).collect();
    plain_list.reverse();
    let plain_order = order_of(&plain);
    plain_order.sort(&mut plain_list, &mut keys);
    plain_order.sort(&mut plain_list, &mut keys);
    assert_eq!(keys.kept, 4, "only a long keyed sort keeps its order");
}

#[test]
fn keyed_order_a_list_seen_again_sorts_when_a_key_moved() {
    // The negative control for the keys: a key that moved since leaves the
    // last order falling, so the list sorts again (break: no key check).
    let (mut world, list) = kept_world(40);
    let mut keys = OrderKeys::default();
    let mut sorted = list.clone();
    order_of(&world).sort(&mut sorted, &mut keys);
    order_of(&world).sort(&mut list.clone(), &mut keys);
    assert_eq!(keys.kept, 1);
    // The fifth unsaved entity saved: its key falls below the dead's.
    save::name(&mut world, list[6], None, "kept_later").unwrap();
    let order = order_of(&world);
    let mut seen = list.clone();
    order.sort(&mut seen, &mut keys);
    assert_eq!(keys.kept, 1, "a fallen key sorts again");
    assert_ne!(seen, sorted);
    let mut reference = list;
    reference.sort_by_key(|&entity| order.key(entity));
    assert_eq!(seen, reference);
}

#[test]
fn keyed_order_a_list_seen_again_sorts_when_two_keys_tie() {
    // The negative control for strictness: the named one despawned shares
    // the dead's key, and their stable order is the list's, `dead` first,
    // where the last order had `named` first (break: a tie passes).
    let (mut world, list) = kept_world(40);
    let mut keys = OrderKeys::default();
    let mut sorted = list.clone();
    order_of(&world).sort(&mut sorted, &mut keys);
    order_of(&world).sort(&mut list.clone(), &mut keys);
    assert_eq!((sorted[0], sorted[1], keys.kept), (list[1], list[0], 1));
    world.despawn(list[1]);
    let order = order_of(&world);
    assert_eq!(order.key(list[0]), order.key(list[1]), "a tie");
    let mut seen = list.clone();
    order.sort(&mut seen, &mut keys);
    assert_eq!(keys.kept, 1, "a tie sorts again");
    assert_eq!((seen[0], seen[1]), (list[0], list[1]));
    assert_eq!(seen[2..], sorted[2..]);
}

#[test]
fn keyed_order_a_changed_list_sorts_again() {
    // The negative control for the list: one entity swapped for another
    // of the same length sorts (break: no list check).
    let (mut world, mut list) = kept_world(40);
    let mut keys = OrderKeys::default();
    order_of(&world).sort(&mut list.clone(), &mut keys);
    let last = list.len() - 1;
    list[last] = world.spawn();
    let order = order_of(&world);
    let mut seen = list.clone();
    order.sort(&mut seen, &mut keys);
    assert_eq!(keys.kept, 0, "a changed list sorts again");
    assert!(seen.contains(&list[last]));
}

#[test]
#[should_panic(expected = "a sort by entity")]
fn keyed_order_by_entity_in_place_of_key_fails_on_a_shuffled_save_order() {
    // The control: the World's save order is not its entity order, so a
    // sort that read the entity in place of its key differs.
    let (world, list) = keyed_world(40);
    let order = order_of(&world);
    let mut sorted = list.clone();
    order.sort(&mut sorted, &mut OrderKeys::default());
    let mut by_entity = list;
    by_entity.sort_by_key(|&entity| entity.id());
    assert_eq!(by_entity, sorted, "a sort by entity");
}
