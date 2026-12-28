//! The edicts (SX33, SX34): each of the eight enacted and lifted by the
//! director as the district darkens and clears, a ninth by its file alone; an
//! act and a state somebody sees judged alike, whoever's it is, and once in an
//! edict's own hours; and what a lifted one and a new run forget.

use std::path::PathBuf;

use example_04_sexton::features::annals::{self, Annals, Event, How, Kind};
use example_04_sexton::features::law::{self, Offence, Offences};
use example_04_sexton::features::people::Townsperson;
use example_04_sexton::features::{notebook, parish};
use example_04_sexton::save;
use example_04_sexton::shell::{Difficulty, RunStart};
use tungsten::core::physics::teleport;
use tungsten::core::save::{Saved, Value};
use tungsten::core::script::ScriptHooks;
use tungsten::core::{Entity, EventCursor, EventQueue, StagedLoad, Vec2};
use tungsten::kit::sim::Storyteller;
use tungsten::kit::{
    Counters, Mind, Navigator, Perception, Tags, TopDownMover, Witnessed, make_act, reservation_of,
    tell,
};
use tungsten::testing::UiHarness;

use super::notebook::{gather, still};
use super::{
    at, district, harness, holder_of, pass_to, player_entity, probe, put, saved_as, set_value,
    sim_clock, skip_hours, skip_to, start, start_with, step_until, tagged, time_at, value,
};

/// Each edict with the discord it comes at and the one it goes at.
const EIGHT: [(&str, f64, f64); 8] = [
    ("theft", 0.11, 0.08),
    ("damage", 0.13, 0.10),
    ("curfew", 0.16, 0.12),
    ("pit", 0.20, 0.14),
    ("marks", 0.21, 0.16),
    ("dead", 0.23, 0.17),
    ("gate", 0.25, 0.19),
    ("machine", 0.26, 0.20),
];

/// Three far corners of the town, each out of sight of the others and of the
/// dormitory.
const CORNERS: [Vec2; 3] = [
    Vec2::new(112.0, 1424.0),
    Vec2::new(1280.0, 128.0),
    Vec2::new(1424.0, 1424.0),
];

/// Within the 48 px a body is made out from in the dark, on two sides of it.
const EAST: Vec2 = Vec2::new(40.0, 0.0);
const NORTH: Vec2 = Vec2::new(0.0, -40.0);

/// Puts `edict` in force now, as the director does.
pub(super) fn enact(harness: &mut UiHarness, edict: &str) {
    let now = sim_clock(harness).now();
    let came = law::enact(harness.world_mut(), edict, now);
    assert!(came, "`{edict}` comes in force");
}

/// The town's Warden.
fn warden(harness: &UiHarness) -> Entity {
    let mut tagged = harness.world().query::<(Entity, &Tags)>();
    let warden = tagged.find(|(_, tags)| tags.has(law::LAW));
    warden.expect("the town's Warden").0
}

/// Takes `who`'s mind and legs off, so they stand where they are put.
fn stays(harness: &mut UiHarness, who: Entity) {
    let world = harness.world_mut();
    world.remove_component::<Mind>(who);
    world.remove_component::<Navigator>(who);
    world.remove_component::<TopDownMover>(who);
}

/// `who`'s offences unanswered and the heresy that stands, by their counters.
fn stands(harness: &UiHarness, who: Entity) -> (i64, i64) {
    let counters = harness.world().get::<Counters>(who);
    counters.map_or((0, 0), |counters| {
        (counters.get("offence"), counters.get(law::HERESY))
    })
}

/// The offences `who` keeps.
fn kept(harness: &UiHarness, who: Entity) -> Vec<Offence> {
    let offences = harness.world().get::<Offences>(who);
    offences.map_or_else(Vec::new, |offences| offences.kept.clone())
}

