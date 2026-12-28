//! The law's judging of an act it saw or was told of, the Warden's beat and
//! his confrontation, and what it costs: `edicts` holds what is in force.

use std::collections::HashSet;

use example_04_sexton::features::annals::{Annals, Event, Kind};
use example_04_sexton::features::law::{self, Offence, Offences};
use example_04_sexton::features::people::Townsperson;
use example_04_sexton::features::stages;
use tungsten::core::physics::teleport;
use tungsten::core::save::Value;
use tungsten::core::{Entity, EventCursor, EventQueue, Vec2};
use tungsten::kit::{Counters, Tags, Witnessed, reservation_of};
use tungsten::testing::UiHarness;

use super::edicts::enact;
use super::{
    at, bystander_at, harness, holder_of, player_entity, probe, put, set_value, start, step_until,
    value,
};

/// The town's Warden.
fn warden(harness: &UiHarness) -> Entity {
    let mut tagged = harness.world().query::<(Entity, &Tags)>();
    let warden = tagged.find(|(_, tags)| tags.has(law::LAW));
    warden.expect("the town's Warden").0
}

/// A fresh run, two steps in, `edict` in force or none.
fn run(edict: Option<&str>) -> UiHarness {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    if let Some(edict) = edict {
        enact(&mut harness, edict);
    }
    harness
}

/// `who`'s counter of offences.
fn offence(harness: &UiHarness, who: Entity) -> i64 {
    let counters = harness.world().get::<Counters>(who);
    counters.map_or(0, |counters| counters.get("offence"))
}

/// The offences `who` keeps.
fn kept(harness: &UiHarness, who: Entity) -> Vec<Offence> {
    let offences = harness.world().get::<Offences>(who);
    offences.map_or_else(Vec::new, |offences| offences.kept.clone())
}

/// The annals' confrontations.
fn confrontations(harness: &UiHarness) -> Vec<Event> {
    let annals = harness.world().resource::<Annals>();
    annals.of(Kind::Confrontation).cloned().collect()
}

/// His forbidden skill, aimed north of him: two frames, the press and
/// its release. His corruption rises by its cost.
fn wrack(harness: &mut UiHarness) {
    let sexton = player_entity(harness);
    let before = value(harness, sexton, "corruption");
    let ground = at(harness) + Vec2::new(0.0, -60.0);
    let args = Value::from_iter([("at", vec![ground.x, ground.y])]);
    let read = probe(harness, "view", args);
    let axis = |i: usize| read["screen"][i].as_f64().expect("a screen point") as f32;
    harness.harness_mut().set_cursor(axis(0), axis(1));
    harness.harness_mut().press_action("skill_pit");
    harness.step(1);
    harness.harness_mut().release_action("skill_pit");
    harness.step(1);
    let rose = value(harness, sexton, "corruption") - before;
    assert!((rose - 0.12).abs() < 1e-6, "the rite's cost: {rose}");
}

/// The witnessings sent since `seen` last read, as `(witness, act, actor,
/// told)`, and each whole.
fn witnessed(harness: &UiHarness, seen: &mut EventCursor<Witnessed>) -> Vec<Witnessed> {
    let queue = harness.world().resource::<EventQueue<Witnessed>>();
    seen.read(queue).cloned().collect()
}

/// Steps until a confrontation is recorded, at most `frames`: the event,
/// and `who`'s `stats` at the frame before it and at its own.
fn confronted(
    harness: &mut UiHarness,
    frames: u32,
    who: Entity,
    stats: [&str; 2],
) -> (Event, [f64; 2], [f64; 2]) {
    let read = |harness: &UiHarness| stats.map(|stat| value(harness, who, stat));
    for _ in 0..frames {
        let before = read(harness);
        harness.step(1);
        if let Some(event) = confrontations(harness).first() {
            return (event.clone(), before, read(harness));
        }
    }
    panic!("no confrontation within {frames} frames");
}

#[test]
fn the_warden_walks_his_beat() {
    let mut harness = run(None);
    let warden = warden(&harness);
    let mut lamps = HashSet::new();
    for _ in 0..3000 {
        harness.step(1);
        if let Some(held) = reservation_of(harness.world(), warden) {
            assert_eq!(held.advert(), law::BEAT, "no offence, no confrontation");
            lamps.insert(held.object());
        }
    }
    println!("{} lamps walked in 3000 frames", lamps.len());
    assert!(lamps.len() >= 3, "{} lamps", lamps.len());
    for lamp in lamps {
        let tags = harness.world().get::<Tags>(lamp).expect("a lamp");
        assert!(tags.has("lamp"));
    }
    assert_eq!(confrontations(&harness), []);
}

