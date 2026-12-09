//! The `barrow` scene on the headless harness (redo 8.7's second plan,
//! §2.12): the fixtures' manifest loads beside the kit and the build, the
//! scene's data passes every kind's load check, the exile wears the band
//! and the wand, the pack rolls its rarities at the scene's seed, the
//! volley's chained hits lay patches and its first hit none, a kill drops
//! an item `explain_item` reads, the lash takes the worn wand's fire part,
//! and the demo's script passes headless.

use std::path::PathBuf;

use example_03_fixtures::barrow::{
    self, BarrowScene, CAST, EXPLAIN_HIT, EXPLAIN_ITEM, KILL, LASH, MONSTER_RARITY, PACK, PATCHES,
};
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::Config;
use tungsten::core::script::{Script, ScriptHooks};
use tungsten::kit::{Inventory, ItemPlace, move_item};
use tungsten::testing::Harness;

/// The scene on the harness as a window starts it: configured as `run`
/// does, the fixtures' manifest loaded and the cast set up, before its
/// first frame.
fn rig() -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    barrow::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest loads beside the kit");
    barrow::setup(harness.world_mut());
    harness
}

/// [`rig`] after its first frame: the pack's rarities rolled and on.
fn rolled() -> Harness {
    let mut harness = rig();
    harness.step(1);
    harness
}

fn scene(harness: &Harness) -> BarrowScene {
    harness.world().resource::<BarrowScene>().clone()
}

fn act(harness: &mut Harness, action: &str, args: &Value) -> Result<(), String> {
    ScriptHooks::call_action(harness.world_mut(), action, args)
}

fn probe(harness: &Harness, name: &str, args: &Value) -> Value {
    ScriptHooks::read_probe(harness.world(), name, args).expect("the probe")
}

/// A brute's latest hit, null when it took none.
fn hit(harness: &Harness, brute: usize) -> Value {
    probe(harness, EXPLAIN_HIT, &json!({ "brute": brute }))
}

/// Steps until `done` holds, at most `frames`; the frames it took.
fn step_until(harness: &mut Harness, frames: u32, done: impl Fn(&Harness) -> bool) -> u32 {
    for frame in 1..=frames {
        harness.step(1);
        if done(harness) {
            return frame;
        }
    }
    panic!("not done in {frames} frames");
}

/// The uid of the exile's item worn in `slot`.
fn worn(harness: &Harness, slot: &str) -> u32 {
    harness
        .world()
        .get::<Inventory>(scene(harness).exile)
        .and_then(|bag| bag.worn(slot))
        .map_or(0, tungsten::kit::Item::uid)
}

fn near(value: &Value, want: f64) -> bool {
    value.as_f64().is_some_and(|got| (got - want).abs() < 1e-3)
}

