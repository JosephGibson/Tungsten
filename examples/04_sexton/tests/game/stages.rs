//! A body's corruption (SX31, SX32): the dark of an exposed night drives
//! it by the district's discord, the hymn mends its early stages, and its
//! four stages are bands that cross once each. The third is the turn: a
//! townsperson's leaves a turned body and a vacant post, live or at the
//! step after a slept night, and the Sexton's own ends the run. And what each
//! does until then: a prayer lifts the first and not the second, a turned one
//! taints who stands near and falls to his arm, and after two days they are
//! gone by night, to be met at the site.

use example_04_sexton::features::annals::{Annals, Event, Kind};
use example_04_sexton::features::graft::Donor;
use example_04_sexton::features::harm::LastHarm;
use example_04_sexton::features::hud::prompt::{Press, offer};
use example_04_sexton::features::hud::systems::source_word;
use example_04_sexton::features::law::{self, Offences};
use example_04_sexton::features::people::{Townsperson, vacancies};
use example_04_sexton::features::sexton::INTERACT;
use example_04_sexton::features::site::state_of;
use example_04_sexton::features::spiral::{self, Spiral};
use example_04_sexton::features::stages::{self, Lost, Stages};
use example_04_sexton::features::town::Town;
use example_04_sexton::features::trip::{YARD, inside};
use example_04_sexton::features::{parish, skills};
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use example_04_sexton::shell::game_over::GAME_OVER;
use tungsten::core::assets::room::RoomRegistry;
use tungsten::core::physics::teleport;
use tungsten::core::save::{Saved, Value};
use tungsten::core::{Entity, EventCursor, EventQueue, Position, Sprite, Transform, Vec2};
use tungsten::kit::build::explain_stat;
use tungsten::kit::sim::{BandCrossed, CrossedBand, SimState, add_delta, explain_rate};
use tungsten::kit::{
    Effects, Health, Hit, Level, LineOutcome, Modifier, Tags, centre_of, kill, opinion,
};
use tungsten::testing::UiHarness;

use super::edicts::enact;
use super::notebook::still;
use super::skills::{Watch, level, press, set};
use super::{
    bystander, bystander_at, district, harness, holder_of, home, keep, mirrored, offers,
    player_entity, press_at, probe, put, quiet_site, saved_as, set_value, sim_clock, skip_hours,
    skip_to, start, start_with, stays, step_until, tagged, tick_to, time_at, to_site, top, using,
    value, warden,
};

/// The sources of the lines that move `body`'s corruption rate now,
/// strongest first by what each adds or takes.
fn sources(harness: &UiHarness, body: Entity) -> Vec<(String, f32)> {
    let record = explain_rate(harness.world(), body, "corruption").expect("its corruption's rate");
    let input = record.inputs.first().expect("its rate");
    assert_eq!(
        (input.role, input.stat.as_str()),
        ("rate", "corruption_rate")
    );
    let mut lines: Vec<(String, f32)> = input
        .lines
        .iter()
        .filter(|line| line.outcome == LineOutcome::Applied)
        .filter_map(|line| match line.modifier {
            Modifier::Add(by) if by != 0.0 => Some((line.source.clone(), by)),
            _ => None,
        })
        .collect();
    lines.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    lines
}

/// The parish's word for a `source` of `body`'s corruption rate.
fn worded(harness: &UiHarness, body: Entity, source: &str) -> String {
    let words = &parish::data(harness.world()).expect("the parish").hud;
    source_word(harness.world(), body, "corruption_rate", source, words)
}

/// What `hours` world hours, skipped, add to `body`'s corruption.
fn gained(harness: &mut UiHarness, body: Entity, hours: f64) -> f64 {
    let before = value(harness, body, "corruption");
    skip_hours(harness, hours);
    harness.step(1);
    value(harness, body, "corruption") - before
}

