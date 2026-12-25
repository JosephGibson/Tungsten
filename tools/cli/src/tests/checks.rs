//! The checks' format, each check on items made here and on example 03's
//! walker and iso sprites read in place, and the report.

use std::path::Path;
use std::rc::Rc;

use serde_json::json;
use tungsten_core::Orientation;
use tungsten_core::assets::{AnchorExpect, ClipExpect, Durations, Expect, ResolvedManifest};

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

/// The checks on `subjects`, the family having no scene.
fn run(checks: &Checks, palette: &[String], subjects: &[Subject]) -> Result<Report, String> {
    super::run(checks, palette, 1, subjects, &[])
}

/// The checks on `subjects` of art at `texels` pixels a world px, the
/// family having no palette and no scene.
fn run_at(checks: &Checks, texels: u32, subjects: &[Subject]) -> Result<Report, String> {
    super::run(checks, &[], texels, subjects, &[])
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
        emissive: None,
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
            "checks.lint: no check of that name; the checks are expect, palette, loops, tiles, stand, anchors, hurtbox, lit, overlay, seams",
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
        (
            json!({ "lit": true }),
            "checks.lit: needs its settings, an object with ambient and light",
        ),
        (
            json!({ "lit": { "ambient": [0.2, 0.2, 0.2] } }),
            "checks.lit: needs ambient and light",
        ),
        (
            json!({ "lit": { "ambient": [0.2, 0.2], "light": { "intensity": 1, "radius": 64, "at": [0, 0] } } }),
            "checks.lit.ambient: must be [r, g, b], each linear, 0 or more",
        ),
        (
            json!({ "lit": { "ambient": [0.2, 0.2, 0.2], "light": { "intensity": 1, "radius": 64 } } }),
            "checks.lit.light: needs at",
        ),
        (
            json!({ "lit": { "ambient": [0.2, 0.2, 0.2], "light": { "intensity": 1, "radius": 0, "at": [0, 0] } } }),
            "checks.lit.light.radius: must be a number of pixels above 0",
        ),
        (
            json!({ "lit": { "ambient": [0.2, 0.2, 0.2], "light": { "intensity": 1, "radius": 64, "at": [0, 0], "z": 3 } } }),
            "checks.lit.light.z: no field of that name; a light takes color, intensity, radius, at",
        ),
        (
            json!({ "lit": { "ambient": [0.2, 0.2, 0.2], "light": { "intensity": 1, "radius": 64, "at": [0, 0] }, "clip": 2 } }),
            "checks.lit.clip: must be a share from 0 to 1",
        ),
        (
            json!({ "lit": { "ambient": [0.2, 0.2, 0.2], "light": { "intensity": 1, "radius": 64, "at": [0, 0] }, "orientation": "diagonal" } }),
            "checks.lit.orientation: must be orthogonal or isometric, not \"diagonal\"",
        ),
        (
            json!({ "lit": { "ambient": [0.2, 0.2, 0.2], "light": { "intensity": 1, "radius": 64, "at": [0, 0] }, "orientation": 2 } }),
            "checks.lit.orientation: must be orthogonal or isometric, not 2",
        ),
        (
            json!({ "overlay": { "ids": ["sprites.edge"], "over": "#0e0e0e" } }),
            "checks.overlay: needs ids, over and most",
        ),
        (
            json!({ "overlay": { "ids": ["sprites.edge"], "over": "#0e0e0", "most": 32 } }),
            "checks.overlay.over: must be a colour, #rrggbb",
        ),
        (
            json!({ "overlay": { "ids": ["sprites.edge"], "over": "#0e0e0e", "most": 256 } }),
            "checks.overlay.most: must be a whole number of sRGB levels from 0 to 255",
        ),
        (
            json!({ "overlay": { "ids": ["sounds.hurt"], "over": "#0e0e0e", "most": 32 } }),
            "checks.overlay.ids: `sounds.hurt` names no image; the checks read sprites, sheets and aseprite items",
        ),
        (
            json!({ "seams": true }),
            "checks.seams: needs its settings, an object with scenes",
        ),
        (
            json!({ "seams": { "scenes": "hud" } }),
            "checks.seams.scenes: must be an array of the family's scene names",
        ),
        (
            json!({ "seams": { "scenes": ["hud"], "least": 1 } }),
            "checks.seams.least: must be a whole number of pixels, 2 or more",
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
        (
            json!({ "overlay": { "ids": ["sprites.gone"], "over": "#000000", "most": 32 } }),
            "checks.overlay.ids: `sprites.gone` matches no item",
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

/// A sheet of three frames anchored at `anchors`, its block `expect`'s
/// anchor alone.
fn anchored(id: &str, expect: AnchorExpect, anchors: [Option<[f32; 2]>; 3]) -> Subject {
    let mut block = Expect::default();
    block.anchor = Some(expect);
    let frames = (anchors.into_iter().enumerate()).map(|(at, anchor)| {
        Rc::new(Frame {
            anchor,
            ..frame(&format!("{id}_{at}"), Rgba::filled([4, 4], RED))
        })
    });
    Subject {
        key: format!("sheets.{id}"),
        expect: Some(block),
        frames: frames.collect(),
        ..Subject::default()
    }
}

#[test]
fn expect_holds_an_anchor_by_its_flag_and_by_its_point() {
    let at = Some([2.0, 3.0]);
    let low = Some([2.0, 3.5]);
    let items = [
        anchored("held", AnchorExpect::Held(true), [at, low, at]),
        anchored("bare", AnchorExpect::Held(false), [None; 3]),
        anchored("still", AnchorExpect::At([2.0, 3.0]), [at; 3]),
        anchored("lost", AnchorExpect::Held(true), [at, None, None]),
        anchored("found", AnchorExpect::Held(false), [None, None, low]),
        anchored("low", AnchorExpect::At([2.0, 3.0]), [at, low, None]),
        anchored("gone", AnchorExpect::At([2.0, 3.0]), [at, at, None]),
        // Its file not read: nothing to hold.
        Subject {
            frames: Vec::new(),
            ..anchored("unread", AnchorExpect::Held(true), [None; 3])
        },
    ];
    let report = run(&Checks::default(), &[], &items).unwrap();
    assert_eq!(count(&report, "expect"), (3, 4));
    assert_eq!(
        report.misses,
        [
            "expect sheets.lost: no anchor at lost_1, and 1 more",
            "expect sheets.found: anchor [2, 3.5], not none, at found_2",
            "expect sheets.low: anchor [2, 3.5], not [2, 3], at low_1, and 1 more",
            "expect sheets.gone: no anchor, not [2, 3], at gone_2",
        ]
    );
}

#[test]
fn expect_holds_the_sprites_a_clip_plays() {
    let image = Rgba::filled([2, 2], RED);
    let playing = |sprites: &[&str]| {
        let mut block = ClipExpect::default();
        block.sprites = strings(sprites);
        block
    };
    // Each block names its sprites alone.
    let animation = |id: &str, sprites: &[&str]| {
        let mut block = Expect::default();
        block.clip = playing(sprites);
        Subject {
            key: format!("animations.{id}"),
            expect: Some(block),
            clips: vec![clip(id, false, &[&image, &image])],
            ..Subject::default()
        }
    };
    let mut tags = Expect::default();
    for tag in ["run", "hop"] {
        let block = playing(&["hero_run_0", "hero_run_1"]);
        tags.clips.insert(tag.to_owned(), block);
    }
    let hero = Subject {
        key: "aseprite.hero".to_owned(),
        expect: Some(tags),
        clips: vec![
            clip("hero_hop", false, &[&image, &image]),
            clip("hero_run", false, &[&image, &image]),
        ],
        ..Subject::default()
    };
    let items = [
        animation("walk", &["walk_0", "walk_1"]),
        animation("turn", &["turn_1", "turn_0"]),
        animation("trot", &["trot_0", "trot_0"]),
        animation("long", &["long_0"]),
        animation("short", &["short_0", "short_1", "short_2"]),
        hero,
    ];
    let report = run(&Checks::default(), &[], &items).unwrap();
    assert_eq!(count(&report, "expect"), (1, 5));
    assert_eq!(
        report.misses,
        [
            "expect animations.turn: turn: frame 0 plays turn_0, not turn_1",
            "expect animations.trot: trot: frame 1 plays trot_1, not trot_0",
            "expect animations.long: long: frame 1 plays long_1, not nothing",
            "expect animations.short: short: frame 2 plays nothing, not short_2",
            "expect aseprite.hero: hero_hop: frame 0 plays hero_hop_0, not hero_run_0",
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
        images: Vec::new(),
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
            "anchors", "expect", "hurtbox", "lit", "loops", "overlay", "palette", "seams", "stand",
            "tiles"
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
    // Settings needed together are required together.
    assert_eq!(
        schema["properties"]["lit"]["oneOf"][1]["anyOf"],
        json!([{ "required": ["ambient", "light"] }])
    );
    assert_eq!(
        schema["properties"]["lit"]["oneOf"][1]["properties"]["light"]["required"],
        json!(["intensity", "radius", "at"])
    );
    assert_eq!(
        schema["properties"]["lit"]["oneOf"][1]["properties"]["orientation"]["enum"],
        json!(["orthogonal", "isometric"])
    );
    assert_eq!(
        schema["properties"]["overlay"]["oneOf"][1]["anyOf"],
        json!([{ "required": ["ids", "over", "most"] }])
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
fn texels_a_foot_5_texels_under_its_anchor_stands_at_three_and_misses_at_one() {
    let anchored = |key: &str, image: Rgba, at: [f32; 2]| {
        let mut frame = frame(key.split_once('.').unwrap().1, image);
        frame.anchor = Some(at);
        item(key, frame)
    };
    // A body down to row 20, anchored 5 rows over its foot's end.
    let post = anchored(
        "sprites.post",
        block([24, 24], [6, 2, 12, 18]),
        [12.0, 15.0],
    );
    // A wide body on a toe 2 rows tall, x 6 to 8, the anchor over the body.
    let mut toe = block([24, 24], [6, 2, 12, 16]);
    for (x, y) in [(6, 18), (7, 18), (6, 19), (7, 19)] {
        toe.set(x, y, RED);
    }
    let toe = anchored("sprites.toe", toe, [12.0, 20.0]);
    let stand = checks(&json!({ "stand": { "ids": ["sprites.*"] } }), &[]);
    let items = [post, toe];
    let one = run_at(&stand, 1, &items).unwrap();
    assert_eq!(
        one.misses,
        [
            "stand sprites.post: its foot ends 5 px under its anchor, past 2, at post",
            "stand sprites.toe: its foot, x 6 to 8, leaves its anchor's x, 12, at toe",
        ]
    );
    // At three texels a px the gap is 6 and the foot's band 6 rows tall.
    let three = run_at(&stand, 3, &items).unwrap();
    assert_eq!(three.misses, Vec::<String>::new());
    assert_eq!(count(&three, "stand"), (2, 0));
}

#[test]
fn texels_a_20_texel_jump_passes_anchors_at_three_and_misses_at_one() {
    let frames = [2.0, 22.0].map(|x| {
        let mut frame = frame(&format!("swing_{x}"), Rgba::filled([32, 8], RED));
        frame.points.insert("hand".to_owned(), [x, 4.0]);
        frame
    });
    let swing = Subject {
        key: "animations.swing".to_owned(),
        clips: vec![marked_clip("swing", false, frames.to_vec())],
        ..Subject::default()
    };
    // A point 2 px off its art.
    let mut orb = frame("orb", block([8, 8], [0, 0, 2, 2]));
    orb.points.insert("glow".to_owned(), [4.0, 1.0]);
    let items = [swing, item("sprites.orb", orb)];
    let one = run_at(&Checks::default(), 1, &items).unwrap();
    assert_eq!(
        one.misses,
        [
            "anchors animations.swing: point `hand` moves 20 px from frame 0 to frame 1, past 8, in swing",
            "anchors sprites.orb: point `glow` at (4, 1) has no opaque pixel within 1 px, at orb",
        ]
    );
    // At three texels a px the step is 24 and the nearness 3.
    let three = run_at(&Checks::default(), 3, &items).unwrap();
    assert_eq!(three.misses, Vec::<String>::new());
    assert_eq!(count(&three, "anchors"), (2, 0));
}

#[test]
fn texels_lit_on_a_frame_upscaled_three_times_at_three_reads_the_originals_shares_at_one() {
    // A grey, flat frame under no ambient and a strong light at its left
    // edge's middle, 2 world px across: what it reaches clips, the rest
    // stays dark, a quarter and three quarters of a row 8 px long.
    let lit = |share: Value| {
        let mut settings = json!({
            "ambient": [0, 0, 0],
            "light": { "intensity": 10000, "radius": 2, "at": [-4, 0] }
        });
        settings
            .as_object_mut()
            .unwrap()
            .extend(share.as_object().unwrap().clone());
        checks(&json!({ "lit": settings }), &[])
    };
    let lamp = |size: [u32; 2]| {
        let mut frame = frame("lamp", Rgba::filled(size, [128, 128, 128, 255]));
        frame.normal = Some(Rc::new(Rgba::filled(size, [128, 128, 255, 255])));
        item("sprites.lamp", frame)
    };
    for (share, miss) in [
        (
            json!({ "clip": 0.1 }),
            "lit sprites.lamp: 0.25 of its opaque pixels reach 255 in a channel, over 0.1, at lamp",
        ),
        (
            json!({ "dark": 0.5 }),
            "lit sprites.lamp: 0.75 of its opaque pixels stay under 0.02 luminance, over 0.5, at lamp",
        ),
    ] {
        let lit = lit(share);
        assert_eq!(run_at(&lit, 1, &[lamp([8, 1])]).unwrap().misses, [miss]);
        assert_eq!(run_at(&lit, 3, &[lamp([24, 3])]).unwrap().misses, [miss]);
        // Read at one, the 3x frame's light reaches a twelfth of it.
        assert_ne!(run_at(&lit, 1, &[lamp([24, 3])]).unwrap().misses, [miss]);
    }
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

/// A `size` image of `pixel`, with `pixels` set at their places.
fn painted(size: [u32; 2], pixel: [u8; 4], pixels: &[([u32; 2], [u8; 4])]) -> Rgba {
    let mut image = Rgba::filled(size, pixel);
    for ([x, y], pixel) in pixels {
        image.set(*x, *y, *pixel);
    }
    image
}

#[test]
fn the_cpu_light_matches_the_shaders_formula_on_hand_worked_pixels() {
    // A 7×3 frame, the light over its middle, pixel (3, 1)'s centre:
    // ambient 0.1, colour (1, 0.5, 0.25) at intensity 2, radius 6, so a
    // pixel 3 px off takes falloff 0.5 and `l` = normalize(±3, 0, 3).
    let lit = light::Lit {
        ambient: [0.1; 3],
        light: light::Light {
            color: [1.0, 0.5, 0.25],
            intensity: 2.0,
            radius: 6.0,
            at: [0.0, 0.0],
        },
        orientation: Orientation::Orthogonal,
        clip: None,
        dark: None,
    };
    const GREY: [u8; 4] = [128, 128, 128, 255];
    const FLAT: [u8; 4] = [128, 128, 255, 255];
    const WEST: [u8; 4] = [0, 128, 128, 255];
    const DOWN: [u8; 4] = [128, 255, 128, 255];
    let image = painted(
        [7, 3],
        GREY,
        &[
            ([3, 1], [255; 4]),
            ([5, 1], [255, 0, 0, 255]),
            ([1, 1], [0, 0, 0, 255]),
        ],
    );
    let normal = painted(
        [7, 3],
        FLAT,
        &[
            ([0, 1], WEST),
            ([6, 1], WEST),
            ([3, 0], DOWN),
            ([3, 2], DOWN),
        ],
    );
    let mut frame = frame("lamp", image);
    frame.emissive = Some(Rc::new(painted(
        [7, 3],
        CLEAR,
        &[([1, 1], [200, 100, 0, 64])],
    )));
    let rgb = light::light(&frame, &normal, &lit);
    for ([x, y], want) in [
        // Under the light, white and flat: 0.1 + 2 × (1, 0.5, 0.25) × n·l,
        // the map's 128s making n (0.0039, 0.0039, 0.99998), n·l 0.999985.
        ([3, 1], [2.099_969_243, 1.099_984_622, 0.599_992_311]),
        // West of it, its map facing west, away: the ambient alone, the
        // grey's 0.215861 linear times 0.1.
        ([0, 1], [0.021_586_050; 3]),
        // East of it, facing west, toward it: n·l 0.709869, falloff² 0.25.
        ([6, 1], [0.098_202_371, 0.059_894_210, 0.040_740_130]),
        // 2 px east, red and flat: n·l 0.829862, falloff 2/3.
        ([5, 1], [0.837_655_322, 0.0, 0.0]),
        // Above it, its map facing down, y running down, toward it: n·l
        // 0.319943, falloff 5/6.
        ([3, 0], [0.117_507_013, 0.069_546_531, 0.045_566_291]),
        // Below it, facing down, away: the ambient alone.
        ([3, 2], [0.021_586_050; 3]),
        // Black, its glow (200, 100, 0) at alpha 64 premultiplied and cut
        // to (50, 25, 0), as the loader holds it, added unlit.
        ([1, 1], [0.196_078_431, 0.098_039_216, 0.0]),
    ] {
        let got = rgb[(y * 7 + x) as usize].rgb();
        assert!(
            got.iter()
                .zip(want)
                .all(|(got, want)| (got - want).abs() < 1e-6),
            "({x}, {y}): {got:?}, not {want:?}"
        );
    }
}

#[test]
fn the_cpu_light_matches_the_isometric_views_formula_on_hand_worked_pixels() {
    // A 15×11 frame, the light over its middle, pixel (7, 5)'s centre, as
    // above: ambient 0.1, colour (1, 0.5, 0.25) at intensity 2, radius 6,
    // which that view draws √2 times as long, 8.485, half of it, 4.243, the
    // light's height.
    let lit = light::Lit {
        ambient: [0.1; 3],
        light: light::Light {
            color: [1.0, 0.5, 0.25],
            intensity: 2.0,
            radius: 6.0,
            at: [0.0, 0.0],
        },
        orientation: Orientation::Isometric,
        clip: None,
        dark: None,
    };
    let image = painted([15, 11], [128, 128, 128, 255], &[([7, 5], [255; 4])]);
    let normal = painted(
        [15, 11],
        [128, 128, 255, 255],
        &[([4, 3], [200, 90, 220, 255])],
    );
    let rgb = light::light(&frame("lamp", image), &normal, &lit);
    let at = |[x, y]: [u32; 2]| rgb[(y * 15 + x) as usize].rgb();
    for (pixel, want) in [
        // At its very centre, from straight above: n·l the map's 0.999985.
        ([7, 5], [2.099_969_243, 1.099_984_622, 0.599_992_311]),
        // 2 px above it, 4 on the ground: n·l 0.730286, falloff 0.528595.
        ([7, 3], [0.109_679_360, 0.065_632_705, 0.043_609_378]),
        // 3 px beside it and 2 above, its map tilted: 5 on the ground, `l`
        // along (3, 2), its own direction, at that length: n·l 0.729407,
        // where (3, 4) would give 0.568567; falloff 0.410744.
        ([4, 3], [0.074_713_141, 0.048_149_595, 0.034_867_823]),
        // 7 px beside it, past the radius the ground has: still lit.
        ([0, 5], [0.028_486_561, 0.025_036_306, 0.023_311_178]),
        // 5 px above it, inside that radius: 10 on the ground, unlit.
        ([7, 0], [0.021_586_050; 3]),
    ] {
        let got = at(pixel);
        assert!(
            got.iter()
                .zip(want)
                .all(|(got, want)| (got - want).abs() < 1e-6),
            "{pixel:?}: {got:?}, not {want:?}"
        );
    }
    // What one 2 px above it takes, one twice as far beside it takes.
    let (above, beside) = (at([7, 3]), at([3, 5]));
    assert!(
        above.iter().zip(beside).all(|(a, b)| (a - b).abs() < 1e-12),
        "{above:?}, {beside:?}"
    );
}

#[test]
fn lit_without_an_orientation_lights_each_pixel_as_it_did_before_it_took_one() {
    // A frame whose every pixel differs in colour, map and glow, lit off
    // its middle, partly out of reach.
    let level = |x: u32, y: u32, by: u32| ((x * 37 + y * 91 + by * 53) % 256) as u8;
    let varied = |by: u32| {
        let mut image = Rgba::filled([24, 18], CLEAR);
        for y in 0..18 {
            for x in 0..24 {
                let pixel = [0, 1, 2, 3].map(|c| level(x, y, by + c));
                image.set(x, y, pixel);
            }
        }
        image
    };
    let normal = varied(5);
    let mut frame = frame("lamp", varied(0));
    frame.emissive = Some(Rc::new(varied(9)));
    let settings = json!({
        "ambient": [0.14, 0.16, 0.28],
        "light": { "color": [0.72, 0.86, 1.0], "intensity": 1.6, "radius": 9.5, "at": [3, -2.25] }
    });
    let mut named = settings.clone();
    named["orientation"] = json!("orthogonal");
    let read = |settings: &Value| light::Lit::read(settings.as_object().unwrap()).unwrap();
    let lit = read(&settings);
    assert_eq!(lit, read(&named));
    // The sum as `lit` had it, to the bit.
    let mut before = Vec::new();
    for y in 0..18 {
        for x in 0..24 {
            let texel = frame.image.get(x, y);
            let albedo = [0, 1, 2].map(|c| light::decode(texel[c]));
            let map = normal.get(x, y);
            let n = light::unit([0, 1, 2].map(|c| f64::from(map[c]) / 255.0 * 2.0 - 1.0));
            let mut rgb = [0, 1, 2].map(|c| albedo[c] * lit.ambient[c]);
            let to = [15.0 - (f64::from(x) + 0.5), 6.75 - (f64::from(y) + 0.5)];
            let falloff = (1.0 - to[0].hypot(to[1]) / 9.5).clamp(0.0, 1.0);
            if falloff > 0.0 {
                let l = light::unit([to[0], to[1], 9.5 * 0.5]);
                let n_dot_l = (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]).max(0.0);
                let term = n_dot_l * falloff * falloff;
                let strength = lit.light.color.map(|channel| channel * 1.6);
                rgb = [0, 1, 2].map(|c| rgb[c] + albedo[c] * strength[c] * term);
            }
            before.push(rgb);
        }
    }
    let now: Vec<[f64; 3]> = (light::light(&frame, &normal, &lit).iter())
        .map(|lighted| lighted.surface)
        .collect();
    assert_eq!(now, before);
}

#[test]
fn under_the_isometric_view_a_light_reaches_farther_beside_it_than_above() {
    // A grey, flat 8×2 frame, no ambient and a strong light of radius 2 at
    // its middle. On ground drawn as it is, the two pixels each side of the
    // middle lie in reach: 8 of 16. Under the isometric view, three do, the
    // third 2.69 off of 2.83: 12.
    let mut frame = frame("lamp", Rgba::filled([8, 2], [128, 128, 128, 255]));
    frame.normal = Some(Rc::new(Rgba::filled([8, 2], [128, 128, 255, 255])));
    let lamp = item("sprites.lamp", frame);
    let (bright, unlit) = ("reach 255 in a channel", "stay under 0.02 luminance");
    for (orientation, setting, share) in [
        (
            "orthogonal",
            "clip",
            format!("0.50 of its opaque pixels {bright}"),
        ),
        (
            "orthogonal",
            "dark",
            format!("0.50 of its opaque pixels {unlit}"),
        ),
        (
            "isometric",
            "clip",
            format!("0.75 of its opaque pixels {bright}"),
        ),
        (
            "isometric",
            "dark",
            format!("0.25 of its opaque pixels {unlit}"),
        ),
    ] {
        let mut settings = json!({
            "ambient": [0, 0, 0],
            "light": { "intensity": 10000, "radius": 2, "at": [0, 0] },
            "orientation": orientation
        });
        settings[setting] = json!(0.1);
        let lit = checks(&json!({ "lit": settings }), &[]);
        assert_eq!(
            run(&lit, &[], std::slice::from_ref(&lamp)).unwrap().misses,
            [format!("lit sprites.lamp: {share}, over 0.1, at lamp")]
        );
    }
}

#[test]
fn a_near_white_albedo_under_a_light_of_intensity_1_6_misses_clip() {
    // 03's crypt's light, warm at 1.6 over 160 px, here over each frame's
    // middle, under 01's indoor ambient.
    let lit = checks(
        &json!({ "lit": {
            "ambient": [0.22, 0.205, 0.235],
            "light": { "color": [1.0, 0.78, 0.5], "intensity": 1.6, "radius": 160, "at": [0, 0] },
            "clip": 0.05
        } }),
        &[],
    );
    let flat = Rc::new(Rgba::filled([16, 16], [128, 128, 255, 255]));
    let mut items = Vec::new();
    for (key, level) in [("sprites.plaster", 250), ("sprites.stone", 150)] {
        let mut frame = frame(
            key.split_once('.').unwrap().1,
            Rgba::filled([16, 16], [level, level, level, 255]),
        );
        frame.normal = Some(Rc::clone(&flat));
        items.push(item(key, frame));
    }
    // An item with no normal map is not lit.
    items.push(sprite(
        "sprites.sign",
        Rgba::filled([4, 4], [250, 250, 250, 255]),
    ));
    let report = run(&lit, &[], &items).unwrap();
    assert_eq!(
        report.misses,
        [
            "lit sprites.plaster: 1.00 of its opaque pixels reach 255 in a channel, over 0.05, at plaster"
        ]
    );
    assert_eq!(count(&report, "lit"), (1, 1));
    // The page shows each lit item's frame.
    let captions: Vec<&str> = (report.images.iter())
        .map(|image| image.caption.as_str())
        .collect();
    assert_eq!(captions, ["lit plaster", "lit stone"]);
    // Its middle clipped in red and green, the warm light's blue at half.
    assert_eq!(report.images[0].image.get(8, 8), [255, 255, 253, 255]);
    // With neither share, `lit` shows the lit frames and judges nothing.
    let shown = checks(
        &json!({ "lit": {
            "ambient": [0.22, 0.205, 0.235],
            "light": { "color": [1.0, 0.78, 0.5], "intensity": 1.6, "radius": 160, "at": [0, 0] }
        } }),
        &[],
    );
    let report = run(&shown, &[], &items).unwrap();
    assert_eq!((count(&report, "lit"), report.images.len()), ((0, 0), 2));
}

#[test]
fn the_first_hurt_edge_misses_overlay_and_the_accepted_one_passes() {
    // e01sfx's hurt edge over the dark, red 14: its first cut, the red that
    // at alpha 72 lifts 14 to 59 in linear light where the sheet's sRGB
    // blend showed 40, read heavy; the accepted edge lifts it to about 36.
    // A family holding its veils to 32 levels over that dark.
    let edge = |alpha: u8| Rgba::filled([8, 4], [106, 0, 0, alpha]);
    let items = [
        sprite("sprites.edge_first", edge(72)),
        sprite("sprites.edge", edge(24)),
        sprite("sprites.spark", Rgba::filled([2, 2], [255; 4])),
    ];
    let overlay = checks(
        &json!({ "overlay": { "ids": ["sprites.edge*"], "over": "#0e0e0e", "most": 32 } }),
        &[],
    );
    let report = run(&overlay, &[], &items).unwrap();
    assert_eq!(
        report.misses,
        [
            "overlay sprites.edge_first: it lifts red 14 to 59 in linear light, 45 levels, past 32, at (0, 0) of edge_first"
        ]
    );
    assert_eq!(count(&report, "overlay"), (1, 1));
    // Each frame on the page in linear light and in sRGB, side by side.
    let levels: Vec<(&str, [u8; 4])> = (report.images.iter())
        .map(|image| (image.caption.as_str(), image.image.get(0, 0)))
        .collect();
    assert_eq!(
        levels,
        [
            (
                "overlay edge_first, in linear light, as the game blends it",
                [59, 10, 10, 255]
            ),
            (
                "overlay edge_first, in sRGB, as a sheet blends it",
                [40, 10, 10, 255]
            ),
            (
                "overlay edge, in linear light, as the game blends it",
                [36, 13, 13, 255]
            ),
            (
                "overlay edge, in sRGB, as a sheet blends it",
                [23, 13, 13, 255]
            ),
        ]
    );
}

/// The template check's crate (`scripts/template-check.sh`'s `crate`, its
/// lid shut) on a 40×32 still of night blue: planks with seam rows between
/// them every fifth row, iron at its sides and corners.
fn crate_still() -> Rgba {
    const IRON: [u8; 4] = [0x2b, 0x21, 0x18, 255];
    const SEAM: [u8; 4] = [0x5a, 0x41, 0x28, 255];
    const PLANK: [u8; 4] = [0x9c, 0x7a, 0x4b, 255];
    let mut still = Rgba::filled([40, 32], [0x10, 0x14, 0x24, 255]);
    for y in 0..24 {
        for x in 0..24 {
            let mut colour = None;
            if y >= 8 && (1..=22).contains(&x) {
                let corner = !(4..=19).contains(&x) && !(11..=20).contains(&y);
                colour = Some(if x == 1 || x == 22 || y == 23 || corner {
                    IRON
                } else if (y - 8) % 5 == 4 {
                    SEAM
                } else {
                    PLANK
                });
            }
            if (4..8).contains(&y) {
                colour = Some(if y == 4 || y == 7 || x == 0 || x == 23 {
                    IRON
                } else {
                    PLANK
                });
            }
            if let Some(colour) = colour {
                still.set(x + 8, y + 4, colour);
            }
        }
    }
    still
}

#[test]
fn a_72_percent_column_misses_seams_and_the_crates_seam_rows_pass() {
    // A column at 72 % of its sides over 20 rows, the seam a tile on a half
    // pixel draws; the crate's seam rows, 20 px at 54 % of the planks.
    let mut hud = Rgba::filled([40, 30], [200, 200, 200, 255]);
    for y in 5..25 {
        hud.set(20, y, [144, 144, 144, 255]);
    }
    let stills = [
        Stills {
            scene: "hud".to_owned(),
            frames: vec![("scenes/ui/hud.png".to_owned(), hud)],
        },
        Stills {
            scene: "yard".to_owned(),
            frames: vec![("scenes/ui/yard.png".to_owned(), crate_still())],
        },
        Stills {
            scene: "title".to_owned(),
            frames: Vec::new(),
        },
    ];
    let seams = checks(
        &json!({ "seams": { "scenes": ["hud", "yard", "title"] } }),
        &[],
    );
    let report = super::run(&seams, &[], 1, &[], &stills).unwrap();
    assert_eq!(
        report.misses,
        [
            "seams scenes.hud: column 20, rows 5 to 24, at 72 % of its sides' luma, in scenes/ui/hud.png"
        ]
    );
    // The title, not shot, is not judged.
    assert_eq!(count(&report, "seams"), (1, 1));
    // A run of 20 passes `least` 21; a scene the family lacks, or a skip
    // naming none, is refused.
    let longer = checks(&json!({ "seams": { "scenes": ["hud"], "least": 21 } }), &[]);
    assert_eq!(
        count(&super::run(&longer, &[], 1, &[], &stills).unwrap(), "seams"),
        (1, 0)
    );
    for (value, error) in [
        (
            json!({ "seams": { "scenes": ["menu"] } }),
            "checks.seams.scenes: `menu` is no scene of the family's",
        ),
        (
            json!({ "seams": { "scenes": ["hud"], "skip": ["scenes.menu"] } }),
            "checks.seams.skip: `scenes.menu` matches no scene",
        ),
    ] {
        let named = checks(&value, &[]);
        assert_eq!(
            super::run(&named, &[], 1, &[], &stills).unwrap_err(),
            error,
            "{value}"
        );
    }
}

/// Example 03's locked iso sprites with normal maps, read in place
/// through its manifest, the brazier's emissive mask with them: its
/// sprites, and its walker's sheets, each frame in its order.
fn iso_sprites() -> Vec<Subject> {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/03_fixtures/assets");
    let manifest = ResolvedManifest::load(assets.join("manifest.json")).unwrap();
    let mut items: BTreeMap<String, Vec<(u32, Frame)>> = BTreeMap::new();
    for (id, sprite) in &manifest.sprites {
        let (true, Some(normal)) = (id.starts_with("iso_"), &sprite.normal_path) else {
            continue;
        };
        let cut = |path: &Path| {
            let file = crate::png::decode(&std::fs::read(path).unwrap()).unwrap();
            crate::review::crop(&file, sprite.rect).unwrap()
        };
        let mut frame = frame(id, cut(&sprite.path));
        frame.normal = Some(Rc::new(cut(normal)));
        frame.emissive = (sprite.emissive_path.as_deref()).map(|path| Rc::new(cut(path)));
        // A sheet's frame registers as `<sheet>_<n>`.
        let (key, at) = match id.rsplit_once('_') {
            Some((sheet, at)) if id.starts_with("iso_walker_") => {
                (format!("sheets.{sheet}"), at.parse().unwrap())
            }
            _ => (format!("sprites.{id}"), 0),
        };
        items.entry(key).or_default().push((at, frame));
    }
    (items.into_iter())
        .map(|(key, mut frames)| {
            frames.sort_by_key(|(at, _)| *at);
            Subject {
                key,
                frames: (frames.into_iter())
                    .map(|(_, frame)| Rc::new(frame))
                    .collect(),
                ..Subject::default()
            }
        })
        .collect()
}

#[test]
fn the_fixtures_iso_sprites_with_maps_pass_lit_under_one_point_light() {
    let items = iso_sprites();
    let sprites: Vec<&str> = (items.iter())
        .filter_map(|item| item.key.strip_prefix("sprites."))
        .collect();
    assert_eq!(
        sprites,
        [
            "iso_brazier",
            "iso_floor_0",
            "iso_floor_1",
            "iso_floor_2",
            "iso_floor_3",
            "iso_pillar",
            "iso_wall_0",
            "iso_wall_1",
            "iso_wall_cut",
        ]
    );
    // The walker's 16 sheets, idle and walking each of eight ways, 64
    // frames.
    let frames: usize = (items.iter())
        .filter(|item| item.key.starts_with("sheets.iso_walker_"))
        .map(|item| item.frames.len())
        .sum();
    assert_eq!((items.len(), frames), (25, 64));
    let brazier = &items
        .iter()
        .find(|item| item.key == "sprites.iso_brazier")
        .unwrap()
        .frames[0];
    assert!(brazier.emissive.is_some());
    // The crypt's ambient and its player's light, warm at 1.6 over 160 px,
    // where the player carries it: at the walker's feet, its anchor 28 px
    // under its frame's middle, and so under each frame's. No surface
    // clips, its brazier's flame a glow; the crypt is dark, its hooded
    // walker leaving 0.63 of its pixels under 0.02 at the most.
    let lit = checks(
        &json!({ "lit": {
            "ambient": [0.08, 0.09, 0.13],
            "light": { "color": [1.0, 0.78, 0.5], "intensity": 1.6, "radius": 160, "at": [0, 28] },
            "clip": 0.05,
            "dark": 0.7
        } }),
        &[],
    );
    let report = run(&lit, &[], &items).unwrap();
    assert_eq!(report.misses, Vec::<String>::new());
    assert_eq!(count(&report, "lit"), (25, 0));
    assert_eq!(report.images.len(), 25);
}
