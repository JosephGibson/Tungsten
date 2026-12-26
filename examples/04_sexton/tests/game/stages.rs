//! A body's corruption (SX31, SX32): the dark of an exposed night drives
//! it by the district's discord, the hymn mends its early stages, and its
//! four stages are bands that cross once each. The third is the turn: a
//! townsperson's leaves a turned body and a vacant post, live or at the
//! step after a slept night, and the Sexton's own ends the run.

use example_04_sexton::features::annals::{Annals, Event, Kind};
use example_04_sexton::features::harm::LastHarm;
use example_04_sexton::features::hud::systems::source_word;
use example_04_sexton::features::parish;
use example_04_sexton::features::people::{Townsperson, vacancies};
use example_04_sexton::features::spiral;
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use example_04_sexton::shell::game_over::GAME_OVER;
use tungsten::core::{Entity, EventCursor, EventQueue, Sprite, Transform};
use tungsten::kit::build::explain_stat;
use tungsten::kit::sim::{BandCrossed, CrossedBand, SimState, add_delta, explain_rate};
use tungsten::kit::{Health, LineOutcome, Modifier};
use tungsten::testing::UiHarness;

use super::{
    bystander, district, harness, holder_of, mirrored, player_entity, put, saved_as, set_value,
    sim_clock, skip_hours, skip_to, start, start_with, step_until, tagged, time_at, top, value,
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
    // takes 0.008 an hour.
    set_value(&mut harness, body, "corruption", 0.2);
    put(&mut harness, body, "chapel");
    step_until(&mut harness, 1000, "the hymn reaching it", |harness| {
        mirrored(harness, body, "heard") == 1.0 && mirrored(harness, body, "exposure") == 0.0
    });
    let lines = sources(&harness, body);
    assert_eq!(lines, [("band:heard:above".to_owned(), -0.008)]);
    assert_eq!(worded(&harness, body, "band:heard:above"), "the hymn");
    let mended = gained(&mut harness, body, 1.0);
    assert!(
        (mended + 0.008).abs() < 0.001,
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