#[test]
fn a_body_darkens_by_night_and_mends_at_the_hymn() {
    let mut harness = harness();
    start(&mut harness);
    skip_to(&mut harness, 1, 21.0);
    let district = district(&harness);
    set_value(&mut harness, district, "discord", 0.5);
    let engine = parish::engine(harness.world()).expect("the town's engine");
    set_value(&mut harness, engine, "tallow", 10.0);

    // In the dormitory, in the district's dark: the dark's curve at a half
    // an hour, the line the stat itself declares, which the HUD words.
    let body = bystander(&mut harness, "dormitory");
    step_until(&mut harness, 1000, "the dark reaching it", |harness| {
        mirrored(harness, body, "exposure") >= 0.5
    });
    let dark = gained(&mut harness, body, 4.0);
    assert!(
        (dark - 4.0 * 0.0044).abs() < 0.001,
        "four night hours: {dark}"
    );
    let lines = sources(&harness, body);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0].0, "stat");
    assert!((lines[0].1 - 0.0044).abs() < 0.0001, "{lines:?}");
    assert_eq!(worded(&harness, body, "stat"), "the dark");
    let record = explain_rate(harness.world(), body, "corruption").expect("its rate");
    let ahead = record.bands.iter().find(|band| band.at.is_some());
    let stat = &record.stat;
    let words = &parish::data(harness.world()).expect("the parish").hud;
    let next = ahead.map(|band| words.word(&format!("{stat}.{}", band.band)).to_owned());
    assert_eq!(next.as_deref(), Some("whispers"));

    // At prayer by the singing engine no dark reaches it, and the hymn
    // takes 0.014 an hour.
    set_value(&mut harness, body, "corruption", 0.2);
    put(&mut harness, body, "chapel");
    step_until(&mut harness, 1000, "the hymn reaching it", |harness| {
        mirrored(harness, body, "heard") == 1.0 && mirrored(harness, body, "exposure") == 0.0
    });
    let lines = sources(&harness, body);
    assert_eq!(lines, [("band:heard:above".to_owned(), -0.014)]);
    assert_eq!(worded(&harness, body, "band:heard:above"), "the hymn");
    let mended = gained(&mut harness, body, 1.0);
    assert!(
        (mended + 0.014).abs() < 0.001,
        "an hour of the hymn: {mended}"
    );

    // The engine silent, the chapel gives nothing and takes nothing.
    set_value(&mut harness, engine, "tallow", 0.0);
    step_until(&mut harness, 1000, "the silence reaching it", |harness| {
        mirrored(harness, body, "heard") == 0.0
    });
    assert_eq!(sources(&harness, body), []);
    let silent = gained(&mut harness, body, 1.0);
    assert!(silent.abs() < 1e-9, "an hour of silence: {silent}");

    // Singing again, it mends the early stages alone: turned, the hymn's
    // line is gone.
    set_value(&mut harness, engine, "tallow", 10.0);
    step_until(&mut harness, 1000, "the hymn back", |harness| {
        mirrored(harness, body, "heard") == 1.0
    });
    assert_eq!(sources(&harness, body).len(), 1);
    set_value(&mut harness, body, "corruption", 0.8);
    harness.step(2);
    assert!(tagged(&harness, body, "stage.turned"));
    assert_eq!(sources(&harness, body), [], "nothing mends the turned");
    let turned = gained(&mut harness, body, 1.0);
    assert!(turned.abs() < 1e-9, "an hour of the hymn, turned: {turned}");
}

/// The crossings of `body`'s corruption `cursor` has not read: each
/// band's index, whether it was entered and the amount applied.
fn crossed(
    harness: &UiHarness,
    cursor: &mut EventCursor<BandCrossed>,
    body: Entity,
) -> Vec<(usize, bool, Option<f64>)> {
    let queue = harness.world().resource::<EventQueue<BandCrossed>>();
    cursor
        .read(queue)
        .filter(|crossed| crossed.holder == body)
        .filter_map(|crossed| match &crossed.band {
            CrossedBand::Stat { stat, index } if stat == "corruption" => {
                Some((*index, crossed.entered, crossed.delta))
            }
            _ => None,
        })
        .collect()
}

