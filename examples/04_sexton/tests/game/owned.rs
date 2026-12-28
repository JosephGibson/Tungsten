//! What is owned (SX60) and the four acts it brings: a theft judged where
//! the Warden saw it alone, a blow on the engine by whoever struck it, a
//! neighbour made into a graft and the way out by the gate, each seen by who
//! stood by as it began; and what the Sexton did, kept though nobody saw.

use example_04_sexton::features::graft::{Deed as Work, slab};
use example_04_sexton::features::law::{self, Deed, Deeds, Offences, owned, prior};
use example_04_sexton::features::people::Townsperson;
use example_04_sexton::features::skills::Refusal;
use example_04_sexton::features::town::Town;
use example_04_sexton::features::trip::{Trip, YARD};
use example_04_sexton::features::{parish, sexton};
use example_04_sexton::shell::RunStart;
use example_04_sexton::{game, save};
use tungsten::core::physics::teleport;
use tungsten::core::{
    Entity, EventCursor, EventQueue, Schedule, Transform, UserFolder, Vec2, World, system,
};
use tungsten::kit::sim::SimClock;
use tungsten::kit::{DamageRequest, Health, Perception, Phase, RELATIONS, Witnessed};
use tungsten::testing::UiHarness;
use tungsten::{Plugin, SceneEntity};

use super::edicts::enact;
use super::graft::{at_slab, dead_by_the_slab};
use super::notebook::still;
use super::skills::{Watch, press};
use super::{
    app, at, body_at, bystander_at, centre, harness_of, home, keep, offers, player_entity,
    press_at, quiet_site, room, set_value, sim_clock, skip_to, start, start_with, stays,
    step_until, time_at, to_site, using, value, wardens,
};

/// Two corners of the town the lamps do not reach, far from everything here.
const FAR: Vec2 = Vec2::new(112.0, 1424.0);
const DARK: Vec2 = Vec2::new(1280.0, 128.0);

/// Each witnessing of the game's as it is sent, with the world time the
/// clock stood at then.
#[derive(Default)]
struct Heard(Vec<(Witnessed, u64)>);

/// Keeps [`Heard`] in the tick phase, after who sends them.
struct Hears;

impl Plugin for Hears {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        world.insert_resource(Heard::default());
        let mut seen = EventCursor::<Witnessed>::new();
        let hears = system("test_hears", move |world: &mut World| {
            let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
            let sent = seen.read(world.resource::<EventQueue<Witnessed>>());
            let sent: Vec<(Witnessed, u64)> = sent.map(|seen| (seen.clone(), now)).collect();
            world.resource_mut::<Heard>().0.extend(sent);
        });
        let hears = Phase::Tick.join(hears).after(RELATIONS);
        schedule.add(Phase::Tick.stage(), hears);
    }
}

/// The game that keeps [`Heard`], at its title.
fn hearing() -> UiHarness {
    let mut app = app(UserFolder::Off);
    app.add_plugin(Hears);
    harness_of(app)
}

/// The acts of `act` that `witness` saw or was told of: who did each, and how
/// long after it, in world milliseconds.
fn heard(harness: &UiHarness, act: &str, witness: Entity) -> Vec<(Entity, u64)> {
    let heard = harness.world().resource::<Heard>().0.iter();
    let of = heard.filter(|(seen, _)| seen.act == act && seen.witness == witness);
    of.map(|(seen, at)| (seen.actor, at - seen.world.expect("the clock runs")))
        .collect()
}

/// A run with everyone but him stood in a far corner, where they stay: a
/// Warden, and the townsfolk. The Prior, whose place is his hours', sees
/// nothing.
fn alone(harness: &mut UiHarness) -> (Entity, Vec<Entity>) {
    let prior = prior::entity(harness.world()).expect("the run's Prior");
    harness.world_mut().remove_component::<Perception>(prior);
    let law = wardens(harness);
    let all = still(harness);
    for &body in all.iter().chain(&law) {
        stays(harness, body);
        teleport(harness.world_mut(), body, FAR);
    }
    (law[0], all)
}

/// What he has done, oldest first.
fn deeds(harness: &UiHarness) -> Vec<Deed> {
    let deeds = harness.world().get::<Deeds>(player_entity(harness));
    deeds.map_or_else(Vec::new, |deeds| deeds.0.clone())
}

/// The acts of [`deeds`] with whose each was.
fn done(harness: &UiHarness) -> Vec<(String, Option<String>)> {
    let deeds = deeds(harness).into_iter();
    deeds.map(|deed| (deed.act, deed.of)).collect()
}

