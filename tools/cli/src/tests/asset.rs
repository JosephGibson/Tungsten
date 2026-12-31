//! `tungsten asset add` against bare game folders: a manifest, a
//! `tungsten.json` naming it and a `Cargo.toml`, the art in a folder
//! beside the game. No test runs the game's check: each calls [`add_in`],
//! the command below it, staging in the fixture's own `tmp/`, which every
//! call must leave empty.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use tungsten_core::assets::ResolvedManifest;

use super::*;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A temp folder holding `game/`, a game whose `assets/manifest.json` is
/// `manifest`; `art/`, an empty folder outside it; and `tmp/`, where the
/// command stages its entries.
struct Fixture {
    root: PathBuf,
    game: PathBuf,
    art: PathBuf,
    tmp: PathBuf,
}

impl Fixture {
    fn new(manifest: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("tungsten_asset_{}_{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let game = root.join("game");
        std::fs::create_dir_all(game.join("assets/sprites")).unwrap();
        std::fs::create_dir_all(root.join("art")).unwrap();
        std::fs::create_dir_all(root.join("tmp")).unwrap();
        std::fs::write(game.join("assets/manifest.json"), manifest).unwrap();
        std::fs::write(game.join("Cargo.toml"), "[package]\nname = \"bare\"\n").unwrap();
        std::fs::write(
            game.join("tungsten.json"),
            r#"{ "assets": { "manifest": "assets/manifest.json" } }"#,
        )
        .unwrap();
        let root = root.canonicalize().unwrap();
        Self {
            game: root.join("game"),
            art: root.join("art"),
            tmp: root.join("tmp"),
            root,
        }
    }

    /// Writes `bytes` to the art file `name`, returning its path.
    fn art(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.art.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    /// Writes `bytes` to `rel` under the game's folder.
    fn put(&self, rel: &str, bytes: &[u8]) {
        let path = self.game.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    fn read(&self, rel: &str) -> Vec<u8> {
        std::fs::read(self.game.join(rel)).unwrap()
    }

    fn manifest(&self) -> String {
        std::fs::read_to_string(self.game.join("assets/manifest.json")).unwrap()
    }

    /// Every folder, file and link under the temp folder, each file with
    /// its bytes and each link with where it leads, so a refusal can be
    /// held to changing nothing.
    fn tree(&self) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
        fn walk(dir: &Path, out: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                let kind = entry.file_type().unwrap();
                if kind.is_symlink() {
                    let to = std::fs::read_link(&path).unwrap();
                    out.insert(path, Some(to.into_os_string().into_encoded_bytes()));
                } else if kind.is_dir() {
                    out.insert(path.clone(), None);
                    walk(&path, out);
                } else {
                    out.insert(path.clone(), Some(std::fs::read(&path).unwrap()));
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.root, &mut out);
        out
    }

    /// `asset add` through `write`, staging in `tmp/`, which it must
    /// leave empty whatever the result.
    fn add_with(&self, args: &AddArgs, write: &mut Writer<'_>) -> anyhow::Result<String> {
        let result = add_in(&self.game, args, write, &self.tmp);
        let left: Vec<PathBuf> = (std::fs::read_dir(&self.tmp).unwrap().flatten())
            .map(|entry| entry.path())
            .collect();
        assert!(left.is_empty(), "the staging folder stays: {left:?}");
        result
    }

    fn add(&self, args: &AddArgs) -> anyhow::Result<String> {
        self.add_with(args, &mut write_file)
    }

    /// `args`' refusal, which must change no file or folder.
    fn refused(&self, args: &AddArgs) -> String {
        let before = self.tree();
        let err = self.add(args).unwrap_err();
        assert_eq!(self.tree(), before, "{err:#}: nothing changed");
        format!("{err:#}")
    }

    fn load(&self) -> ResolvedManifest {
        ResolvedManifest::load(self.game.join("assets/manifest.json")).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// A PNG's signature and header chunk for a `width` × `height` image,
/// what `png_size` reads; no pixels, which no test decodes.
fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    // Bit depth 8, RGBA, then the chunk's CRC, which `png_size` skips.
    bytes.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    bytes
}

/// 03's walker, an Aseprite file of 64 frames of 48 × 64, 16 tags and the
/// slices `anchor`, `hurt` and `head`.
fn walker() -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/03_fixtures/assets/sprites/hand/walker.aseprite"),
    )
    .unwrap()
}

/// An Aseprite file of two empty frames of 4 × 4, no layer and no tag,
/// whose slice `anchor` has one key, at frame `key`, pivoted at (2, 3).
fn anchored(key: u32) -> Vec<u8> {
    let mut slice = Vec::new();
    for word in [1_u32, 2, 0] {
        // One key; flags: a pivot; reserved.
        slice.extend_from_slice(&word.to_le_bytes());
    }
    slice.extend_from_slice(&6_u16.to_le_bytes());
    slice.extend_from_slice(b"anchor");
    slice.extend_from_slice(&key.to_le_bytes());
    for at in [0_i32, 0] {
        slice.extend_from_slice(&at.to_le_bytes());
    }
    for side in [4_u32, 4] {
        slice.extend_from_slice(&side.to_le_bytes());
    }
    for pivot in [2_i32, 3] {
        slice.extend_from_slice(&pivot.to_le_bytes());
    }
    let mut chunk = ((6 + slice.len()) as u32).to_le_bytes().to_vec();
    chunk.extend_from_slice(&0x2022_u16.to_le_bytes());
    chunk.extend_from_slice(&slice);
    let frame = |chunks: &[u8], count: u16| {
        let mut out = ((16 + chunks.len()) as u32).to_le_bytes().to_vec();
        out.extend_from_slice(&0xF1FA_u16.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&100_u16.to_le_bytes());
        out.extend_from_slice(&[0, 0]);
        out.extend_from_slice(&u32::from(count).to_le_bytes());
        out.extend_from_slice(chunks);
        out
    };
    let mut body = frame(&chunk, 1);
    body.extend(frame(&[], 0));
    let mut file = vec![0_u8; 128];
    file[0..4].copy_from_slice(&((128 + body.len()) as u32).to_le_bytes());
    for (at, word) in [
        (4, 0xA5E0_u16),
        (6, 2),
        (8, 4),
        (10, 4),
        (12, 32),
        (18, 100),
    ] {
        file[at..at + 2].copy_from_slice(&word.to_le_bytes());
    }
    file.extend(body);
    file
}

/// A writer whose `at`-th write fails as a full disk would, the others
/// written.
fn fail_at(at: usize) -> impl FnMut(&Path, Option<&[u8]>) -> anyhow::Result<()> {
    let mut calls = 0;
    move |path: &Path, bytes: Option<&[u8]>| {
        calls += 1;
        if calls == at {
            anyhow::bail!("the disk is full");
        }
        write_file(path, bytes)
    }
}

/// `asset add <files> --no-check`.
fn args(files: &[PathBuf]) -> AddArgs {
    AddArgs {
        files: files.to_vec(),
        id: None,
        into: None,
        frame: None,
        count: None,
        filter: None,
        anchor: None,
        replace: false,
        dry_run: false,
        no_check: true,
    }
}

/// The sprite and animation IDs a report prints, a frame range expanded.
fn printed(report: &str) -> (Vec<String>, Vec<String>) {
    let (mut sprites, mut clips) = (Vec::new(), Vec::new());
    for line in report.lines() {
        if let Some(rest) = line.strip_prefix("  sprites ") {
            let ids = rest.split(':').next().unwrap();
            let (first, last) = ids.split_once(" to ").unwrap();
            let (stem, from) = first.rsplit_once('_').unwrap();
            let to = last.rsplit_once('_').unwrap().1;
            let (from, to): (u32, u32) = (from.parse().unwrap(), to.parse().unwrap());
            sprites.extend((from..=to).map(|n| format!("{stem}_{n}")));
        } else if let Some(rest) = line.strip_prefix("  sprite ") {
            sprites.push(rest.split(':').next().unwrap().to_owned());
        } else if let Some(rest) = line.strip_prefix("  animation ") {
            clips.push(rest.split(':').next().unwrap().to_owned());
        }
    }
    (sprites, clips)
}

const NOT_CHECKED: &str = "not checked: tungsten check loads the files in the game's own build";

const MANIFEST: &str = r#"{
  "sprites": {
    "rock": { "path": "sprites/rock.png", "filter": "nearest" }
  },
  "sounds": {}
}
"#;

#[test]
fn a_png_is_a_sprite_and_with_a_frame_a_sheet() {
    let fx = Fixture::new(MANIFEST);
    fx.put("assets/sprites/rock.png", &png(16, 16));
    // A sprite, its ID from its file's name, an anchor given.
    let hero = fx.art("Hero Idle.png", &png(32, 32));
    let report = fx
        .add(&AddArgs {
            anchor: Some([16.0, 30.5]),
            ..args(std::slice::from_ref(&hero))
        })
        .unwrap();
    assert_eq!(
        report,
        format!(
            "wrote assets/sprites/hero_idle.png, a copy of {}\n\
             listed sprites.hero_idle in assets/manifest.json: {{ \"path\": \"sprites/hero_idle.png\", \"filter\": \"nearest\", \"anchor\": [16, 30.5] }}\n  \
             sprite hero_idle: 32 \u{d7} 32\n{NOT_CHECKED}",
            hero.display()
        )
    );
    assert_eq!(fx.read("assets/sprites/hero_idle.png"), png(32, 32));
    // A sheet, into a section the manifest lacks, which goes last.
    let walk = fx.art("walk.png", &png(64, 32));
    let report = fx
        .add(&AddArgs {
            frame: Some([16, 16]),
            filter: Some(FilterMode::Linear),
            ..args(std::slice::from_ref(&walk))
        })
        .unwrap();
    assert!(
        report.ends_with(&format!(
            "listed sheets.walk in assets/manifest.json: {{ \"path\": \"sprites/walk.png\", \"frame\": [16, 16], \"filter\": \"linear\" }}\n  \
             sprites walk_0 to walk_7: 8 frames of 16 \u{d7} 16\n{NOT_CHECKED}"
        )),
        "{report}"
    );
    assert_eq!(fx.read("assets/sprites/walk.png"), png(64, 32));
    // The manifest keeps every byte it had: each entry sits at its
    // section's indent.
    assert_eq!(
        fx.manifest(),
        r#"{
  "sprites": {
    "rock": { "path": "sprites/rock.png", "filter": "nearest" },
    "hero_idle": { "path": "sprites/hero_idle.png", "filter": "nearest", "anchor": [16, 30.5] }
  },
  "sounds": {},
  "sheets": {
    "walk": { "path": "sprites/walk.png", "frame": [16, 16], "filter": "linear" }
  }
}
"#
    );
    // A sheet's `--count` takes its first frames, and a second sheet goes
    // after the first.
    let run = fx.art("run.png", &png(64, 32));
    let report = fx
        .add(&AddArgs {
            frame: Some([16, 16]),
            count: Some(6),
            ..args(std::slice::from_ref(&run))
        })
        .unwrap();
    assert!(
        report.contains("\"frame\": [16, 16], \"count\": 6, \"filter\": \"nearest\" }\n  sprites run_0 to run_5: 6 frames of 16 \u{d7} 16"),
        "{report}"
    );
    assert!(fx.manifest().contains(
        "\"filter\": \"linear\" },\n    \"run\": { \"path\": \"sprites/run.png\", \"frame\": [16, 16], \"count\": 6, \"filter\": \"nearest\" }\n  }\n}"
    ));
    // Each printed ID resolves with the game's manifest.
    let manifest = fx.load();
    let (sprites, clips) = printed(&report);
    assert_eq!(sprites.len(), 6);
    assert!(clips.is_empty());
    for id in sprites
        .iter()
        .chain(["hero_idle".to_owned(), "walk_7".to_owned()].iter())
    {
        assert!(manifest.sprites.contains_key(id), "{id}");
    }
    assert_eq!(manifest.sprites["hero_idle"].anchor, Some([16.0, 30.5]));
    assert_eq!(manifest.sprites["walk_7"].rect, Some([48, 16, 16, 16]));
    assert!(!manifest.sprites.contains_key("run_6"));
}

