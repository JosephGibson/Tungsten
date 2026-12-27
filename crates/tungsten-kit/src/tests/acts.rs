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
        point: None,
        number: 0,
        told: true,
        teller: None,
        lie: false,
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
        point: Some(Vec2::new(150.0, 24.0)),
        number: 1,
        teller: None,
        lie: false,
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
fn a_record_says_where_and_when_its_act_was_done() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(SimClock::new());
    // A mark with no sight, and an onlooker where the thief is by the pass.
    let mark = witness(&mut world, Vec2::ZERO, Perception::new());
    let onlooker = witness(&mut world, Vec2::new(320.0, 40.0), sight(100.0));
    let thief = rogue(&mut world, Vec2::new(20.0, 0.0));
    step(&mut world, &mut schedule);
    // Made at three, as a storyteller's rule makes one inside a skip, whose
    // end at eight has stood the thief elsewhere.
    world.resource_mut::<SimClock>().set_now(3 * 3_600_000);
    assert!(make_act(&mut world, "theft", thief, Some(mark)));
    world.resource_mut::<SimClock>().set_now(8 * 3_600_000);
    teleport(&mut world, thief, Vec2::new(320.0, 0.0));
    step(&mut world, &mut schedule);
    let (at, hour) = (Some(Vec2::new(20.0, 0.0)), Some(3 * 3_600_000));
    let known: Vec<_> = sent(&world)
        .iter()
        .map(|known| (known.witness, known.saw, known.point, known.world))
        .collect();
    assert_eq!(known, [(mark, false, at, hour), (onlooker, true, at, hour)]);
    for holder in [mark, onlooker] {
        assert_eq!(only(&world, holder).point, at);
    }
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
            point: Some(Vec2::new(60.0, 0.0)),
            number: 1,
            teller: Some(teller),
            lie: false,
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
        point: Some(Vec2::new(60.0, 0.0)),
        number: 1,
        teller: told.then_some(teller),
        lie: false,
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

/// A character with relations and nothing else, saved outside any area.
fn named(world: &mut World, name: &str, relations: Relations) -> Entity {
    let entity = world.spawn_with((relations,));
    tungsten_core::save::name(world, entity, None, name).unwrap();
    entity
}

/// `holder`'s only record.
fn only(world: &World, holder: Entity) -> crate::AgentAct {
    let mut records = describe_agent_records(world, holder);
    assert_eq!(records.len(), 1, "{records:?}");
    records.pop().unwrap()
}

#[test]
fn a_report_is_kept_told_with_its_teller() {
    let (mut world, mut schedule) = rig();
    faction(
        &mut world,
        "watch",
        json!({ "reputation": { "counter": "rep_watch", "hostile_below": -20, "friendly_from": 20 } }),
    );
    let teller = witness(&mut world, Vec2::ZERO, sight(150.0));
    let thief = rogue(&mut world, Vec2::new(60.0, 0.0));
    // Out of every reach: a report crosses the town.
    let [warden, prior] = [2000.0, 4000.0].map(|x| {
        let far = witness(&mut world, Vec2::new(x, 0.0), Perception::new());
        world.insert(far, Relations::new("watch"));
        far
    });
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    let seen = only(&world, teller);
    assert_eq!((seen.number, seen.told, seen.teller), (1, false, None));
    assert_eq!(seen.point, Some(Vec2::new(60.0, 0.0)));
    assert!(!tell(&mut world, teller, warden, 2), "no act so numbered");
    assert!(
        !tell(&mut world, warden, teller, 1),
        "one it knows nothing of"
    );
    assert!(!tell(&mut world, teller, teller, 1), "itself");
    assert!(tell(&mut world, teller, warden, 1));
    assert!(!tell(&mut world, teller, warden, 1), "it keeps it already");
    let heard = only(&world, warden);
    assert_eq!(
        (heard.at, heard.world, heard.point, heard.number),
        (seen.at, seen.world, seen.point, 1),
        "the act's own"
    );
    assert_eq!(
        (heard.told, heard.teller, heard.lie),
        (true, Some(teller), false)
    );
    assert_eq!(opinion(&world, warden, thief), -15, "by `told`");
    // Told on, second hand, by whoever keeps it.
    assert!(tell(&mut world, warden, prior, 1));
    assert_eq!(only(&world, prior).teller, Some(warden));
    assert!(
        !tell(&mut world, warden, thief, 1),
        "its actor, no relations"
    );
    world.insert(thief, Relations::default());
    assert!(!tell(&mut world, warden, thief, 1), "its actor");
    let events: Vec<(Entity, Option<Entity>)> = sent(&world)
        .iter()
        .map(|event| (event.witness, event.teller))
        .collect();
    assert_eq!(
        events,
        [
            (teller, None),
            (warden, Some(teller)),
            (prior, Some(warden))
        ]
    );
    assert!(
        world
            .get_resource::<Counters>()
            .is_none_or(|counters| counters.get("rep_watch") == 0),
        "no reputation"
    );
    assert!(has_untold(&world, teller), "its own sharing is apart");
}