/// The lines `body`'s corruption bands hold on its mood's target and its
/// diligence, by stat and modifier.
fn band_lines(harness: &UiHarness, body: Entity) -> Vec<(String, Modifier)> {
    let mut lines = Vec::new();
    for stat in ["mood_target", "diligence"] {
        let why = explain_stat(harness.world(), body, stat, None, None).expect("its stat");
        let held = why.stat.lines.iter();
        let held = held.filter(|line| line.source == "band:corruption:above");
        lines.extend(held.map(|line| (stat.to_owned(), line.modifier)));
    }
    lines
}

#[test]
fn the_four_stages_are_bands_that_cross_once() {
    let mut harness = harness();
    start(&mut harness);
    skip_to(&mut harness, 1, 9.0);
    // By day on the square: nothing moves its corruption but the test.
    let body = bystander(&mut harness, "square");
    harness.step(3);
    let mut cursor = EventCursor::new();
    let mut raise = |harness: &mut UiHarness, by: f64| {
        assert!(add_delta(harness.world_mut(), body, "corruption", by));
        let mut all = Vec::new();
        for _ in 0..4 {
            harness.step(1);
            all.extend(crossed(harness, &mut cursor, body));
        }
        all
    };
    let stages = |harness: &UiHarness| {
        ["whispers", "marks", "turned", "lost"]
            .map(|stage| tagged(harness, body, &format!("stage.{stage}")))
    };
    assert_eq!(stages(&harness), [false; 4]);

    // Through 0.25: whispers, its line on the mood's target.
    assert_eq!(raise(&mut harness, 0.3), [(0, true, Some(0.3))]);
    assert_eq!(stages(&harness), [true, false, false, false]);
    assert_eq!(
        band_lines(&harness, body),
        [("mood_target".to_owned(), Modifier::Add(-0.1))]
    );

    // Through 0.5: marks, the deeper band's lines in the first's place.
    assert_eq!(raise(&mut harness, 0.25), [(1, true, Some(0.25))]);
    assert_eq!(stages(&harness), [true, true, false, false]);
    assert_eq!(
        band_lines(&harness, body),
        [
            ("mood_target".to_owned(), Modifier::Add(-0.2)),
            ("diligence".to_owned(), Modifier::Add(-0.3)),
        ]
    );

    // Through 0.75 and 0.97 at once: turned and lost, each once.
    let third = raise(&mut harness, 0.45);
    let entered: Vec<(usize, bool)> = third.iter().map(|crossed| (crossed.0, crossed.1)).collect();
    assert_eq!(entered, [(2, true), (3, true)], "{third:?}");
    assert_eq!(band_lines(&harness, body), [], "the last two carry none");
    assert_eq!(stages(&harness), [true; 4]);
    assert!((value(&harness, body, "corruption") - 1.0).abs() < 1e-9);

    // A day on, none has crossed again.
    let mut later = Vec::new();
    for _ in 0..20 {
        skip_hours(&mut harness, 1.0);
        harness.step(1);
        later.extend(crossed(&harness, &mut cursor, body));
    }
    assert_eq!(later, [], "each stage crosses once");
}

/// The run's `stage` events, oldest first.
fn staged(harness: &UiHarness) -> Vec<Event> {
    let annals = harness.world().resource::<Annals>();
    annals.of(Kind::Stage).cloned().collect()
}

/// Who the townsperson `entity` is: their name and post.
fn rolled(harness: &UiHarness, entity: Entity) -> (String, Option<String>) {
    let rolled = harness.world().get::<Townsperson>(entity);
    let rolled = rolled.expect("a townsperson");
    (rolled.name(), rolled.post.clone())
}

