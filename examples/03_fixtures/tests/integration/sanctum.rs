//! The `sanctum` scene on the headless harness (redo 8.7's first plan,
//! §2.10): the fixtures' manifest loads beside the kit and the build, the
//! scene's data passes every kind's load check, the magus holds §9.1's
//! build, its hooks refund, allocate, link and unlink and explain the
//! volley's speed and a support's inertness, a cast's hit on a chilled
//! dummy lists its cold part, and the demo's script passes headless.

use std::path::PathBuf;

use example_03_fixtures::sanctum::{
    self, ALLOCATE, CAST, EXPLAIN_HIT, EXPLAIN_STAT, LINK, REFUND, SanctumScene, UNLINK,
};
use serde_json::{Value, json};
use tungsten::App;
use tungsten::core::Config;
use tungsten::core::script::{Script, ScriptHooks};
use tungsten::kit::Abilities;
use tungsten::kit::build::Passives;
use tungsten::testing::Harness;

/// The scene on the harness: configured as `run` does, the fixtures'
/// manifest loaded, the magus and the dummies set up.
fn rig() -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    sanctum::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest loads beside the kit");
    sanctum::setup(harness.world_mut());
    harness.step(1);
    harness
}

fn scene(harness: &Harness) -> SanctumScene {
    harness.world().resource::<SanctumScene>().clone()
}

fn act(harness: &mut Harness, action: &str, args: Value) -> Result<(), String> {
    ScriptHooks::call_action(harness.world_mut(), action, &args)
}

fn probe(harness: &Harness, name: &str, args: Value) -> Value {
    ScriptHooks::read_probe(harness.world(), name, &args).expect("the probe")
}

/// The volley's projectile speed as `explain_stat` reads it.
fn speed(harness: &Harness) -> f64 {
    probe(
        harness,
        EXPLAIN_STAT,
        json!({ "stat": "projectile_speed", "skill": "cinder_volley" }),
    )["value"]
        .as_f64()
        .expect("a value")
}

/// The magus holds §9.1's build from the scene's data: nine nodes, the
/// volley's three supports and the strike's one, and four dummies.
#[test]
fn the_sanctum_loads_and_the_magus_holds_its_build() {
    let harness = rig();
    let scene = scene(&harness);
    let world = harness.world();
    assert_eq!(
        world
            .get::<Passives>(scene.magus)
            .unwrap()
            .allocated()
            .len(),
        9
    );
    let abilities = world.get::<Abilities>(scene.magus).unwrap();
    assert_eq!(
        abilities.links("cinder_volley").collect::<Vec<_>>(),
        ["threefold", "ricochet", "rimecraft"]
    );
    assert_eq!(abilities.links("strike").collect::<Vec<_>>(), ["brutal"]);
    assert_eq!(scene.dummies.len(), sanctum::DUMMIES);
    let why = probe(
        &harness,
        EXPLAIN_STAT,
        json!({ "stat": "projectile_speed", "skill": "cinder_volley" }),
    );
    assert!(
        (why["value"].as_f64().unwrap() - 690.0).abs() < 1e-3,
        "{why}"
    );
    assert_eq!(why["base"], json!(600.0), "{why}");
}

/// Refunding `fletcher` takes the volley from 690 to 600 px/s and
/// allocating it back returns it; a refund that would strand a node and a
/// second allocation are refused, each naming why.
#[test]
fn refund_and_allocate_move_the_volley_speed() {
    let mut harness = rig();
    let stranded = act(&mut harness, REFUND, json!({ "node": "marksman" })).unwrap_err();
    assert!(stranded.contains("Disconnects"), "{stranded}");
    act(&mut harness, REFUND, json!({ "node": "fletcher" })).unwrap();
    assert!((speed(&harness) - 600.0).abs() < 1e-3);
    act(&mut harness, ALLOCATE, json!({ "node": "fletcher" })).unwrap();
    assert!((speed(&harness) - 690.0).abs() < 1e-3);
    let twice = act(&mut harness, ALLOCATE, json!({ "node": "fletcher" })).unwrap_err();
    assert!(twice.contains("Allocated"), "{twice}");
}