#[test]
fn a_lie_is_told_as_an_act_and_marked_one() {
    let (mut world, mut schedule) = rig();
    let [liar, warden, prior, baker, bare] = [(); 5].map(|()| world.spawn());
    for holder in [liar, warden, prior, baker] {
        world.insert(holder, Relations::default());
    }
    step(&mut world, &mut schedule);
    assert_eq!(
        tell_lie(&mut world, liar, warden, "arson", baker, None),
        None
    );
    assert_eq!(tell_lie(&mut world, liar, bare, "theft", baker, None), None);
    assert_eq!(
        tell_lie(&mut world, liar, baker, "theft", baker, None),
        None
    );
    assert_eq!(tell_lie(&mut world, liar, liar, "theft", baker, None), None);
    let point = Some(Vec2::new(8.0, 16.0));
    let told = tell_lie(&mut world, liar, warden, "theft", baker, point);
    assert_eq!(told, Some(1), "a refusal takes no number");
    let heard = only(&world, warden);
    assert_eq!(
        (heard.told, heard.lie, heard.teller),
        (true, true, Some(liar))
    );
    assert_eq!((heard.at, heard.point), (now(&world), point));
    assert_eq!(opinion(&world, warden, baker), -15);
    assert!(!kept(&world, liar), "the liar keeps none");
    assert!(tell(&mut world, warden, prior, 1), "in good faith");
    let heard = only(&world, prior);
    assert_eq!((heard.lie, heard.teller), (true, Some(warden)));
    let nowhere = Some(Vec2::new(8.0, f32::NAN));
    assert_eq!(
        tell_lie(&mut world, liar, warden, "theft", baker, nowhere),
        Some(2)
    );
    let heard = describe_agent_records(&world, warden);
    assert_eq!(heard[1].point, None, "no place, which no save could hold");
}

#[test]
fn relations_say_how_many_acts_a_holder_keeps_and_how_long() {
    let hour = 3_600_000;
    let (mut world, mut schedule) = rig();
    let [bell, clerk, passer] = [(); 3].map(|()| world.spawn_with((Relations::default(),)));
    world.insert(clerk, Relations::default().with_acts(6).with_keep(48.0));
    let baker = world.spawn();
    world.insert_resource(SimClock::new());
    for _ in 0..8 {
        for holder in [clerk, passer] {
            tell_lie(&mut world, bell, holder, "theft", baker, None).unwrap();
        }
        step(&mut world, &mut schedule);
    }
    let count = |world: &World, holder| describe_agent_records(world, holder).len();
    assert_eq!([clerk, passer].map(|holder| count(&world, holder)), [6, 4]);
    // The passer forgets by the act's 30 game seconds, the clerk by the
    // world's hours, slept or walked.
    let theft = TagFilter::new().any(["act.theft"]);
    let day = world.resource::<SimClock>().calendar_in_use().day_ms();
    let hours = u64::from(
        world
            .resource::<SimClock>()
            .calendar_in_use()
            .hours_per_day(),
    );
    assert_eq!(day / hours, hour);
    steps(&mut world, &mut schedule, 31 * 60);
    assert_eq!([clerk, passer].map(|holder| count(&world, holder)), [6, 0]);
    world.resource_mut::<SimClock>().set_now(48 * hour - 1);
    assert!(witnessed(&world, clerk, baker, &theft));
    world.resource_mut::<SimClock>().set_now(48 * hour);
    assert!(!witnessed(&world, clerk, baker, &theft));
    assert_eq!(count(&world, clerk), 0);
    // Without a sim clock an hour is 3,600 game seconds.
    world.remove_resource::<SimClock>();
    world.insert(clerk, Relations::default().with_keep(0.001));
    tell_lie(&mut world, bell, clerk, "theft", baker, None).unwrap();
    steps(&mut world, &mut schedule, 210);
    assert_eq!(count(&world, clerk), 1, "3.5 s of 3.6");
    steps(&mut world, &mut schedule, 10);
    assert_eq!(count(&world, clerk), 0);
}

