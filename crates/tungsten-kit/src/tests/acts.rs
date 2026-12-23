use super::*;
use crate::ai::mind::Mind;
use crate::ai::perception::PerceptionPlugin;
use crate::ai::relations::tests::faction;
use crate::ai::relations::{RelationsPlugin, Stance, opinion};
use crate::chemistry::ChemistryPlugin;
use crate::chemistry::tiles::{Cell, apply};
use crate::damage::effects::{Effect, EffectsPlugin};
use crate::foundation::phases::Phase;
use crate::present::facing::Facing;
use crate::react::cues::{CUES, CueAction, CueEvent, Cues, CuesOnEvent, CuesPlugin, SensedCues};
use crate::sim::SimClock;
use serde_json::json;
use std::rc::Rc;
use tungsten_core::physics::{
    Collider, PhysicsPlugin, Position, RigidBodyBundle, physics_step, teleport,
};
use tungsten_core::{
    AmbientLight, Bundle, CommandBuffer, DataRef, EventQueue, LayerKind, Plugin, Schedule, Stage,
    TileProps, TilemapData, TilemapInstance, TilemapRegistry, system,
};

const DT: f32 = 1.0 / 60.0;

/// The `witnessed` cues the cue system found: subject and other.
#[derive(Default)]
struct Seen(Vec<(Entity, Option<Entity>)>);

/// A game event for the `act` action: subject, other.
struct Bumped(Entity, Entity);

#[allow(clippy::unnecessary_wraps)]
fn bumped(event: &Bumped) -> Option<CueEvent> {
    Some(CueEvent::new(event.0, Vec2::ZERO).with_other(event.1))
}

fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(Seen::default());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    ChemistryPlugin::new().build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    PerceptionPlugin.build(&mut schedule, &mut world);
    RelationsPlugin.build(&mut schedule, &mut world);
    schedule.add(
        Phase::React.stage(),
        Phase::React
            .join(system("seen", |world: &mut World| {
                let seen: Vec<(Entity, Option<Entity>)> = world
                    .resource::<SensedCues>()
                    .0
                    .iter()
                    .filter(|cue| cue.event == WITNESSED)
                    .map(|cue| (cue.subject, cue.other))
                    .collect();
                world.resource_mut::<Seen>().0.extend(seen);
            }))
            .before(CUES),
    );
    schedule.resolve().unwrap();
    act(
        &mut world,
        "theft",
        json!({ "tags": ["act.theft"], "opinion": -30, "victim": -60, "reputation": -10 }),
    );
    (world, schedule)
}

/// The `acts` entry `id`.
fn act(world: &mut World, id: &str, value: serde_json::Value) {
    let entry: ActEntry = serde_json::from_value(value).unwrap();
    world.resource_mut::<DataRegistry>().insert(id, entry);
}

fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

fn steps(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        step(world, schedule);
    }
}

/// The physics index built from where everything stands, so a pass's
/// casts meet the walls.
fn index(world: &mut World) {
    world.resource_mut::<Time>().advance_frame(DT);
    physics_step(world);
}

/// Sight of `range` px that sees only `team.player`: never the rogue, so
/// each witness shows `see` does not gate.
fn sight(range: f32) -> Perception {
    Perception::new().with_sight(range, TagFilter::new().any(["team.player"]))
}

/// A witness at `at` facing right: `perception`, relations of no faction.
fn witness(world: &mut World, at: Vec2, perception: Perception) -> Entity {
    world.spawn_with(
        RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(6.0))).with((
            perception,
            Facing::new(),
            Relations::default(),
        )),
    )
}

/// An actor at `at` tagged `rogue`, a 12 px kinematic body.
fn rogue(world: &mut World, at: Vec2) -> Entity {
    world.spawn_with(
        RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(6.0)))
            .with((Tags::new(["rogue"]),)),
    )
}

/// `holder`'s records: act, actor and whether told, in the order kept.
fn records(world: &World, holder: Entity) -> Vec<(String, Entity, bool)> {
    world
        .get::<Relations>(holder)
        .unwrap()
        .records
        .iter()
        .map(|record| (record.act.clone(), record.actor, record.told))
        .collect()
}

fn kept(world: &World, holder: Entity) -> bool {
    !records(world, holder).is_empty()
}

