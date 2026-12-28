//! The law's judging of an act it saw or was told of, the Wardens' beat, where
//! they look for an offender, the confrontation and what it costs: `edicts`
//! holds what is in force, `stocks` what an arrest is.

use std::collections::HashSet;

use example_04_sexton::features::annals::{self, Annals, Event, Kind};
use example_04_sexton::features::law::search::{self, Seeks};
use example_04_sexton::features::law::{self, Offence, Offences, Sought};
use example_04_sexton::features::people::Townsperson;
use example_04_sexton::features::stages;
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use tungsten::core::lighting::light_level;
use tungsten::core::physics::teleport;
use tungsten::core::save::Value;
use tungsten::core::{Entity, EventCursor, EventQueue, Position, Transform, Vec2};
use tungsten::kit::{
    Counters, Perception, Tags, Witnessed, make_act, reservation_of, tell, tell_lie,
};
use tungsten::testing::UiHarness;

use super::edicts::enact;
use super::notebook::{gather, still};
use super::{
    at, bystander_at, district, harness, holder_of, player_entity, probe, put, set_value, skip_to,
    start, start_with, stays, step_until, tagged, townspeople, value, warden, wardens,
};

/// The town's four corners, each far from the lamps, the beat and the others.
const CORNERS: [Vec2; 4] = [
    Vec2::new(112.0, 1424.0),
    Vec2::new(1280.0, 128.0),
    Vec2::new(1424.0, 1424.0),
    Vec2::new(128.0, 128.0),
];

/// A fresh run, two steps in, `edict` in force or none.
pub(super) fn run(edict: Option<&str>) -> UiHarness {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    if let Some(edict) = edict {
        enact(&mut harness, edict);
    }
    harness
}

/// `who`'s counter of offences.
pub(super) fn offence(harness: &UiHarness, who: Entity) -> i64 {
    let counters = harness.world().get::<Counters>(who);
    counters.map_or(0, |counters| counters.get("offence"))
}

/// The offences `who` keeps.
fn kept(harness: &UiHarness, who: Entity) -> Vec<Offence> {
    let offences = harness.world().get::<Offences>(who);
    offences.map_or_else(Vec::new, |offences| offences.kept.clone())
}

/// The annals' confrontations.
pub(super) fn confrontations(harness: &UiHarness) -> Vec<Event> {
    let annals = harness.world().resource::<Annals>();
    annals.of(Kind::Confrontation).cloned().collect()
}

/// How far `who` stands from `point`.
pub(super) fn off(harness: &UiHarness, who: Entity, point: Vec2) -> f32 {
    let body = harness.world().get::<Position>(who).expect("a body");
    body.0.distance(point)
}

/// The advert `who` holds a place at.
pub(super) fn doing(harness: &UiHarness, who: Entity) -> Option<String> {
    reservation_of(harness.world(), who).map(|held| held.advert().to_owned())
}

/// Where the law last knew `who` to be.
fn sought(harness: &UiHarness, who: Entity) -> Option<Sought> {
    harness.world().get::<Sought>(who).copied()
}

/// The place where the law looks for someone, where a marker stands at one.
fn marker(harness: &UiHarness) -> Option<Vec2> {
    let mut markers = harness.world().query::<(&Transform, &Seeks)>();
    let marker = markers.next().map(|(placed, _)| placed.position);
    assert!(markers.next().is_none(), "one offender, one place");
    marker
}

/// Steps until a Warden has stood where the law looks for `who`, at most
/// `frames`: how near one came to `place`, and how near to `not`.
fn searched(
    harness: &mut UiHarness,
    frames: u32,
    who: Entity,
    [place, not]: [Vec2; 2],
) -> [f32; 2] {
    let wardens = wardens(harness);
    let mut nearest = [f32::MAX; 2];
    step_until(harness, frames, "the place searched", |harness| {
        for &warden in &wardens {
            for (nearest, point) in nearest.iter_mut().zip([place, not]) {
                *nearest = nearest.min(off(harness, warden, point));
            }
        }
        sought(harness, who).is_some_and(|sought| sought.searched)
    });
    nearest
}

