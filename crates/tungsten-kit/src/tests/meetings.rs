use super::*;
use crate::ai::mind::rethink;
use crate::ai::mind::tests::{
    counts, holder, insert_behaviour, insert_mind, mind, object, rig, step, steps, walker,
};
use crate::ai::smart::{reservation_of, reserve};
use crate::foundation::stats::Stats;
use crate::intent::action_input::Intent;
use crate::nav::navigator::Navigator;
use crate::overlap::interact::{Interactable, Interactor};
use crate::present::facing::Facing;
use crate::react::counters::Flags;
use crate::story::condition::Condition;
use serde_json::json;
use tungsten_core::physics::Position;
use tungsten_core::{Schedule, Transform};

/// The `social` mind, scoring a meeting by its holder's `chat` stat and a
/// seat by its `rest`; `chat` walks to the place, meets and talks a
/// second, and `host_chat` waits on its user.
fn social(world: &mut World) {
    insert_mind(
        world,
        "social",
        json!({ "considerations": [
            { "input": { "stat": "chat" }, "with": { "any": ["advert.a"] } },
            { "input": { "stat": "rest" }, "with": { "any": ["advert.b"] } }
        ], "inertia": 0.1, "recheck": { "near": 60, "far": 60 } }),
    );
    insert_behaviour(
        world,
        "chat",
        json!({ "steps": [{ "go": "spot" }, { "meet": {} }, { "wait": 1.0 }] }),
    );
    insert_behaviour(
        world,
        "host_chat",
        json!({ "steps": [{ "wait": "rethink" }] }),
    );
}

/// A meeting, hosted by `host_chat`.
fn chat() -> Advert {
    Advert::new("chat", "chat")
        .with_tags(["advert.a"])
        .with_meet(Meet::new("host_chat"))
}

/// A seat, scored by `rest`.
fn seat() -> Advert {
    Advert::new("sit", "loiter").with_tags(["advert.b"])
}

fn wants(chat: f32, rest: f32) -> Stats {
    Stats::new().with("chat", chat).with("rest", rest)
}

fn set(world: &mut World, entity: Entity, stat: &str, value: f32) {
    world
        .get_mut::<Stats>(entity)
        .unwrap()
        .set_base(stat, value);
}

/// A walker of mind `social` at `at`, wanting to chat by `chat`, offering
/// a meeting and facing.
fn gossip(world: &mut World, at: Vec2, chat_wish: f32) -> Entity {
    let entity = walker(world, at, "social");
    world.insert(entity, wants(chat_wish, 0.0));
    world.insert(entity, SmartObject::new([chat()]));
    world.insert(entity, Facing::new());
    entity
}

/// A walker of mind `social` at `at` that wants to chat, offering nothing.
fn caller(world: &mut World, at: Vec2) -> Entity {
    let entity = walker(world, at, "social");
    world.insert(entity, wants(0.9, 0.0));
    world.insert(entity, Facing::new());
    entity
}

/// A host without a mind at `at`, offering `adverts` and facing.
fn post(world: &mut World, at: Vec2, adverts: Vec<Advert>) -> Entity {
    world.spawn_with((Position(at), SmartObject::new(adverts), Facing::new()))
}

fn someone(world: &mut World, at: Vec2) -> Entity {
    world.spawn_with((Position(at),))
}

fn started(world: &World, entity: Entity) -> bool {
    meeting_of(world, entity).is_some_and(|meeting| meeting.started())
}

fn agreed(world: &World, entity: Entity) -> bool {
    meeting_of(world, entity).is_some_and(|meeting| !meeting.started())
}

fn facing(world: &World, entity: Entity) -> Vec2 {
    world.get::<Facing>(entity).unwrap().direction()
}

/// Steps until `entity`'s meeting starts, at most `limit` steps: how many.
fn until_started(
    world: &mut World,
    schedule: &mut Schedule,
    entity: Entity,
    limit: usize,
) -> usize {
    for taken in 1..=limit {
        step(world, schedule);
        if started(world, entity) {
            return taken;
        }
    }
    panic!("no start in {limit} steps");
}