#[test]
fn an_aseprite_file_lists_its_frames_clips_points_and_boxes() {
    let fx = Fixture::new(MANIFEST);
    fx.put("assets/sprites/rock.png", &png(16, 16));
    let file = fx.art("walker.aseprite", &walker());
    let report = fx
        .add(&AddArgs {
            into: Some(PathBuf::from("sprites/hand")),
            ..args(std::slice::from_ref(&file))
        })
        .unwrap();
    let lines: Vec<&str> = report.lines().collect();
    assert_eq!(
        lines[..3],
        [
            format!(
                "wrote assets/sprites/hand/walker.aseprite, a copy of {}",
                file.display()
            ),
            "listed aseprite.walker in assets/manifest.json: { \"path\": \"sprites/hand/walker.aseprite\", \"filter\": \"nearest\" }".to_owned(),
            "  sprites walker_0 to walker_63: 64 frames of 48 \u{d7} 64, anchored by its `anchor` slice".to_owned(),
        ]
    );
    // A line a clip, its frames, pace and end: 03's walker idles on two
    // frames of 400 ms and walks on six of 100, each tag looping.
    assert_eq!(
        lines[3],
        "  animation walker_idle_e: 2 frames of 400 ms, looping"
    );
    for line in &lines[3..19] {
        let pace = if line.contains("_idle_") {
            ": 2 frames of 400 ms, looping"
        } else {
            ": 6 frames of 100 ms, looping"
        };
        assert!(
            line.starts_with("  animation walker_") && line.ends_with(pace),
            "{line}"
        );
    }
    assert_eq!(lines[19], "  points and boxes head, hurt");
    assert_eq!(lines[20], NOT_CHECKED);
    assert_eq!(fx.read("assets/sprites/hand/walker.aseprite"), walker());
    assert!(fx.manifest().ends_with(
        "  \"sounds\": {},\n  \"aseprite\": {\n    \"walker\": { \"path\": \"sprites/hand/walker.aseprite\", \"filter\": \"nearest\" }\n  }\n}\n"
    ));
    // Every printed ID resolves: the frames as sprites, each tag's clip,
    // in the file's order.
    let manifest = fx.load();
    let (sprites, clips) = printed(&report);
    assert_eq!(sprites.len(), 64);
    assert_eq!(clips.len(), 16);
    assert_eq!(clips[0], "walker_idle_e");
    assert_eq!(clips[15], "walker_walk_ne");
    for id in &sprites {
        let sprite = &manifest.sprites[id];
        assert_eq!(sprite.rect.map(|rect| [rect[2], rect[3]]), Some([48, 64]));
        assert!(sprite.anchor.is_some(), "{id}");
        assert_eq!(sprite.points.keys().collect::<Vec<_>>(), ["head", "hurt"]);
        assert_eq!(sprite.boxes.keys().collect::<Vec<_>>(), ["head", "hurt"]);
    }
    for id in &clips {
        assert!(manifest.clips.contains_key(id), "{id}");
    }
    // And no clip goes unprinted.
    assert_eq!(manifest.clips.len(), clips.len());
}

