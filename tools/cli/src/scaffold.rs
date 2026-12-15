//! `tungsten new feature|enemy|status <name>` (8.5): a working part of the
//! game in the current folder, with its test.
//!
//! `feature` writes `src/features/<name>/`: a plugin that registers a
//! component and adds a system, listed in `src/features/mod.rs` and
//! `src/lib.rs`, its plugin added last in `game::register`, and the
//! template's schedule snapshot moved to hold its system. `enemy` writes a
//! still enemy's prefab with its manifest entry, the tags it names and a
//! brief for its sprite, then builds that family as `asset build` does.
//! `status` writes an effect that grants `status.<name>`, with its entry
//! and its tag, then checks the game. Each writes `tests/game/<name>.rs`,
//! whose test runs the game through `tests/game/main.rs`'s `harness()` and
//! `start()`, with its `mod` line.
//!
//! The name is checked, then the game: what the part needs is there, the
//! name binds nothing where its `mod` lines go, and no file, manifest ID or
//! tag of the game takes it. Every file and edit is planned before any is
//! written, then written as one set ([`write_set`]). An edit keeps every
//! other byte and the file's line endings; `mod` lines go in rustfmt's
//! order, and the texts, in `scaffold/`, are as rustfmt writes them, so the
//! game's `cargo fmt --check` passes after it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, anyhow, bail};
use serde_json::{Value, json};
use tungsten_core::assets::ResolvedManifest;

use crate::generate::{self, BuildArgs};
use crate::level::{self, Write, Writer, game_relative, write_file, write_set};
use crate::{check, family, new, serial};

/// What `tungsten new <part> <name>` adds to a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    /// A feature: a plugin, its component and its system.
    Feature,
    /// A still enemy: its prefab and its sprite's brief.
    Enemy,
    /// A status: an effect that grants a tag.
    Status,
}

impl Part {
    /// The part `word` names.
    pub(crate) fn named(word: &str) -> Option<Self> {
        match word {
            "feature" => Some(Self::Feature),
            "enemy" => Some(Self::Enemy),
            "status" => Some(Self::Status),
            _ => None,
        }
    }

    /// The word that names it.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Feature => "feature",
            Self::Enemy => "enemy",
            Self::Status => "status",
        }
    }
}

/// The longest name: up to it the texts' lines stay as rustfmt writes
/// them, so the game's `cargo fmt --check` passes.
const MAX_NAME: usize = 32;
/// The template's modules, which no part takes.
const MODULES: [&str; 9] = [
    "game", "save", "shell", "sample", "features", "shared", "lib", "main", "tests",
];
/// The crates a `mod` line in a crate root would shadow.
const ROOTS: [&str; 2] = ["std", "core"];
/// The game's tests, whose `harness()` and `start()` a part's test runs.
const TESTS: &str = "tests/game/main.rs";
/// The template's schedule snapshot, which a feature's system moves.
const SNAPSHOT: &str = "tests/game/sample.rs";
/// The widest line rustfmt keeps.
const WIDTH: usize = 100;
/// The tags file a game with none gets, under the manifest's folder.
const TAGS_FILE: &str = "data/tags.json";
/// That file's `data.tags` ID.
const TAGS_ID: &str = "game";
/// The tags an enemy names.
const ENEMY_TAGS: [&str; 2] = ["team.enemy", "team.player"];
/// The sample's spawn grace, which an enemy's touch spares when the game
/// declares it.
const SPAWNING: &str = "status.spawning";
/// The sound an enemy's hit plays when the game has it.
const HIT_SOUND: &str = "hit";

const FEATURE_MOD: &str = include_str!("scaffold/feature_mod.txt");
const FEATURE_COMPONENTS: &str = include_str!("scaffold/feature_components.txt");
const FEATURE_SYSTEMS: &str = include_str!("scaffold/feature_systems.txt");
const FEATURE_TEST: &str = include_str!("scaffold/feature_test.txt");
const FEATURES_MOD: &str = include_str!("scaffold/features_mod.txt");
const ENEMY_PREFAB: &str = include_str!("scaffold/enemy_prefab.txt");
const ENEMY_FAMILY: &str = include_str!("scaffold/enemy_family.txt");
const ENEMY_TEST: &str = include_str!("scaffold/enemy_test.txt");
const STATUS_EFFECT: &str = include_str!("scaffold/status_effect.txt");
const STATUS_TEST: &str = include_str!("scaffold/status_test.txt");