/// A host with a mind at (0, 100) and a caller at the origin, their
/// meeting started: (host, caller).
fn hosted(world: &mut World, schedule: &mut Schedule) -> (Entity, Entity) {
    let host = gossip(world, Vec2::new(0.0, 100.0), 0.55);
    let tobin = caller(world, Vec2::ZERO);
    until_started(world, schedule, host, 120);
    (host, tobin)
}

#[test]
fn a_meeting_holds_both_sides_each_in_one_at_most() {
    let (mut world, _) = rig();
    let trade = Advert::new("trade", "chat").with_meet(Meet::new("host_chat"));
    let host = post(&mut world, Vec2::new(100.0, 0.0), vec![chat(), trade]);
    let tobin = post(&mut world, Vec2::ZERO, vec![chat()]);
    let mira = someone(&mut world, Vec2::new(0.0, 40.0));
    assert_eq!(reserve(&mut world, host, "chat", tobin), Some(0));
    let meeting = meeting_of(&world, host).expect("agreed");
    assert_eq!(
        (meeting.host(), meeting.user(), meeting.started()),
        (host, tobin, false)
    );
    assert_eq!(meeting_of(&world, tobin), Some(meeting), "both sides");
    assert_eq!(world.resource::<Reservations>().len(), 1, "one place");
    // The engaged host's other meeting reads as full, its user hosts none
    // meanwhile and the host joins none.
    assert_eq!(reserve(&mut world, host, "trade", mira), None);
    assert_eq!(reserve(&mut world, tobin, "chat", mira), None);
    let stall = post(&mut world, Vec2::new(0.0, 80.0), vec![chat()]);
    assert_eq!(reserve(&mut world, stall, "chat", host), None);
    // A user leaves for another meeting: the first stands no more.
    assert_eq!(reserve(&mut world, stall, "chat", tobin), Some(0));
    assert_eq!(meeting_of(&world, host), None);
    assert_eq!(meeting_of(&world, stall).map(|m| m.user()), Some(tobin));
    assert_eq!(reserve(&mut world, host, "trade", mira), Some(0), "free");
}

#[test]
fn a_holder_never_reserves_its_own_object() {
    let (mut world, _) = rig();
    let bench = object(&mut world, Vec2::ZERO, vec![Advert::new("rest", "loiter")]);
    assert_eq!(reserve(&mut world, bench, "rest", bench), None);
    let host = post(&mut world, Vec2::ZERO, vec![chat()]);
    assert_eq!(reserve(&mut world, host, "chat", host), None);
    assert!(world.resource::<Reservations>().is_empty());
    assert_eq!(meeting_of(&world, host), None);
}

#[test]
fn a_meeting_holds_one_place_and_names_no_spot() {
    let refusal = |value: serde_json::Value| {
        serde_json::from_value::<Advert>(value)
            .unwrap_err()
            .to_string()
    };
    let meet = json!({ "host": "host_chat" });
    let crowded = json!({ "id": "chat", "behaviour": "chat", "capacity": 2, "meet": meet });
    assert!(refusal(crowded).contains("one place"));
    for spot in [json!([0, 8]), json!([0, 0]), json!([[0, 0]])] {
        let placed = json!({ "id": "chat", "behaviour": "chat", "spot": spot, "meet": meet });
        assert!(refusal(placed).contains("no spot"), "{spot}");
    }
    let panics = |build: fn() -> Advert| std::panic::catch_unwind(build).is_err();
    assert!(panics(|| Advert::new("chat", "chat")
        .with_capacity(2)
        .with_meet(Meet::new("host_chat"))));
    assert!(panics(|| Advert::new("chat", "chat")
        .with_spot(Vec2::Y)
        .with_meet(Meet::new("host_chat"))));
    assert!(panics(|| chat().with_capacity(2)));
    assert!(panics(|| chat().with_spot(Vec2::Y)));
    assert!(panics(|| chat().with_spots([Vec2::ZERO])));
}

