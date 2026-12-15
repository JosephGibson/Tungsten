use std::sync::atomic::{AtomicU32, Ordering};

use super::*;
use crate::cargo::VERSION;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A game made from the embedded template in a folder of its own, removed
/// when dropped.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "tungsten_scaffold_{}_{n}/scaffold-game",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
        for (rel, data) in new::render("scaffold-game", VERSION).unwrap() {
            let file = dir.join(rel);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, data).unwrap();
        }
        Self(dir)
    }

    fn text(&self, rel: &str) -> String {
        std::fs::read_to_string(self.0.join(rel)).unwrap()
    }

    fn write(&self, rel: &str, text: &str) {
        std::fs::write(self.0.join(rel), text).unwrap();
    }

    fn make(&self, part: Part, name: &str) -> anyhow::Result<Made> {
        make(&self.0, part, name, &mut write_file)
    }

    /// The refusal of `part` named `name`, with nothing written: the writer
    /// fails the test if called.
    fn refused(&self, part: Part, name: &str) -> String {
        let mut never = |path: &Path, _: Option<&[u8]>| -> anyhow::Result<()> {
            panic!("{} `{name}` wrote {}", part.word(), path.display())
        };
        let error = make(&self.0, part, name, &mut never)
            .err()
            .unwrap_or_else(|| panic!("{} `{name}` was not refused", part.word()));
        let message = format!("{error:#}");
        assert!(message.ends_with("; nothing written"), "{message}");
        message
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.0.parent().unwrap());
    }
}

