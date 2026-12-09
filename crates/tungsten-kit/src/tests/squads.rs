use super::*;
use crate::ai::mind::tests::{counts, insert_behaviour, insert_mind, rig, step};
use crate::ai::mind::{Mind, Scorer};
use crate::ai::smart::{Advert, SmartObject};
use crate::damage::effects::{Effects, EffectsPlugin};
use crate::foundation::tags::TagsPlugin;
use serde_json::json;
use tungsten_core::physics::Position;
use tungsten_core::{DataRegistry, Plugin};

/// The minds rig with squads, effects and the `routed` effect, which grants
/// `squad.routed`.
fn squads_rig() -> (World, Schedule) {
    let (mut world, mut schedule) = rig();
    crate::damage::health::HealthPlugin.build(&mut schedule, &mut world);
    TagsPlugin::new()
        .with_tags(["squad.routed", "team.enemy"])
        .build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    SquadPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let routed: Effect =
        serde_json::from_value(json!({ "duration": 30, "grant": ["squad.routed"] })).unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("routed", routed);
    (world, schedule)
}

fn squad(value: serde_json::Value) -> Squad {
    serde_json::from_value(value).unwrap()
}

/// A member of squad `id` at `at`, with a perception and tags.
fn member(world: &mut World, at: Vec2, value: serde_json::Value) -> Entity {
    world.spawn_with((
        Position(at),
        squad(value),
        Perception::new().with_memory(6.0, 8),
        Tags::new(["team.enemy"]),
        Health::new(10.0),
    ))
}

fn board<'w>(world: &'w World, id: &str) -> &'w SquadBoard {
    world.resource::<Squads>().board(id).expect("a board")
}

fn kill(world: &mut World, entity: Entity) {
    let dead: Health = serde_json::from_value(json!({ "max": 10.0, "current": 0.0 })).unwrap();
    world.insert(entity, dead);
}

fn foe(world: &mut World, at: Vec2) -> Entity {
    world.spawn_with((Position(at), Tags::new(["team.player"])))
}

const MORALE: f32 = 0.25;

/// A squad of `count` members, losing a quarter a death, breaking under a
/// half.
fn quartered(world: &mut World, count: usize) -> Vec<Entity> {
    (0..count)
        .map(|k| {
            member(
                world,
                Vec2::new(k as f32 * 20.0, 0.0),
                json!({ "id": "a", "morale": { "loss": MORALE, "below": 0.5, "effect": "routed" } }),
            )
        })
        .collect()
}

#[test]
fn members_with_one_id_form_one_squad_in_entity_order() {
    let (mut world, mut schedule) = squads_rig();
    let first = member(
        &mut world,
        Vec2::ZERO,
        json!({ "id": "a", "hostile": { "any": ["team.player"] } }),
    );
    let other = member(&mut world, Vec2::new(50.0, 0.0), json!({ "id": "b" }));
    let second = member(&mut world, Vec2::new(100.0, 0.0), json!({ "id": "a" }));
    step(&mut world, &mut schedule);
    assert_eq!(board(&world, "a").members(), [first, second]);
    assert_eq!(board(&world, "b").members(), [other]);
    assert_eq!(squad_of(&world, second).map(SquadBoard::id), Some("a"));
    assert_eq!(world.resource::<Squads>().boards().count(), 2);
    // The first member's `hostile` holds for the board: a friend's record
    // is told to no one.
    let friend = world.spawn_with((Position(Vec2::ZERO), Tags::new(["team.enemy"])));
    world.get_mut::<Perception>(second).unwrap().remember(
        Some(friend),
        Vec2::ZERO,
        Sense::Seen,
        0.1,
    );
    step(&mut world, &mut schedule);
    assert!(board(&world, "a").threat().is_none());
}