/// Runs `tungsten new <part> <name>` on the game in `dir`: the part
/// written, then an enemy's sprite built and the game checked, or a
/// status's game checked; `false` when the build or the check failed.
pub(crate) fn run(dir: &Path, part: Part, name: &str) -> anyhow::Result<bool> {
    // A name off the rule or a folder that is no game's takes not even the
    // lock, which `asset` verbs share.
    check_name(part, name)
        .and_then(|()| require(dir, part))
        .map_err(|e| anyhow!("{e:#}; nothing written"))?;
    let _held = serial::hold(dir)?;
    let made = make(dir, part, name, &mut write_file)?;
    for line in &made.report {
        println!("{line}");
    }
    match part {
        Part::Feature => Ok(true),
        Part::Status => check::run(dir, None),
        Part::Enemy => {
            let args = BuildArgs {
                families: vec![name.to_owned()],
                ..BuildArgs::default()
            };
            let rerun = format!(
                "{} written; once the error is fixed, `tungsten asset build {name}` builds its sprite and checks the game",
                made.written.join(", ")
            );
            match generate::run(dir, &args) {
                Ok(true) => Ok(true),
                Ok(false) => {
                    eprintln!("tungsten new: {rerun}");
                    Ok(false)
                }
                Err(e) => Err(anyhow!("{e:#}\n{rerun}")),
            }
        }
    }
}

/// What a part wrote.
pub(crate) struct Made {
    /// What to print: each file, made or edited, then what to do next.
    pub(crate) report: Vec<String>,
    /// Each file written, relative to the game's folder.
    pub(crate) written: Vec<String>,
}

/// Plans `part` named `name` in the game in `dir`, refusing before anything
/// is written, then writes its files through `write` as one set.
///
/// # Errors
///
/// A refusal, nothing written: a name off the rule, a game without what
/// the part needs, a name bound where its `mod` lines go or taken by a
/// file, a manifest ID or a tag, a file the edits cannot be made in; a
/// write that fails, with what it wrote put back.
pub(crate) fn make(
    dir: &Path,
    part: Part,
    name: &str,
    write: &mut Writer<'_>,
) -> anyhow::Result<Made> {
    let plan = plan(dir, part, name).map_err(|e| anyhow!("{e:#}; nothing written"))?;
    write_set(dir, &plan.set, write)?;
    let written: Vec<String> = plan
        .set
        .iter()
        .map(|file| game_relative(dir, &file.path))
        .collect();
    let mut report = vec![format!("tungsten new {} {name}:", part.word())];
    for (file, rel) in plan.set.iter().zip(&written) {
        let how = if file.what == MADE {
            "made  "
        } else {
            "edited"
        };
        report.push(format!("  {how} {rel}"));
    }
    report.extend(plan.notes);
    report.push(format!("Next: cargo test --test game {name}"));
    Ok(Made { report, written })
}

/// A file a part makes and one it edits, as [`write_set`]'s messages name
/// them.
const MADE: &str = "the new file";
const EDITED: &str = "the edited file";

/// A part's files and edits, decided before any is written.
struct Plan {
    set: Vec<Write>,
    /// What the report says after the files.
    notes: Vec<String>,
}

impl Plan {
    fn make(&mut self, path: PathBuf, text: String) {
        self.set.push(Write {
            what: MADE,
            path,
            bytes: Some(text.into_bytes()),
        });
    }

    fn edit(&mut self, path: PathBuf, text: String) {
        self.set.push(Write {
            what: EDITED,
            path,
            bytes: Some(text.into_bytes()),
        });
    }
}

/// Every file and edit of `part` named `name` in the game in `dir`.
fn plan(dir: &Path, part: Part, name: &str) -> anyhow::Result<Plan> {
    check_name(part, name)?;
    let game = Game::open(dir, part)?;
    if game.cargo.contains(name) {
        bail!(
            "`{name}` is a crate Cargo.toml names, the game's or a dependency, which a `mod {name}` line would shadow"
        );
    }
    if bound_names(&game.tests).contains(name) {
        bail!(
            "{TESTS} binds `{name}` already, where the part's test adds `mod {name};`: a part that goes with another, such as the feature that drives an enemy, takes a name of its own (`charge` beside `charger`)"
        );
    }
    game.refuse_file(name, &format!("tests/game/{name}.rs"))?;
    game.refuse_file(name, &format!("tests/game/{name}"))?;
    let mut plan = Plan {
        set: Vec::new(),
        notes: Vec::new(),
    };
    match part {
        Part::Feature => feature(&game, name, &mut plan)?,
        Part::Enemy => enemy(&game, name, &mut plan)?,
        Part::Status => status(&game, name, &mut plan)?,
    }
    let test = match part {
        Part::Feature => FEATURE_TEST,
        Part::Enemy => ENEMY_TEST,
        Part::Status => STATUS_TEST,
    };
    plan.make(
        dir.join(format!("tests/game/{name}.rs")),
        render(test, name, &game.crate_name),
    );
    let tests = keep_endings(&game.tests, |text| {
        insert_mod(text, &format!("mod {name};"), name)
    });
    plan.edit(dir.join(TESTS), tests);
    Ok(plan)
}