#[test]
fn a_meet_block_reads_its_defaults_and_refuses_bad_numbers() {
    let meet: Meet = serde_json::from_value(json!({ "host": "host_chat" })).unwrap();
    assert_eq!(
        (meet.host(), meet.distance(), meet.within()),
        ("host_chat", 24.0, 10.0)
    );
    for bad in [
        json!({}),
        json!({ "host": "" }),
        json!({ "host": "h", "distance": 0 }),
        json!({ "host": "h", "within": -1 }),
        json!({ "host": "h", "reach": 1 }),
    ] {
        assert!(
            serde_json::from_value::<Meet>(bad.clone()).is_err(),
            "{bad}"
        );
    }
    let advert: Advert = serde_json::from_value(json!({
        "id": "chat", "behaviour": "chat", "meet": { "host": "host_chat", "distance": 20 }
    }))
    .unwrap();
    assert_eq!(advert.meet().map(Meet::distance), Some(20.0));
    let written = serde_json::to_value(&advert).unwrap();
    assert_eq!(written.get("spot"), None, "a meeting writes no spot");
    assert_eq!(serde_json::from_value::<Advert>(written).unwrap(), advert);
    let rest = serde_json::to_value(Advert::new("rest", "rest")).unwrap();
    assert_eq!(rest["spot"], json!([0.0, 0.0]), "another keeps its spot");
    assert_eq!(rest.get("meet"), None);
}

#[test]
fn an_idle_host_agrees_above_zero_and_a_mindless_one_always() {
    let (mut world, _) = rig();
    social(&mut world);
    let host = holder(&mut world, Vec2::new(100.0, 0.0), "social");
    world.insert(host, wants(0.0, 0.0));
    world.insert(host, SmartObject::new([chat()]));
    let tobin = someone(&mut world, Vec2::ZERO);
    assert_eq!(reserve(&mut world, host, "chat", tobin), None, "scored 0");
    assert_eq!(world.resource::<Reservations>().len(), 0, "a full advert");
    set(&mut world, host, "chat", 0.3);
    assert_eq!(reserve(&mut world, host, "chat", tobin), Some(0), "above 0");
    let stone = post(&mut world, Vec2::new(0.0, 100.0), vec![chat()]);
    let mira = someone(&mut world, Vec2::ZERO);
    assert_eq!(reserve(&mut world, stone, "chat", mira), Some(0), "no mind");
    assert!(agreed(&world, stone));
}

#[test]
fn a_busy_host_agrees_past_its_choice_and_inertia_and_keeps_its_behaviour() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let bench = object(&mut world, Vec2::new(100.0, 0.0), vec![seat()]);
    let host = holder(&mut world, Vec2::new(100.0, 0.0), "social");
    world.insert(host, wants(0.45, 0.4));
    world.insert(host, SmartObject::new([chat()]));
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, host).object(), Some(bench), "resting at 0.4");
    let tobin = someone(&mut world, Vec2::ZERO);
    assert_eq!(
        reserve(&mut world, host, "chat", tobin),
        None,
        "0.45 is under 0.4 + 0.1"
    );
    set(&mut world, host, "chat", 0.55);
    assert_eq!(
        reserve(&mut world, host, "chat", tobin),
        Some(0),
        "0.55 beats 0.5"
    );
    steps(&mut world, &mut schedule, 3);
    assert!(agreed(&world, host));
    assert_eq!(
        (mind(&world, host).behaviour(), mind(&world, host).object()),
        (Some("loiter"), Some(bench)),
        "its own until the start"
    );
}

#[test]
fn an_engaged_hosts_other_meeting_reads_as_full_to_minds() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let trade = Advert::new("trade", "chat")
        .with_tags(["advert.a"])
        .with_meet(Meet::new("host_chat"));
    let stone = post(&mut world, Vec2::new(100.0, 0.0), vec![chat(), trade]);
    let bench = object(&mut world, Vec2::new(0.0, 100.0), vec![seat()]);
    let tobin = caller(&mut world, Vec2::ZERO);
    let mira = caller(&mut world, Vec2::new(0.0, 10.0));
    set(&mut world, mira, "rest", 0.2);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).object(), Some(stone));
    assert_eq!(
        mind(&world, mira).object(),
        Some(bench),
        "its trade has a place, but its host is engaged"
    );
}