#[test]
fn the_freshest_hostile_record_is_told_to_every_member() {
    let (mut world, mut schedule) = squads_rig();
    let hostile = json!({ "id": "a", "hostile": { "any": ["team.player"] } });
    let lookout = member(&mut world, Vec2::ZERO, hostile.clone());
    let rear = member(&mut world, Vec2::new(300.0, 0.0), hostile);
    let (old, new) = (
        foe(&mut world, Vec2::new(-50.0, 0.0)),
        foe(&mut world, Vec2::new(-80.0, 0.0)),
    );
    let perception = world.get_mut::<Perception>(lookout).unwrap();
    perception.remember(Some(old), Vec2::new(-50.0, 0.0), Sense::Seen, 2.0);
    perception.remember(Some(new), Vec2::new(-80.0, 0.0), Sense::Heard, 0.5);
    step(&mut world, &mut schedule);
    let threat = board(&world, "a").threat().expect("told");
    assert_eq!(
        (threat.target(), threat.point(), threat.age()),
        (Some(new), Vec2::new(-80.0, 0.0), 0.5)
    );
    let told: Vec<(Option<Entity>, Sense)> = world
        .get::<Perception>(rear)
        .unwrap()
        .memory()
        .iter()
        .map(|record| (record.target(), record.sense()))
        .collect();
    assert_eq!(told, [(Some(new), Sense::Told)]);
}

#[test]
fn a_new_threat_makes_every_member_rethink() {
    let (mut world, mut schedule) = squads_rig();
    insert_mind(
        &mut world,
        "idle",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }],
        "recheck": { "near": 60, "far": 60 } }),
    );
    let members: Vec<Entity> = (0..3)
        .map(|k| {
            let entity = member(
                &mut world,
                Vec2::new(k as f32 * 10.0, 0.0),
                json!({ "id": "a" }),
            );
            world.insert(entity, Mind::new("idle"));
            entity
        })
        .collect();
    world.spawn_with((
        Position(Vec2::new(5.0, 5.0)),
        SmartObject::new([Advert::new("sit", "loiter").with_capacity(3)]),
    ));
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world).choices(), 3, "each chose once");
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world).choices(), 3, "a minute to its recheck");
    let intruder = foe(&mut world, Vec2::new(-100.0, 0.0));
    world.get_mut::<Perception>(members[0]).unwrap().remember(
        Some(intruder),
        Vec2::new(-100.0, 0.0),
        Sense::Seen,
        0.0,
    );
    step(&mut world, &mut schedule);
    assert_eq!(
        counts(&world).choices(),
        6,
        "a new target: every member rethinks"
    );
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world).choices(), 6, "the same target: no more");
}

#[test]
fn morale_falls_by_its_loss_for_each_member_that_dies() {
    let (mut world, mut schedule) = squads_rig();
    let squad = quartered(&mut world, 4);
    step(&mut world, &mut schedule);
    assert_eq!(
        (board(&world, "a").losses(), board(&world, "a").morale()),
        (0, 1.0)
    );
    kill(&mut world, squad[1]);
    step(&mut world, &mut schedule);
    assert_eq!(
        (board(&world, "a").losses(), board(&world, "a").morale()),
        (1, 0.75)
    );
    assert_eq!(board(&world, "a").members(), [squad[0], squad[2], squad[3]]);
    step(&mut world, &mut schedule);
    assert_eq!(board(&world, "a").losses(), 1, "each death counts once");
}

#[test]
fn a_casualty_despawned_by_its_killed_cue_still_counts() {
    let (mut world, mut schedule) = squads_rig();
    let squad = quartered(&mut world, 3);
    step(&mut world, &mut schedule);
    // The lethal hit goes out and a `killed` cue despawns the body in the
    // same step, before the squads' next pass sees it dead.
    world
        .resource_mut::<EventQueue<Damaged>>()
        .send(Damaged::new(squad[0], 10.0, true));
    world.despawn(squad[0]);
    step(&mut world, &mut schedule);
    assert_eq!(board(&world, "a").losses(), 1);
    assert_eq!(board(&world, "a").members(), [squad[1], squad[2]]);
}