/// The rule for a part's name: 1 to 32 characters, lowercase letters and
/// digits in words joined by single underscores, starting with a letter;
/// no Rust keyword, none of the template's modules, neither `std` nor
/// `core`; for a feature, not three or more one-letter words, whose type,
/// `ABC`, clippy's `upper_case_acronyms` refuses.
fn check_name(part: Part, name: &str) -> anyhow::Result<()> {
    let refuse = |why: String| Err(anyhow!("`{name}` cannot name a {}: {why}", part.word()));
    if name.is_empty() || name.len() > MAX_NAME {
        return refuse(format!("a name is 1 to {MAX_NAME} characters"));
    }
    let words = name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.split('_').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        });
    if !words {
        return refuse(
            "a name is lowercase letters and digits in words joined by single underscores, starting with a letter, as `fire_trap`"
                .to_owned(),
        );
    }
    let camel = upper_camel(name);
    if part == Part::Feature && camel.len() > 2 && camel.bytes().all(|b| b.is_ascii_uppercase()) {
        return refuse(format!(
            "its component's type would be `{camel}`, all capitals, which clippy's `upper_case_acronyms` refuses: give one of its words a second letter"
        ));
    }
    if new::KEYWORDS.contains(&name) {
        return refuse("it is a Rust keyword".to_owned());
    }
    if MODULES.contains(&name) {
        return refuse(format!(
            "the template's modules take it: {}",
            MODULES.join(", ")
        ));
    }
    if ROOTS.contains(&name) {
        return refuse(format!("a `mod {name}` line would shadow Rust's `{name}`"));
    }
    Ok(())
}

/// The game a part goes in, as the part reads it.
struct Game {
    dir: PathBuf,
    /// The manifest's folder, which its entries' paths are under.
    base: PathBuf,
    manifest_file: PathBuf,
    /// The manifest's text and its JSON.
    manifest: String,
    json: Value,
    /// The game's library as its tests name it.
    crate_name: String,
    /// The crates `Cargo.toml` names, `-` read as `_`: the package, its
    /// library and each dependency.
    cargo: BTreeSet<String>,
    /// `tests/game/main.rs`.
    tests: String,
}

/// The files `part` needs in the game's folder `dir`: `tungsten.json` and
/// `Cargo.toml`, and for a feature `src/game.rs` and `src/lib.rs`.
fn require(dir: &Path, part: Part) -> anyhow::Result<()> {
    let mut needs = vec!["tungsten.json", "Cargo.toml"];
    if part == Part::Feature {
        needs.extend(["src/game.rs", "src/lib.rs"]);
    }
    for rel in needs {
        if !dir.join(rel).is_file() {
            bail!(
                "no {rel} here: run `tungsten new {} <name>` in the game's folder",
                part.word()
            );
        }
    }
    Ok(())
}

impl Game {
    fn open(dir: &Path, part: Part) -> anyhow::Result<Self> {
        require(dir, part)?;
        let manifest_file = level::manifest_file(dir)?;
        let base = manifest_file.parent().unwrap_or(dir).to_path_buf();
        let shown = game_relative(dir, &manifest_file);
        let manifest = std::fs::read_to_string(&manifest_file)
            .with_context(|| format!("cannot read '{shown}'"))?;
        let json: Value =
            serde_json::from_str(&manifest).with_context(|| format!("'{shown}' is not JSON"))?;
        if !json.is_object() {
            bail!("'{shown}' is no JSON object");
        }
        let (crate_name, cargo) =
            cargo_names(&read(dir, "Cargo.toml")?).context("Cargo.toml names no [package] name")?;
        if !dir.join(TESTS).is_file() {
            bail!(
                "no {TESTS} here: a part's test runs the game through its `harness()` and `start()`, as the template's tests do"
            );
        }
        let tests = read(dir, TESTS)?;
        let missing: Vec<&str> = ["harness", "start"]
            .into_iter()
            .filter(|function| !defines(&tests, function))
            .collect();
        if !missing.is_empty() {
            bail!(
                "{TESTS} defines no `{}()`, which a part's test runs the game through, as the template's `harness()` and `start()` do",
                missing.join("()` or `")
            );
        }
        Ok(Self {
            dir: dir.to_path_buf(),
            base,
            manifest_file,
            manifest,
            json,
            crate_name,
            cargo,
            tests,
        })
    }

    /// A path under the game's folder.
    fn path(&self, rel: &str) -> PathBuf {
        self.dir.join(rel)
    }

    /// A path under the manifest's folder, and that path as messages name
    /// it.
    fn asset(&self, rel: &str) -> (PathBuf, String) {
        let path = self.base.join(rel);
        let shown = game_relative(&self.dir, &path);
        (path, shown)
    }

    /// Refuses `name` when `rel`, under the game's folder, exists.
    fn refuse_file(&self, name: &str, rel: &str) -> anyhow::Result<()> {
        if self.path(rel).exists() {
            bail!("`{name}` is taken: '{rel}' exists");
        }
        Ok(())
    }

    /// The manifest as the engine resolves it, past any broken entry.
    fn resolved(&self) -> ResolvedManifest {
        ResolvedManifest::load_for_check(std::slice::from_ref(&self.manifest_file), &self.dir).0
    }
}