#[test]
fn the_turn_takes_a_townsperson_and_leaves_the_post() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    assert_eq!(vacancies(harness.world()), []);
    let (id, stoker) = holder_of(&harness, "stoker");
    let (name, _) = rolled(&harness, stoker);
    let stood = harness.world().get::<Transform>(stoker).expect("placed");
    let stood = stood.position;

    // Past the third stage: within two steps the townsperson is gone and
    // a turned body stands there under their save ID, named and postless.
    set_value(&mut harness, stoker, "corruption", 0.8);
    harness.step(2);
    assert!(!harness.world().is_alive(stoker));
    assert_eq!(saved_as(&harness, id, "team.town"), None);
    let turned = saved_as(&harness, id, "team.turned").expect("the turned");
    let at = harness.world().get::<Transform>(turned).expect("placed");
    assert!(at.position.distance(stood) < 0.5, "{:?}", at.position);
    assert_eq!(rolled(&harness, turned), (name.clone(), None));
    assert!(harness.world().get::<SimState>(turned).is_none());
    assert_eq!(vacancies(harness.world()), [("stoker".to_owned(), 1)]);

    // One `stage` event names them, with its cause.
    let stages = staged(&harness);
    assert_eq!(stages.len(), 1, "{stages:?}");
    assert_eq!(stages[0].subject.name, name);
    assert_eq!(stages[0].subject.id, Some(id));
    assert_eq!(
        (stages[0].detail.as_str(), stages[0].public),
        ("corruption.2", true)
    );
    assert!(!stages[0].causes.is_empty());

    // A save and a continue bring the turned back turned.
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved));
    harness.step(2);
    assert_eq!(saved_as(&harness, id, "team.town"), None);
    let turned = saved_as(&harness, id, "team.turned").expect("the turned, restored");
    assert_eq!(rolled(&harness, turned), (name, None));
    let at = harness.world().get::<Transform>(turned).expect("placed");
    assert!(at.position.distance(stood) < 0.5, "{:?}", at.position);
    assert_eq!(vacancies(harness.world()), [("stoker".to_owned(), 1)]);
    assert_eq!(staged(&harness), stages, "and no second event");
}

#[test]
fn a_turn_slept_through_is_answered_at_waking() {
    let mut harness = harness();
    start(&mut harness);
    skip_to(&mut harness, 1, 21.0);
    harness.step(2);
    let district = district(&harness);
    set_value(&mut harness, district, "discord", 0.8);
    let (id, cook) = holder_of(&harness, "cook");
    put(&mut harness, cook, "square");
    // At the marks, by one delta through two stages: one event, the
    // deeper's, and the marks' tint; a few dark hours short of the turn.
    set_value(&mut harness, cook, "corruption", 0.735);
    step_until(&mut harness, 1000, "the dark reaching them", |harness| {
        mirrored(harness, cook, "exposure") >= 0.7
    });
    let marked = staged(&harness);
    assert_eq!(marked.len(), 1, "{marked:?}");
    assert_eq!(marked[0].detail, "corruption.1");
    let tint = harness.world().get::<Sprite>(cook).expect("drawn").color;
    assert_eq!(tint, [215, 170, 200, 255]);

    // Six night hours in the dark, slept: the crossing is inside the
    // skip, and nothing answers it there.
    let from = sim_clock(&harness).now();
    let until = from + 6 * (time_at(&harness, 1, 8.0) - time_at(&harness, 1, 7.0));
    let slept = spiral::pass(harness.world_mut(), until, &[]).expect("the skip runs");
    assert_eq!(slept.reached, until);
    assert_eq!(saved_as(&harness, id, "team.town"), Some(cook));
    assert_eq!(saved_as(&harness, id, "team.turned"), None);
    assert_eq!(staged(&harness).len(), 1);
    assert!(value(&harness, cook, "corruption") > 0.75);

    // The step after it answers: the turn, its event at the crossing's
    // own time, for the dark.
    harness.step(1);
    assert_eq!(saved_as(&harness, id, "team.town"), None);
    assert!(saved_as(&harness, id, "team.turned").is_some());
    let stages = staged(&harness);
    assert_eq!(stages.len(), 2, "{stages:?}");
    let turn = &stages[1];
    assert_eq!(turn.detail, "corruption.2");
    assert!(
        from < turn.at && turn.at < until,
        "{} in {from}..{until}",
        turn.at
    );
    assert_eq!(turn.causes[0].word, "the dark", "{:?}", turn.causes);
}

