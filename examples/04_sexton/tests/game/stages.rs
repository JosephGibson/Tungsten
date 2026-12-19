//! A body's corruption (SX31, SX32): the dark of an exposed night drives
//! it by the district's discord, the hymn mends its early stages, and its
//! four stages are bands that cross once each.

use example_04_sexton::features::hud::systems::line;
use example_04_sexton::features::parish;
use tungsten::core::{Entity, EventCursor, EventQueue};
use tungsten::kit::build::explain_stat;
use tungsten::kit::sim::{BandCrossed, CrossedBand, add_delta, explain_rate};
use tungsten::kit::{LineOutcome, Modifier};
use tungsten::testing::UiHarness;

use super::{
    bystander, district, harness, mirrored, put, set_value, skip_hours, skip_to, start, step_until,
    tagged, value,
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

    // In the dormitory, in the district's dark: half the dark's curve an
    // hour, the line the stat itself declares, which the HUD words.
    let body = bystander(&mut harness, "dormitory");
    step_until(&mut harness, 1000, "the dark reaching it", |harness| {
        mirrored(harness, body, "exposure") >= 0.5
    });
    let dark = gained(&mut harness, body, 4.0);
    assert!(
        (dark - 4.0 * 0.0075).abs() < 0.003,
        "four night hours: {dark}"
    );
    let lines = sources(&harness, body);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0].0, "stat");
    assert!((lines[0].1 - 0.0075).abs() < 0.0005, "{lines:?}");
    let shown = line(harness.world(), body, "corruption", 1.0).expect("its line");
    assert!(shown.text.contains("the dark"), "{}", shown.text);
    assert!(shown.text.contains("whispers at"), "{}", shown.text);

    // At prayer by the singing engine no dark reaches it, and the hymn
    // takes 0.03 an hour.
    set_value(&mut harness, body, "corruption", 0.2);
    put(&mut harness, body, "chapel");
    step_until(&mut harness, 1000, "the hymn reaching it", |harness| {
        mirrored(harness, body, "heard") == 1.0 && mirrored(harness, body, "exposure") == 0.0
    });
    let lines = sources(&harness, body);
    assert_eq!(lines, [("band:heard:above".to_owned(), -0.03)]);
    let shown = line(harness.world(), body, "corruption", 1.0).expect("its line");
    assert!(shown.text.contains("the hymn"), "{}", shown.text);
    let mended = gained(&mut harness, body, 1.0);
    assert!(
        (mended + 0.03).abs() < 0.003,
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