fn thefts() -> TagFilter {
    TagFilter::new().any(["act.theft"])
}

/// `rows` as a map of 16 px cells at the origin: `#` a wall, `~` a carpet
/// tile with a material on a render layer.
fn map(world: &mut World, rows: &[&str]) {
    let (width, height) = (rows[0].len() as u32, rows.len() as u32);
    let mut data = TilemapData::new(16, 16, width, height);
    let wall = data.add_tile("wall");
    let carpet = data.add_tile("carpet");
    let mut props = TileProps::default();
    props.material = Some("carpet".to_owned());
    data.set_tile_props(carpet, props);
    let walls = data.add_layer("walls", LayerKind::Collision);
    let floor = data.add_layer("floor", LayerKind::Render);
    for (row, text) in rows.iter().enumerate() {
        for (col, mark) in text.chars().enumerate() {
            match mark {
                '#' => data.set_tile(walls, col as u32, row as u32, wall),
                '~' => data.set_tile(floor, col as u32, row as u32, carpet),
                _ => {}
            }
        }
    }
    world
        .resource_mut::<TilemapRegistry>()
        .insert("room".into(), data);
    let placed = world.spawn();
    world.insert(placed, TilemapInstance::new("room", Vec2::ZERO));
}

#[test]
fn the_action_and_make_act_queue_an_act() {
    let (mut world, mut schedule) = rig();
    world.register_event::<Bumped>();
    CuesOnEvent::<Bumped>::new("bumped", bumped).build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let thief = rogue(&mut world, Vec2::ZERO);
    let stall = world.spawn_with((
        Relations::default(),
        Cues::new().on(
            "bumped",
            [CueAction::act("theft").for_other().with_victim()],
        ),
    ));
    assert!(make_act(&mut world, "theft", thief, Some(stall)));
    assert!(
        !make_act(&mut world, "arson", thief, None),
        "no `acts` entry"
    );
    assert_eq!(world.resource::<Acts>().len(), 1);
    step(&mut world, &mut schedule);
    assert!(world.resource::<Acts>().is_empty(), "the pass took it");
    assert_eq!(records(&world, stall), [("theft".to_owned(), thief, false)]);
    // The action: the other's act against the subject, made in the cue
    // phase and witnessed at the next pass.
    world
        .resource_mut::<EventQueue<Bumped>>()
        .send(Bumped(stall, thief));
    step(&mut world, &mut schedule);
    world.flush_events();
    assert_eq!(world.resource::<Acts>().len(), 1, "the cue's, waiting");
    step(&mut world, &mut schedule);
    assert_eq!(records(&world, stall).len(), 2);
    assert_eq!(opinion(&world, stall, thief), -100, "-60 twice, clamped");
}

#[test]
fn the_queue_holds_256_and_counts_the_rest() {
    let (mut world, _) = rig();
    let thief = world.spawn();
    for _ in 0..256 {
        assert!(make_act(&mut world, "theft", thief, None));
    }
    assert!(!make_act(&mut world, "theft", thief, None));
    assert!(!make_act(&mut world, "theft", thief, None));
    let acts = world.resource::<Acts>();
    assert_eq!((acts.len(), acts.dropped()), (256, 2));
    world.remove_resource::<Acts>();
    assert!(!make_act(&mut world, "theft", thief, None), "no queue");
}

#[test]
fn a_witness_sees_by_range_and_cone() {
    let (mut world, mut schedule) = rig();
    let thief = rogue(&mut world, Vec2::new(100.0, 0.0));
    let ahead = witness(&mut world, Vec2::ZERO, sight(150.0).with_cone(90.0));
    let short = witness(&mut world, Vec2::new(0.0, 40.0), sight(60.0));
    let away = witness(
        &mut world,
        Vec2::new(200.0, 0.0),
        sight(150.0).with_cone(90.0),
    );
    let round = witness(&mut world, Vec2::new(200.0, 40.0), sight(150.0));
    let far = witness(&mut world, Vec2::new(400.0, 0.0), sight(150.0));
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    assert!(kept(&world, ahead) && kept(&world, round));
    assert!(!kept(&world, short), "past its range");
    assert!(!kept(&world, away), "behind its cone");
    assert!(!kept(&world, far));
}