#[test]
fn his_own_turn_ends_the_run() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    let sexton = player_entity(&harness);
    set_value(&mut harness, sexton, "corruption", 0.8);
    step_until(&mut harness, 3, "the game over", |harness| {
        top(harness) == Some(GAME_OVER)
    });
    let health = harness.world().get::<Health>(sexton).expect("his health");
    assert!(health.is_dead());
    let last = harness.world().resource::<LastHarm>();
    assert_eq!(last.kinds, ["corruption"]);
    let stages = staged(&harness);
    assert_eq!(stages.len(), 1, "{stages:?}");
    assert_eq!(stages[0].subject.name, "the Sexton");
    assert_eq!(
        (stages[0].detail.as_str(), stages[0].public),
        ("corruption.2", true)
    );
}

/// Open ground east of the square, a walk from anything he can press.
const OPEN: Vec2 = Vec2::new(880.0, 640.0);

#[test]
fn whispers_are_cured_and_marks_are_not() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    still(&mut harness);
    let (id, cook) = holder_of(&harness, "cook");
    for body in [player_entity(&harness), cook] {
        // At the whispers a fifth of a whole corruption goes, and again at
        // each prayer after; and never below none.
        set_value(&mut harness, body, "corruption", 0.45);
        for left in [0.25, 0.05, 0.0] {
            harness.step(2);
            assert!(stages::absolve(harness.world_mut(), body));
            harness.step(2);
            let now = value(&harness, body, "corruption");
            assert!((now - left).abs() < 0.001, "{now} for {left}");
        }
        assert!(!tagged(&harness, body, stages::WHISPERS));

        // At the marks nothing goes.
        set_value(&mut harness, body, "corruption", 0.55);
        harness.step(2);
        assert!(tagged(&harness, body, stages::MARKS));
        assert!(!stages::absolve(harness.world_mut(), body));
        harness.step(2);
        let now = value(&harness, body, "corruption");
        assert!((now - 0.55).abs() < 0.001, "{now}");
    }

    // Nor does a turned one take it.
    set_value(&mut harness, cook, "corruption", 0.8);
    harness.step(2);
    let turned = saved_as(&harness, id, spiral::TURNED).expect("the turned");
    assert!(!stages::absolve(harness.world_mut(), turned));
}

/// What his press would do now, and whether it would.
fn offered(harness: &UiHarness) -> Option<(String, Press)> {
    let offer = offer(harness.world(), player_entity(harness))?;
    Some((offer.deed, offer.press))
}

