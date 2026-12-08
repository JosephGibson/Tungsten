//! The checks' format, each check on items made here and on example 03's
//! walker read in place, and the report.

use std::path::Path;
use std::rc::Rc;

use serde_json::json;
use tungsten_core::assets::{ClipExpect, Durations, Expect, ResolvedManifest};

use super::*;
use crate::png::Rgba;

const RED: [u8; 4] = [200, 30, 30, 255];
const BLUE: [u8; 4] = [30, 30, 200, 255];
const CLEAR: [u8; 4] = [0; 4];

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

/// A frame `id` of `image`, with no map or mark.
fn frame(id: &str, image: Rgba) -> Frame {
    Frame {
        id: id.to_owned(),
        image: Rc::new(image),
        normal: None,
        anchor: None,
        points: BTreeMap::new(),
        boxes: BTreeMap::new(),
    }
}

/// An item at `key` of one frame, `frame`.
fn item(key: &str, frame: Frame) -> Subject {
    Subject {
        key: key.to_owned(),
        frames: vec![Rc::new(frame)],
        ..Subject::default()
    }
}

/// A sprite at `key` of one frame, `image`.
fn sprite(key: &str, image: Rgba) -> Subject {
    item(key, frame(key.split_once('.').unwrap().1, image))
}

/// A clip of `frames`, each 100 ms.
fn clip(id: &str, looping: bool, frames: &[&Rgba]) -> ClipSubject {
    let frames = (frames.iter().enumerate())
        .map(|(at, image)| frame(&format!("{id}_{at}"), (*image).clone()))
        .collect();
    marked_clip(id, looping, frames)
}

/// A clip of `frames`, each 100 ms.
fn marked_clip(id: &str, looping: bool, frames: Vec<Frame>) -> ClipSubject {
    ClipSubject {
        id: id.to_owned(),
        looping,
        frames: (frames.into_iter())
            .map(|frame| (frame.id.clone(), 100, Some(Rc::new(frame))))
            .collect(),
    }
}

/// A clear `size` image with `rect`, `[x, y, width, height]`, red.
fn block(size: [u32; 2], [x, y, width, height]: [u32; 4]) -> Rgba {
    let mut image = Rgba::filled(size, CLEAR);
    for row in y..y + height {
        for column in x..x + width {
            image.set(column, row, RED);
        }
    }
    image
}

fn counts(report: &Report) -> Vec<(&str, usize, usize)> {
    (report.counts.iter())
        .map(|(name, passed, missed)| (name.as_str(), *passed, *missed))
        .collect()
}