/// `brutal`, melee-only, linked to the volley is inert by its filter and
/// named in the listing, while the strike applies it; a second link, a
/// link to a skill the magus lacks, a probe of one and an unlink of nothing
/// are refused.
#[test]
fn brutal_is_inert_on_the_volley_and_applied_on_the_strike() {
    let mut harness = rig();
    let link = json!({ "skill": "cinder_volley", "support": "brutal" });
    act(&mut harness, LINK, link.clone()).unwrap();
    assert!(act(&mut harness, LINK, link.clone()).is_err());
    let typo = act(
        &mut harness,
        LINK,
        json!({ "skill": "cinder_voley", "support": "brutal" }),
    )
    .unwrap_err();
    assert!(typo.contains("no skill `cinder_voley`"), "{typo}");
    let typo = ScriptHooks::read_probe(
        harness.world(),
        EXPLAIN_STAT,
        &json!({ "stat": "damage", "skill": "strik" }),
    )
    .unwrap_err();
    assert!(typo.contains("no skill `strik`"), "{typo}");
    let why = probe(
        &harness,
        EXPLAIN_STAT,
        json!({ "stat": "damage", "skill": "cinder_volley" }),
    );
    assert_eq!(
        why["supports"][3],
        json!({ "id": "brutal", "applied": false, "reason": "filter, skill.melee" }),
        "{why}"
    );
    assert!(
        why["listing"]
            .as_array()
            .unwrap()
            .contains(&json!("  support brutal inert: filter, skill.melee")),
        "{why}"
    );
    let strike = probe(
        &harness,
        EXPLAIN_STAT,
        json!({ "stat": "damage", "skill": "strike" }),
    );
    assert_eq!(
        strike["supports"][0],
        json!({ "id": "brutal", "applied": true, "reason": null }),
        "{strike}"
    );
    act(&mut harness, UNLINK, link.clone()).unwrap();
    assert!(act(&mut harness, UNLINK, link).is_err());
    let after = probe(
        &harness,
        EXPLAIN_STAT,
        json!({ "stat": "damage", "skill": "cinder_volley" }),
    );
    assert_eq!(after["supports"].as_array().unwrap().len(), 3, "{after}");
}

/// Space casts the volley: its embers hit the first chilled dummy, whose
/// latest hit lists the cold part rimecraft converts.
#[test]
fn a_cast_hits_a_chilled_dummy_and_lists_its_cold_part() {
    let mut harness = rig();
    assert_eq!(probe(&harness, EXPLAIN_HIT, json!({})), Value::Null);
    harness.tap_action(CAST);
    let mut hit = Value::Null;
    for _ in 0..120 {
        harness.step(1);
        hit = probe(&harness, EXPLAIN_HIT, json!({}));
        if !hit.is_null() {
            break;
        }
    }
    assert!(
        hit["amount"].as_f64().is_some_and(|amount| amount > 0.0),
        "{hit}"
    );
    let listing = hit["listing"].as_array().unwrap();
    assert!(
        listing
            .iter()
            .any(|line| line.as_str().unwrap().contains("elemental.cold")),
        "{hit}"
    );
}

/// The demo's steps, its captures left out: the volley at 690, `fletcher`
/// refunded to 600 and allocated back, `brutal` inert on it, and a hit
/// listed.
#[test]
fn the_demo_script_passes_headless() {
    let mut harness = rig();
    let speed = |frame: u32, value: f64| {
        json!({ "frame": frame, "assert": {
            "probe": EXPLAIN_STAT,
            "args": { "stat": "projectile_speed", "skill": "cinder_volley" },
            "path": "/value", "op": "~=", "value": value, "tolerance": 0.01
        } })
    };
    let script = json!({ "version": 1, "frames": 90, "steps": [
        speed(2, 690.0),
        { "frame": 3, "press": CAST },
        { "frame": 4, "release": CAST },
        { "frame": 60, "assert": { "probe": EXPLAIN_HIT, "path": "/amount", "op": ">", "value": 0 } },
        { "frame": 61, "action": REFUND, "args": { "node": "fletcher" } },
        speed(62, 600.0),
        { "frame": 63, "action": ALLOCATE, "args": { "node": "fletcher" } },
        speed(64, 690.0),
        { "frame": 65, "action": LINK, "args": { "skill": "cinder_volley", "support": "brutal" } },
        { "frame": 66, "assert": {
            "probe": EXPLAIN_STAT, "args": { "stat": "damage", "skill": "cinder_volley" },
            "path": "/supports/3/reason", "op": "==", "value": "filter, skill.melee"
        } },
        { "frame": 70, "probe": EXPLAIN_HIT }
    ] });
    let script = Script::parse(&script.to_string()).expect("the demo's script parses");
    let report = harness.run_script(&script);
    assert!(report.passed, "{report:#?}");
}
