//! Step 7 of the spiral: the notebook. An event of the annals reaches the
//! Sexton by what he feels, sees or is told, once, and only then has an
//! entry; a row is dated, sourced and has its causes. And its page: the
//! entries by day or by person, what stands on the glass over its causes, and
//! the way along them and back.

use example_04_sexton::features::annals::{self, Annals, Cause, Draft, Event, How, Kind, Reach};
use example_04_sexton::features::law;
use example_04_sexton::features::notebook::page::{Page, SORT, Sort, groups};
use example_04_sexton::features::notebook::{self, Entry, NOTEBOOK, Notebook};
use example_04_sexton::features::parish;
use example_04_sexton::features::people::{Townsperson, people};
use example_04_sexton::features::sexton::INTERACT;
use example_04_sexton::features::sexton::sleep::{LastSleep, SLEEP};
use example_04_sexton::features::stages;
use example_04_sexton::game::GAMEPLAY;
use example_04_sexton::save::{self, SaveGame};
use example_04_sexton::shell::RunStart;
use tungsten::core::physics::teleport;
use tungsten::core::save::{Saved, Value};
use tungsten::core::ui::{UiKey, Visibility, WidgetId};
use tungsten::core::{
    ActionMap, Entity, EventCursor, EventQueue, GamepadButton, SaveSlots, Transform, Vec2,
};
use tungsten::kit::sim::explain_rate;
use tungsten::kit::{
    Flags, Mind, Perception, SmartObject, Tags, Witnessed, meeting_of, release_place, use_advert,
};
use tungsten::testing::UiHarness;

use super::menus::pad;
use super::{
    at, by_pad, controls, harness, holder_of, home, in_view, keep, player_entity, quiet_site,
    reads, set_value, sim_clock, skip_to, start, start_with, step_until, tagged, tap, time_at,
    to_site, top, user_folder, value,
};

/// A far corner of the town, out of his sight from the chapel, the
/// dormitory and each other: the south-west's and the north-east's.
const SOUTH_WEST: Vec2 = Vec2::new(112.0, 1424.0);
const NORTH_EAST: Vec2 = Vec2::new(1280.0, 128.0);

/// The notebook's entries.
fn entries(harness: &UiHarness) -> Vec<Entry> {
    harness.world().resource::<Notebook>().entries.clone()
}

/// The annals' events.
fn events(harness: &UiHarness) -> Vec<Event> {
    harness.world().resource::<Annals>().events.clone()
}

/// The event of `kind` about the one saved as `id` whose detail is
/// `detail`.
fn event_of(harness: &UiHarness, kind: Kind, id: u64, detail: &str) -> Event {
    let events = events(harness);
    let found = events
        .iter()
        .find(|event| event.kind == kind && event.subject.id == Some(id) && event.detail == detail);
    found
        .unwrap_or_else(|| panic!("no {detail} of {id:#x} in {events:?}"))
        .clone()
}

/// `entity`'s save ID.
fn saved_id(harness: &UiHarness, entity: Entity) -> u64 {
    let saved = harness.world().get::<Saved>(entity);
    saved.expect("saved").id().0
}

/// Where `entity` stands.
fn stood(harness: &UiHarness, entity: Entity) -> Vec2 {
    let placed = harness.world().get::<Transform>(entity);
    placed.expect("placed").position
}

/// Takes every townsperson's mind off, so each stands where they are put
/// and none greets him of their own accord: the townspeople, in save
/// order.
pub(super) fn still(harness: &mut UiHarness) -> Vec<Entity> {
    let all: Vec<Entity> = people(harness.world())
        .into_iter()
        .map(|(_, person)| person)
        .collect();
    for &person in &all {
        harness.world_mut().remove_component::<Mind>(person);
    }
    all
}

/// Steps `frames`, keeping each witnessing sent.
pub(super) fn gather(
    harness: &mut UiHarness,
    seen: &mut EventCursor<Witnessed>,
    into: &mut Vec<Witnessed>,
    frames: u32,
) {
    let queue = harness.world().resource::<EventQueue<Witnessed>>();
    into.extend(seen.read(queue).cloned());
    for _ in 0..frames {
        harness.step(1);
        let queue = harness.world().resource::<EventQueue<Witnessed>>();
        into.extend(seen.read(queue).cloned());
    }
}

/// Sends `seen` again as told to the Sexton: the kit's own event, its
/// witness him and no teller named.
fn tell_him(harness: &mut UiHarness, seen: &Witnessed) {
    let mut told = seen.clone();
    told.witness = player_entity(harness);
    told.told = true;
    let queue = harness.world_mut().resource_mut::<EventQueue<Witnessed>>();
    queue.send(told);
}

/// Puts `partner` beside him and begins a meeting of his `greet`, as a
/// townsperson's own choice of it does.
fn meet(harness: &mut UiHarness, partner: Entity) {
    let sexton = player_entity(harness);
    let beside = at(harness) + Vec2::new(40.0, 0.0);
    teleport(harness.world_mut(), partner, beside);
    harness.step(1);
    use_advert(harness.world_mut(), sexton, "greet", partner).expect("the meeting begins");
    let meeting = meeting_of(harness.world(), sexton).expect("a meeting");
    assert!(meeting.started());
    assert_eq!((meeting.host(), meeting.user()), (sexton, partner));
    harness.step(2);
}

/// Ends the meeting `partner` holds with him.
fn part(harness: &mut UiHarness, partner: Entity) {
    assert!(release_place(harness.world_mut(), partner));
    harness.step(3);
    assert!(meeting_of(harness.world(), player_entity(harness)).is_none());
}