#[test]
fn refusals_name_their_cause_and_write_nothing() {
    let fx = Fixture::new(MANIFEST);
    fx.put("assets/sprites/rock.png", &png(16, 16));
    fx.put("assets/sprites/crate.png", &png(16, 16));
    // A taken ID.
    let rock = fx.art("rock.png", &png(16, 16));
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&rock))),
        format!(
            "`rock` is taken: the manifest lists sprites.rock; `--replace` copies '{}' over its file, or `--id` names the new entry another",
            rock.display()
        )
    );
    // A frame larger than the image, and a count past its cells, in
    // core's words.
    let walk = fx.art("walk.png", &png(32, 32));
    assert_eq!(
        fx.refused(&AddArgs {
            frame: Some([64, 16]),
            ..args(std::slice::from_ref(&walk))
        }),
        format!(
            "'{}': sheet 'walk' is invalid: `frame` 64x16 is larger than its image (32x32)",
            walk.display()
        )
    );
    assert_eq!(
        fx.refused(&AddArgs {
            frame: Some([16, 16]),
            count: Some(5),
            ..args(std::slice::from_ref(&walk))
        }),
        format!(
            "'{}': sheet 'walk' is invalid: `count` 5 is past its 4 cells (2 x 2 of 16x16)",
            walk.display()
        )
    );
    // An unknown extension: images only.
    let jump = fx.art("jump.wav", b"RIFF");
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&jump))),
        format!(
            "'{}' is no PNG or Aseprite file: `asset add` takes .png, .aseprite and .ase files",
            jump.display()
        )
    );
    // A stem that cannot normalise.
    let numbered = fx.art("2024.png", &png(8, 8));
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&numbered))),
        format!(
            "'{}' makes no ID: its name `2024` needs a letter or digit, and a letter first; give one with `--id <id>`",
            numbered.display()
        )
    );
    // `--id` with two files, or one that is no ID.
    let gem = fx.art("gem.png", &png(8, 8));
    assert_eq!(
        fx.refused(&AddArgs {
            id: Some("bling".to_owned()),
            ..args(&[gem.clone(), walk.clone()])
        }),
        "`--id` names one file's entry, and 2 files are given: add the others apart, or by their own names"
    );
    assert_eq!(
        fx.refused(&AddArgs {
            id: Some("Big Gem".to_owned()),
            ..args(std::slice::from_ref(&gem))
        }),
        "`--id Big Gem` is no ID: lowercase letters, digits and single `_`s, a letter first, as `big_gem`"
    );
    // Two files that make one ID.
    let other_gem = fx.art("Gem.PNG", &png(8, 8));
    assert_eq!(
        fx.refused(&args(&[gem.clone(), other_gem.clone()])),
        format!(
            "'{}' and '{}' both make the ID `gem`: add one apart, naming it with `--id`",
            gem.display(),
            other_gem.display()
        )
    );
    // Another file at the copy's place.
    let crate_art = fx.art("crate.png", &png(24, 24));
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&crate_art))),
        "'assets/sprites/crate.png' is there already and holds other bytes; nothing written. `--id` names the entry another, or `--into` puts its copy in another folder"
    );
    // `--frame` on an Aseprite file, whose frames are its own.
    let file = fx.art("walker.aseprite", &walker());
    assert_eq!(
        fx.refused(&AddArgs {
            frame: Some([48, 64]),
            ..args(std::slice::from_ref(&file))
        }),
        format!(
            "'{}' is an Aseprite file, whose frames, tags and anchor come from the file: `--frame` is for a PNG",
            file.display()
        )
    );
    // A file that is not what its name says.
    let fake = fx.art("fake.png", b"GIF89a, not a PNG at all");
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&fake))),
        format!("'{}' is not a PNG", fake.display())
    );
    let broken = fx.art("broken.aseprite", &walker()[..100]);
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&broken))),
        format!(
            "aseprite 'broken' is invalid: '{}': the header: the file ends inside it",
            broken.display()
        )
    );
    // `--count` alone, and `--replace` with a field.
    assert_eq!(
        fx.refused(&AddArgs {
            count: Some(2),
            ..args(std::slice::from_ref(&walk))
        }),
        "`--count` counts a sheet's frames: give `--frame <w>x<h>` too"
    );
    assert_eq!(
        fx.refused(&AddArgs {
            replace: true,
            filter: Some(FilterMode::Linear),
            anchor: Some([1.0, 2.0]),
            ..args(std::slice::from_ref(&rock))
        }),
        "`--replace` copies over a listed entry's file and changes no manifest byte, so `--filter` and `--anchor` cannot go with it: edit the entry by hand"
    );
    // A refusal among accepted files refuses them all.
    assert!(
        fx.refused(&args(&[gem.clone(), rock.clone()]))
            .starts_with("`rock` is taken")
    );
}

