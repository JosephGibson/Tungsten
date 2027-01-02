//! Each placeholder against its `expect`, and loaded as core loads the
//! game's files: the PNGs decoded, the clip through `AnimationData::load`,
//! the WAV through `SoundData::decode`, and a manifest naming them through
//! `ResolvedManifest::load`.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::json;
use tungsten_core::assets::{AnimationData, AssetRegistry, ResolvedManifest, SoundData};

use super::*;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A fresh temp folder.
fn folder() -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("tungsten_placeholder_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The lowest row of `image`'s columns `from..to` holding a pixel of alpha
/// above 0.
fn feet(image: &Rgba, from: u32, to: u32) -> Option<u32> {
    (0..image.size[1])
        .rev()
        .find(|&y| (from..to).any(|x| image.get(x, y)[3] > 0))
}

/// The colours of `image`'s pixels.
fn colours(image: &Rgba) -> BTreeSet<[u8; 4]> {
    (0..image.size[1])
        .flat_map(|y| (0..image.size[0]).map(move |x| image.get(x, y)))
        .collect()
}

#[test]
fn a_placeholder_is_flat_and_tinted_by_its_key() {
    // The SHA-256 of `sprites.crate` starts da 83 55: a hue of 55,939 of
    // 65,536, 0.12 into the wheel's last sixth, and the second of the four
    // values, 136, its darkest channel two fifths of it, 54.
    let entry = json!({ "path": "a.png", "expect": { "size": [24, 40] } });
    let draw = |key: &str| png::decode(&sprite(key, &entry).unwrap()).unwrap();
    let image = draw("sprites.crate");
    let (body, edge) = ([136, 54, 127, 255], [175, 121, 169, 255]);
    assert_eq!([tint("sprites.crate"), frame_of(body)], [body, edge]);
    for y in 0..40 {
        for x in 0..24 {
            let inside = (1..23).contains(&x) && (1..39).contains(&y);
            let want = if inside { body } else { edge };
            assert_eq!(image.get(x, y), want, "{x}, {y}");
        }
    }
    // Two IDs, and one ID in two sections, each their own colour, and each
    // of a sheet's frames its sheet's.
    let keys = ["sprites.crate", "sprites.barrel", "sheets.crate"];
    let tints: BTreeSet<[u8; 4]> = keys.iter().map(|key| tint(key)).collect();
    assert_eq!(tints.len(), 3, "{tints:?}");
    for key in keys {
        assert_eq!(
            colours(&draw(key)),
            BTreeSet::from([tint(key), frame_of(tint(key))]),
            "{key}"
        );
    }
    let walk = json!({ "path": "a.png", "frame": [12, 12], "count": 3 });
    let walk = png::decode(&sheet("sheets.walk", &walk).unwrap()).unwrap();
    let own = tint("sheets.walk");
    assert_eq!(colours(&walk), BTreeSet::from([own, frame_of(own), NUMBER]));
    // Whatever the key, a middle value, opaque, on which the number and the
    // marks read: its brightest channel one of four, its darkest two fifths
    // of that, and all four and each hue's side come up.
    let mut bright = BTreeSet::new();
    let mut order = BTreeSet::new();
    for n in 0..200 {
        let [r, g, b, alpha] = tint(&format!("sprites.s{n}"));
        let high = r.max(g).max(b);
        assert_eq!(
            (alpha, u32::from(r.min(g).min(b))),
            (255, u32::from(high) * 2 / 5)
        );
        bright.insert(u32::from(high));
        order.insert([r >= g, g >= b, b >= r]);
    }
    assert_eq!(bright, BTreeSet::from(VALUES));
    assert_eq!(order.len(), 6, "{order:?}");
}

#[test]
fn a_placeholder_sprite_meets_its_expect() {
    let entry = json!({
        "path": "sprites/hero.png",
        "anchor": [8.5, 20],
        "points": { "hand": [12, 10], "low": [3, 22] },
        "boxes": { "body": [2, 4, 12, 16] },
        "expect": { "size": [16, 24], "feet": 21, "anchor": true, "points": ["hand"], "boxes": ["body"] }
    });
    let key = "sprites.hero";
    let (body, edge) = (tint(key), frame_of(tint(key)));
    let bytes = sprite(key, &entry).unwrap();
    assert_eq!(
        sprite(key, &entry).unwrap(),
        bytes,
        "the same bytes run to run"
    );
    let image = png::decode(&bytes).unwrap();
    assert_eq!(image.size, [16, 24]);
    // The body to `feet`, a point below it left out.
    assert_eq!(feet(&image, 0, 16), Some(21));
    assert_eq!(image.get(3, 22), [0, 0, 0, 0]);
    // The frame, the body and the marks, each its colour, and no other.
    assert_eq!([image.get(0, 0), image.get(15, 21)], [edge; 2]);
    assert_eq!([image.get(1, 1), image.get(5, 1)], [body; 2]);
    assert_eq!(
        colours(&image),
        BTreeSet::from([[0; 4], body, edge, ANCHOR, POINT, BOX])
    );
    for [x, y] in [[8, 20], [6, 20], [10, 20], [8, 18], [8, 21]] {
        assert_eq!(image.get(x, y), ANCHOR, "{x}, {y}");
    }
    assert_eq!(image.get(12, 10), POINT);
    for [x, y] in [[2, 4], [13, 4], [2, 19], [13, 19], [7, 4], [2, 11]] {
        assert_eq!(image.get(x, y), BOX, "{x}, {y}");
    }
    assert_ne!(image.get(7, 11), BOX);
    // With no `expect`: 32×32, the body to the last row.
    let plain = png::decode(&sprite(key, &json!({ "path": "a.png" })).unwrap()).unwrap();
    assert_eq!(plain.size, SPRITE_SIZE);
    assert_eq!(feet(&plain, 0, 32), Some(31));
    // Marks far past the body draw only on it, at once.
    let far = json!({
        "path": "a.png",
        "anchor": [1e30, 1e30],
        "boxes": { "hit": [0, 0, 1e15, 1e15], "out": [-1e30, -1e30, 1, 1] },
        "expect": { "size": [8, 8] }
    });
    let image = png::decode(&sprite(key, &far).unwrap()).unwrap();
    assert_eq!([image.get(5, 0), image.get(0, 5)], [BOX; 2]);
    assert_eq!([image.get(7, 5), image.get(5, 7)], [edge; 2]);
    // A side past 16,384 pixels is refused.
    let huge = json!({ "path": "a.png", "expect": { "size": [40000, 40000] } });
    assert_eq!(
        sprite(key, &huge),
        Err("`expect.size` [40000, 40000] passes a placeholder's 16384 pixels a side".to_owned())
    );
}

#[test]
fn a_placeholder_sheet_meets_its_expect() {
    let entry = json!({
        "path": "sheets/walk.png",
        "frame": [10, 12],
        "anchor": [5, 10],
        "points": { "hand": [[7, 3], [8, 4]] },
        "expect": { "size": [10, 12], "count": 3, "feet": 10, "points": ["hand"] }
    });
    let key = "sheets.walk";
    let image = png::decode(&sheet(key, &entry).unwrap()).unwrap();
    assert_eq!(image.size, [30, 12]);
    for n in 0..3 {
        assert_eq!(feet(&image, n * 10, n * 10 + 10), Some(10), "frame {n}");
        assert_eq!(image.get(n * 10 + 5, 10), ANCHOR, "frame {n}");
    }
    // A point on the frames its list reaches.
    assert_eq!(image.get(7, 3), POINT);
    assert_eq!(image.get(18, 4), POINT);
    assert_ne!(image.get(27, 3), POINT);
    // An anchor a frame is each frame's own, and none at a `null` or past
    // the list.
    let own = json!({
        "path": "a.png",
        "frame": [10, 12],
        "count": 4,
        "anchor": [[5, 10], null, [2.5, 6]]
    });
    let own = png::decode(&sheet(key, &own).unwrap()).unwrap();
    let crosses = [0, 1, 2, 3].map(|n| {
        let cell = (0..12).flat_map(|y| (0..10).map(move |x| (x, y)));
        cell.filter(|&(x, y)| own.get(n * 10 + x, y) == ANCHOR)
            .count()
    });
    // The first's foot is cut by the frame's last row.
    assert_eq!(crosses, [8, 0, 9, 0]);
    assert_eq!([own.get(5, 10), own.get(22, 6)], [ANCHOR; 2]);
    // Each frame numbered: 0's top row is three pixels, 1's its middle.
    assert_eq!([2, 3, 4].map(|x| image.get(x, 2)), [NUMBER; 3]);
    assert_eq!(image.get(13, 2), NUMBER);
    assert_eq!(image.get(12, 2), tint(key));
    // The entry's own `count` first, as core registers it, else 4.
    let counted = json!({ "path": "a.png", "frame": [8, 8], "count": 6, "expect": { "count": 4 } });
    assert_eq!(
        png::decode(&sheet(key, &counted).unwrap()).unwrap().size,
        [48, 8]
    );
    let plain = json!({ "path": "a.png", "frame": [8, 8] });
    assert_eq!(
        png::decode(&sheet(key, &plain).unwrap()).unwrap().size,
        [32, 8]
    );
    assert_eq!(sheet_count(&plain), Ok(FRAMES));
    let wide = json!({ "path": "a.png", "frame": [5000, 8], "count": 4 });
    assert_eq!(
        sheet(key, &wide),
        Err("4 frames 5000 pixels wide pass a placeholder's 16384".to_owned())
    );
    let tall = json!({ "path": "a.png", "frame": [8, 20000] });
    assert_eq!(
        sheet(key, &tall),
        Err("`frame` [8, 20000] passes a placeholder's 16384 pixels a side".to_owned())
    );
}

#[test]
fn a_placeholder_clip_meets_its_expect() {
    let dir = folder();
    let sprites = ["walk_0".to_owned(), "walk_1".to_owned()];
    let load = |entry: &Value| {
        let path = dir.join("clip.json");
        std::fs::write(&path, clip(entry, &sprites).unwrap()).unwrap();
        let mut registry = AssetRegistry::new();
        let data = AnimationData::load(&path, &mut registry).unwrap();
        let frames: Vec<(String, u32)> = (data.frames.iter())
            .map(|frame| {
                let name = registry.sprite_name(frame.sprite).unwrap().to_owned();
                (name, frame.duration_ms)
            })
            .collect();
        (frames, data.looping)
    };
    let each =
        json!({ "path": "a.json", "expect": { "durations": [80, 120, 80], "looping": false } });
    assert_eq!(
        load(&each),
        (
            vec![
                ("walk_0".to_owned(), 80),
                ("walk_1".to_owned(), 120),
                ("walk_0".to_owned(), 80)
            ],
            false
        )
    );
    let every = json!({ "path": "a.json", "expect": { "frames": 5, "duration": 50 } });
    let (frames, looping) = load(&every);
    assert_eq!(frames.len(), 5);
    assert!(frames.iter().all(|(_, ms)| *ms == 50) && looping);
    // No `expect`: 4 frames of 100 ms, looping.
    let (frames, looping) = load(&json!({ "path": "a.json" }));
    assert_eq!(frames.len(), 4);
    assert!(frames.iter().all(|(_, ms)| *ms == FRAME_MS) && looping);
    assert_eq!(
        clip(&json!({ "path": "a.json" }), &[]),
        Err("its family makes no sheet or sprite for the clip to play".to_owned())
    );
    // Its expected sprites come before its family's, one a frame.
    let played = |expect: Value| {
        let (frames, _) = load(&json!({ "path": "a.json", "expect": expect }));
        (frames.into_iter())
            .map(|(name, ms)| format!("{name} {ms}"))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        played(json!({ "sprites": ["hero_2", "hero_0", "hero_2"] })),
        ["hero_2 100", "hero_0 100", "hero_2 100"]
    );
    assert_eq!(
        played(json!({ "sprites": ["hero_2", "hero_0"], "durations": [80, 120] })),
        ["hero_2 80", "hero_0 120"]
    );
    assert_eq!(
        played(json!({ "sprites": ["hero_2"], "frames": 1, "duration": 50 })),
        ["hero_2 50"]
    );
    // And a family with none of its own needs none.
    let entry = json!({ "path": "a.json", "expect": { "sprites": ["hero_2"] } });
    assert_eq!(clip(&entry, &[]), clip(&entry, &sprites));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_placeholder_sound_meets_its_expect() {
    let dir = folder();
    let decode = |entry: &Value| {
        let path = dir.join("sound.wav");
        let bytes = sound(entry).unwrap();
        assert_eq!(sound(entry).unwrap(), bytes, "the same bytes run to run");
        std::fs::write(&path, bytes).unwrap();
        SoundData::decode(&path).unwrap()
    };
    let data = decode(&json!({ "path": "a.wav", "expect": { "length": [0.3, 0.5] } }));
    assert_eq!((data.sample_rate, data.channels), (RATE, 1));
    assert_eq!(data.samples.len(), 6615);
    // A 440 Hz sine at -18 dBFS: its peak near 0.126 of full scale.
    let peak = data
        .samples
        .iter()
        .fold(0.0_f32, |peak, s| peak.max(s.abs()));
    assert!((0.12..=0.126).contains(&peak), "{peak}");
    // A window no whole count of samples meets takes the count below it;
    // no `expect`, 0.25 s.
    let tight = decode(&json!({ "path": "a.wav", "expect": { "length": [0.10001, 0.10001] } }));
    assert_eq!(tight.samples.len(), 2205);
    let plain = decode(&json!({ "path": "a.wav" }));
    assert_eq!(plain.samples.len(), 5513);
    assert_eq!(
        sound(&json!({ "path": "a.wav", "expect": { "length": [601, 700] } })),
        Err("expect.length's 601 s passes a placeholder's 600 s".to_owned())
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn placeholders_resolve_through_the_manifests_load() {
    let dir = folder();
    let sprite_entry =
        json!({ "path": "sprites/hero.png", "anchor": [16, 31], "expect": { "anchor": true } });
    let sheet_entry =
        json!({ "path": "sheets/walk.png", "frame": [16, 16], "expect": { "count": 3 } });
    let clip_entry = json!({ "path": "animations/walk.json", "expect": { "frames": 3 } });
    let sound_entry = json!({ "path": "sounds/step.wav", "expect": { "length": [0.1, 0.2] } });
    let frames: Vec<String> = (0..3).map(|n| format!("walk_{n}")).collect();
    for (path, bytes) in [
        (
            "sprites/hero.png",
            sprite("sprites.hero", &sprite_entry).unwrap(),
        ),
        (
            "sheets/walk.png",
            sheet("sheets.walk", &sheet_entry).unwrap(),
        ),
        ("animations/walk.json", clip(&clip_entry, &frames).unwrap()),
        ("sounds/step.wav", sound(&sound_entry).unwrap()),
    ] {
        let file = dir.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, bytes).unwrap();
    }
    let manifest = json!({
        "sprites": { "hero": sprite_entry },
        "sheets": { "walk": sheet_entry },
        "animations": { "walk": clip_entry },
        "sounds": { "step": sound_entry }
    });
    std::fs::write(dir.join("manifest.json"), manifest.to_string()).unwrap();
    let loaded = ResolvedManifest::load(dir.join("manifest.json")).unwrap();
    let sheet_frames: Vec<&String> = (loaded.contracts.iter())
        .filter(|contract| contract.id == "walk" && !contract.frames.is_empty())
        .flat_map(|contract| &contract.frames)
        .collect();
    assert_eq!(sheet_frames, ["walk_0", "walk_1", "walk_2"]);
    assert!(loaded.sprites.contains_key("hero") && loaded.sounds.contains_key("step"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_named_sheets_placeholder_draws_a_frame_a_name() {
    let entry = json!({
        "path": "sheets/gate.png",
        "frame": [10, 12],
        "names": ["shut", "open", "ajar"],
        "points": { "latch": [[7, 3], null, [8, 4]] }
    });
    let key = "sheets.gate";
    assert_eq!(sheet_count(&entry), Ok(3));
    let bytes = sheet(key, &entry).unwrap();
    let image = png::decode(&bytes).unwrap();
    assert_eq!(image.size, [30, 12]);
    // The point on the frames that have it.
    let marked = |x: u32, y: u32| image.get(x, y) == POINT;
    assert_eq!(
        [marked(7, 3), marked(17, 3), marked(28, 4)],
        [true, false, true]
    );
    // Core takes it for the three.
    let dir = folder();
    std::fs::create_dir_all(dir.join("sheets")).unwrap();
    std::fs::write(dir.join("sheets/gate.png"), &bytes).unwrap();
    let manifest = json!({ "sheets": { "gate": entry } });
    std::fs::write(dir.join("manifest.json"), manifest.to_string()).unwrap();
    let loaded = ResolvedManifest::load(dir.join("manifest.json")).unwrap();
    let mut sprites: Vec<&String> = loaded.sprites.keys().collect();
    sprites.sort();
    assert_eq!(sprites, ["gate_ajar", "gate_open", "gate_shut"]);
    std::fs::remove_dir_all(&dir).unwrap();
}
