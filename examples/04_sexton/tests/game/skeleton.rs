//! The walking skeleton: the game's files, the rooms' view and floors, the
//! Sexton's WASD and click-to-move.

use std::path::Path;

use example_04_sexton::features::sexton::MOVE_TO;
use example_04_sexton::features::site::state_of;
use example_04_sexton::features::town::{TOWN, Town, floors_check};
use example_04_sexton::features::trip::{SITE, YARD};
use example_04_sexton::game;
use tungsten::core::assets::manifest::ResolvedManifest;
use tungsten::core::assets::room::RoomRegistry;
use tungsten::core::save::{Saved, Value};
use tungsten::core::{
    ActionMap, Binding, Entity, Floors, MouseButton, Orientation, UserFolder, Vec2,
};
use tungsten::kit::sim::add_delta;
use tungsten::kit::{Health, Navigator, Pickup, Tags};
use tungsten::testing::UiHarness;

use super::{
    at, click_ground, config, harness, player_entity, probe, room, start, stat, step_until,
    to_site, value,
};

/// The Sexton's navigator.
fn navigator(harness: &UiHarness) -> &Navigator {
    let sexton = player_entity(harness);
    harness
        .world()
        .get::<Navigator>(sexton)
        .expect("the Sexton has a navigator")
}

/// Holds `action` for `frames`, then lets go; how far he moved.
fn hold(harness: &mut UiHarness, action: &str, frames: u32) -> Vec2 {
    let from = at(harness);
    harness.harness_mut().press_action(action);
    harness.step(frames);
    harness.harness_mut().release_action(action);
    harness.step(1);
    at(harness) - from
}