#[test]
fn a_rite_he_sees_is_confronted_and_costs_what_the_edict_says() {
    let mut harness = run(Some("pit"));
    let (sexton, warden) = (player_entity(&harness), warden(&harness));
    let near = at(&harness) + Vec2::new(120.0, 0.0);
    teleport(harness.world_mut(), warden, near);
    set_value(&mut harness, sexton, "mood", 0.8);
    set_value(&mut harness, sexton, "faith", 0.8);
    harness.step(2);
    assert_eq!(
        (offence(&harness, sexton), kept(&harness, sexton)),
        (0, vec![])
    );

    // The rite, in his sight: one offence at the next relations pass.
    wrack(&mut harness);
    harness.step(2);
    assert_eq!(offence(&harness, sexton), 1);
    let offences = kept(&harness, sexton);
    assert_eq!(offences.len(), 1, "{offences:?}");
    let judged = &offences[0];
    assert_eq!(
        (
            judged.edict.as_str(),
            judged.act.as_str(),
            judged.told,
            judged.answered
        ),
        ("pit", "heresy", false, None)
    );

    // The confrontation: its event, the penance, the offence answered.
    let (event, before, after) = confronted(&mut harness, 1200, sexton, ["mood", "faith"]);
    assert_eq!(event.subject.name, "the Sexton");
    assert_eq!(
        (event.detail.as_str(), event.public),
        ("confronted.pit", true)
    );
    let causes: Vec<&str> = event
        .causes
        .iter()
        .map(|cause| cause.word.as_str())
        .collect();
    assert_eq!(causes, ["the rite", "seen by the Warden"]);
    let fell = [before[0] - after[0], before[1] - after[1]];
    assert!((fell[0] - 0.3).abs() < 0.02, "his mood fell {}", fell[0]);
    assert!((fell[1] - 0.25).abs() < 0.02, "his faith fell {}", fell[1]);
    assert_eq!(offence(&harness, sexton), 0);
    assert_eq!(kept(&harness, sexton)[0].answered, Some(event.at));

    // No second confrontation for the one offence.
    harness.step(600);
    assert_eq!(confrontations(&harness), [event]);
    assert_eq!(offence(&harness, sexton), 0);
}

#[test]
fn the_edict_judges_a_townsperson_as_it_judges_him() {
    let mut harness = run(Some("marks"));
    let warden = warden(&harness);
    let (_, cook) = holder_of(&harness, "cook");
    put(&mut harness, cook, "square");
    harness.step(1);
    let stood = harness.world().get::<tungsten::core::Transform>(cook);
    let near = stood.expect("placed").position + Vec2::new(100.0, 0.0);
    teleport(harness.world_mut(), warden, near);
    set_value(&mut harness, cook, "mood", 0.8);
    harness.step(2);

    // Past the marks in his sight: the marks he sees on them, judged at the
    // law's next look.
    set_value(&mut harness, cook, "corruption", 0.55);
    step_until(&mut harness, 40, "the marks judged", |harness| {
        offence(harness, cook) == 1
    });
    let offences = kept(&harness, cook);
    assert_eq!(offences.len(), 1, "{offences:?}");
    assert_eq!(
        (
            offences[0].edict.as_str(),
            offences[0].act.as_str(),
            offences[0].told
        ),
        ("marks", "marks", false)
    );
    let annals = harness.world().resource::<Annals>();
    let marks: Vec<Event> = annals.of(Kind::Stage).cloned().collect();
    assert_eq!(marks.len(), 1, "{marks:?}");
    let act = marks[0].act.clone().expect("the stage keeps its act");
    assert_eq!(act.id, stages::CROSSED);
    // Back from them and into them again before he comes: what he confronts
    // is what he saw.
    for to in [0.4, 0.55] {
        set_value(&mut harness, cook, "corruption", to);
        harness.step(3);
    }
    let annals = harness.world().resource::<Annals>();
    assert_eq!(annals.of(Kind::Stage).count(), 2);

    // The confrontation names them and takes what it takes of him.
    let (event, before, after) = confronted(&mut harness, 1200, cook, ["mood", "corruption"]);
    let name = harness
        .world()
        .get::<Townsperson>(cook)
        .expect("rolled")
        .name();
    assert_eq!(event.subject.name, name);
    assert_eq!(event.causes[0].word, "the marks");
    assert_eq!(event.causes[0].event, Some(marks[0].id));
    assert_eq!(event.causes[1].word, "seen by the Warden");
    let fell = before[0] - after[0];
    assert!((fell - 0.1).abs() < 0.02, "their mood fell {fell}");
    assert_eq!(offence(&harness, cook), 0);
    harness.step(600);
    assert_eq!(confrontations(&harness).len(), 1);
}

