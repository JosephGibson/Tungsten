use std::path::PathBuf;

use super::*;
use crate::render::Subject;

/// §2.2's example, the template-check demo's family.
const CRATE: &str = r##"{
  "builder": ["python3", "-B", "tools/crate.py", "--out", "{out}"],
  "inputs": ["tools/crate.py", "tools/sprites.py", "tools/toolkit/*.py"],
  "assets": {
    "sprites": { "crate": { "path": "sprites/crate.png", "filter": "nearest", "expect": { "size": [24, 24], "feet": 23 } } },
    "sheets": { "crate_open": { "path": "sprites/crate_open.png", "frame": [24, 24], "expect": { "count": 4 } } },
    "sounds": { "crate_hit": { "path": "sounds/crate_hit.wav", "expect": { "length": [0.1, 0.4] } } }
  },
  "palette": ["#2b2118", "#5a4128", "#9c7a4b", "#c9b48a"],
  "notes": "Oak planks with iron corners; reads as a crate at 1x.",
  "scenes": [{ "name": "sheet", "render": ["--sheet", "sprite:crate,sprite:crate_open_0,sprite:crate_open_3"] }],
  "checks": { "expect": { "loudness": { "peak": [-6, -1] } }, "loops": { "skip": ["sounds.crate_*"] } }
}"##;

/// A game folder of its own, holding `files`, removed when dropped.
struct Game(PathBuf);