/// A cot, every townsperson being up.
fn cot(harness: &UiHarness) -> Entity {
    let mut cots = harness.world().query::<(Entity, &SmartObject)>();
    let cot = cots.find(|(_, smart)| smart.advert(SLEEP).is_some());
    cot.expect("a cot").0
}

/// Whether his last look saw `entity`.
fn sees(harness: &UiHarness, entity: Entity) -> bool {
    let sight = harness.world().get::<Perception>(player_entity(harness));
    sight.expect("his sight").sees(entity)
}

/// What [`five`] made: the five events in the order they reached him, the
/// one who told him of the second, the townsperson that one is about, and
/// the night he slept, from his press to his waking.
struct Five {
    events: [u32; 5],
    teller: Entity,
    marked: Entity,
    night: (u64, u64),
}

/// A run in which five events have reached him, one each way:
///
/// 1. the engine silenced in his sight: seen;
/// 2. a townsperson at the marks in a far corner, then a meeting with
///    another: told, by the partner;
/// 3. the Warden's confrontation of that townsperson, in the corner, its
///    witnessing sent again as told to him: told, no one named;
/// 4. another townsperson's marks, crossed about 02:00 of a night he
///    sleeps, the witnessing of the act made at waking sent to him the
///    same way: told, no one named, the event at its own time;
/// 5. his own whispers: felt, at the event.
///
/// No townsperson has a mind, so no one meets him unasked.
fn five(harness: &mut UiHarness) -> Five {
    start(harness);
    harness.step(2);
    let all = still(harness);
    let (marked, teller, sleeper, onlooker) = (all[0], all[1], all[2], all[3]);
    let sexton = player_entity(harness);
    let engine = parish::engine(harness.world()).expect("the town's engine");

    // 1. The engine falls silent in his sight, and is fed again.
    let beside = stood(harness, engine) + Vec2::new(0.0, 48.0);
    teleport(harness.world_mut(), sexton, beside);
    set_value(harness, engine, "tallow", 0.0);
    step_until(harness, 90, "the sight of the silent engine", |harness| {
        !entries(harness).is_empty()
    });
    assert!(sees(harness, engine));
    let silence = events(harness)[0].clone();
    assert_eq!((silence.kind, events(harness).len()), (Kind::Engine, 1));
    let seen = entries(harness);
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert_eq!(
        (seen[0].event, seen[0].how, seen[0].by.clone()),
        (silence.id, How::Saw, None)
    );
    set_value(harness, engine, "tallow", 10.0);
    harness.step(2);
    assert!(!parish::silent(harness.world()));

    // 2. A townsperson at the marks in the far corner, the Warden by them
    //    and the edict standing: an act, an offence and a confrontation he
    //    sees nothing of.
    let warden = {
        let mut tagged = harness.world().query::<(Entity, &Tags)>();
        let warden = tagged.find(|(_, tags)| tags.has(law::LAW));
        warden.expect("the town's Warden").0
    };
    let flags = harness.world_mut().resource_mut::<Flags>();
    flags.set(&law::flag("marks"), true);
    teleport(harness.world_mut(), marked, SOUTH_WEST);
    let near = SOUTH_WEST + Vec2::new(100.0, 0.0);
    teleport(harness.world_mut(), warden, near);
    set_value(harness, marked, "mood", 0.8);
    harness.step(2);
    let (mut cursor, mut witnessed) = (EventCursor::<Witnessed>::new(), Vec::new());
    gather(harness, &mut cursor, &mut witnessed, 0);
    witnessed.clear();
    set_value(harness, marked, "corruption", 0.55);
    for _ in 0..1500 {
        gather(harness, &mut cursor, &mut witnessed, 1);
        let annals = harness.world().resource::<Annals>();
        if annals.of(Kind::Confrontation).next().is_some() {
            break;
        }
    }
    let flags = harness.world_mut().resource_mut::<Flags>();
    flags.set(&law::flag("marks"), false);
    let id = saved_id(harness, marked);
    let marks = event_of(harness, Kind::Stage, id, "corruption.1");
    let confrontation = event_of(harness, Kind::Confrontation, id, "confronted.marks");
    assert_eq!(events(harness).len(), 3, "{:?}", events(harness));
    assert_eq!(entries(harness), seen, "neither has reached him");

    //    A meeting with another townsperson: the older of the two, told.
    meet(harness, teller);
    let told = entries(harness);
    assert_eq!(told.len(), 2, "{told:?}");
    let name = harness.world().get::<Townsperson>(teller);
    let name = name.expect("rolled").name();
    assert_eq!(
        (told[1].event, told[1].how, told[1].by.clone()),
        (marks.id, How::Told, Some(name))
    );
    part(harness, teller);

    // 3. The confrontation, its witnessing sent to him as told.
    let confronted = witnessed
        .iter()
        .find(|seen| seen.act == law::CONFRONTED && !seen.told)
        .expect("the confrontation's witnessing")
        .clone();
    assert_ne!(confronted.witness, sexton);
    tell_him(harness, &confronted);
    harness.step(2);
    let heard = entries(harness);
    assert_eq!(heard.len(), 3, "{heard:?}");
    assert_eq!(
        (heard[2].event, heard[2].how, heard[2].by.clone()),
        (confrontation.id, How::Told, None)
    );

    // 4. At 21:00 another townsperson stands in the dark of the other
    //    corner, one beside them to see, their corruption set so the dark
    //    carries it to the marks about 02:00; and he sleeps.
    keep(harness);
    teleport(harness.world_mut(), sleeper, NORTH_EAST);
    let by = NORTH_EAST + Vec2::new(40.0, 0.0);
    teleport(harness.world_mut(), onlooker, by);
    skip_to(harness, 1, 21.0);
    // The night's keep: his own, the engine's and each townsperson's, who
    // without a mind eats and sleeps nothing; the marked one's corruption
    // held at the marks, short of the turn the night would carry it to.
    keep(harness);
    set_value(harness, engine, "tallow", 10.0);
    for &person in all.iter().filter(|&&person| person != sleeper) {
        set_value(harness, person, "food", 1.0);
        set_value(harness, person, "rest", 1.0);
        set_value(harness, person, "mood", 0.8);
    }
    set_value(harness, marked, "corruption", 0.5);
    harness.step(60);
    // Aimed eleven minutes past: the rate rises with the district's
    // discord through the night, which brings the crossing some nine
    // minutes forward.
    let two = time_at(harness, 2, 2.0) + 660_000;
    let ahead = |harness: &UiHarness| {
        let record = explain_rate(harness.world(), sleeper, "corruption").expect("its rate");
        let marks = record.bands.iter().find(|band| band.band == 1);
        marks.and_then(|band| band.at)
    };
    set_value(harness, sleeper, "corruption", 0.45);
    harness.step(2);
    for _ in 0..3 {
        let now = sim_clock(harness).now();
        let at = ahead(harness).expect("the dark carries them to the marks");
        let short = 0.5 - value(harness, sleeper, "corruption");
        let rate = short / (at - now) as f64;
        let wanted = 0.5 - rate * (two - now) as f64;
        set_value(harness, sleeper, "corruption", wanted);
        harness.step(2);
    }
    let aimed = ahead(harness).expect("the marks ahead");
    assert!(aimed.abs_diff(two) < 60_000, "aimed at {aimed}, not {two}");
    assert_eq!(entries(harness), heard, "their whispers are their own");
    assert_eq!(events(harness).len(), 4, "{:?}", events(harness));
    // His press on a cot, as `press_at` makes it, each frame's
    // witnessings kept: the night's sleep, and at the step after it the
    // act of the marks, seen by the one beside them.
    let pressed = sim_clock(harness).now();
    let cot = cot(harness);
    let spot = harness.world().get::<SmartObject>(cot);
    let spot = spot
        .and_then(|smart| smart.advert(SLEEP))
        .expect("its sleep");
    let bed = stood(harness, cot) + spot.spot(0);
    teleport(harness.world_mut(), sexton, bed);
    let mut waking = Vec::new();
    gather(harness, &mut cursor, &mut waking, 2);
    harness.harness_mut().press_action(INTERACT);
    gather(harness, &mut cursor, &mut waking, 1);
    harness.harness_mut().release_action(INTERACT);
    let seen =
        |seen: &&Witnessed| seen.act == stages::CROSSED && seen.actor == sleeper && !seen.told;
    for _ in 0..60 {
        gather(harness, &mut cursor, &mut waking, 1);
        if waking.iter().find(seen).is_some() {
            break;
        }
    }
    let woke = harness.world().get_resource::<LastSleep>();
    let woke = woke.expect("the night slept him").0.reached;
    assert_eq!(woke, time_at(harness, 2, 6.0), "he slept to the morning");
    let act = waking.iter().find(seen).expect("the act, seen").clone();
    assert_eq!(act.witness, onlooker);
    let id = saved_id(harness, sleeper);
    let slept = event_of(harness, Kind::Stage, id, "corruption.1");
    let hour = sim_clock(harness).calendar_in_use().read(slept.at);
    assert_eq!(
        (hour.whole_hour(), hour.minute() < 5),
        (2, true),
        "crossed at {}, aimed at {two}",
        slept.at
    );
    assert!(pressed < slept.at && slept.at < woke);
    let kept = slept.act.clone().expect("the stage keeps its act");
    assert_eq!(Some(kept.at), act.world, "the act made at waking");
    assert!(kept.at >= woke);
    assert_eq!(entries(harness), heard, "not yet");
    tell_him(harness, &act);
    harness.step(2);
    let after = entries(harness);
    assert_eq!(after.len(), 4, "{after:?}");
    assert_eq!(
        (after[3].event, after[3].how, after[3].by.clone()),
        (slept.id, How::Told, None)
    );
    assert!(after[3].at > slept.at);

    // 5. His own whispers: felt, at the event.
    set_value(harness, sexton, "corruption", 0.3);
    harness.step(2);
    let id = saved_id(harness, sexton);
    let whispers = event_of(harness, Kind::Stage, id, "corruption.0");
    let felt = entries(harness);
    assert_eq!(felt.len(), 5, "{felt:?}");
    let own = Entry {
        event: whispers.id,
        at: whispers.at,
        how: How::Felt,
        by: None,
        read: false,
    };
    assert_eq!(felt[4], own);
    Five {
        events: [
            silence.id,
            marks.id,
            confrontation.id,
            slept.id,
            whispers.id,
        ],
        teller,
        marked,
        night: (pressed, woke),
    }
}