#[test]
fn an_id_the_game_registers_is_taken() {
    let manifest = r#"{
  "sprites": { "dot": { "path": "sprites/dot.png" } },
  "sheets": { "walk": { "path": "sprites/walk.png", "frame": [16, 16] } },
  "animations": { "hero_idle_e": { "path": "animations/idle.json" } }
}
"#;
    let fx = Fixture::new(manifest);
    fx.put("assets/sprites/dot.png", &png(8, 8));
    fx.put("assets/sprites/walk.png", &png(32, 16));
    fx.put("assets/animations/idle.json", b"{}");
    // A sprite a sheet's frame is.
    let walk_0 = fx.art("walk_0.png", &png(16, 16));
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&walk_0))),
        format!(
            "'{}' registers the sprite `walk_0`, an ID sheets.walk takes already; `--id` names its entry another",
            walk_0.display()
        )
    );
    // An Aseprite file's clip an animation file is.
    let hero = fx.art("hero.aseprite", &walker());
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&hero))),
        format!(
            "'{}' registers the animation `hero_idle_e`, an ID animations.hero_idle_e takes already; `--id` names its entry another",
            hero.display()
        )
    );
    // An ID one image section lists is taken in the others: a sheet `dot`
    // beside the sprite `dot`, a sprite `walk` beside the sheet `walk`.
    let dots = fx.art("dot.png", &png(8, 4));
    assert_eq!(
        fx.refused(&AddArgs {
            frame: Some([4, 4]),
            into: Some(PathBuf::from("sheets")),
            ..args(std::slice::from_ref(&dots))
        }),
        format!(
            "`dot` is taken: the manifest lists sprites.dot; `--replace` copies '{}' over its file, or `--id` names the new entry another",
            dots.display()
        )
    );
    let walk = fx.art("walk.png", &png(32, 16));
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&walk))),
        format!(
            "`walk` is taken: the manifest lists sheets.walk; `--replace` copies '{}' over its file, or `--id` names the new entry another",
            walk.display()
        )
    );
    // `--replace` takes no file of another kind.
    let dot = fx.art("dot.aseprite", &anchored(0));
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&dot))),
        "`dot` is taken: the manifest lists sprites.dot; `--id` names the new entry another"
    );
}

#[test]
fn an_id_two_files_register_is_taken() {
    let fx = Fixture::new(MANIFEST);
    fx.put("assets/sprites/rock.png", &png(16, 16));
    let zap_0 = fx.art("zap_0.png", &png(16, 16));
    let zap = fx.art("zap.aseprite", &walker());
    assert_eq!(
        fx.refused(&args(&[zap_0.clone(), zap.clone()])),
        format!(
            "'{}' registers the sprite `zap_0`, an ID '{}' takes too; add one apart, naming it with `--id`",
            zap.display(),
            zap_0.display()
        )
    );
}

