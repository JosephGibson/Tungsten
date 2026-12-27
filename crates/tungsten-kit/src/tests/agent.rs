use super::*;
use crate::ai::acts::{ActEntry, ActRecord};
use crate::ai::meetings::Meet;
use crate::ai::mind::Mind;
use crate::ai::mind::tests::{insert_behaviour, insert_mind, object, rig, steps};
use crate::ai::pattern::{Pattern, PatternEntry, PatternPlugin};
use crate::ai::relations::set_opinion;
use crate::ai::relations::tests::{add_relations, bare_relations};
use crate::ai::slots::{Anchor, Slots, Surround, SurroundRing, register_slots};
use crate::ai::smart::{Advert, Reservations, SmartObject, reserve};
use crate::ai::threat::taunt;
use crate::ai::tokens::TokensPlugin;
use crate::intent::ability::{Abilities, AbilitiesPlugin, Ability};
use crate::intent::action_input::Intent;
use crate::intent::aim::AimPlugin;
use crate::motion::top_down::TopDownMover;
use glam::Vec2;
use serde_json::json;
use tungsten_core::physics::Position;
use tungsten_core::script::ScriptHooks;
use tungsten_core::{CommandBuffer, DataRef, DataRegistry, Plugin, Schedule, Stage, Time};

#[test]
fn a_bare_entity_reads_nothing() {
    let mut world = World::new();
    let bare = world.spawn();
    let record = describe_agent(&world, bare);
    assert_eq!(record.faction, None);
    assert!(record.opinions.is_empty() && record.records.is_empty());
    assert!(record.tokens.is_empty() && record.holders.is_empty());
    assert!(record.slot.is_none() && record.meeting.is_none());
    assert!(record.threats.is_empty());
}

#[test]
fn opinions_by_key_its_records_and_its_top_threats() {
    let mut world = World::new();
    bare_relations(&mut world);
    let entry: ActEntry = serde_json::from_value(json!({ "forget": 30 })).unwrap();
    world.resource_mut::<DataRegistry>().insert("theft", entry);
    let watchman = world.spawn_with((
        Relations::new("watch"),
        Position(Vec2::ZERO),
        ThreatTable::new(),
    ));
    let others: Vec<Entity> = (0..4)
        .map(|at| world.spawn_with((Position(Vec2::new(10.0 * (at + 1) as f32, 0.0)),)))
        .collect();
    // Written last first: listed by key.
    for (value, &other) in [-10, 20, -30].iter().zip(others[..3].iter().rev()) {
        assert!(set_opinion(&mut world, watchman, other, *value));
    }
    world
        .get_mut::<Relations>(watchman)
        .unwrap()
        .records
        .push(ActRecord {
            act: "theft".to_owned(),
            actor: others[0],
            at: 0.0,
            world: None,
            point: None,
            number: 1,
            told: true,
            teller: None,
            lie: false,
            passed: false,
        });
    for &other in &others {
        assert_eq!(taunt(&mut world, other, 100.0), 1);
    }
    let record = describe_agent(&world, watchman);
    assert_eq!(record.faction.as_deref(), Some("watch"));
    assert_eq!(
        record.opinions,
        [(others[0], -30), (others[1], 20), (others[2], -10)]
    );
    assert_eq!(record.records.len(), 1);
    assert_eq!(
        (
            record.records[0].act.as_str(),
            record.records[0].actor,
            record.records[0].told
        ),
        ("theft", others[0], true)
    );
    assert_eq!(
        record.threats,
        [(others[3], 4.0), (others[2], 3.0), (others[1], 2.0)],
        "the top 3, highest first"
    );
}

#[test]
fn a_meeting_and_a_slot_read_as_held() {
    let mut world = World::new();
    world.insert_resource(Reservations::default());
    register_slots(&mut world);
    let host = world.spawn_with((
        Position(Vec2::ZERO),
        SmartObject::new(vec![
            Advert::new("chat", "chat").with_meet(Meet::new("host_chat")),
        ]),
    ));
    let user = world.spawn_with((Position(Vec2::new(30.0, 0.0)),));
    // A host without a mind agrees: the reservation records the meeting.
    assert!(reserve(&mut world, host, "chat", user).is_some());
    let hosting = describe_agent(&world, host).meeting.unwrap();
    assert_eq!(
        (hosting.hosting, hosting.partner, hosting.started),
        (true, user, false)
    );
    let using = describe_agent(&world, user).meeting.unwrap();
    assert_eq!((using.hosting, using.partner), (false, host));
    // A surround slot about an anchor.
    let anchor = world.spawn_with((
        Position(Vec2::new(200.0, 0.0)),
        Surround::new([SurroundRing::new(4, 40.0)]),
    ));
    let mut slots = world.remove_resource::<Slots>().unwrap();
    let at = Anchor {
        entity: anchor,
        centre: Vec2::new(200.0, 0.0),
        velocity: Vec2::ZERO,
        facing: None,
    };
    assert!(
        slots
            .take(&world, user, Vec2::new(150.0, 0.0), SlotKind::Surround, &at)
            .is_some()
    );
    world.insert_resource(slots);
    let slot = describe_agent(&world, user).slot.unwrap();
    assert_eq!((slot.anchor(), slot.kind()), (anchor, SlotKind::Surround));
}