/// The annals' events of `kind`.
fn events(harness: &UiHarness, kind: Kind) -> Vec<Event> {
    let annals = harness.world().resource::<Annals>();
    annals.of(kind).cloned().collect()
}

/// Whether `looker`'s last look saw `body`.
fn sees(harness: &UiHarness, looker: Entity, body: Entity) -> bool {
    let sight = harness.world().get::<Perception>(looker);
    sight.is_some_and(|sight| sight.sees(body))
}

/// The district's discord set to `to`, and the engine's tallow to full, so
/// no dawn adds to it.
fn hold(harness: &mut UiHarness, to: f64) {
    let district = district(harness);
    set_value(harness, district, "discord", to);
    let engine = parish::engine(harness.world()).expect("the town's engine");
    set_value(harness, engine, "tallow", 10.0);
}

#[test]
fn the_director_enacts_and_lifts_each_of_the_eight() {
    let mut harness = harness();
    start(&mut harness);
    skip_to(&mut harness, 1, 18.5);
    let night = |harness: &mut UiHarness, from: u32| {
        for hour in [20.5, 22.5, 24.5, 26.5, 28.5, 30.5] {
            hold(harness, 0.27);
            let until = time_at(harness, from, hour);
            pass_to(harness, until);
        }
    };
    // Darker than any of them asks, but by night: none comes.
    night(&mut harness, 1);
    let mut wanted: Vec<(u64, String)> = Vec::new();
    let mut levels = Vec::new();
    let fired = |harness: &UiHarness| -> Vec<(u64, String)> {
        let teller = harness.world().resource::<Storyteller>();
        let fired = teller.log();
        fired
            .map(|firing| (firing.at(), firing.event().to_owned()))
            .collect()
    };
    assert_eq!(fired(&harness), wanted, "by night");

    // By day each comes at the check that finds the district as dark as it
    // asks, and stands from then.
    let day = |harness: &mut UiHarness, day: u32, hour: usize, to: f64| {
        hold(harness, to);
        let until = time_at(harness, day, 7.5 + hour as f64);
        pass_to(harness, until);
        time_at(harness, day, 7.0 + hour as f64)
    };
    for (hour, (edict, comes, _)) in EIGHT.into_iter().enumerate() {
        assert!(!law::in_force(harness.world(), edict));
        let check = day(&mut harness, 2, hour, comes + 0.005);
        wanted.push((check, format!("enact_{edict}")));
        levels.push((format!("edict.{edict}"), comes));
        assert_eq!(fired(&harness), wanted);
        assert!(law::in_force(harness.world(), edict), "{edict}");
        assert_eq!(law::since(harness.world(), edict), Some(check));
    }

    // The next day each goes as the district clears, the last to come first.
    let evening = time_at(&harness, 2, 18.5);
    pass_to(&mut harness, evening);
    night(&mut harness, 2);
    let mut back = EIGHT;
    back.sort_by(|a, b| b.2.total_cmp(&a.2));
    for (hour, (edict, _, goes)) in back.into_iter().enumerate() {
        assert!(law::in_force(harness.world(), edict), "{edict}");
        let check = day(&mut harness, 3, hour, goes - 0.003);
        wanted.push((check, format!("repeal_{edict}")));
        levels.push((format!("repeal.{edict}"), goes));
        assert_eq!(fired(&harness), wanted);
        assert!(!law::in_force(harness.world(), edict), "{edict}");
    }

    // Each once in the annals, at its firing, by the discord it came of.
    let edicts = events(&harness, Kind::Edict);
    assert_eq!(edicts.len(), 16);
    for ((event, (at, _)), (detail, level)) in edicts.iter().zip(&wanted).zip(&levels) {
        assert_eq!((&event.at, &event.detail), (at, detail));
        assert_eq!(
            (event.subject.name.as_str(), event.public),
            ("the law", true)
        );
        assert_eq!(event.causes.len(), 1);
        assert_eq!(event.causes[0].word, "the district's discord");
        let by = event.causes[0].amount.expect("the district's level");
        assert!((by - level).abs() < 0.007, "{detail} at {by}");
    }
}