#[test]
fn an_anchor_keyed_past_frame_0_is_refused_in_cores_words() {
    let fx = Fixture::new(MANIFEST);
    fx.put("assets/sprites/rock.png", &png(16, 16));
    let late = fx.art("late.aseprite", &anchored(1));
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&late))),
        format!(
            "'{}': aseprite 'late' is invalid: slice `anchor`'s first key is at frame 1; an anchor's is at frame 0",
            late.display()
        )
    );
    // Keyed at frame 0, the same file adds: each frame anchored, one
    // looping clip over both.
    let early = fx.art("early.aseprite", &anchored(0));
    let report = fx.add(&args(std::slice::from_ref(&early))).unwrap();
    assert!(
        report.contains(
            "\n  sprites early_0 to early_1: 2 frames of 4 \u{d7} 4, anchored by its `anchor` slice\n  animation early: 2 frames of 100 ms, looping\n"
        ),
        "{report}"
    );
    assert_eq!(fx.load().sprites["early_1"].anchor, Some([2.0, 3.0]));
}

#[test]
fn a_clip_prints_its_pace_and_whether_it_loops() {
    let clip = |looping, ms: &[u32]| ResolvedClip {
        path: PathBuf::new(),
        looping,
        frames: (ms.iter().enumerate())
            .map(|(n, &ms)| (format!("f_{n}"), ms))
            .collect(),
    };
    assert_eq!(
        played(&clip(true, &[150; 4])),
        "4 frames of 150 ms, looping"
    );
    assert_eq!(
        played(&clip(false, &[120, 80, 200])),
        "3 frames of 80 to 200 ms, then held"
    );
    assert_eq!(played(&clip(false, &[50])), "1 frame of 50 ms, then held");
    // A ping-pong's or a repeat's steps play some frames again.
    let mut ping_pong = clip(true, &[100; 4]);
    ping_pong.frames[2].0 = "f_0".to_owned();
    ping_pong.frames[3].0 = "f_1".to_owned();
    assert_eq!(played(&ping_pong), "2 frames in 4 steps of 100 ms, looping");
}

#[test]
fn into_outside_the_manifests_folder_is_refused_before_any_write() {
    let fx = Fixture::new(MANIFEST);
    fx.put("assets/sprites/rock.png", &png(16, 16));
    let gem = fx.art("gem.png", &png(8, 8));
    let into = |into: &Path| AddArgs {
        into: Some(into.to_path_buf()),
        ..args(std::slice::from_ref(&gem))
    };
    let absolute = fx.root.join("elsewhere");
    assert_eq!(
        fx.refused(&into(&absolute)),
        format!(
            "`--into {}` is absolute; give a folder relative to the manifest's",
            absolute.display()
        )
    );
    // Any `..`, even one that stays inside.
    for climbs in ["../outside", "sprites/../../outside", "..", "icons/../ui"] {
        assert_eq!(
            fx.refused(&into(Path::new(climbs))),
            format!("`--into {climbs}` has a `..`: name a folder under the manifest's without one"),
        );
    }
    assert_eq!(
        fx.refused(&into(Path::new("sprites/rock.png"))),
        "`--into sprites/rock.png` names 'assets/sprites/rock.png', which is a file, not a folder"
    );
    // A link out of the manifest's folder is refused by where it leads.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&fx.art, fx.game.join("assets/linked")).unwrap();
        assert_eq!(
            fx.refused(&into(Path::new("linked/icons"))),
            "`--into linked/icons` leads out of the manifest's folder through a link"
        );
        std::fs::remove_file(fx.game.join("assets/linked")).unwrap();
    }
    // A `.` is read plainly.
    let report = fx.add(&into(Path::new("./ui/icons"))).unwrap();
    assert!(
        report.contains(
            "listed sprites.gem in assets/manifest.json: { \"path\": \"ui/icons/gem.png\""
        ),
        "{report}"
    );
    assert_eq!(fx.read("assets/ui/icons/gem.png"), png(8, 8));
}