/// A fresh run by day, `edict` in force and the district dark enough that no
/// day lifts it.
pub(super) fn under(edict: &str) -> UiHarness {
    let mut harness = run(Some(edict));
    let district = district(&harness);
    set_value(&mut harness, district, "discord", 0.17);
    harness
}

/// A rite of `who`'s, which `witness` sees: its number.
fn rite(harness: &mut UiHarness, who: Entity, witness: Entity) -> u64 {
    act_seen(harness, law::POWERS, who, witness)
}

/// The act `act` by `who`, which `witness` sees: its number.
pub(super) fn act_seen(harness: &mut UiHarness, act: &str, who: Entity, witness: Entity) -> u64 {
    let queue = harness.world().resource::<EventQueue<Witnessed>>();
    let mut read = EventCursor::<Witnessed>::new();
    read.read(queue).for_each(drop);
    assert!(make_act(harness.world_mut(), act, who, None));
    let mut heard = Vec::new();
    gather(harness, &mut read, &mut heard, 2);
    let saw = heard.iter().find(|seen| seen.witness == witness);
    saw.expect("they see it").number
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

    // A townsperson who sees it 90 px from the Warden, who does not, and then
    // tells him: one offence, told.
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
    assert_eq!(saw.len(), 1, "nobody told yet: {saw:?}");
    assert_eq!(offence(&harness, sexton), 0);
    assert!(tell(harness.world_mut(), teller, warden, saw[0].number));
    saw.extend(witnessed(&harness, &mut seen));
    harness.step(2);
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
    let by = annals::subject(harness.world(), teller).name;
    let word = format!("told to the Warden by {by}");
    assert_eq!(event.causes[1].word, word);
    let fell = before[0] - after[0];
    assert!((fell - 0.3).abs() < 0.02, "his mood fell {fell}");
    assert_eq!(offence(&harness, sexton), 0);
    harness.step(600);
    assert_eq!(confrontations(&harness).len(), 1);
}

#[test]
fn with_no_sight_and_no_word_he_walks_his_beat() {
    // By night, off every lamp and in reach of the beat: the law is told of a
    // rite of his, and neither where it was done nor where he is.
    let mut harness = run(None);
    skip_to(&mut harness, 1, 22.5);
    enact(&mut harness, "pit");
    let (sexton, wardens) = (player_entity(&harness), wardens(&harness));
    let dark = Vec2::new(870.0, 620.0);
    teleport(harness.world_mut(), sexton, dark);
    harness.step(2);
    let light = light_level(harness.world(), dark);
    assert!(light < 0.16, "unlit: {light}");
    let teller = townspeople(harness.world())[0].1;
    let world = harness.world_mut();
    let told = tell_lie(world, teller, wardens[0], law::POWERS, sexton, None);
    assert!(told.is_some());

    let (mut lamps, mut nearest) = (HashSet::new(), f32::MAX);
    for _ in 0..3000 {
        harness.step(1);
        for &warden in &wardens {
            nearest = nearest.min(off(&harness, warden, dark));
            if let Some(held) = reservation_of(harness.world(), warden) {
                assert_eq!(held.advert(), law::BEAT, "{nearest} px off");
                lamps.insert(held.object());
            }
        }
        assert!(!tagged(&harness, sexton, search::SEEN));
    }
    println!("{} lamps, {nearest:.0} px from him", lamps.len());
    assert!(lamps.len() >= 3, "{} lamps", lamps.len());
    assert!((60.0..240.0).contains(&nearest), "{nearest} px");
    assert_eq!(offence(&harness, sexton), 1);
    assert_eq!(sought(&harness, sexton), None);
    assert_eq!(confrontations(&harness), []);
}