/// The minds rig with patterns, aims, abilities and tokens: a brawler on
/// the `menace` and `lunge` entries whose `brawl` takes a `melee` token
/// before it closes.
fn arena() -> (World, Schedule) {
    let (mut world, mut schedule) = rig();
    PatternPlugin.build(&mut schedule, &mut world);
    AimPlugin.build(&mut schedule, &mut world);
    AbilitiesPlugin.build(&mut schedule, &mut world);
    TokensPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let data = world.resource_mut::<DataRegistry>();
    for (id, value) in [
        ("idle", json!({ "contributors": [{ "walls": {} }] })),
        (
            "menace",
            json!({ "contributors": [
                { "keep_range": { "of": { "object": {} }, "near": 40, "far": 56 } }
            ] }),
        ),
        (
            "lunge",
            json!({ "contributors": [{ "seek": { "of": { "object": {} } } }] }),
        ),
    ] {
        let entry: PatternEntry = serde_json::from_value(value).unwrap();
        data.insert(id, entry);
    }
    data.insert("strike", Ability::new());
    insert_mind(
        &mut world,
        "brawler",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
    insert_behaviour(
        &mut world,
        "brawl",
        json!({ "steps": [{ "attack": {
            "ability": "strike", "kind": "melee", "reach": 24,
            "pressure": "menace", "close": "lunge", "recover": 0.5, "hold": 3
        } }] }),
    );
    (world, schedule)
}

#[test]
fn a_held_token_reads_on_both_sides() {
    let (mut world, mut schedule) = arena();
    let ox = object(
        &mut world,
        Vec2::new(200.0, 200.0),
        vec![Advert::new("fight", "brawl").with_capacity(8)],
    );
    world.insert(ox, AttackTokens::new().with_kind("melee", 1));
    let brawler = world.spawn_with((
        Position(Vec2::new(100.0, 200.0)),
        TopDownMover::new(120.0),
        Pattern::new("idle"),
        Intent::default(),
        Mind::new("brawler"),
        Abilities::new().with(DataRef::by_id("strike")),
    ));
    let mut held = false;
    for _ in 0..60 {
        steps(&mut world, &mut schedule, 1);
        if !describe_agent(&world, brawler).tokens.is_empty() {
            held = true;
            break;
        }
    }
    assert!(held, "the brawler took its token");
    assert_eq!(
        describe_agent(&world, brawler).tokens,
        [(ox, "melee".to_owned())]
    );
    assert_eq!(
        describe_agent(&world, ox).holders,
        [(brawler, "melee".to_owned())]
    );
}

#[test]
fn the_agent_probe_reads_the_first_tagged_and_its_stance() {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    add_relations(&mut world, &mut schedule);
    let guard = world.spawn_with((Relations::new("watch"), Tags::new(["guard"])));
    world.spawn_with((Relations::new("watch"), Tags::new(["guard"])));
    let thief = world.spawn_with((Relations::new("brigands"), Tags::new(["thief"])));
    assert!(set_opinion(&mut world, guard, thief, -40));
    // The table kept to the entries, as a step keeps it.
    schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
    let found = ScriptHooks::read_probe(
        &world,
        "agent",
        &json!({ "tag": "guard", "toward": "thief" }),
    )
    .unwrap();
    assert_eq!(found["entity"], json!(guard.id()));
    assert_eq!(found["faction"], json!("watch"));
    assert_eq!(
        found["opinions"],
        json!([{ "of": thief.id(), "value": -40 }])
    );
    assert_eq!(found["stance"], json!("hostile"));
    assert_eq!(found["meeting"], json!(null));
    assert_eq!(
        ScriptHooks::read_probe(&world, "agent", &json!({ "tag": "nobody" })).unwrap(),
        json!(null)
    );
    assert_eq!(
        ScriptHooks::read_probe(
            &world,
            "agent",
            &json!({ "tag": "guard", "toward": "nobody" })
        )
        .unwrap()["stance"],
        json!(null)
    );
    assert!(
        ScriptHooks::read_probe(&world, "agent", &json!({})).is_err(),
        "`tag` is required"
    );
}

#[test]
#[ignore = "known issue: the agent probe lists no linked counter's opinion"]
fn the_agent_probe_lists_the_linked_counters_opinion_its_stance_reads() {
    use crate::ai::relations::tests::faction;
    use crate::react::counters::Counters;

    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    add_relations(&mut world, &mut schedule);
    faction(&mut world, "wayfarers", json!({ "rated": true }));
    faction(
        &mut world,
        "traders",
        json!({ "opinion": { "counter": "trust" } }),
    );
    world.spawn_with((
        Relations::new("traders"),
        Tags::new(["trader"]),
        Counters::new().with("trust", -30),
    ));
    world.spawn_with((Relations::new("wayfarers"), Tags::new(["wayfarer"])));
    // The table kept to the entries, as a step keeps it.
    schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
    let found = ScriptHooks::read_probe(
        &world,
        "agent",
        &json!({ "tag": "trader", "toward": "wayfarer" }),
    )
    .unwrap();
    assert_eq!(found["stance"], json!("hostile"), "by its `trust` of -30");
    let opinions = found["opinions"].as_array().unwrap();
    assert!(
        opinions
            .iter()
            .any(|opinion| opinion["value"] == json!(-30)),
        "the -30 that makes the stance hostile is listed: {opinions:?}"
    );
}