#[test]
fn replace_changes_the_files_bytes_and_no_manifest_byte() {
    let manifest = r#"{
  "sprites": { "hero": { "path": "sprites/hero.png" } },
  "sheets": { "walk": { "path": "sprites/walk.png", "frame": [16, 16], "count": 3 } },
  "aseprite": { "knight": { "path": "sprites/knight.aseprite" } }
}"#;
    let fx = Fixture::new(manifest);
    fx.put("assets/sprites/hero.png", &png(32, 32));
    fx.put("assets/sprites/walk.png", &png(48, 16));
    fx.put("assets/sprites/knight.aseprite", &walker());
    let hero = fx.art("hero.png", &png(40, 40));
    let replace = |files: &[PathBuf]| AddArgs {
        replace: true,
        ..args(files)
    };
    assert_eq!(
        fx.add(&replace(std::slice::from_ref(&hero))).unwrap(),
        format!(
            "wrote assets/sprites/hero.png, sprites.hero's file, a copy of {}\n\
             sprites.hero unchanged in assets/manifest.json\n  sprite hero: 40 \u{d7} 40\n{NOT_CHECKED}",
            hero.display()
        )
    );
    assert_eq!(fx.read("assets/sprites/hero.png"), png(40, 40));
    assert_eq!(fx.manifest(), manifest);
    // The same bytes again write nothing.
    let before = fx.tree();
    let report = fx.add(&replace(std::slice::from_ref(&hero))).unwrap();
    assert!(
        report.starts_with(&format!(
            "assets/sprites/hero.png, sprites.hero's file, holds {}'s bytes already\n",
            hero.display()
        )),
        "{report}"
    );
    assert_eq!(fx.tree(), before);
    // A sheet's new image is held to its entry's frame and count, under
    // `--id` from a file of another name; its own frames are not taken.
    let wider = fx.art("walk_v2.png", &png(64, 16));
    let report = fx
        .add(&AddArgs {
            id: Some("walk".to_owned()),
            ..replace(std::slice::from_ref(&wider))
        })
        .unwrap();
    assert!(
        report.contains("\n  sprites walk_0 to walk_2: 3 frames of 16 \u{d7} 16\n"),
        "{report}"
    );
    assert_eq!(fx.read("assets/sprites/walk.png"), png(64, 16));
    let narrow = fx.art("walk.png", &png(32, 16));
    assert_eq!(
        fx.refused(&replace(std::slice::from_ref(&narrow))),
        format!(
            "'{}': sheet 'walk' is invalid: `count` 3 is past its 2 cells (2 x 1 of 16x16)",
            narrow.display()
        )
    );
    // An Aseprite entry takes an Aseprite file, and lists what it gives.
    let knight = fx.art("knight.ase", &walker());
    let report = fx.add(&replace(std::slice::from_ref(&knight))).unwrap();
    assert!(
        report.contains("  sprites knight_0 to knight_63: 64 frames"),
        "{report}"
    );
    let png_knight = fx.art("knight.png", &png(8, 8));
    assert_eq!(
        fx.refused(&replace(std::slice::from_ref(&png_knight))),
        format!(
            "aseprite.knight reads an Aseprite file, and '{}' is a PNG: `--replace` keeps the entry, so the file is of its kind",
            png_knight.display()
        )
    );
    // Only a listed entry is replaced.
    let gem = fx.art("gem.png", &png(8, 8));
    assert_eq!(
        fx.refused(&replace(std::slice::from_ref(&gem))),
        format!(
            "`gem` is not listed in sprites, sheets or aseprite: `--replace` copies over a listed entry's file, and without it '{}' is added",
            gem.display()
        )
    );
    assert_eq!(fx.manifest(), manifest, "no manifest byte changed");
}

#[test]
fn replace_stages_the_entrys_maps_for_cores_load() {
    let manifest = r#"{
  "sprites": {
    "hero": {
      "path": "sprites/hero.png",
      "normal_map": "sprites/hero_n.png",
      "emissive_mask": "glow/hero.png"
    }
  }
}"#;
    let fx = Fixture::new(manifest);
    fx.put("assets/sprites/hero.png", &png(16, 16));
    fx.put("assets/sprites/hero_n.png", &png(16, 16));
    fx.put("assets/glow/hero.png", &png(16, 16));
    let mut redrawn = png(16, 16);
    redrawn.push(0);
    let hero = fx.art("hero.png", &redrawn);
    let replace = AddArgs {
        replace: true,
        ..args(std::slice::from_ref(&hero))
    };
    // With its maps in place the entry loads, and only its file changes.
    let report = fx.add(&replace).unwrap();
    assert!(
        report.starts_with("wrote assets/sprites/hero.png, sprites.hero's file, a copy of "),
        "{report}"
    );
    assert_eq!(fx.read("assets/sprites/hero.png"), redrawn);
    assert_eq!(fx.read("assets/sprites/hero_n.png"), png(16, 16));
    assert_eq!(fx.manifest(), manifest);
    // A map that is gone is core's refusal, before any write.
    std::fs::remove_file(fx.game.join("assets/glow/hero.png")).unwrap();
    fx.art("hero.png", &png(16, 16));
    assert_eq!(
        fx.refused(&replace),
        format!(
            "'{}': sprite 'hero' references missing emissive_mask file: assets/glow/hero.png",
            hero.display()
        )
    );
}

#[test]
fn a_replaced_entrys_own_ids_are_free_to_its_new_file_alone() {
    // The sheet `dot` grows a third frame, `dot_2`, which the sprite
    // `dot_2` takes, replaced in the same command or not.
    let manifest = r#"{
  "sprites": { "dot_2": { "path": "sprites/dot_2.png" } },
  "sheets": { "dot": { "path": "sprites/dot.png", "frame": [4, 4] } }
}"#;
    let fx = Fixture::new(manifest);
    fx.put("assets/sprites/dot.png", &png(8, 4));
    fx.put("assets/sprites/dot_2.png", &png(4, 4));
    let files = [
        fx.art("dot.png", &png(12, 4)),
        fx.art("dot_2.png", &png(6, 6)),
    ];
    assert_eq!(
        fx.refused(&AddArgs {
            replace: true,
            ..args(&files)
        }),
        format!(
            "'{}' registers the sprite `dot_2`, an ID sprites.dot_2 takes already",
            files[0].display()
        )
    );
    // A replaced entry that registers nothing now gives core's reason.
    let manifest = r#"{
  "sprites": { "walk_0": { "path": "sprites/dot.png" } },
  "sheets": { "walk": { "path": "sprites/walk.png", "frame": [16, 16] } }
}"#;
    let fx = Fixture::new(manifest);
    fx.put("assets/sprites/dot.png", &png(16, 16));
    let walk = fx.art("walk.png", &png(32, 16));
    let err = fx.refused(&AddArgs {
        replace: true,
        ..args(std::slice::from_ref(&walk))
    });
    let head = format!(
        "'{}' registers the sprite `walk_0`, an ID sprites.walk_0 takes already; sheets.walk's current file does not load: sprite 'walk' references missing file: ",
        walk.display()
    );
    assert!(err.starts_with(&head) && err.ends_with("walk.png"), "{err}");
}