#[test]
fn a_mindless_host_runs_nothing_and_stays_engaged_until_an_end() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let stone = post(&mut world, Vec2::new(0.0, 100.0), vec![chat()]);
    let tobin = caller(&mut world, Vec2::ZERO);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).behaviour(), Some("chat"));
    assert!(agreed(&world, stone), "agreed, walking");
    until_started(&mut world, &mut schedule, stone, 120);
    assert_eq!(mind(&world, tobin).step(), Some(2), "met, talking");
    assert!(facing(&world, tobin).y > 0.5, "{}", facing(&world, tobin));
    assert!(facing(&world, stone).y < -0.5, "{}", facing(&world, stone));
    let ended = counts(&world).ended();
    let mut taken = 0;
    while counts(&world).ended() == ended {
        assert!(started(&world, stone), "engaged");
        step(&mut world, &mut schedule);
        taken += 1;
        assert!(taken <= 70, "a second's talk");
    }
    assert_eq!(meeting_of(&world, stone), None, "ended with the talk");
    assert_eq!(reservation_of(&world, tobin), None);
}

#[test]
fn a_host_with_a_mind_hosts_from_the_start_without_rechecks() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    // Rechecks every tenth of a second, a host's skipped while it hosts.
    insert_mind(
        &mut world,
        "social",
        json!({ "considerations": [
            { "input": { "stat": "chat" }, "with": { "any": ["advert.a"] } },
            { "input": { "stat": "rest" }, "with": { "any": ["advert.b"] } }
        ], "inertia": 0.1, "recheck": { "near": 0.1, "far": 0.1 } }),
    );
    let bench = object(&mut world, Vec2::new(0.0, 100.0), vec![seat()]);
    let host = gossip(&mut world, Vec2::new(0.0, 100.0), 0.55);
    set(&mut world, host, "rest", 0.4);
    let tobin = caller(&mut world, Vec2::ZERO);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).object(), Some(host));
    assert_eq!(mind(&world, host).object(), Some(bench), "its own first");
    let begun = counts(&world).started();
    until_started(&mut world, &mut schedule, host, 120);
    let hosting = mind(&world, host);
    assert_eq!(
        (hosting.behaviour(), hosting.object()),
        (Some("host_chat"), Some(tobin))
    );
    assert_eq!(counts(&world).started(), begun + 1, "the hosting");
    assert_eq!(reservation_of(&world, host), None, "its seat released");
    assert!(facing(&world, host).y < -0.5 && facing(&world, tobin).y > 0.5);
    let choices = counts(&world).choices();
    steps(&mut world, &mut schedule, 20);
    assert_eq!(
        mind(&world, host).behaviour(),
        Some("host_chat"),
        "a third of a second: no recheck"
    );
    assert!(
        counts(&world).choices() > choices,
        "its user's rechecks ran"
    );
    // A rethink chooses anew: the seat, its hosting and the meeting ended.
    rethink(&mut world, host);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, host).object(), Some(bench));
    assert_eq!(meeting_of(&world, host), None);
    assert_eq!(mind(&world, tobin).behaviour(), None, "its talk aborted");
}

#[test]
fn a_refused_host_runs_nothing_and_keeps_its_meeting_as_that_clears() {
    use crate::intent::action_input::ActionInput;
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let host = holder(&mut world, Vec2::new(0.0, 100.0), "social");
    world.insert(host, wants(0.55, 0.0));
    world.insert(host, SmartObject::new([chat()]));
    world.insert(host, ActionInput::new("move_left", "move_right"));
    caller(&mut world, Vec2::ZERO);
    until_started(&mut world, &mut schedule, host, 120);
    assert_eq!(
        mind(&world, host).behaviour(),
        None,
        "refused: runs nothing"
    );
    world.remove_component::<ActionInput>(host);
    steps(&mut world, &mut schedule, 3);
    assert!(started(&world, host), "its meeting outlasts the refusal");
}