/// A `feature`'s files and edits.
fn feature(game: &Game, name: &str, plan: &mut Plan) -> anyhow::Result<()> {
    game.refuse_file(name, &format!("src/features/{name}"))?;
    game.refuse_file(name, &format!("src/features/{name}.rs"))?;
    let camel = upper_camel(name);
    let plugin = format!("crate::features::{name}::{camel}Plugin");
    let game_rs = read(&game.dir, "src/game.rs")?;
    let registered = game_rs.contains(&plugin);
    let game_rs = if registered {
        None
    } else {
        let edited = keep_endings_or(&game_rs, |text| add_plugin(text, &plugin));
        Some(edited.ok_or_else(|| {
            anyhow!(
                "src/game.rs's `fn register` adds no plugin with an `app.add_plugin(` line, after which the feature's goes: add `app.add_plugin({plugin});` to it, then run this again"
            )
        })?)
    };
    // The features' module: `src/features.rs` when the game has one.
    let features = if game.path("src/features.rs").is_file() {
        "src/features.rs"
    } else {
        "src/features/mod.rs"
    };
    let features_text = if game.path(features).is_file() {
        Some(read(&game.dir, features)?)
    } else {
        None
    };
    if features_text
        .as_deref()
        .is_some_and(|text| bound_names(text).contains(name))
    {
        bail!("{features} binds `{name}` already, where the feature adds `pub mod {name};`");
    }
    // The feature's test, outside the crate, reaches it through the library.
    let lib = read(&game.dir, "src/lib.rs")?;
    let public = lib
        .lines()
        .any(|line| line.starts_with("pub mod ") && mod_name(line) == Some("features"));
    if !public && bound_names(&lib).contains("features") {
        bail!(
            "src/lib.rs binds `features` with no `pub mod features;` line, which the feature's test, outside the crate, needs: make it one, then run this again"
        );
    }
    let folder = format!("src/features/{name}");
    for (file, text) in [
        ("mod.rs", FEATURE_MOD),
        ("components.rs", FEATURE_COMPONENTS),
        ("systems.rs", FEATURE_SYSTEMS),
    ] {
        plan.make(
            game.path(&format!("{folder}/{file}")),
            render(text, name, &game.crate_name),
        );
    }
    let line = format!("pub mod {name};");
    match features_text {
        Some(text) => plan.edit(
            game.path(features),
            keep_endings(&text, |text| insert_mod(text, &line, name)),
        ),
        None => plan.make(game.path(features), format!("{FEATURES_MOD}{line}\n")),
    }
    if !public {
        plan.edit(
            game.path("src/lib.rs"),
            keep_endings(&lib, |text| {
                insert_mod(text, "pub mod features;", "features")
            }),
        );
    }
    if let Some(text) = game_rs {
        plan.edit(game.path("src/game.rs"), text);
    }
    let system = format!("{name}_frame");
    let snapshot = if game.path(SNAPSHOT).is_file() {
        Some(read(&game.dir, SNAPSHOT)?)
    } else {
        None
    };
    // The snapshot's edit, which a feature with no plugin takes out again.
    let in_snapshot = if let Some(text) =
        snapshot.and_then(|text| keep_endings_or(&text, |text| snapshot_edit(text, &system)))
    {
        plan.edit(game.path(SNAPSHOT), text);
        format!(", `{system}` in the snapshot")
    } else {
        plan.notes.push(format!(
            "No schedule snapshot in {SNAPSHOT} to edit: one the game keeps gains `, {system}` at the end of its `update:` line."
        ));
        String::new()
    };
    plan.notes.push(format!(
        "`{name}` is the component's name in prefab and scene files too: one the engine or the kit registers already (door, zone) fails the test at startup, naming it."
    ));
    plan.notes.push(format!(
        "A feature with nothing to register has no plugin, so these go: `components.rs`, `systems.rs`, its `src/game.rs` line{in_snapshot}, all of `mod.rs` but the functions a state calls (a room's spawns), and `{name}_counts_the_game_clock` with its `use` line, for a test of the feature's own."
    ));
    Ok(())
}