#[test]
fn a_wall_or_a_hiding_body_hides_the_act() {
    let (mut world, mut schedule) = rig();
    map(&mut world, &["..........", ".....#....", ".........."]);
    let behind = witness(&mut world, Vec2::new(24.0, 24.0), sight(300.0));
    let below = witness(&mut world, Vec2::new(150.0, 60.0), sight(300.0));
    let posted = witness(&mut world, Vec2::new(230.0, 24.0), sight(300.0));
    world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(190.0, 24.0)),
        Collider::aabb(Vec2::splat(4.0)),
    ));
    let thief = rogue(&mut world, Vec2::new(150.0, 24.0));
    index(&mut world);
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    assert!(!kept(&world, behind), "the wall hides it");
    assert!(!kept(&world, posted), "the static body hides it");
    assert!(kept(&world, below));
}

#[test]
fn the_dark_hides_a_far_act() {
    // No ambient and no light: an act 100 px off stands in the dark, one
    // 40 px off is seen.
    let (mut world, mut schedule) = rig();
    let thief = rogue(&mut world, Vec2::ZERO);
    let dark = |range| sight(range).with_dark(0.2, 48.0);
    let far = witness(&mut world, Vec2::new(-100.0, 0.0), dark(300.0));
    let near = witness(&mut world, Vec2::new(0.0, -40.0), dark(300.0));
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    assert!(!kept(&world, far) && kept(&world, near));
}

#[test]
fn smoke_on_the_ray_hides_the_act() {
    let (mut world, mut schedule) = rig();
    map(&mut world, &["~~~~~~~~~~", "~~~~~~~~~~"]);
    world
        .resource_mut::<DataRegistry>()
        .insert("smoke", Effect::new().with_grant(["tile.smoke"]));
    let smoky = witness(
        &mut world,
        Vec2::new(8.0, 8.0),
        sight(300.0).with_smoke(TagFilter::new().any(["tile.smoke"])),
    );
    let clear_eyed = witness(&mut world, Vec2::new(8.0, 24.0), sight(300.0));
    let thief = rogue(&mut world, Vec2::new(150.0, 8.0));
    let cell = Cell::new(Rc::from("room"), Vec2::ZERO, 1, 5, 0);
    assert!(apply(
        &mut world,
        &cell,
        &DataRef::by_id("smoke"),
        1.0,
        1.0,
        None,
        0
    ));
    steps(&mut world, &mut schedule, 15);
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    assert!(!kept(&world, smoky), "the smoke hides it");
    assert!(kept(&world, clear_eyed), "a sight naming no smoke");
}

#[test]
fn a_witness_whose_eye_reaches_past_its_centres_range_sees_it() {
    // 125 px from its centre, 95 from its eye 30 px ahead: within its 100.
    let (mut world, mut schedule) = rig();
    let thief = rogue(&mut world, Vec2::new(125.0, 0.0));
    let ahead = witness(
        &mut world,
        Vec2::ZERO,
        sight(100.0).with_eye(Vec2::new(30.0, 0.0)),
    );
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    assert!(kept(&world, ahead));
}

#[test]
fn neither_see_nor_stance_gates_a_witness() {
    let (mut world, mut schedule) = rig();
    let thief = rogue(&mut world, Vec2::new(60.0, 0.0));
    let picky = witness(
        &mut world,
        Vec2::ZERO,
        sight(150.0).with_sight_stance(Stance::Hostile),
    );
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    assert!(
        !world.get::<Perception>(picky).unwrap().sees(thief),
        "its look does not see the rogue"
    );
    assert!(kept(&world, picky), "yet it witnesses the act");
}