#[test]
fn he_prays_with_who_whispers_for_his_own_faith() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    still(&mut harness);
    let sexton = player_entity(&harness);
    let (_, cook) = holder_of(&harness, "cook");
    let (_, stoker) = holder_of(&harness, "stoker");
    for (body, at) in [(cook, OPEN), (stoker, OPEN + Vec2::new(160.0, 0.0))] {
        teleport(harness.world_mut(), body, at);
    }
    set_value(&mut harness, cook, "corruption", 0.3);

    // To one who hears nothing he has nothing to say.
    press_at(&mut harness, stoker, stages::ABSOLVE);
    assert_eq!(offered(&harness), None);
    assert_eq!(level(&harness, "faith"), 0.5);

    // To one who whispers: a quarter of a whole faith, for their fifth.
    press_at(&mut harness, cook, stages::ABSOLVE);
    assert_eq!(level(&harness, "faith"), 0.25);
    let left = value(&harness, cook, "corruption");
    assert!((left - 0.1).abs() < 0.001, "{left}");
    assert_eq!(opinion(harness.world(), cook, sexton), 10, "they know it");
    assert_eq!(offered(&harness), None, "they hear nothing now");

    // Without enough he is told so, and nothing is given or taken.
    set_value(&mut harness, cook, "corruption", 0.3);
    set(&mut harness, "faith", 0.2);
    let can = ("Pray with them".to_owned(), Press::Can);
    step_until(&mut harness, 10, "the offer", |harness| {
        offered(harness).as_ref() == Some(&can)
    });
    press_at(&mut harness, cook, stages::ABSOLVE);
    assert_eq!(level(&harness, "faith"), 0.2);
    let left = value(&harness, cook, "corruption");
    assert!((left - 0.3).abs() < 0.001, "{left}");
    let said = skills::shown(harness.world());
    assert_eq!(said.as_deref(), Some("The prayer: too little faith"));
    // The offer stands through a press.
    harness.tap_action(INTERACT);
    for _ in 0..3 {
        harness.step(1);
        assert_eq!(offered(&harness).as_ref(), Some(&can));
    }

    // Nor one who sleeps, nor one who bears the marks.
    set(&mut harness, "faith", 0.5);
    let tags = harness.world_mut().get_mut::<Tags>(cook);
    assert!(tags.expect("their tags").insert("state.asleep"));
    press_at(&mut harness, cook, stages::ABSOLVE);
    assert_eq!(offered(&harness), None);
    let tags = harness.world_mut().get_mut::<Tags>(cook);
    assert!(tags.expect("their tags").remove("state.asleep"));
    set_value(&mut harness, cook, "corruption", 0.55);
    press_at(&mut harness, cook, stages::ABSOLVE);
    assert_eq!(offered(&harness), None);
    assert_eq!(level(&harness, "faith"), 0.5);

    // One who comes nearer takes him from no work and no meal, as they may
    // from a seat, which gives nothing.
    set_value(&mut harness, cook, "corruption", 0.3);
    for (does, keeps) in [("feed", true), ("eat", true), ("sit", false)] {
        teleport(harness.world_mut(), cook, OPEN);
        let thing = offers(&harness, does);
        press_at(&mut harness, thing, does);
        assert_eq!(using(&harness).as_deref(), Some(does));
        let him = centre_of(harness.world(), sexton).expect("placed");
        teleport(harness.world_mut(), cook, him + Vec2::new(10.0, 0.0));
        harness.step(30);
        assert_eq!(using(&harness).is_some(), keeps, "{does}");
        assert_eq!(offered(&harness).as_ref() == Some(&can), !keeps, "{does}");
        if does == "eat" {
            step_until(&mut harness, 900, "the meal's hour over", |harness| {
                offered(harness).as_ref() == Some(&can)
            });
        }
    }
}

/// The strength of the taint on `body`.
fn taint(harness: &UiHarness, body: Entity) -> bool {
    let effects = harness.world().get::<Effects>(body);
    effects.is_some_and(|effects| effects.stacks("tainted") > 0)
}

#[test]
fn the_turned_taint_who_stands_near_and_fall_to_his_arm() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    let edicts: Vec<String> = law::edicts(harness.world())
        .map(|(id, _)| id.to_owned())
        .collect();
    assert_eq!(edicts.len(), 8);
    for edict in &edicts {
        enact(&mut harness, edict);
    }
    let district = district(&harness);
    set_value(&mut harness, district, "discord", 0.3);
    still(&mut harness);
    let sexton = player_entity(&harness);
    let (id, cook) = holder_of(&harness, "cook");
    teleport(harness.world_mut(), cook, OPEN);
    set_value(&mut harness, cook, "corruption", 0.8);
    harness.step(2);
    let turned = saved_as(&harness, id, spiral::TURNED).expect("the turned");
    let (name, _) = rolled(&harness, turned);

    // One a step from them is tainted, as by blighted ground, and one three
    // steps off is not; and they wander nowhere.
    let near = bystander_at(&mut harness, OPEN + Vec2::new(30.0, 0.0));
    let far = bystander_at(&mut harness, OPEN - Vec2::new(70.0, 0.0));
    step_until(&mut harness, 120, "the taint", |harness| {
        taint(harness, near)
    });
    let rate = mirrored(&harness, near, "corruption_rate");
    assert!((rate - 0.04).abs() < 0.001, "{rate}");
    harness.step(120);
    assert!(!taint(&harness, far));
    let stood = harness.world().get::<Position>(turned).expect("placed").0;
    assert_eq!(stood, OPEN);

    // The Warden by, he strikes them down: two of health, one blow, and no
    // edict of the eight has a word for it.
    let law = warden(&harness);
    stays(&mut harness, law);
    teleport(harness.world_mut(), law, OPEN + Vec2::new(0.0, 90.0));
    let from = OPEN + Vec2::new(0.0, 26.0);
    teleport(harness.world_mut(), sexton, from);
    step_until(&mut harness, 120, "his own taint", |harness| {
        taint(harness, sexton)
    });
    let mut watch = Watch::default();
    press(&mut harness, &mut watch, "skill_saw", OPEN);
    let dead = |harness: &UiHarness| {
        let health = harness.world().get::<Health>(turned);
        health.is_none_or(Health::is_dead)
    };
    step_until(&mut harness, 60, "their end", dead);
    harness.step(60);
    assert!(!harness.world().is_alive(turned));
    let offences = harness.world().get::<Offences>(sexton);
    assert!(offences.is_none_or(|offences| offences.kept.is_empty()));

    // Their body lies there under their name, and the annals have the death.
    let mut bodies = harness.world().query::<(&Donor, &Position)>();
    let body = bodies.find(|(_, at)| at.0.distance(OPEN) < 24.0);
    let body = body.map(|(donor, _)| donor.name.clone());
    assert_eq!(body, Some(Some(name.clone())));
    let annals = harness.world().resource::<Annals>();
    let deaths: Vec<&Event> = annals.of(Kind::Death).collect();
    assert_eq!(deaths.len(), 1, "{deaths:?}");
    assert_eq!(deaths[0].subject.name, name);
}