/// The exile wears the band, its handler on chain, and the wand; the pack
/// holds six brutes at levels 12 to 38 whose life follows `monster_life`,
/// rolled at the scene's seed: brute 2 magic with one monster affix at 1.5
/// times its life, brute 5 rare with both at 2.5 times, the rest normal.
#[test]
fn the_exile_wears_its_gear_and_the_pack_rolls_its_rarities() {
    let harness = rolled();
    let (band, wand) = (worn(&harness, "ring"), worn(&harness, "main_hand"));
    assert!(band != 0 && wand != 0 && band != wand, "{band}, {wand}");
    let why = probe(&harness, EXPLAIN_ITEM, &json!({ "uid": band }));
    assert_eq!(
        (
            &why["found"],
            &why["unique"]["id"],
            &why["unique"]["handler"]
        ),
        (
            &json!("worn ring"),
            &json!("cinderwake_band"),
            &json!("burning_wake")
        ),
        "{why}"
    );
    assert!(
        why["listing"]
            .as_array()
            .unwrap()
            .contains(&json!("    handler burning_wake on chain")),
        "{why}"
    );
    let why = probe(&harness, EXPLAIN_ITEM, &json!({ "uid": wand }));
    assert_eq!(
        (&why["found"], &why["base"]),
        (&json!("worn main_hand"), &json!("ashwood_wand")),
        "{why}"
    );

    let lives = [150.0, 200.0, 250.0, 310.0, 360.0, 410.0];
    let rarities = ["normal", "normal", "magic", "normal", "normal", "rare"];
    assert_eq!(scene(&harness).brutes.len(), PACK.len());
    for (at, &(_, level)) in PACK.iter().enumerate() {
        let read = probe(&harness, MONSTER_RARITY, &json!({ "brute": at }));
        println!("brute {at}: {read}");
        let (scale, count) = match rarities[at] {
            "rare" => (2.5, 2),
            "magic" => (1.5, 1),
            _ => (1.0, 0),
        };
        assert_eq!(
            (&read["level"], &read["rarity"]),
            (&json!(level), &json!(rarities[at])),
            "brute {at}"
        );
        assert!(near(&read["base_life"], lives[at]), "brute {at}: {read}");
        assert!(near(&read["life"], lives[at] * scale), "brute {at}: {read}");
        assert!(
            near(&read["health"], lives[at] * scale),
            "brute {at}: {read}"
        );
        let affixes = read["affixes"].as_array().unwrap();
        assert_eq!(affixes.len(), count, "brute {at}: {read}");
        for affix in affixes {
            assert!(
                ["frenzied", "frost_laced"].contains(&affix["id"].as_str().unwrap()),
                "brute {at}: {read}"
            );
            assert_eq!(affix["tier"], json!(1), "brute {at}: {read}");
            let value = affix["values"][0].as_f64().unwrap();
            assert!((20.0..=30.0).contains(&value), "brute {at}: {read}");
        }
    }
    let rare = probe(&harness, MONSTER_RARITY, &json!({ "brute": 5 }));
    assert_ne!(
        rare["affixes"][0]["id"], rare["affixes"][1]["id"],
        "one of each group: {rare}"
    );
}

/// Space casts the volley at brute 0, beside the exile: its first hit lays
/// no patch, ricochet's two chains and the band's one lay three at brutes
/// 1, 2 and 3, each on its brute's centre, and a second later none is
/// left.
#[test]
fn chained_hits_lay_patches_and_the_first_hit_none() {
    let mut harness = rolled();
    let patches = |harness: &Harness| probe(harness, PATCHES, &json!({}));
    assert_eq!(patches(&harness)["laid"], json!(0));
    harness.tap_action(CAST);
    step_until(&mut harness, 60, |harness| !hit(harness, 0).is_null());
    let first = hit(&harness, 0);
    assert!(
        first["amount"].as_f64().is_some_and(|amount| amount > 0.0),
        "{first}"
    );
    assert_eq!(
        patches(&harness),
        json!({ "laid": 0, "live": 0, "on": [], "at": [] }),
        "the first hit is not chained"
    );
    let unchained = first["listing"].as_array().unwrap().iter().any(|line| {
        line.as_str()
            .unwrap()
            .contains("skipped: delivery.chained not set")
    });
    assert!(unchained, "{first}");

    step_until(&mut harness, 60, |harness| {
        patches(harness)["laid"] == json!(3)
    });
    let laid = patches(&harness);
    println!("{laid}");
    let centres: Vec<[f32; 2]> = PACK[1..4].iter().map(|(at, _)| [at.x, at.y]).collect();
    assert_eq!(
        laid,
        json!({ "laid": 3, "live": 3, "on": [1, 2, 3], "at": centres })
    );
    for brute in 1..4 {
        let chained = hit(&harness, brute);
        assert!(
            chained["listing"].as_array().unwrap().iter().any(|line| {
                let line = line.as_str().unwrap();
                line.contains("with delivery.chained") && line.ends_with("hit")
            }),
            "brute {brute}: {chained}"
        );
    }
    assert!(hit(&harness, 4).is_null() && hit(&harness, 5).is_null());
    harness.step(70);
    assert_eq!(
        (&patches(&harness)["laid"], &patches(&harness)["live"]),
        (&json!(3), &json!(0)),
        "each patch lasts a second"
    );
}