#[test]
fn news_its_listener_would_have_forgotten_teaches_it_nothing() {
    let (mut world, mut schedule) = rig();
    let [bell, clerk, deputy, early, late] =
        [(); 5].map(|()| world.spawn_with((Relations::default(),)));
    for holder in [clerk, deputy] {
        world.insert(holder, Relations::default().with_keep(48.0));
    }
    let baker = world.spawn();
    let number = tell_lie(&mut world, bell, clerk, "theft", baker, None).unwrap();
    // A theft is kept 30 game seconds by whoever says no hours.
    steps(&mut world, &mut schedule, 29 * 60);
    assert!(tell(&mut world, clerk, early, number));
    assert_eq!(opinion(&world, early, baker), -15);
    steps(&mut world, &mut schedule, 2 * 60);
    let events = sent(&world).len();
    assert!(!tell(&mut world, clerk, late, number), "31 s old");
    assert!(!kept(&world, late));
    assert_eq!(opinion(&world, late, baker), 0);
    assert_eq!(sent(&world).len(), events, "and no word of it is sent");
    // One who keeps acts as long as its teller hears it still.
    assert!(tell(&mut world, clerk, deputy, number));
    assert_eq!(opinion(&world, deputy, baker), -15);
    assert_eq!(sent(&world).len(), events + 1);
}

#[test]
fn a_full_listener_keeps_the_newest_by_the_acts_numbers() {
    // Two acts hours apart inside one skip, where the game's seconds stand.
    let (mut world, mut schedule) = rig();
    world.insert_resource(SimClock::new());
    let [bell, clerk] = [(); 2].map(|()| world.spawn_with((Relations::default(),)));
    let [first, second] = [(); 2].map(|()| world.spawn_with((Relations::default().with_acts(1),)));
    let baker = world.spawn();
    step(&mut world, &mut schedule);
    let [older, newer] = [1, 2].map(|hour| {
        world.resource_mut::<SimClock>().set_now(hour * 3_600_000);
        tell_lie(&mut world, bell, clerk, "theft", baker, None).unwrap()
    });
    assert!(tell(&mut world, clerk, first, newer));
    assert!(
        !tell(&mut world, clerk, first, older),
        "older than all it keeps"
    );
    assert!(tell(&mut world, clerk, second, older));
    assert!(
        tell(&mut world, clerk, second, newer),
        "in the older's place"
    );
    for listener in [first, second] {
        assert_eq!(only(&world, listener).number, newer);
    }
}

#[test]
fn an_act_seen_is_kept_over_news_told_while_it_waited() {
    // An act waits for its witnesses, a step or a whole skip, and what is
    // told meanwhile takes a later number.
    let (mut world, mut schedule) = rig();
    let mark = world.spawn_with((Relations::default().with_acts(1),));
    let [bell, baker, thief] = [(); 3].map(|()| world.spawn());
    assert!(make_act(&mut world, "theft", thief, Some(mark)));
    let told = tell_lie(&mut world, bell, mark, "theft", baker, None);
    assert_eq!((told, only(&world, mark).number), (Some(2), 2));
    step(&mut world, &mut schedule);
    assert_eq!(opinion(&world, mark, thief), -60, "it was the victim");
    assert_eq!(only(&world, mark).number, 1, "in the news's place");
}