#[test]
fn he_looks_where_he_last_saw_him_and_not_where_he_stands() {
    let mut harness = under("pit");
    let (sexton, law) = (player_entity(&harness), wardens(&harness));
    let lasts = [
        Vec2::new(800.0, 560.0),
        Vec2::new(704.0, 848.0),
        Vec2::new(880.0, 704.0),
        Vec2::new(816.0, 416.0),
    ];
    // Seen, and gone before he is reached: `at` by the Warden's look.
    let flees = |harness: &mut UiHarness, at: Vec2, to: Vec2, eye: Entity| {
        teleport(harness.world_mut(), sexton, at);
        teleport(harness.world_mut(), eye, at - Vec2::new(150.0, 0.0));
        if offence(harness, sexton) == 0 {
            harness.step(14);
            rite(harness, sexton, eye);
        }
        step_until(harness, 60, "he is seen", |harness| {
            tagged(harness, sexton, search::SEEN)
        });
        assert_eq!(marker(harness), None, "in sight, nobody looks for him");
        teleport(harness.world_mut(), sexton, to);
        step_until(harness, 90, "he is looked for", |harness| {
            marker(harness).is_some()
        });
        let place = marker(harness).expect("just stood");
        assert!(place.distance(at) < 8.0, "{place} for {at}");
        assert!(!tagged(harness, sexton, search::SEEN));
    };
    for (last, fled) in lasts.into_iter().zip(CORNERS) {
        assert!(last.distance(fled) > 300.0);
        flees(&mut harness, last, fled, law[0]);
        let [nearest, his] = searched(&mut harness, 1500, sexton, [last, fled]);
        println!("fled {:.0} px, {nearest:.0} px of it", last.distance(fled));
        assert!(nearest < 16.0 && his > 240.0, "{nearest}, {his}");
        for _ in 0..300 {
            harness.step(1);
            assert_eq!(marker(&harness), None, "once");
            for &warden in &law {
                let doing = doing(&harness, warden);
                assert!(doing.is_none_or(|doing| doing == law::BEAT));
            }
        }
        assert_eq!(offence(&harness, sexton), 1, "as open as it was");
    }
    assert_eq!(confrontations(&harness), []);

    // The place is saved with him, and its marker stands again.
    flees(&mut harness, lasts[0], CORNERS[0], law[0]);
    let held = sought(&harness, sexton);
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved));
    let sexton = player_entity(&harness);
    assert_eq!(sought(&harness, sexton), held);
    harness.step(2);
    assert_eq!(marker(&harness), held.map(|held| Vec2::from(held.point)));
    searched(&mut harness, 2400, sexton, [lasts[0], CORNERS[0]]);

    // In sight and not remembered: a memory of one, which the neighbour beside
    // him takes. The law was told of a place, and keeps to it as he moves.
    let mut harness = under("pit");
    let (sexton, law) = (player_entity(&harness), wardens(&harness));
    let all = still(&mut harness);
    for &body in all.iter().chain(&law) {
        stays(&mut harness, body);
        teleport(harness.world_mut(), body, CORNERS[0]);
    }
    let neighbour = bystander_at(&mut harness, lasts[0]);
    let eye = harness.world().get::<Perception>(law[0]).cloned();
    let eye = eye.expect("his sight").with_memory(4.0, 1);
    harness.world_mut().insert(law[0], eye);
    let place = Vec2::new(1000.0, 1000.0);
    let world = harness.world_mut();
    tell_lie(world, neighbour, law[1], law::POWERS, sexton, Some(place)).expect("told");
    for to in lasts {
        teleport(harness.world_mut(), law[0], to - Vec2::new(150.0, 0.0));
        teleport(harness.world_mut(), sexton, to);
        teleport(harness.world_mut(), neighbour, to + Vec2::new(0.0, 40.0));
        harness.step(30);
        let eye = harness.world().get::<Perception>(law[0]);
        let eye = eye.expect("his sight");
        assert!(eye.sees(sexton) && eye.sees(neighbour));
        let kept: Vec<_> = eye.memory().iter().map(|kept| kept.target()).collect();
        assert_eq!(kept, [Some(neighbour)]);
        assert!(tagged(&harness, sexton, search::SEEN));
        let sought = sought(&harness, sexton).expect("the place told");
        assert_eq!(Vec2::from(sought.point), place);
    }
}

