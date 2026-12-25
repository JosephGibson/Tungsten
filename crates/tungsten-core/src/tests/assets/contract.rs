use super::*;
use serde_json::json;

fn parse(section: ContractSection, value: &Value) -> Expect {
    parse_expect(section, value).unwrap_or_else(|e| panic!("{value}: {e}"))
}

fn refusal(section: ContractSection, value: &Value) -> String {
    parse_expect(section, value).expect_err(&value.to_string())
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn each_sections_block_parses() {
    let image = json!({
        "size": [32, 48], "feet": 47, "anchor": true,
        "points": ["hand", "muzzle"], "boxes": ["body"]
    });
    let sprite = parse(ContractSection::Sprites, &image);
    assert_eq!(sprite.size, Some([32, 48]));
    assert_eq!(sprite.feet, Some(47));
    assert_eq!(sprite.anchor, Some(AnchorExpect::Held(true)));
    assert_eq!(sprite.points, strings(&["hand", "muzzle"]));
    assert_eq!(sprite.boxes, strings(&["body"]));
    assert_eq!((sprite.count, sprite.clips.len()), (None, 0));

    let sheet = parse(
        ContractSection::Sheets,
        &json!({ "size": [16, 16], "feet": 0, "anchor": false, "count": 8 }),
    );
    assert_eq!(
        (sheet.size, sheet.feet, sheet.anchor, sheet.count),
        (
            Some([16, 16]),
            Some(0),
            Some(AnchorExpect::Held(false)),
            Some(8)
        )
    );

    let file = parse(
        ContractSection::Aseprite,
        &json!({
            "size": [24, 24], "count": 6, "boxes": ["hurt"],
            "clips": {
                "walk": { "frames": 4, "durations": [100, 100, 150, 100], "looping": true },
                "jump_up": { "duration": 80, "looping": false },
                "turn": { "sprites": ["hero_4", "hero_5", "hero_4"] },
                "idle": {}
            }
        }),
    );
    assert_eq!((file.size, file.count), (Some([24, 24]), Some(6)));
    assert_eq!(file.boxes, strings(&["hurt"]));
    assert_eq!(
        file.clips["walk"],
        ClipExpect {
            frames: Some(4),
            sprites: Vec::new(),
            durations: Some(Durations::Each(vec![100, 100, 150, 100])),
            looping: Some(true),
        }
    );
    assert_eq!(
        file.clips["jump_up"],
        ClipExpect {
            frames: None,
            sprites: Vec::new(),
            durations: Some(Durations::Every(80)),
            looping: Some(false),
        }
    );
    // Sprites alone, one of them twice.
    assert_eq!(
        file.clips["turn"],
        ClipExpect {
            sprites: strings(&["hero_4", "hero_5", "hero_4"]),
            ..ClipExpect::default()
        }
    );
    assert_eq!(file.clips["idle"], ClipExpect::default());

    let animation = parse(
        ContractSection::Animations,
        &json!({ "frames": 3, "sprites": ["a", "b", "a"], "duration": 120, "looping": true }),
    );
    assert_eq!(
        animation.clip,
        ClipExpect {
            frames: Some(3),
            sprites: strings(&["a", "b", "a"]),
            durations: Some(Durations::Every(120)),
            looping: Some(true),
        }
    );
    assert_eq!(animation.size, None);

    let alone = parse(
        ContractSection::Animations,
        &json!({ "sprites": ["engine_silent"] }),
    );
    assert_eq!(alone.clip.sprites, strings(&["engine_silent"]));

    let sound = parse(ContractSection::Sounds, &json!({ "length": [0.25, 1] }));
    assert_eq!(sound.length, Some([0.25, 1.0]));
    // A point length: both bounds equal.
    let exact = parse(ContractSection::Sounds, &json!({ "length": [0.5, 0.5] }));
    assert_eq!(exact.length, Some([0.5, 0.5]));

    let particles = parse(ContractSection::Particles, &json!({ "max_alive": 64 }));
    assert_eq!(particles.max_alive, Some(64));

    // An empty block holds nothing.
    assert_eq!(
        parse(ContractSection::Sprites, &json!({})),
        Expect::default()
    );
}

/// A contract's point is the entry's own number for number: a fraction
/// that no `f32` holds reads the same in both.
#[test]
fn an_anchors_point_reads_as_an_entrys_own_anchor() {
    for section in [
        ContractSection::Sprites,
        ContractSection::Sheets,
        ContractSection::Aseprite,
    ] {
        for point in ["[2, 3]", "[96.1, -0.3]"] {
            let block = serde_json::from_str(&format!(r#"{{ "anchor": {point} }}"#)).unwrap();
            let own: [f32; 2] = serde_json::from_str(point).unwrap();
            assert_eq!(parse(section, &block).anchor, Some(AnchorExpect::At(own)));
        }
    }
}

#[test]
fn a_field_outside_its_section_fails_naming_its_path() {
    use ContractSection::{Animations, Aseprite, Particles, Sheets, Sounds, Sprites};
    for (section, block, message) in [
        (
            Sprites,
            json!({ "count": 4 }),
            "expect.count: a `sprites` entry's `expect` takes `size`, `feet`, `anchor`, `points` and `boxes`, not `count`",
        ),
        (
            Sprites,
            json!({ "clips": {} }),
            "expect.clips: a `sprites` entry's `expect` takes `size`, `feet`, `anchor`, `points` and `boxes`, not `clips`",
        ),
        (
            Sprites,
            json!({ "colour": "red" }),
            "expect.colour: a `sprites` entry's `expect` takes `size`, `feet`, `anchor`, `points` and `boxes`, not `colour`",
        ),
        (
            Sheets,
            json!({ "clips": {} }),
            "expect.clips: a `sheets` entry's `expect` takes `size`, `feet`, `anchor`, `points`, `boxes` and `count`, not `clips`",
        ),
        (
            Aseprite,
            json!({ "length": [0, 1] }),
            "expect.length: an `aseprite` entry's `expect` takes `size`, `feet`, `anchor`, `points`, `boxes`, `count` and `clips`, not `length`",
        ),
        (
            Aseprite,
            json!({ "clips": { "walk": { "size": [1, 1] } } }),
            "expect.clips.walk.size: a clip takes `frames`, `sprites`, `durations`, `duration` and `looping`, not `size`",
        ),
        (
            Animations,
            json!({ "count": 3 }),
            "expect.count: an `animations` entry's `expect` takes `frames`, `sprites`, `durations`, `duration` and `looping`, not `count`",
        ),
        (
            Sounds,
            json!({ "size": [1, 1] }),
            "expect.size: a `sounds` entry's `expect` takes `length`, not `size`",
        ),
        (
            Particles,
            json!({ "length": [0, 1] }),
            "expect.length: a `particles` entry's `expect` takes `max_alive`, not `length`",
        ),
    ] {
        assert_eq!(refusal(section, &block), message, "{block}");
    }
}

#[test]
fn a_bad_value_fails_naming_its_path() {
    use ContractSection::{Animations, Aseprite, Particles, Sounds, Sprites};
    for (section, block, message) in [
        (
            Sprites,
            json!([32, 32]),
            "expect: must be an object of what the file holds (got [32,32])",
        ),
        (
            Sprites,
            json!({ "size": [32] }),
            "expect.size: must be `[width, height]`, whole numbers above 0 (got [32])",
        ),
        (
            Sprites,
            json!({ "size": [0, 32] }),
            "expect.size: must be `[width, height]`, whole numbers above 0 (got [0,32])",
        ),
        (
            Sprites,
            json!({ "size": [32.5, 32] }),
            "expect.size: must be `[width, height]`, whole numbers above 0 (got [32.5,32])",
        ),
        (
            Sprites,
            json!({ "feet": -1 }),
            "expect.feet: must be a row, a whole number (got -1)",
        ),
        (
            Sprites,
            json!({ "anchor": "yes" }),
            r#"expect.anchor: must be `true`, `false` or a point `[x, y]` (got "yes")"#,
        ),
        (
            Sprites,
            json!({ "anchor": [2] }),
            "expect.anchor: must be `true`, `false` or a point `[x, y]` (got [2])",
        ),
        (
            Aseprite,
            json!({ "anchor": [2, 3, 4] }),
            "expect.anchor: must be `true`, `false` or a point `[x, y]` (got [2,3,4])",
        ),
        (
            Sprites,
            json!({ "anchor": 2 }),
            "expect.anchor: must be `true`, `false` or a point `[x, y]` (got 2)",
        ),
        (
            Sprites,
            json!({ "points": "hand" }),
            r#"expect.points: must be a list of point names (got "hand")"#,
        ),
        (
            Sprites,
            json!({ "points": ["hand", "Tip"] }),
            r#"expect.points[1]: must be a point name, `[a-z][a-z0-9_]*` (got "Tip")"#,
        ),
        (
            Sprites,
            json!({ "boxes": ["body", 3] }),
            "expect.boxes[1]: must be a box name, `[a-z][a-z0-9_]*` (got 3)",
        ),
        (
            Sprites,
            json!({ "boxes": ["body", "body"] }),
            "expect.boxes: lists `body` twice",
        ),
        (
            Aseprite,
            json!({ "count": 0 }),
            "expect.count: must be a whole number above 0 (got 0)",
        ),
        (
            Aseprite,
            json!({ "clips": [] }),
            "expect.clips: must be an object of clips by tag (got [])",
        ),
        (
            Aseprite,
            json!({ "clips": { "Walk Left": {} } }),
            "expect.clips: tag `Walk Left` registers as `walk_left`; name it so",
        ),
        (
            Aseprite,
            json!({ "clips": { "9": {} } }),
            "expect.clips: `9` names no tag, since it leaves no name that starts with a letter",
        ),
        (
            Aseprite,
            json!({ "clips": { "walk": 4 } }),
            "expect.clips.walk: must be an object (got 4)",
        ),
        (
            Aseprite,
            json!({ "clips": { "walk": { "durations": [100], "duration": 100 } } }),
            "expect.clips.walk: gives `durations` and `duration`; a clip takes one",
        ),
        (
            Aseprite,
            json!({ "clips": { "walk": { "durations": [] } } }),
            "expect.clips.walk.durations: must list each frame's milliseconds (got [])",
        ),
        (
            Aseprite,
            json!({ "clips": { "walk": { "durations": [100, 0.5] } } }),
            "expect.clips.walk.durations[1]: must be whole milliseconds (got 0.5)",
        ),
        (
            Aseprite,
            json!({ "clips": { "walk": { "sprites": "walk_0" } } }),
            r#"expect.clips.walk.sprites: must list the sprites it plays, by ID (got "walk_0")"#,
        ),
        (
            Animations,
            json!({ "sprites": [] }),
            "expect.sprites: must list the sprites it plays, by ID (got [])",
        ),
        (
            Animations,
            json!({ "sprites": ["walk_0", 1] }),
            "expect.sprites[1]: must be a sprite's ID (got 1)",
        ),
        (
            Animations,
            json!({ "sprites": [""] }),
            r#"expect.sprites[0]: must be a sprite's ID (got "")"#,
        ),
        (
            Animations,
            json!({ "frames": 0 }),
            "expect.frames: must be a whole number above 0 (got 0)",
        ),
        (
            Animations,
            json!({ "duration": -5 }),
            "expect.duration: must be whole milliseconds (got -5)",
        ),
        (
            Animations,
            json!({ "looping": 1 }),
            "expect.looping: must be `true` or `false` (got 1)",
        ),
        (
            Sounds,
            json!({ "length": [1, 0.5] }),
            "expect.length: must be `[min, max]` seconds, finite, with 0 <= min <= max (got [1,0.5])",
        ),
        (
            Sounds,
            json!({ "length": [-0.5, 1] }),
            "expect.length: must be `[min, max]` seconds, finite, with 0 <= min <= max (got [-0.5,1])",
        ),
        (
            Particles,
            json!({ "max_alive": 4_294_967_296_u64 }),
            "expect.max_alive: must be a whole number above 0 (got 4294967296)",
        ),
    ] {
        assert_eq!(refusal(section, &block), message, "{block}");
    }
}

#[test]
fn sections_name_themselves_and_their_fields() {
    let sections = [
        ContractSection::Sprites,
        ContractSection::Sheets,
        ContractSection::Aseprite,
        ContractSection::Animations,
        ContractSection::Sounds,
        ContractSection::Particles,
    ];
    let names: Vec<&str> = sections.iter().map(|section| section.name()).collect();
    assert_eq!(
        names,
        [
            "sprites",
            "sheets",
            "aseprite",
            "animations",
            "sounds",
            "particles"
        ]
    );
    // Sorted as declared, so a manifest's contracts sort by section.
    assert!(sections.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(listed(&["a"]), "`a`");
    assert_eq!(listed(&["a", "b"]), "`a` and `b`");
    assert_eq!(listed(&[]), "");
}