#[test]
fn an_event_he_neither_saw_nor_was_told_of_makes_no_entry() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    still(&mut harness);
    let sexton = player_entity(&harness);
    let engine = parish::engine(harness.world()).expect("the town's engine");
    let (id, cook) = holder_of(&harness, "cook");

    // Him at the site: a townsperson hears whispers and the engine falls
    // silent. Two events, and nothing of either reaches him.
    to_site(&mut harness);
    quiet_site(&mut harness);
    set_value(&mut harness, cook, "corruption", 0.3);
    set_value(&mut harness, engine, "tallow", 0.0);
    harness.step(120);
    let whispers = event_of(&harness, Kind::Stage, id, "corruption.0");
    assert!(!whispers.public, "their whispers are their own to tell");
    let recorded = events(&harness);
    assert_eq!(recorded.len(), 2, "{recorded:?}");
    let silence = recorded.iter().find(|event| event.kind == Kind::Engine);
    let silence = silence.expect("the engine's silence").clone();
    assert!(silence.public);
    assert!(recorded.iter().all(|event| event.reach.is_none()));
    assert_eq!(entries(&harness), []);

    // Home again by day, the engine fed before he has it in sight: he
    // sees an engine that sings, and its silence is still not his.
    set_value(&mut harness, engine, "tallow", 10.0);
    harness.step(2);
    assert!(!parish::silent(harness.world()));
    home(&mut harness);
    let beside = stood(&harness, engine) + Vec2::new(0.0, 48.0);
    teleport(harness.world_mut(), sexton, beside);
    harness.step(90);
    assert!(sees(&harness, engine));
    let hour = sim_clock(&harness).calendar().hour;
    assert!((6.0..19.0).contains(&hour), "by day: {hour}");
    let recorded = events(&harness);
    assert_eq!(recorded.len(), 2, "{recorded:?}");
    assert!(recorded.iter().all(|event| event.reach.is_none()));
    assert_eq!(entries(&harness), []);
}