/// `kill` takes brute 5 and its `killed` cue lays a drop at its level,
/// which `explain_item` reads by its uid or as the newest on the ground; a second
/// kill, a brute the pack lacks and a probe of a brute gone are refused.
#[test]
fn a_kill_drops_an_item_that_explain_item_reads() {
    let mut harness = rolled();
    let none = ScriptHooks::read_probe(harness.world(), EXPLAIN_ITEM, &json!({})).unwrap_err();
    assert!(none.contains("no drop on the ground"), "{none}");
    act(&mut harness, KILL, &json!({ "brute": 5 })).unwrap();
    let again = act(&mut harness, KILL, &json!({ "brute": 5 })).unwrap_err();
    assert!(again.contains("Ignored"), "{again}");
    harness.step(1);
    let drop = probe(&harness, EXPLAIN_ITEM, &json!({}));
    println!("{}", drop["listing"]);
    let uid = drop["uid"].as_u64().unwrap();
    assert!(uid > u64::from(worn(&harness, "main_hand")), "{drop}");
    assert_eq!(
        (&drop["found"], &drop["level"]),
        (&json!("ground"), &json!(38)),
        "{drop}"
    );
    assert!(
        ["ashwood_wand", "iron_band"].contains(&drop["base"].as_str().unwrap()),
        "{drop}"
    );
    assert!(
        drop["listing"][0]
            .as_str()
            .unwrap()
            .starts_with(&format!("explain item {uid}: ")),
        "{drop}"
    );
    assert_eq!(probe(&harness, EXPLAIN_ITEM, &json!({ "uid": uid })), drop);
    let missing = act(&mut harness, KILL, &json!({ "brute": 6 })).unwrap_err();
    assert!(missing.contains("no brute 6 of 6"), "{missing}");
    // Its death's despawn takes it 0.1 s on.
    harness.step(10);
    let gone = ScriptHooks::read_probe(harness.world(), MONSTER_RARITY, &json!({ "brute": 5 }))
        .unwrap_err();
    assert!(gone.contains("brute 5 is gone"), "{gone}");
}