/// `check`'s items passed and missed.
fn count(report: &Report, check: &str) -> (usize, usize) {
    (report.counts.iter())
        .find(|(name, _, _)| name == check)
        .map(|(_, passed, missed)| (*passed, *missed))
        .unwrap()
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
            "checks.lint: no check of that name; the checks are expect, palette, loops, tiles, stand, anchors, hurtbox",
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
        (
            json!({ "tiles": true }),
            "checks.tiles: needs its settings, an object with sets or wrap",
        ),
        (
            json!({ "stand": { "skip": [] } }),
            "checks.stand: needs ids or hang",
        ),
        (
            json!({ "tiles": { "sets": [{ "join": "x" }] } }),
            "checks.tiles.sets[0].ids: a set names its items",
        ),
        (
            json!({ "tiles": { "sets": [{ "ids": ["sprites.rock_*"], "join": "z" }] } }),
            "checks.tiles.sets[0].join: must be x, y or xy",
        ),
        (
            json!({ "tiles": { "sets": [{ "ids": ["sprites.rock_*"], "join": "x", "seam": 0 }] } }),
            "checks.tiles.sets[0].seam: must be a whole number of pixels, 1 or more",
        ),
        (
            json!({ "tiles": { "wrap": ["ridge"] } }),
            "checks.tiles.wrap: `ridge` is no <section>.<id>, a trailing * allowed",
        ),
        (
            json!({ "tiles": { "sets": [{ "ids": ["sprites.rock_*"], "join": "x", "seam": 2.5 }] } }),
            "checks.tiles.sets[0].seam: must be a whole number of pixels, 1 or more",
        ),
        (
            json!({ "tiles": { "wrap": ["animations.water*"] } }),
            "checks.tiles.wrap: `animations.water*` names no image; the checks read sprites, sheets and aseprite items",
        ),
        (
            json!({ "stand": { "ids": "sprites.barrel" } }),
            "checks.stand.ids: must be an array of <section>.<id>, a trailing * allowed",
        ),
        (
            json!({ "anchors": { "step": 0 } }),
            "checks.anchors.step: must be a number of pixels above 0",
        ),
        (
            json!({ "anchors": { "facings": 1 } }),
            "checks.anchors.facings: must be true or false",
        ),
        (
            json!({ "hurtbox": true }),
            "checks.hurtbox: needs its settings, an object with cover",
        ),
        (
            json!({ "hurtbox": { "fill": 0.5 } }),
            "checks.hurtbox: needs cover",
        ),
        (
            json!({ "hurtbox": { "cover": 1.5 } }),
            "checks.hurtbox.cover: must be a share from 0 to 1",
        ),
        (
            json!({ "hurtbox": { "box": "", "cover": 0.9 } }),
            "checks.hurtbox.box: must be a box's name",
        ),
    ] {
        assert_eq!(parse(Some(&value), &[]).unwrap_err(), error, "{value}");
    }
    // A skip that matches no item is refused when the checks run.
    let skipping = checks(&json!({ "loops": { "skip": ["sounds.gone*"] } }), &[]);
    let hum = sound("sounds.hum", -3.0, true, 1, vec![0.0, 0.1, 0.05]);
    assert_eq!(
        run(&skipping, &[], std::slice::from_ref(&hum)).unwrap_err(),
        "checks.loops.skip: `sounds.gone*` matches no item"
    );
    // So is an item list of `tiles` or `stand`.
    let items = [hum, sprite("sprites.barrel", Rgba::filled([4, 4], RED))];
    for (value, error) in [
        (
            json!({ "stand": { "ids": ["sprites.barrel"], "hang": ["sprites.gone"] } }),
            "checks.stand.hang: `sprites.gone` matches no item",
        ),
        (
            json!({ "tiles": { "sets": [{ "ids": ["sprites.b*", "sprites.gone"], "join": "x" }] } }),
            "checks.tiles.sets[0].ids: `sprites.gone` matches no item",
        ),
    ] {
        let named = checks(&value, &[]);
        assert_eq!(run(&named, &[], &items).unwrap_err(), error, "{value}");
    }
}