#[test]
fn the_victim_always_witnesses_and_moves_by_victim() {
    let (mut world, mut schedule) = rig();
    map(&mut world, &["..........", ".....#....", ".........."]);
    let thief = rogue(&mut world, Vec2::new(150.0, 24.0));
    // Behind the wall, with no sight at all.
    let mark = witness(&mut world, Vec2::new(24.0, 24.0), Perception::new());
    let bare = world.spawn_with((Position(Vec2::new(150.0, 40.0)),));
    let onlooker = witness(&mut world, Vec2::new(150.0, 60.0), sight(300.0));
    index(&mut world);
    assert!(make_act(&mut world, "theft", thief, Some(mark)));
    assert!(make_act(&mut world, "theft", thief, Some(bare)));
    step(&mut world, &mut schedule);
    assert_eq!(records(&world, mark), [("theft".to_owned(), thief, false)]);
    assert_eq!(opinion(&world, mark, thief), -60, "by `victim`");
    assert_eq!(opinion(&world, onlooker, thief), -60, "-30 an act");
    assert!(!world.has::<Relations>(bare), "no relations, no record");
    // An act without `victim` moves its victim by `opinion`.
    act(&mut world, "jostle", json!({ "opinion": -5 }));
    assert!(make_act(&mut world, "jostle", thief, Some(mark)));
    step(&mut world, &mut schedule);
    assert_eq!(opinion(&world, mark, thief), -65, "by `opinion`");
}

#[test]
fn records_are_bounded_and_forgotten() {
    let (mut world, mut schedule) = rig();
    act(
        &mut world,
        "slight",
        json!({ "tags": ["act.slight"], "opinion": -1, "forget": 1 }),
    );
    let onlooker = witness(&mut world, Vec2::ZERO, sight(300.0));
    let actors: Vec<Entity> = (0..5)
        .map(|at| rogue(&mut world, Vec2::new(40.0 + 20.0 * at as f32, 0.0)))
        .collect();
    for &actor in &actors {
        assert!(make_act(&mut world, "slight", actor, None));
        step(&mut world, &mut schedule);
    }
    let held: Vec<Entity> = records(&world, onlooker)
        .into_iter()
        .map(|(_, actor, _)| actor)
        .collect();
    assert_eq!(held, actors[1..], "4 kept, the oldest replaced");
    // A told record older than all four replaces none.
    let stale = ActRecord {
        act: "slight".to_owned(),
        actor: actors[0],
        at: -1.0,
        world: None,
        number: 999,
        told: true,
        passed: false,
    };
    assert!(!keep(&mut world, onlooker, stale, true));
    assert_eq!(records(&world, onlooker).len(), 4);
    assert_eq!(records(&world, onlooker)[0].1, actors[1], "none replaced");
    let slights = TagFilter::new().any(["act.slight"]);
    assert!(witnessed(&world, onlooker, actors[4], &slights));
    steps(&mut world, &mut schedule, 61);
    assert!(
        !witnessed(&world, onlooker, actors[4], &slights),
        "forgotten after its second"
    );
    assert!(describe_agent_records(&world, onlooker).is_empty());
}

/// The records `describe_agent` lists for `holder`.
fn describe_agent_records(world: &World, holder: Entity) -> Vec<crate::AgentAct> {
    crate::describe_agent(world, holder).records
}

#[test]
fn reputation_moves_once_a_faction_for_a_rated_actor() {
    let (mut world, mut schedule) = rig();
    let watch = json!({ "reputation": { "counter": "rep_watch", "hostile_below": -20, "friendly_from": 20 } });
    faction(&mut world, "watch", watch);
    faction(
        &mut world,
        "guild",
        json!({ "reputation": { "counter": "rep_guild", "hostile_below": -20, "friendly_from": 20 } }),
    );
    faction(&mut world, "wayfarers", json!({ "rated": true }));
    let member = |world: &mut World, at: Vec2, name: &str| {
        let seer = witness(world, at, sight(300.0));
        world.insert(seer, Relations::new(name));
        seer
    };
    member(&mut world, Vec2::new(0.0, 0.0), "watch");
    member(&mut world, Vec2::new(0.0, 40.0), "watch");
    member(&mut world, Vec2::new(0.0, 80.0), "guild");
    let rated = rogue(&mut world, Vec2::new(80.0, 40.0));
    world.insert(rated, Relations::new("wayfarers"));
    let unrated = rogue(&mut world, Vec2::new(80.0, 0.0));
    assert!(make_act(&mut world, "theft", rated, None));
    assert!(make_act(&mut world, "theft", unrated, None));
    step(&mut world, &mut schedule);
    let counters = world.resource::<Counters>();
    assert_eq!(
        (counters.get("rep_watch"), counters.get("rep_guild")),
        (-10, -10),
        "once a faction, the unrated actor's moving none"
    );
}