#[cfg(unix)]
#[test]
fn a_link_at_a_copys_place_must_stay_inside_the_manifests_folder() {
    use std::os::unix::fs::symlink;
    let manifest = r#"{ "sprites": { "ghost": { "path": "sprites/ghost.png" } } }"#;
    let fx = Fixture::new(manifest);
    let bytes = png(8, 8);
    // Out of the manifest's folder, though it holds the very bytes.
    std::fs::create_dir_all(fx.root.join("outside")).unwrap();
    std::fs::write(fx.root.join("outside/gem.png"), &bytes).unwrap();
    let place = fx.game.join("assets/sprites/gem.png");
    symlink(fx.root.join("outside/gem.png"), &place).unwrap();
    let gem = fx.art("gem.png", &bytes);
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&gem))),
        "'assets/sprites/gem.png' is there already, a link out of the manifest's folder; nothing written"
    );
    // To nothing, where a write would make the file it names: a new
    // entry's place, and a listed one's under `--replace`.
    let nowhere = fx.root.join("nowhere.png");
    symlink(&nowhere, fx.game.join("assets/sprites/bolt.png")).unwrap();
    let bolt = fx.art("bolt.png", &bytes);
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&bolt))),
        "'assets/sprites/bolt.png' is there already, a link to nothing; nothing written"
    );
    symlink(&nowhere, fx.game.join("assets/sprites/ghost.png")).unwrap();
    let ghost = fx.art("ghost.png", &bytes);
    assert_eq!(
        fx.refused(&AddArgs {
            replace: true,
            ..args(std::slice::from_ref(&ghost))
        }),
        "'assets/sprites/ghost.png' is there already, a link to nothing; nothing written"
    );
    assert!(!nowhere.exists());
    // A link inside it reads as the file it leads to.
    fx.put("assets/drawn/gem.png", &bytes);
    std::fs::remove_file(&place).unwrap();
    symlink(fx.game.join("assets/drawn/gem.png"), &place).unwrap();
    let report = fx.add(&args(std::slice::from_ref(&gem))).unwrap();
    assert!(
        report.starts_with(&format!(
            "assets/sprites/gem.png holds {}'s bytes already\n",
            gem.display()
        )),
        "{report}"
    );
}