/// The lost, by name, with the day each was last met.
fn lost(harness: &UiHarness) -> Vec<(String, Option<u32>)> {
    let stages = harness.world().resource::<Stages>();
    let lost = stages.lost.iter();
    lost.map(|lost| (lost.who.name(), lost.met)).collect()
}

/// Whoever stands in the site by a name of the town's.
fn named_there(harness: &UiHarness) -> Vec<(Entity, String)> {
    let all = harness.world().query::<(Entity, &Townsperson, &Saved)>();
    let there = all.filter(|(.., saved)| saved.area() == Some(YARD));
    there.map(|(who, it, _)| (who, it.name())).collect()
}

/// A run in which a cook turned on open ground on day 1 at 08:00, at day 3's
/// 18:54, minutes short of the dusk they go at: their save ID and name.
fn two_days_turned(harness: &mut UiHarness) -> (u64, String) {
    start(harness);
    skip_to(harness, 1, 8.0);
    let (id, cook) = holder_of(harness, "cook");
    let (name, _) = rolled(harness, cook);
    teleport(harness.world_mut(), cook, OPEN);
    set_value(harness, cook, "corruption", 0.8);
    harness.step(2);
    // The first night they stay, and at the dawn after it they count.
    keep(harness);
    skip_to(harness, 1, 19.5);
    harness.step(60);
    for day in [2, 3] {
        skip_to(harness, day, 6.0);
        keep(harness);
        let last = harness.world().resource::<Spiral>().last;
        assert_eq!(last.expect("a dawn").turned, 1, "day {day}");
    }
    skip_to(harness, 3, 18.9);
    keep(harness);
    let turned = saved_as(harness, id, spiral::TURNED).expect("two days on");
    let stood = harness.world().get::<Position>(turned).expect("placed").0;
    assert_eq!(stood, OPEN, "where they turned");
    (id, name)
}