/// An `enemy`'s files and edits.
fn enemy(game: &Game, name: &str, plan: &mut Plan) -> anyhow::Result<()> {
    let (prefab, prefab_shown) = game.asset(&format!("prefabs/{name}.json"));
    if prefab.exists() {
        bail!("`{name}` is taken: '{prefab_shown}' exists");
    }
    let family_file = format!("{}/{name}.json", family::FOLDER);
    game.refuse_file(name, &family_file)?;
    let (sprite, sprite_shown) = game.asset(&format!("sprites/{name}.png"));
    if sprite.exists() {
        bail!("`{name}` is taken: '{sprite_shown}' exists");
    }
    let resolved = game.resolved();
    if resolved.prefabs.contains_key(name) || game.json["prefabs"].get(name).is_some() {
        bail!("`{name}` is taken: the manifest lists the prefab `{name}`");
    }
    if resolved.sprites.contains_key(name) || game.json["sprites"].get(name).is_some() {
        bail!("`{name}` is taken: the manifest registers the sprite `{name}`");
    }
    let key = format!("sprites.{name}");
    for family in family::load(&game.dir)? {
        if family::declared(&family).contains(&key) {
            bail!(
                "`{name}` is taken: the family `{}` declares the sprite `{name}`",
                family.name
            );
        }
    }
    let tags = Tags::read(game)?;
    let filter = if tags.covers(SPAWNING) {
        format!(r#"{{ "all": ["team.player"], "none": ["{SPAWNING}"] }}"#)
    } else {
        r#"{ "all": ["team.player"] }"#.to_owned()
    };
    let cues = if resolved.sounds.contains_key(HIT_SOUND) {
        format!(
            ",\n    \"cues\": {{ \"damaged\": [{{ \"sound\": {{ \"id\": \"{HIT_SOUND}\" }} }}] }}"
        )
    } else {
        String::new()
    };
    let text = render(ENEMY_PREFAB, name, &game.crate_name)
        .replace("${filter}", &filter)
        .replace("${cues}", &cues);
    plan.make(prefab, text);
    plan.make(
        game.path(&family_file),
        render(ENEMY_FAMILY, name, &game.crate_name),
    );
    let entry = json!({ "path": format!("prefabs/{name}.json") });
    let manifest = keep_endings_or(&game.manifest, |text| {
        level::insert_member(text, &["prefabs"], name, &entry)
    })
    .with_context(|| format!("cannot add `prefabs.{name}` to the manifest"))?;
    let missing: Vec<String> = ENEMY_TAGS
        .into_iter()
        .filter(|tag| !tags.covers(tag))
        .map(str::to_owned)
        .collect();
    let manifest = tags.add(game, &missing, manifest, plan)?;
    plan.edit(game.manifest_file.clone(), manifest);
    plan.notes.push(format!(
        "Place one with `world.prepare_prefab(\"{name}\", position)` and its `.spawn(world)` where the run starts, or as a room's object with the prefab `{name}`."
    ));
    plan.notes.push(format!(
        "Its sprite, a placeholder, builds next from {family_file}: `tungsten asset build {name}`."
    ));
    Ok(())
}

/// A `status`'s files and edits.
fn status(game: &Game, name: &str, plan: &mut Plan) -> anyhow::Result<()> {
    let (effect, effect_shown) = game.asset(&format!("data/effects/{name}.json"));
    if effect.exists() {
        bail!("`{name}` is taken: '{effect_shown}' exists");
    }
    let listed = game
        .resolved()
        .data
        .get("effects")
        .is_some_and(|effects| effects.contains_key(name))
        || game.json["data"]["effects"].get(name).is_some();
    if listed {
        bail!("`{name}` is taken: the manifest lists the effect `{name}`");
    }
    let tag = format!("status.{name}");
    let tags = Tags::read(game)?;
    if let Some(file) = tags.declaring(&tag) {
        bail!("`{name}` is taken: '{file}' declares `{tag}`");
    }
    plan.make(effect, render(STATUS_EFFECT, name, &game.crate_name));
    let entry = json!({ "path": format!("data/effects/{name}.json") });
    let manifest = keep_endings_or(&game.manifest, |text| {
        level::insert_member(text, &["data", "effects"], name, &entry)
    })
    .with_context(|| format!("cannot add `data.effects.{name}` to the manifest"))?;
    let manifest = tags.add(game, &[tag], manifest, plan)?;
    plan.edit(game.manifest_file.clone(), manifest);
    Ok(())
}

/// The game's declared tags: each `data.tags` file of the manifest, in the
/// order it lists them, with its names.
struct Tags {
    files: Vec<TagsFile>,
}

struct TagsFile {
    path: PathBuf,
    shown: String,
    text: String,
    names: Vec<String>,
}

impl Tags {
    fn read(game: &Game) -> anyhow::Result<Self> {
        let ids = level::member_names(&game.manifest, &["data", "tags"]).unwrap_or_default();
        let mut files = Vec::new();
        for id in ids {
            let Some(rel) = game.json["data"]["tags"][&id]["path"].as_str() else {
                bail!("the manifest's `data.tags.{id}` names no path");
            };
            let (path, shown) = game.asset(rel);
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("cannot read '{shown}', `data.tags.{id}`"))?;
            let names: Vec<String> = serde_json::from_str(&text)
                .with_context(|| format!("'{shown}' is no JSON array of tag names"))?;
            files.push(TagsFile {
                path,
                shown,
                text,
                names,
            });
        }
        Ok(Self { files })
    }

    /// The file that declares `tag`, itself or a tag under it, which
    /// declares its dotted ancestors.
    fn declaring(&self, tag: &str) -> Option<&str> {
        let under = format!("{tag}.");
        self.files
            .iter()
            .find(|file| (file.names.iter()).any(|name| name == tag || name.starts_with(&under)))
            .map(|file| file.shown.as_str())
    }

    /// Whether the game declares `tag`.
    fn covers(&self, tag: &str) -> bool {
        self.declaring(tag).is_some()
    }

    /// Plans `tags` into the game: appended to its first tags file, or in a
    /// new `data/tags.json` listed as `data.tags.game` in `manifest`, the
    /// manifest's text, which it returns.
    fn add(
        &self,
        game: &Game,
        tags: &[String],
        manifest: String,
        plan: &mut Plan,
    ) -> anyhow::Result<String> {
        if tags.is_empty() {
            return Ok(manifest);
        }
        if let Some(file) = self.files.first() {
            let text = keep_endings_or(&file.text, |text| append_tags(text, tags))
                .with_context(|| format!("cannot add {} to '{}'", tags.join(", "), file.shown))?;
            plan.edit(file.path.clone(), text);
            return Ok(manifest);
        }
        let (path, shown) = game.asset(TAGS_FILE);
        if path.exists() {
            bail!(
                "'{shown}' exists, but the manifest lists no `data.tags` file: list it as `data.tags.{TAGS_ID}` first"
            );
        }
        let names: Vec<String> = tags
            .iter()
            .map(|tag| Value::from(tag.as_str()).to_string())
            .collect();
        plan.make(path, format!("[{}]\n", names.join(", ")));
        let entry = json!({ "path": TAGS_FILE });
        keep_endings_or(&manifest, |text| {
            level::insert_member(text, &["data", "tags"], TAGS_ID, &entry)
        })
        .with_context(|| format!("cannot add `data.tags.{TAGS_ID}` to the manifest"))
    }
}

