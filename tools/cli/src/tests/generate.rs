//! `tungsten asset build` against bare game folders: a manifest, a
//! `tungsten.json` naming it and a `Cargo.toml`, with the art beside the
//! game in `art/`. Each family's builder is this test binary run again
//! ([`builder`]), following the actions in the game's
//! `builders/<family>.json`, so the tests need no Python or shell. No test
//! runs the game's check: each calls [`build`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Value, json};

use super::*;
use crate::png::Rgba;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// 03's walker: 64 frames with tags and slices.
const WALKER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../examples/03_fixtures/assets/sprites/hand/walker.aseprite"
);

pub(crate) const MANIFEST: &str = "{\n  \"sprites\": {}\n}\n";

/// This test binary as a family's builder: with `TUNGSTEN_ASSET_FAMILY`
/// set, the actions in `<game>/builders/<family>.json` in order, each an
/// object of one member:
///
/// - `copy: [to, from]`: the game-relative file `from` to `{out}/<to>`;
/// - `text: [to, text]`: `text` to `{out}/<to>`;
/// - `fragment: {…}`: the manifest fragment;
/// - `from_stage: [to, from]`: `{stage}/<from>` to `{out}/<to>`, exiting 3
///   when there is none;
/// - `stage_write: [to, text]`: `text` to `{stage}/<to>`;
/// - `marker: name` and `wait: name`: a file in the fixture's `markers/`,
///   and waiting up to 10 s for one, exiting 4 when it does not come;
/// - `link: [to, target]`: a link at `{out}/<to>` (Unix);
/// - `say: line`: a line on stderr, so in the log;
/// - `exit: code`.
#[test]
fn builder() {
    let Ok(family) = std::env::var("TUNGSTEN_ASSET_FAMILY") else {
        return;
    };
    let var = |name: &str| PathBuf::from(std::env::var(name).unwrap());
    let (game, out, stage) = (
        var("TUNGSTEN_GAME"),
        var("TUNGSTEN_ASSET_OUT"),
        var("TUNGSTEN_ASSET_STAGE"),
    );
    // Canonical on both sides: Windows reports the folder without the
    // `\\?\` prefix the game's canonical path carries.
    assert_eq!(
        std::env::current_dir().unwrap().canonicalize().unwrap(),
        game.canonicalize().unwrap()
    );
    let markers = game.parent().unwrap().join("markers");
    let script = std::fs::read(game.join(format!("builders/{family}.json"))).unwrap();
    let actions: Value = serde_json::from_slice(&script).unwrap();
    let put = |path: &Path, bytes: &[u8]| {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    };
    for action in actions.as_array().unwrap() {
        let (verb, arg) = action.as_object().unwrap().iter().next().unwrap();
        let pair = || (arg[0].as_str().unwrap(), arg[1].as_str().unwrap());
        match verb.as_str() {
            "copy" => {
                let (to, from) = pair();
                put(&out.join(to), &std::fs::read(game.join(from)).unwrap());
            }
            "text" => {
                let (to, text) = pair();
                put(&out.join(to), text.as_bytes());
            }
            "fragment" => put(
                &out.join("assets/manifest.json"),
                arg.to_string().as_bytes(),
            ),
            "from_stage" => {
                let (to, from) = pair();
                let Ok(bytes) = std::fs::read(stage.join(from)) else {
                    eprintln!("no {from} in the stage");
                    std::process::exit(3);
                };
                put(&out.join(to), &bytes);
            }
            "stage_write" => {
                let (to, text) = pair();
                put(&stage.join(to), text.as_bytes());
            }
            "marker" => put(&markers.join(arg.as_str().unwrap()), b""),
            "wait" => {
                let marker = markers.join(arg.as_str().unwrap());
                let start = Instant::now();
                while !marker.exists() {
                    if start.elapsed() > Duration::from_secs(10) {
                        eprintln!("no marker {}", marker.display());
                        std::process::exit(4);
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
            #[cfg(unix)]
            "link" => {
                let (to, target) = pair();
                std::fs::create_dir_all(out.join(to).parent().unwrap()).unwrap();
                std::os::unix::fs::symlink(target, out.join(to)).unwrap();
            }
            "say" => eprintln!("{}", arg.as_str().unwrap()),
            "exit" => std::process::exit(i32::try_from(arg.as_i64().unwrap()).unwrap()),
            other => panic!("no builder action `{other}`"),
        }
    }
}

/// A temp folder holding `game/`, a game whose `assets/manifest.json` is
/// the manifest given; `art/`, files outside it; and `markers/`, where
/// builders meet.
pub(crate) struct Fixture {
    pub(crate) root: PathBuf,
    pub(crate) game: PathBuf,
}

impl Fixture {
    pub(crate) fn new(manifest: &str) -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("tungsten_build_{}_{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let game = root.join("game");
        std::fs::create_dir_all(game.join("assets")).unwrap();
        std::fs::create_dir_all(root.join("art")).unwrap();
        std::fs::create_dir_all(root.join("markers")).unwrap();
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
            root,
        }
    }

    /// Writes `bytes` to `rel` under the game's folder.
    pub(crate) fn put(&self, rel: &str, bytes: impl AsRef<[u8]>) {
        let path = self.game.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    /// Writes `bytes` to `art/<name>`, beside the game; a builder copies it
    /// as `../art/<name>`.
    pub(crate) fn art(&self, name: &str, bytes: impl AsRef<[u8]>) {
        std::fs::write(self.root.join("art").join(name), bytes).unwrap();
    }

    pub(crate) fn read(&self, rel: &str) -> Vec<u8> {
        std::fs::read(self.game.join(rel)).unwrap()
    }

    pub(crate) fn text(&self, rel: &str) -> String {
        std::fs::read_to_string(self.game.join(rel)).unwrap()
    }

    pub(crate) fn has(&self, rel: &str) -> bool {
        self.game.join(rel).exists()
    }

    pub(crate) fn remove(&self, rel: &str) {
        std::fs::remove_file(self.game.join(rel)).unwrap();
    }

    /// Writes the family `name`: its file's `fields`, a builder of this
    /// binary running `actions`.
    pub(crate) fn family(&self, name: &str, mut fields: Value, actions: &Value) {
        let exe = std::env::current_exe().unwrap();
        fields["builder"] = json!([
            exe.to_string_lossy(),
            "--exact",
            "generate::tests::builder",
            "--nocapture"
        ]);
        self.put(
            &format!("tools/families/{name}.json"),
            serde_json::to_string_pretty(&fields).unwrap(),
        );
        self.actions(name, actions);
    }

    /// Gives `name`'s builder new actions, which no stamp sees.
    pub(crate) fn actions(&self, name: &str, actions: &Value) {
        self.put(&format!("builders/{name}.json"), actions.to_string());
    }

    pub(crate) fn build(&self, args: &BuildArgs) -> anyhow::Result<Outcome> {
        build(&self.game, args, &mut write_file)
    }

    /// A build that is refused: its error, the game's files held to be as
    /// they were.
    fn refused(&self, args: &BuildArgs) -> String {
        let before = self.tree();
        let err = format!("{:#}", self.build(args).unwrap_err());
        assert_eq!(self.tree(), before, "a refusal wrote: {err}");
        err
    }

    /// Every file under the game's folder but its `target/`, with its
    /// bytes.
    pub(crate) fn tree(&self) -> BTreeMap<String, Vec<u8>> {
        fn walk(dir: &Path, rel: &str, out: &mut BTreeMap<String, Vec<u8>>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let rel = if rel.is_empty() {
                    name
                } else {
                    format!("{rel}/{name}")
                };
                if rel == "target" {
                    continue;
                }
                let kind = entry.file_type().unwrap();
                if kind.is_symlink() {
                    let target = std::fs::read_link(entry.path()).unwrap();
                    out.insert(rel, target.to_string_lossy().as_bytes().to_vec());
                } else if kind.is_dir() {
                    walk(&entry.path(), &rel, out);
                } else {
                    out.insert(rel, std::fs::read(entry.path()).unwrap());
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.game, "", &mut out);
        out
    }

    fn modified(&self, rel: &str) -> SystemTime {
        std::fs::metadata(self.game.join(rel))
            .unwrap()
            .modified()
            .unwrap()
    }

    fn set_modified(&self, rel: &str, time: SystemTime) {
        std::fs::File::options()
            .write(true)
            .open(self.game.join(rel))
            .unwrap()
            .set_modified(time)
            .unwrap();
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// The families whose stamp changed or that miss a file, and their users.
fn changed() -> BuildArgs {
    BuildArgs::default()
}

pub(crate) fn all() -> BuildArgs {
    BuildArgs {
        all: true,
        ..BuildArgs::default()
    }
}

fn named(names: &[&str]) -> BuildArgs {
    BuildArgs {
        families: names.iter().map(|name| (*name).to_owned()).collect(),
        ..BuildArgs::default()
    }
}

pub(crate) fn check() -> BuildArgs {
    BuildArgs {
        check: true,
        ..BuildArgs::default()
    }
}

/// The families a build's report gives a line.
fn built(outcome: &Outcome) -> Vec<String> {
    outcome
        .lines
        .iter()
        .filter_map(|line| {
            let (name, rest) = line.split_once(": ")?;
            let wrote = rest.starts_with("wrote ") || rest.starts_with("would write ");
            (family::valid_name(name) && wrote).then(|| name.to_owned())
        })
        .collect()
}

/// A `size` RGBA PNG of `pixel` everywhere.
pub(crate) fn rgba_png(size: [u32; 2], pixel: [u8; 4]) -> Vec<u8> {
    png::encode(&Rgba::filled(size, pixel)).unwrap()
}

/// A `size` RGB PNG of `rgb` everywhere: an opaque RGBA PNG's pixels in
/// other bytes.
pub(crate) fn rgb_png(size: [u32; 2], rgb: [u8; 3]) -> Vec<u8> {
    let count = size[0] as usize * size[1] as usize;
    let image = image::RgbImage::from_raw(size[0], size[1], rgb.repeat(count)).unwrap();
    let mut bytes = std::io::Cursor::new(Vec::new());
    image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
    bytes.into_inner()
}

#[test]
fn the_named_their_users_and_the_changed_are_built() {
    let f = Fixture::new(MANIFEST);
    f.put("src/a.txt", "a1");
    f.put("src/d/one.txt", "d1");
    // c uses b, which uses a; d stands alone.
    let text = |name: &str| json!([{ "text": [format!("assets/{name}.txt"), name] }]);
    f.family("a", json!({ "inputs": ["src/a.txt"] }), &text("a"));
    f.family("b", json!({ "uses": ["a"] }), &text("b"));
    f.family("c", json!({ "uses": ["b"] }), &text("c"));
    f.family("d", json!({ "inputs": ["src/d/*.txt"] }), &text("d"));
    // A game with no stamps builds every family once.
    let first = f.build(&changed()).unwrap();
    assert_eq!(built(&first), ["a", "b", "c", "d"]);
    assert_eq!(
        first.lines.last().unwrap(),
        "4 families in 3 waves: wrote 4 files, removed 0, changed 0 entries; 'assets/manifest.json' unchanged, 'tools/outputs.json' written"
    );
    assert_eq!(f.text("assets/c.txt"), "c");
    let nothing = |f: &Fixture| {
        let outcome = f.build(&changed()).unwrap();
        assert_eq!(
            outcome.lines,
            ["nothing to build: each family's stamp holds and its files are there"]
        );
    };
    nothing(&f);
    // A family named builds with its users, through two uses.
    assert_eq!(built(&f.build(&named(&["a"])).unwrap()), ["a", "b", "c"]);
    assert_eq!(built(&f.build(&named(&["b"])).unwrap()), ["b", "c"]);
    assert_eq!(built(&f.build(&named(&["d"])).unwrap()), ["d"]);
    nothing(&f);
    // An input changed.
    f.put("src/a.txt", "a2");
    assert_eq!(built(&f.build(&changed()).unwrap()), ["a", "b", "c"]);
    nothing(&f);
    // An input renamed, its bytes kept.
    std::fs::rename(f.game.join("src/d/one.txt"), f.game.join("src/d/two.txt")).unwrap();
    assert_eq!(built(&f.build(&changed()).unwrap()), ["d"]);
    nothing(&f);
    // A used family changed: its file, here its notes.
    f.family(
        "b",
        json!({ "uses": ["a"], "notes": "now with notes" }),
        &text("b"),
    );
    assert_eq!(built(&f.build(&changed()).unwrap()), ["b", "c"]);
    nothing(&f);
    // --all builds every family.
    assert_eq!(built(&f.build(&all()).unwrap()), ["a", "b", "c", "d"]);
    // A family whose file is gone is built again.
    f.remove("assets/c.txt");
    assert_eq!(built(&f.build(&changed()).unwrap()), ["c"]);
    assert_eq!(f.text("assets/c.txt"), "c");
    nothing(&f);
    // A name that is no family's is refused, naming the game's.
    assert_eq!(
        f.refused(&named(&["e"])),
        "no family `e`: the game's are a, b, c, d"
    );
}

#[test]
fn a_waves_builders_run_at_once() {
    let f = Fixture::new(MANIFEST);
    // Each waits for the other's marker: one at a time, neither finishes.
    f.family(
        "p",
        json!({}),
        &json!([{ "marker": "p" }, { "wait": "q" }, { "text": ["assets/p.txt", "p"] }]),
    );
    f.family(
        "q",
        json!({}),
        &json!([{ "marker": "q" }, { "wait": "p" }, { "text": ["assets/q.txt", "q"] }]),
    );
    let outcome = f
        .build(&BuildArgs {
            jobs: Some(2),
            ..all()
        })
        .unwrap();
    assert_eq!(built(&outcome), ["p", "q"]);
    assert!(
        outcome
            .lines
            .last()
            .unwrap()
            .starts_with("2 families in 1 waves"),
        "{:?}",
        outcome.lines
    );
    assert_eq!(f.text("assets/p.txt"), "p");
    assert_eq!(f.text("assets/q.txt"), "q");
}

#[test]
fn a_builder_reads_the_stage() {
    let f = Fixture::new(MANIFEST);
    f.put("assets/hand.txt", "hand-made");
    f.family(
        "base",
        json!({}),
        &json!([{ "text": ["assets/base.txt", "base 1"] }]),
    );
    f.family(
        "user",
        json!({ "uses": ["base"] }),
        &json!([
            { "from_stage": ["assets/user.txt", "assets/base.txt"] },
            { "from_stage": ["assets/hand_copy.txt", "assets/hand.txt"] },
            { "stage_write": ["assets/hand.txt", "scribbled"] }
        ]),
    );
    f.build(&all()).unwrap();
    // A used family's fresh output, and the game's own files.
    assert_eq!(f.text("assets/user.txt"), "base 1");
    assert_eq!(f.text("assets/hand_copy.txt"), "hand-made");
    // What a builder writes into the stage stays there.
    assert_eq!(f.text("assets/hand.txt"), "hand-made");
    f.actions("base", &json!([{ "text": ["assets/base.txt", "base 2"] }]));
    f.build(&all()).unwrap();
    assert_eq!(f.text("assets/user.txt"), "base 2");
    // A used family not built: its output as the game has it.
    f.actions("base", &json!([{ "text": ["assets/base.txt", "base 3"] }]));
    assert_eq!(built(&f.build(&named(&["user"])).unwrap()), ["user"]);
    assert_eq!(f.text("assets/base.txt"), "base 2");
    assert_eq!(f.text("assets/user.txt"), "base 2");
    // A link to a file is in the stage as the file; a link to a folder,
    // here one that loops, is left out.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("hand.txt", f.game.join("assets/linked.txt")).unwrap();
        std::os::unix::fs::symlink(".", f.game.join("assets/loop")).unwrap();
        f.actions(
            "user",
            &json!([
                { "from_stage": ["assets/user.txt", "assets/linked.txt"] },
                { "from_stage": ["assets/hand_copy.txt", "assets/loop/hand.txt"] }
            ]),
        );
        let err = f.refused(&named(&["user"]));
        assert!(
            err.starts_with(
                "user: its builder exited with 3; the last lines of target/tungsten/logs/user.log:"
            ) && err.contains("no assets/loop/hand.txt in the stage"),
            "{err}"
        );
        f.actions(
            "user",
            &json!([{ "from_stage": ["assets/user.txt", "assets/linked.txt"] }]),
        );
        f.build(&named(&["user"])).unwrap();
        assert_eq!(f.text("assets/user.txt"), "hand-made");
        // `**` follows no link to a folder; the one it drops is gone.
        assert_eq!(
            expand(&f.game, "assets/**/*.txt"),
            [
                "assets/base.txt",
                "assets/hand.txt",
                "assets/linked.txt",
                "assets/user.txt"
            ]
        );
    }
}

#[test]
fn an_unchanged_file_keeps_its_bytes_and_time() {
    let f = Fixture::new(MANIFEST);
    let rgba = rgba_png([2, 2], [10, 20, 30, 255]);
    let rgb = rgb_png([2, 2], [10, 20, 30]);
    assert_ne!(rgba, rgb);
    let walker = std::fs::read(WALKER).unwrap();
    // The grid's width, which no parse reads; frame 0's duration.
    let mut regridded = walker.clone();
    regridded[40] ^= 1;
    let mut retimed = walker.clone();
    retimed[136] ^= 1;
    f.art("rgba.png", &rgba);
    f.art("rgb.png", &rgb);
    f.art("walker.aseprite", &walker);
    f.art("regridded.aseprite", &regridded);
    f.art("retimed.aseprite", &retimed);
    let art = |png: &str, aseprite: &str, text: &str| {
        json!([
            { "copy": ["assets/a.png", format!("../art/{png}")] },
            { "copy": ["assets/w.aseprite", format!("../art/{aseprite}")] },
            { "text": ["assets/t.txt", text] }
        ])
    };
    f.family(
        "art",
        json!({}),
        &art("rgba.png", "walker.aseprite", "text"),
    );
    f.build(&all()).unwrap();
    let files = ["assets/a.png", "assets/w.aseprite", "assets/t.txt"];
    let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    for rel in files {
        f.set_modified(rel, old);
    }
    let unwritten = |f: &Fixture| {
        let outcome = f.build(&all()).unwrap();
        assert_eq!(
            outcome.lines[0],
            "art: wrote 0 of 3 files; changed 0 of 0 entries"
        );
        for rel in files {
            assert_eq!(f.modified(rel), old, "{rel}");
        }
        assert_eq!(f.read("assets/a.png"), rgba);
        assert_eq!(f.read("assets/w.aseprite"), walker);
    };
    unwritten(&f);
    // A PNG of the same pixels and an Aseprite file of the same content,
    // each in other bytes.
    f.actions("art", &art("rgb.png", "regridded.aseprite", "text"));
    unwritten(&f);
    // Other content.
    f.actions("art", &art("rgb.png", "retimed.aseprite", "other"));
    let outcome = f.build(&all()).unwrap();
    assert_eq!(
        outcome.lines[0],
        "art: wrote 2 of 3 files; changed 0 of 0 entries"
    );
    assert_eq!(f.read("assets/w.aseprite"), retimed);
    assert_eq!(f.text("assets/t.txt"), "other");
    assert_eq!(f.read("assets/a.png"), rgba);
    assert_eq!(f.modified("assets/a.png"), old);
}

#[test]
fn the_manifest_is_edited_a_value_at_a_time() {
    let manifest = "{\n    \"sprites\":   {\n        \"hand\": { \"path\": \"sprites/hand.png\" },\n        \"crate\": {\"path\": \"sprites/crate.png\", \"filter\": \"nearest\"},\n        \"barrel\": {\n            \"path\": \"sprites/barrel.png\"\n        }\n    },\n    \"sounds\": {}\n}\n";
    let f = Fixture::new(manifest);
    let png = rgba_png([2, 2], [200, 100, 0, 255]);
    for name in ["hand", "crate", "barrel"] {
        f.put(&format!("assets/sprites/{name}.png"), &png);
    }
    f.art("prop.png", &png);
    let copy =
        |name: &str| json!({ "copy": [format!("assets/sprites/{name}.png"), "../art/prop.png"] });
    // The family's first build adopts the entries and files it makes.
    f.family(
        "props",
        json!({ "expect": { "sprites.box": { "size": [2, 2] } } }),
        &json!([copy("crate"), copy("barrel"), { "fragment": { "sprites": {
            "crate": { "path": "sprites/crate.png", "filter": "nearest" },
            "barrel": { "path": "sprites/barrel.png" }
        } } }]),
    );
    // Its expect names an entry it does not make: refused.
    assert_eq!(
        f.refused(&all()),
        "props: expect.sprites.box names an entry it does not make; nothing written"
    );
    f.actions(
        "props",
        &json!([copy("crate"), copy("barrel"), copy("box"), { "fragment": { "sprites": {
            "crate": { "path": "sprites/crate.png", "filter": "nearest" },
            "barrel": { "path": "sprites/barrel.png" },
            "box": { "path": "sprites/box.png" }
        } } }]),
    );
    let outcome = f.build(&all()).unwrap();
    assert_eq!(
        outcome.lines[0],
        "props: wrote 1 of 3 files, adopted 2; changed 1 of 3 entries, adopted 2"
    );
    let with_box = manifest.replace(
        "\"sprites/barrel.png\"\n        }\n",
        "\"sprites/barrel.png\"\n        },\n        \"box\": { \"expect\": { \"size\": [2, 2] }, \"path\": \"sprites/box.png\" }\n",
    );
    assert_eq!(f.text("assets/manifest.json"), with_box);
    assert_eq!(
        read_inventory(&f.game).unwrap()["props"],
        Owned {
            entries: ["sprites.barrel", "sprites.box", "sprites.crate"]
                .map(str::to_owned)
                .into(),
            files: [
                "assets/sprites/barrel.png",
                "assets/sprites/box.png",
                "assets/sprites/crate.png"
            ]
            .map(str::to_owned)
            .into(),
            placeholders: BTreeSet::new(),
        }
    );
    // A value replaced and an entry and its file removed; every other byte
    // stays.
    f.actions(
        "props",
        &json!([copy("crate"), copy("box"), { "fragment": { "sprites": {
            "crate": { "path": "sprites/crate.png", "filter": "linear" },
            "box": { "path": "sprites/box.png" }
        } } }]),
    );
    let outcome = f.build(&all()).unwrap();
    assert_eq!(
        outcome.lines[0],
        "props: wrote 0 of 2 files, removed 1; changed 1 of 2 entries"
    );
    let edited = with_box.replace("\"nearest\"", "\"linear\"").replace(
        "\"barrel\": {\n            \"path\": \"sprites/barrel.png\"\n        },\n        ",
        "",
    );
    assert_eq!(f.text("assets/manifest.json"), edited);
    assert!(!f.has("assets/sprites/barrel.png"));
    assert!(f.has("assets/sprites/hand.png"));
}

#[test]
fn the_stage_loads_before_anything_is_written() {
    let manifest = "{\n  \"shaders\": {\n    \"flash\": { \"path\": \"shaders/flash.wgsl\" }\n  },\n  \"materials\": {\n    \"plain\": { \"shader\": \"flash\" }\n  },\n  \"sprites\": {\n    \"hand\": { \"path\": \"sprites/hand.png\" }\n  }\n}\n";
    let f = Fixture::new(manifest);
    f.put("assets/shaders/flash.wgsl", "// a hand-made shader\n");
    f.put("assets/sprites/hand.png", rgba_png([2, 2], [1, 2, 3, 255]));
    // An entry naming a hand-made file, and a material on a hand-made
    // shader.
    let fx = |strength: f64| {
        json!([{ "fragment": {
            "sprites": { "hero": { "path": "sprites/hand.png" } },
            "materials": { "glow": { "shader": "flash", "uniform_defaults": { "f32s": [strength, 0, 0, 0] } } }
        } }])
    };
    f.family("fx", json!({}), &fx(1.5));
    f.build(&all()).unwrap();
    let written = f.text("assets/manifest.json");
    assert_eq!(
        written,
        manifest
            .replace(
                "\"flash\" }\n",
                "\"flash\" },\n    \"glow\": { \"shader\": \"flash\", \"uniform_defaults\": { \"f32s\": [1.5, 0, 0, 0] } }\n"
            )
            .replace(
                "\"sprites/hand.png\" }\n",
                "\"sprites/hand.png\" },\n    \"hero\": { \"path\": \"sprites/hand.png\" }\n"
            )
    );
    // The material changed beside its unchanged shader.
    f.actions("fx", &fx(2.5));
    let outcome = f.build(&all()).unwrap();
    assert_eq!(
        outcome.lines[0],
        "fx: wrote 0 of 0 files; changed 1 of 2 entries"
    );
    assert_eq!(
        f.text("assets/manifest.json"),
        written.replace("[1.5, 0, 0, 0]", "[2.5, 0, 0, 0]")
    );
    // A fragment's entry whose file its builder no longer makes (a
    // declared entry's would take a placeholder).
    let gone = json!({ "fragment": { "sprites": { "gone": { "path": "sprites/gone.png" } } } });
    f.family(
        "gone",
        json!({}),
        &json!([{ "copy": ["assets/sprites/gone.png", "assets/sprites/hand.png"] }, gone]),
    );
    f.build(&all()).unwrap();
    assert!(f.has("assets/sprites/gone.png"));
    f.actions("gone", &json!([gone]));
    let err = f.refused(&all());
    assert!(
        err.starts_with("'assets/manifest.json' as the build would write it does not load: ")
            && err.contains("gone.png")
            && err.ends_with("; nothing written"),
        "{err}"
    );
}

#[test]
fn an_equal_unowned_entry_and_file_are_adopted() {
    let manifest =
        "{\n  \"sprites\": {\n    \"crate\": { \"path\": \"sprites/crate.png\" }\n  }\n}\n";
    let crate_png = rgba_png([2, 2], [9, 9, 9, 255]);
    let other_png = rgba_png([2, 2], [8, 8, 8, 255]);
    let props = |f: &Fixture, filter: &str| {
        f.family(
            "props",
            json!({ "expect": { "sprites.crate": { "size": [2, 2] } } }),
            &json!([
                { "copy": ["assets/sprites/crate.png", "../art/crate.png"] },
                { "fragment": { "sprites": { "crate": { "path": "sprites/crate.png", "filter": filter } } } }
            ]),
        );
    };
    // Equal but for the family's expect.
    let f = Fixture::new(&manifest.replace(
        "\"sprites/crate.png\" }",
        "\"sprites/crate.png\", \"filter\": \"nearest\" }",
    ));
    f.put("assets/sprites/crate.png", &crate_png);
    f.art("crate.png", &crate_png);
    props(&f, "nearest");
    let outcome = f.build(&all()).unwrap();
    assert_eq!(
        outcome.lines[0],
        "props: wrote 0 of 1 files, adopted 1; changed 1 of 1 entries, adopted 1"
    );
    assert_eq!(
        f.text("assets/manifest.json"),
        "{\n  \"sprites\": {\n    \"crate\": { \"path\": \"sprites/crate.png\", \"filter\": \"nearest\", \"expect\": { \"size\": [2, 2] } }\n  }\n}\n"
    );
    assert_eq!(read_inventory(&f.game).unwrap()["props"].files.len(), 1);
    // A different file, named.
    let f = Fixture::new(manifest);
    f.put("assets/sprites/crate.png", &other_png);
    f.art("crate.png", &crate_png);
    props(&f, "nearest");
    f.put(
        "assets/manifest.json",
        manifest.replace(
            "\"sprites/crate.png\" }",
            "\"sprites/crate.png\", \"filter\": \"nearest\" }",
        ),
    );
    assert_eq!(
        f.refused(&all()),
        "props: 'assets/sprites/crate.png' differs from the game's, which no family owns: a family adopts a file only when the two hold the same content, nothing written"
    );
    // A different entry, named.
    let f = Fixture::new(manifest);
    f.put("assets/sprites/crate.png", &crate_png);
    f.art("crate.png", &crate_png);
    props(&f, "linear");
    assert_eq!(
        f.refused(&all()),
        "props: `sprites.crate` differs from 'assets/manifest.json's, which no family owns: { \"path\": \"sprites/crate.png\" } there, { \"expect\": { \"size\": [2, 2] }, \"filter\": \"linear\", \"path\": \"sprites/crate.png\" } made; a family adopts an entry only when the two are equal but for expect, nothing written"
    );
}

#[test]
fn refusals_come_before_any_write() {
    let refused = |actions: Value| {
        let f = Fixture::new(MANIFEST);
        f.put("assets/sprites/hand.png", rgba_png([1, 1], [0, 0, 0, 255]));
        f.family("fam", json!({}), &actions);
        f.refused(&all())
    };
    // An entry's file out of the manifest's folder, or out of the game.
    for path in ["../hand.png", "../../out.png", "/abs.png"] {
        assert_eq!(
            refused(json!([{ "fragment": { "sprites": { "out": { "path": path } } } }])),
            format!(
                "fam: `sprites.out`'s path `{path}` is absolute or climbs out of the manifest's folder (D-224); nothing written"
            )
        );
    }
    // An output under target/ or tools/families/, or on the inventory.
    for (rel, why) in [
        ("target/x.txt", "is under target/, the build's own folder"),
        (
            "tools/families/x.json",
            "is under tools/families/, the family files' folder",
        ),
        (
            "tools/outputs.json",
            "is the inventory or the locks, which the command writes",
        ),
    ] {
        assert_eq!(
            refused(json!([{ "text": [rel, "x"] }])),
            format!("fam: its output '{rel}' {why}; nothing written")
        );
    }
    // A fragment core's parse refuses.
    let err = refused(json!([{ "fragment": { "sprites": { "x": { "path": 3 } } } }]));
    assert!(
        err.starts_with("fam: its fragment 'assets/manifest.json': assets.sprites.x: "),
        "{err}"
    );
    // A builder exiting 1: the last 20 lines of its log.
    let mut actions: Vec<Value> = (1..=25)
        .map(|n| json!({ "say": format!("said {n:02}") }))
        .collect();
    actions.push(json!({ "exit": 1 }));
    let err = refused(Value::Array(actions));
    assert!(
        err.starts_with(
            "fam: its builder exited with 1; the last lines of target/tungsten/logs/fam.log:\n"
        ) && err.contains("\n  said 06\n")
            && err.contains("\n  said 25\nnothing written")
            && !err.contains("said 05"),
        "{err}"
    );
    // A stage's manifest core's load refuses: a file no one makes.
    let err = refused(
        json!([{ "fragment": { "sprites": { "ghost": { "path": "sprites/ghost.png" } } } }]),
    );
    assert!(
        err.starts_with("'assets/manifest.json' as the build would write it does not load: ")
            && err.contains("ghost"),
        "{err}"
    );
    // A link, which could lead out of the game.
    #[cfg(unix)]
    assert_eq!(
        refused(json!([{ "link": ["assets/link.txt", "/etc/hostname"] }])),
        "fam: its output 'assets/link.txt' is a link; a builder writes files"
    );
    // Two families making one file, or one entry.
    let f = Fixture::new(MANIFEST);
    f.family(
        "p",
        json!({}),
        &json!([{ "text": ["assets/same.txt", "p"] }]),
    );
    f.family(
        "q",
        json!({}),
        &json!([{ "text": ["assets/same.txt", "q"] }]),
    );
    assert_eq!(
        f.refused(&all()),
        "q: 'assets/same.txt' is p's file too; one family makes a file, nothing written"
    );
    f.actions("q", &json!([{ "text": ["assets/q.txt", "q"] }]));
    f.build(&all()).unwrap();
    f.actions("q", &json!([{ "text": ["assets/same.txt", "p"] }]));
    assert_eq!(
        f.refused(&named(&["q"])),
        "q: 'assets/same.txt' is p's file too; one family makes a file, nothing written"
    );
    let entry = json!({ "fragment": { "sounds": { "hit": { "path": "p.txt" } } } });
    f.actions("p", &json!([{ "text": ["assets/p.txt", "p"] }, entry]));
    f.actions("q", &json!([entry]));
    assert_eq!(
        f.refused(&all()),
        "q: `sounds.hit` is p's entry too; one family makes an entry, nothing written"
    );
}

#[test]
fn a_lock_holds_its_families_files() {
    let f = Fixture::new(MANIFEST);
    let a = rgba_png([2, 2], [1, 1, 1, 255]);
    let b = rgba_png([2, 2], [2, 2, 2, 255]);
    let c = rgba_png([2, 2], [3, 3, 3, 255]);
    f.art("a.png", &a);
    f.art("b.png", &b);
    f.art("c.png", &c);
    f.art("a_rgb.png", rgb_png([2, 2], [1, 1, 1]));
    let copy = |to: &str, from: &str| json!({ "copy": [format!("assets/sprites/{to}.png"), format!("../art/{from}.png")] });
    f.family(
        "art",
        json!({ "lock": true }),
        &json!([copy("a", "a"), copy("b", "b")]),
    );
    f.build(&all()).unwrap();
    let lock = Lock {
        date: "2026-12-07".to_owned(),
        files: [("assets/sprites/a.png", &a), ("assets/sprites/b.png", &b)]
            .map(|(rel, bytes)| (rel.to_owned(), sha256::hex_digest(bytes)))
            .into(),
    };
    f.put(
        LOCKS,
        locks_text(&BTreeMap::from([("art".to_owned(), lock)])),
    );
    assert_eq!(read_locks(&f.game).unwrap()["art"].files.len(), 2);
    f.build(&all()).unwrap();
    let unlock = "\na locked family's files change only after `tungsten asset unlock`, which is the owner's (D-223); nothing written";
    // A changed, a gained and a lost file.
    for (actions, broken) in [
        (
            json!([copy("a", "c"), copy("b", "b")]),
            "would change assets/sprites/a.png",
        ),
        (
            json!([copy("a", "a"), copy("b", "b"), copy("c", "c")]),
            "would gain assets/sprites/c.png",
        ),
        (json!([copy("a", "a")]), "would lose assets/sprites/b.png"),
    ] {
        f.actions("art", &actions);
        assert_eq!(
            f.refused(&all()),
            format!("art is locked (2026-12-07): {broken}{unlock}")
        );
    }
    // A locked file changed in the game, its builder agreeing.
    f.put("assets/sprites/a.png", &c);
    f.actions("art", &json!([copy("a", "c"), copy("b", "b")]));
    assert_eq!(
        f.refused(&all()),
        format!("art is locked (2026-12-07): would change assets/sprites/a.png{unlock}")
    );
    let checked = f.build(&check()).unwrap();
    assert!(!checked.passed);
    assert_eq!(
        checked.lines,
        [
            "lock: art is locked (2026-12-07): would change assets/sprites/a.png",
            "drift: 1 findings over 1 families, 2 files and 0 entries"
        ]
    );
    // The builder making the locked file again: --check names the game's.
    f.actions("art", &json!([copy("a", "a"), copy("b", "b")]));
    let checked = f.build(&check()).unwrap();
    assert_eq!(
        checked.lines,
        [
            "changed: 'assets/sprites/a.png' (art)",
            "lock: 'assets/sprites/a.png' (art) in the game is not its locked file, which the build puts back",
            "drift: 2 findings over 1 families, 2 files and 0 entries"
        ]
    );
    f.build(&all()).unwrap();
    assert_eq!(f.read("assets/sprites/a.png"), a);
    // A fresh PNG of the locked pixels in other bytes.
    f.actions("art", &json!([copy("a", "a_rgb"), copy("b", "b")]));
    f.build(&all()).unwrap();
    assert_eq!(f.read("assets/sprites/a.png"), a);
    assert!(f.build(&check()).unwrap().passed);
}

#[test]
fn check_names_the_drift_and_writes_nothing() {
    let f = Fixture::new(MANIFEST);
    f.put("assets/sprites/a.png", rgba_png([1, 1], [5, 5, 5, 255]));
    let art = |files: &[&str]| {
        let mut actions: Vec<Value> = files
            .iter()
            .map(|name| json!({ "text": [format!("assets/{name}.txt"), name] }))
            .collect();
        actions.push(json!({ "fragment": { "sprites": { "a": { "path": "sprites/a.png" } } } }));
        Value::Array(actions)
    };
    f.family("art", json!({}), &art(&["t1", "t2", "t3"]));
    f.build(&all()).unwrap();
    std::fs::remove_file(f.game.join(STAMPS)).unwrap();
    let before = f.tree();
    let checked = f.build(&check()).unwrap();
    assert!(checked.passed);
    assert_eq!(
        checked.lines,
        ["no drift: 1 families, 3 files and 1 entries hold"]
    );
    assert!(!f.game.join(STAMPS).exists());
    // A changed, a missing and an obsolete file, and a changed entry.
    f.put("assets/t1.txt", "edited");
    f.remove("assets/t2.txt");
    f.actions("art", &art(&["t1", "t2"]));
    let manifest = f.text("assets/manifest.json");
    f.put(
        "assets/manifest.json",
        manifest.replace(
            "\"sprites/a.png\"",
            "\"sprites/a.png\", \"filter\": \"linear\"",
        ),
    );
    let before_drift = f.tree();
    assert_ne!(before_drift, before);
    let checked = f.build(&check()).unwrap();
    assert!(!checked.passed);
    assert_eq!(
        checked.lines,
        [
            "changed: 'assets/t1.txt' (art)",
            "missing: 'assets/t2.txt' (art)",
            "obsolete: 'assets/t3.txt' (art)",
            "entry changed: `sprites.a` in 'assets/manifest.json'",
            "'tools/outputs.json' would change",
            "drift: 5 findings over 1 families, 2 files and 1 entries"
        ]
    );
    assert_eq!(f.tree(), before_drift);
    assert!(!f.game.join(STAMPS).exists());
}

#[test]
fn a_family_whose_file_is_gone_leaves_nothing() {
    let f = Fixture::new(MANIFEST);
    f.put("assets/sprites/a.png", rgba_png([1, 1], [5, 5, 5, 255]));
    f.family(
        "art",
        json!({}),
        &json!([{ "copy": ["assets/sprites/b.png", "assets/sprites/a.png"] },
                { "fragment": { "sprites": { "b": { "path": "sprites/b.png" } } } }]),
    );
    f.family(
        "keep",
        json!({}),
        &json!([{ "text": ["assets/keep.txt", "keep"] }]),
    );
    f.build(&all()).unwrap();
    assert!(f.has("assets/sprites/b.png"));
    f.remove("tools/families/art.json");
    let outcome = f.build(&changed()).unwrap();
    assert_eq!(outcome.lines[0], "art: no family file; its outputs removed");
    assert!(!f.has("assets/sprites/b.png"));
    assert_eq!(f.text("assets/manifest.json"), MANIFEST);
    assert_eq!(
        read_inventory(&f.game).unwrap().keys().collect::<Vec<_>>(),
        ["keep"]
    );
    assert!(f.has("assets/keep.txt"));
}

#[test]
fn a_dry_run_and_a_failed_write_leave_the_game() {
    let f = Fixture::new(MANIFEST);
    f.put("assets/sprites/a.png", rgba_png([1, 1], [5, 5, 5, 255]));
    f.family(
        "art",
        json!({}),
        &json!([{ "text": ["assets/one.txt", "1"] }, { "text": ["assets/two.txt", "2"] },
                { "fragment": { "sprites": { "a": { "path": "sprites/a.png" } } } }]),
    );
    let before = f.tree();
    let outcome = f
        .build(&BuildArgs {
            dry_run: true,
            ..all()
        })
        .unwrap();
    assert_eq!(
        outcome.lines,
        [
            "art: would write 2 of 2 files; changed 1 of 1 entries",
            "1 families in 1 waves: would write 2 files, removed 0, changed 1 entries; 'assets/manifest.json' would be written, 'tools/outputs.json' would be written",
            "dry run: nothing written"
        ]
    );
    assert_eq!(f.tree(), before);
    assert!(!f.game.join(STAMPS).exists());
    // The second write fails: the first is put back.
    let mut calls = 0;
    let mut failing = |path: &Path, bytes: Option<&[u8]>| {
        calls += 1;
        if calls == 2 {
            anyhow::bail!("the disk is full");
        }
        write_file(path, bytes)
    };
    let err = build(&f.game, &all(), &mut failing).unwrap_err();
    assert!(format!("{err:#}").contains("the disk is full"), "{err:#}");
    assert_eq!(f.tree(), before);
    assert!(!f.game.join(STAMPS).exists());
    // Every write goes through the writer, the stamps last.
    let mut written: Vec<String> = Vec::new();
    let mut recording = |path: &Path, bytes: Option<&[u8]>| {
        written.push(game_relative(&f.game, path));
        write_file(path, bytes)
    };
    build(&f.game, &all(), &mut recording).unwrap();
    assert_eq!(
        written,
        [
            "assets/one.txt",
            "assets/two.txt",
            "assets/manifest.json",
            "tools/outputs.json",
            STAMPS
        ]
    );
}

#[test]
fn keys_name_their_place_in_the_manifest() {
    assert_eq!(key_path("sprites.crate"), ["sprites", "crate"]);
    assert_eq!(key_path("sprites.a.b"), ["sprites", "a.b"]);
    assert_eq!(key_path("data.items.sword"), ["data", "items", "sword"]);
    assert_eq!(key_path("boot"), ["boot"]);
    assert_eq!(key_path("font_fallback"), ["font_fallback"]);
    let fragment = json!({
        "sprites": { "a": { "path": "a.png" } },
        "data": { "items": { "sword": { "damage": 3 } } },
        "boot": { "logo": "a" }
    });
    let entries = entries_of(fragment.as_object().unwrap());
    assert_eq!(
        entries.keys().collect::<Vec<_>>(),
        ["boot", "data.items.sword", "sprites.a"]
    );
    assert_eq!(
        value_at(&fragment, &key_path("data.items.sword")),
        Some(&json!({ "damage": 3 }))
    );
    // Numbers compare by value.
    assert!(same(&json!({ "a": [1, 2.0] }), &json!({ "a": [1.0, 2] })));
    assert!(!same(&json!({ "a": 1 }), &json!({ "a": 1, "b": 2 })));
    assert!(!same(&json!([1, 2]), &json!([2, 1])));
    // An entry's path from the game's folder; out of the manifest's
    // folder is none (D-224).
    let game = Game {
        dir: PathBuf::from("/g"),
        manifest: PathBuf::from("/g/assets/manifest.json"),
        manifest_rel: "assets/manifest.json".to_owned(),
        folder: "assets".to_owned(),
    };
    assert_eq!(
        game.entry_file("sprites/./a/../b.png").as_deref(),
        Some("assets/sprites/b.png")
    );
    assert_eq!(game.entry_file("../a.png"), None);
    assert_eq!(game.entry_file("/a.png"), None);
    assert_eq!(game.entry_file("a\\..\\..\\b.png"), None);
}

#[test]
fn globs_name_the_games_files() {
    let f = Fixture::new(MANIFEST);
    for rel in [
        "tools/gen.py",
        "tools/lib/a.py",
        "tools/lib/deep/b.py",
        "tools/lib/c.txt",
        "target/x.py",
    ] {
        f.put(rel, "x");
    }
    let names = |pattern: &str| expand(&f.game, pattern);
    assert_eq!(names("tools/gen.py"), ["tools/gen.py"]);
    assert_eq!(names("tools/*.py"), ["tools/gen.py"]);
    assert_eq!(
        names("tools/**/*.py"),
        ["tools/gen.py", "tools/lib/a.py", "tools/lib/deep/b.py"]
    );
    assert_eq!(names("tools/lib/*"), ["tools/lib/a.py", "tools/lib/c.txt"]);
    // `**` from the game's folder leaves out target/.
    assert_eq!(
        names("**/*.py"),
        ["tools/gen.py", "tools/lib/a.py", "tools/lib/deep/b.py"]
    );
    assert_eq!(names("tools/missing.py"), Vec::<String>::new());
    assert!(wildcard("a*b*c", "aXbYc") && wildcard("*", "") && !wildcard("a*c", "ab"));
    // A path among the inputs that names no file stamps as absent: the
    // build goes on, and the file's coming builds the family again.
    f.family("gen", json!({ "inputs": ["tools/missing.py"] }), &json!([]));
    assert_eq!(built(&f.build(&changed()).unwrap()), ["gen"]);
    assert_eq!(built(&f.build(&changed()).unwrap()), Vec::<String>::new());
    f.put("tools/missing.py", "here now");
    assert_eq!(built(&f.build(&changed()).unwrap()), ["gen"]);
    // An input another family makes, before its first build.
    f.family(
        "tiles",
        json!({}),
        &json!([{ "text": ["assets/tiles.txt", "tiles"] }]),
    );
    f.family(
        "walls",
        json!({ "uses": ["tiles"], "inputs": ["assets/tiles.txt"] }),
        &json!([{ "from_stage": ["assets/walls.txt", "assets/tiles.txt"] }]),
    );
    assert_eq!(built(&f.build(&changed()).unwrap()), ["tiles", "walls"]);
    assert_eq!(f.text("assets/walls.txt"), "tiles");
    assert_eq!(built(&f.build(&changed()).unwrap()), Vec::<String>::new());
}

#[test]
fn the_inventory_reads_and_writes() {
    let inventory = Inventory::from([(
        "props".to_owned(),
        Owned {
            entries: BTreeSet::from(["sprites.crate".to_owned()]),
            files: BTreeSet::from(["assets/sprites/crate.png".to_owned()]),
            placeholders: BTreeSet::new(),
        },
    )]);
    let text = inventory_text(&inventory);
    assert_eq!(
        text,
        "{\n  \"props\": {\n    \"entries\": [\n      \"sprites.crate\"\n    ],\n    \"files\": [\n      \"assets/sprites/crate.png\"\n    ],\n    \"placeholders\": []\n  }\n}\n"
    );
    let f = Fixture::new(MANIFEST);
    assert_eq!(read_inventory(&f.game).unwrap(), Inventory::new());
    f.put(INVENTORY, &text);
    assert_eq!(read_inventory(&f.game).unwrap(), inventory);
    // An older generator's flat list goes before the first build.
    f.put(INVENTORY, "[\"assets/sprites/crate.png\"]\n");
    let err = read_inventory(&f.game).unwrap_err().to_string();
    assert!(
        err.contains("one an older generator wrote goes before the first build"),
        "{err}"
    );
    f.put(INVENTORY, "{ \"props\": { \"files\": [1] } }");
    assert_eq!(
        read_inventory(&f.game).unwrap_err().to_string(),
        "'tools/outputs.json': props.files: must be an array of strings"
    );
}

/// A brief: a family file with no builder declaring a sprite, a sheet, a
/// clip over the sheet and a sound, each with its `expect`.
fn brief() -> Value {
    json!({
        "assets": {
            "sprites": { "crate": { "path": "sprites/crate.png", "anchor": [12, 23], "expect": { "size": [24, 24], "feet": 23, "anchor": true } } },
            "sheets": { "crate_open": { "path": "sprites/crate_open.png", "frame": [24, 24], "expect": { "count": 3 } } },
            "animations": { "crate_open": { "path": "animations/crate_open.json", "expect": { "durations": [60, 60, 120], "looping": false } } },
            "sounds": { "crate_hit": { "path": "sounds/crate_hit.wav", "expect": { "length": [0.1, 0.4] } } }
        }
    })
}

const BRIEF_FILES: [&str; 4] = [
    "assets/animations/crate_open.json",
    "assets/sounds/crate_hit.wav",
    "assets/sprites/crate.png",
    "assets/sprites/crate_open.png",
];

#[test]
fn a_brief_builds_its_placeholders() {
    let f = Fixture::new(MANIFEST);
    f.put("tools/families/crate.json", brief().to_string());
    let outcome = f.build(&all()).unwrap();
    assert_eq!(
        outcome.lines[0],
        "crate: wrote 4 of 4 files, 4 placeholders; changed 4 of 4 entries"
    );
    let assets = &brief()["assets"];
    assert_eq!(
        f.read("assets/sprites/crate.png"),
        placeholder::sprite("sprites.crate", &assets["sprites"]["crate"]).unwrap()
    );
    assert_eq!(
        png::decode(&f.read("assets/sprites/crate_open.png"))
            .unwrap()
            .size,
        [72, 24]
    );
    let clip: Value = serde_json::from_slice(&f.read("assets/animations/crate_open.json")).unwrap();
    assert_eq!(
        clip,
        json!({ "looping": false, "frames": [
            { "sprite": "crate_open_0", "duration_ms": 60 },
            { "sprite": "crate_open_1", "duration_ms": 60 },
            { "sprite": "crate_open_2", "duration_ms": 120 }
        ] })
    );
    assert_eq!(
        f.read("assets/sounds/crate_hit.wav"),
        placeholder::sound(&assets["sounds"]["crate_hit"]).unwrap()
    );
    let owned = &read_inventory(&f.game).unwrap()["crate"];
    assert!(owned.files.is_empty());
    assert_eq!(
        owned.placeholders,
        BTreeSet::from(BRIEF_FILES.map(str::to_owned))
    );
    // The game's manifest resolves over them, the clip's sheet its 3 frames.
    let loaded =
        tungsten_core::assets::ResolvedManifest::load(f.game.join("assets/manifest.json")).unwrap();
    let frames: Vec<&String> = (loaded.contracts.iter())
        .filter(|contract| contract.id == "crate_open")
        .flat_map(|contract| &contract.frames)
        .collect();
    assert_eq!(frames, ["crate_open_0", "crate_open_1", "crate_open_2"]);
    // The same bytes again: a fresh build finds no drift, and a rebuild
    // writes nothing.
    assert!(f.build(&check()).unwrap().passed);
    let before = f.tree();
    let again = f.build(&all()).unwrap();
    assert_eq!(
        again.lines[0],
        "crate: wrote 0 of 4 files, 4 placeholders; changed 0 of 4 entries"
    );
    assert_eq!(f.tree(), before);
    // A placeholder gone is made again.
    f.remove("assets/sprites/crate.png");
    assert_eq!(built(&f.build(&changed()).unwrap()), ["crate"]);
    assert_eq!(f.tree(), before);
}

#[test]
fn a_family_of_clips_alone_plays_the_sprites_it_expects() {
    let f = Fixture::new(MANIFEST);
    f.put("tools/families/crate.json", brief().to_string());
    let clips = |expect: Value| {
        let entry = json!({ "path": "animations/crate_shut.json", "expect": expect });
        let family = json!({ "assets": { "animations": { "crate_shut": entry } } });
        f.put("tools/families/moves.json", family.to_string());
    };
    // Another family's frames, by name and in its own order.
    clips(json!({ "sprites": ["crate_open_2", "crate_open_0"], "looping": false }));
    let outcome = f.build(&all()).unwrap();
    assert_eq!(
        outcome.lines[1],
        "moves: wrote 1 of 1 files, 1 placeholders; changed 1 of 1 entries"
    );
    let clip: Value = serde_json::from_slice(&f.read("assets/animations/crate_shut.json")).unwrap();
    assert_eq!(
        clip,
        json!({ "looping": false, "frames": [
            { "sprite": "crate_open_2", "duration_ms": 100 },
            { "sprite": "crate_open_0", "duration_ms": 100 }
        ] })
    );
    // Without them there is nothing of its own to play.
    f.remove("assets/animations/crate_shut.json");
    clips(json!({ "frames": 2 }));
    assert_eq!(
        f.build(&all()).unwrap_err().to_string(),
        "moves: `animations.crate_shut`'s placeholder: its family makes no sheet or sprite for the clip to play; nothing written"
    );
}

/// `family`'s stamp as the CLI wrote it before a stamp held how placeholders
/// are drawn, for a family with no inputs and no uses.
fn stamp_before(f: &Fixture, family: &str) -> String {
    let rel = format!("tools/families/{family}.json");
    let file = f.read(&rel);
    let fields: Value = serde_json::from_slice(&file).unwrap();
    let mut hash = Sha256::new();
    hash.framed(b"tungsten asset stamp 1");
    hash.framed(b"builder");
    for arg in fields["builder"].as_array().into_iter().flatten() {
        hash.framed(arg.as_str().unwrap().as_bytes());
    }
    for part in [&b"inputs"[..], b"file", rel.as_bytes(), &file, b"uses"] {
        hash.framed(part);
    }
    sha256::hex(&hash.finish())
}

#[test]
fn placeholders_drawn_otherwise_are_built_again() {
    let f = Fixture::new(MANIFEST);
    // A brief, a family whose builder makes every file, and one whose
    // builder makes one sprite of its two.
    f.put("tools/families/crate.json", brief().to_string());
    f.family("a", json!({}), &json!([{ "text": ["assets/a.txt", "a"] }]));
    f.art("made.png", rgba_png([2, 2], [9, 9, 9, 255]));
    f.family(
        "part",
        json!({ "assets": { "sprites": {
            "made": { "path": "sprites/made.png" },
            "unmade": { "path": "sprites/unmade.png" }
        } } }),
        &json!([{ "copy": ["assets/sprites/made.png", "../art/made.png"] }]),
    );
    f.build(&changed()).unwrap();
    let mut saved: BTreeMap<String, String> = serde_json::from_slice(&f.read(STAMPS)).unwrap();
    // A family with no placeholder keeps the stamp an earlier CLI gave it.
    assert_eq!(saved["a"], stamp_before(&f, "a"));
    // One with any, as that CLI drew and stamped it, is built again, and
    // once.
    let families = ["crate", "part"];
    let files = ["assets/sprites/crate.png", "assets/sprites/unmade.png"];
    let drawn = files.map(|rel| f.read(rel));
    for (family, rel) in families.into_iter().zip(files) {
        let before = stamp_before(&f, family);
        assert_ne!(saved[family], before, "{family}");
        saved.insert(family.to_owned(), before);
        f.put(rel, rgba_png([24, 24], [255, 0, 255, 255]));
    }
    f.put(STAMPS, serde_json::to_string(&saved).unwrap());
    assert_eq!(built(&f.build(&changed()).unwrap()), families);
    assert_eq!(files.map(|rel| f.read(rel)), drawn);
    assert_eq!(
        f.build(&changed()).unwrap().lines,
        ["nothing to build: each family's stamp holds and its files are there"]
    );
}

#[test]
fn a_builders_file_replaces_its_placeholder() {
    let f = Fixture::new(MANIFEST);
    let entry = json!({ "path": "sprites/crate.png", "expect": { "size": [2, 2] } });
    f.family(
        "props",
        json!({ "assets": { "sprites": { "crate": entry } } }),
        &json!([]),
    );
    let rel = "assets/sprites/crate.png";
    let placeholders = |f: &Fixture| {
        read_inventory(&f.game).unwrap()["props"]
            .placeholders
            .clone()
    };
    let files = |f: &Fixture| read_inventory(&f.game).unwrap()["props"].files.clone();
    let first = f.build(&all()).unwrap();
    assert_eq!(
        first.lines[0],
        "props: wrote 1 of 1 files, 1 placeholders; changed 1 of 1 entries"
    );
    assert_eq!(placeholders(&f), BTreeSet::from([rel.to_owned()]));
    let art = rgba_png([2, 2], [9, 9, 9, 255]);
    f.art("crate.png", &art);
    f.actions("props", &json!([{ "copy": [rel, "../art/crate.png"] }]));
    let second = f.build(&all()).unwrap();
    assert_eq!(
        second.lines[0],
        "props: wrote 1 of 1 files; changed 0 of 1 entries"
    );
    assert_eq!(f.read(rel), art);
    assert_eq!(placeholders(&f), BTreeSet::new());
    assert_eq!(files(&f), BTreeSet::from([rel.to_owned()]));
    // The builder making it no more, the placeholder is back.
    f.actions("props", &json!([]));
    f.build(&all()).unwrap();
    assert_eq!(
        f.read(rel),
        placeholder::sprite("sprites.crate", &entry).unwrap()
    );
    assert_eq!(placeholders(&f), BTreeSet::from([rel.to_owned()]));
    assert_eq!(files(&f), BTreeSet::new());
}

#[test]
fn aseprite_entries_and_hand_made_files_take_no_placeholder() {
    let f = Fixture::new(MANIFEST);
    let hand = json!({ "assets": {
        "aseprite": { "walker": { "path": "sprites/walker.aseprite" } },
        "sprites": { "drawn": { "path": "sprites/drawn.png", "expect": { "size": [2, 2] } } }
    } });
    f.put("tools/families/hand.json", hand.to_string());
    assert_eq!(
        f.refused(&all()),
        "hand: `aseprite.walker` names 'assets/sprites/walker.aseprite', which no builder made; `aseprite` entries take no placeholder, nothing written"
    );
    // Hand-made files, which no family made, stand.
    let drawn = rgba_png([2, 2], [7, 7, 7, 255]);
    f.put(
        "assets/sprites/walker.aseprite",
        std::fs::read(WALKER).unwrap(),
    );
    f.put("assets/sprites/drawn.png", &drawn);
    let outcome = f.build(&all()).unwrap();
    assert_eq!(
        outcome.lines[0],
        "hand: wrote 0 of 0 files; changed 2 of 2 entries"
    );
    assert_eq!(f.read("assets/sprites/drawn.png"), drawn);
    let owned = &read_inventory(&f.game).unwrap()["hand"];
    assert!(owned.files.is_empty() && owned.placeholders.is_empty());
    // The drawn file gone, a placeholder stands in.
    f.remove("assets/sprites/drawn.png");
    let outcome = f.build(&all()).unwrap();
    assert_eq!(
        outcome.lines[0],
        "hand: wrote 1 of 1 files, 1 placeholders; changed 0 of 2 entries"
    );
}

#[test]
fn a_builders_file_takes_over_another_familys_placeholder() {
    let f = Fixture::new(MANIFEST);
    let art = rgba_png([2, 2], [4, 4, 4, 255]);
    f.art("hero.png", &art);
    let rel = "assets/sprites/hero.png";
    let hero = json!({ "assets": { "sprites": { "hero": { "path": "sprites/hero.png" } } } });
    f.put("tools/families/brief.json", hero.to_string());
    f.family(
        "base",
        json!({}),
        &json!([{ "text": ["assets/base.txt", "base"] }]),
    );
    let copy = json!([{ "copy": [rel, "../art/hero.png"] }]);
    // After the brief in its wave, and in a later wave.
    for uses in [json!({}), json!({ "uses": ["base"] })] {
        f.family("painter", uses, &copy);
        let outcome = f.build(&all()).unwrap();
        assert!(
            outcome.lines[1].starts_with("brief: wrote 0 of 0 files; changed "),
            "{outcome:?}"
        );
        assert_eq!(f.read(rel), art);
        let inventory = read_inventory(&f.game).unwrap();
        assert!(inventory["brief"].files.is_empty() && inventory["brief"].placeholders.is_empty());
        assert_eq!(inventory["painter"].files, BTreeSet::from([rel.to_owned()]));
    }
}

#[test]
fn a_locked_familys_placeholders_fail_the_check() {
    let f = Fixture::new(MANIFEST);
    f.put("tools/families/crate.json", brief().to_string());
    f.build(&all()).unwrap();
    let files = BRIEF_FILES.map(|rel| (rel.to_owned(), sha256::hex_digest(&f.read(rel))));
    let lock = Lock {
        date: "2026-12-07".to_owned(),
        files: files.into(),
    };
    f.put(
        LOCKS,
        locks_text(&BTreeMap::from([("crate".to_owned(), lock)])),
    );
    let checked = f.build(&check()).unwrap();
    assert!(!checked.passed);
    assert_eq!(
        checked.lines,
        [
            "lock: crate is locked and has placeholders: assets/animations/crate_open.json, assets/sounds/crate_hit.wav, assets/sprites/crate.png, assets/sprites/crate_open.png",
            "drift: 1 findings over 1 families, 4 files and 4 entries"
        ]
    );
}

#[test]
fn a_placeholder_clip_plays_a_named_sheets_frames() {
    let sheet = json!({
        "path": "sprites/gate.png",
        "frame": [16, 16],
        "names": ["shut", "open", "ajar"]
    });
    let clip = json!({ "path": "animations/gate.json" });
    let family = json!({ "assets": {
        "sheets": { "gate": sheet },
        "animations": { "gate_swing": clip }
    } });
    // Over a placeholder, and over a drawn sheet with a cell to spare.
    for (drawn, size) in [(None, [48, 16]), (Some([32, 32]), [32, 32])] {
        let f = Fixture::new(MANIFEST);
        f.put("tools/families/gate.json", family.to_string());
        if let Some(size) = drawn {
            f.put("assets/sprites/gate.png", rgba_png(size, [7, 7, 7, 255]));
        }
        f.build(&all()).unwrap();
        let clip: Value = serde_json::from_slice(&f.read("assets/animations/gate.json")).unwrap();
        let played: Vec<&str> = (clip["frames"].as_array().unwrap().iter())
            .map(|frame| frame["sprite"].as_str().unwrap())
            .collect();
        // Four frames, as a clip that expects none, over the sheet's three.
        assert_eq!(played, ["gate_shut", "gate_open", "gate_ajar", "gate_shut"]);
        let sheet = png::decode(&f.read("assets/sprites/gate.png")).unwrap();
        assert_eq!(sheet.size, size);
    }
}