#[test]
fn what_he_sees_is_told_or_feels_makes_one_entry_each() {
    let mut harness = harness();
    let five = five(&mut harness);
    let sexton = player_entity(&harness);
    let written = entries(&harness);
    let reached: Vec<u32> = written.iter().map(|entry| entry.event).collect();
    assert_eq!(reached, five.events);
    let hows: Vec<How> = written.iter().map(|entry| entry.how).collect();
    let (told, saw, felt) = (How::Told, How::Saw, How::Felt);
    assert_eq!(hows, [saw, told, told, told, felt]);
    // The fourth is dated by its crossing, inside the night he slept, and
    // reached him after it.
    let fourth = events(&harness)[five.events[3] as usize - 1].clone();
    assert!(five.night.0 < fourth.at && fourth.at < five.night.1);
    assert!(written[3].at >= five.night.1);

    // A second sight: the marked one, of whom he was told, now before
    // him. No second entry.
    assert!(tagged(&harness, five.marked, "stage.marks"));
    let before = at(&harness);
    let by = stood(&harness, five.marked) + Vec2::new(0.0, -80.0);
    teleport(harness.world_mut(), sexton, by);
    harness.step(90);
    assert!(sees(&harness, five.marked));
    assert_eq!(entries(&harness), written);
    teleport(harness.world_mut(), sexton, before);
    harness.step(2);

    // A second meeting: nothing left that its other side may tell.
    meet(&mut harness, five.teller);
    assert_eq!(entries(&harness), written);
    part(&mut harness, five.teller);

    // A save and a continue lose none and add none, and each of the five
    // events' reach is its entry's; the sleeper's own whispers, which no
    // one told him of, are the one event that has not reached him.
    let truth = events(&harness);
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved));
    harness.step(30);
    assert_eq!(entries(&harness), written);
    assert_eq!(events(&harness), truth);
    for entry in &written {
        let event = &truth[entry.event as usize - 1];
        let reach = Reach {
            at: entry.at,
            how: entry.how,
        };
        assert_eq!(event.reach, Some(reach), "{event:?}");
    }
    let unreached: Vec<&Event> = truth.iter().filter(|event| event.reach.is_none()).collect();
    assert_eq!(unreached.len(), 1, "{unreached:?}");
    assert_eq!(
        (unreached[0].detail.as_str(), unreached[0].public),
        ("corruption.0", false)
    );
}

#[test]
fn a_row_is_dated_sourced_and_has_its_causes() {
    let mut harness = harness();
    let five = five(&mut harness);
    let rows = notebook::rows(harness.world());
    assert_eq!(rows.len(), 5);
    let teller = harness.world().get::<Townsperson>(five.teller);
    let teller = teller.expect("rolled").name();
    let marked = harness.world().get::<Townsperson>(five.marked);
    let marked = marked.expect("rolled").name();
    for row in &rows {
        println!("{}\n    {}", row.line, row.because);
        let dated = row.line.starts_with("Day 1, ") || row.line.starts_with("Day 2, ");
        assert!(dated, "{}", row.line);
        let hour = &row.line[7..12];
        let digits = hour.chars().filter(char::is_ascii_digit).count();
        assert!(digits == 4 && &hour[2..3] == ":", "an hour in {}", row.line);
        let causes = row.because.strip_prefix("because: ");
        assert!(causes.is_some_and(|causes| !causes.is_empty()), "{row:?}");
    }
    let seen = "· The engine fell silent · seen, day 1 06:";
    assert!(rows[0].line.contains(seen), "{}", rows[0].line);
    let told = format!("· {marked} bears the marks · told by {teller}, day 1 ");
    assert!(rows[1].line.contains(&told), "{}", rows[1].line);
    let heard = format!("· {marked} was confronted for the marks · heard said, day 1 ");
    assert!(rows[2].line.contains(&heard), "{}", rows[2].line);
    assert_eq!(rows[2].because, "because: the marks · seen by the Warden");
    assert!(rows[3].line.starts_with("Day 2, 02:0"), "{}", rows[3].line);
    let slept = "bears the marks · heard said, day 2 06:";
    assert!(rows[3].line.contains(slept), "{}", rows[3].line);
    let felt = "· The Sexton hears whispers · felt";
    assert!(rows[4].line.ends_with(felt), "{}", rows[4].line);

    // The confrontation's page: the marks he was told of as a pane, over it
    // what marked them, and beside it what he only heard.
    opened(&mut harness);
    press_key(&mut harness, "groups/1");
    press_key(&mut harness, &format!("entries/{}", five.events[2]));
    let marks = format!("{} marked", marked.split(' ').next().expect("a name"));
    let pane = harness.find(&marks).expect("a pane of the marks");
    assert_eq!(harness.tree().key_name(pane), Some("cause/0"));
    let causes = says(&harness, "causes");
    assert!(
        causes.contains(&"seen by the Warden".to_owned()),
        "{causes:?}"
    );
}