#[test]
fn a_witness_mind_falls_due() {
    let (mut world, mut schedule) = rig();
    let thief = rogue(&mut world, Vec2::new(60.0, 0.0));
    let thinker = witness(&mut world, Vec2::ZERO, sight(150.0));
    world.insert(thinker, Mind::new("constable"));
    let blind = witness(&mut world, Vec2::new(0.0, 400.0), sight(150.0));
    world.insert(blind, Mind::new("constable"));
    for entity in [thinker, blind] {
        world.get_mut::<Mind>(entity).unwrap().run.due = false;
    }
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    assert!(world.get::<Mind>(thinker).unwrap().run.due);
    assert!(!world.get::<Mind>(blind).unwrap().run.due);
}

#[test]
fn the_witnessed_input_reads_a_record_of_its_object() {
    let (mut world, mut schedule) = rig();
    let thief = rogue(&mut world, Vec2::new(60.0, 0.0));
    let other = rogue(&mut world, Vec2::new(60.0, 300.0));
    let onlooker = witness(&mut world, Vec2::ZERO, sight(150.0));
    assert!(!witnessed(&world, onlooker, thief, &thefts()));
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    assert!(witnessed(&world, onlooker, thief, &thefts()));
    assert!(
        witnessed(&world, onlooker, thief, &TagFilter::new().any(["act"])),
        "a dotted parent"
    );
    assert!(
        !witnessed(&world, onlooker, other, &thefts()),
        "not its actor"
    );
    assert!(!witnessed(
        &world,
        onlooker,
        thief,
        &TagFilter::new().any(["act.poach"])
    ));
    let input: crate::ai::mind::Input =
        serde_json::from_value(json!({ "witnessed": { "any": ["act.theft"] } })).unwrap();
    assert_eq!(
        serde_json::to_value(&input).unwrap(),
        json!({ "witnessed": { "any": ["act.theft"] } })
    );
    assert!(serde_json::from_value::<crate::ai::mind::Input>(json!({ "witnessed": 3 })).is_err());
    // The load's check: an act's tag, or else a declared one.
    assert!(check_act_tags(&world, "f", &thefts()).is_ok());
    assert!(check_act_tags(&world, "f", &TagFilter::new().any(["act"])).is_ok());
    let missing = check_act_tags(&world, "f", &TagFilter::new().any(["act.arson"]));
    assert!(missing.is_err());
}

#[test]
fn witnessed_fires_with_the_witness_its_subject_and_the_actor_its_other() {
    let (mut world, mut schedule) = rig();
    let thief = rogue(&mut world, Vec2::new(60.0, 0.0));
    let barker = witness(&mut world, Vec2::ZERO, sight(150.0));
    world.insert(
        barker,
        Cues::new().on(WITNESSED, [CueAction::counter_add("barks", 1).for_game()]),
    );
    let mute = witness(&mut world, Vec2::new(0.0, 40.0), sight(150.0));
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    assert!(kept(&world, mute));
    assert_eq!(world.resource::<Seen>().0, [(barker, Some(thief))]);
    assert_eq!(world.resource::<Counters>().get("barks"), 1);
}

#[test]
fn a_told_record_moves_opinion_by_told_once_and_is_never_retold() {
    let (mut world, mut schedule) = rig();
    faction(
        &mut world,
        "watch",
        json!({ "reputation": { "counter": "rep_watch", "hostile_below": -20, "friendly_from": 20 } }),
    );
    faction(&mut world, "wayfarers", json!({ "rated": true }));
    let friends = TagFilter::new().any(["friend"]);
    let teller = witness(
        &mut world,
        Vec2::ZERO,
        sight(150.0).with_share(120.0, friends.clone()),
    );
    // Without sight: told alone. It shares on, but a told record never.
    let friend = witness(
        &mut world,
        Vec2::new(-100.0, 0.0),
        Perception::new()
            .with_sight(1.0, TagFilter::new().any(["team.player"]))
            .with_share(120.0, friends.clone()),
    );
    world.insert(friend, Tags::new(["friend"]));
    world.insert(friend, Relations::new("watch"));
    let further = witness(&mut world, Vec2::new(-200.0, 0.0), Perception::new());
    world.insert(further, Tags::new(["friend"]));
    let thief = rogue(&mut world, Vec2::new(60.0, 0.0));
    world.insert(thief, Relations::new("wayfarers"));
    assert!(make_act(&mut world, "theft", thief, None));
    steps(&mut world, &mut schedule, 30);
    assert_eq!(
        records(&world, teller),
        [("theft".to_owned(), thief, false)]
    );
    assert_eq!(records(&world, friend), [("theft".to_owned(), thief, true)]);
    assert_eq!(opinion(&world, friend, thief), -15, "-30 × 0.5, once");
    assert!(!kept(&world, further), "a told record is never told on");
    // The teller told its record once, at its first look: a listener come
    // into reach since hears nothing.
    assert!(!has_untold(&world, teller));
    let late = witness(&mut world, Vec2::new(-50.0, 0.0), Perception::new());
    world.insert(late, Tags::new(["friend"]));
    steps(&mut world, &mut schedule, 30);
    assert!(!kept(&world, late), "told once");
    assert_eq!(opinion(&world, friend, thief), -15, "moved once");
    assert_eq!(
        world
            .get_resource::<Counters>()
            .map_or(0, |counters| counters.get("rep_watch")),
        0,
        "a told record moves no reputation"
    );
}