/// `text` with `${name}`, `${Name}` and `${crate}` replaced.
fn render(text: &str, name: &str, crate_name: &str) -> String {
    text.replace("${name}", name)
        .replace("${Name}", &upper_camel(name))
        .replace("${crate}", crate_name)
}

/// `name` in UpperCamelCase: `fire_trap` is `FireTrap`.
fn upper_camel(name: &str) -> String {
    name.split('_')
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_ascii_uppercase().to_string() + chars.as_str()
            })
        })
        .collect()
}

/// The file `rel` under the game's folder `dir`.
fn read(dir: &Path, rel: &str) -> anyhow::Result<String> {
    std::fs::read_to_string(dir.join(rel)).with_context(|| format!("cannot read '{rel}'"))
}

/// `text` edited by `edit` in its line endings: a file whose every line
/// ends in CRLF is edited with LF ones and its CRLF put back; any other is
/// edited as it is, so one with both kinds keeps each line's and the
/// edit's own lines end in LF.
fn keep_endings(text: &str, edit: impl FnOnce(&str) -> String) -> String {
    keep_endings_or(text, |text| Some(edit(text))).unwrap_or_default()
}

/// [`keep_endings`] for an edit that may not apply.
fn keep_endings_or(text: &str, edit: impl FnOnce(&str) -> Option<String>) -> Option<String> {
    let crlf = text.matches("\r\n").count();
    if crlf == 0 || crlf < text.matches('\n').count() {
        return edit(text);
    }
    edit(&text.replace("\r\n", "\n")).map(|edited| edited.replace('\n', "\r\n"))
}

/// The game's library and the crates `Cargo.toml`'s `text` names, `-` read
/// as `_`: the package's, its library's and each dependency's, in any
/// dependencies table; `None` with no `[package]` name.
fn cargo_names(text: &str) -> Option<(String, BTreeSet<String>)> {
    let mut section = String::new();
    let mut package = None;
    let mut lib = None;
    let mut names = BTreeSet::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if let Some(header) = line.strip_prefix('[') {
            header
                .trim_matches(['[', ']', ' '])
                .clone_into(&mut section);
            if let Some(Table::Dependency(dependency)) = table(&section) {
                names.insert(dependency.trim_matches('"').replace('-', "_"));
            }
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim().trim_matches('"');
        let value = value.trim().trim_matches('"').replace('-', "_");
        match section.as_str() {
            "package" if key == "name" => package = Some(value),
            "lib" if key == "name" => lib = Some(value),
            section if table(section) == Some(Table::Dependencies) => {
                let dependency = key.split('.').next().unwrap_or(key);
                names.insert(dependency.trim_matches('"').replace('-', "_"));
            }
            _ => {}
        }
    }
    let package = package?;
    names.insert(package.clone());
    names.extend(lib.clone());
    Some((lib.unwrap_or(package), names))
}

/// A `Cargo.toml` table that names dependencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Table<'a> {
    /// A table of them: `dependencies`,
    /// `target.'cfg(unix)'.dev-dependencies`.
    Dependencies,
    /// One dependency's, by its name: `dependencies.serde`.
    Dependency(&'a str),
}