#[test]
fn a_check_left_out_runs_as_its_default() {
    let hum = || sound("sounds.hum", -3.0, true, 1, vec![0.0, 0.1, 0.05]);
    // No field: expect, loops and anchors; palette only with a palette;
    // tiles, stand and hurtbox only with their settings.
    let report = run(&Checks::default(), &[], &[hum()]).unwrap();
    assert_eq!(
        counts(&report),
        [("expect", 0, 0), ("loops", 1, 0), ("anchors", 0, 0)]
    );
    let red = strings(&["#c81e1e"]);
    let report = run(&Checks::default(), &red, &[hum()]).unwrap();
    assert_eq!(
        counts(&report),
        [
            ("expect", 0, 0),
            ("palette", 0, 0),
            ("loops", 1, 0),
            ("anchors", 0, 0)
        ]
    );
    // false turns one off; settings or true keep it on.
    let off = checks(
        &json!({ "loops": false, "palette": true, "anchors": false, "hurtbox": false }),
        &red,
    );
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
    assert_eq!(count(&report, "expect"), (1, 1));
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
            Rc::new(frame("walk_0", Rgba::filled([4, 4], RED))),
            Rc::new(frame("walk_1", Rgba::filled([4, 3], RED))),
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
    assert_eq!(count(&report, "expect"), (0, 4));
    assert_eq!(count(&report, "loops"), (0, 0));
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
    assert_eq!(count(&report, "palette"), (1, 2));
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
    assert_eq!(count(&report, "loops"), (2, 3));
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
    assert_eq!(count(&report, "loops"), (0, 0));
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
        [
            "anchors", "expect", "hurtbox", "loops", "palette", "stand", "tiles"
        ]
    );
    // A check that needs its settings takes false, never true.
    assert_eq!(
        schema["properties"]["tiles"]["oneOf"][0],
        json!({ "const": false })
    );
    let tiles = &schema["properties"]["tiles"]["oneOf"][1];
    assert_eq!(
        tiles["anyOf"],
        json!([{ "required": ["sets"] }, { "required": ["wrap"] }])
    );
    assert_eq!(
        tiles["properties"]["sets"]["items"]["required"],
        json!(["ids", "join"])
    );
    assert_eq!(
        schema["properties"]["hurtbox"]["oneOf"][1]["anyOf"],
        json!([{ "required": ["cover"] }])
    );
    assert!(
        schema["properties"]["loops"]["oneOf"][1]
            .get("anyOf")
            .is_none()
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

#[test]
fn a_tile_whose_seam_band_differs_from_its_sets_first_misses() {
    let first = Rgba::filled([8, 8], RED);
    // On the right seam band; only inside, and on the top row, which a set
    // joined on x leaves out.
    let mut seamed = first.clone();
    seamed.set(7, 3, BLUE);
    let mut inside = first.clone();
    inside.set(4, 4, BLUE);
    inside.set(2, 0, BLUE);
    // Alike, but for their normal maps.
    let flat = Rgba::filled([8, 8], [128, 128, 255, 255]);
    let mut tilted = flat.clone();
    tilted.set(0, 6, [200, 128, 200, 255]);
    let mapped = |id: &str, normal: Option<&Rgba>| {
        let mut frame = frame(id, first.clone());
        frame.normal = normal.map(|normal| Rc::new(normal.clone()));
        item(&format!("sprites.{id}"), frame)
    };
    // A strip whose first column holds 6 opaque pixels and its last 2, and
    // one whose last holds 3.
    let strip = |last: u32| {
        let mut image = block([6, 8], [0, 2, 1, 6]);
        for row in 8 - last..8 {
            image.set(5, row, RED);
        }
        image
    };
    let tiles = checks(
        &json!({ "tiles": {
            "sets": [
                { "ids": ["sprites.rock_*"], "join": "x" },
                { "ids": ["sprites.slab_*"], "join": "x" },
                { "ids": ["sprites.ledge_*"], "join": "y", "seam": 1.0 }
            ],
            "wrap": ["sprites.ridge_*"]
        } }),
        &[],
    );
    let items = [
        sprite("sprites.rock_0", first.clone()),
        sprite("sprites.rock_1", seamed),
        sprite("sprites.rock_2", inside.clone()),
        mapped("slab_0", Some(&flat)),
        mapped("slab_1", Some(&tilted)),
        mapped("slab_2", None),
        sprite("sprites.ledge_0", first.clone()),
        sprite("sprites.ledge_1", inside),
        sprite("sprites.ridge_0", strip(2)),
        sprite("sprites.ridge_1", strip(3)),
    ];
    let report = run(&tiles, &[], &items).unwrap();
    assert_eq!(count(&report, "tiles"), (5, 5));
    assert_eq!(
        report.misses,
        [
            "tiles sprites.rock_1: its x seam band differs from rock_0's in 1 pixel, the first at (7, 3) of rock_1",
            "tiles sprites.slab_1: its normal map's x seam band differs from slab_0's in 1 pixel, the first at (0, 6) of slab_1",
            "tiles sprites.slab_2: no normal map, where slab_0 has one, at slab_2",
            "tiles sprites.ledge_1: its y seam band differs from ledge_0's in 1 pixel, the first at (2, 0) of ledge_1",
            "tiles sprites.ridge_0: its first column holds 6 opaque pixels and its last 2, more than 3 apart, at ridge_0",
        ]
    );
}

#[test]
fn a_prop_floating_3_px_misses_stand() {
    // A 4 × 3 body in an 8 × 8 frame, `lift` px up from its bottom.
    let body = |lift: u32| block([8, 8], [2, 5 - lift, 4, 3]);
    let anchored = |key: &str, at: [f32; 2]| {
        let mut frame = frame(key.split_once('.').unwrap().1, body(0));
        frame.anchor = Some(at);
        item(key, frame)
    };
    let stand = checks(
        &json!({ "stand": {
            "ids": ["sprites.crate", "sprites.barrel", "sprites.keg", "sprites.post", "sprites.sign", "sprites.stake"],
            "hang": ["sprites.lamp", "sprites.vine"]
        } }),
        &[],
    );
    let items = [
        sprite("sprites.crate", body(0)),
        sprite("sprites.barrel", body(2)),
        sprite("sprites.keg", body(3)),
        // Its foot spans x 2 to 6 and ends at row 8.
        anchored("sprites.post", [4.0, 8.0]),
        anchored("sprites.sign", [7.0, 8.0]),
        anchored("sprites.stake", [4.0, 5.0]),
        // Hung: a top 2 px down holds, 3 px misses.
        sprite("sprites.lamp", block([8, 8], [2, 2, 4, 3])),
        sprite("sprites.vine", block([8, 8], [2, 3, 4, 3])),
    ];
    let report = run(&stand, &[], &items).unwrap();
    assert_eq!(count(&report, "stand"), (4, 4));
    assert_eq!(
        report.misses,
        [
            "stand sprites.keg: its foot ends 3 px over its frame's bottom, past 2, at keg",
            "stand sprites.sign: its foot, x 2 to 6, leaves its anchor's x, 7, at sign",
            "stand sprites.stake: its foot ends 3 px under its anchor, past 2, at stake",
            "stand sprites.vine: its top starts 3 px under its frame's top, past 2, at vine",
        ]
    );
}

#[test]
fn a_point_jumping_past_step_or_off_its_mirror_misses() {
    // Clips of 24 × 8 opaque frames, a `hand` point at each x.
    let step = geometry::STEP as f32;
    let moving = |id: &str, looping: bool, xs: &[f32]| {
        let frames = (xs.iter().enumerate())
            .map(|(at, x)| {
                let mut frame = frame(&format!("{id}_{at}"), Rgba::filled([24, 8], RED));
                frame.points.insert("hand".to_owned(), [*x, 4.0]);
                frame
            })
            .collect();
        Subject {
            key: format!("animations.{id}"),
            clips: vec![marked_clip(id, looping, frames)],
            ..Subject::default()
        }
    };
    // Its anchor about the frame's middle, its staff about its anchor.
    let facing = |key: &str, anchor: [f32; 2], staff: [f32; 2]| {
        let mut frame = frame(key.split_once('.').unwrap().1, Rgba::filled([16, 16], RED));
        frame.anchor = Some(anchor);
        frame.points.insert("staff".to_owned(), staff);
        item(key, frame)
    };
    // A point near a 2 × 2 block: off it, or 1 px from it.
    let orb = |key: &str, glow: [f32; 2]| {
        let mut frame = frame(key.split_once('.').unwrap().1, block([8, 8], [0, 0, 2, 2]));
        frame.points.insert("glow".to_owned(), glow);
        item(key, frame)
    };
    let items = [
        moving("jump", false, &[2.0, 2.0 + step, 3.0 + 2.0 * step]),
        moving("sway", true, &[2.0, 2.0 + step, 6.0]),
        // A clip's frame with its point off its art, 6 px past its edge.
        moving("spin", false, &[30.0]),
        facing("sprites.hero", [6.0, 16.0], [12.0, 4.0]),
        facing("sprites.hero_left", [10.0, 16.0], [4.0, 4.0]),
        facing("sprites.mage", [6.0, 16.0], [12.0, 4.0]),
        facing("sprites.mage_left", [12.0, 16.0], [6.0, 4.0]),
        orb("sprites.orb", [6.0, 6.0]),
        orb("sprites.orb_lit", [3.0, 2.0]),
    ];
    let report = run(&Checks::default(), &[], &items).unwrap();
    assert_eq!(count(&report, "anchors"), (5, 4));
    assert_eq!(
        report.misses,
        [
            "anchors animations.jump: point `hand` moves 9 px from frame 1 to frame 2, past 8, in jump",
            "anchors animations.spin: point `hand` at (30, 4) has no opaque pixel within 1 px, at spin_0",
            "anchors sprites.mage_left: its anchor at (12, 16) lies 2 px from mage's mirrored, (10, 16), at mage_left",
            "anchors sprites.orb: point `glow` at (6, 6) has no opaque pixel within 1 px, at orb",
        ]
    );
    // A step the family sets lets the jump through.
    let wide = checks(&json!({ "anchors": { "step": 9 } }), &[]);
    assert_eq!(count(&run(&wide, &[], &items).unwrap(), "anchors"), (6, 3));
}

#[test]
fn a_box_holding_four_fifths_of_the_body_misses_hurtbox() {
    // A 4 × 5 body, 20 pixels, in a 10 × 10 frame.
    let boxed = |key: &str, at: [f32; 4]| {
        let mut frame = frame(
            key.split_once('.').unwrap().1,
            block([10, 10], [2, 2, 4, 5]),
        );
        frame.boxes.insert("hurt".to_owned(), at);
        item(key, frame)
    };
    let items = [
        boxed("sprites.troll", [2.0, 2.0, 4.0, 4.0]),
        boxed("sprites.ogre", [2.0, 2.0, 4.0, 5.0]),
        boxed("sprites.imp", [0.0, 0.0, 10.0, 10.0]),
        // Half of it past the frame's edge, which holds no pixels to judge.
        boxed("sprites.wyrm", [2.0, 2.0, 16.0, 5.0]),
        sprite("sprites.rat", block([10, 10], [2, 2, 4, 5])),
    ];
    // No cover fits every body: the family sets its own.
    let tight = checks(&json!({ "hurtbox": { "cover": 0.9 } }), &[]);
    let report = run(&tight, &[], &items).unwrap();
    assert_eq!(count(&report, "hurtbox"), (2, 2));
    assert_eq!(
        report.misses,
        [
            "hurtbox sprites.troll: box `hurt` holds 0.80 of its opaque pixels, under 0.9, at troll",
            "hurtbox sprites.imp: box `hurt` is 0.20 opaque, under 0.5, at imp",
        ]
    );
    // Settings move the shares.
    let loose = checks(&json!({ "hurtbox": { "cover": 0.8, "fill": 0.2 } }), &[]);
    assert_eq!(count(&run(&loose, &[], &items).unwrap(), "hurtbox"), (4, 0));
}

/// Example 03's locked walker, read in place through its manifest: each
/// frame cut from its file with its slices' marks, and its clips.
fn walker() -> Subject {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/03_fixtures/assets");
    let manifest = ResolvedManifest::load(assets.join("manifest.json")).unwrap();
    let file =
        crate::review::strip(&std::fs::read(assets.join("sprites/hand/walker.aseprite")).unwrap())
            .unwrap();
    let mut frames = Vec::new();
    while let Some(sprite) = manifest
        .sprites
        .get(&format!("hand_walker_{}", frames.len()))
    {
        let mut frame = frame(
            &format!("hand_walker_{}", frames.len()),
            crate::review::crop(&file, sprite.rect).unwrap(),
        );
        frame.anchor = sprite.anchor;
        frame.points.clone_from(&sprite.points);
        frame.boxes.clone_from(&sprite.boxes);
        frames.push(Rc::new(frame));
    }
    let clips = (manifest.clips.iter())
        .filter(|(id, _)| id.starts_with("hand_walker_"))
        .map(|(id, clip)| ClipSubject {
            id: id.clone(),
            looping: clip.looping,
            frames: (clip.frames.iter())
                .map(|(sprite, ms)| {
                    let at = frames.iter().find(|frame| frame.id == *sprite).cloned();
                    (sprite.clone(), *ms, at)
                })
                .collect(),
        })
        .collect();
    Subject {
        key: "aseprite.hand_walker".to_owned(),
        frames,
        clips,
        ..Subject::default()
    }
}

#[test]
fn the_fixtures_walker_holds_its_marks_over_its_eight_facings_and_its_hurt_box() {
    let walker = walker();
    assert_eq!((walker.frames.len(), walker.clips.len()), (64, 16));
    // Its slices: the anchor at its feet; `hurt` and `head` a point and a
    // box each.
    let first = &walker.frames[0];
    assert_eq!(first.anchor, Some([24.0, 60.0]));
    assert_eq!(first.points.keys().collect::<Vec<_>>(), ["head", "hurt"]);
    assert_eq!(first.boxes["hurt"], [14.0, 12.0, 20.0, 48.0]);
    // Its hood, arms and shadow leave its hurt box 0.77 of its opaque
    // pixels at the least (frame 37).
    let facings = checks(
        &json!({ "anchors": { "facings": true }, "hurtbox": { "cover": 0.75 } }),
        &[],
    );
    let report = run(&facings, &[], &[walker]).unwrap();
    assert_eq!(report.misses, Vec::<String>::new());
    assert_eq!(count(&report, "anchors"), (1, 0));
    assert_eq!(count(&report, "hurtbox"), (1, 0));
}