#[cfg(unix)]
#[test]
fn an_unreadable_file_refuses_a_replace_before_any_write() {
    use std::os::unix::fs::PermissionsExt;
    let manifest = r#"{ "sprites": { "hero": { "path": "sprites/hero.png" } } }"#;
    let fx = Fixture::new(manifest);
    fx.put("assets/sprites/hero.png", &png(32, 32));
    let listed = fx.game.join("assets/sprites/hero.png");
    let mode = |mode: u32| {
        std::fs::set_permissions(&listed, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    mode(0o000);
    // Root reads it all the same: nothing to show then.
    if std::fs::read(&listed).is_ok() {
        mode(0o644);
        return;
    }
    let hero = fx.art("hero.png", &png(48, 48));
    let result = fx.add(&AddArgs {
        replace: true,
        ..args(std::slice::from_ref(&hero))
    });
    mode(0o644);
    let err = format!("{:#}", result.unwrap_err());
    assert!(
        err.starts_with(
            "cannot read the copy 'assets/sprites/hero.png' to put it back should a write fail: "
        ) && err.ends_with("; nothing written"),
        "{err}"
    );
    assert_eq!(fx.read("assets/sprites/hero.png"), png(32, 32));
    assert_eq!(fx.manifest(), manifest);
}

#[test]
fn a_dry_run_writes_nothing() {
    let fx = Fixture::new(MANIFEST);
    fx.put("assets/sprites/rock.png", &png(16, 16));
    let gem = fx.art("gem.png", &png(8, 8));
    let file = fx.art("walker.aseprite", &walker());
    let before = fx.tree();
    let report = fx
        .add(&AddArgs {
            dry_run: true,
            ..args(&[gem.clone(), file.clone()])
        })
        .unwrap();
    assert_eq!(fx.tree(), before);
    assert!(
        report.starts_with(&format!(
            "would write assets/sprites/gem.png, a copy of {}\nwould list sprites.gem in assets/manifest.json: ",
            gem.display()
        )),
        "{report}"
    );
    assert!(report.contains(&format!(
        "\nwould write assets/sprites/walker.aseprite, a copy of {}\nwould list aseprite.walker",
        file.display()
    )));
    assert!(report.ends_with("\ndry run: nothing written"), "{report}");
    // A replace's dry run too.
    let rock = fx.art("rock.png", &png(20, 20));
    let before = fx.tree();
    let report = fx
        .add(&AddArgs {
            replace: true,
            dry_run: true,
            ..args(std::slice::from_ref(&rock))
        })
        .unwrap();
    assert_eq!(
        report,
        format!(
            "would write assets/sprites/rock.png, sprites.rock's file, a copy of {}\n\
             sprites.rock unchanged in assets/manifest.json\n  sprite rock: 20 \u{d7} 20\n\
             dry run: nothing written",
            rock.display()
        )
    );
    assert_eq!(fx.tree(), before);
}

#[test]
fn a_failed_second_write_restores_the_first_files_bytes() {
    let manifest = r#"{ "sprites": { "hero": { "path": "sprites/hero.png" }, "gem": { "path": "sprites/gem.png" } } }"#;
    let fx = Fixture::new(manifest);
    fx.put("assets/sprites/hero.png", &png(32, 32));
    fx.put("assets/sprites/gem.png", &png(8, 8));
    let files = [
        fx.art("hero.png", &png(48, 48)),
        fx.art("gem.png", &png(12, 12)),
    ];
    let before = fx.tree();
    // Two copies over listed files: the second fails, the first is put
    // back byte for byte.
    let err = fx
        .add_with(
            &AddArgs {
                replace: true,
                ..args(&files)
            },
            &mut fail_at(2),
        )
        .unwrap_err();
    assert_eq!(
        format!("{err:#}"),
        "cannot write the copy 'assets/sprites/gem.png': the disk is full; nothing changed"
    );
    assert_eq!(fx.read("assets/sprites/hero.png"), png(32, 32));
    assert_eq!(fx.tree(), before);
    // A new file and the manifest: the manifest's write fails, and the
    // new copy goes.
    let bolt = fx.art("bolt.png", &png(4, 4));
    let before = fx.tree();
    let err = fx
        .add_with(&args(std::slice::from_ref(&bolt)), &mut fail_at(2))
        .unwrap_err();
    assert_eq!(
        format!("{err:#}"),
        "cannot write the manifest 'assets/manifest.json': the disk is full; nothing changed"
    );
    assert_eq!(fx.tree(), before);
    assert!(!fx.game.join("assets/sprites/bolt.png").exists());
}

#[test]
fn a_rollback_removes_the_folders_its_writes_made() {
    let fx = Fixture::new(MANIFEST);
    fx.put("assets/sprites/rock.png", &png(16, 16));
    let bolt = fx.art("bolt.png", &png(4, 4));
    let before = fx.tree();
    let err = fx
        .add_with(
            &AddArgs {
                into: Some(PathBuf::from("chars/new")),
                ..args(std::slice::from_ref(&bolt))
            },
            &mut fail_at(2),
        )
        .unwrap_err();
    assert_eq!(
        format!("{err:#}"),
        "cannot write the manifest 'assets/manifest.json': the disk is full; nothing changed"
    );
    assert!(!fx.game.join("assets/chars").exists());
    assert_eq!(fx.tree(), before);
}

#[test]
fn three_files_in_one_call() {
    let fx = Fixture::new(MANIFEST);
    fx.put("assets/sprites/rock.png", &png(16, 16));
    // One already in place, with these bytes: listed, not copied again.
    fx.put("assets/sprites/gem.png", &png(8, 8));
    let files = [
        fx.art("bolt.png", &png(4, 4)),
        fx.art("gem.png", &png(8, 8)),
        fx.art("walker.aseprite", &walker()),
    ];
    let report = fx.add(&args(&files)).unwrap();
    let firsts: Vec<&str> = report
        .lines()
        .filter(|line| !line.starts_with("  "))
        .collect();
    assert_eq!(
        firsts,
        [
            format!("wrote assets/sprites/bolt.png, a copy of {}", files[0].display()),
            "listed sprites.bolt in assets/manifest.json: { \"path\": \"sprites/bolt.png\", \"filter\": \"nearest\" }".to_owned(),
            format!("assets/sprites/gem.png holds {}'s bytes already", files[1].display()),
            "listed sprites.gem in assets/manifest.json: { \"path\": \"sprites/gem.png\", \"filter\": \"nearest\" }".to_owned(),
            format!("wrote assets/sprites/walker.aseprite, a copy of {}", files[2].display()),
            "listed aseprite.walker in assets/manifest.json: { \"path\": \"sprites/walker.aseprite\", \"filter\": \"nearest\" }".to_owned(),
            NOT_CHECKED.to_owned(),
        ]
    );
    assert_eq!(
        fx.manifest(),
        r#"{
  "sprites": {
    "rock": { "path": "sprites/rock.png", "filter": "nearest" },
    "bolt": { "path": "sprites/bolt.png", "filter": "nearest" },
    "gem": { "path": "sprites/gem.png", "filter": "nearest" }
  },
  "sounds": {},
  "aseprite": {
    "walker": { "path": "sprites/walker.aseprite", "filter": "nearest" }
  }
}
"#
    );
    let manifest = fx.load();
    let (sprites, clips) = printed(&report);
    assert_eq!(sprites.len(), 66);
    for id in &sprites {
        assert!(manifest.sprites.contains_key(id), "{id}");
    }
    for id in &clips {
        assert!(manifest.clips.contains_key(id), "{id}");
    }
}

#[test]
fn a_replaced_named_sheet_keeps_its_ids() {
    let manifest = r#"{
  "sprites": { "door_ajar": { "path": "sprites/ajar.png" } },
  "sheets": { "gate": { "path": "sprites/gate.png", "frame": [16, 16], "names": ["shut", "open", "ajar"] } }
}"#;
    let fx = Fixture::new(manifest);
    fx.put("assets/sprites/ajar.png", &png(8, 8));
    fx.put("assets/sprites/gate.png", &png(48, 16));
    let gate = fx.art("gate.png", &png(64, 16));
    let replace = AddArgs {
        replace: true,
        ..args(std::slice::from_ref(&gate))
    };
    // Its frames in their own order, and as many as its names, though its
    // new image has a cell more; its own IDs are not taken.
    let report = fx.add(&replace).unwrap();
    assert!(
        report.contains("\n  sprites gate_shut, gate_open, gate_ajar: 3 frames of 16 \u{d7} 16\n"),
        "{report}"
    );
    assert_eq!(fx.read("assets/sprites/gate.png"), png(64, 16));
    assert_eq!(fx.manifest(), manifest);
    let mut sprites: Vec<String> = fx.load().sprites.into_keys().collect();
    sprites.sort();
    assert_eq!(
        sprites,
        ["door_ajar", "gate_ajar", "gate_open", "gate_shut"]
    );
    // One of them is the sheet's to a new file that would take it.
    let ajar = fx.art("gate_ajar.png", &png(8, 8));
    assert_eq!(
        fx.refused(&args(std::slice::from_ref(&ajar))),
        format!(
            "'{}' registers the sprite `gate_ajar`, an ID sheets.gate takes already; `--id` names its entry another",
            ajar.display()
        )
    );
}
