//! The stocks (SX56): six hours of them for one with three of heresy, the
//! Sexton's passed as a sleep is and a neighbour's stood out, fed, wanting
//! nothing else and judged for nothing they are; and what is thought of them
//! after.

use example_04_sexton::features::annals::{self, How};
use example_04_sexton::features::graft::{Deed, Operation, slab};
use example_04_sexton::features::law::{self, Held, Offences, stocks};
use example_04_sexton::features::notebook;
use example_04_sexton::features::town::Town;
use example_04_sexton::features::trip::Trip;
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use tungsten::core::physics::teleport;
use tungsten::core::save::Value;
use tungsten::core::{Entity, Transform, Vec2};
use tungsten::kit::{
    Counters, Health, Perception, SmartObject, add_opinion, opinion, reservation_of, tell, tell_lie,
};
use tungsten::testing::UiHarness;

use super::edicts::enact;
use super::graft::dead_by_the_slab;
use super::law::{act_seen, confrontations, doing, off, offence, run, under};
use super::notebook::still;
use super::{
    centre, holder_of, player_entity, probe, put, room, saved_as, set_value, sim_clock, skip_hours,
    skip_to, start_with, stays, step_until, tagged, time_at, townspeople, value, wardens,
};

/// Where the town's stocks stand.
fn stand(harness: &UiHarness) -> Vec2 {
    let (stocks, _) = stocks::terms(harness.world()).expect("the town's stocks");
    let placed = harness.world().get::<Transform>(stocks);
    placed.expect("placed").position
}

/// What stands against `who`: their offences unanswered, and their heresy.
fn stands(harness: &UiHarness, who: Entity) -> (i64, i64) {
    let counters = harness.world().get::<Counters>(who).expect("counters");
    (offence(harness, who), counters.get(law::HERESY))
}

/// Has `heresy` stand against `who`.
fn against(harness: &mut UiHarness, who: Entity, heresy: i64) {
    let counters = harness.world_mut().get_mut::<Counters>(who);
    counters.expect("counters").set(law::HERESY, heresy);
}

/// Puts `body` `off` from `who`.
fn beside(harness: &mut UiHarness, body: Entity, who: Entity, off: Vec2) {
    let placed = harness.world().get::<Transform>(who).expect("placed");
    let at = placed.position + off;
    teleport(harness.world_mut(), body, at);
}

/// Whether `looker`'s last look saw `body`.
fn sees(harness: &UiHarness, looker: Entity, body: Entity) -> bool {
    let sight = harness.world().get::<Perception>(looker);
    sight.is_some_and(|sight| sight.sees(body))
}

/// Hours of the world's from `from` to now.
fn hours_since(harness: &UiHarness, from: u64) -> f64 {
    let hour = time_at(harness, 1, 8.0) - time_at(harness, 1, 7.0);
    (sim_clock(harness).now() - from) as f64 / hour as f64
}

/// The world time `who` is held until.
fn held(harness: &UiHarness, who: Entity) -> Option<u64> {
    harness.world().get::<Held>(who).map(|held| held.until)
}

fn health(harness: &UiHarness, who: Entity) -> f32 {
    let health = harness.world().get::<Health>(who);
    health.expect("their health").current()
}

/// Steps until `who` is arrested: the world time it was at, and their food
/// the frame before it.
fn arrested(harness: &mut UiHarness, who: Entity) -> (u64, f64) {
    let before = confrontations(harness).len();
    for _ in 0..1200 {
        let food = value(harness, who, "food");
        harness.step(1);
        if let Some(event) = confrontations(harness).get(before) {
            assert_eq!(event.detail, stocks::ARRESTED);
            return (event.at, food);
        }
    }
    panic!("nobody is arrested");
}