/// Writes an event into the annals, its kind, whom it is about and its
/// detail, on `day` at `hour`, and where `how` says it reached him its entry.
fn write(
    harness: &mut UiHarness,
    (day, hour): (u32, f64),
    (kind, whom, detail): (Kind, Entity, &str),
    causes: &[(&str, Option<u32>)],
    how: Option<How>,
) -> u32 {
    let at = time_at(harness, day, hour);
    let world = harness.world_mut();
    let cause = |&(word, event): &(&str, Option<u32>)| Cause {
        event,
        ..Cause::word(annals::word(world, word))
    };
    let causes = causes.iter().map(cause).collect();
    let draft = Draft {
        at,
        kind,
        subject: annals::subject(world, whom),
        detail: detail.to_owned(),
        causes,
        public: true,
        act: None,
    };
    let id = annals::record(world, draft).expect("recorded");
    if let Some(how) = how {
        assert!(annals::reach(world, id, at, how, None));
    }
    id
}

/// What [`written`] wrote: each event's number.
pub(super) struct Written {
    /// He has no entry for it.
    unheard: u32,
    silence: u32,
    dark: u32,
    marks: u32,
    /// The last that reached him, of the longest title and the deepest
    /// causes.
    pub confronted: u32,
    /// The one of the most causes.
    pub starving: u32,
    /// A dozen of one day.
    pub many: Vec<u32>,
}

/// A run whose notebook holds, over eleven days, a chain of four events each
/// the next one's cause, one with five causes and a dozen of a day.
pub(super) fn written(harness: &mut UiHarness) -> Written {
    start(harness);
    harness.step(2);
    let all = still(harness);
    let engine = parish::engine(harness.world()).expect("the town's engine");
    let sexton = player_entity(harness);
    let (stage, seen, told) = (Kind::Stage, Some(How::Saw), Some(How::Told));
    let unheard = (stage, all[2], "corruption.0");
    let unheard = write(harness, (1, 12.0), unheard, &[("taint", None)], None);
    let out = [("cause.burned_out", None), ("cause.stokers_short", None)];
    let silence = (Kind::Engine, engine, "tallow.0");
    let silence = write(harness, (1, 22.0), silence, &out, seen);
    let lamps = [("event.tallow.0", Some(silence))];
    let dark = (Kind::Lamps, all[3], "lamps.dark");
    let dark = write(harness, (1, 22.5), dark, &lamps, seen);
    let mut many = Vec::new();
    for (hour, &whom) in (6u8..18).zip(all.iter().cycle()) {
        let hungry = [("cause.motion", None)];
        let hungry = write(
            harness,
            (5, f64::from(hour)),
            (stage, whom, "corruption.0"),
            &hungry,
            told,
        );
        many.push(hungry);
    }
    let days = [2, 4, 6, 7, 8, 9, 10];
    for (day, &whom) in days.into_iter().zip(&all) {
        let died = (Kind::Death, whom, "death");
        write(harness, (day, 9.0), died, &[("harm.claw", None)], told);
    }
    let causes = [
        ("cause.spoil", None),
        ("line:mood_target", Some(unheard)),
        ("cause.discord", None),
        ("event.lamps.dark", Some(dark)),
        ("cause.dread", None),
    ];
    let starving = (stage, sexton, "food.1");
    let starving = write(harness, (3, 14.0), starving, &causes, Some(How::Felt));
    let causes = [
        ("event.lamps.dark", Some(dark)),
        ("line:corruption_rate", None),
    ];
    let marks = (stage, all[0], "corruption.1");
    let marks = write(harness, (2, 3.0), marks, &causes, told);
    let causes = [("event.corruption.1", Some(marks)), ("cause.penance", None)];
    let confronted = (Kind::Confrontation, all[0], "confronted.pit");
    let confronted = write(harness, (11, 8.0), confronted, &causes, told);
    Written {
        unheard,
        silence,
        dark,
        marks,
        confronted,
        starving,
        many,
    }
}

/// Opens the notebook by its key and waits until its causes stand.
pub(super) fn opened(harness: &mut UiHarness) {
    tap(harness, notebook::ACTION);
    assert_eq!(top(harness), Some(NOTEBOOK));
    harness.step(4);
}

/// Has the entry of `event` be the one that reached him last.
pub(super) fn newest(harness: &mut UiHarness, event: u32) {
    let entries = &mut harness.world_mut().resource_mut::<Notebook>().entries;
    let place = entries.iter().position(|entry| entry.event == event);
    let entry = entries.remove(place.expect("its entry"));
    entries.push(entry);
}

/// The page's node keyed `key`, where it is shown.
fn shown(harness: &UiHarness, key: &str) -> Option<WidgetId> {
    let tree = harness.tree();
    let node = tree.find_key(harness.front_modal()?, UiKey::new(key))?;
    (tree.visibility(node) == Some(Visibility::Visible)).then_some(node)
}

/// Clicks the control keyed `key`, and waits until the causes stand.
pub(super) fn press_key(harness: &mut UiHarness, key: &str) {
    let node = shown(harness, key).unwrap_or_else(|| panic!("no '{key}'"));
    harness.click(node);
    harness.step(4);
}

/// The key of what holds the focus.
pub(super) fn on(harness: &UiHarness) -> String {
    let tree = harness.tree();
    let key = tree.focused().and_then(|on| tree.key_name(on));
    key.expect("a keyed control").to_owned()
}