#[test]
fn a_save_from_before_records_loads_and_a_newer_builds_is_refused() {
    use tungsten_core::save::{WorldSave, capture_world, restore_world};
    #[derive(Debug, Clone, Copy)]
    struct Restored;

    let cast =
        |world: &mut World| ["clerk", "baker"].map(|name| named(world, name, Relations::default()));
    let (mut world, mut schedule) = rig();
    let [clerk, baker] = cast(&mut world);
    step(&mut world, &mut schedule);
    add_opinion(&mut world, clerk, baker, -15);
    let written = serde_json::to_value(capture_world(&world).unwrap()).unwrap();
    assert_eq!(written["versions"]["components"]["relations"], json!(2));
    let load = |version: u32| {
        let mut edited = written.clone();
        edited["versions"]["components"]["relations"] = json!(version);
        let save: WorldSave = serde_json::from_value(edited).unwrap();
        let (mut loaded, _) = rig();
        let [clerk, baker] = cast(&mut loaded);
        let read = restore_world(&mut loaded, &save, &(Restored,)).is_ok();
        (read, opinion(&loaded, clerk, baker))
    };
    assert_eq!(load(1), (true, -15), "the opinions as they were");
    assert_eq!(load(3), (false, 0));
}

#[test]
fn a_told_record_is_kept_through_a_save() {
    use tungsten_core::save::{capture_world, restore_world};
    #[derive(Debug, Clone, Copy)]
    struct Restored;

    let cast = |world: &mut World| {
        let clerk = Relations::default().with_acts(8).with_keep(24.0);
        [
            named(world, "clerk", clerk),
            named(world, "gossip", Relations::default()),
            named(world, "baker", Relations::default()),
        ]
    };
    let (mut world, mut schedule) = rig();
    world.insert_resource(SimClock::new());
    let [clerk, gossip, baker] = cast(&mut world);
    let stranger = world.spawn_with((Relations::default(),));
    steps(&mut world, &mut schedule, 90);
    world.resource_mut::<SimClock>().set_now(7_200_000);
    let point = Some(Vec2::new(3.0, 4.0));
    tell_lie(&mut world, gossip, clerk, "theft", baker, point).unwrap();
    tell_lie(&mut world, stranger, clerk, "theft", baker, None).unwrap();
    tell_lie(&mut world, gossip, clerk, "theft", stranger, None).unwrap();
    steps(&mut world, &mut schedule, 30);
    let before = describe_agent_records(&world, clerk);
    assert_eq!(before.len(), 3);
    let saved = capture_world(&world).unwrap();

    // A session that has run for less, then one that has run for longer.
    for ran in [1, 600] {
        let (mut loaded, mut loaded_schedule) = rig();
        loaded.insert_resource(SimClock::new());
        let [clerk, gossip, baker] = cast(&mut loaded);
        steps(&mut loaded, &mut loaded_schedule, ran);
        restore_world(&mut loaded, &saved, &(Restored,)).unwrap();
        loaded.resource_mut::<SimClock>().set_now(7_200_000);
        let held = describe_agent_records(&loaded, clerk);
        assert_eq!(held.len(), 2, "the one of a stranger, never saved, dropped");
        assert_eq!(
            (held[0].actor, held[0].teller, held[0].point),
            (baker, Some(gossip), point)
        );
        assert_eq!(held[1].teller, None, "its teller did not come back");
        for (held, before) in held.iter().zip(&before) {
            assert_eq!(
                (held.number, held.world, held.told, held.lie),
                (before.number, before.world, true, true)
            );
            assert!((held.at - before.at).abs() < 0.001);
        }
        // The clock runs on and no number is given twice.
        assert!((now(&loaded) - now(&world)).abs() < 0.001);
        let next = tell_lie(&mut loaded, gossip, clerk, "theft", baker, None);
        assert_eq!(next, Some(4));
        loaded
            .resource_mut::<SimClock>()
            .set_now(7_200_000 + 86_400_000 - 1);
        assert_eq!(describe_agent_records(&loaded, clerk).len(), 3);
        loaded
            .resource_mut::<SimClock>()
            .set_now(7_200_000 + 86_400_000);
        assert_eq!(describe_agent_records(&loaded, clerk).len(), 0);
    }
}

/// A marker for the post's spawns.
#[derive(Debug, Clone, Copy)]
struct Posted;