#[test]
fn a_gone_actors_act_is_dropped() {
    let (mut world, mut schedule) = rig();
    let thief = rogue(&mut world, Vec2::new(60.0, 0.0));
    let onlooker = witness(&mut world, Vec2::ZERO, sight(150.0));
    assert!(make_act(&mut world, "theft", thief, None));
    world.despawn(thief);
    step(&mut world, &mut schedule);
    assert!(!kept(&world, onlooker));
    assert!(world.resource::<Acts>().is_empty());
    // With no relations at all, the waiting go unwitnessed.
    world.despawn(onlooker);
    let late = rogue(&mut world, Vec2::ZERO);
    assert!(make_act(&mut world, "theft", late, None));
    step(&mut world, &mut schedule);
    assert!(world.resource::<Acts>().is_empty());
}

#[test]
fn the_entry_round_trips_and_refuses_bad_values() {
    let entry: ActEntry = serde_json::from_value(json!({
        "tags": ["act.theft"], "opinion": -30, "victim": -60, "reputation": -10, "told": 0.5, "forget": 30
    }))
    .unwrap();
    let back: ActEntry = serde_json::from_value(serde_json::to_value(&entry).unwrap()).unwrap();
    assert_eq!(back, entry);
    let bare: ActEntry = serde_json::from_value(json!({})).unwrap();
    assert_eq!(
        serde_json::to_value(&bare).unwrap(),
        json!({ "tags": [], "opinion": 0, "reputation": 0, "told": 0.5, "forget": 30.0 })
    );
    for (bad, why) in [
        (json!({ "opinion": 201 }), "opinion: must be -200 to 200"),
        (json!({ "victim": -201 }), "victim: must be -200 to 200"),
        (json!({ "told": 1.5 }), "told: must be 0 to 1"),
        (json!({ "forget": 0 }), "forget: must be finite and above 0"),
        (json!({ "tags": ["Act"] }), "tag name"),
        (json!({ "witness": 1 }), "unknown field"),
    ] {
        let err = serde_json::from_value::<ActEntry>(bad.clone())
            .unwrap_err()
            .to_string();
        assert!(err.contains(why), "{bad}: {err}");
    }
}

#[test]
#[ignore = "known issue: news of a dead actor replaces a live opinion"]
fn news_of_a_gone_actor_evicts_no_live_opinion() {
    let (mut world, mut schedule) = rig();
    let friends = TagFilter::new().any(["friend"]);
    let teller = witness(
        &mut world,
        Vec2::ZERO,
        sight(150.0).with_share(120.0, friends),
    );
    // In the teller's share radius, without sight: told alone, and it keeps
    // one opinion at most, of a friend.
    let listener = witness(&mut world, Vec2::new(-100.0, 0.0), Perception::new());
    world.insert(listener, Tags::new(["friend"]));
    world.insert(listener, Relations::default().with_most(1));
    let pal = world.spawn();
    assert!(crate::ai::relations::set_opinion(
        &mut world, listener, pal, 10
    ));
    let thief = rogue(&mut world, Vec2::new(60.0, 0.0));
    // The teller's first look passes before the act: its next is steps away.
    step(&mut world, &mut schedule);
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    assert!(kept(&world, teller), "the teller witnessed it");
    assert!(!kept(&world, listener), "not told before the teller's look");
    let held = |world: &World| -> Vec<(Entity, i8)> {
        let relations = world.get::<Relations>(listener).unwrap();
        relations
            .opinions
            .iter()
            .map(|opinion| (opinion.of, opinion.value))
            .collect()
    };
    assert_eq!(held(&world), [(pal, 10)]);
    world.despawn(thief);
    steps(&mut world, &mut schedule, 30);
    assert_eq!(
        held(&world),
        [(pal, 10)],
        "news of an actor that is gone (the thief, {thief:?}) replaces no opinion of the living"
    );
}