#[test]
fn morale_at_its_below_line_does_not_break() {
    let (mut world, mut schedule) = squads_rig();
    let squad = quartered(&mut world, 4);
    step(&mut world, &mut schedule);
    kill(&mut world, squad[0]);
    kill(&mut world, squad[1]);
    step(&mut world, &mut schedule);
    assert_eq!(board(&world, "a").morale(), 0.5);
    assert!(!board(&world, "a").broken(), "0.5 is not under 0.5");
    kill(&mut world, squad[2]);
    step(&mut world, &mut schedule);
    assert!(board(&world, "a").broken(), "0.25 is");
}

#[test]
fn a_member_despawned_alive_leaves_without_a_loss() {
    let (mut world, mut schedule) = squads_rig();
    let squad = quartered(&mut world, 3);
    step(&mut world, &mut schedule);
    world.despawn(squad[2]);
    step(&mut world, &mut schedule);
    assert_eq!(board(&world, "a").losses(), 0);
    assert_eq!(board(&world, "a").members(), [squad[0], squad[1]]);
}

#[test]
fn the_break_applies_its_effect_once_and_every_member_rethinks() {
    let (mut world, mut schedule) = squads_rig();
    insert_mind(
        &mut world,
        "idle",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }],
        "recheck": { "near": 60, "far": 60 } }),
    );
    let squad = quartered(&mut world, 4);
    for &member in &squad {
        world.insert(member, Mind::new("idle"));
    }
    world.spawn_with((
        Position(Vec2::new(5.0, 5.0)),
        SmartObject::new([Advert::new("sit", "loiter").with_capacity(4)]),
    ));
    step(&mut world, &mut schedule);
    let choices = counts(&world).choices();
    kill(&mut world, squad[0]);
    kill(&mut world, squad[1]);
    kill(&mut world, squad[2]);
    step(&mut world, &mut schedule);
    assert!(board(&world, "a").broken());
    assert_eq!(
        counts(&world).choices(),
        choices + 1,
        "the one living member rethinks"
    );
    step(&mut world, &mut schedule);
    let effects = world.get::<Effects>(squad[3]).expect("routed");
    assert!(effects.has("routed"));
    assert_eq!(effects.instances().count(), 1);
    assert!(world.get::<Tags>(squad[3]).unwrap().has("squad.routed"));
    for member in &squad[..3] {
        assert!(
            world
                .get::<Effects>(*member)
                .is_none_or(|effects| !effects.has("routed")),
            "the dead take none"
        );
    }
    // It breaks once.
    steps_n(&mut world, &mut schedule, 5);
    assert_eq!(
        world.get::<Effects>(squad[3]).unwrap().instances().count(),
        1
    );
}

fn steps_n(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        step(world, schedule);
    }
}

#[test]
fn flank_reads_the_squads_centre() {
    let (mut world, mut schedule) = squads_rig();
    insert_behaviour(
        &mut world,
        "stay",
        json!({ "steps": [{ "wait": "rethink" }] }),
    );
    let left = member(&mut world, Vec2::new(0.0, 0.0), json!({ "id": "a" }));
    member(&mut world, Vec2::new(200.0, 0.0), json!({ "id": "a" }));
    let intruder = foe(&mut world, Vec2::new(100.0, 100.0));
    world.get_mut::<Perception>(left).unwrap().remember(
        Some(intruder),
        Vec2::new(100.0, 100.0),
        Sense::Seen,
        0.0,
    );
    step(&mut world, &mut schedule);
    assert_eq!(board(&world, "a").centre(), Vec2::new(100.0, 0.0));
    let rule: crate::ai::mind::MindEntry = serde_json::from_value(json!({
        "considerations": [{ "input": "flank", "curve": "falloff" }]
    }))
    .unwrap();
    let mind = Mind::new("x");
    let scorer = Scorer::new(&world, left, &mind, &rule, Vec2::ZERO).unwrap();
    let advert = Advert::new("x", "loiter");
    let read = |spot: Vec2| {
        scorer
            .score(&advert, Entity::PLACEHOLDER, None, true, spot)
            .unwrap()
            .read[0]
            .unwrap()
            .raw
    };
    // The line runs from the threat to the squad's centre, not to its own
    // centre at the origin: a spot east of the threat is 90° off it.
    assert!((read(Vec2::new(200.0, 100.0)) - 90.0).abs() < 1e-4);
    assert!(read(Vec2::new(100.0, 50.0)).abs() < 1e-4, "on the line");
}