/// The post's prefabs, its guard keeping `most` acts and its clerk 5, and
/// its room.
fn post(world: &mut World, most: u8) {
    use tungsten_core::assets::{Room, RoomRegistry};
    use tungsten_core::{PrefabData, PrefabRegistry};
    let mut prefabs = PrefabRegistry::new();
    for (name, acts) in [("guard", most), ("clerk", 5)] {
        let prefab: PrefabData = serde_json::from_value(json!({
            "tag": name, "components": { "relations": { "acts": acts } }
        }))
        .unwrap();
        prefabs.insert(name.to_owned(), prefab);
    }
    world.insert_resource(prefabs);
    if world.has_resource::<RoomRegistry>() {
        return;
    }
    world.insert_resource(RoomRegistry::new());
    let post = json!({ "version": 1, "cell": [16, 16], "size": [8, 8], "objects": [
        { "id": "guard", "prefab": "guard", "at": [2, 2] },
        { "id": "clerk", "prefab": "clerk", "at": [4, 2] }
    ] });
    world
        .insert_room("post", Room::from_json(&post.to_string()).unwrap())
        .unwrap();
}

/// The post spawned and `load`ed: its guard, who keeps `most` acts, and its
/// clerk.
fn enter_post(world: &mut World, most: u8, load: impl FnOnce(&mut World)) -> [Entity; 2] {
    world.spawn_room("post", Vec2::ZERO, &(Posted,)).unwrap();
    load(world);
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    [most, 5].map(|acts| {
        world
            .query::<(Entity, &Relations)>()
            .find(|(_, relations)| relations.acts() == acts)
            .map(|(entity, _)| entity)
            .expect("the post's people")
    })
}

#[test]
fn an_areas_entry_keeps_its_peoples_records() {
    let enter = |world: &mut World| {
        enter_post(world, 3, |world| {
            tungsten_core::save::enter_area(world, "post", &(Posted,)).unwrap();
        })
    };
    let (mut world, mut schedule) = rig();
    post(&mut world, 3);
    let [guard, clerk] = enter(&mut world);
    let gossip = named(&mut world, "gossip", Relations::default());
    let stranger = world.spawn_with((Relations::default(),));
    step(&mut world, &mut schedule);
    // The guard hears of his clerk and of a stranger, the gossip of the clerk.
    tell_lie(&mut world, gossip, guard, "theft", clerk, None).unwrap();
    tell_lie(&mut world, gossip, guard, "theft", stranger, None).unwrap();
    tell_lie(&mut world, guard, gossip, "theft", clerk, None).unwrap();
    assert_eq!(describe_agent_records(&world, guard).len(), 2);
    world.despawn(stranger);
    world.unload_room("post").unwrap();
    assert!(!world.is_alive(guard), "the guard left with his post");
    // Before the next step drops it as well.
    let (caller, events) = (
        world.spawn_with((Relations::default(),)),
        sent(&world).len(),
    );
    assert!(
        !tell(&mut world, gossip, caller, 3),
        "of no one it can name"
    );
    assert!(!kept(&world, caller) && sent(&world).len() == events);
    step(&mut world, &mut schedule);
    assert_eq!(
        describe_agent_records(&world, gossip).len(),
        0,
        "of one whose area is gone, none is kept outside it"
    );
    let [guard, clerk] = enter(&mut world);
    step(&mut world, &mut schedule);
    let held = only(&world, guard);
    assert_eq!(
        (held.number, held.actor, held.teller),
        (1, clerk, Some(gossip)),
        "the stranger's is dropped"
    );
}

