//! The checks' format, each check on items made here, and the report.

use std::rc::Rc;

use serde_json::json;
use tungsten_core::assets::{ClipExpect, Durations, Expect};

use super::*;
use crate::png::Rgba;

const RED: [u8; 4] = [200, 30, 30, 255];
const BLUE: [u8; 4] = [30, 30, 200, 255];

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

fn checks(value: &Value, palette: &[String]) -> Checks {
    parse(Some(value), palette).unwrap()
}

/// A sound at `key`: its peak in dBFS, whether it loops and its samples,
/// `channels` to a frame.
fn sound(key: &str, peak: f64, looping: bool, channels: usize, samples: Vec<f32>) -> Subject {
    Subject {
        key: key.to_owned(),
        sound: Some(SoundSubject {
            looping,
            seconds: samples.len() as f64 / channels as f64 / 22_050.0,
            peak,
            rms: peak - 3.0,
            channels,
            samples: Rc::new(samples),
        }),
        ..Subject::default()
    }
}

/// A sprite at `key` of one frame, `image`.
fn sprite(key: &str, image: Rgba) -> Subject {
    let id = key.split_once('.').unwrap().1;
    Subject {
        key: key.to_owned(),
        frames: vec![(id.to_owned(), Rc::new(image))],
        ..Subject::default()
    }
}

/// A clip of `frames`, each 100 ms.
fn clip(id: &str, looping: bool, frames: &[&Rgba]) -> ClipSubject {
    ClipSubject {
        id: id.to_owned(),
        looping,
        frames: (frames.iter().enumerate())
            .map(|(at, image)| (format!("{id}_{at}"), 100, Some(Rc::new((*image).clone()))))
            .collect(),
    }
}

fn counts(report: &Report) -> Vec<(&str, usize, usize)> {
    (report.counts.iter())
        .map(|(name, passed, missed)| (name.as_str(), *passed, *missed))
        .collect()
}

#[test]
fn each_refusal_names_its_field() {
    for (value, error) in [
        (
            json!([]),
            "checks: must be an object of checks by name, each false, true or its settings",
        ),
        (
            json!({ "lint": true }),
            "checks.lint: no check of that name; the checks are expect, palette, loops",
        ),
        (
            json!({ "loops": 1 }),
            "checks.loops: must be false, true or its settings, an object",
        ),
        (
            json!({ "loops": { "step": 2 } }),
            "checks.loops.step: no setting of that name; loops takes skip",
        ),
        (
            json!({ "expect": { "loudness": { "peak": [-1, -6] } } }),
            "checks.expect.loudness.peak: must be [lo, hi] in dBFS, lo at most hi",
        ),
        (
            json!({ "expect": { "loudness": { "lufs": [-14, -10] } } }),
            "checks.expect.loudness.lufs: no bound of that name; peak or rms",
        ),
        (
            json!({ "expect": { "loudness": {} } }),
            "checks.expect.loudness: must be { \"peak\": [lo, hi], \"rms\": [lo, hi] } in dBFS",
        ),
        (
            json!({ "loops": { "skip": "sounds.hum" } }),
            "checks.loops.skip: must be an array of <section>.<id>, a trailing * allowed",
        ),
        (
            json!({ "loops": { "skip": ["sounds"] } }),
            "checks.loops.skip: `sounds` is no <section>.<id>, a trailing * allowed",
        ),
        (
            json!({ "loops": { "skip": ["sounds.*hum"] } }),
            "checks.loops.skip: `sounds.*hum` is no <section>.<id>, a trailing * allowed",
        ),
        (
            json!({ "palette": true }),
            "checks.palette: the family has no palette to hold its pixels to",
        ),
    ] {
        assert_eq!(parse(Some(&value), &[]).unwrap_err(), error, "{value}");
    }
    // A skip that matches no item is refused when the checks run.
    let skipping = checks(&json!({ "loops": { "skip": ["sounds.gone*"] } }), &[]);
    let hum = sound("sounds.hum", -3.0, true, 1, vec![0.0, 0.1, 0.05]);
    assert_eq!(
        run(&skipping, &[], &[hum]).unwrap_err(),
        "checks.loops.skip: `sounds.gone*` matches no item"
    );
}

#[test]
fn a_check_left_out_runs_as_its_default() {
    let hum = || sound("sounds.hum", -3.0, true, 1, vec![0.0, 0.1, 0.05]);
    // No field: expect and loops; palette only with a palette.
    let report = run(&Checks::default(), &[], &[hum()]).unwrap();
    assert_eq!(counts(&report), [("expect", 0, 0), ("loops", 1, 0)]);
    let red = strings(&["#c81e1e"]);
    let report = run(&Checks::default(), &red, &[hum()]).unwrap();
    assert_eq!(
        counts(&report),
        [("expect", 0, 0), ("palette", 0, 0), ("loops", 1, 0)]
    );
    // false turns one off; settings or true keep it on.
    let off = checks(&json!({ "loops": false, "palette": true }), &red);
    let report = run(&off, &red, &[hum()]).unwrap();
    assert_eq!(counts(&report), [("expect", 0, 0), ("palette", 0, 0)]);
    assert_eq!(report.line("hums"), "hums: checks: 0 passed, 0 missed");
}