/// The [`Witnessed`] events sent so far, in order: the rig's steps flush
/// none.
fn sent(world: &World) -> Vec<Witnessed> {
    world
        .resource::<EventQueue<Witnessed>>()
        .iter()
        .cloned()
        .collect()
}

/// A teller at the origin that sees 150 px and tells the `friend`s within
/// 120, a friend 100 px behind it with no sight, told alone, and a thief
/// 60 px ahead of the teller.
fn teller_friend_and_thief(world: &mut World) -> (Entity, Entity, Entity) {
    let friends = TagFilter::new().any(["friend"]);
    let teller = witness(world, Vec2::ZERO, sight(150.0).with_share(120.0, friends));
    let friend = witness(world, Vec2::new(-100.0, 0.0), Perception::new());
    world.insert(friend, Tags::new(["friend"]));
    let thief = rogue(world, Vec2::new(60.0, 0.0));
    (teller, friend, thief)
}

#[test]
fn a_seen_act_sends_witnessed_to_the_victim_and_each_who_sees_it() {
    let (mut world, mut schedule) = rig();
    map(&mut world, &["..........", ".....#....", ".........."]);
    let thief = rogue(&mut world, Vec2::new(150.0, 24.0));
    // The victim behind the wall with no sight, an onlooker that sees the
    // thief, one past its range and a victim with no relations.
    let mark = witness(&mut world, Vec2::new(24.0, 24.0), Perception::new());
    let onlooker = witness(&mut world, Vec2::new(150.0, 60.0), sight(300.0));
    let far = witness(&mut world, Vec2::new(150.0, 400.0), sight(100.0));
    let bare = world.spawn_with((Position(Vec2::new(150.0, 40.0)),));
    index(&mut world);
    steps(&mut world, &mut schedule, 3);
    assert!(sent(&world).is_empty(), "no act, no event");
    let at = now(&world);
    assert!(at > 0.0);
    assert!(make_act(&mut world, "theft", thief, Some(mark)));
    assert!(sent(&world).is_empty(), "sent at the pass, not at the act");
    step(&mut world, &mut schedule);
    let known = |witness: Entity, saw: bool| Witnessed {
        witness,
        act: "theft".to_owned(),
        actor: thief,
        told: false,
        saw,
        at,
        world: None,
    };
    assert_eq!(
        sent(&world),
        [known(mark, false), known(onlooker, true)],
        "the victim, which saw nothing, then each that sees it"
    );
    assert!(!kept(&world, far), "past its range: no record, no event");
    // An act no one keeps a record of sends none, and each is sent once.
    assert!(make_act(&mut world, "theft", thief, Some(bare)));
    world.despawn(onlooker);
    steps(&mut world, &mut schedule, 5);
    assert_eq!(sent(&world).len(), 2);
}

#[test]
fn a_victim_saw_its_actor_only_where_its_sight_does() {
    let (mut world, mut schedule) = rig();
    // A mark facing right that sees 150 px ahead of it, 40 in the dark.
    let eyes = sight(150.0).with_cone(120.0).with_dark(0.25, 40.0);
    let mark = witness(&mut world, Vec2::ZERO, eyes);
    let thief = rogue(&mut world, Vec2::ZERO);
    for (x, ambient, saw) in [
        (-30.0, 1.0, false),
        (100.0, 1.0, true),
        (100.0, 0.0, false),
        (30.0, 0.0, true),
        (200.0, 1.0, false),
    ] {
        world.insert_resource(AmbientLight(glam::Vec3::splat(ambient)));
        teleport(&mut world, thief, Vec2::new(x, 0.0));
        index(&mut world);
        assert!(make_act(&mut world, "theft", thief, Some(mark)));
        step(&mut world, &mut schedule);
        let last = sent(&world).pop().expect("the victim knows of it");
        assert_eq!(
            (last.witness, last.told, last.saw),
            (mark, false, saw),
            "{x} px off, under {ambient}"
        );
    }
    assert_eq!(sent(&world).len(), 5, "each act once");
}