/// What the shown part keyed `key` reads, a text's lines joined by a space
/// and a button's once.
pub(super) fn says(harness: &UiHarness, key: &str) -> Vec<String> {
    let words = shown(harness, key).map_or_else(Vec::new, |node| reads(harness, node));
    let words = words.iter().map(|words| words.replace('\n', " "));
    let mut words: Vec<String> = words.collect();
    words.dedup();
    words
}

/// What the foot's line reads.
fn foot(harness: &UiHarness) -> Vec<String> {
    let page = harness.front_modal().expect("the page");
    let read = reads(harness, page);
    let how = says(harness, "how");
    let foot = read.iter().rposition(|words| how.contains(words));
    read[foot.expect("its line") + 1..].to_vec()
}

/// Whether a cause of the entry on the glass stands over it.
pub(super) fn causes_stand(harness: &UiHarness) -> bool {
    !says(harness, "causes").is_empty()
}

/// How the list is sorted.
fn sorted(harness: &UiHarness) -> Sort {
    harness.world().resource::<Page>().sort
}

/// The event on the glass.
fn on_glass(harness: &UiHarness) -> Option<u32> {
    harness.world().resource::<Page>().at
}

#[test]
fn the_notebook_opens_by_its_key_and_its_name_on_the_newest_entry() {
    let by_name = |harness: &mut UiHarness| {
        assert!(tungsten::screens::open(harness.world_mut(), NOTEBOOK));
        harness.step(4);
    };
    let ways: [&dyn Fn(&mut UiHarness); 2] = [&opened, &by_name];
    for open in ways {
        let mut harness = harness();
        // The newest, one of an old day that reached him last.
        let all = written(&mut harness);
        let last = all.many[1];
        newest(&mut harness, last);
        assert!(entries(&harness).iter().all(|entry| !entry.read));
        open(&mut harness);
        assert_eq!(top(&harness), Some(NOTEBOOK));
        let now = sim_clock(&harness).now();
        harness.step(30);
        assert_eq!(sim_clock(&harness).now(), now, "the clock stands");

        let row = shown(&harness, &format!("entries/{last}")).expect("its entry");
        assert_eq!(harness.tree().focused(), Some(row));
        assert_eq!(harness.tree().look(row), Some("entry_open"));
        assert!(in_view(&harness, row), "the newest in view");
        let read = harness.world().resource::<Notebook>().entries.iter();
        let read: Vec<u32> = read.filter(|it| it.read).map(|it| it.event).collect();
        assert_eq!(read, [last], "it alone is read");
        assert_eq!(on_glass(&harness), Some(last));
        let title = says(&harness, "title");
        assert!(title[0].ends_with("hears whispers"), "{title:?}");
        assert_eq!(says(&harness, "how"), ["day 5 07:00, heard said"]);
        assert_eq!(says(&harness, "causes"), ["the hours"]);
        // Newest first under its day, and the day named on the line.
        let rows = shown(&harness, "entries").expect("the list");
        let rows = harness.tree().children(rows);
        let keys = rows.iter().map(|row| harness.tree().key_name(*row));
        let mut first: Vec<String> = keys.map(|key| key.expect("keyed").to_owned()).collect();
        first.reverse();
        let many: Vec<String> = all.many.iter().map(|id| format!("entries/{id}")).collect();
        assert_eq!(first, many);
        assert_eq!(says(&harness, "groups/5"), ["fifth day"]);

        // The key that opened it closes it.
        tap(&mut harness, notebook::ACTION);
        assert_eq!(top(&harness), Some(GAMEPLAY));
        assert!(!harness.world().has_resource::<Page>());
    }
}

#[test]
fn its_key_closes_the_notebook_where_a_pads_north_sorts_it() {
    let mut harness = harness();
    written(&mut harness);
    // A pad's north opens it and sorts it.
    pad(&mut harness, GamepadButton::North);
    harness.step(4);
    assert_eq!(top(&harness), Some(NOTEBOOK));
    assert_eq!(sorted(&harness), Sort::Day);
    pad(&mut harness, GamepadButton::North);
    assert_eq!(top(&harness), Some(NOTEBOOK));
    assert_eq!(sorted(&harness), Sort::Person);
    tap(&mut harness, "ui_cancel");
    assert_eq!(top(&harness), Some(GAMEPLAY));

    // A player gives the notebook the key that sorts.
    let map = harness.world_mut().resource_mut::<ActionMap>();
    let key = map.bindings(SORT)[0];
    map.set_binding_at(notebook::ACTION, key.device(), 0, key);
    opened(&mut harness);
    tap(&mut harness, notebook::ACTION);
    assert_eq!(top(&harness), Some(GAMEPLAY));
}

#[test]
fn a_save_from_before_entries_were_read_loads() {
    let mut harness = harness();
    let all = written(&mut harness);
    let entries = entries(&harness);
    let saved = save::capture(harness.world()).expect("the run saves");
    // The save's file with no `read` in it, as one of before was written.
    let dir = user_folder("old-notebook");
    let slots = SaveSlots::new(Some(dir.clone()));
    slots.save("old", &saved).expect("written");
    let file = dir.join("old.json");
    let text = std::fs::read_to_string(&file).expect("its file");
    let mut old: Value = text.parse().expect("its JSON");
    let mut taken = 0;
    strip(&mut old, &mut taken);
    assert_eq!(taken, entries.len());
    std::fs::write(&file, old.to_string()).expect("written again");
    let old: SaveGame = slots.load("old").expect("an old save reads");
    let _ = std::fs::remove_dir_all(&dir);
    start_with(&mut harness, RunStart::from(old));
    harness.step(2);
    let loaded = harness.world().resource::<Notebook>();
    assert_eq!(loaded.entries, entries, "none of them read");
    assert_eq!(
        loaded.entries.last().map(|it| it.event),
        Some(all.confronted)
    );
}