/// The JSON of `text`.
fn json(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

/// The names of a Rust file's top-level `mod` lines, in order.
fn mods(text: &str) -> Vec<&str> {
    text.lines().filter_map(mod_name).collect()
}

#[test]
fn a_feature_writes_its_module_and_wires_it_in() {
    let game = Folder::new();
    let before = game.text("src/game.rs");
    let made = game.make(Part::Feature, "beacon").unwrap();
    assert_eq!(made.report[0], "tungsten new feature beacon:");
    let listed: Vec<&str> = made.report[1..10].iter().map(String::as_str).collect();
    assert_eq!(
        listed,
        [
            "  made   src/features/beacon/mod.rs",
            "  made   src/features/beacon/components.rs",
            "  made   src/features/beacon/systems.rs",
            "  made   src/features/mod.rs",
            "  edited src/lib.rs",
            "  edited src/game.rs",
            "  edited tests/game/sample.rs",
            "  made   tests/game/beacon.rs",
            "  edited tests/game/main.rs",
        ]
    );
    assert!(made.report[10].contains("(door, zone) fails the test"));
    assert!(made.report[11].starts_with("A feature with nothing to register has no plugin"));
    assert!(made.report[11].contains(
        "`beacon_frame` in the snapshot, all of `mod.rs` but the functions a state calls"
    ));
    assert!(made.report[11].contains("`beacon_counts_the_game_clock` with its `use` line"));
    assert_eq!(made.report[12], "Next: cargo test --test game beacon");
    assert_eq!(made.written.len(), 9);

    let module = game.text("src/features/beacon/mod.rs");
    assert!(module.contains("pub const COMPONENT: &str = \"beacon\";"));
    assert!(module.contains("pub const SYSTEM: &str = \"beacon_frame\";"));
    assert!(module.contains("impl Plugin for BeaconPlugin {"));
    assert!(module.contains("world.register_component::<components::Beacon>(COMPONENT);"));
    assert!(
        game.text("src/features/beacon/components.rs")
            .contains("pub struct Beacon {")
    );
    assert!(
        game.text("src/features/beacon/systems.rs")
            .contains("query_mut::<&mut Beacon>()")
    );
    assert_eq!(
        game.text("src/features/mod.rs"),
        format!("{FEATURES_MOD}pub mod beacon;\n")
    );
    assert_eq!(
        mods(&game.text("src/lib.rs")),
        ["features", "game", "sample", "save", "shell"]
    );
    // After the sample's plugin, at its indent; every other byte kept.
    let plugin = "    app.add_plugin(crate::features::beacon::BeaconPlugin);\n";
    assert_eq!(
        game.text("src/game.rs"),
        before.replace(
            "    app.add_plugin(SamplePlugin);\n",
            &format!("    app.add_plugin(SamplePlugin);\n{plugin}")
        )
    );
    assert!(
        game.text("tests/game/sample.rs")
            .contains("\nupdate: shell_frame, sample_frame, beacon_frame\n")
    );
    let test = game.text("tests/game/beacon.rs");
    assert!(test.contains("use scaffold_game::features::beacon::components::Beacon;"));
    assert!(test.contains("fn beacon_counts_the_game_clock() {"));
    assert!(mods(&game.text("tests/game/main.rs")).contains(&"beacon"));

    // A second feature: listed beside the first, its plugin and system
    // after the first's.
    let made = game.make(Part::Feature, "fire_trap").unwrap();
    assert!(!made.written.contains(&"src/lib.rs".to_owned()));
    assert!(made.written.contains(&"src/features/mod.rs".to_owned()));
    assert_eq!(
        mods(&game.text("src/features/mod.rs")),
        ["beacon", "fire_trap"]
    );
    assert!(game.text("src/game.rs").contains(&format!(
        "{plugin}    app.add_plugin(crate::features::fire_trap::FireTrapPlugin);\n"
    )));
    assert!(
        game.text("tests/game/sample.rs")
            .contains("\nupdate: shell_frame, sample_frame, beacon_frame, fire_trap_frame\n")
    );
    assert!(
        game.text("src/features/fire_trap/mod.rs")
            .contains("pub struct FireTrapPlugin;")
    );
}

#[test]
fn an_enemy_writes_its_prefab_its_brief_and_its_test() {
    let game = Folder::new();
    let manifest = game.text("assets/manifest.json");
    let tags = game.text("assets/data/tags.json");
    let made = game.make(Part::Enemy, "grunt").unwrap();
    assert_eq!(
        made.written,
        [
            "assets/prefabs/grunt.json",
            "tools/families/grunt.json",
            "assets/manifest.json",
            "tests/game/grunt.rs",
            "tests/game/main.rs",
        ]
    );
    assert!(
        (made.report.iter()).any(|line| line.contains("world.prepare_prefab(\"grunt\", position)"))
    );
    // The patrolling enemy less its motion and its spin, on its own sprite.
    let mut shape = json(&game.text("assets/prefabs/enemy_patrol.json"));
    let components = shape["components"].as_object_mut().unwrap();
    components.remove("oscillator");
    components.remove("animation");
    shape["sprite"]["asset_id"] = json!("grunt");
    assert_eq!(json(&game.text("assets/prefabs/grunt.json")), shape);
    // The entry alone is new; the tags were declared.
    let entry = ",\n    \"grunt\": {\n      \"path\": \"prefabs/grunt.json\"\n    }";
    let after = game.text("assets/manifest.json");
    assert!(after.contains(entry), "{after}");
    assert_eq!(after.replacen(entry, "", 1), manifest);
    assert_eq!(game.text("assets/data/tags.json"), tags);
    let brief = family::parse("grunt", &game.text("tools/families/grunt.json")).unwrap();
    assert!(brief.builder.is_none());
    assert_eq!(
        brief.assets["sprites"]["grunt"],
        json!({ "path": "sprites/grunt.png", "filter": "nearest", "expect": { "size": [32, 32] } })
    );
    let test = game.text("tests/game/grunt.rs");
    assert!(test.contains("const PREFAB: &str = \"grunt\";"));
    assert!(test.contains("fn grunt_takes_three_hits() {"));
}

#[test]
fn an_enemy_in_a_game_without_the_samples_tags_or_sound_names_neither() {
    let game = Folder::new();
    game.write("assets/data/tags.json", "[\n  \"team.dummy\"\n]\n");
    let manifest = game.text("assets/manifest.json");
    let hit = "    \"hit\": {";
    assert!(manifest.contains(hit));
    game.write(
        "assets/manifest.json",
        &manifest.replace(hit, "    \"thud\": {"),
    );
    game.make(Part::Enemy, "grunt").unwrap();
    let prefab = json(&game.text("assets/prefabs/grunt.json"));
    assert_eq!(
        prefab["components"]["contact_damage"]["filter"],
        json!({ "all": ["team.player"] })
    );
    assert!(prefab["components"].get("cues").is_none());
    // Each tag on a line of its own, as the file has them.
    assert_eq!(
        game.text("assets/data/tags.json"),
        "[\n  \"team.dummy\",\n  \"team.enemy\",\n  \"team.player\"\n]\n"
    );
}

#[test]
fn a_status_writes_its_effect_its_entry_and_its_tag() {
    let game = Folder::new();
    let made = game.make(Part::Status, "burning").unwrap();
    assert_eq!(
        made.written,
        [
            "assets/data/effects/burning.json",
            "assets/data/tags.json",
            "assets/manifest.json",
            "tests/game/burning.rs",
            "tests/game/main.rs",
        ]
    );
    assert_eq!(
        game.text("assets/data/effects/burning.json"),
        "{ \"duration\": 3.0, \"grant\": [\"status.burning\"] }\n"
    );
    assert_eq!(
        game.text("assets/data/tags.json"),
        "[\"team.player\", \"team.enemy\", \"team.dummy\", \"status.spawning\", \"status.burning\"]\n"
    );
    assert_eq!(
        json(&game.text("assets/manifest.json"))["data"]["effects"]["burning"],
        json!({ "path": "data/effects/burning.json" })
    );
    let test = game.text("tests/game/burning.rs");
    assert!(test.contains("const TAG: &str = \"status.burning\";"));
    assert!(test.contains("fn burning_grants_its_tag_for_three_seconds() {"));
}

#[test]
fn a_tag_goes_in_the_first_tags_file_the_manifest_writes() {
    let game = Folder::new();
    // `aa` sorts first but is written last.
    let manifest = game.text("assets/manifest.json");
    let entry = json!({ "path": "data/more_tags.json" });
    let manifest = level::insert_member(&manifest, &["data", "tags"], "aa", &entry).unwrap();
    game.write("assets/manifest.json", &manifest);
    game.write("assets/data/more_tags.json", "[\"team.boss\"]\n");
    game.make(Part::Status, "burning").unwrap();
    assert!(
        game.text("assets/data/tags.json")
            .contains("\"status.burning\"")
    );
    assert_eq!(game.text("assets/data/more_tags.json"), "[\"team.boss\"]\n");
}

#[test]
fn a_game_with_no_tags_gets_a_tags_file() {
    let game = Folder::new();
    let manifest = game.text("assets/manifest.json");
    let listed = "    \"tags\": {\n      \"game\": {\n        \"path\": \"data/tags.json\"\n      }\n    },\n";
    assert!(manifest.contains(listed));
    game.write("assets/manifest.json", &manifest.replace(listed, ""));
    std::fs::remove_file(game.0.join("assets/data/tags.json")).unwrap();
    let made = game.make(Part::Status, "burning").unwrap();
    assert!(made.written.contains(&"assets/data/tags.json".to_owned()));
    assert_eq!(game.text("assets/data/tags.json"), "[\"status.burning\"]\n");
    assert_eq!(
        json(&game.text("assets/manifest.json"))["data"]["tags"],
        json!({ "game": { "path": "data/tags.json" } })
    );
}

#[test]
fn a_refusal_writes_nothing() {
    let game = Folder::new();
    let long = "a".repeat(33);
    for (part, name, why) in [
        (
            Part::Feature,
            "game_shell",
            "tests/game/main.rs binds `game_shell` already",
        ),
        (Part::Enemy, "tungsten", "a crate Cargo.toml names"),
        (Part::Feature, "scaffold_game", "a crate Cargo.toml names"),
        (Part::Status, "serde", "a crate Cargo.toml names"),
        (Part::Status, "std", "would shadow Rust's `std`"),
        (Part::Feature, "core", "would shadow Rust's `core`"),
        (Part::Feature, "Beacon", "lowercase letters and digits"),
        (Part::Feature, "fire__trap", "single underscores"),
        (Part::Feature, "trap_", "single underscores"),
        (Part::Feature, "1trap", "starting with a letter"),
        (Part::Feature, "a_b_c", "would be `ABC`, all capitals"),
        (Part::Feature, "", "1 to 32 characters"),
        (Part::Enemy, long.as_str(), "1 to 32 characters"),
        (Part::Enemy, "match", "a Rust keyword"),
        (Part::Status, "shell", "the template's modules take it"),
        (Part::Feature, "boot", "binds `boot` already"),
        (Part::Enemy, "enemy", "'assets/sprites/enemy.png' exists"),
        (Part::Enemy, "gem", "'assets/prefabs/gem.json' exists"),
        (
            Part::Status,
            "slowed",
            "'assets/data/effects/slowed.json' exists",
        ),
        (
            Part::Status,
            "spawning",
            "'assets/data/tags.json' declares `status.spawning`",
        ),
    ] {
        let message = game.refused(part, name);
        assert!(message.contains(why), "{name}: {message}");
    }
    // An entry with no file is taken all the same.
    std::fs::remove_file(game.0.join("assets/data/effects/mend.json")).unwrap();
    assert!(
        game.refused(Part::Status, "mend")
            .contains("the manifest lists the effect `mend`")
    );
    std::fs::remove_file(game.0.join("assets/prefabs/hazard.json")).unwrap();
    assert!(
        game.refused(Part::Enemy, "hazard")
            .contains("the manifest lists the prefab `hazard`")
    );
    std::fs::remove_file(game.0.join("assets/sprites/boot_dot.png")).unwrap();
    assert!(
        game.refused(Part::Enemy, "boot_dot")
            .contains("the manifest registers the sprite `boot_dot`")
    );
    // A sprite a family declares and no build has written yet.
    let family = "{ \"assets\": { \"sprites\": { \"ghost\": { \"path\": \"sprites/ghost.png\", \"expect\": { \"size\": [32, 32] } } } } }";
    game.write("tools/families/spooks.json", family);
    assert!(
        game.refused(Part::Enemy, "ghost")
            .contains("the family `spooks` declares the sprite `ghost`")
    );
    // The feature's test reaches the features from outside the crate.
    let lib = game.text("src/lib.rs");
    for line in ["mod features;", "pub(crate) mod features;"] {
        game.write("src/lib.rs", &format!("{lib}{line}\n"));
        assert!(
            game.refused(Part::Feature, "beacon")
                .contains("src/lib.rs binds `features` with no `pub mod features;` line")
        );
    }
    // Two one-letter words make a type clippy takes.
    game.write("src/lib.rs", &lib);
    game.make(Part::Feature, "x_y").unwrap();
    assert!(
        game.text("src/features/x_y/components.rs")
            .contains("pub struct XY {")
    );
}

#[test]
fn a_folder_without_what_the_part_needs_is_refused() {
    let game = Folder::new();
    std::fs::remove_file(game.0.join("src/lib.rs")).unwrap();
    assert!(
        game.refused(Part::Feature, "beacon").starts_with(
            "no src/lib.rs here: run `tungsten new feature <name>` in the game's folder"
        )
    );
    // An enemy needs no library.
    let main = game.text("tests/game/main.rs");
    game.write(
        "tests/game/main.rs",
        &main.replace("pub fn start(", "pub fn begin("),
    );
    assert!(
        game.refused(Part::Enemy, "grunt")
            .starts_with("tests/game/main.rs defines no `start()`")
    );
    game.write(
        "tests/game/main.rs",
        &main
            .replace("pub fn start(", "pub fn begin(")
            .replace("pub fn harness(", "pub fn rig("),
    );
    assert!(
        game.refused(Part::Status, "burning")
            .starts_with("tests/game/main.rs defines no `harness()` or `start()`")
    );
    std::fs::remove_file(game.0.join("tungsten.json")).unwrap();
    assert!(
        game.refused(Part::Status, "burning")
            .starts_with("no tungsten.json here")
    );
}

#[test]
fn a_register_with_no_plugin_line_is_refused_naming_the_line() {
    let game = Folder::new();
    let register = game.text("src/game.rs");
    let edited = register
        .replace("    app.add_plugin(ShellPlugin::new(info));\n", "")
        .replace("    app.add_plugin(SamplePlugin);\n", "");
    game.write("src/game.rs", &edited);
    let message = game.refused(Part::Feature, "beacon");
    assert!(
        message.contains("add `app.add_plugin(crate::features::beacon::BeaconPlugin);` to it"),
        "{message}"
    );
    // Added by hand, the line is kept and the feature written.
    game.write(
        "src/game.rs",
        &register.replace(
            "    app.add_plugin(SamplePlugin);\n",
            "    app.add_plugin(crate::features::beacon::BeaconPlugin);\n",
        ),
    );
    let made = game.make(Part::Feature, "beacon").unwrap();
    assert!(!made.written.contains(&"src/game.rs".to_owned()));
}

#[test]
fn a_second_run_is_refused() {
    let game = Folder::new();
    for (part, name) in [
        (Part::Feature, "beacon"),
        (Part::Enemy, "grunt"),
        (Part::Status, "burning"),
    ] {
        game.make(part, name).unwrap();
        let message = game.refused(part, name);
        assert!(
            message.contains(&format!("binds `{name}` already")),
            "{message}"
        );
    }
    // Its test file alone takes the name too.
    let main = game.text("tests/game/main.rs");
    game.write("tests/game/main.rs", &main.replace("mod grunt;\n", ""));
    assert!(
        game.refused(Part::Enemy, "grunt")
            .contains("'tests/game/grunt.rs' exists")
    );
}

#[test]
fn the_feature_beside_an_enemy_takes_a_name_of_its_own() {
    let game = Folder::new();
    game.make(Part::Enemy, "charger").unwrap();
    let message = game.refused(Part::Feature, "charger");
    assert!(
        message.contains("binds `charger` already")
            && message.contains("takes a name of its own (`charge` beside `charger`)"),
        "{message}"
    );
    game.make(Part::Feature, "charge").unwrap();
}

#[test]
fn crlf_line_endings_are_kept() {
    let game = Folder::new();
    let edited = [
        "src/lib.rs",
        "src/game.rs",
        "tests/game/main.rs",
        "tests/game/sample.rs",
        "assets/manifest.json",
        "assets/data/tags.json",
    ];
    for rel in edited {
        game.write(rel, &game.text(rel).replace('\n', "\r\n"));
    }
    game.make(Part::Feature, "beacon").unwrap();
    game.make(Part::Status, "burning").unwrap();
    for rel in edited {
        let text = game.text(rel);
        assert!(!text.replace("\r\n", "").contains('\n'), "{rel}");
    }
    assert!(game.text("src/game.rs").contains(
        "    app.add_plugin(SamplePlugin);\r\n    app.add_plugin(crate::features::beacon::BeaconPlugin);\r\n"
    ));
    assert!(
        game.text("tests/game/main.rs")
            .contains("mod beacon;\r\nmod boot;\r\n")
    );
    assert!(
        game.text("tests/game/sample.rs")
            .contains("\r\nupdate: shell_frame, sample_frame, beacon_frame\r\n")
    );
    assert!(game.text("assets/manifest.json").contains(
        "\r\n      \"burning\": {\r\n        \"path\": \"data/effects/burning.json\"\r\n      }"
    ));
    // A file with both kinds keeps each line's; the edit's own end in LF.
    let mixed = "mod boot;\r\nmod keys;\n\nfn main() {}\r\n";
    assert_eq!(
        keep_endings(mixed, |text| insert_mod(text, "mod fit;", "fit")),
        "mod boot;\r\nmod fit;\nmod keys;\n\nfn main() {}\r\n"
    );
}

#[test]
fn mod_lines_go_where_rustfmt_sorts_them() {
    let game = Folder::new();
    for name in ["zeta", "fire_trap", "a1", "fit_2", "beacon"] {
        game.make(Part::Feature, name).unwrap();
    }
    for rel in ["tests/game/main.rs", "src/features/mod.rs"] {
        let names = mods(&game.text(rel))
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(names, sorted, "{rel}");
    }
    assert_eq!(
        mods(&game.text("src/features/mod.rs")),
        ["a1", "beacon", "fire_trap", "fit_2", "zeta"]
    );
    // rustfmt's order is the names' bytes: digits, then `_`, then letters.
    let text = "//! A file.\n\nmod a_b;\nmod ab;\nmod x16;\n\nfn main() {}\n";
    assert_eq!(
        insert_mod(&insert_mod(text, "mod a1;", "a1"), "mod x8;", "x8"),
        "//! A file.\n\nmod a1;\nmod a_b;\nmod ab;\nmod x16;\nmod x8;\n\nfn main() {}\n"
    );
    let text = "mod boss2;\nmod wave9;\n";
    assert_eq!(
        insert_mod(
            &insert_mod(text, "mod boss_rush;", "boss_rush"),
            "mod wave10;",
            "wave10"
        ),
        "mod boss2;\nmod boss_rush;\nmod wave10;\nmod wave9;\n"
    );
    // An item's docs and attributes go with it, and a comment after a line
    // keeps it in the run: rustfmt sorts them as one group.
    let text = "mod boot;\nmod keys; // A comment.\n/// The pixels.\n#[cfg(test)]\nmod visual;\n\nfn main() {}\n";
    assert_eq!(
        insert_mod(text, "mod zeta;", "zeta"),
        "mod boot;\nmod keys; // A comment.\n/// The pixels.\n#[cfg(test)]\nmod visual;\nmod zeta;\n\nfn main() {}\n"
    );
    assert_eq!(
        insert_mod(text, "mod pixel;", "pixel"),
        "mod boot;\nmod keys; // A comment.\nmod pixel;\n/// The pixels.\n#[cfg(test)]\nmod visual;\n\nfn main() {}\n"
    );
    // A file with none takes it a blank line after its inner doc.
    assert_eq!(
        insert_mod("//! A file.\n\nuse std::fs;\n", "pub mod beacon;", "beacon"),
        "//! A file.\n\npub mod beacon;\n\nuse std::fs;\n"
    );
}

#[test]
fn the_snapshot_is_left_alone_when_the_game_has_none() {
    let game = Folder::new();
    std::fs::remove_file(game.0.join(SNAPSHOT)).unwrap();
    let made = game.make(Part::Feature, "beacon").unwrap();
    assert!(!made.written.iter().any(|rel| rel == SNAPSHOT));
    assert!(made.report.iter().any(|line| line.starts_with(
        "No schedule snapshot in tests/game/sample.rs to edit: one the game keeps gains `, beacon_frame`"
    )));
    // Nor does the note on a feature with no plugin name one.
    let note = made
        .report
        .iter()
        .find(|line| line.starts_with("A feature with nothing to register"))
        .unwrap();
    assert!(!note.contains("snapshot"), "{note}");
    // Nor is one with two update lines.
    let two = "const SCHEDULE: &str = \"\\\nupdate: a\nupdate: b\n\";\n";
    assert_eq!(snapshot_edit(two, "x_frame"), None);
    let empty = "const SCHEDULE: &str = \"\\\nstartup: s\nupdate:\npost_update: p\n\";\n";
    assert_eq!(
        snapshot_edit(empty, "x_frame").unwrap(),
        "const SCHEDULE: &str = \"\\\nstartup: s\nupdate: x_frame\npost_update: p\n\";\n"
    );
}

#[test]
fn the_plugin_line_takes_rustfmts_shape() {
    assert_eq!(
        plugin_call("    ", "crate::features::beacon::BeaconPlugin"),
        "    app.add_plugin(crate::features::beacon::BeaconPlugin);"
    );
    let name = "abcdefghijabcdefghijabcdefghijab";
    let path = format!("crate::features::{name}::{}Plugin", upper_camel(name));
    assert_eq!(
        plugin_call("    ", &path),
        format!("    app.add_plugin(\n        {path},\n    );")
    );
    // Past the width either way, rustfmt leaves it whole.
    let deep = " ".repeat(12);
    assert_eq!(
        plugin_call(&deep, &path),
        format!("{deep}app.add_plugin({path});")
    );
    // It follows the top-level `register`'s own last plugin line: one in a
    // block within it is passed over, and so is an impl's `register`.
    let shell = "    app.add_plugin(ShellPlugin);\n";
    let game_rs = format!(
        "impl Rig {{\n    fn register(app: &mut App) {{\n        app.add_plugin(RigPlugin);\n    }}\n}}\n\npub fn register(app: &mut App) {{\n{shell}    if cfg!(debug_assertions) {{\n        app.add_plugin(DebugPlugin);\n    }}\n    app.set_boot_view(view);\n}}\n"
    );
    assert_eq!(
        add_plugin(&game_rs, "crate::features::beacon::BeaconPlugin").unwrap(),
        game_rs.replace(
            shell,
            &format!("{shell}    app.add_plugin(crate::features::beacon::BeaconPlugin);\n")
        )
    );
    let nested = "pub fn register(app: &mut App) {\n    if on {\n        app.add_plugin(DebugPlugin);\n    }\n}\n";
    assert_eq!(add_plugin(nested, "x::YPlugin"), None);
}

#[test]
fn bound_names_and_cargo_names_read_what_a_mod_line_would_clash_with() {
    let text = "\
//! Tests.

mod boot;
pub mod shell;
use std::path::{Path, PathBuf};
use game::shell::{self as game_shell, Difficulty};
use a::{
    b::{self, c},
    d as _,
    e::*,
};
// use commented::out;
fn helper() {
    use inner::hidden;
}
";
    let names = bound_names(text);
    for name in [
        "boot",
        "shell",
        "Path",
        "PathBuf",
        "game_shell",
        "Difficulty",
        "b",
        "c",
    ] {
        assert!(names.contains(name), "{name}: {names:?}");
    }
    for name in ["_", "d", "e", "out", "hidden", "a", "game"] {
        assert!(!names.contains(name), "{name}: {names:?}");
    }
    let cargo = "\
[package]
name = \"my-game\" # the game
version = \"0.1.0\"

[lib]
name = \"my_lib\"

[dependencies]
serde = { version = \"1\", features = [\"derive\"] }
tungsten = { git = \"https://example.com/t\", tag = \"v1\" }
glam.workspace = true

[dev-dependencies]
pretty-assertions = \"1\"

[target.'cfg(unix)'.dependencies]
nix = \"0.29\"

[dependencies.rand-core]
version = \"0.6\"

[profile.dev]
opt-level = 1
";
    let (krate, names) = cargo_names(cargo).unwrap();
    assert_eq!(krate, "my_lib");
    let expected = [
        "glam",
        "my_game",
        "my_lib",
        "nix",
        "pretty_assertions",
        "rand_core",
        "serde",
        "tungsten",
    ];
    assert_eq!(
        names.iter().map(String::as_str).collect::<Vec<_>>(),
        expected
    );
    assert!(cargo_names("[dependencies]\nserde = \"1\"\n").is_none());
}

#[test]
fn tags_are_appended_in_the_files_layout() {
    let tags = ["team.enemy".to_owned(), "team.player".to_owned()];
    assert_eq!(
        append_tags("[\"a\"]\n", &tags).unwrap(),
        "[\"a\", \"team.enemy\", \"team.player\"]\n"
    );
    assert_eq!(
        append_tags("[\n    \"a\",\n    \"b\"\n]", &tags).unwrap(),
        "[\n    \"a\",\n    \"b\",\n    \"team.enemy\",\n    \"team.player\"\n]"
    );
    assert_eq!(
        append_tags("[]\n", &tags).unwrap(),
        "[\"team.enemy\", \"team.player\"]\n"
    );
    assert_eq!(append_tags("{\"a\": 1}", &tags), None);
}