impl Game {
    fn new(tag: &str, files: &[(&str, &str)]) -> Self {
        let dir =
            std::env::temp_dir().join(format!("tungsten-family-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files {
            let path = dir.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Game {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_full_file_parses() {
    let family = parse("crate", CRATE).unwrap();
    assert_eq!(family.name, "crate");
    assert_eq!(family.file, "tools/families/crate.json");
    assert_eq!(
        family.builder.as_deref().unwrap(),
        ["python3", "-B", "tools/crate.py", "--out", "{out}"]
    );
    assert_eq!(family.inputs.len(), 3);
    assert!(family.uses.is_empty());
    assert!(family.lock);
    assert_eq!(family.assets["sprites"]["crate"]["expect"]["feet"], 23);
    assert_eq!(
        family.assets["sheets"]["crate_open"]["frame"],
        json!([24, 24])
    );
    assert!(family.expect.is_empty());
    assert_eq!(family.palette.len(), 4);
    assert!(family.notes.starts_with("Oak planks"));
    let [scene] = family.scenes.as_slice() else {
        panic!("one scene")
    };
    assert_eq!(scene.name, "sheet");
    assert_eq!(
        scene.render,
        [
            "--sheet",
            "sprite:crate,sprite:crate_open_0,sprite:crate_open_3"
        ]
    );
    assert_eq!(
        scene.args.subject,
        Subject::Sheet(vec![
            "sprite:crate".to_owned(),
            "sprite:crate_open_0".to_owned(),
            "sprite:crate_open_3".to_owned()
        ])
    );
    // A brief: no builder, no lock, an expect map for a builder's entry.
    let brief = parse(
        "level",
        r#"{"lock": false, "uses": ["terrain"], "expect": {"sprites.tile_0": {"size": [16, 16]}},
            "scenes": [{"name": "walk", "render": ["--at", "0,0", "--loop", "1..30/2"], "env": {"TUNGSTEN_FIXTURE": "crypt"}}]}"#,
    )
    .unwrap();
    assert!(brief.builder.is_none());
    assert!(!brief.lock);
    assert_eq!(brief.uses, ["terrain"]);
    assert_eq!(brief.expect["sprites.tile_0"]["size"], json!([16, 16]));
    assert_eq!(brief.scenes[0].env["TUNGSTEN_FIXTURE"], "crypt");
}

#[test]
fn each_refusal_names_its_field() {
    let scene = |render: &str| format!(r#"{{"scenes": [{{"name": "a", "render": {render}}}]}}"#);
    let cases: Vec<(&str, String, &str)> = vec![
        ("crate", r#"{"colour": "red"}"#.into(), "colour: unknown field"),
        ("crate", r#"{"builder": []}"#.into(), "builder: must name a program"),
        ("crate", r#"{"builder": [""]}"#.into(), "builder: must name a program"),
        ("crate", r#"{"builder": "make"}"#.into(), "builder: must be an array of strings"),
        ("Crate", "{}".into(), "the file's name `Crate` is no family name"),
        ("2d", "{}".into(), "the file's name `2d` is no family name"),
        ("crate", r#"{"uses": ["crate"]}"#.into(), "uses: `crate` uses itself"),
        ("crate", r#"{"inputs": ["/etc/hosts"]}"#.into(), "inputs: `/etc/hosts` must be a path or glob from the game's folder, not absolute"),
        ("crate", r#"{"inputs": ["C:/tools/x.py"]}"#.into(), "inputs: `C:/tools/x.py` must be a path"),
        ("crate", r#"{"expect": {"crate": {}}}"#.into(), "expect.crate: the key needs its section"),
        ("crate", r#"{"expect": {"fonts.sans": {}}}"#.into(), "expect.fonts.sans: `fonts` takes no expect block"),
        ("crate", r#"{"expect": {"sprites.crate": {"count": 4}}}"#.into(), "expect.sprites.crate: "),
        ("crate", r#"{"assets": {"sprites": {"crate": {"path": "a.png"}}}, "expect": {"sprites.crate": {}}}"#.into(), "expect.sprites.crate: `sprites.crate` is in assets"),
        ("crate", r#"{"assets": {"sprites": {"crate": {"path": "a.png", "colour": 1}}}}"#.into(), "assets.sprites.crate: unknown field `colour`"),
        ("crate", r#"{"assets": {"sprites": {"crate": {"path": "a.png", "expect": {"length": [0, 1]}}}}}"#.into(), "assets.sprites.crate: "),
        ("crate", r#"{"assets": {"sprite": {}}}"#.into(), "assets.sprite: no manifest section"),
        ("crate", r#"{"lock": "no"}"#.into(), "lock: must be true or false"),
        ("crate", r#"{"palette": ["red"]}"#.into(), "palette: `red` is no colour"),
        ("crate", r#"{"scenes": [{"name": "a", "render": ["--sheet", "sprite:a"]}, {"name": "a", "render": ["--sheet", "sprite:b"]}]}"#.into(), "scenes: `a` is named twice"),
        ("crate", scene(r#"["--sheet", "sprite:a", "-o", "a.png"]"#), "scenes.a.render: takes no -o"),
        ("crate", scene(r#"["--zoom", "2", "--sheet", "sprite:a"]"#), "scenes.a.render: --zoom and --view go with --at"),
        ("crate", scene(r#"["--bogus"]"#), "scenes.a.render: unknown option `--bogus`"),
        ("crate", scene(r#"["--loop", "5..1/1", "--at", "0,0"]"#), "scenes.a.render: `--loop 5..1/1`"),
        ("crate", r#"{"scenes": [{"name": "a", "render": [], "fps": 30}]}"#.into(), "scenes[0].fps: unknown field"),
        ("crate", r#"{"scenes": [{"name": "A", "render": []}]}"#.into(), "scenes[0].name: must be a name"),
        ("crate", r#"{"scenes": [{"name": "a", "render": ["--at", "0,0"], "env": {"fixture": "x"}}]}"#.into(), "scenes.a.env.fixture: must be a variable"),
    ];
    let more: Vec<(&str, String, &str)> = vec![
        ("crate", r#"{"assets": {"sprites": {"crate": {"path": "a.png"}, "crate": {"path": "b.png"}}}}"#.into(), "assets.sprites.crate: given twice"),
        ("crate", r#"{"notes": "a", "notes": "b"}"#.into(), "notes: given twice"),
        ("crate", r#"{"scenes": [{"name": "a", "render": ["--sheet", "sprite:a"], "env": {"A": "1", "A": "2"}}]}"#.into(), "scenes[0].env.A: given twice"),
        ("crate", scene(r#"["--sheet", "sprite:a", "--save-script", "x.json"]"#), "scenes.a.render: takes no --save-script"),
        ("crate", scene(r#"["--sheet", "sprite:a", "sprite:b"]"#), "scenes.a.render: `sprite:b`: render takes no positional argument"),
    ];
    for (name, text, expected) in cases.into_iter().chain(more) {
        let error = parse(name, &text).expect_err(&text);
        assert!(
            error.starts_with(expected),
            "{text}\n  gave: {error}\n  expected it to start: {expected}"
        );
    }
    // Core's own words for a block outside its section.
    let error = parse("crate", r#"{"expect": {"sprites.crate": {"count": 4}}}"#).unwrap_err();
    assert!(error.contains("count"), "{error}");
}

#[test]
fn texels_a_family_reads_its_texels_defaults_to_one_and_refuses_zero_and_a_fraction() {
    assert_eq!(parse("crate", CRATE).unwrap().texels, 1);
    assert_eq!(parse("crate", r#"{"texels": 3}"#).unwrap().texels, 3);
    for texels in ["0", "1.5", "-3", "\"3\"", "4294967296"] {
        let text = format!(r#"{{"texels": {texels}}}"#);
        let error = parse("crate", &text).expect_err(&text);
        assert!(
            error.starts_with("texels: must be a whole number from 1"),
            "{text}: {error}"
        );
    }
}

#[test]
fn a_family_reads_its_look_file_as_a_path_inside_the_games_folder() {
    assert_eq!(parse("crate", CRATE).unwrap().look, None);
    for (look, path) in [
        ("tools/ui.md", "tools/ui.md"),
        ("./tools//art/../ui.md", "tools/ui.md"),
        ("tools\\\\ui.md", "tools/ui.md"),
        ("ui.md", "ui.md"),
    ] {
        let family = parse("crate", &format!(r#"{{"look": "{look}"}}"#)).unwrap();
        assert_eq!(family.look.as_deref(), Some(path), "{look}");
    }
    for look in [
        "",
        ".",
        "tools/..",
        "/etc/ui.md",
        "C:/ui.md",
        "../ui.md",
        "tools/../../ui.md",
    ] {
        assert_eq!(
            parse("crate", &format!(r#"{{"look": "{look}"}}"#)).unwrap_err(),
            format!("look: `{look}` must be a file's path from the game's folder, inside it")
        );
    }
    assert_eq!(
        parse("crate", r#"{"look": ["tools/ui.md"]}"#).unwrap_err(),
        "look: must be a string, a file's path from the game's folder"
    );
}

#[test]
fn load_reads_the_folder_and_names_each_file() {
    let game = Game::new(
        "load",
        &[
            ("tools/families/crate.json", CRATE),
            ("tools/families/terrain.json", r#"{"uses": ["crate"]}"#),
            // A scene's files and other files beside the families are no family.
            ("tools/families/crate/scene.json", "not a family"),
            ("tools/families/README.md", "notes"),
        ],
    );
    let families = load(&game.0).unwrap();
    let names: Vec<&str> = families.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["crate", "terrain"]);
    // No folder, no family.
    let empty = Game::new("load-none", &[]);
    assert!(load(&empty.0).unwrap().is_empty());
    // Two families declaring one entry, and a name in capitals.
    let twice = Game::new(
        "load-twice",
        &[
            ("tools/families/crate.json", CRATE),
            (
                "tools/families/props.json",
                r#"{"expect": {"sprites.crate": {"size": [24, 24]}}}"#,
            ),
        ],
    );
    assert_eq!(
        load(&twice.0).unwrap_err().to_string(),
        "tools/families/props.json: `sprites.crate` is declared by tools/families/crate.json too; one family makes an entry"
    );
    let upper = Game::new("load-upper", &[("tools/families/crate.JSON", "{}")]);
    assert_eq!(
        load(&upper.0).unwrap_err().to_string(),
        "tools/families/crate.JSON: a family file's name ends in .json, lowercase"
    );
    // A refused file is named.
    let bad = Game::new(
        "load-bad",
        &[("tools/families/crate.json", r#"{"colour": 1}"#)],
    );
    let error = load(&bad.0).unwrap_err().to_string();
    assert!(
        error.starts_with("tools/families/crate.json: colour: unknown field"),
        "{error}"
    );
}

#[test]
fn uses_must_name_families_and_make_no_cycle() {
    let unknown = Game::new(
        "unknown",
        &[("tools/families/a.json", r#"{"uses": ["b"]}"#)],
    );
    assert_eq!(
        load(&unknown.0).unwrap_err().to_string(),
        "tools/families/a.json: uses: `b` is no family"
    );
    let cycle = Game::new(
        "cycle",
        &[
            ("tools/families/a.json", r#"{"uses": ["b"]}"#),
            ("tools/families/b.json", r#"{"uses": ["c"]}"#),
            ("tools/families/c.json", r#"{"uses": ["a"]}"#),
            ("tools/families/d.json", r#"{"uses": ["a"]}"#),
        ],
    );
    assert_eq!(
        load(&cycle.0).unwrap_err().to_string(),
        "tools/families/a.json: uses: a cycle: a, b, c, a"
    );
    // A cycle reached from a family off it starts where it closes.
    let tail = Game::new(
        "tail",
        &[
            ("tools/families/a.json", r#"{"uses": ["b"]}"#),
            ("tools/families/b.json", r#"{"uses": ["c"]}"#),
            ("tools/families/c.json", r#"{"uses": ["b"]}"#),
        ],
    );
    assert_eq!(
        load(&tail.0).unwrap_err().to_string(),
        "tools/families/b.json: uses: a cycle: b, c, b"
    );
}

#[test]
fn the_schema_names_each_field_and_its_example_parses() {
    let schema = json_schema();
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    for field in FIELDS {
        assert!(schema["properties"][field].is_object(), "{field}");
        assert!(
            schema["properties"][field]["description"].is_string(),
            "{field}"
        );
    }
    let example = serde_json::to_string(&schema["examples"][0]).unwrap();
    parse("crate", &example).unwrap();
    assert_eq!(
        schema["properties"]["assets"]["propertyNames"]["enum"]
            .as_array()
            .unwrap()
            .len(),
        SECTIONS.len()
    );
}