/// Where `thing` stands.
fn of(harness: &UiHarness, thing: Entity) -> Vec2 {
    let placed = harness.world().get::<Transform>(thing);
    placed.expect("placed").position
}

fn engine(harness: &UiHarness) -> Entity {
    parish::engine(harness.world()).expect("the town's engine")
}

/// The world hour, in world milliseconds.
fn hour(harness: &UiHarness) -> u64 {
    time_at(harness, 1, 8.0) - time_at(harness, 1, 7.0)
}

#[test]
fn a_theft_seen_is_judged_and_one_unseen_is_not() {
    let mut harness = hearing();
    start(&mut harness);
    harness.step(2);
    let (warden, _) = alone(&mut harness);
    skip_to(&mut harness, 1, 23.5);
    enact(&mut harness, "theft");
    let (sexton, engine) = (player_entity(&harness), engine(&harness));
    set_value(&mut harness, engine, "tallow", 8.0);
    let casks = offers(&harness, owned::TAKE);
    let state_id = game::GAMEPLAY;
    let more = harness.world_mut().prepare_prefab("casks", DARK);
    let more = more
        .expect("more of them")
        .with((SceneEntity { state_id },));
    let more = more.spawn(harness.world_mut());

    // The chapel's, under its lamp, the Warden 100 px off; then the same by
    // night where no lamp is, and he is as near. The first in frames of two
    // steps each, his one press still one.
    for (casks, judged, steps) in [(casks, 1, 2.0), (more, 1, 1.0)] {
        harness.harness_mut().set_dt(steps / 60.0);
        let beside = of(&harness, casks) + Vec2::new(100.0, 12.0);
        teleport(harness.world_mut(), warden, beside);
        harness.step(30);
        let holds = |harness: &UiHarness| {
            [(sexton, "supply"), (casks, "supply"), (engine, "tallow")]
                .map(|(thing, stat)| value(harness, thing, stat))
        };
        let had = holds(&harness);
        press_at(&mut harness, casks, owned::TAKE);
        let has = holds(&harness);
        // Three for him, out of the cask's stock, and two of the engine's.
        for (i, by) in [3.0, -3.0, -2.0].into_iter().enumerate() {
            assert!((has[i] - had[i] - by).abs() < 0.05, "{had:?} to {has:?}");
        }
        assert_eq!(using(&harness), None, "a press takes, and holds nothing");
        harness.step(60);
        let saw = heard(&harness, owned::THEFT, warden);
        assert_eq!(saw.len(), judged, "{saw:?}");
        let kept = harness.world().get::<Offences>(sexton);
        let kept = kept.map_or(&[][..], |offences| &offences.kept);
        let of: Vec<(&str, bool)> = kept.iter().map(|it| (&*it.edict, it.told)).collect();
        assert_eq!(of, [("theft", false)]);
    }
    // He knows of both, whoever saw.
    let theft = ("theft".to_owned(), Some("the parish's".to_owned()));
    assert_eq!(done(&harness), [theft.clone(), theft]);
}