/// The dependencies table `section` is, when it is one.
fn table(section: &str) -> Option<Table<'_>> {
    for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
        if section == kind || section.ends_with(&format!(".{kind}")) {
            return Some(Table::Dependencies);
        }
        let prefix = format!("{kind}.");
        if let Some(dependency) = section.strip_prefix(&prefix) {
            return Some(Table::Dependency(dependency));
        }
        if let Some(at) = section.find(&format!(".{prefix}")) {
            return Some(Table::Dependency(&section[at + 1 + prefix.len()..]));
        }
    }
    None
}

/// Whether a Rust file's `text` defines the function `name`.
fn defines(text: &str, name: &str) -> bool {
    let start = format!("fn {name}(");
    text.lines().any(|line| {
        let item = line.trim_start();
        let item = ["pub(crate) ", "pub(super) ", "pub "]
            .iter()
            .find_map(|vis| item.strip_prefix(vis))
            .unwrap_or(item);
        item.starts_with(&start)
    })
}

/// The name a top-level `mod <name>;` line declares, with any visibility
/// and any comment after it.
fn mod_name(line: &str) -> Option<&str> {
    let line = line.split("//").next().unwrap_or_default().trim_end();
    let item = ["pub(crate) ", "pub(super) ", "pub "]
        .iter()
        .find_map(|vis| line.strip_prefix(vis))
        .unwrap_or(line);
    item.strip_prefix("mod ")?.strip_suffix(';')
}

/// The names a Rust file's top-level `mod` and `use` items bind: each
/// `mod`'s name, and each `use` leaf's alias or last name, `self` standing
/// for the path before its braces.
fn bound_names(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut open: Option<String> = None;
    for line in text.lines() {
        let line = line.split("//").next().unwrap_or_default();
        let item = ["pub(crate) ", "pub(super) ", "pub "]
            .iter()
            .find_map(|vis| line.strip_prefix(vis))
            .unwrap_or(line);
        let tree = if let Some(tree) = open.take() {
            tree + " " + line
        } else if let Some(rest) = item.strip_prefix("mod ") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            names.insert(name);
            continue;
        } else if let Some(rest) = item.strip_prefix("use ") {
            rest.to_owned()
        } else {
            continue;
        };
        match tree.split_once(';') {
            Some((tree, _)) => use_leaves(tree, &mut names),
            None => open = Some(tree),
        }
    }
    names
}

/// Adds the names the `use` tree `tree` binds to `names`.
fn use_leaves(tree: &str, names: &mut BTreeSet<String>) {
    // The last name before each brace that is open.
    let mut parents: Vec<String> = Vec::new();
    let mut piece = String::new();
    for c in tree.chars().chain([',']) {
        match c {
            '{' => {
                let path = piece.trim().trim_end_matches("::");
                parents.push(last_segment(path).to_owned());
                piece.clear();
            }
            '}' | ',' => {
                let item = piece.trim();
                if !item.is_empty() && !item.ends_with('*') {
                    let name = match item.split_once(" as ") {
                        Some((_, alias)) => Some(alias.trim()),
                        None => match last_segment(item) {
                            "self" => parents.last().map(String::as_str),
                            last => Some(last),
                        },
                    };
                    if let Some(name) = name.filter(|name| *name != "_") {
                        names.insert(name.to_owned());
                    }
                }
                piece.clear();
                if c == '}' {
                    parents.pop();
                }
            }
            c => piece.push(c),
        }
    }
}

/// The last name of a path.
fn last_segment(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path).trim()
}

/// Whether `line` is an outer attribute or doc comment on a line of its
/// own, which rustfmt moves with the item under it.
fn is_attribute(line: &str) -> bool {
    let line = line.trim_end();
    line.starts_with("///") || (line.starts_with("#[") && line.ends_with(']'))
}

/// The top-level `mod` items that run on from line `from` with no other
/// line between them, which rustfmt sorts as one group: each one's first
/// line, its attributes' when it has any, with its name; and the line after
/// the last.
fn mod_items<'a>(lines: &[&'a str], from: usize) -> (Vec<(usize, &'a str)>, usize) {
    let mut items = Vec::new();
    let mut at = from;
    let mut end = from;
    loop {
        let start = at;
        while lines.get(at).is_some_and(|line| is_attribute(line)) {
            at += 1;
        }
        let Some(name) = lines.get(at).copied().and_then(mod_name) else {
            return (items, end);
        };
        items.push((start, name));
        at += 1;
        end = at;
    }
}

/// `text`, a Rust file, with `line`, the `mod` line of `name`, among its
/// top-level `mod` items where rustfmt sorts it, by the names' bytes: in
/// their first run, before the attributes of the item it goes ahead of; or
/// a blank line after the file's inner doc and attributes when it has none.
fn insert_mod(text: &str, line: &str, name: &str) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let run = (0..lines.len())
        .map(|from| mod_items(&lines, from))
        .find(|(items, _)| !items.is_empty());
    if let Some((items, end)) = run {
        let at = items
            .iter()
            .find(|(_, other)| *other > name)
            .map_or(end, |(start, _)| *start);
        let mut out = lines[..at].concat();
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(line);
        out.push('\n');
        out.push_str(&lines[at..].concat());
        return out;
    }
    let header = lines
        .iter()
        .take_while(|line| line.starts_with("//!") || line.starts_with("#!["))
        .count();
    let mut out = lines[..header].concat();
    if !out.is_empty() {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
    }
    out.push_str(line);
    out.push('\n');
    let rest = lines[header..].concat();
    let rest = rest.trim_start_matches(['\r', '\n']);
    if !rest.is_empty() {
        out.push('\n');
        out.push_str(rest);
    }
    out
}