#[test]
fn the_manifest_loads_every_data_file() {
    let config = config(UserFolder::Off);
    // Config::load validates the ID; the user folder is named by it.
    assert_eq!(config.game.id.as_deref(), Some("sexton"));
    let actions = ActionMap::load(Path::new("input.json")).expect("input.json loads");
    for action in [
        "move_left",
        "move_right",
        "move_up",
        "move_down",
        "state_pause",
    ] {
        assert!(
            actions.bindings(action).iter().any(|binding| matches!(
                binding,
                Binding::GamepadAxis { .. } | Binding::GamepadButton { .. }
            )),
            "{action} has no gamepad binding"
        );
    }
    assert_eq!(
        actions.bindings(MOVE_TO),
        [Binding::Mouse {
            button: MouseButton::Left
        }]
    );
    let manifest = ResolvedManifest::load(game::MANIFEST).expect("the manifest loads");
    let data = manifest
        .data
        .values()
        .flat_map(|kind| kind.values().map(|entry| &entry.path));
    let files = data
        .chain(manifest.prefabs.values().map(|prefab| &prefab.path))
        .chain(manifest.rooms.values().map(|room| &room.path))
        .chain(manifest.tilesets.values().map(|tileset| &tileset.path))
        .chain(manifest.sprites.values().map(|sprite| &sprite.path));
    let mut count = 0;
    for path in files {
        assert!(path.is_file(), "{} is a file", path.display());
        count += 1;
    }
    assert!(count > 0);
    for (section, id) in [
        (&manifest.rooms.contains_key(TOWN), "room town"),
        (&manifest.rooms.contains_key(SITE), "room site"),
    ] {
        assert!(*section, "the manifest lists {id}");
    }
    for prefab in [
        "sexton",
        "person",
        "bench",
        "lamp",
        "cot",
        "board",
        "engine",
        "chapel",
        "demon",
        "starveling",
        "gleaner",
        "hush",
        "gloam",
        "raider",
        "slug",
        "remains",
        "salvage",
        "graft_drop",
        "slab",
        "district",
        "turned",
        "warden",
        "casks",
        "scrap",
        "seek",
        "stocks",
        "prior",
        "brand",
        "cense_fire",
        "censer",
        "censer_out",
    ] {
        assert!(manifest.prefabs.contains_key(prefab), "prefab {prefab}");
    }
    let kinds: &[(&str, &[&str])] = &[
        ("tags", &["game"]),
        ("body_plans", &["humanoid"]),
        ("calendar", &["parish"]),
        ("parish", &["parish"]),
        (
            "stats",
            &[
                "needs", "engine", "fuels", "body", "district", "grafts", "foes",
            ],
        ),
        (
            "curves",
            &[
                "hunger",
                "tiredness",
                "maimed",
                "limp",
                "dark",
                "starveling_life",
                "gleaner_life",
                "hush_life",
                "gloam_life",
                "raider_life",
                "demon_hit",
                "raider_hit",
            ],
        ),
        ("monster_rarities", &["common", "old", "dire"]),
        ("damage_types", &["harm"]),
        (
            "interactions",
            &[
                "claw_wounds_flesh",
                "shot_wounds_flesh",
                "cut_wounds_flesh",
                "blight_taints",
                "pilfer_takes_supply",
                "hush_takes_faith",
                "gloam_taints",
                "hallow_burns_demons",
                "maw_holds_all",
                "blow_stills",
                "toll_stills",
                "rise_lifts_the_dead",
                "cense_burns_blight",
                "cense_burns_the_turned",
                "cense_burns_the_marked",
                "cense_burns_him",
                "cense_burns_demons",
            ],
        ),
        (
            "abilities",
            &[
                "claw", "pilfer", "hush", "pounce", "bead", "heft", "saw", "gun", "litany",
                "wrack", "scythe", "spade", "mallet", "nails", "scatter", "flare", "hallow",
                "toll", "vigil", "maw", "rising", "veil", "grasp", "sprint",
            ],
        ),
        (
            "acts",
            &[
                "heresy",
                "confronted",
                "abroad",
                "crossed",
                "damage",
                "desecration",
                "left",
                "machine",
                "marks",
                "theft",
                "arrested",
                "comforted",
            ],
        ),
        ("factions", &["lychgate", "stokehold", "hearth"]),
        (
            "edicts",
            &[
                "theft", "damage", "curfew", "pit", "marks", "dead", "gate", "machine",
            ],
        ),
        ("cue_rules", &["skills", "hits", "warnings"]),
        ("loot_tables", &["raider_drops", "demon_drops"]),
        (
            "patterns",
            &["stalk", "lunge", "skirmish", "search", "shamble", "flee"],
        ),
        (
            "effects",
            &[
                "eating",
                "sleeping",
                "glutton",
                "sleepless",
                "hardy",
                "devout",
                "sour",
                "diligent",
                "idle",
                "stamina_regen",
                "sprint",
                "wound",
                "mend",
                "taint",
                "vigil",
                "veiled",
                "stilled",
                "mired",
                "hallowed",
                "mawed",
                "raises",
                "roused",
                "poised",
                "coiled",
                "levelled",
                "hushing",
                "gloamed",
                "hefted",
                "reloading",
                "routed",
                "salvaged",
                "blight",
                "tainted",
                "tainting",
                "absolved",
                "censing",
                "operating",
                "heat_head",
                "heat_torso",
                "heat_arm_right",
                "heat_arm_left",
                "heat_leg_right",
                "heat_leg_left",
                "hot_head",
                "hot_torso",
                "hot_arm_right",
                "hot_arm_left",
                "hot_leg_right",
                "hot_leg_left",
                "held",
            ],
        ),
        (
            "item_bases",
            &[
                "two_lenses",
                "lit_eye",
                "choir_ear",
                "bellows_lung",
                "plated_ribs",
                "cooling_frame",
                "iron_arm",
                "breech_arm",
                "quick_hand",
                "grave_hand",
                "hook_arm",
                "iron_shin",
                "piston_leg",
                "braced_leg",
                "stilt",
                "gone_head",
                "gone_torso",
                "gone_arm",
                "gone_leg",
            ],
        ),
        (
            "affixes",
            &[
                "hardy_gift",
                "hardy_price",
                "glutton_gift",
                "glutton_price",
                "sleepless_gift",
                "sleepless_price",
                "devout_gift",
                "devout_price",
                "sour_gift",
                "sour_price",
                "diligent_gift",
                "diligent_price",
                "idle_gift",
                "idle_price",
                "mill_gift",
                "mill_price",
                "war_gift",
                "war_price",
                "road_gift",
                "road_price",
                "head_make",
                "torso_make",
                "arm_make",
                "leg_make",
            ],
        ),
        ("rarities", &["common", "fine", "rare", "salvaged", "relic"]),
        (
            "uniques",
            &["widows_eye", "martyrs_ribs", "hangmans_arm", "pilgrims_leg"],
        ),
        ("schedules", &["townsfolk"]),
        (
            "minds",
            &["townsfolk", "demon", "raider", "warden", "censer"],
        ),
        (
            "behaviours",
            &[
                "use",
                "sit",
                "greet",
                "maul",
                "pilfer",
                "hush",
                "pounce",
                "harry",
                "rush",
                "rout",
                "take_cover",
                "hunt",
                "confront",
                "beat",
                "arrest",
                "seek",
                "stand",
                "report",
                "cense",
            ],
        ),
        ("storytellers", &["spiral"]),
        (
            "world_cues",
            &["spiral_edict", "spiral_dread", "spiral_spoil"],
        ),
    ];
    // The people's own are built, and `pieces` holds them to their painter.
    let built = ["pieces", "piece_orders"];
    assert!(built.iter().all(|&kind| !manifest.data[kind].is_empty()));
    assert_eq!(
        manifest.data.len(),
        kinds.len() + built.len(),
        "every kind is listed"
    );
    for (kind, ids) in kinds {
        let entries = &manifest.data[*kind];
        assert_eq!(entries.len(), ids.len(), "the `{kind}` entries");
        for id in *ids {
            assert!(entries.contains_key(*id), "the manifest lists {kind} {id}");
        }
    }
    // The game's load ran every kind's check: the harness loads it whole.
    let harness = harness();
    let rooms = harness.world().resource::<RoomRegistry>();
    assert_eq!(rooms.ids().collect::<Vec<_>>(), [SITE, TOWN]);
}

