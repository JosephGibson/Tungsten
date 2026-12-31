use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tungsten_core::assets::aseprite;

use super::*;
use crate::generate::tests::Fixture;

/// The 03 fixtures' walker: 64 frames of 48 × 64 and a clip a tag.
const WALKER: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/03_fixtures/assets/sprites/hand/walker.aseprite"
));

const MANIFEST: &str = r#"{
  "sprites": {
    "crate": {
      "path": "sprites/crate.png",
      "anchor": [2, 3],
      "points": { "tip": [1, 1] },
      "boxes": { "hurt": [0, 0, 2, 2] },
      "normal_map": { "derive": "bevel" }
    },
    "rock": { "path": "sprites/rock.png" }
  },
  "sheets": { "walk": { "path": "sprites/walk.png", "frame": [4, 4], "count": 2, "anchor": [2, 4] } },
  "aseprite": { "walker": { "path": "sprites/walker.aseprite" } },
  "animations": { "walk_clip": { "path": "anims/walk.json" } },
  "sounds": { "beep": { "path": "sounds/beep.wav", "expect": { "length": [0.1, 0.2] } } }
}"#;

const RED: [u8; 4] = [200, 30, 30, 255];
const BLUE: [u8; 4] = [30, 30, 200, 255];

/// A 16-bit mono WAV of `samples` at 22,050 Hz.
fn wav(samples: &[i16]) -> Vec<u8> {
    let data = (samples.len() * 2) as u32;
    let mut out = Vec::new();
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16_u32.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes());
    out.extend_from_slice(&22_050_u32.to_le_bytes());
    out.extend_from_slice(&44_100_u32.to_le_bytes());
    out.extend_from_slice(&2_u16.to_le_bytes());
    out.extend_from_slice(&16_u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for sample in samples {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

/// A PNG of `size` in `pixel`, `odd` at `at` when given.
fn image(size: [u32; 2], pixel: [u8; 4], odd: Option<([u32; 2], [u8; 4])>) -> Vec<u8> {
    let mut image = Rgba::filled(size, pixel);
    if let Some(([x, y], colour)) = odd {
        image.set(x, y, colour);
    }
    png::encode(&image).unwrap()
}

/// A game whose family `art` makes a sprite with a derived normal map, a
/// sheet, an Aseprite file, a clip and a sound, as the inventory has it,
/// owning one entry; the others name its files. `rock` is hand-made.
fn game() -> Fixture {
    let f = Fixture::new(MANIFEST);
    f.put("assets/sprites/crate.png", image([4, 4], RED, None));
    f.put("assets/sprites/rock.png", image([4, 4], BLUE, None));
    let mut walk = Rgba::filled([8, 4], RED);
    for y in 0..4 {
        for x in 4..8 {
            walk.set(x, y, BLUE);
        }
    }
    f.put("assets/sprites/walk.png", png::encode(&walk).unwrap());
    f.put("assets/sprites/walker.aseprite", WALKER);
    f.put(
        "assets/anims/walk.json",
        r#"{ "looping": true, "frames": [{ "sprite": "walk_0", "duration_ms": 80 }, { "sprite": "walk_1", "duration_ms": 120 }] }"#,
    );
    // 0.150 s: a peak of 0.5 (-6.0 dBFS), an RMS of 0.354 (-9.0 dBFS).
    let samples: Vec<i16> = [16_384, -16_384, 0, 0].repeat(827);
    f.put("assets/sounds/beep.wav", wav(&samples));
    f.put(
        "tools/families/art.json",
        json!({
            "builder": ["python3", "-B", "tools/art.py", "--out", "{out}"],
            "palette": ["#2b2118", "#9c7a4bcc"],
            "notes": "Oak planks with iron corners.",
            "checks": { "palette": { "skip": ["aseprite.walker"] } }
        })
        .to_string(),
    );
    f.put(
        "tools/outputs.json",
        json!({ "art": {
            "entries": ["sprites.crate"],
            "files": [
                "assets/anims/walk.json",
                "assets/sounds/beep.wav",
                "assets/sprites/crate.png",
                "assets/sprites/walk.png",
                "assets/sprites/walker.aseprite"
            ],
            "placeholders": []
        } })
        .to_string(),
    );
    f
}

/// The review's lines but its checks': `<family>: checks: …` and each miss.
fn family_lines(written: &Written) -> Vec<&str> {
    (written.lines.iter())
        .filter(|line| !line.contains(": checks: ") && !line.starts_with("  "))
        .map(String::as_str)
        .collect()
}

fn args() -> ReviewArgs {
    ReviewArgs {
        families: vec!["art".to_owned()],
        ..ReviewArgs::default()
    }
}

fn folder(f: &Fixture) -> PathBuf {
    f.game.join(FOLDER).join("art")
}

fn decoded(path: &Path) -> Rgba {
    png::decode(&std::fs::read(path).unwrap()).unwrap()
}

fn record(f: &Fixture) -> Value {
    serde_json::from_str(&std::fs::read_to_string(folder(f).join(RECORD)).unwrap()).unwrap()
}

/// Every `src`, `href` and `data-frames` path in `page`.
fn paths(page: &str) -> Vec<String> {
    let mut out = Vec::new();
    for attribute in ["src=\"", "href=\""] {
        for part in page.split(attribute).skip(1) {
            out.push(part.split('"').next().unwrap().to_owned());
        }
    }
    for part in page.split("data-frames=\"").skip(1) {
        let list = part.split('"').next().unwrap().replace("&quot;", "\"");
        let list: Vec<String> = serde_json::from_str(&list).unwrap();
        out.extend(list);
    }
    out
}

#[test]
fn a_review_shows_each_item_and_what_changed_round_by_round() {
    let f = game();
    let written = review(&f.game, &args()).unwrap();
    let folder = folder(&f);
    assert_eq!(written.folder, folder);
    // The palette holds neither red nor blue: two misses, the walker
    // skipped, so the review fails once its page is written. `anchors`
    // passes the crate's point and the walker's slices, which the review
    // hands the checks with each frame.
    assert_eq!(
        written.lines,
        [
            "art: 5 items, 5 files; nothing to compare with".to_owned(),
            "art: checks: 4 passed, 2 missed".to_owned(),
            "  palette sprites.crate: 16 pixels off the palette, the first #c81e1eff at (0, 0) of crate".to_owned(),
            "  palette sheets.walk: 32 pixels off the palette, the first #c81e1eff at (0, 0) of walk_0".to_owned(),
            format!("round 1: '{}'", folder.join(PAGE).display())
        ]
    );
    assert!(!written.passed);
    let round = folder.join("round-1");
    // The round's copies, as they are.
    for rel in [
        "assets/sprites/crate.png",
        "assets/sprites/walker.aseprite",
        "assets/sounds/beep.wav",
    ] {
        assert_eq!(
            std::fs::read(round.join("files").join(rel)).unwrap(),
            f.read(rel),
            "{rel}"
        );
    }
    // The record: the round, its files and their hashes, its entries,
    // what its checks found.
    let kept = record(&f);
    let rounds = kept["rounds"].as_array().unwrap();
    assert_eq!(rounds.len(), 1);
    assert_eq!(rounds[0]["round"], 1);
    assert_eq!(
        rounds[0]["families"]["art"]["checks"],
        json!({ "passed": 4, "missed": 2, "misses": [
            "palette sprites.crate: 16 pixels off the palette, the first #c81e1eff at (0, 0) of crate",
            "palette sheets.walk: 32 pixels off the palette, the first #c81e1eff at (0, 0) of walk_0"
        ] })
    );
    let files = rounds[0]["families"]["art"]["files"].as_object().unwrap();
    assert_eq!(files.len(), 5);
    assert_eq!(
        files["assets/sprites/crate.png"],
        hex_digest(&f.read("assets/sprites/crate.png"))
    );
    let entries: BTreeSet<&str> = (rounds[0]["families"]["art"]["entries"]
        .as_array()
        .unwrap()
        .iter())
    .map(|entry| entry.as_str().unwrap())
    .collect();
    assert_eq!(
        entries,
        BTreeSet::from([
            "animations.walk_clip",
            "aseprite.walker",
            "sheets.walk",
            "sounds.beep",
            "sprites.crate"
        ])
    );

    // The sprite at 1x and at 8x, its marks where its points fall.
    let images = round.join("images");
    assert_eq!(
        decoded(&images.join("crate.png")),
        Rgba::filled([4, 4], RED)
    );
    let marked = decoded(&images.join("crate@8x.png"));
    assert_eq!(marked.size, [32, 32]);
    assert_eq!(marked.get(16, 24), ANCHOR);
    assert_eq!(marked.get(8, 8), POINT);
    assert_eq!(marked.get(15, 0), BOX);
    assert_eq!(marked.get(0, 15), BOX);
    assert_eq!(marked.get(30, 2), RED);
    // Its normal map as core derives it.
    let normal = decoded(&images.join("crate.normal.png"));
    let pixels = Rgba::filled([4, 4], RED).pixels;
    assert_eq!(
        normal.pixels,
        tungsten_core::assets::NormalRecipe::BEVEL.derive(&pixels, 4, 4)
    );
    assert_eq!(decoded(&images.join("crate.normal@8x.png")).size, [32, 32]);
    // The sheet's frames cut by its grid.
    assert_eq!(
        decoded(&images.join("walk_0.png")),
        Rgba::filled([4, 4], RED)
    );
    assert_eq!(
        decoded(&images.join("walk_1.png")),
        Rgba::filled([4, 4], BLUE)
    );
    // The Aseprite file's frames composed by core, at 1x and at 4x.
    let file = aseprite::parse(WALKER).unwrap();
    for frame in [0, 17, 63] {
        let one = decoded(&images.join(format!("walker_{frame}.png")));
        assert_eq!(one.size, [48, 64]);
        assert_eq!(one.pixels, file.compose(frame).unwrap(), "frame {frame}");
        assert_eq!(
            decoded(&images.join(format!("walker_{frame}@4x.png"))).size,
            [192, 256]
        );
    }

    let page = std::fs::read_to_string(folder.join(PAGE)).unwrap();
    assert!(page.contains(
        "<code>sprites.crate</code><span class=\"file\">assets/sprites/crate.png</span>"
    ));
    assert!(
        !page.contains("sprites.rock"),
        "a hand-made sprite is no item"
    );
    assert!(page.contains("normal map, derived, 1x"));
    // The clip, at its durations, its frames listed; the Aseprite file's.
    assert!(page.contains("data-durations=\"[80,120]\" data-loop=\"1\""));
    assert!(page.contains("<li><code>walk_0</code> 80 ms</li><li><code>walk_1</code> 120 ms</li>"));
    assert!(page.contains("<code>walker_idle_e</code>"));
    // The sound against its `expect.length`.
    assert!(page.contains("0.150 s; peak -6.0 dBFS; RMS -9.0 dBFS; <code>expect.length</code> [0.1, 0.2] s: <span class=\"pass\">pass</span>"));
    assert!(page.contains(
        "<audio controls preload=\"none\" src=\"round-1/files/assets/sounds/beep.wav\">"
    ));
    // The palette and the brief, then the checks.
    assert!(page.contains("style=\"background: #9c7a4bcc\""));
    assert!(page.contains("Oak planks with iron corners."));
    assert!(page.contains("<h4>Checks</h4><table class=\"notes\"><tr><th>Check</th><th>Passed</th><th>Missed</th></tr><tr><td><code>expect</code></td><td>1</td><td class=\"pass\">0</td></tr><tr><td><code>palette</code></td><td>0</td><td class=\"miss\">2</td></tr><tr><td><code>loops</code></td><td>1</td><td class=\"pass\">0</td></tr><tr><td><code>anchors</code></td><td>2</td><td class=\"pass\">0</td></tr></table>"));
    assert!(page.contains("<li class=\"miss\"><code>palette sprites.crate: 16 pixels off the palette, the first #c81e1eff at (0, 0) of crate</code></li>"));
    // A record from before the checks, a family without them, reads.
    let mut older = record(&f);
    (older["rounds"][0]["families"]["art"].as_object_mut())
        .unwrap()
        .remove("checks");
    std::fs::write(folder.join(RECORD), older.to_string()).unwrap();

    // Round 2, crate.png changed at one pixel, with the notes taken on
    // round 1.
    f.put(
        "assets/sprites/crate.png",
        image([4, 4], RED, Some(([1, 2], BLUE))),
    );
    f.put(
        "notes.json",
        r#"[{ "id": "sprites.crate", "note": "Too flat at 1x.", "answer": "A darker edge." }, { "note": "The walk reads fast." }]"#,
    );
    let written = review(
        &f.game,
        &ReviewArgs {
            notes: Some(PathBuf::from("notes.json")),
            ..args()
        },
    )
    .unwrap();
    assert_eq!(
        written.lines[0],
        "art: 5 items, 5 files; 1 changed since round 1"
    );
    let kept = record(&f);
    assert!(kept["rounds"][0]["families"]["art"].get("checks").is_none());
    assert_eq!(kept["rounds"][1]["families"]["art"]["checks"]["missed"], 2);
    let changes = folder.join("round-2/changes/assets/sprites");
    assert_eq!(
        decoded(&changes.join("crate.png.before.png")),
        Rgba::filled([4, 4], RED)
    );
    let diff = decoded(&changes.join("crate.png.diff.png"));
    assert_eq!(diff.get(1, 2), CHANGED);
    assert_ne!(diff.get(0, 0), CHANGED);
    assert_eq!(
        std::fs::read_dir(folder.join("round-2/changes/assets/sprites"))
            .unwrap()
            .count(),
        3,
        "the changed file alone"
    );
    let page = std::fs::read_to_string(folder.join(PAGE)).unwrap();
    assert!(page.find("id=\"round-2\"").unwrap() < page.find("id=\"round-1\"").unwrap());
    assert_eq!(page.matches("<div class=\"change\">").count(), 1);
    assert!(page.contains("<h3>Changed since round 1</h3><div class=\"change\"><h4><span class=\"file\">assets/sprites/crate.png</span></h4>"));
    let round_1 = &page[page.find("id=\"round-1\"").unwrap()..];
    assert!(round_1.contains(
        "<tr><th>ID</th><th>Note</th><th>Answer</th></tr><tr><td>sprites.crate</td><td>Too flat at 1x.</td><td>A darker edge.</td></tr><tr><td></td><td>The walk reads fast.</td><td></td></tr>"
    ));
    let kept = record(&f);
    assert_eq!(kept["rounds"][0]["notes"].as_array().unwrap().len(), 2);
    assert_eq!(kept["rounds"][1]["round"], 2);

    // `--no-round` rewrites round 2, against round 1 still, its notes kept.
    std::fs::write(folder.join("round-2/stale"), "").unwrap();
    let written = review(
        &f.game,
        &ReviewArgs {
            no_round: true,
            ..args()
        },
    )
    .unwrap();
    assert_eq!(
        written.lines[0],
        "art: 5 items, 5 files; 1 changed since round 1"
    );
    assert!(!folder.join("round-2/stale").exists());
    assert!(!folder.join("round-3").exists());
    let kept = record(&f);
    assert_eq!(kept["rounds"].as_array().unwrap().len(), 2);
    assert_eq!(kept["rounds"][0]["notes"].as_array().unwrap().len(), 2);
    let redraw = |notes: Option<&str>| {
        review(
            &f.game,
            &ReviewArgs {
                no_round: true,
                notes: notes.map(PathBuf::from),
                ..args()
            },
        )
    };
    // The same notes given again, as a redrawn round's are, are taken once.
    redraw(Some("notes.json")).unwrap();
    assert_eq!(
        record(&f)["rounds"][0]["notes"].as_array().unwrap().len(),
        2
    );
    // A redraw that fails keeps the round it would replace; the next one
    // clears what the failed one left.
    let good = f.read("assets/sprites/crate.png");
    f.put("assets/sprites/crate.png", "not a PNG");
    let err = format!("{:#}", redraw(None).unwrap_err());
    assert!(err.contains("'assets/sprites/crate.png'"), "{err}");
    assert!(folder.join("round-2").join(SECTION).is_file());
    assert!(
        folder
            .join("round-2/files/assets/sprites/crate.png")
            .is_file()
    );
    f.put("assets/sprites/crate.png", good);
    redraw(None).unwrap();
    assert!(!folder.join("round-2.new").exists());
    assert!(!folder.join("round-2.old").exists());

    // Every path on the page is relative, names a file the review wrote,
    // and the page names no URL.
    let page = std::fs::read_to_string(folder.join(PAGE)).unwrap();
    assert!(!page.contains("http"));
    let paths = paths(&page);
    assert!(paths.len() > 100, "{}", paths.len());
    for path in paths {
        assert!(
            !path.starts_with('/') && !path.contains(':') && !path.contains(".."),
            "{path}"
        );
        assert!(folder.join(&path).is_file(), "{path}");
    }
}

#[test]
fn round_1_compares_with_the_copy_asset_unlock_kept() {
    let f = game();
    f.put(
        "target/tungsten/locked/art/assets/sprites/crate.png",
        image([4, 4], BLUE, None),
    );
    f.put(
        "target/tungsten/locked/art/assets/sprites/walk.png",
        f.read("assets/sprites/walk.png"),
    );
    let written = review(&f.game, &args()).unwrap();
    assert_eq!(
        written.lines[0],
        "art: 5 items, 5 files; 4 changed since the copy asset unlock kept"
    );
    let page = std::fs::read_to_string(folder(&f).join(PAGE)).unwrap();
    assert!(page.contains("<h3>Changed since the copy asset unlock kept</h3>"));
    assert!(!page.contains("<span class=\"file\">assets/sprites/walk.png</span></h4><figure>"));
    let diff = decoded(&folder(&f).join("round-1/changes/assets/sprites/crate.png.diff.png"));
    assert_eq!(diff.get(3, 3), CHANGED);
    // A new file shows its side alone.
    assert!(page.contains(
        "<p>before: none</p><p>after: <a href=\"round-1/files/assets/anims/walk.json\">"
    ));
}

#[test]
fn a_family_new_to_a_review_has_nothing_to_compare_with() {
    let f = game();
    f.put("tools/families/props.json", r#"{ "builder": ["true"] }"#);
    let mut inventory: Value = serde_json::from_slice(&f.read("tools/outputs.json")).unwrap();
    inventory["props"] = json!({
        "entries": ["sprites.rock"],
        "files": ["assets/sprites/rock.png"],
        "placeholders": []
    });
    f.put("tools/outputs.json", inventory.to_string());
    let shared = |families: &[&str]| ReviewArgs {
        families: families.iter().map(|name| (*name).to_owned()).collect(),
        out: Some(PathBuf::from("target/shared")),
        ..ReviewArgs::default()
    };
    review(&f.game, &shared(&["art"])).unwrap();
    let written = review(&f.game, &shared(&["art", "props"])).unwrap();
    assert_eq!(
        family_lines(&written)[..2],
        [
            "art: 5 items, 5 files; 0 changed since round 1",
            "props: 1 items, 1 files; nothing to compare with"
        ]
    );
}

/// `game()` with scenes: `art`'s still `look`, run with a variable, and a
/// family `props`, owning the rock, whose loop `pile` reads a scene file
/// under `tools/families/props/`.
fn scene_game() -> Fixture {
    let f = game();
    f.put(
        "tools/families/art.json",
        json!({
            "builder": ["python3", "-B", "tools/art.py", "--out", "{out}"],
            "scenes": [{
                "name": "look",
                "render": ["--sheet", "sprite:crate,walk_0"],
                "env": { "TUNGSTEN_FIXTURE": "crypt" }
            }]
        })
        .to_string(),
    );
    f.put(
        "tools/families/props.json",
        json!({
            "builder": ["true"],
            "scenes": [{
                "name": "pile",
                "render": ["--scene", "tools/families/props/pile.json", "--loop", "1..5/2"]
            }]
        })
        .to_string(),
    );
    f.put("tools/families/props/pile.json", r#"{ "entities": [] }"#);
    let mut inventory: Value = serde_json::from_slice(&f.read("tools/outputs.json")).unwrap();
    inventory["props"] = json!({
        "entries": ["sprites.rock"],
        "files": ["assets/sprites/rock.png"],
        "placeholders": []
    });
    f.put("tools/outputs.json", inventory.to_string());
    f
}

/// A review whose scenes a stand-in for the game shoots, a still as a 6×4
/// PNG and a loop as three; each scene it shot, with its variables.
fn shoot(f: &Fixture, args: &ReviewArgs) -> (Written, Vec<String>) {
    let mut shot = Vec::new();
    let written = review_with(&f.game, args, &mut |name, _, render_args, env| {
        let mut line = name.to_owned();
        for (key, value) in env {
            let _ = write!(line, " {key}={value}");
        }
        shot.push(line);
        let frame = png::encode(&Rgba::filled([6, 4], RED)).unwrap();
        match render_args.shot {
            render::Shot::Frame(_) => std::fs::write(&render_args.out, &frame).unwrap(),
            render::Shot::Loop { .. } => {
                for n in 1..=3 {
                    std::fs::write(render_args.out.join(format!("{n:04}.png")), &frame).unwrap();
                }
            }
        }
        Ok(true)
    })
    .unwrap();
    (written, shot)
}

#[test]
fn a_scene_is_shot_again_only_when_what_it_is_shot_from_changes() {
    let f = scene_game();
    let both = ReviewArgs {
        families: vec!["art".to_owned(), "props".to_owned()],
        ..ReviewArgs::default()
    };
    let folder = f.game.join(FOLDER).join("art+props");
    let kept = || -> Value {
        serde_json::from_str(&std::fs::read_to_string(folder.join(RECORD)).unwrap()).unwrap()
    };
    let shots = |args: &ReviewArgs| shoot(&f, args).1;

    // Round 1 shoots each scene, `look` with its variable.
    let (written, shot) = shoot(&f, &both);
    assert_eq!(shot, ["art.look TUNGSTEN_FIXTURE=crypt", "props.pile"]);
    assert!(written.passed);
    assert_eq!(
        family_lines(&written)[..2],
        [
            "art: 5 items, 5 files; nothing to compare with; scenes: 1 shot, 0 kept",
            "props: 1 items, 1 files; nothing to compare with; scenes: 1 shot, 0 kept"
        ]
    );
    let page = std::fs::read_to_string(folder.join(PAGE)).unwrap();
    assert!(page.contains("<h3>Scenes</h3><p class=\"file\">A scene is shot again when what it is shot from changes, not for a code change alone: delete its shot in the newest round to take it again.</p><div class=\"scene\"><h4><code>look</code></h4><figure><img src=\"round-1/scenes/art/look.png\" data-w=\"6\" data-h=\"4\" alt=\"shot this round\"><figcaption>shot this round</figcaption></figure></div>"));
    assert!(page.contains("data-frames=\"[&quot;round-1/scenes/props/pile/0001.png&quot;,&quot;round-1/scenes/props/pile/0002.png&quot;,&quot;round-1/scenes/props/pile/0003.png&quot;]\" data-durations=\"[33.3,33.3,33.3]\" data-loop=\"1\" alt=\"pile playing\"><figcaption>3 frames, every 2 at 60 Hz; shot this round</figcaption>"));
    let record = kept();
    let look = &record["rounds"][0]["scenes"]["art.look"];
    assert_eq!(look["round"], 1);
    assert_eq!(look["files"], json!(["scenes/art/look.png"]));
    assert_eq!(look["hash"].as_str().unwrap().len(), 64);
    assert_eq!(record["rounds"][0]["scenes"]["props.pile"]["every"], 2);

    // Round 2, nothing changed: none shot, round 1's shots shown, linked
    // into round 2; `--no-round` shoots none and keeps them.
    let (written, shot) = shoot(&f, &both);
    assert!(shot.is_empty(), "{shot:?}");
    assert!(written.lines[0].ends_with("; scenes: 0 shot, 1 kept"));
    let page = std::fs::read_to_string(folder.join(PAGE)).unwrap();
    assert!(page.contains(
        "<img src=\"round-2/scenes/art/look.png\" data-w=\"6\" data-h=\"4\" alt=\"shot in round 1\">"
    ));
    assert_eq!(kept()["rounds"][1]["scenes"]["art.look"]["round"], 1);
    assert!(
        shots(&ReviewArgs {
            no_round: true,
            ..both.clone()
        })
        .is_empty()
    );
    assert!(folder.join("round-2/scenes/art/look.png").is_file());
    assert!(folder.join("round-2/scenes/props/pile/0003.png").is_file());

    // Each change shoots its scene alone: a file of the family, a file
    // under the scene's family folder, the arguments, the variables, and an
    // anchor alone, in the entry the family owns and in one naming its file.
    f.put("assets/sprites/crate.png", image([4, 4], BLUE, None));
    assert_eq!(shots(&both), ["art.look TUNGSTEN_FIXTURE=crypt"]);
    f.put("tools/families/props/pile.json", r#"{ "entities": [{}] }"#);
    assert_eq!(shots(&both), ["props.pile"]);
    let mut art: Value = serde_json::from_slice(&f.read("tools/families/art.json")).unwrap();
    art["scenes"][0]["render"] = json!(["--sheet", "sprite:crate"]);
    f.put("tools/families/art.json", art.to_string());
    assert_eq!(shots(&both), ["art.look TUNGSTEN_FIXTURE=crypt"]);
    art["scenes"][0]["env"] = json!({ "TUNGSTEN_FIXTURE": "hall" });
    f.put("tools/families/art.json", art.to_string());
    assert_eq!(shots(&both), ["art.look TUNGSTEN_FIXTURE=hall"]);
    let mut manifest: Value = serde_json::from_slice(&f.read("assets/manifest.json")).unwrap();
    manifest["sprites"]["crate"]["anchor"] = json!([1, 3]);
    f.put("assets/manifest.json", manifest.to_string());
    assert_eq!(shots(&both), ["art.look TUNGSTEN_FIXTURE=hall"]);
    manifest["sheets"]["walk"]["anchor"] = json!([1, 4]);
    f.put("assets/manifest.json", manifest.to_string());
    assert_eq!(shots(&both), ["art.look TUNGSTEN_FIXTURE=hall"]);
    assert!(shots(&both).is_empty());

    // A shot deleted is shot again.
    let newest = kept()["rounds"].as_array().unwrap().len();
    std::fs::remove_dir_all(folder.join(format!("round-{newest}/scenes/props"))).unwrap();
    assert_eq!(shots(&both), ["props.pile"]);

    // A family it uses: `props` uses `art`, then `art`'s file changes.
    let mut props: Value = serde_json::from_slice(&f.read("tools/families/props.json")).unwrap();
    props["uses"] = json!(["art"]);
    f.put("tools/families/props.json", props.to_string());
    assert_eq!(shots(&both), ["props.pile"]);
    f.put("assets/sprites/crate.png", image([4, 4], RED, None));
    assert_eq!(
        shots(&both),
        ["art.look TUNGSTEN_FIXTURE=hall", "props.pile"]
    );

    // `--no-scenes` shoots none and shows none.
    f.put("assets/sprites/crate.png", image([4, 4], BLUE, None));
    let (written, shot) = shoot(
        &f,
        &ReviewArgs {
            scenes: SceneShots::None,
            ..both.clone()
        },
    );
    assert!(shot.is_empty());
    assert!(
        written.lines[0].ends_with("; scenes skipped"),
        "{}",
        written.lines[0]
    );
    let newest = kept()["rounds"].as_array().unwrap().len();
    let section =
        std::fs::read_to_string(folder.join(format!("round-{newest}/{SECTION}"))).unwrap();
    assert!(!section.contains("Scenes"));
    assert_eq!(kept()["rounds"][newest - 1]["scenes"], json!({}));

    // A shot that fails is shown and counted, what it wrote is cleared, the
    // run does not pass, and the next run shoots it again.
    let written = review_with(&f.game, &both, &mut |_, _, render_args, _| {
        let out = match render_args.shot {
            render::Shot::Frame(_) => render_args.out.clone(),
            render::Shot::Loop { .. } => render_args.out.join("0001.png"),
        };
        std::fs::write(out, "half a frame").unwrap();
        Ok(false)
    })
    .unwrap();
    assert!(!written.passed);
    assert!(written.lines[0].ends_with("; scenes: 0 shot, 0 kept, 1 failed"));
    let page = std::fs::read_to_string(folder.join(PAGE)).unwrap();
    assert!(page.contains("<h4><code>look</code></h4><p><span class=\"miss\">not shot</span>: its script did not pass: the lines the run printed say why</p>"));
    let newest = kept()["rounds"].as_array().unwrap().len();
    assert!(
        !folder
            .join(format!("round-{newest}/scenes/art/look.png"))
            .exists()
    );
    assert!(
        !folder
            .join(format!("round-{newest}/scenes/props/pile"))
            .exists()
    );
    assert_eq!(kept()["rounds"][newest - 1]["scenes"], json!({}));
    assert_eq!(
        shots(&both),
        ["art.look TUNGSTEN_FIXTURE=hall", "props.pile"]
    );

    // The file a `--scene` names, outside the family's folder.
    art["scenes"][0]["render"] = json!(["--scene", "levels/hall.json"]);
    f.put("tools/families/art.json", art.to_string());
    f.put("levels/hall.json", r#"{ "entities": [] }"#);
    assert_eq!(shots(&both), ["art.look TUNGSTEN_FIXTURE=hall"]);
    assert!(shots(&both).is_empty());
    f.put("levels/hall.json", r#"{ "entities": [{}] }"#);
    assert_eq!(shots(&both), ["art.look TUNGSTEN_FIXTURE=hall"]);
}

#[test]
fn reshoot_shoots_a_scene_whose_shot_stands_and_records_the_new_one() {
    let f = scene_game();
    let both = ReviewArgs {
        families: vec!["art".to_owned(), "props".to_owned()],
        ..ReviewArgs::default()
    };
    let again = ReviewArgs {
        scenes: SceneShots::Every,
        ..both.clone()
    };
    let folder = f.game.join(FOLDER).join("art+props");
    let look = |round: usize| -> Value {
        let record: Value =
            serde_json::from_str(&std::fs::read_to_string(folder.join(RECORD)).unwrap()).unwrap();
        record["rounds"][round - 1]["scenes"]["art.look"].clone()
    };
    shoot(&f, &both);
    // Nothing it is shot from changed, and each scene is shot again.
    let (written, shot) = shoot(&f, &again);
    assert_eq!(shot, ["art.look TUNGSTEN_FIXTURE=crypt", "props.pile"]);
    assert!(
        written.lines[0].ends_with("; scenes: 1 shot, 0 kept"),
        "{}",
        written.lines[0]
    );
    assert_eq!(look(1)["hash"], look(2)["hash"]);
    assert_eq!(
        (&look(1)["round"], &look(2)["round"]),
        (&json!(1), &json!(2))
    );
    // The next round keeps the new shots; redrawn, it takes its own.
    assert!(shoot(&f, &both).1.is_empty());
    assert_eq!(look(3)["round"], 2);
    let redrawn = ReviewArgs {
        no_round: true,
        ..again.clone()
    };
    assert_eq!(shoot(&f, &redrawn).1.len(), 2);
    assert_eq!(look(3)["round"], 3);

    // Where one fails, the shot it was to replace is no later round's: the
    // next shoots it, past a round that shows no scene too.
    let failed = review_with(&f.game, &again, &mut |_, _, _, _| Ok(false)).unwrap();
    assert!(!failed.passed);
    assert!(
        failed.lines[0].ends_with("; scenes: 0 shot, 0 kept, 1 failed"),
        "{}",
        failed.lines[0]
    );
    assert_eq!(look(4)["files"], json!([]));
    let without = ReviewArgs {
        scenes: SceneShots::None,
        ..both.clone()
    };
    assert!(shoot(&f, &without).1.is_empty());
    let (written, shot) = shoot(&f, &both);
    assert_eq!(shot, ["art.look TUNGSTEN_FIXTURE=crypt", "props.pile"]);
    assert!(written.passed);
    assert_eq!(look(6)["round"], 6);
    assert!(shoot(&f, &both).1.is_empty());
}

#[test]
fn a_loops_frames_play_in_frame_order() {
    let names = [
        "10010.png",
        "9990.png",
        "10000.png",
        "0001.png",
        "cover.png",
    ];
    assert_eq!(
        in_frame_order(names.map(str::to_owned).to_vec()),
        [
            "cover.png",
            "0001.png",
            "9990.png",
            "10000.png",
            "10010.png"
        ]
    );
}

#[test]
fn a_review_refuses_before_it_writes() {
    let f = game();
    let refused = |args: &ReviewArgs| format!("{:#}", review(&f.game, args).unwrap_err());
    assert_eq!(
        refused(&ReviewArgs {
            families: vec!["ghost".to_owned()],
            ..args()
        }),
        "no family `ghost`: the game's are art"
    );
    f.put("tools/families/props.json", r#"{ "builder": ["true"] }"#);
    assert_eq!(
        refused(&ReviewArgs {
            families: vec!["props".to_owned()],
            ..args()
        }),
        "props has no outputs in 'tools/outputs.json': `tungsten asset build props` first"
    );
    f.put("notes.json", r#"[{ "note": "Too dark." }]"#);
    assert_eq!(
        refused(&ReviewArgs {
            notes: Some(PathBuf::from("notes.json")),
            ..args()
        }),
        "--notes: round 1 has no round recorded before it to take them on"
    );
    f.put(
        "notes.json",
        r#"[{ "note": "Too dark.", "anwser": "No." }]"#,
    );
    let err = refused(&ReviewArgs {
        notes: Some(PathBuf::from("notes.json")),
        ..args()
    });
    assert!(
        err.ends_with("[0]: unknown field `anwser`: id, note and answer"),
        "{err}"
    );
    // A check's skip that matches none of the family's items.
    let mut art: Value = serde_json::from_str(&f.text("tools/families/art.json")).unwrap();
    art["checks"] = json!({ "loops": { "skip": ["sounds.gone*"] } });
    f.put("tools/families/art.json", art.to_string());
    assert_eq!(
        refused(&args()),
        "tools/families/art.json: checks.loops.skip: `sounds.gone*` matches no item"
    );
    assert!(!f.has("target"), "a refusal wrote");
}

#[test]
fn a_zoom_fits_256_pixels_from_2_to_8() {
    assert_eq!(zoom([4, 4]), 8);
    assert_eq!(zoom([48, 64]), 4);
    assert_eq!(zoom([100, 10]), 2);
    assert_eq!(zoom([200, 10]), 1);
    assert_eq!(zoom([1000, 1]), 1);
    assert_eq!(zoom([0, 0]), 8);
}

#[test]
fn a_diff_marks_each_changed_pixel_and_each_one_side_lacks() {
    let mut before = Rgba::filled([2, 1], RED);
    before.set(1, 0, BLUE);
    let after = Rgba::filled([3, 1], RED);
    let diff = diff(&before, &after);
    assert_eq!(diff.size, [3, 1]);
    assert_ne!(diff.get(0, 0), CHANGED);
    assert_eq!(diff.get(1, 0), CHANGED);
    assert_eq!(diff.get(2, 0), CHANGED);
}

#[test]
fn the_serial_lock_drops_before_a_review_serves() {
    let f = game();
    f.art(
        "tile.png",
        crate::generate::tests::rgba_png([2, 2], [90, 60, 30, 255]),
    );
    f.family(
        "tiles",
        json!({}),
        &json!([
            { "copy": ["assets/sprites/tile.png", "../art/tile.png"] },
            { "fragment": { "sprites": { "tile": { "path": "sprites/tile.png" } } } }
        ]),
    );
    // `main` takes the lock and hands it to the review, which drops it
    // once its page is written and then serves until the process ends.
    let held = crate::serial::hold(&f.game).unwrap();
    let game = f.game.clone();
    let serving = ReviewArgs {
        serve: true,
        port: Some(0),
        ..args()
    };
    let review = std::thread::spawn(move || run(&game, &serving, held));
    // A build takes the lock once the review drops it, within a minute.
    let (took, taken) = std::sync::mpsc::channel();
    let game = f.game.clone();
    std::thread::spawn(move || took.send(crate::serial::hold(&game)).unwrap());
    let held = taken
        .recv_timeout(std::time::Duration::from_secs(60))
        .expect("the review drops the lock")
        .unwrap();
    assert!(
        !review.is_finished(),
        "the review ended: {:?}",
        review.join().unwrap()
    );
    assert!(folder(&f).join(PAGE).exists());
    let tiles = crate::generate::BuildArgs {
        families: vec!["tiles".to_owned()],
        ..crate::generate::BuildArgs::default()
    };
    let outcome = crate::generate::build(&f.game, &tiles, &mut crate::level::write_file).unwrap();
    drop(held);
    assert!(outcome.lines[0].starts_with("tiles: wrote 1 of 1 files"));
    assert!(f.has("assets/sprites/tile.png"));
    assert!(
        !review.is_finished(),
        "the review stopped serving: {:?}",
        review.join().unwrap()
    );
}

/// Each `images/`, `files/` or `scenes/` path `look.md` names, as it names
/// them between backticks.
fn brief_paths(brief: &str) -> Vec<&str> {
    (brief.split('`').skip(1).step_by(2))
        .filter(|part| {
            ["images/", "files/", "scenes/"]
                .iter()
                .any(|top| part.starts_with(top))
        })
        .collect()
}

#[test]
fn a_round_writes_its_look_brief_the_rubric_and_the_direction() {
    let f = game();
    f.put("tools/direction.md", "# House style\n");
    review(&f.game, &args()).unwrap();
    let round = folder(&f).join("round-1");
    let brief = std::fs::read_to_string(round.join(look::BRIEF)).unwrap();
    let stamp = look::stamp(&round).unwrap();
    assert!(
        brief.starts_with(&format!("# Look: round 1\n\nStamp: `{stamp}`\n")),
        "{brief}"
    );
    for line in [
        "\nYou judge this round of a game's generated art with no other context. Every image and file named here is in this folder, by its path from it. `rubric.md` holds the owner's recorded verdicts as rules, and `direction.md` the game's house style, a copy of its `tools/direction.md`.".to_owned(),
        "\n## Family `art`\n".to_owned(),
        "\n- Brief: Oak planks with iron corners.\n".to_owned(),
        "\n- Palette: `#2b2118`, `#9c7a4bcc`\n".to_owned(),
        "\n- Checks: `art: checks: 4 passed, 2 missed`\n".to_owned(),
        "\n### `sprites.crate` (`files/assets/sprites/crate.png`)\n".to_owned(),
        "\n- Check miss: `palette sprites.crate: 16 pixels off the palette, the first #c81e1eff at (0, 0) of crate`\n".to_owned(),
        "\n- `crate`: 1x `images/crate.png`, 8x marked `images/crate@8x.png`\n".to_owned(),
        "\n### `sounds.beep` (`files/assets/sounds/beep.wav`)\n\n- `expect`: `{\"length\":[0.1,0.2]}`\n- Checks: no miss\n".to_owned(),
        "\nA miss is what the owner would send the round back for, one of these:\n".to_owned(),
        "\n- It breaks a rule in `rubric.md` or `direction.md` as the rule is written.".to_owned(),
        "\n- A defect: art cut by its frame's edge,".to_owned(),
        "\nLeave out the rest: taste,".to_owned(),
        format!("{{ \"round\": 1, \"stamp\": \"{stamp}\", \"items\": ["),
        "`tungsten asset review art --look <file>`".to_owned(),
    ] {
        assert!(brief.contains(&line), "{line}\n{brief}");
    }
    assert!(!brief.contains("\n- Direction:"), "{brief}");
    // Each image and file it names is the round's.
    let named = brief_paths(&brief);
    assert!(named.len() > 10, "{named:?}");
    for rel in named {
        assert!(round.join(rel).is_file(), "{rel}");
    }
    assert_eq!(
        std::fs::read_to_string(round.join(look::RUBRIC_FILE)).unwrap(),
        std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/art-rubric.md"
        ))
        .unwrap()
    );
    // The direction file's copy, in the stamp: a look given the folder
    // alone reads the house style it was drawn to.
    assert_eq!(
        std::fs::read_to_string(round.join(look::DIRECTION_FILE)).unwrap(),
        "# House style\n"
    );
    std::fs::write(round.join(look::DIRECTION_FILE), "# Another style\n").unwrap();
    assert_ne!(look::stamp(&round).unwrap(), stamp);
}

/// `family`'s file in `f`, its `look` set to `path`.
fn name_look(f: &Fixture, family: &str, path: &str) {
    let rel = format!("tools/families/{family}.json");
    let mut fields: Value = serde_json::from_slice(&f.read(&rel)).unwrap();
    fields["look"] = json!(path);
    f.put(&rel, fields.to_string());
}

#[test]
fn a_round_copies_each_look_file_its_families_name_once() {
    let f = scene_game();
    f.put("tools/direction.md", "# House style\n");
    f.put("tools/ui.md", "# The screens\n");
    f.put("docs/world.md", "# The world\n");
    let args = ReviewArgs {
        families: vec!["art".to_owned(), "props".to_owned()],
        scenes: SceneShots::None,
        ..ReviewArgs::default()
    };
    let round = |n: u32| f.game.join(FOLDER).join(format!("art+props/round-{n}"));
    let brief = |n: u32| std::fs::read_to_string(round(n).join(look::BRIEF)).unwrap();
    // One file, however each family writes its path.
    name_look(&f, "art", "tools/ui.md");
    name_look(&f, "props", "./tools/../tools/ui.md");
    review(&f.game, &args).unwrap();
    let copy = round(1).join("ui.md");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), "# The screens\n");
    let one = brief(1);
    let line = "\n- Look file: `ui.md`, the rules of this family's art, a copy of the game's `tools/ui.md`\n";
    let sections: Vec<&str> = one.split("\n## ").collect();
    assert!(
        sections[1].starts_with("Family `art`") && sections[1].contains(line),
        "{one}"
    );
    assert!(
        sections[2].starts_with("Family `props`") && sections[2].contains(line),
        "{one}"
    );
    assert!(one.contains("\n- It breaks a rule in `rubric.md` or `direction.md`, or in the look file its family's section names, `ui.md`, as the rule is written."), "{one}");
    // An answer to an older text of it is stale.
    let stamp = look::stamp(&round(1)).unwrap();
    assert!(one.contains(&stamp));
    std::fs::write(&copy, "# Other screens\n").unwrap();
    assert_ne!(look::stamp(&round(1)).unwrap(), stamp);

    // A family's section names its own alone, and the rule each.
    name_look(&f, "props", "docs/world.md");
    review(&f.game, &args).unwrap();
    assert!(round(2).join("ui.md").is_file() && round(2).join("world.md").is_file());
    let two = brief(2);
    let props = two.split("\n## ").nth(2).unwrap();
    assert!(
        props.contains("`docs/world.md`\n") && !props.contains("ui.md"),
        "{props}"
    );
    assert!(
        two.contains("names, `ui.md` or `world.md`, as the rule is written."),
        "{two}"
    );
}

#[test]
fn a_look_file_its_copy_cannot_take_the_name_of_is_refused_before_a_write() {
    let f = scene_game();
    let args = ReviewArgs {
        families: vec!["art".to_owned(), "props".to_owned()],
        ..ReviewArgs::default()
    };
    let refused = || format!("{:#}", review(&f.game, &args).unwrap_err());
    name_look(&f, "art", "tools/gone.md");
    assert_eq!(
        refused(),
        "tools/families/art.json: look: `tools/gone.md` is no file in the game's folder"
    );
    // A folder is no file.
    name_look(&f, "art", "tools/families");
    assert!(refused().ends_with("look: `tools/families` is no file in the game's folder"));
    for path in ["tools/.ui.md", "tools/Thumbs.db", "tools/desktop.ini"] {
        f.put(path, "x");
        name_look(&f, "art", path);
        assert_eq!(
            refused(),
            format!(
                "tools/families/art.json: look: `{path}` has a name a look's stamp leaves out, a dotfile's or a desktop's: rename it"
            )
        );
    }
    for (path, own) in [
        ("docs/look.md", "look.md"),
        ("docs/Rubric.md", "rubric.md"),
        ("docs/direction.md", "direction.md"),
        ("docs/ROUND.HTML", "round.html"),
        ("docs/files", "files"),
        ("docs/before", "before"),
        ("docs/images", "images"),
        ("docs/scenes", "scenes"),
    ] {
        f.put(path, "x");
        name_look(&f, "art", path);
        assert_eq!(
            refused(),
            format!(
                "tools/families/art.json: look: `{path}` has the name of a round's own `{own}`: rename it"
            )
        );
    }
    f.put("tools/ui.md", "x");
    f.put("docs/UI.md", "x");
    name_look(&f, "art", "tools/ui.md");
    name_look(&f, "props", "docs/UI.md");
    assert_eq!(
        refused(),
        "tools/families/props.json: look: `docs/UI.md` has the name of another look file, `tools/ui.md`: rename one"
    );
    assert!(!f.has("target"), "a refusal wrote");
}

#[test]
fn a_look_records_on_its_round_while_the_rounds_files_give_its_stamp() {
    let f = game();
    review(&f.game, &args()).unwrap();
    let folder = folder(&f);
    let one = folder.join("round-1");
    let brief = std::fs::read_to_string(one.join(look::BRIEF)).unwrap();
    for line in [
        "`rubric.md` holds the owner's recorded verdicts as rules; the game has no `tools/direction.md`.",
        "\n- It breaks a rule in `rubric.md` as the rule is written.",
    ] {
        assert!(brief.contains(line), "{line}\n{brief}");
    }
    assert!(!one.join(look::DIRECTION_FILE).exists());
    let stamp_one = look::stamp(&one).unwrap();
    let answer = |name: &str, round: u32, stamp: &str, items: Value| -> PathBuf {
        let path = f.root.join(format!("{name}.json"));
        std::fs::write(
            &path,
            json!({ "round": round, "stamp": stamp, "items": items }).to_string(),
        )
        .unwrap();
        path
    };
    let looked = |path: &Path| ReviewArgs {
        look: Some(path.to_owned()),
        ..args()
    };
    let refused = |path: &Path| format!("{:#}", review(&f.game, &looked(path)).unwrap_err());
    let items = json!([
        { "id": "sprites.crate", "reads": "a red square", "miss": "no planks or iron corners: the brief's crate reads as a red tile" },
        { "id": "sounds.beep", "reads": "a short beep" }
    ]);

    // Refused: a round not recorded, an item not the round's, one twice.
    let path = answer("nine", 9, &stamp_one, items.clone());
    assert_eq!(
        refused(&path),
        format!(
            "--look '{}': round 9 is not in '{}', whose rounds are 1",
            path.display(),
            folder.join(RECORD).display()
        )
    );
    let path = answer(
        "unknown",
        1,
        &stamp_one,
        json!([{ "id": "sprites.nope", "reads": "x" }]),
    );
    assert_eq!(
        refused(&path),
        format!(
            "--look '{}': `sprites.nope` is no item of round 1",
            path.display()
        )
    );
    let path = answer(
        "twice",
        1,
        &stamp_one,
        json!([{ "id": "sounds.beep", "reads": "x" }, { "id": "sounds.beep", "reads": "y" }]),
    );
    assert_eq!(
        refused(&path),
        format!(
            "--look '{}': `sounds.beep` is answered twice",
            path.display()
        )
    );

    // Recorded: the round's files as they were, the look in the record
    // and on the page after the round's section.
    let snapshot = |dir: &Path| -> Vec<(String, Vec<u8>)> {
        (files_under(dir).unwrap().into_iter())
            .map(|rel| {
                let bytes = std::fs::read(dir.join(&rel)).unwrap();
                (rel, bytes)
            })
            .collect()
    };
    let before = snapshot(&one);
    let path = answer("one", 1, &stamp_one, items.clone());
    let written = review(&f.game, &looked(&path)).unwrap();
    assert_eq!(
        written.lines,
        [
            "art: look: 2 read, 1 missed".to_owned(),
            format!("round 1: '{}'", folder.join(PAGE).display())
        ]
    );
    assert!(written.passed);
    assert_eq!(snapshot(&one), before);
    assert_eq!(
        record(&f)["rounds"][0]["look"],
        json!({ "stamp": stamp_one, "items": items })
    );
    let page = std::fs::read_to_string(folder.join(PAGE)).unwrap();
    let section = page
        .find("<section class=\"round\" id=\"round-1\">")
        .unwrap();
    let table = page.find("<h3>Look</h3>").unwrap();
    assert!(section < table);
    assert!(page[table..].contains("<td class=\"miss\">no planks or iron corners: the brief&#39;s crate reads as a red tile</td>"));

    // A newer round leaves it on round 1.
    review(&f.game, &args()).unwrap();
    let kept = record(&f);
    assert_eq!(kept["rounds"][0]["look"]["stamp"], json!(stamp_one));
    assert!(kept["rounds"][1].get("look").is_none());
    let page = std::fs::read_to_string(folder.join(PAGE)).unwrap();
    let two_at = page.find("id=\"round-2\"").unwrap();
    let one_at = page.find("id=\"round-1\"").unwrap();
    let table = page.find("<h3>Look</h3>").unwrap();
    assert!(two_at < one_at && one_at < table);

    // A later answer on round 1 takes its look's place.
    let path = answer(
        "again",
        1,
        &stamp_one,
        json!([{ "id": "sprites.crate", "reads": "a crate" }]),
    );
    review(&f.game, &looked(&path)).unwrap();
    assert_eq!(
        record(&f)["rounds"][0]["look"],
        json!({ "stamp": stamp_one, "items": [{ "id": "sprites.crate", "reads": "a crate" }] })
    );

    // Round 2's look holds through a redraw over the same files; a redraw
    // over a changed one drops it, and the answer is stale.
    let two = folder.join("round-2");
    let stamp_two = look::stamp(&two).unwrap();
    let path = answer(
        "two",
        2,
        &stamp_two,
        json!([{ "id": "sprites.crate", "reads": "a red square" }]),
    );
    review(&f.game, &looked(&path)).unwrap();
    let redraw = ReviewArgs {
        no_round: true,
        ..args()
    };
    review(&f.game, &redraw).unwrap();
    assert_eq!(look::stamp(&two).unwrap(), stamp_two);
    assert_eq!(record(&f)["rounds"][1]["look"]["stamp"], json!(stamp_two));
    f.put("assets/sprites/crate.png", image([4, 4], BLUE, None));
    review(&f.game, &redraw).unwrap();
    assert!(record(&f)["rounds"][1].get("look").is_none());
    assert_eq!(
        refused(&path),
        format!(
            "--look '{}': round 2's files no longer give the stamp the look judged: the round was redrawn, or a file in '{}' changed, since; look at it again",
            path.display(),
            two.display()
        )
    );
    assert_eq!(record(&f)["rounds"][0]["look"]["stamp"], json!(stamp_one));
}

#[test]
fn a_review_shows_a_named_sheets_frames() {
    let f = game();
    let mut gate = Rgba::filled([16, 4], RED);
    for y in 0..4 {
        for x in 4..16 {
            gate.set(x, y, if x < 8 { BLUE } else { RED });
        }
    }
    f.put("assets/sprites/gate.png", png::encode(&gate).unwrap());
    let mut manifest: Value = serde_json::from_slice(&f.read("assets/manifest.json")).unwrap();
    // Three named frames of an image of four, and a sprite that has the name
    // a fourth would, were they numbered.
    manifest["sheets"]["gate"] = json!({
        "path": "sprites/gate.png",
        "frame": [4, 4],
        "names": ["shut", "open", "ajar"]
    });
    manifest["sprites"]["gate_3"] = json!({ "path": "sprites/rock.png" });
    f.put("assets/manifest.json", manifest.to_string());
    let mut owned: Value = serde_json::from_slice(&f.read("tools/outputs.json")).unwrap();
    owned["art"]["files"] = json!(["assets/sprites/gate.png"]);
    owned["art"]["entries"] = json!([]);
    f.put("tools/outputs.json", owned.to_string());
    let family = json!({ "builder": ["python3", "-B", "tools/art.py", "--out", "{out}"] });
    f.put("tools/families/art.json", family.to_string());
    let written = review(&f.game, &args()).unwrap();
    assert_eq!(
        written.lines[0],
        "art: 1 items, 1 files; nothing to compare with"
    );
    let folder = folder(&f);
    let page = std::fs::read_to_string(folder.join(PAGE)).unwrap();
    let frames: Vec<String> = (paths(&page).into_iter())
        .filter(|path| path.contains("images/gate_") && !path.contains('@'))
        .collect();
    let names = ["gate_shut", "gate_open", "gate_ajar"];
    assert_eq!(
        frames,
        names.map(|name| format!("round-1/images/{name}.png"))
    );
    let shown = decoded(&folder.join("round-1/images/gate_open.png"));
    assert_eq!(shown.get(0, 0), BLUE);
}