#[test]
fn a_ninth_edict_is_a_file() {
    let mut harness = harness();
    let files = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut staged = StagedLoad::new();
    for (kind, file) in [("acts", "act.json"), (law::KIND, "edict.json")] {
        let world = harness.world();
        let added = staged.add_data(world, kind, "despair", files.join(file));
        added.expect("the file loads");
    }
    staged.commit(harness.world_mut()).expect("it commits");
    start(&mut harness);
    harness.step(2);

    // One whose mood is gone, in the Warden's sight: nothing, until it is
    // forbidden.
    let warden = warden(&harness);
    let (_, cook) = holder_of(&harness, "cook");
    put(&mut harness, cook, "square");
    let beside = at_of(&harness, cook) + Vec2::new(100.0, 0.0);
    teleport(harness.world_mut(), warden, beside);
    set_value(&mut harness, cook, "mood", 0.1);
    harness.step(60);
    assert_eq!(kept(&harness, cook), []);
    let args = Value::from_iter([("edict", "despair")]);
    let named = |harness: &mut UiHarness, action: &str| {
        ScriptHooks::call_action(harness.world_mut(), action, &args)
    };
    assert_eq!(named(&mut harness, "enact"), Ok(()));
    assert!(named(&mut harness, "enact").is_err(), "it is in force");
    let came = law::since(harness.world(), "despair").expect("its coming");
    let read = probe(&harness, "law", Value::Null);
    assert_eq!(read["in_force"]["despair"], came);
    assert!(read["in_force"]["pit"].is_null());

    // Judged by what the file says, confronted, and told of in its words.
    step_until(&mut harness, 60, "the offence", |harness| {
        stands(harness, cook) == (1, 2)
    });
    let offences = kept(&harness, cook);
    let judged = (offences[0].edict.as_str(), offences[0].act.as_str());
    assert_eq!((offences.len(), judged), (1, ("despair", "despair")));
    let mut rest = 0.0;
    for _ in 0..1200 {
        rest = value(&harness, cook, "rest");
        harness.step(1);
        if !events(&harness, Kind::Confrontation).is_empty() {
            break;
        }
    }
    let fell = rest - value(&harness, cook, "rest");
    assert!((fell - 0.2).abs() < 0.01, "their rest fell {fell}");
    assert_eq!(named(&mut harness, "repeal"), Ok(()));
    assert!(named(&mut harness, "repeal").is_err(), "it is lifted");
    let now = sim_clock(&harness).now();
    let told = harness.world().resource::<Annals>().events.clone();
    for event in told.iter().filter(|event| event.reach.is_none()) {
        annals::reach(harness.world_mut(), event.id, now, How::Told, None);
    }
    let rows = notebook::rows(harness.world());
    let row = |what: &str| rows.iter().find(|row| row.line.contains(what));
    let name = harness.world().get::<Townsperson>(cook);
    let name = name.expect("rolled").name();
    let forbade = row("· The law forbade despair ·").expect("its coming");
    assert_eq!(forbade.because, "because: the district's discord");
    let sought = format!("· {name} was confronted for despair ·");
    let sought = row(&sought).expect("the confrontation");
    assert_eq!(sought.because, "because: despair · seen by the Warden");
    assert!(row("· The law no longer forbids despair ·").is_some());
}

/// Where `body` stands.
fn at_of(harness: &UiHarness, body: Entity) -> Vec2 {
    let placed = harness.world().get::<tungsten::core::Transform>(body);
    placed.expect("placed").position
}