#[test]
fn every_room_is_isometric_and_only_the_town_gives_floors() {
    let mut harness = harness();
    assert_eq!(floors_check(harness.world()), Ok(()));
    // The check finds a room that breaks either rule.
    {
        let world = harness.world_mut();
        let rooms = world.resource::<RoomRegistry>();
        let mut flat = rooms.room(SITE).expect("the site").clone();
        flat.orientation = None;
        let mut floored = rooms.room(SITE).expect("the site").clone();
        floored.floors = rooms.room(TOWN).expect("the town").floors.clone();
        world.insert_room("flat", flat).expect("a room");
        world.insert_room("floored", floored).expect("a room");
        assert_eq!(
            floors_check(world),
            Err("room `flat` is not isometric; room `floored` gives floors".to_owned())
        );
        world.remove_room("flat").expect("the room");
        world.remove_room("floored").expect("the room");
        assert_eq!(floors_check(world), Ok(()));
    }
    // A run's town sets the World's view and its floors table.
    start(&mut harness);
    let world = harness.world();
    assert!(Orientation::of(world).is_isometric());
    let floors = world.resource::<Floors>();
    assert_eq!(floors.base(), ["world"]);
    assert_eq!(floors.levels().collect::<Vec<_>>(), [-1, 1, 2, 3]);
    for (floor, layer) in [
        (-1, "world_b1"),
        (1, "world_1"),
        (2, "world_2"),
        (3, "world_3"),
    ] {
        assert_eq!(floors.copies(floor), Some([layer.to_owned()].as_slice()));
    }
}

#[test]
fn wasd_walks_the_sexton_along_the_ground_diagonal() {
    let mut harness = harness();
    start(&mut harness);
    let start_at = harness.world().resource::<Town>().start;
    assert_eq!(at(&harness), start_at, "a new run stands him on the start");
    // Up the screen is ground (-1, -1)/√2; right is (1, -1)/√2, at his
    // 168 px/s.
    for (action, along) in [
        ("move_up", Vec2::new(-1.0, -1.0)),
        ("move_right", Vec2::new(1.0, -1.0)),
    ] {
        let moved = hold(&mut harness, action, 30);
        let along = along.normalize();
        assert!(
            moved.perp_dot(along).abs() < 0.5,
            "{action} walks along {along}: {moved}"
        );
        assert!(
            (77.0..=87.0).contains(&moved.dot(along)),
            "{action} walks half a second at 168 px/s: {moved}"
        );
    }
    assert_eq!(room(&harness), None, "still in town");
}

#[test]
fn a_click_walks_the_sexton_there_and_wasd_takes_over() {
    let mut harness = harness();
    start(&mut harness);
    let from = at(&harness);
    let goal = from + Vec2::new(96.0, 64.0);
    click_ground(&mut harness, goal);
    assert!(
        navigator(&harness).is_on(),
        "the click turned his navigator on"
    );
    let frames = step_until(&mut harness, 300, "the arrival", |harness| {
        !navigator(harness).is_on()
    });
    let off = at(&harness).distance(goal);
    assert!(off <= 4.0, "{off} px off the click after {frames} frames");
    // A second click sends him off; WASD takes over from the navigator,
    // which goes off and leaves him walking where WASD says.
    click_ground(&mut harness, from);
    harness.step(10);
    assert!(navigator(&harness).is_on());
    let moved = hold(&mut harness, "move_right", 30);
    assert!(
        !navigator(&harness).is_on(),
        "WASD turned the navigator off"
    );
    let along = Vec2::new(1.0, -1.0).normalize();
    assert!(
        moved.perp_dot(along).abs() < 2.5 && moved.dot(along) > 50.0,
        "WASD's way, not the click's: {moved}"
    );
    let still = at(&harness);
    harness.step(30);
    assert_eq!(at(&harness), still, "the click's goal is dropped");
}