/// `app.add_plugin(<path>);` at `indent` as rustfmt writes it: on one line
/// when it fits, else the path on a line of its own when that fits.
fn plugin_call(indent: &str, path: &str) -> String {
    let line = format!("{indent}app.add_plugin({path});");
    let inner = format!("{indent}    {path},");
    if line.len() <= WIDTH || inner.len() > WIDTH {
        line
    } else {
        format!("{indent}app.add_plugin(\n{inner}\n{indent});")
    }
}

/// `text`, `src/game.rs`, with the plugin at `path` added after the last
/// `app.add_plugin(` statement of the top-level `fn register`'s own body,
/// at its indent, one in a block within it passed over; `None` when there
/// is none.
fn add_plugin(text: &str, path: &str) -> Option<String> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let start = lines.iter().position(|line| {
        ["pub(crate) ", "pub "]
            .iter()
            .find_map(|vis| line.strip_prefix(vis))
            .unwrap_or(line)
            .starts_with("fn register(")
    })?;
    // The braces open before each line: the body's own statements are one
    // deep.
    let mut depth = 0_usize;
    let mut opened = false;
    let mut last = None;
    let mut end = None;
    for (at, line) in lines.iter().enumerate().skip(start) {
        if depth == 1 && line.trim_start().starts_with("app.add_plugin(") {
            last = Some(at);
        }
        for c in line.split("//").next().unwrap_or_default().chars() {
            match c {
                '{' => {
                    depth += 1;
                    opened = true;
                }
                '}' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        if opened && depth == 0 {
            end = Some(at);
            break;
        }
    }
    let (last, end) = (last?, end?);
    let close = (last..end).find(|&at| lines[at].trim_end().ends_with(';'))?;
    let indent: String = lines[last]
        .chars()
        .take_while(|c| c.is_whitespace())
        .collect();
    let mut out = lines[..=close].concat();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&plugin_call(&indent, path));
    out.push('\n');
    out.push_str(&lines[close + 1..].concat());
    Some(out)
}

/// `text`, a test file, with `, <system>` at the end of the `update:` line
/// of its schedule snapshot: `const SCHEDULE`'s string, with one line that
/// starts `update: `; `None` otherwise.
fn snapshot_edit(text: &str, system: &str) -> Option<String> {
    let start = text.find("const SCHEDULE")?;
    let open = start + text[start..].find('"')? + 1;
    let close = open + text[open..].find('"')?;
    let mut found = None;
    let mut at = open;
    for line in text[open..close].split_inclusive('\n') {
        if line.starts_with("update:") {
            if found.is_some() {
                return None;
            }
            let own = line.trim_end();
            found = Some((at + own.len(), own == "update:"));
        }
        at += line.len();
    }
    let (end, empty) = found?;
    let joined = if empty {
        format!(" {system}")
    } else {
        format!(", {system}")
    };
    Some(format!("{}{joined}{}", &text[..end], &text[end..]))
}

/// `text`, a tags file, a JSON array of names, with `tags` appended in its
/// layout: after its last name on that name's line, or each on a line of
/// its own when the names are a line each; `None` when it is no such array.
fn append_tags(text: &str, tags: &[String]) -> Option<String> {
    serde_json::from_str::<Vec<String>>(text).ok()?;
    let close = text.rfind(']')?;
    let before = text[..close].trim_end();
    let quoted = tags.iter().map(|tag| Value::from(tag.as_str()).to_string());
    if before.ends_with('[') {
        let joined: Vec<String> = quoted.collect();
        return Some(format!("{before}{}{}", joined.join(", "), &text[close..]));
    }
    let separator = if text[before.len()..close].contains('\n') {
        let line = before.rfind('\n').map_or(0, |at| at + 1);
        let indent: String = before[line..]
            .chars()
            .take_while(|c| c.is_whitespace())
            .collect();
        format!(",\n{indent}")
    } else {
        ", ".to_owned()
    };
    let mut added = String::new();
    for tag in quoted {
        added.push_str(&separator);
        added.push_str(&tag);
    }
    Some(format!("{before}{added}{}", &text[before.len()..]))
}

#[cfg(test)]
#[path = "tests/scaffold.rs"]
mod tests;