/// Takes `read` out of every entry under `value`, counting them.
fn strip(value: &mut Value, taken: &mut usize) {
    match value {
        Value::Object(fields) => {
            if fields.contains_key("event") && fields.contains_key("how") {
                *taken += usize::from(fields.remove("read").is_some());
            }
            fields.values_mut().for_each(|value| strip(value, taken));
        }
        Value::Array(items) => items.iter_mut().for_each(|value| strip(value, taken)),
        _ => {}
    }
}

#[test]
fn sorted_by_person_each_group_holds_those_the_event_names() {
    let mut harness = harness();
    let all = written(&mut harness);
    opened(&mut harness);
    assert_eq!(says(&harness, "groups/11"), ["eleventh day"]);
    let title = says(&harness, "title");
    tap(&mut harness, SORT);
    harness.step(4);

    // The same entry on the glass, in the group of whom it names.
    assert_eq!(on_glass(&harness), Some(all.confronted));
    assert_eq!(says(&harness, "title"), title);
    let events = events(&harness);
    let name = |id: u32| events[id as usize - 1].subject.name.as_str();
    let groups = groups(harness.world(), Sort::Person);
    for group in &groups {
        assert!(
            group.events.iter().all(|id| name(*id) == group.key),
            "{group:?}"
        );
    }
    let held: usize = groups.iter().map(|group| group.events.len()).sum();
    assert_eq!(held, entries(&harness).len(), "each entry in one");
    let names: Vec<&str> = groups.iter().map(|group| group.name.as_str()).collect();
    assert!(names.is_sorted(), "{names:?}");
    assert!(
        names.contains(&"engine") && names.contains(&"Sexton"),
        "{names:?}"
    );

    // On the page: her given name, her entries by their days, newest first.
    let own = name(all.confronted).to_owned();
    let open = groups.iter().find(|group| group.key == own).expect("hers");
    assert!(own.starts_with(&open.name));
    assert_eq!(
        says(&harness, &format!("groups/{own}")),
        [open.name.as_str()]
    );
    let rows = says(&harness, "entries");
    let days = rows.iter().filter(|words| words.starts_with("day "));
    let days: Vec<&str> = days.map(String::as_str).collect();
    assert_eq!(days, ["day 11", "day 5", "day 2", "day 2"], "{rows:?}");
    assert_eq!(on(&harness), format!("entries/{}", all.confronted));
}

#[test]
fn a_cause_he_has_an_entry_for_opens_it_and_back_returns() {
    let mut harness = harness();
    let all = written(&mut harness);
    opened(&mut harness);
    // The whole chain stands, the nearest first.
    let causes = says(&harness, "causes");
    let person = says(&harness, "title")[0]
        .split(' ')
        .next()
        .map(str::to_owned);
    let marked = format!("{} marked", person.expect("a name"));
    for words in [
        &marked,
        "the Warden's penance",
        "lamps dark",
        "engine silent",
    ] {
        assert!(
            causes.iter().any(|it| it == words),
            "no {words} in {causes:?}"
        );
    }
    assert!(causes.contains(&"day 2".to_owned()), "{causes:?}");

    // Accept on what is chosen goes into the glass, and there follows.
    tap(&mut harness, "ui_accept");
    assert_eq!(on(&harness), "cause/0");
    tap(&mut harness, "ui_accept");
    harness.step(4);
    assert_eq!(on_glass(&harness), Some(all.marks));
    assert_eq!(
        says(&harness, "groups/2"),
        ["second day"],
        "its day is open"
    );
    assert_eq!(on(&harness), "cause/0", "on its nearest cause");
    // So does the pointer's click.
    press_key(&mut harness, "cause/0");
    assert_eq!(on_glass(&harness), Some(all.dark));
    press_key(&mut harness, "cause/0");
    assert_eq!(on_glass(&harness), Some(all.silence));
    assert_eq!(on(&harness), format!("entries/{}", all.silence));
    let read = harness.world().resource::<Notebook>().entries.iter();
    assert_eq!(read.filter(|entry| entry.read).count(), 4);

    // Back along them, on the cause each was followed from, then the list.
    for event in [all.dark, all.marks, all.confronted] {
        assert!(foot(&harness).ends_with(&["Esc".to_owned(), "back".to_owned()]));
        tap(&mut harness, "ui_cancel");
        harness.step(4);
        assert_eq!(on_glass(&harness), Some(event));
        assert_eq!(on(&harness), "cause/0");
    }
    tap(&mut harness, "ui_cancel");
    harness.step(1);
    assert_eq!(on(&harness), format!("entries/{}", all.confronted));
    assert_eq!(foot(&harness), ["Enter", "open the cause", "Esc", "close"]);
    tap(&mut harness, "ui_cancel");
    assert_eq!(top(&harness), Some(GAMEPLAY));
}

#[test]
fn a_cause_he_has_no_entry_for_is_words() {
    let mut harness = harness();
    let all = written(&mut harness);
    assert!(
        harness
            .world()
            .resource::<Notebook>()
            .entry(all.unheard)
            .is_none()
    );
    newest(&mut harness, all.starving);
    opened(&mut harness);
    assert_eq!(on_glass(&harness), Some(all.starving));
    let causes = says(&harness, "causes");
    // One of an event that has not reached him, by the annals' word, and the
    // four of none; the lamps he saw go dark are the one pane.
    for words in [
        "the hymn",
        "the tallow turned",
        "the district's discord",
        "the night's dread",
    ] {
        assert!(
            causes.iter().any(|it| it == words),
            "no {words} in {causes:?}"
        );
        assert!(harness.find(words).is_none(), "'{words}' opens nothing");
    }
    let tree = harness.tree();
    let panes = controls(&harness).into_iter();
    let panes = panes.filter(|id| {
        tree.key_name(*id)
            .is_some_and(|key| key.starts_with("cause/"))
    });
    let panes: Vec<&str> = panes
        .filter_map(|pane| tree.accessible_name(pane))
        .collect();
    assert_eq!(panes.first(), Some(&"lamps dark"));
    assert!(
        panes[1..].iter().all(|pane| *pane == "engine silent"),
        "{panes:?}"
    );
}