#[test]
fn a_word_sends_him_to_the_place_of_the_act() {
    let mut harness = under("pit");
    let (sexton, law) = (player_entity(&harness), wardens(&harness));
    let teller = townspeople(harness.world())[0].1;
    stays(&mut harness, teller);

    // Three rites in three places, a neighbour the only one to see any.
    let places = [[1040.0, 880.0], [880.0, 1000.0], [1000.0, 1120.0]].map(Vec2::from);
    let rites = places.map(|place| {
        teleport(harness.world_mut(), sexton, place);
        teleport(harness.world_mut(), teller, place + Vec2::new(100.0, 0.0));
        harness.step(30);
        rite(&mut harness, sexton, teller)
    });
    let fled = CORNERS[1];
    teleport(harness.world_mut(), sexton, fled);
    harness.step(2);
    assert_eq!((offence(&harness, sexton), marker(&harness)), (0, None));

    // Told of the first, of the last and of the one between: he looks where
    // the latest he knows of was done.
    for (judged, told, looks) in [(1, 0, 0), (2, 2, 2), (3, 1, 2)] {
        assert!(tell(harness.world_mut(), teller, law[0], rites[told]));
        harness.step(3);
        assert_eq!(offence(&harness, sexton), judged);
        let place = marker(&harness).expect("a place to look");
        assert!(place.distance(places[looks]) < 8.0, "{place}");
    }
    assert!(kept(&harness, sexton).iter().all(|offence| offence.told));
    let [nearest, his] = searched(&mut harness, 2400, sexton, [places[2], fled]);
    assert!(nearest < 16.0 && his > 240.0, "{nearest}, {his}");
    harness.step(60);
    assert_eq!((offence(&harness, sexton), marker(&harness)), (3, None));
    assert_eq!(confrontations(&harness), []);

    // A second blow within the hour is no second offence, and as good a word.
    enact(&mut harness, "damage");
    let places = [[1300.0, 500.0], [1300.0, 900.0]].map(Vec2::from);
    let blows = places.map(|place| {
        teleport(harness.world_mut(), sexton, place);
        teleport(harness.world_mut(), teller, place + Vec2::new(100.0, 0.0));
        harness.step(30);
        act_seen(&mut harness, "damage", sexton, teller)
    });
    teleport(harness.world_mut(), sexton, fled);
    for (blow, place) in blows.into_iter().zip(places) {
        assert!(tell(harness.world_mut(), teller, law[0], blow));
        harness.step(3);
        assert_eq!(offence(&harness, sexton), 4);
        let looks = marker(&harness).expect("a place to look");
        assert!(looks.distance(place) < 8.0, "{looks}");
    }
}

#[test]
fn the_one_who_sees_him_takes_him_and_the_other_comes_when_called() {
    let mut harness = under("pit");
    let (sexton, law) = (player_entity(&harness), wardens(&harness));
    let (eye, walker) = (law[0], law[1]);
    // One who only looks, and he far from the beat with him.
    stays(&mut harness, eye);
    let place = Vec2::new(1040.0, 880.0);
    teleport(harness.world_mut(), sexton, place);
    teleport(harness.world_mut(), eye, place + Vec2::new(100.0, 0.0));
    harness.step(30);
    rite(&mut harness, sexton, eye);
    assert_eq!(offence(&harness, sexton), 1);
    let mut nearest = f32::MAX;
    for _ in 0..1500 {
        harness.step(1);
        nearest = nearest.min(off(&harness, walker, place));
        assert!(tagged(&harness, sexton, search::SEEN));
        assert_eq!(marker(&harness), None);
        let doing = doing(&harness, walker);
        assert!(doing.is_none_or(|doing| doing == law::BEAT), "{nearest}");
    }
    println!("the other {nearest:.0} px off at the nearest");
    assert!(nearest > 260.0, "{nearest}");

    // Out of that look: the other comes for where he was, sees him there and
    // takes him.
    teleport(harness.world_mut(), eye, CORNERS[0]);
    step_until(&mut harness, 150, "he sets out", |harness| {
        doing(harness, walker).as_deref() == Some(search::SEEK)
    });
    assert!(off(&harness, walker, place) > 260.0);
    let taken = step_until(&mut harness, 1500, "he takes him", |harness| {
        !confrontations(harness).is_empty()
    });
    println!("taken {taken} frames on");
    assert_eq!(offence(&harness, sexton), 0);
}