#[test]
fn a_blow_on_what_is_owned_is_damage_by_whoever_struck_it() {
    let mut harness = hearing();
    start(&mut harness);
    harness.step(2);
    let (_, all) = alone(&mut harness);
    let (sexton, engine) = (player_entity(&harness), engine(&harness));
    let spot = of(&harness, engine);
    let (by, other) = (all[0], all[1]);
    teleport(harness.world_mut(), by, spot + Vec2::new(-80.0, 60.0));
    teleport(harness.world_mut(), other, spot + Vec2::new(80.0, 60.0));
    let mut watch = Watch::default();
    let struck = |harness: &mut UiHarness, blow: &mut dyn FnMut(&mut UiHarness)| {
        let was = value(harness, engine, "condition");
        blow(harness);
        harness.step(40);
        let health = harness.world().get::<Health>(engine).expect("its health");
        assert_eq!(health.current(), health.max(), "whole again");
        was - value(harness, engine, "condition")
    };

    // His saw from beside it, and a shot from the chapel's far end: each 2 of
    // harm, 0.02 a point.
    for (action, ability, off) in [("skill_saw", "saw", 40.0), ("skill_gun", "gun", 120.0)] {
        teleport(harness.world_mut(), sexton, spot + Vec2::new(0.0, off));
        harness.step(20);
        let cost = struck(&mut harness, &mut |harness| {
            assert_eq!(press(harness, &mut watch, action, spot), [ability]);
        });
        assert!((cost - 0.04).abs() < 0.002, "{ability} cost it {cost}");
    }
    let saw = |harness: &UiHarness| -> Vec<Entity> {
        let heard = heard(harness, owned::DAMAGE, other).into_iter();
        heard.map(|(actor, _)| actor).collect()
    };
    assert_eq!(saw(&harness), [sexton, sexton]);

    // A neighbour's is the neighbour's.
    let cost = struck(&mut harness, &mut |harness| {
        let blow = DamageRequest::new(engine, 2.0).with_source(by);
        blow.apply(harness.world_mut());
    });
    assert!((cost - 0.04).abs() < 0.002, "{cost}");
    assert_eq!(saw(&harness), [sexton, sexton, by]);

    // Fifty more break it, and end nothing.
    struck(&mut harness, &mut |harness| {
        for _ in 0..50 {
            let blow = DamageRequest::new(engine, 2.0).with_source(sexton);
            blow.apply(harness.world_mut());
            harness.step(1);
        }
    });
    assert!(value(&harness, engine, "condition") < 0.001);
    assert_eq!(parish::engine(harness.world()), Some(engine));

    // Nor does one of more than its health, and the next costs as ever.
    for (by, costs) in [(60.0, 1.0), (2.0, 0.04)] {
        set_value(&mut harness, engine, "condition", 1.0);
        let cost = struck(&mut harness, &mut |harness| {
            DamageRequest::new(engine, by).apply(harness.world_mut());
        });
        assert!((cost - costs).abs() < 0.002, "{by} cost it {cost}");
    }
}

#[test]
fn a_neighbours_graft_and_the_gate_are_acts_an_edict_names() {
    let mut harness = hearing();
    start(&mut harness);
    harness.step(2);
    let (_, all) = alone(&mut harness);
    let (sexton, by) = (player_entity(&harness), all[1]);
    let hour = hour(&harness);

    // A neighbour on the slab, in sight of one who stands by. However many
    // frames come before a step, none of the hours passes in them; and who
    // sees it does before any has.
    keep(&mut harness);
    let (body, ..) = dead_by_the_slab(&mut harness);
    let beside = at(&harness) + Vec2::new(60.0, 20.0);
    teleport(harness.world_mut(), by, beside);
    harness.step(30);
    let work = |harness: &mut UiHarness, body: u64, seen: bool| {
        // Half a step gone by, so that none falls due in the eight frames.
        harness.harness_mut().set_dt(1.0 / 120.0);
        harness.step(1);
        let from = sim_clock(harness).now();
        harness.harness_mut().set_dt(1.0 / 6000.0);
        slab::begin(harness.world_mut(), Work::Render { body }).expect("it begins");
        harness.step(8);
        let waits = sim_clock(harness).now() == from;
        assert_eq!(waits, seen, "no step has run");
        harness.harness_mut().set_dt(1.0 / 60.0);
        harness.step(3);
        let passed = sim_clock(harness).now() - from;
        assert!(passed > 4 * hour && passed < 5 * hour, "{passed}");
    };
    work(&mut harness, body, true);
    let saw = heard(&harness, law::DESECRATION, by);
    assert!(
        matches!(saw[..], [(actor, late)] if actor == sexton && late < hour),
        "{saw:?}"
    );

    // A stranger's, as well seen, is no act.
    keep(&mut harness);
    let slab = slab::slab(harness.world()).expect("the slab");
    let lies = of(&harness, slab) + Vec2::new(16.0, 10.0);
    body_at(&mut harness, lies);
    at_slab(&mut harness);
    let waiting = slab::waiting(harness.world());
    assert_eq!(waiting.len(), 1);
    work(&mut harness, waiting[0].0, false);
    harness.step(60);
    assert_eq!(heard(&harness, law::DESECRATION, by).len(), 1);

    // Short of the road's supply the gate refuses him, and he has done
    // nothing.
    keep(&mut harness);
    let (gate, back) = {
        let town = harness.world().resource::<Town>();
        (centre(&town.gate), town.gate_return)
    };
    teleport(harness.world_mut(), by, back + Vec2::new(0.0, 60.0));
    teleport(harness.world_mut(), sexton, back);
    set_value(&mut harness, sexton, "supply", 1.0);
    harness.step(30);
    teleport(harness.world_mut(), sexton, gate);
    step_until(&mut harness, 10, "the gate's answer", |harness| {
        harness.world().get_resource::<Refusal>().is_some()
    });
    harness.step(60);
    assert_eq!(heard(&harness, law::LEFT, by), []);

    // With it he has left, though he steps back off the gate before the step
    // that finds who saw: once, and not again on the way home.
    teleport(harness.world_mut(), sexton, back);
    set_value(&mut harness, sexton, "supply", 6.0);
    harness.step(30);
    teleport(harness.world_mut(), sexton, gate);
    step_until(&mut harness, 10, "the gate takes him", |harness| {
        harness.world().resource::<Trip>().held
    });
    teleport(harness.world_mut(), sexton, back);
    step_until(&mut harness, 300, "the site", |harness| {
        room(harness).as_deref() == Some(YARD) && !tungsten::areas::changing(harness.world())
    });
    assert!(!harness.world().resource::<Trip>().held);
    let saw = heard(&harness, law::LEFT, by);
    assert!(
        matches!(saw[..], [(actor, late)] if actor == sexton && late < hour),
        "{saw:?}"
    );
    home(&mut harness);
    harness.step(60);
    assert_eq!(heard(&harness, law::LEFT, by).len(), 1);
}