#[test]
fn a_told_act_sends_witnessed_told_once_to_each_new_listener() {
    let (mut world, mut schedule) = rig();
    let (teller, friend, thief) = teller_friend_and_thief(&mut world);
    // A friend in the teller's reach that sees the act itself: it keeps
    // the record already, so the telling sends it nothing.
    let both = witness(&mut world, Vec2::new(0.0, 40.0), sight(150.0));
    world.insert(both, Tags::new(["friend"]));
    steps(&mut world, &mut schedule, 2);
    let at = now(&world);
    assert!(make_act(&mut world, "theft", thief, None));
    steps(&mut world, &mut schedule, 30);
    let events = sent(&world);
    let mut saw: Vec<Entity> = events
        .iter()
        .filter(|event| !event.told)
        .map(|event| event.witness)
        .collect();
    saw.sort_by_key(|entity| entity.id());
    assert_eq!(saw, [teller, both], "each that saw it, once");
    let told: Vec<&Witnessed> = events.iter().filter(|event| event.told).collect();
    assert_eq!(
        told,
        [&Witnessed {
            witness: friend,
            act: "theft".to_owned(),
            actor: thief,
            told: true,
            saw: false,
            at,
            world: None,
        }],
        "the friend alone, told once, after the ones that saw it"
    );
    assert!(events[2].told, "told after it was seen");
    // Told once: a listener come into reach since hears nothing, and the
    // friend no second time.
    let late = witness(&mut world, Vec2::new(-50.0, 0.0), Perception::new());
    world.insert(late, Tags::new(["friend"]));
    steps(&mut world, &mut schedule, 30);
    assert_eq!(sent(&world).len(), 3);
}

#[test]
fn a_told_record_keeps_the_acts_world_time() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(SimClock::new());
    let (teller, friend, thief) = teller_friend_and_thief(&mut world);
    steps(&mut world, &mut schedule, 2);
    world.resource_mut::<SimClock>().set_now(7_200_000);
    let at = now(&world);
    assert!(make_act(&mut world, "theft", thief, None));
    // The pass and the telling come later in world time: the records and
    // the events keep the act's.
    world.resource_mut::<SimClock>().set_now(9_000_000);
    steps(&mut world, &mut schedule, 30);
    let event = |witness: Entity, told: bool| Witnessed {
        witness,
        act: "theft".to_owned(),
        actor: thief,
        told,
        saw: !told,
        at,
        world: Some(7_200_000),
    };
    assert_eq!(sent(&world), [event(teller, false), event(friend, true)]);
    for (holder, told) in [(teller, false), (friend, true)] {
        let record = &world.get::<Relations>(holder).unwrap().records[0];
        assert_eq!(
            (record.told, record.at, record.world),
            (told, at, Some(7_200_000)),
            "the act's game second and world time, not the telling's"
        );
    }
}

#[test]
fn an_act_without_a_sim_clock_carries_no_world_time() {
    let (mut world, mut schedule) = rig();
    assert!(!world.has_resource::<SimClock>());
    let (teller, friend, thief) = teller_friend_and_thief(&mut world);
    assert!(make_act(&mut world, "theft", thief, None));
    steps(&mut world, &mut schedule, 30);
    let events = sent(&world);
    assert_eq!(
        events
            .iter()
            .map(|event| (event.witness, event.told, event.world))
            .collect::<Vec<_>>(),
        [(teller, false, None), (friend, true, None)]
    );
    for holder in [teller, friend] {
        let record = &world.get::<Relations>(holder).unwrap().records[0];
        assert_eq!(record.world, None);
    }
    // An act made once a clock runs carries its time.
    world.insert_resource(SimClock::new());
    world.resource_mut::<SimClock>().set_now(60_000);
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    let last = sent(&world).pop().unwrap();
    assert_eq!(
        (last.witness, last.told, last.world),
        (teller, false, Some(60_000))
    );
}