#[test]
fn the_users_go_re_aims_as_its_host_moves() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let stone = post(&mut world, Vec2::new(200.0, 0.0), vec![chat()]);
    let tobin = caller(&mut world, Vec2::ZERO);
    let goal = |world: &World| {
        world
            .get::<Navigator>(tobin)
            .and_then(Navigator::goal_point)
            .unwrap()
    };
    step(&mut world, &mut schedule);
    assert!(
        goal(&world).distance(Vec2::new(176.0, 0.0)) < 0.01,
        "24 px short"
    );
    let moved = Vec2::new(200.0, 120.0);
    world.insert(stone, Position(moved));
    step(&mut world, &mut schedule);
    let user = world.get::<Position>(tobin).unwrap().0;
    let live = moved + (user - moved).normalize() * 24.0;
    assert!(goal(&world).distance(live) < 1.0, "re-aimed at {live}");
    let aimed = goal(&world);
    let nudged = moved + Vec2::new(4.0, 0.0);
    world.insert(stone, Position(nudged));
    step(&mut world, &mut schedule);
    assert_eq!(goal(&world), aimed, "a drift under 8 px keeps the walk");
    until_started(&mut world, &mut schedule, stone, 240);
    // Off its place by the drift kept and the arrival's slack at most.
    let apart = world.get::<Position>(tobin).unwrap().0.distance(nudged);
    assert!((apart - 24.0).abs() <= 12.0, "{apart}");
}

#[test]
fn a_user_agreed_beyond_the_reach_arrives_and_starts() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let stone = post(&mut world, Vec2::new(300.0, 0.0), vec![chat()]);
    caller(&mut world, Vec2::ZERO);
    step(&mut world, &mut schedule);
    assert!(agreed(&world, stone), "300 px off, past its 64 px reach");
    let taken = until_started(&mut world, &mut schedule, stone, 240);
    assert!(taken > 60, "{taken} steps: it walked there");
}

#[test]
fn the_reach_ends_a_started_meeting_and_both_choose_again() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let (host, tobin) = hosted(&mut world, &mut schedule);
    let aborted = counts(&world).aborted();
    world.insert(tobin, Position(Vec2::new(0.0, 100.0 - 64.0)));
    step(&mut world, &mut schedule);
    assert!(started(&world, host), "at twice 24 px and 16");
    world.insert(tobin, Position(Vec2::new(0.0, 100.0 - 70.0)));
    step(&mut world, &mut schedule);
    assert_eq!(meeting_of(&world, host), None, "past the reach");
    assert_eq!(mind(&world, tobin).behaviour(), None, "its talk aborted");
    assert_eq!(mind(&world, host).behaviour(), None, "its hosting done");
    assert_eq!(counts(&world).aborted(), aborted + 1);
    let choices = counts(&world).choices();
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world).choices(), choices + 2, "both choose again");
}

#[test]
fn within_ends_an_unstarted_meeting() {
    let (mut world, mut schedule) = rig();
    let brief = Advert::new("chat", "chat").with_meet(Meet::new("host_chat").with_within(0.5));
    let stone = post(&mut world, Vec2::new(100.0, 0.0), vec![brief]);
    let tobin = someone(&mut world, Vec2::ZERO);
    assert_eq!(reserve(&mut world, stone, "chat", tobin), Some(0));
    steps(&mut world, &mut schedule, 25);
    assert!(agreed(&world, stone), "waiting for its start");
    steps(&mut world, &mut schedule, 6);
    assert_eq!(meeting_of(&world, stone), None, "half a second unstarted");
    assert_eq!(reservation_of(&world, tobin), None, "its place with it");
}