#[test]
fn one_act_is_judged_the_same_for_him_and_a_neighbour() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    let all = still(&mut harness);
    let (sexton, warden, neighbour) = (player_entity(&harness), warden(&harness), all[0]);
    let stand = at(&harness);
    teleport(harness.world_mut(), warden, stand + Vec2::new(100.0, 0.0));
    teleport(harness.world_mut(), neighbour, stand + Vec2::new(0.0, 80.0));
    enact(&mut harness, "marks");
    let both = [sexton, neighbour];
    for body in both {
        set_value(&mut harness, body, "mood", 0.8);
        set_value(&mut harness, body, "corruption", 0.55);
    }
    step_until(&mut harness, 60, "both judged", |harness| {
        both.iter().all(|&body| stands(harness, body) == (1, 1))
    });
    let judged = both.map(|body| kept(&harness, body));
    assert_eq!(judged[0], judged[1]);
    assert_eq!(judged[0].len(), 1, "{judged:?}");
    let offence = &judged[0][0];
    let of = (offence.edict.as_str(), offence.act.as_str(), offence.told);
    assert_eq!(of, ("marks", "marks", false));

    // Each is confronted, and it costs each the same.
    let mut fell = Vec::new();
    let mut before = both.map(|body| value(&harness, body, "mood"));
    for _ in 0..3000 {
        harness.step(1);
        let after = both.map(|body| value(&harness, body, "mood"));
        let confronted = events(&harness, Kind::Confrontation);
        if let Some(event) = confronted.get(fell.len()) {
            let subject = both.map(|body| annals::subject(harness.world(), body));
            let whose = subject.iter().position(|it| *it == event.subject);
            let whose = whose.expect("one of the two");
            assert_eq!(event.detail, "confronted.marks");
            assert_eq!(event.causes[1].word, "seen by the Warden");
            assert_eq!(stands(&harness, both[whose]), (0, 1), "the heresy stays");
            fell.push((whose, before[whose] - after[whose]));
        }
        before = after;
        if fell.len() == 2 {
            break;
        }
    }
    fell.sort_by_key(|&(whose, _)| whose);
    assert!(matches!(fell[..], [(0, _), (1, _)]), "{fell:?}");
    for (whose, by) in fell {
        assert!((by - 0.1).abs() < 0.01, "{whose}: {by}");
    }
}