/// The script's probes read the run: the `sexton` probe his health, his
/// fuels and the last press that did nothing, the `site` probe the day's
/// site and a live count of what its area holds.
#[test]
fn the_probes_read_the_sortie() {
    let mut harness = harness();
    start(&mut harness);
    let sexton = player_entity(&harness);
    let read = |harness: &UiHarness, name: &str| probe(harness, name, Value::Null);
    let number = |value: &Value| value.as_f64().expect("a number");
    let his = read(&harness, "sexton");
    for fuel in ["supply", "faith", "corruption"] {
        let held = value(&harness, sexton, fuel);
        assert!((number(&his["fuels"][fuel]) - held).abs() < 1e-9, "{fuel}");
    }
    let flesh = f64::from(stat(&harness, "stamina"));
    assert!((number(&his["fuels"]["stamina"]) - flesh).abs() < 1e-9);
    let health = harness.world().get::<Health>(sexton).expect("his health");
    assert_eq!(number(&his["health"]), f64::from(health.current()));
    assert_eq!(his["carrying"], Value::from(false));
    assert!(his["refused"].is_null(), "{}", his["refused"]);
    let site = read(&harness, "site");
    assert!(site["room"].is_null() && site["day"].is_null() && site["state"].is_null());
    assert_eq!(
        (number(&site["foes"]), number(&site["remains"])),
        (0.0, 0.0)
    );

    // A press of the gun at no supply: what refused, and why.
    assert!(add_delta(harness.world_mut(), sexton, "supply", -6.0));
    let ahead = at(&harness) + Vec2::new(64.0, 0.0);
    let view = probe(
        &harness,
        "view",
        Value::from_iter([("at", vec![ahead.x, ahead.y])]),
    );
    let axis = |i: usize| number(&view["screen"][i]) as f32;
    harness.harness_mut().set_cursor(axis(0), axis(1));
    harness.harness_mut().press_action("skill_gun");
    harness.step(1);
    harness.harness_mut().release_action("skill_gun");
    harness.step(1);
    let refused = &read(&harness, "sexton")["refused"];
    assert_eq!(refused["what"].as_str(), Some("gun"));
    assert_eq!(refused["why"].as_str(), Some("no_cost"));

    // At the site: its day, its state, and what lives in its area.
    assert!(add_delta(harness.world_mut(), sexton, "supply", 6.0));
    to_site(&mut harness);
    let site = read(&harness, "site");
    let world = harness.world();
    let rooms = world.resource::<RoomRegistry>();
    let state = state_of(rooms.generation(YARD).expect("the site").seed);
    assert_eq!(site["room"].as_str(), Some(YARD));
    assert_eq!(number(&site["day"]), 1.0);
    assert_eq!(number(&site["state"]["threat"]), f64::from(state.threat));
    assert_eq!(site["state"]["raiders"], Value::from(state.raiders));
    assert_eq!(site["state"]["second"], Value::from(state.second));
    let own = |entity: Entity| {
        let saved = world.get::<Saved>(entity);
        saved.is_some_and(|saved| saved.area() == Some(YARD))
    };
    let tagged = |tag: &str| {
        let all = world.query::<(Entity, &Tags)>();
        all.filter(|(entity, tags)| tags.has(tag) && own(*entity))
            .count() as f64
    };
    let pickups = world.query::<(Entity, &Pickup)>();
    let pickups = pickups.filter(|(entity, _)| own(*entity)).count() as f64;
    let [starvelings, raiders, bodies] = state.counts();
    assert_eq!(number(&site["foes"]), tagged("team.foe"));
    assert_eq!(tagged("team.foe"), (starvelings + raiders) as f64);
    assert_eq!(number(&site["remains"]), tagged("remains"));
    assert_eq!(tagged("remains"), bodies as f64);
    assert_eq!(number(&site["salvage"]), pickups);
    assert!(pickups >= 1.0, "a cache at the least");
    assert_eq!(read(&harness, "sexton")["room"].as_str(), Some(YARD));
}