#[test]
fn a_sound_quieter_than_its_loudness_misses() {
    // e01j's frost, at -32 dBFS, against a peak of -6 to -1.
    let loudness = checks(
        &json!({ "expect": { "loudness": { "peak": [-6, -1] } } }),
        &[],
    );
    let frost = sound("sounds.frost", -32.0, false, 1, vec![0.0; 4]);
    let hit = sound("sounds.hit", -3.0, false, 1, vec![0.0; 4]);
    let report = run(&loudness, &[], &[frost, hit]).unwrap();
    assert_eq!(counts(&report), [("expect", 1, 1), ("loops", 0, 0)]);
    assert_eq!(
        report.misses,
        ["expect sounds.frost: peak -32.0 dBFS, not within [-6, -1] dBFS"]
    );
    assert_eq!(report.line("sfx"), "sfx: checks: 1 passed, 1 missed");
    // Silence is below every bound.
    let rms = checks(
        &json!({ "expect": { "loudness": { "rms": [-40, -10] } } }),
        &[],
    );
    let silent = sound("sounds.none", f64::NEG_INFINITY, false, 1, vec![0.0; 4]);
    assert_eq!(
        run(&rms, &[], &[silent]).unwrap().misses,
        ["expect sounds.none: RMS -\u{221e} dBFS, not within [-40, -10] dBFS"]
    );
}

#[test]
fn expect_holds_sizes_counts_clips_and_lengths() {
    let mut sheet = Expect::default();
    sheet.size = Some([4, 4]);
    sheet.count = Some(3);
    let walk = Subject {
        key: "sheets.walk".to_owned(),
        expect: Some(sheet),
        frames: vec![
            ("walk_0".to_owned(), Rc::new(Rgba::filled([4, 4], RED))),
            ("walk_1".to_owned(), Rc::new(Rgba::filled([4, 3], RED))),
        ],
        ..Subject::default()
    };
    let mut timing = ClipExpect::default();
    timing.frames = Some(2);
    timing.durations = Some(Durations::Every(120));
    timing.looping = Some(false);
    let mut animation = Expect::default();
    animation.clip = timing.clone();
    let frame = Rgba::filled([2, 2], RED);
    let idle = Subject {
        key: "animations.idle".to_owned(),
        expect: Some(animation),
        clips: vec![clip("idle", true, &[&frame, &frame])],
        ..Subject::default()
    };
    let mut tagged = Expect::default();
    tagged.clips.insert("run".to_owned(), timing.clone());
    tagged.clips.insert("jump".to_owned(), timing);
    let hero = Subject {
        key: "aseprite.hero".to_owned(),
        expect: Some(tagged),
        clips: vec![clip("hero_run", false, &[&frame, &frame])],
        ..Subject::default()
    };
    let mut length = Expect::default();
    length.length = Some([0.1, 0.4]);
    let mut blip = sound("sounds.blip", -3.0, false, 1, vec![0.0; 1_103]);
    blip.expect = Some(length);
    let report = run(&Checks::default(), &[], &[walk, idle, hero, blip]).unwrap();
    // Two frames are too few for `loops` to judge.
    assert_eq!(counts(&report), [("expect", 0, 4), ("loops", 0, 0)]);
    assert_eq!(
        report.misses,
        [
            "expect sheets.walk: 4 × 3, not 4 × 4, at walk_1; 2 frames, not 3",
            "expect animations.idle: idle: frame 0 lasts 100 ms, not 120; idle: loops, not as expected: plays once",
            "expect aseprite.hero: no clip `hero_jump`; hero_run: frame 0 lasts 100 ms, not 120",
            "expect sounds.blip: 0.050 s long, not within [0.1, 0.4] s",
        ]
    );
}

#[test]
fn palette_passes_clear_pixels_and_misses_a_faint_one_off_it() {
    let colours = strings(&["#c81e1e", "#1e1ec8aa"]);
    // #rrggbb at alpha 255, #rrggbbaa exactly, anything at alpha 0.
    let mut held = Rgba::filled([3, 1], RED);
    held.set(1, 0, [30, 30, 200, 0xaa]);
    held.set(2, 0, [255, 255, 255, 0]);
    let mut faint = held.clone();
    faint.set(2, 0, [255, 255, 255, 1]);
    let mut short = held.clone();
    short.set(0, 0, [200, 30, 30, 254]);
    let mut placeholder = sprite("sprites.todo", Rgba::filled([2, 2], BLUE));
    placeholder.placeholder = true;
    let items = [
        sprite("sprites.held", held),
        sprite("sprites.faint", faint),
        sprite("sprites.short", short),
        placeholder,
    ];
    let report = run(&Checks::default(), &colours, &items).unwrap();
    assert_eq!(
        counts(&report),
        [("expect", 0, 0), ("palette", 1, 2), ("loops", 0, 0)]
    );
    assert_eq!(
        report.misses,
        [
            "palette sprites.faint: 1 pixel off the palette, the first #ffffff01 at (2, 0) of faint",
            "palette sprites.short: 1 pixel off the palette, the first #c81e1efe at (0, 0) of short",
        ]
    );
}