#[test]
fn a_cap_lowered_since_a_save_keeps_the_newest_it_remembers() {
    use tungsten_core::save::{capture_world, enter_area, restore_world};
    let rig = || {
        let (mut world, schedule) = rig();
        let slight = json!({ "tags": ["act.slight"], "opinion": -1, "forget": 1 });
        act(&mut world, "slight", slight);
        (world, schedule)
    };
    let numbers = |world: &World, holder: Entity| -> Vec<u64> {
        let relations = world.get::<Relations>(holder).unwrap();
        relations.records.iter().map(|held| held.number).collect()
    };
    let (mut world, mut schedule) = rig();
    post(&mut world, 3);
    let [guard, clerk] = enter_post(&mut world, 3, |_| {});
    let gossip = named(&mut world, "gossip", Relations::default());
    // Two thefts, then a slight he forgets in a second.
    for act in ["theft", "theft", "slight"] {
        tell_lie(&mut world, gossip, guard, act, clerk, None).unwrap();
    }
    steps(&mut world, &mut schedule, 61);
    assert_eq!(numbers(&world, guard), [1, 2, 3]);
    let saved = capture_world(&world).unwrap();
    // The guard's prefab keeps one by the next load, and by his area's next
    // entry.
    let (mut loaded, _) = rig();
    post(&mut loaded, 1);
    named(&mut loaded, "gossip", Relations::default());
    let [guard, _] = enter_post(&mut loaded, 1, |world| {
        restore_world(world, &saved, &(Posted,)).unwrap();
    });
    assert_eq!(numbers(&loaded, guard), [2]);
    world.unload_room("post").unwrap();
    post(&mut world, 1);
    let [guard, _] = enter_post(&mut world, 1, |world| {
        enter_area(world, "post", &(Posted,)).unwrap();
    });
    assert_eq!(numbers(&world, guard), [2]);
}

#[test]
fn a_world_without_an_act_saves_no_count() {
    let (mut world, mut schedule) = rig();
    let clerk = named(&mut world, "clerk", Relations::default());
    step(&mut world, &mut schedule);
    let lines = tungsten_core::save::state_lines(&world).unwrap();
    assert!(lines.iter().all(|line| line.name != ACT_CLOCK), "{lines:?}");
    let relations = lines.iter().find(|line| line.name == "relations").unwrap();
    assert_eq!(relations.text, r#"{"most":16}"#);
    // Its load counts from one again, whatever the session made meanwhile,
    // and an act still waiting then is not made in it.
    #[derive(Debug, Clone, Copy)]
    struct Restored;
    let saved = tungsten_core::save::capture_world(&world).unwrap();
    let [liar, warden] = [(); 2].map(|()| world.spawn_with((Relations::default(),)));
    let thief = world.spawn();
    for number in 1..=3 {
        let told = tell_lie(&mut world, liar, warden, "theft", thief, None);
        assert_eq!(told, Some(number));
    }
    assert!(make_act(&mut world, "theft", thief, Some(warden)));
    tungsten_core::save::restore_world(&mut world, &saved, &(Restored,)).unwrap();
    assert!(!world.has_resource::<ActClock>());
    assert!(world.resource::<Acts>().is_empty());
    // The warden, no save's, is there still, and knows none of the acts
    // counted before: the next is news to him.
    assert!(!kept(&world, warden));
    assert!(make_act(&mut world, "theft", thief, Some(warden)));
    step(&mut world, &mut schedule);
    let first = only(&world, warden);
    assert_eq!((first.number, first.actor, first.told), (1, thief, false));
    // So it is with a save that has a count: it brings back its own
    // people's records alone, and says nothing of the clerk, who had
    // changed in nothing.
    let saved = tungsten_core::save::capture_world(&world).unwrap();
    for holder in [warden, clerk] {
        tell_lie(&mut world, liar, holder, "theft", thief, None).unwrap();
    }
    tungsten_core::save::restore_world(&mut world, &saved, &(Restored,)).unwrap();
    assert!(!kept(&world, warden));
    assert!(!kept(&world, clerk));
    let next = tell_lie(&mut world, liar, warden, "theft", thief, None);
    assert_eq!(next, Some(2));
    assert_eq!(only(&world, warden).number, 2);
}

#[test]
fn a_second_runs_acts_count_from_one() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(SimClock::new());
    let [liar, warden] = [(); 2].map(|()| world.spawn_with((Relations::default(),)));
    let thief = world.spawn();
    step(&mut world, &mut schedule);
    for _ in 0..3 {
        tell_lie(&mut world, liar, warden, "theft", thief, None).unwrap();
    }
    assert!(make_act(&mut world, "theft", thief, Some(warden)));
    crate::sim::end_run(&mut world);
    crate::sim::begin_run(&mut world, None);
    step(&mut world, &mut schedule);
    // The warden outlived the run: his opinions stay, its acts do not.
    assert!(!kept(&world, warden), "nor the one that waited");
    assert_eq!(opinion(&world, warden, thief), -45);
    let next = tell_lie(&mut world, liar, warden, "theft", thief, None);
    assert_eq!(next, Some(1));
    assert!(kept(&world, warden));
}