/// J lashes brute 0 with the wand worn: one fire part of 4.6–10.4, the
/// lash's own 1–2 beside the wand's 3–7 × 1.2 under its uid, and the
/// exile's `item.wand` line used; with the wand back in the bag, the
/// lash's own 1–2 alone.
#[test]
fn the_lash_takes_the_worn_wands_fire_part() {
    let mut harness = rolled();
    let wand = worn(&harness, "main_hand");
    harness.tap_action(LASH);
    step_until(&mut harness, 30, |harness| !hit(harness, 0).is_null());
    let lash = hit(&harness, 0);
    println!("{}", lash["listing"]);
    let parts = lash["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 1, "{lash}");
    let fire = &parts[0];
    assert_eq!(fire["kind"], json!("elemental.fire"), "{lash}");
    assert!(
        near(&fire["range"][0], 4.6) && near(&fire["range"][1], 10.4),
        "{lash}"
    );
    let origins = fire["origins"].as_array().unwrap();
    assert_eq!(origins.len(), 2, "{lash}");
    assert_eq!(
        (&origins[0]["range"], &origins[0]["source"]),
        (&json!([1.0, 2.0]), &Value::Null),
        "{lash}"
    );
    assert!(
        near(&origins[1]["range"][0], 3.6) && near(&origins[1]["range"][1], 8.4),
        "{lash}"
    );
    assert_eq!(
        origins[1]["source"],
        json!(format!("item:{wand}")),
        "{lash}"
    );
    let wand_line = lash["listing"].as_array().unwrap().iter().any(|line| {
        let line = line.as_str().unwrap();
        line.contains("with item.wand") && line.ends_with("use")
    });
    assert!(wand_line, "{lash}");

    // The wand's use time, 0.8 s, passes before the next lash.
    harness.step(60);
    let exile = scene(&harness).exile;
    move_item(
        harness.world_mut(),
        exile,
        ItemPlace::worn("main_hand"),
        ItemPlace::Cell(1),
    )
    .unwrap();
    harness.tap_action(LASH);
    step_until(&mut harness, 30, |harness| {
        probe(harness, EXPLAIN_HIT, &json!({ "brute": 0, "back": 1 })) == lash
    });
    let bare = hit(&harness, 0);
    assert!(
        near(&bare["parts"][0]["range"][0], 1.0) && near(&bare["parts"][0]["range"][1], 2.0),
        "{bare}"
    );
    assert_eq!(bare["parts"][0]["origins"].as_array().unwrap().len(), 1);
}

/// The demo's steps, its captures and overlay left out, on the frames a
/// window runs them: the volley's first hit at frame 30 with no patch, its
/// three chained ones by frame 52 and none left by 118; rare brute 5 read;
/// its kill's drop, a rare wand at 38; and the lash's fire part.
#[test]
fn the_demo_script_passes_headless() {
    // The wand's source, as a copy of the scene rolls it; the demo's file
    // holds it as a literal, `item:2`.
    let wand = format!("item:{}", worn(&rolled(), "main_hand"));
    let mut harness = rig();
    let assert = |frame: u32, probe: &str, args: Value, path: &str, op: &str, value: Value| {
        json!({ "frame": frame, "assert": {
            "probe": probe, "args": args, "path": path, "op": op, "value": value
        } })
    };
    let brute = |at: usize| json!({ "brute": at });
    let script = json!({ "version": 1, "frames": 150, "steps": [
        { "frame": 3, "press": CAST },
        { "frame": 4, "release": CAST },
        assert(31, EXPLAIN_HIT, brute(0), "/amount", ">", json!(0)),
        assert(31, PATCHES, json!({}), "/laid", "==", json!(0)),
        { "frame": 31, "probe": EXPLAIN_HIT, "args": brute(0) },
        { "frame": 31, "probe": PATCHES },
        assert(52, PATCHES, json!({}), "/on", "==", json!([1, 2, 3])),
        assert(52, PATCHES, json!({}), "/live", "==", json!(3)),
        { "frame": 52, "probe": PATCHES },
        { "frame": 52, "probe": EXPLAIN_HIT, "args": brute(1) },
        assert(118, PATCHES, json!({}), "/live", "==", json!(0)),
        assert(118, PATCHES, json!({}), "/laid", "==", json!(3)),
        { "frame": 120, "probe": MONSTER_RARITY, "args": brute(5) },
        { "frame": 120, "probe": MONSTER_RARITY, "args": brute(2) },
        assert(120, MONSTER_RARITY, brute(5), "/rarity", "==", json!("rare")),
        assert(120, MONSTER_RARITY, brute(5), "/affixes/0/id", "==", json!("frost_laced")),
        assert(120, MONSTER_RARITY, brute(5), "/affixes/1/id", "==", json!("frenzied")),
        { "frame": 120, "assert": {
            "probe": MONSTER_RARITY, "args": brute(5), "path": "/life", "op": "~=",
            "value": 1025.0, "tolerance": 0.001
        } },
        { "frame": 121, "action": KILL, "args": brute(5) },
        { "frame": 122, "probe": EXPLAIN_ITEM },
        assert(122, EXPLAIN_ITEM, json!({}), "/found", "==", json!("ground")),
        assert(122, EXPLAIN_ITEM, json!({}), "/level", "==", json!(38)),
        assert(122, EXPLAIN_ITEM, json!({}), "/rarity", "==", json!("rare")),
        assert(122, EXPLAIN_ITEM, json!({}), "/base", "==", json!("ashwood_wand")),
        { "frame": 134, "press": LASH },
        { "frame": 135, "release": LASH },
        { "frame": 140, "probe": EXPLAIN_HIT, "args": brute(0) },
        assert(140, EXPLAIN_HIT, brute(0), "/parts/0/kind", "==", json!("elemental.fire")),
        { "frame": 140, "assert": {
            "probe": EXPLAIN_HIT, "args": brute(0), "path": "/parts/0/range", "op": "~=",
            "value": [4.6, 10.4], "tolerance": 0.001
        } },
        assert(140, EXPLAIN_HIT, brute(0), "/parts/0/origins/1/source", "==", json!(wand))
    ] });
    let script = Script::parse(&script.to_string()).expect("the demo's script parses");
    let report = harness.run_script(&script);
    assert!(report.passed, "{report:#?}");
}