/// A run he is arrested in where `stood` puts him, a Warden `east` of him,
/// with `begins` to have him about something `early` frames before it; the
/// frames are of a run without. The run, and the world time he is taken at.
fn taken_as<T>(
    stood: impl Fn(&mut UiHarness) -> T,
    east: f32,
    early: u32,
    begins: impl Fn(&mut UiHarness, T),
) -> (UiHarness, u64) {
    let mut frames = None;
    loop {
        let mut harness = run(None);
        let about = stood(&mut harness);
        let (sexton, law) = (player_entity(&harness), wardens(&harness));
        against(&mut harness, sexton, 3);
        beside(&mut harness, law[0], sexton, Vec2::new(east, 0.0));
        let Some(frames) = frames else {
            let of = step_until(&mut harness, 1200, "he is arrested", |harness| {
                !confrontations(harness).is_empty()
            });
            frames = Some(of);
            continue;
        };
        harness.step(frames - early);
        begins(&mut harness, about);
        let (from, _) = arrested(&mut harness, sexton);
        return (harness, from);
    }
}

#[test]
fn three_of_heresy_is_six_hours_in_the_stocks() {
    // Dusk, with the curfew to come: two rites' worth against him in one
    // step, over three that stood, and a Warden who sees him.
    let mut harness = run(None);
    skip_to(&mut harness, 1, 18.4);
    enact(&mut harness, "pit");
    enact(&mut harness, "curfew");
    let (sexton, law) = (player_entity(&harness), wardens(&harness));
    let teller = townspeople(harness.world())[0].1;
    set_value(&mut harness, sexton, "food", 0.7);
    beside(&mut harness, law[0], sexton, Vec2::new(100.0, 0.0));
    against(&mut harness, sexton, 3);
    for listener in [law[0], law[1]] {
        let world = harness.world_mut();
        tell_lie(world, teller, listener, law::POWERS, sexton, None).expect("told");
        harness.step(1);
    }
    assert_eq!(stands(&harness, sexton), (2, 7));
    let (from, food) = arrested(&mut harness, sexton);
    let event = confrontations(&harness).pop().expect("in the annals");
    assert_eq!(event.subject.name, "the Sexton");
    let told = annals::subject(harness.world(), teller).name;
    let told = format!("told to the Warden by {told}");
    let causes: Vec<_> = event
        .causes
        .iter()
        .map(|cause| (cause.word.as_str(), cause.amount))
        .collect();
    let wanted = [
        ("the rite", None),
        (told.as_str(), None),
        ("counts of heresy", Some(7.0)),
    ];
    assert_eq!(causes, wanted);

    // Stood there, the six hours pass, and he has gone no hungrier.
    step_until(&mut harness, 4, "his hours pass", |harness| {
        hours_since(harness, from) >= 6.0
    });
    let passed = hours_since(&harness, from);
    let fed = value(&harness, sexton, "food");
    println!("{passed:.3} hours, food {food:.3} to {fed:.3}");
    assert!(passed < 6.02 && (food - fed).abs() < 0.005);
    assert_eq!(stands(&harness, sexton), (0, 2));
    let offences = harness.world().get::<Offences>(sexton).expect("judged");
    assert!(offences.kept.iter().all(|kept| kept.answered == Some(from)));
    assert!(off(&harness, sexton, stand(&harness)) < 40.0);
    harness.step(2);
    assert_eq!(held(&harness, sexton), None);
    assert!(probe(&harness, law::PROBE, Value::Null)["held"].is_null());
    assert!(!tagged(&harness, sexton, "state.held"));
    let rows = notebook::rows(harness.world());
    let row = rows.iter().find(|row| row.line.contains("the stocks"));
    let row = row.expect("an entry");
    println!("{} / {}", row.line, row.because);

    // Half past midnight and a Warden by: he has an hour to be abroad in, and
    // is abroad after it.
    let mut seen = 0;
    beside(&mut harness, law[0], sexton, Vec2::new(60.0, 0.0));
    while hours_since(&harness, from) < 6.9 {
        harness.step(1);
        seen += i32::from(sees(&harness, law[0], sexton));
        assert_eq!(stands(&harness, sexton), (0, 2));
        assert_eq!(held(&harness, sexton), None);
    }
    assert!(seen > 60, "seen {seen} frames");
    beside(&mut harness, law[0], sexton, Vec2::new(60.0, 0.0));
    step_until(&mut harness, 200, "abroad again", |harness| {
        stands(harness, sexton) == (1, 3)
    });

    // Five hours into a charge of his hunger: fed out of it, and unhurt.
    let mut harness = under("curfew");
    let (sexton, law) = (player_entity(&harness), wardens(&harness));
    let teller = townspeople(harness.world())[0].1;
    beside(&mut harness, teller, sexton, Vec2::new(60.0, 0.0));
    harness.step(30);
    let abroad = act_seen(&mut harness, "abroad", sexton, teller);
    set_value(&mut harness, sexton, "food", 0.0);
    skip_hours(&mut harness, 5.0);
    harness.step(1);
    assert!(tagged(&harness, sexton, "need.starving"));
    let whole = health(&harness, sexton);
    against(&mut harness, sexton, 3);
    beside(&mut harness, law[0], sexton, Vec2::new(100.0, 0.0));
    let (from, food) = arrested(&mut harness, sexton);
    assert_eq!(food, 0.0);
    step_until(&mut harness, 4, "his hours pass", |harness| {
        hours_since(harness, from) >= 6.0
    });
    harness.step(2);
    let fed = value(&harness, sexton, "food");
    assert!((fed - 0.15).abs() < 0.002, "fed to {fed}");
    assert!(!tagged(&harness, sexton, "need.starving"));
    assert_eq!(health(&harness, sexton), whole);

    // What nobody told the law of him from before it is still to be judged.
    assert_eq!(stands(&harness, sexton), (0, 0));
    assert!(tell(harness.world_mut(), teller, law[1], abroad));
    harness.step(1);
    assert_eq!(stands(&harness, sexton), (1, 1));

    // As the gate has taken him, and as he lies down to a body on the slab:
    // he goes neither out nor on with it, and the hours are the stocks' alone.
    let gate = |harness: &UiHarness| centre(&harness.world().resource::<Town>().gate);
    let by_the_gate = |harness: &mut UiHarness| {
        let sexton = player_entity(harness);
        let edge = gate(harness) - Vec2::new(44.0, 0.0);
        teleport(harness.world_mut(), sexton, edge);
    };
    let (mut harness, from) = taken_as(by_the_gate, -60.0, 2, |harness, ()| {
        let (sexton, gate) = (player_entity(harness), gate(harness));
        teleport(harness.world_mut(), sexton, gate - Vec2::new(26.0, 0.0));
        harness.step(1);
        assert!(harness.world().resource::<Trip>().held, "it has him");
    });
    let supply = value(&harness, player_entity(&harness), "supply");
    harness.step(300);
    let passed = hours_since(&harness, from);
    println!("from the gate: {passed:.3} hours, supply {supply}");
    assert!((6.3..6.5).contains(&passed));
    let sexton = player_entity(&harness);
    assert_eq!(value(&harness, sexton, "supply"), supply);
    assert_eq!(room(&harness), None, "in town");
    assert!(off(&harness, sexton, stand(&harness)) < 40.0);

    let body = |harness: &mut UiHarness| dead_by_the_slab(harness).0;
    let (mut harness, from) = taken_as(body, 60.0, 1, |harness, body| {
        slab::begin(harness.world_mut(), Deed::Render { body }).expect("it begins");
    });
    let sexton = player_entity(&harness);
    let whole = harness.world().get::<Operation>(sexton).cloned();
    let whole = whole.expect("begun");
    harness.step(60);
    let passed = hours_since(&harness, from);
    println!("from the slab: {passed:.3} hours, {whole:?}");
    assert!((6.0..6.2).contains(&passed));
    let open = harness.world().get::<Operation>(sexton).cloned();
    assert_eq!(open, Some(whole), "to be gone on with");
}