#[test]
fn the_lost_go_by_night_and_are_met_outside() {
    // Ticked: from the third day's dusk they walk to the gate, and are gone
    // there well before the dawn.
    let mut ticked = harness();
    let (id, name) = two_days_turned(&mut ticked);
    let turned = saved_as(&ticked, id, spiral::TURNED).expect("the turned");
    let gate = ticked.world().resource::<Town>().gate.clone();
    let mut last = OPEN;
    let dusk = time_at(&ticked, 3, 19.0);
    tick_to(&mut ticked, dusk);
    step_until(&mut ticked, 3000, "their way out", |harness| {
        let at = harness.world().get::<Position>(turned);
        last = at.map_or(last, |at| at.0);
        at.is_none()
    });
    assert!(inside(&gate, last), "{last}");
    let went = sim_clock(&ticked).now();
    assert!(went < time_at(&ticked, 3, 23.0));
    skip_to(&mut ticked, 4, 7.0);

    // By a skip: the same, at the dusk.
    let mut harness = harness();
    let (_, same) = two_days_turned(&mut harness);
    assert_eq!(same, name);
    skip_to(&mut harness, 4, 7.0);
    for (harness, at) in [(&ticked, went), (&harness, dusk)] {
        assert_eq!(saved_as(harness, id, spiral::TURNED), None);
        let last = harness.world().resource::<Spiral>().last;
        assert_eq!(last.expect("the dawn").turned, 0, "none for them");
        assert_eq!(lost(harness), [(name.clone(), None)]);
        let mut stages = staged(harness);
        stages.retain(|event| event.subject.id == Some(id));
        let [turn, gone] = &stages[..] else {
            panic!("the turn and the way out: {stages:?}");
        };
        assert_eq!((gone.detail.as_str(), gone.public), ("corruption.3", true));
        assert_eq!((gone.at, gone.causes[0].event), (at, Some(turn.id)));
    }

    // Through a save, to the day's site: a demon more than it has of its own,
    // at its level.
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved));
    harness.step(2);
    assert_eq!(lost(&harness), [(name.clone(), None)]);
    keep(&mut harness);
    to_site(&mut harness);
    harness.step(2);
    let rooms = harness.world().resource::<RoomRegistry>();
    let seed = rooms.generation(YARD).expect("the site").seed;
    let [demons, raiders, _] = state_of(seed).counts();
    let site = probe(&harness, "site", Value::Null);
    assert_eq!(site["foes"], demons + raiders + 1);
    let there = named_there(&harness);
    assert_eq!(there.len(), 1);
    assert_eq!(there[0].1, name);
    let level = harness.world().get::<Level>(there[0].0).expect("a level");
    assert_eq!(Value::from(level.level()), site["level"]);
    assert_eq!(lost(&harness), [(name.clone(), Some(4))]);

    // Saved there, they still stand; and struck down, the body is theirs.
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved));
    harness.step(2);
    let there = named_there(&harness);
    assert_eq!(there.len(), 1);
    let demon = there[0].0;
    assert!(tagged(&harness, demon, "kind.demon"));
    assert_eq!(kill(harness.world_mut(), demon), Hit::Killed);
    harness.step(60);
    assert_eq!(named_there(&harness), []);
    assert_eq!(lost(&harness), []);
    let bodies = harness.world().query::<(&Donor, &Saved)>();
    let of = bodies.filter(|(_, saved)| saved.area() == Some(YARD));
    let theirs = of.filter(|(donor, _)| donor.name.as_ref() == Some(&name));
    assert_eq!(theirs.count(), 1);
    let annals = harness.world().resource::<Annals>();
    let deaths: Vec<&str> = annals
        .of(Kind::Death)
        .map(|death| death.subject.name.as_str())
        .collect();
    assert_eq!(deaths, [name.as_str()]);

    // Three more are lost by the time he comes back the same day: two of them
    // stand there, since a day's site holds three at most, whoever fell.
    quiet_site(&mut harness);
    home(&mut harness);
    keep(&mut harness);
    for (id, given) in [(9001, "Ada"), (9002, "Bron"), (9003, "Cole")] {
        let who = Townsperson {
            given: given.to_owned(),
            family: "Lost".to_owned(),
            traits: Vec::new(),
            post: None,
        };
        let stages = harness.world_mut().resource_mut::<Stages>();
        stages.lost.push(Lost { id, who, met: None });
    }
    to_site(&mut harness);
    harness.step(2);
    assert_eq!(named_there(&harness).len(), 2);
    let met: Vec<Option<u32>> = lost(&harness).into_iter().map(|(_, met)| met).collect();
    assert_eq!(met, [Some(4), Some(4), None]);
}