#[test]
fn a_failing_when_or_a_lost_go_ends_an_agreed_meeting() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let open = chat().with_when(Condition::flag("open").for_game());
    let stall = post(&mut world, Vec2::new(100.0, 0.0), vec![open]);
    world.resource_mut::<Flags>().set("open", true);
    let tobin = someone(&mut world, Vec2::ZERO);
    assert_eq!(reserve(&mut world, stall, "chat", tobin), Some(0));
    step(&mut world, &mut schedule);
    assert!(agreed(&world, stall));
    world.resource_mut::<Flags>().set("open", false);
    step(&mut world, &mut schedule);
    assert_eq!(meeting_of(&world, stall), None, "its `when` failed");
    // A user without a navigator: its `go` fails at once.
    let stone = post(&mut world, Vec2::new(0.0, 100.0), vec![chat()]);
    let mira = holder(&mut world, Vec2::new(0.0, 50.0), "social");
    world.insert(mira, wants(0.9, 0.0));
    step(&mut world, &mut schedule);
    assert_eq!(meeting_of(&world, stone), None, "its `go` lost");
    assert_eq!(counts(&world).aborted(), 1);
}

#[test]
fn a_side_gone_ends_the_meeting() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let (host, tobin) = hosted(&mut world, &mut schedule);
    world.despawn(tobin);
    step(&mut world, &mut schedule);
    assert_eq!(meeting_of(&world, host), None, "its user gone");
    assert_eq!(mind(&world, host).behaviour(), None, "its hosting done");
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let (host, tobin) = hosted(&mut world, &mut schedule);
    world.despawn(host);
    step(&mut world, &mut schedule);
    assert_eq!(meeting_of(&world, tobin), None, "its host gone");
    assert_eq!(mind(&world, tobin).behaviour(), None, "its talk aborted");
}

#[test]
fn the_users_end_ends_the_meeting_and_the_hosting() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let (host, tobin) = hosted(&mut world, &mut schedule);
    let (ended, aborted) = (counts(&world).ended(), counts(&world).aborted());
    for _ in 0..70 {
        step(&mut world, &mut schedule);
        if counts(&world).ended() > ended {
            break;
        }
    }
    assert_eq!(
        counts(&world).ended(),
        ended + 2,
        "the talk and the hosting at once"
    );
    assert_eq!(counts(&world).aborted(), aborted);
    assert_eq!(meeting_of(&world, host), None);
    assert_eq!(mind(&world, host).behaviour(), None);
    assert_eq!(mind(&world, tobin).behaviour(), None);
}

#[test]
fn a_switch_away_ends_the_meeting() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let bench = object(&mut world, Vec2::new(-100.0, 0.0), vec![seat()]);
    let (host, tobin) = hosted(&mut world, &mut schedule);
    set(&mut world, tobin, "chat", 0.5);
    set(&mut world, tobin, "rest", 1.0);
    rethink(&mut world, tobin);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).object(), Some(bench), "switched");
    assert_eq!(meeting_of(&world, host), None, "the switch ended it");
    assert_eq!(mind(&world, host).behaviour(), None, "its hosting with it");
}

#[test]
fn a_release_ends_the_meeting_and_the_talk_runs_on() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    insert_behaviour(
        &mut world,
        "chat",
        json!({ "steps": [{ "go": "spot" }, { "meet": {} }, { "release": {} }, { "wait": 0.5 }] }),
    );
    let stone = post(&mut world, Vec2::new(0.0, 100.0), vec![chat()]);
    let tobin = caller(&mut world, Vec2::ZERO);
    for _ in 0..120 {
        step(&mut world, &mut schedule);
        if mind(&world, tobin).step() == Some(3) {
            break;
        }
    }
    assert_eq!(mind(&world, tobin).step(), Some(3), "released, talking on");
    assert_eq!(meeting_of(&world, stone), None, "the release ended it");
    assert!(facing(&world, stone).y < -0.5, "it had started");
    assert_eq!(counts(&world).aborted(), 0);
}

#[test]
fn the_hosts_run_ending_ends_the_meeting() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    insert_behaviour(
        &mut world,
        "host_chat",
        json!({ "steps": [{ "wait": 0.25 }] }),
    );
    let (host, tobin) = hosted(&mut world, &mut schedule);
    let aborted = counts(&world).aborted();
    for _ in 0..30 {
        step(&mut world, &mut schedule);
        if mind(&world, host).behaviour().is_none() {
            break;
        }
    }
    assert_eq!(mind(&world, host).behaviour(), None, "a quarter second");
    assert_eq!(meeting_of(&world, tobin), None);
    assert_eq!(mind(&world, tobin).behaviour(), None, "its talk with it");
    assert_eq!(counts(&world).aborted(), aborted + 1);
}