#[test]
fn no_edict_no_offence_and_no_witness_no_offence() {
    // With no edict in force, a rite the Warden sees judges nothing.
    let mut harness = run(None);
    let (sexton, warden) = (player_entity(&harness), self::warden(&harness));
    let near = at(&harness) + Vec2::new(120.0, 0.0);
    teleport(harness.world_mut(), warden, near);
    harness.step(2);
    let mut seen = EventCursor::<Witnessed>::new();
    witnessed(&harness, &mut seen);
    wrack(&mut harness);
    let mut saw = witnessed(&harness, &mut seen);
    for _ in 0..30 {
        harness.step(1);
        saw.extend(witnessed(&harness, &mut seen));
    }
    let his: Vec<&Witnessed> = saw.iter().filter(|saw| saw.witness == warden).collect();
    assert_eq!(his.len(), 1, "{saw:?}");
    assert_eq!(
        (his[0].act.as_str(), his[0].actor, his[0].told),
        ("heresy", sexton, false)
    );
    assert_eq!(
        (offence(&harness, sexton), kept(&harness, sexton)),
        (0, vec![])
    );

    // With it in force and no one in sight: nothing.
    let corner = Vec2::new(112.0, 1424.0);
    let mut harness = run(Some("pit"));
    let sexton = player_entity(&harness);
    teleport(harness.world_mut(), sexton, corner);
    harness.step(2);
    let mut seen = EventCursor::<Witnessed>::new();
    witnessed(&harness, &mut seen);
    wrack(&mut harness);
    let mut saw = witnessed(&harness, &mut seen);
    for _ in 0..30 {
        harness.step(1);
        saw.extend(witnessed(&harness, &mut seen));
    }
    assert_eq!(saw, []);
    assert_eq!(
        (offence(&harness, sexton), kept(&harness, sexton)),
        (0, vec![])
    );

    // A townsperson who sees it, 90 px from the Warden, tells him: one
    // offence, told.
    let mut harness = run(Some("pit"));
    let (sexton, warden) = (player_entity(&harness), self::warden(&harness));
    teleport(harness.world_mut(), sexton, corner);
    let teller = bystander_at(&mut harness, corner + Vec2::new(200.0, 0.0));
    teleport(harness.world_mut(), warden, corner + Vec2::new(290.0, 0.0));
    set_value(&mut harness, sexton, "mood", 0.8);
    harness.step(2);
    let mut seen = EventCursor::<Witnessed>::new();
    witnessed(&harness, &mut seen);
    wrack(&mut harness);
    let mut saw = witnessed(&harness, &mut seen);
    for _ in 0..30 {
        harness.step(1);
        saw.extend(witnessed(&harness, &mut seen));
    }
    let heard: Vec<(Entity, bool)> = saw.iter().map(|saw| (saw.witness, saw.told)).collect();
    assert_eq!(heard, [(teller, false), (warden, true)], "{saw:?}");
    assert_eq!(offence(&harness, sexton), 1);
    let offences = kept(&harness, sexton);
    assert_eq!(offences.len(), 1, "{offences:?}");
    assert!(offences[0].told);

    // That witnessing sent again is judged no second time.
    let again = saw[1].clone();
    let queue = harness.world_mut().resource_mut::<EventQueue<Witnessed>>();
    queue.send(again);
    harness.step(2);
    assert_eq!(offence(&harness, sexton), 1);
    assert_eq!(kept(&harness, sexton), offences);

    // And the confrontation that follows takes the penance once.
    let (event, before, after) = confronted(&mut harness, 1200, sexton, ["mood", "faith"]);
    assert_eq!(event.causes[1].word, "told to the Warden");
    let fell = before[0] - after[0];
    assert!((fell - 0.3).abs() < 0.02, "his mood fell {fell}");
    assert_eq!(offence(&harness, sexton), 0);
    harness.step(600);
    assert_eq!(confrontations(&harness).len(), 1);
}