#[test]
fn the_pad_reaches_every_control_of_the_notebook() {
    let mut harness = harness();
    written(&mut harness);
    opened(&mut harness);
    for by in [Sort::Day, Sort::Person] {
        assert_eq!(harness.world().resource::<Page>().sort, by);
        by_pad(&mut harness, |harness| walk(harness, by));
        tap(&mut harness, SORT);
        harness.step(4);
    }
}

/// Presses `way` until the focus stays, and gives the keys it went over, with
/// `each` done on every one.
fn along(harness: &mut UiHarness, way: &str, mut each: impl FnMut(&mut UiHarness)) -> Vec<String> {
    let mut over = vec![on(harness)];
    loop {
        each(harness);
        harness.tap_action(way);
        harness.step(4);
        let to = on(harness);
        if over.last() == Some(&to) {
            return over;
        }
        assert!(!over.contains(&to), "{way} goes round: {over:?}, {to}");
        over.push(to);
    }
}

/// Goes by the D-pad over every group, down each one's list and into each
/// entry's glass, and holds that nothing that takes the focus is left out.
fn walk(harness: &mut UiHarness, by: Sort) {
    let groups = groups(harness.world(), by);
    along(harness, "ui_up", |_| {});
    along(harness, "ui_left", |_| {});
    let mut over = Vec::new();
    let line = along(harness, "ui_right", |harness| {
        let group = on(harness);
        if group == "sort" {
            return;
        }
        // Down from the group to its newest, and up from that back to it.
        harness.tap_action("ui_down");
        harness.step(4);
        let list = along(harness, "ui_down", |harness| {
            let entry = on(harness);
            glass(harness);
            assert_eq!(on(harness), entry, "left comes back to it");
        });
        along(harness, "ui_up", |_| {});
        assert_eq!(on(harness), group);
        over.extend(list);
    });
    let mut keys: Vec<String> = groups
        .iter()
        .map(|it| format!("groups/{}", it.key))
        .collect();
    keys.push("sort".to_owned());
    assert_eq!(line, keys);
    let events = groups.iter().flat_map(|group| &group.events);
    let events: Vec<String> = events.map(|event| format!("entries/{event}")).collect();
    assert_eq!(over, events);
}

/// Goes right from an entry over every pane of its causes, and left again.
fn glass(harness: &mut UiHarness) {
    let tree = harness.tree();
    let opens = |id: &WidgetId| {
        tree.key_name(*id)
            .is_some_and(|key| key.starts_with("cause/"))
    };
    let mut left: Vec<WidgetId> = controls(harness).into_iter().filter(opens).collect();
    if left.is_empty() {
        return;
    }
    harness.tap_action("ui_right");
    harness.step(1);
    let mut reached = vec![harness.tree().focused().expect("a pane")];
    let mut at = 0;
    while let Some(&from) = reached.get(at) {
        at += 1;
        left.retain(|pane| *pane != from);
        for way in ["ui_up", "ui_down", "ui_right"] {
            assert!(harness.focus(from));
            harness.tap_action(way);
            let to = harness.tree().focused().expect("the focus stays");
            if !reached.contains(&to) {
                reached.push(to);
            }
        }
    }
    assert!(left.is_empty(), "the D-pad misses {} panes", left.len());
    harness.tap_action("ui_left");
    harness.step(1);
}

#[test]
fn a_mutter_he_sees_tells_him_who_whispers() {
    let mut harness = harness();
    start(&mut harness);
    skip_to(&mut harness, 1, 8.0);
    still(&mut harness);
    let sexton = player_entity(&harness);
    let (id, cook) = holder_of(&harness, "cook");
    let square = Vec2::new(720.0, 560.0);
    teleport(harness.world_mut(), sexton, square);
    teleport(harness.world_mut(), cook, square + Vec2::new(200.0, 0.0));
    set_value(&mut harness, cook, "corruption", 0.3);
    harness.step(2);
    let whispers = event_of(&harness, Kind::Stage, id, "corruption.0");

    // Across the square, in his sight for a round of theirs and more: they
    // mutter, and he makes nothing out.
    for _ in 0..700 {
        harness.step(1);
        assert!(!tagged(&harness, cook, stages::MUTTERING));
    }
    assert!(sees(&harness, cook));
    assert_eq!(entries(&harness), []);

    // Near: the mark is over them now and then, and the look is his entry,
    // once.
    teleport(harness.world_mut(), sexton, square + Vec2::new(100.0, 0.0));
    let mutters = |harness: &UiHarness| tagged(harness, cook, stages::MUTTERING);
    step_until(&mut harness, 700, "a mutter", mutters);
    harness.step(40);
    let entry = [Entry {
        event: whispers.id,
        at: entries(&harness).first().expect("an entry").at,
        how: How::Saw,
        by: None,
        read: false,
    }];
    assert_eq!(entries(&harness), entry);
    step_until(&mut harness, 300, "a silence", |harness| !mutters(harness));
    step_until(&mut harness, 700, "another", mutters);
    harness.step(40);
    assert_eq!(entries(&harness), entry);

    // Told so, he can do something about it, and then no one mutters.
    assert!(stages::absolve(harness.world_mut(), cook));
    for _ in 0..700 {
        harness.step(1);
        assert!(!mutters(&harness) || value(&harness, cook, "corruption") > 0.22);
    }
    assert!(!mutters(&harness));
}