#[test]
fn what_he_did_is_kept_whoever_saw() {
    let mut harness = hearing();
    start(&mut harness);
    harness.step(2);
    let (_, all) = alone(&mut harness);
    let (sexton, engine) = (player_entity(&harness), engine(&harness));
    keep(&mut harness);

    // A theft; ten blows in an hour, which are one; a forbidden power; a
    // neighbour on the slab; and the road.
    let casks = offers(&harness, owned::TAKE);
    press_at(&mut harness, casks, owned::TAKE);
    for _ in 0..10 {
        let blow = DamageRequest::new(engine, 1.0).with_source(sexton);
        blow.apply(harness.world_mut());
        harness.step(3);
    }
    let mut watch = Watch::default();
    let ground = at(&harness) + Vec2::new(0.0, 60.0);
    assert_eq!(
        press(&mut harness, &mut watch, "skill_pit", ground),
        ["wrack"]
    );
    let (body, _, who) = dead_by_the_slab(&mut harness);
    slab::begin(harness.world_mut(), Work::Render { body }).expect("it begins");
    harness.step(5);
    keep(&mut harness);
    to_site(&mut harness);
    let parish = || Some("the parish's".to_owned());
    let five = [
        ("theft", parish()),
        ("damage", parish()),
        ("heresy", None),
        ("desecration", Some(Townsperson::name(&who))),
        ("left", None),
    ];
    let five = five.map(|(act, of)| (act.to_owned(), of));
    assert_eq!(done(&harness), five);
    let saw = harness.world().resource::<Heard>().0.iter();
    let his: Vec<&Witnessed> = saw
        .map(|(seen, _)| seen)
        .filter(|it| it.actor == sexton)
        .collect();
    assert_eq!(his, Vec::<&Witnessed>::new(), "nobody saw");
    assert_eq!(all.len(), 15);

    // Kept through a save and a load.
    let (kept, saved) = (deeds(&harness), save::capture(harness.world()));
    let mut harness = hearing();
    start_with(&mut harness, RunStart::from(saved.expect("the run saves")));
    assert_eq!(deeds(&harness), kept);

    // A power used once is one deed and one act, here before a witness.
    quiet_site(&mut harness);
    let sexton = sexton::entity(harness.world()).expect("a run is live");
    let beside = at(&harness) + Vec2::new(60.0, 0.0);
    let by = bystander_at(&mut harness, beside);
    harness.step(30);
    let ground = at(&harness) + Vec2::new(0.0, 60.0);
    let mut watch = Watch::default();
    assert_eq!(
        press(&mut harness, &mut watch, "skill_pit", ground),
        ["wrack"]
    );
    harness.step(60);
    let saw = heard(&harness, law::POWERS, by);
    assert!(
        matches!(saw[..], [(actor, _)] if actor == sexton),
        "{saw:?}"
    );
    assert_eq!(deeds(&harness)[..5], kept);
    assert_eq!(deeds(&harness).len(), 6);

    // Sixteen are kept, the oldest going first.
    for _ in 6..16 {
        assert!(law::act(harness.world_mut(), law::LEFT, sexton, None));
    }
    assert_eq!(
        (deeds(&harness).len(), &deeds(&harness)[..5]),
        (16, &kept[..])
    );
    assert!(law::act(harness.world_mut(), law::LEFT, sexton, None));
    let now = deeds(&harness);
    assert_eq!((now.len(), &now[..4]), (16, &kept[1..]));
}