#[test]
fn a_wrap_step_twice_the_largest_inside_misses() {
    // Steps of 0.1 inside; from the last sample back to the first, 0.2.
    let seam = sound("sounds.hum", -3.0, true, 1, vec![0.0, 0.1, 0.2, 0.1, 0.2]);
    let clean = sound("sounds.drone", -3.0, true, 1, vec![0.0, 0.1, 0.2, 0.1]);
    let once = sound("sounds.hit", -3.0, false, 1, vec![0.0, 0.5, 0.0]);
    // Two samples are too few to judge.
    let short = sound("sounds.tick", -3.0, true, 1, vec![0.0, 0.5]);
    // Stereo: the right channel's wrap jumps, the left's does not.
    let stereo = sound(
        "sounds.wind",
        -3.0,
        true,
        2,
        vec![0.0, 0.0, 0.1, 0.1, 0.0, 0.4],
    );
    // A clip whose last frame differs from its first by two pixels, each
    // step inside by one: past 1.5 times.
    let first = Rgba::filled([6, 1], RED);
    let mut second = first.clone();
    second.set(0, 0, BLUE);
    let mut third = second.clone();
    third.set(1, 0, BLUE);
    let walk = Subject {
        key: "animations.walk".to_owned(),
        clips: vec![clip("walk", true, &[&first, &second, &third])],
        ..Subject::default()
    };
    // Steps of 2 and 1 inside, 3 over the wrap: 1.5 times, held. A clip
    // that plays once, or of two frames, is not judged.
    let mut pair = first.clone();
    pair.set(0, 0, BLUE);
    pair.set(1, 0, BLUE);
    let mut three = pair.clone();
    three.set(2, 0, BLUE);
    let drift = Subject {
        key: "animations.drift".to_owned(),
        clips: vec![
            clip("drift", true, &[&first, &pair, &three]),
            clip("drift_once", false, &[&first, &third, &first]),
            clip("drift_pair", true, &[&first, &three]),
        ],
        ..Subject::default()
    };
    // A frame whose sprite the manifest lacks leaves the clip unjudged.
    let mut missing = clip("gone", true, &[&first, &second, &third]);
    missing.frames[1].2 = None;
    let gone = Subject {
        key: "animations.gone".to_owned(),
        clips: vec![missing],
        ..Subject::default()
    };
    let report = run(
        &Checks::default(),
        &[],
        &[seam, clean, once, short, stereo, walk, drift, gone],
    )
    .unwrap();
    assert_eq!(counts(&report), [("expect", 0, 0), ("loops", 2, 3)]);
    assert_eq!(
        report.misses,
        [
            "loops sounds.hum: channel 0: a step of 0.2000 from its last sample to its first, past the largest inside, 0.1000",
            "loops sounds.wind: channel 1: a step of 0.4000 from its last sample to its first, past the largest inside, 0.3000",
            "loops animations.walk: walk: frame 2 to frame 0 changes 2 pixels, past 1.5 times the largest change inside, 1",
        ]
    );
    // Skipped, an item is neither passed nor missed.
    let skipping = checks(&json!({ "loops": { "skip": ["sounds.h*"] } }), &[]);
    let seam = sound("sounds.hum", -3.0, true, 1, vec![0.0, 0.1, 0.2, 0.1, 0.2]);
    let report = run(&skipping, &[], &[seam]).unwrap();
    assert_eq!(counts(&report), [("expect", 0, 0), ("loops", 0, 0)]);
}

#[test]
fn a_record_reads_back_and_names_a_bad_field() {
    let report = Report {
        counts: vec![("palette".to_owned(), 2, 1)],
        misses: vec!["palette sprites.a: 1 pixel off the palette".to_owned()],
    };
    let recorded = Recorded::of(&report);
    assert_eq!(
        recorded.json(),
        json!({ "passed": 2, "missed": 1, "misses": ["palette sprites.a: 1 pixel off the palette"] })
    );
    assert_eq!(
        Recorded::from_json(&recorded.json(), "checks").unwrap(),
        recorded
    );
    assert_eq!(
        Recorded::from_json(&json!({ "passed": 2, "missed": -1, "misses": [] }), "at").unwrap_err(),
        "at.missed must be a whole number"
    );
}

#[test]
fn the_schema_takes_each_check_and_its_settings() {
    let schema = schema();
    assert_eq!(
        (schema["properties"].as_object().unwrap().keys()).collect::<Vec<_>>(),
        ["expect", "loops", "palette"]
    );
    let expect = &schema["properties"]["expect"]["oneOf"][1]["properties"];
    assert!(expect["skip"].is_object() && expect["loudness"].is_object());
    assert_eq!(
        (schema["properties"]["loops"]["oneOf"][1]["properties"].as_object())
            .unwrap()
            .len(),
        1
    );
}