#[test]
fn a_board_with_no_members_is_dropped() {
    let (mut world, mut schedule) = squads_rig();
    let squad = quartered(&mut world, 2);
    member(&mut world, Vec2::ZERO, json!({ "id": "b" }));
    step(&mut world, &mut schedule);
    for member in squad {
        world.despawn(member);
    }
    step(&mut world, &mut schedule);
    assert!(world.resource::<Squads>().board("a").is_none());
    assert!(world.resource::<Squads>().board("b").is_some());
}

#[test]
fn squads_idle_without_members() {
    let (mut world, mut schedule) = squads_rig();
    let lone = world.spawn_with((Position(Vec2::ZERO), Health::new(10.0)));
    world
        .resource_mut::<EventQueue<Damaged>>()
        .send(Damaged::new(lone, 10.0, true));
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<Squads>().boards().count(), 0);
    // A squad formed later counts no death from before it.
    let squad = quartered(&mut world, 2);
    step(&mut world, &mut schedule);
    assert_eq!(board(&world, "a").losses(), 0);
    assert_eq!(board(&world, "a").members(), squad.as_slice());
}

#[test]
fn the_squad_probe_reads_its_board() {
    use tungsten_core::script::ScriptHooks;
    let (mut world, mut schedule) = squads_rig();
    let squad = quartered(&mut world, 3);
    step(&mut world, &mut schedule);
    kill(&mut world, squad[0]);
    step(&mut world, &mut schedule);
    let read = ScriptHooks::read_probe(&world, "squad", &json!({ "id": "a" })).unwrap();
    assert_eq!(read["members"], json!(2));
    assert_eq!(read["losses"], json!(1));
    assert_eq!(read["morale"], json!(0.75));
    assert_eq!(read["broken"], json!(false));
    assert_eq!(read["threat"], Value::Null);
    assert_eq!(read["centre"], json!([30.0, 0.0]));
    let none = ScriptHooks::read_probe(&world, "squad", &json!({ "id": "z" })).unwrap();
    assert_eq!(none, Value::Null);
}

#[test]
fn a_restore_into_the_same_world_drops_the_broken_board() {
    use tungsten_core::save::{self, capture_world, restore_world};

    #[derive(Debug, Clone, Copy)]
    struct Marker;

    let (mut world, mut schedule) = squads_rig();
    let squad = quartered(&mut world, 4);
    for (k, &member) in squad.iter().enumerate() {
        save::name(&mut world, member, None, &format!("m{k}")).unwrap();
    }
    step(&mut world, &mut schedule);
    let saved = capture_world(&world).unwrap();
    // Three fall to lethal hits, their corpses despawned at once.
    for &member in &squad[..3] {
        world
            .resource_mut::<EventQueue<Damaged>>()
            .send(Damaged::new(member, 10.0, true));
        world.despawn(member);
    }
    step(&mut world, &mut schedule);
    assert!(board(&world, "a").broken());
    restore_world(&mut world, &saved, &(Marker,)).unwrap();
    assert_eq!(world.resource::<Squads>().boards().count(), 0);
    step(&mut world, &mut schedule);
    let whole = board(&world, "a");
    // Afresh from the members present: no loss, no break. (Its fallen come
    // back as members only by a room's spawn, `squad` being unsaved.)
    assert_eq!(
        (whole.broken(), whole.losses(), whole.morale()),
        (false, 0, 1.0)
    );
    assert_eq!(whole.members(), [squad[3]]);
}

