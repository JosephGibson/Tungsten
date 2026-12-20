//! Step 7 of the spiral: the notebook. An event of the annals reaches the
//! Sexton by what he feels, sees or is told, once, and only then has an
//! entry; the screen lists the entries dated, sourced and with their
//! causes.

use example_04_sexton::features::annals::{Annals, Event, How, Kind, Reach};
use example_04_sexton::features::law;
use example_04_sexton::features::notebook::{self, Entry, NOTEBOOK, Notebook};
use example_04_sexton::features::parish;
use example_04_sexton::features::people::{Townsperson, people};
use example_04_sexton::features::sexton::INTERACT;
use example_04_sexton::features::sexton::sleep::{LastSleep, SLEEP};
use example_04_sexton::features::spiral;
use example_04_sexton::game::GAMEPLAY;
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use tungsten::core::physics::teleport;
use tungsten::core::save::Saved;
use tungsten::core::{Entity, EventCursor, EventQueue, Settings, Transform, Vec2};
use tungsten::kit::sim::explain_rate;
use tungsten::kit::{
    Flags, Mind, Perception, SmartObject, Tags, Witnessed, meeting_of, release_place, use_advert,
};
use tungsten::testing::UiHarness;

use super::{
    at, harness, holder_of, home, keep, player_entity, quiet_site, set_value, sim_clock, skip_to,
    start, start_with, step_until, tagged, tap, time_at, to_site, top, value,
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
fn still(harness: &mut UiHarness) -> Vec<Entity> {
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
fn gather(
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
    flags.set(spiral::EDICT, true);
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
    flags.set(spiral::EDICT, false);
    let id = saved_id(harness, marked);
    let marks = event_of(harness, Kind::Stage, id, "corruption.1");
    let confrontation = event_of(harness, Kind::Confrontation, id, "confronted.pit");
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
    let seen = |seen: &&Witnessed| seen.act == "heresy" && seen.actor == sleeper && !seen.told;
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
fn the_notebook_screen_lists_dated_sourced_entries_with_their_causes() {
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
    }

    // The action opens it over gameplay, and the sim's clock stands.
    tap(&mut harness, notebook::ACTION);
    assert_eq!(top(&harness), Some(NOTEBOOK));
    let now = sim_clock(&harness).now();
    harness.step(30);
    assert_eq!(sim_clock(&harness).now(), now, "the clock stands");

    // Each row: its day and hour, its event, its source, and under it a
    // `because:` line.
    for row in &rows {
        assert!(harness.shows(&row.line), "no row reads {}", row.line);
        assert!(harness.shows(&row.because), "no line {}", row.because);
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
    let heard = format!("· {marked} was confronted for the rite · heard said, day 1 ");
    assert!(rows[2].line.contains(&heard), "{}", rows[2].line);
    assert_eq!(rows[2].because, "because: the rite · seen by the Warden");
    assert!(rows[3].line.starts_with("Day 2, 02:0"), "{}", rows[3].line);
    let slept = "bears the marks · heard said, day 2 06:";
    assert!(rows[3].line.contains(slept), "{}", rows[3].line);
    let felt = "· The Sexton hears whispers · felt";
    assert!(rows[4].line.ends_with(felt), "{}", rows[4].line);

    // The newest is in view, at the shipped text and at text 200 %, where
    // the screen still fits.
    let in_view = |harness: &UiHarness| {
        let root = harness.front_modal().expect("the notebook's root");
        let card = harness.tree().children(root)[0];
        let card = harness.rect(card).expect("the card's box");
        let newest = harness.find(&rows[4].line).expect("the newest row");
        let newest = harness.rect(newest).expect("its box");
        newest.min.y >= card.min.y - 0.01 && newest.max.y <= card.max.y + 0.01
    };
    harness.assert_fits("the notebook");
    assert!(in_view(&harness));
    let settings = harness.world_mut().resource_mut::<Settings>();
    settings.set_text_scale(Some(2.0));
    tungsten::apply_settings(harness.world_mut());
    harness.step(1);
    harness.assert_fits("the notebook at text 200 %");
    assert!(in_view(&harness), "the newest row at text 200 %");

    // Cancel returns to gameplay; the action closes it as it opened it.
    tap(&mut harness, "ui_cancel");
    assert_eq!(top(&harness), Some(GAMEPLAY));
    tap(&mut harness, notebook::ACTION);
    assert_eq!(top(&harness), Some(NOTEBOOK));
    tap(&mut harness, notebook::ACTION);
    assert_eq!(top(&harness), Some(GAMEPLAY));
}