#[test]
fn a_neighbour_walks_to_the_stocks_and_nothing_else() {
    let mut harness = run(None);
    skip_to(&mut harness, 1, 18.0);
    enact(&mut harness, "curfew");
    let law = wardens(&harness);
    let (id, cook) = holder_of(&harness, "cook");
    put(&mut harness, cook, "refectory");
    against(&mut harness, cook, 4);
    beside(&mut harness, law[0], cook, Vec2::new(60.0, 0.0));
    let sexton = player_entity(&harness);
    beside(&mut harness, sexton, cook, Vec2::new(0.0, 60.0));
    let (from, food) = arrested(&mut harness, cook);
    let until = held(&harness, cook).expect("held");
    assert_eq!(stands(&harness, cook), (0, 1));
    harness.step(2);
    let event = confrontations(&harness).pop().expect("in the annals");
    let how = event.reach.as_ref().map(|reach| reach.how);
    assert_eq!(how, Some(How::Saw), "he stood by");

    // There, and through the evening's meal.
    let place = stand(&harness);
    let walked = step_until(&mut harness, 900, "at the stocks", |harness| {
        assert_eq!(doing(harness, cook).as_deref(), Some(stocks::STOCKS));
        off(harness, cook, place) < 40.0
    });
    println!("there in {walked} frames");
    while hours_since(&harness, time_at(&harness, 1, 19.0).min(from)) < 1.9 {
        harness.step(1);
        assert_eq!(doing(&harness, cook).as_deref(), Some(stocks::STOCKS));
        assert!(off(&harness, cook, place) < 40.0);
    }
    assert!((value(&harness, cook, "food") - food).abs() < 0.01);

    // Held through a save, and back there after it.
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved));
    let cook = saved_as(&harness, id, "team.town").expect("the cook");
    assert_eq!(held(&harness, cook), Some(until));
    step_until(&mut harness, 900, "at the stocks again", |harness| {
        off(harness, cook, place) < 40.0
    });

    // Past the curfew's hour with a Warden's eye on them: no offence.
    let law = wardens(&harness);
    stays(&mut harness, law[0]);
    skip_to(&mut harness, 1, 23.0);
    beside(&mut harness, law[0], cook, Vec2::new(60.0, 0.0));
    let mut seen = 0;
    for _ in 0..400 {
        harness.step(1);
        seen += i32::from(sees(&harness, law[0], cook));
        assert_eq!(doing(&harness, cook).as_deref(), Some(stocks::STOCKS));
        assert_eq!(stands(&harness, cook), (0, 1));
    }
    assert!(seen > 60, "seen {seen} frames");

    // Let out they go home, and to their work in the morning.
    let left = hours_since(&harness, from);
    skip_hours(&mut harness, 5.95 - left);
    step_until(&mut harness, 60, "let out", |harness| {
        held(harness, cook).is_none()
    });
    let passed = hours_since(&harness, from);
    assert!((6.0..6.02).contains(&passed), "{passed} hours");
    harness.step(2);
    assert!(!tagged(&harness, cook, "state.held"));
    let off_there = doing(&harness, cook);
    assert_ne!(off_there.as_deref(), Some(stocks::STOCKS));
    skip_to(&mut harness, 2, 7.5);
    step_until(&mut harness, 3000, "at work", |harness| {
        let held = reservation_of(harness.world(), cook);
        held.is_some_and(|held| {
            let smart = harness.world().get::<SmartObject>(held.object());
            let advert = smart.and_then(|smart| smart.advert(held.advert()));
            advert.is_some_and(|advert| advert.tags().iter().any(|tag| tag == "advert.work"))
        })
    });
}

#[test]
fn who_stood_there_is_thought_the_better_of() {
    let mut harness = run(None);
    let all = still(&mut harness);
    let (sexton, law) = (player_entity(&harness), wardens(&harness));
    let held = all[3];
    let of = |harness: &UiHarness, who: Entity| {
        [all[0], all[1], all[2]].map(|holder| opinion(harness.world(), holder, who))
    };
    for who in [sexton, held] {
        for (holder, by) in [(all[0], -30), (all[1], -3), (all[2], 12)] {
            let by = by - i64::from(opinion(harness.world(), holder, who));
            add_opinion(harness.world_mut(), holder, who, by);
        }
        assert_eq!(of(&harness, who), [-30, -3, 12]);
        against(&mut harness, who, 3);
        beside(&mut harness, law[0], who, Vec2::new(100.0, 0.0));
        arrested(&mut harness, who);
        if who == held {
            assert_eq!(of(&harness, who), [-30, -3, 12], "not before");
            skip_hours(&mut harness, 6.0);
        }
        harness.step(4);
        assert_eq!(of(&harness, who), [-25, 2, 12]);
    }
}