#[test]
fn a_state_seen_is_an_act_once_in_its_hours() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    let warden = self::warden(&harness);

    // Abed past eleven, the Warden at the cot's side: he sees them, and they
    // are not abroad.
    skip_to(&mut harness, 1, 23.0);
    enact(&mut harness, "curfew");
    let mut asleep = None;
    step_until(&mut harness, 3000, "someone abed", |harness| {
        let people = example_04_sexton::features::people::people(harness.world());
        let mut people = people.into_iter().map(|(_, person)| person);
        asleep = people.find(|&person| {
            let held = reservation_of(harness.world(), person);
            held.is_some_and(|held| held.advert() == "sleep")
                && tagged(harness, person, "state.asleep")
        });
        asleep.is_some()
    });
    let asleep = asleep.expect("someone abed");
    stays(&mut harness, warden);
    let beside = at_of(&harness, asleep) + EAST;
    teleport(harness.world_mut(), warden, beside);
    harness.step(120);
    assert!(sees(&harness, warden, asleep));
    assert_eq!(harness.world().get::<Offences>(asleep), None);

    // Three abroad at half past eleven, each in a corner of their own, and
    // nobody by: no act is made of it.
    let mut harness = self::harness();
    start(&mut harness);
    harness.step(2);
    let warden = self::warden(&harness);
    let all = still(&mut harness);
    let (bodies, neighbour) = ([all[0], all[1], all[2]], all[3]);
    for body in bodies.into_iter().chain([neighbour, warden]) {
        stays(&mut harness, body);
    }
    let away = CORNERS[0] + Vec2::new(500.0, 0.0);
    for (body, corner) in bodies.into_iter().zip(CORNERS) {
        teleport(harness.world_mut(), body, corner);
    }
    for body in [warden, neighbour] {
        teleport(harness.world_mut(), body, away);
    }
    skip_to(&mut harness, 1, 23.5);
    for body in bodies.into_iter().chain([neighbour]) {
        set_value(&mut harness, body, "food", 1.0);
    }
    enact(&mut harness, "curfew");
    let mut read = EventCursor::<Witnessed>::new();
    let mut heard = Vec::new();
    gather(&mut harness, &mut read, &mut heard, 60);
    heard.clear();
    gather(&mut harness, &mut read, &mut heard, 120);
    for body in bodies {
        assert!(!heard.iter().any(|seen| seen.actor == body), "unseen");
        assert_eq!(harness.world().get::<Offences>(body), None);
    }
    // The acts of `body` that `witness` came to know of since `heard` was
    // last emptied: each one's number and whether it was told.
    let of = |heard: &[Witnessed], witness: Entity, body: Entity| -> Vec<(u64, bool)> {
        let of = heard
            .iter()
            .filter(|seen| seen.witness == witness && seen.actor == body && seen.act == "abroad");
        of.map(|seen| (seen.number, seen.told)).collect()
    };
    let mut visit = |harness: &mut UiHarness, who: Entity, at: Vec2, heard: &mut Vec<Witnessed>| {
        heard.clear();
        teleport(harness.world_mut(), who, at);
        gather(harness, &mut read, heard, 60);
    };

    // The first: a neighbour sees them, which nobody judges, and then the
    // Warden, which is an offence, for all the neighbour's look made of it.
    // Told of the neighbour's sight after it, he has that one already.
    let [first, second, third] = bodies;
    visit(&mut harness, neighbour, CORNERS[0] + EAST, &mut heard);
    let saw = of(&heard, neighbour, first);
    assert_eq!(saw.len(), 1, "{heard:?}");
    assert_eq!(stands(&harness, first), (0, 0));
    visit(&mut harness, warden, CORNERS[0] + NORTH, &mut heard);
    assert_eq!(of(&heard, warden, first).len(), 1, "{heard:?}");
    assert_eq!(stands(&harness, first), (1, 1));
    assert!(tell(harness.world_mut(), neighbour, warden, saw[0].0));
    harness.step(60);
    assert_eq!(stands(&harness, first), (1, 1), "one, told or seen");
    assert_eq!(kept(&harness, first).len(), 1);

    // The second: the Warden first, and a neighbour walks in on them.
    visit(&mut harness, warden, CORNERS[1] + NORTH, &mut heard);
    assert_eq!(of(&heard, warden, second).len(), 1, "{heard:?}");
    assert_eq!(stands(&harness, second), (1, 1));
    visit(&mut harness, neighbour, CORNERS[1] + EAST, &mut heard);
    assert!(sees(&harness, neighbour, second));
    assert!(!heard.iter().any(|seen| seen.actor == second), "{heard:?}");
    assert_eq!(stands(&harness, second), (1, 1));

    // The third: the Warden is told, and comes to see it for himself.
    teleport(harness.world_mut(), warden, away);
    visit(&mut harness, neighbour, CORNERS[2] + EAST, &mut heard);
    let saw = of(&heard, neighbour, third);
    assert_eq!(saw.len(), 1, "{heard:?}");
    assert!(tell(harness.world_mut(), neighbour, warden, saw[0].0));
    harness.step(2);
    assert_eq!(stands(&harness, third), (1, 1));
    assert!(kept(&harness, third)[0].told);
    visit(&mut harness, warden, CORNERS[2] + NORTH, &mut heard);
    assert!(sees(&harness, warden, third));
    assert_eq!(stands(&harness, third), (1, 1));

    // Four hours on, there still: a second.
    skip_hours(&mut harness, 4.0);
    harness.step(60);
    assert_eq!(stands(&harness, third), (2, 2));
}