#[test]
fn a_board_holds_hostile_by_each_members_stance() {
    use crate::ai::relations::Relations;
    let (mut world, mut schedule) = squads_rig();
    crate::ai::relations::tests::add_relations(&mut world, &mut schedule);
    // Squad `a` holds hostile by stance, `b` by tags alone; each has a
    // watchman and a brigand.
    let by_stance =
        json!({ "id": "a", "hostile": { "any": ["team.player"], "stance": "hostile" } });
    let by_tags = json!({ "id": "b", "hostile": { "any": ["team.player"] } });
    let members: Vec<Entity> = [
        (by_stance.clone(), "watch"),
        (by_stance, "brigands"),
        (by_tags.clone(), "watch"),
        (by_tags, "brigands"),
    ]
    .into_iter()
    .enumerate()
    .map(|(at, (value, faction))| {
        let entity = member(&mut world, Vec2::new(at as f32 * 100.0, 0.0), value);
        world.insert(entity, Relations::new(faction));
        entity
    })
    .collect();
    let raider = foe(&mut world, Vec2::new(-50.0, 0.0));
    world.insert(raider, Relations::new("brigands"));
    let townsman = foe(&mut world, Vec2::new(-80.0, 0.0));
    step(&mut world, &mut schedule);
    // Each watchman saw the raider long ago and the townsman just now; each
    // brigand, the raider a while ago.
    for pair in members.chunks(2) {
        let perception = world.get_mut::<Perception>(pair[0]).unwrap();
        perception.remember(Some(raider), Vec2::new(-50.0, 0.0), Sense::Seen, 2.0);
        perception.remember(Some(townsman), Vec2::new(-80.0, 0.0), Sense::Seen, 0.1);
        world.get_mut::<Perception>(pair[1]).unwrap().remember(
            Some(raider),
            Vec2::new(-60.0, 0.0),
            Sense::Seen,
            0.5,
        );
    }
    step(&mut world, &mut schedule);
    let threat = |id: &str| {
        board(&world, id)
            .threat()
            .map(|threat| (threat.target(), threat.point()))
    };
    assert_eq!(
        threat("a"),
        Some((Some(raider), Vec2::new(-50.0, 0.0))),
        "the watchman's: its brigand holds the raider friendly, it the townsman neutral"
    );
    assert_eq!(
        threat("b"),
        Some((Some(townsman), Vec2::new(-80.0, 0.0))),
        "by tags alone, the freshest"
    );
}

#[test]
#[ignore = "known issue: a squad's break rethinks before its effect lands"]
fn a_breaks_rethink_chooses_with_its_effect_applied() {
    use crate::story::condition::Condition;
    let (mut world, mut schedule) = squads_rig();
    insert_mind(
        &mut world,
        "trooper",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }],
        "recheck": { "near": 60, "far": 60 } }),
    );
    let rule = json!({ "id": "a", "morale": { "loss": 0.6, "below": 0.5, "effect": "routed" } });
    let fallen = member(&mut world, Vec2::ZERO, rule.clone());
    let survivor = member(&mut world, Vec2::new(20.0, 0.0), rule);
    world.insert(survivor, Mind::new("trooper"));
    // The way out is offered to the routed alone.
    let routed = Condition::tags(TagFilter::new().all(["squad.routed"])).for_other();
    let exit = world.spawn_with((
        Position(Vec2::new(60.0, 0.0)),
        SmartObject::new([Advert::new("flee", "loiter").with_when(routed)]),
    ));
    step(&mut world, &mut schedule);
    let chosen = world.get::<Mind>(survivor).unwrap();
    assert_eq!(chosen.behaviour(), None, "unrouted, it is offered nothing");
    let choices = counts(&world).choices();
    kill(&mut world, fallen);
    step(&mut world, &mut schedule);
    assert!(board(&world, "a").broken());
    step(&mut world, &mut schedule);
    assert!(world.get::<Tags>(survivor).unwrap().has("squad.routed"));
    assert!(counts(&world).choices() > choices, "the break's rethink");
    assert_eq!(
        world.get::<Mind>(survivor).unwrap().object(),
        Some(exit),
        "the break's rethink reads the rout: the survivor flees"
    );
}