/// A greeter with mind `social` at (40, 0), usable, offering `adverts`.
fn greeter(world: &mut World, adverts: Vec<Advert>, stats: Stats) -> Entity {
    world.spawn_with((
        Transform::from_position(Vec2::new(40.0, 0.0)),
        Interactable::new("Greet"),
        SmartObject::new(adverts),
        Mind::new("social"),
        stats,
        Facing::new(),
    ))
}

/// A player at the origin.
fn player(world: &mut World) -> Entity {
    world.spawn_with((
        Transform::from_position(Vec2::ZERO),
        Interactor::new(),
        Intent::default(),
        Facing::new(),
    ))
}

/// A player at the origin, pressing its use.
fn press_use(world: &mut World, schedule: &mut Schedule) -> Entity {
    let hero = player(world);
    step(world, schedule);
    world
        .get_mut::<Intent>(hero)
        .unwrap()
        .set_slot("interact", true, true);
    step(world, schedule);
    hero
}

#[test]
fn a_players_use_starts_at_once_and_ends_when_its_focus_leaves() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let host = greeter(&mut world, vec![chat()], wants(0.6, 0.0));
    let hero = press_use(&mut world, &mut schedule);
    let meeting = meeting_of(&world, hero).expect("used");
    assert_eq!((meeting.host(), meeting.started()), (host, true), "no walk");
    assert_eq!(
        (mind(&world, host).behaviour(), mind(&world, host).object()),
        (Some("host_chat"), Some(hero))
    );
    assert!(facing(&world, host).x < -0.5, "{}", facing(&world, host));
    step(&mut world, &mut schedule);
    assert!(started(&world, host), "while its focus stays");
    world.insert(hero, Transform::from_position(Vec2::new(-400.0, 0.0)));
    step(&mut world, &mut schedule);
    assert_eq!(meeting_of(&world, host), None, "its focus left");
    assert_eq!(mind(&world, host).behaviour(), None, "its hosting done");
}

#[test]
fn a_players_use_takes_the_first_advert_whose_host_agrees() {
    let (mut world, mut schedule) = rig();
    social(&mut world);
    let bow = Advert::new("bow", "chat")
        .with_tags(["advert.b"])
        .with_meet(Meet::new("host_chat"));
    let host = greeter(&mut world, vec![chat(), bow], wants(0.0, 0.5));
    let hero = press_use(&mut world, &mut schedule);
    let held = reservation_of(&world, hero).expect("the second agreed");
    assert_eq!((held.object(), held.advert()), (host, "bow"));
    assert!(started(&world, hero));
}

#[test]
fn press_use_refuses_an_unwilling_host() {
    use crate::ai::smart::{PressUse, UseRefused};

    for (wish, willing) in [(0.0, false), (0.6, true)] {
        let (mut world, mut schedule) = rig();
        social(&mut world);
        let host = greeter(&mut world, vec![chat()], wants(wish, 0.0));
        let asker = player(&mut world);
        step(&mut world, &mut schedule);
        let said = crate::ai::smart::press_use(&world, host, asker);
        let chat = world.get::<SmartObject>(host).unwrap().advert("chat");
        let chat = chat.expect("its one advert");
        if willing {
            assert_eq!(said, Some(PressUse::Runs(chat)));
        } else {
            assert_eq!(said, Some(PressUse::Refused(chat, UseRefused::Full)));
        }
        assert_eq!(meeting_of(&world, host), None, "asked alone");
        world.despawn(asker);
        let hero = press_use(&mut world, &mut schedule);
        assert_eq!(started(&world, hero), willing, "as it said");
        // Its host engaged, another's press is refused.
        if willing {
            let late = player(&mut world);
            let said = crate::ai::smart::press_use(&world, host, late);
            assert!(matches!(said, Some(PressUse::Refused(_, UseRefused::Full))));
        }
    }
}