#[test]
fn a_run_begins_under_no_edict_and_a_lifted_one_forgets() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    let all = still(&mut harness);
    let (warden, sexton, neighbour) = (warden(&harness), player_entity(&harness), all[0]);
    stays(&mut harness, warden);
    let stand = at(&harness);
    let away = CORNERS[0];
    teleport(harness.world_mut(), warden, away);
    teleport(harness.world_mut(), neighbour, stand + Vec2::new(0.0, 80.0));
    harness.step(30);

    // A rite the neighbour sees, an hour before the law forbids it: told
    // after, it is no offence; the next is.
    let rite = |harness: &mut UiHarness| {
        let queue = harness.world().resource::<EventQueue<Witnessed>>();
        let mut read = EventCursor::<Witnessed>::new();
        read.read(queue).for_each(drop);
        assert!(make_act(harness.world_mut(), "heresy", sexton, None));
        let mut heard = Vec::new();
        gather(harness, &mut read, &mut heard, 2);
        let saw = heard.iter().find(|seen| seen.witness == neighbour);
        saw.expect("the neighbour sees it").number
    };
    let before = rite(&mut harness);
    skip_hours(&mut harness, 1.0);
    harness.step(1);
    enact(&mut harness, "pit");
    enact(&mut harness, "marks");
    let after = rite(&mut harness);
    assert!(tell(harness.world_mut(), neighbour, warden, before));
    harness.step(2);
    assert_eq!(kept(&harness, sexton), [], "from before the edict");
    assert!(tell(harness.world_mut(), neighbour, warden, after));
    harness.step(2);
    assert_eq!(stands(&harness, sexton), (1, 2));

    // Marked before the Warden: one of a state's, with when it was made.
    set_value(&mut harness, neighbour, "corruption", 0.55);
    let beside = at_of(&harness, neighbour) + EAST;
    teleport(harness.world_mut(), warden, beside);
    step_until(&mut harness, 60, "the marks judged", |harness| {
        stands(harness, neighbour) == (1, 1)
    });
    let made = |harness: &UiHarness, who: Entity| {
        let offences = harness.world().get::<Offences>(who);
        offences.expect("offences").made.clone()
    };
    assert_eq!(made(&harness, neighbour).len(), 1);

    // A save holds what is in force since when, what each has been judged
    // for and what stands against them.
    let id = harness.world().get::<Saved>(neighbour);
    let id = id.expect("saved").id().0;
    let read = |harness: &UiHarness| {
        let him = player_entity(harness);
        let them = saved_as(harness, id, "team.town").expect("the neighbour");
        let of = |who: Entity| (stands(harness, who), kept(harness, who));
        let law = probe(harness, "law", Value::Null);
        (of(him), of(them), made(harness, them), law)
    };
    let held = read(&harness);
    assert_eq!(
        (&held.3["offences"], &held.3["heresy"]),
        (&1.into(), &2.into())
    );
    let saved = save::capture(harness.world()).expect("the run saves");
    let fresh = RunStart {
        difficulty: Difficulty::Normal,
        save: None,
    };
    start_with(&mut harness, fresh);
    for (edict, ..) in EIGHT {
        assert!(!law::in_force(harness.world(), edict), "a new run: {edict}");
    }
    start_with(&mut harness, RunStart::from(saved));
    assert_eq!(read(&harness), held);

    // Lifted: his offence is answered with no penance, the other's stands,
    // and the heresy stays.
    let sexton = player_entity(&harness);
    let neighbour = saved_as(&harness, id, "team.town").expect("the neighbour");
    let mood = value(&harness, sexton, "mood");
    let now = sim_clock(&harness).now();
    assert!(law::repeal(harness.world_mut(), "pit", now));
    assert_eq!(stands(&harness, sexton), (0, 2));
    assert_eq!(kept(&harness, sexton)[0].answered, Some(now));
    assert_eq!(value(&harness, sexton, "mood"), mood);
    assert_eq!(stands(&harness, neighbour), (1, 1));
    assert_eq!(events(&harness, Kind::Confrontation), []);
}
