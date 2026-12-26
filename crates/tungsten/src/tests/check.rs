//! `tungsten check`'s content stage over seeded files (M70).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use serde::Deserialize;
use tungsten_core::ui::{UiBindings, UiScreenRegistry, UiValue};
use tungsten_core::{AssetRegistry, Config, MissingAsset, World};

use super::*;
use crate::App;
use crate::plugins::DefaultPlugins;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A temp folder of its own, removed on drop.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("tungsten_check_{}_{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir.canonicalize().unwrap())
    }

    fn write(&self, rel: &str, contents: &str) -> PathBuf {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, contents).unwrap();
        path
    }

    fn png(&self, rel: &str, size: u32) -> PathBuf {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        image::RgbaImage::new(size, size).save(&path).unwrap();
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A test component with no asset check.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Probe {
    #[serde(default)]
    #[allow(dead_code)]
    strength: f32,
}

/// A data kind that names a prefab.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Loot {
    prefab: String,
}

fn title(_: &World) -> String {
    "Game".to_owned()
}

fn on(_: &World) -> UiValue {
    UiValue::Bool(true)
}

/// A World as a game's `main` builds it: the default and kit plugins, a
/// test component, a data kind naming prefabs, and a screen's text and
/// value bindings.
fn game_world() -> App {
    let mut app = App::with_plugins(Config::default(), DefaultPlugins::set())
        .expect("App::with_plugins failed");
    #[cfg(feature = "kit")]
    app.add_plugins(crate::kit::KitPlugins::set());
    let world = app.world_mut();
    world.register_component::<Probe>("probe");
    world.register_data_kind_with_assets::<Loot>("drops", |loot, world| {
        world.check_prefab_id("prefab", &loot.prefab)
    });
    UiBindings::of(world).text("title", title).value("on", on);
    app
}

/// `text` as a JSON string, so a Windows path's `\` survives the parse.
fn json_string(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

fn tmj(sprite: &str) -> String {
    format!(
        r#"{{
            "tilewidth": 16, "tileheight": 16, "width": 1, "height": 1,
            "tilesets": [{{"firstgid": 1, "tiles": [
                {{"id": 0, "properties": [{{"name": "sprite_id", "value": "{sprite}"}}]}}
            ]}}],
            "layers": [{{"type": "tilelayer", "name": "bg", "data": [1]}}]
        }}"#
    )
}

fn particle(mesh: &str) -> String {
    format!(
        r#"{{
            "sprite": "hero", "render": {{"kind": "mesh", "mesh": "{mesh}"}},
            "max_alive": 10, "seed": 1, "blend": "alpha",
            "emission": {{"kind": "continuous", "rate_hz": 10.0}},
            "lifetime": {{"min": 0.5, "max": 1.0}},
            "initial_velocity": {{"kind": "radial", "speed": {{"min": 10.0, "max": 20.0}}}},
            "gravity": [0.0, 0.0], "drag_per_sec": 0.0,
            "angular_velocity": {{"min": 0.0, "max": 0.0}},
            "start_scale": {{"min": 1.0, "max": 1.0}},
            "scale_over_life": [[0.0, 1.0], [1.0, 1.0]],
            "color_over_life": [[0.0, [1.0, 1.0, 1.0, 1.0]], [1.0, [1.0, 1.0, 1.0, 1.0]]],
            "alpha_over_life": [[0.0, 1.0], [1.0, 1.0]],
            "tint": [1.0, 1.0, 1.0, 1.0]
        }}"#
    )
}

/// Two roots in `game` and the files they name, with each of twenty errors
/// seeded when `broken`; `outside` holds a sprite outside the game's
/// folder. Returns the roots.
fn seed(game: &Folder, outside: &Folder, broken: bool) -> Vec<PathBuf> {
    let far = outside.png("outside.png", 16);
    game.png("assets/sprites/hero.png", 16);
    game.png("assets/sprites/lit.png", 16);
    game.png("assets/sprites/lit_n.png", if broken { 8 } else { 16 });
    game.png("levels/bonus.png", 16);
    let extra_sprites = if broken {
        format!(
            r#", "gone": {{"path": "sprites/gone.png"}}, "far": {{"path": {}}}"#,
            json_string(&far.display().to_string())
        )
    } else {
        String::new()
    };
    let root = game.write(
        "assets/manifest.json",
        &format!(
            r#"{{
                "sprites": {{
                    "hero": {{"path": "sprites/hero.png"}},
                    "lit": {{"path": "sprites/lit.png", "normal_map": "sprites/lit_n.png"}}
                    {extra_sprites}
                }},
                "animations": {{"walk": {{"path": "anim/walk.json"}}}},
                "ui_themes": {{"main": {{"path": "ui/theme.json"}}}},
                "ui_screens": {{
                    "menu": {{"path": "ui/screens/menu.json"}},
                    "typo": {{"path": "ui/screens/typo.json"}},
                    "hud": {{"path": "ui/screens/hud.json"}}
                }},
                "tilemaps": {{"level": {{"path": "maps/level.tmj"}}}},
                "particle_meshes": {{"tri": {{"vertices": [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], "indices": [0, 1, 2]}}}},
                "particles": {{"spark": {{"path": "particles/spark.json"}}}},
                "prefabs": {{
                    "broken": {{"path": "prefabs/broken.json"}},
                    "ghost": {{"path": "prefabs/ghost.json"}}
                }},
                "data": {{"drops": {{
                    "a": {{"path": "data/drop_a.json"}},
                    "b": {{"path": "data/drop_b.json"}}
                }}}}
            }}"#
        ),
    );
    let second = game.write(
        "levels/manifest.json",
        if broken {
            r#"{"sprites": {"hero": {"path": "bonus.png"}}}"#
        } else {
            r#"{"sprites": {"bonus": {"path": "bonus.png"}}}"#
        },
    );
    let pick = |bad: &'static str, good: &'static str| if broken { bad } else { good };
    game.write(
        "assets/anim/walk.json",
        &format!(
            r#"{{"looping": true, "frames": [{{"sprite": "{}", "duration_ms": 100}}]}}"#,
            pick("ghost", "hero")
        ),
    );
    game.write(
        "assets/ui/theme.json",
        &format!(
            r#"{{"tokens": {{"fonts": {{"body": "engine_mono", "heading": "engine_mono", "mono": "{}"}}}}}}"#,
            pick("ghost", "engine_mono")
        ),
    );
    // A screen's unknown style and binding, a binding of the wrong kind, a
    // push to nothing and one to a file a data screen refuses; another
    // screen's misspelt field.
    let menu = format!(
        r#"{{"version": 1, "root": {{"kind": "screen", "width": "menu_width", "children": [
            {{"kind": "display", "style": "{}", "bind": {{"text": "{}"}}}},
            {{"kind": "toggle_row", "caption": "On", "bind": {{"value": "{}"}}}},
            {{"kind": "button", "text": "Go", "on": {{"push": "{}"}}}},
            {{"kind": "button", "text": "Back", "on": {{"push": "{}"}}}}
        ]}}}}"#,
        pick("loud", "heading"),
        pick("ttle", "title"),
        pick("title", "on"),
        pick("nowhere", "typo"),
        pick("hud", "menu"),
    );
    game.write("assets/ui/screens/menu.json", &menu);
    game.write(
        "assets/ui/screens/typo.json",
        &format!(
            r#"{{"version": 1, "root": {{"kind": "screen", "width": 1, "{}": []}}}}"#,
            pick("childern", "children")
        ),
    );
    game.write(
        "assets/ui/screens/hud.json",
        r#"{"version": 1, "root": {"kind": "root", "layer": "game"}}"#,
    );
    game.write("assets/maps/level.tmj", &tmj(pick("ghost", "hero")));
    game.write(
        "assets/particles/spark.json",
        &particle(pick("ghost_mesh", "tri")),
    );
    game.write(
        "assets/prefabs/broken.json",
        pick(
            r#"{"components": {"no_such_component": {}}}"#,
            r#"{"components": {"probe": {"strength": 1.0}}}"#,
        ),
    );
    game.write(
        "assets/prefabs/ghost.json",
        &format!(
            r#"{{"sprite": {{"asset_id": "{}"}}}}"#,
            pick("ghost", "hero")
        ),
    );
    game.write(
        "assets/data/drop_a.json",
        &format!(r#"{{"prefab": "{}"}}"#, pick("nope", "ghost")),
    );
    // Names the prefab that fails its check, which stays in place.
    game.write("assets/data/drop_b.json", r#"{"prefab": "broken"}"#);
    game.write(
        "assets/scenes/far.json",
        &format!(
            r#"{{"entities": [{{"transform": {{"position": [{}, 0.0]}}, "sprite": {{"asset_id": "hero"}}}}]}}"#,
            pick("1e30", "0.0")
        ),
    );
    game.write(
        "assets/scenes/typo.json",
        pick(r#"{"entites": []}"#, r#"{"entities": []}"#),
    );
    game.write("assets/notes.json", pick("not json", "{}"));
    // A hidden folder is skipped.
    game.write("assets/.cache/junk.json", "not json either");
    vec![root, second]
}

fn files(errors: &[CheckError]) -> Vec<String> {
    let mut files: Vec<String> = errors
        .iter()
        .map(|error| error.file.display().to_string())
        .collect();
    files.sort();
    files
}

#[test]
fn every_seeded_error_is_reported_with_its_file() {
    let game = Folder::new();
    let outside = Folder::new();
    let roots = seed(&game, &outside, true);
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &roots, &game.0);
    let report: Vec<String> = errors
        .iter()
        .map(|e| format!("{}: {}", e.file.display(), e.message))
        .collect();
    assert_eq!(errors.len(), 20, "{report:#?}");
    assert_eq!(
        files(&errors),
        [
            "assets/anim/walk.json",
            "assets/data/drop_a.json",
            "assets/manifest.json",
            "assets/manifest.json",
            "assets/maps/level.tmj",
            "assets/notes.json",
            "assets/particles/spark.json",
            "assets/prefabs/broken.json",
            "assets/prefabs/ghost.json",
            "assets/scenes/far.json",
            "assets/scenes/typo.json",
            "assets/sprites/lit_n.png",
            "assets/ui/screens/menu.json",
            "assets/ui/screens/menu.json",
            "assets/ui/screens/menu.json",
            "assets/ui/screens/menu.json",
            "assets/ui/screens/menu.json",
            "assets/ui/screens/typo.json",
            "assets/ui/theme.json",
            "levels/manifest.json",
        ],
        "{report:#?}"
    );
    // Paths inside messages are relative too, but for the one outside.
    let game_dir = game.0.display().to_string();
    for error in &errors {
        assert!(
            !error.message.contains(&game_dir) || error.message.contains("outside"),
            "{}",
            error.message
        );
    }
    let message = |file: &str| {
        errors
            .iter()
            .find(|e| e.file == Path::new(file))
            .map(|e| e.message.clone())
            .unwrap()
    };
    assert!(
        message("assets/notes.json").starts_with("listed in no manifest, so loaded as a scene")
    );
    assert!(message("assets/data/drop_a.json").contains("unknown prefab `nope`"));
    assert!(message("assets/sprites/lit_n.png").contains("normal_map dimensions"));
    assert!(message("levels/manifest.json").contains("duplicate asset ID 'hero'"));
    assert!(message("assets/prefabs/ghost.json").contains("unknown sprite ID 'ghost'"));
    assert!(
        message("assets/ui/screens/typo.json")
            .starts_with("ui screen 'typo': root.childern: unknown field `childern`"),
        "{report:#?}"
    );
    let screen: Vec<&str> = errors
        .iter()
        .filter(|e| e.file == Path::new("assets/ui/screens/menu.json"))
        .map(|e| e.message.as_str())
        .collect();
    assert_eq!(
        screen,
        [
            "ui screen 'menu': root.children[0].style: no text style 'loud'",
            "ui screen 'menu': root.children[0].bind.text: no text binding 'ttle'",
            "ui screen 'menu': root.children[1].bind.value: no value binding 'title'",
            "ui screen 'menu': root.children[2].on.push: no screen to push 'nowhere'",
            "ui screen 'menu': root.children[3].on.push: screen 'hud' is a file a data screen refuses: its root is not modal on the popup layer",
        ]
    );
    // No root is loaded as a scene, and the hidden folder is skipped.
    assert!(
        !errors
            .iter()
            .any(|e| e.message.contains("loaded as a scene") && e.file.ends_with("manifest.json"))
    );
    assert!(!errors.iter().any(|e| e.file.starts_with("assets/.cache")));
}

#[test]
fn the_same_files_with_every_error_fixed_report_none() {
    let game = Folder::new();
    let outside = Folder::new();
    let roots = seed(&game, &outside, false);
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &roots, &game.0);
    assert!(errors.is_empty(), "{errors:#?}");
    let world = app.world_mut();
    assert_eq!(
        world.resource::<UiScreenRegistry>().ids(),
        ["hud", "menu", "typo"]
    );
    assert!(
        world
            .resource::<AssetRegistry>()
            .get_sprite("bonus")
            .is_some()
    );
}

/// A component whose value names a sprite, checked in `AssetRegistry`.
#[derive(Debug, Deserialize)]
struct Badge {
    sprite: String,
}

#[test]
fn a_games_asset_check_finds_the_manifest_sprites() {
    let game = Folder::new();
    game.png("assets/hero.png", 16);
    game.write(
        "assets/good.json",
        r#"{"components": {"badge": {"sprite": "hero"}}}"#,
    );
    game.write(
        "assets/bad.json",
        r#"{"components": {"badge": {"sprite": "nobody"}}}"#,
    );
    let root = game.write(
        "assets/manifest.json",
        r#"{"sprites": {"hero": {"path": "hero.png"}},
            "prefabs": {"good": {"path": "good.json"}, "bad": {"path": "bad.json"}}}"#,
    );
    let mut app = App::with_plugins(Config::default(), DefaultPlugins::set()).unwrap();
    app.world_mut().register_component_with_assets(
        "badge",
        |badge: &Badge, world: &World| {
            let found = world
                .get_resource::<AssetRegistry>()
                .is_some_and(|sprites| sprites.get_sprite(&badge.sprite).is_some());
            if found {
                Ok(())
            } else {
                Err(MissingAsset::new("sprite", "sprite", &badge.sprite))
            }
        },
        |badge: Badge, _: &tungsten_core::SpawnContext<'_>| (badge,),
    );
    let errors = check_files(app.world_mut(), &[root], &game.0);
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert_eq!(errors[0].file, Path::new("assets/bad.json"));
    assert!(
        errors[0].message.contains("nobody"),
        "{}",
        errors[0].message
    );
}

#[test]
fn check_reports_a_bad_boot_hold() {
    let game = Folder::new();
    let root = game.write("assets/manifest.json", r#"{"boot": {"hold": -1}}"#);
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &[root], &game.0);
    let report: Vec<String> = errors
        .iter()
        .map(|e| format!("{}: {}", e.file.display(), e.message))
        .collect();
    assert_eq!(
        report,
        ["assets/manifest.json: boot.hold must be finite and at least 0 (got -1)"]
    );
}

#[test]
fn check_reports_a_sheet_whose_frame_does_not_fit() {
    let game = Folder::new();
    game.png("assets/walk.png", 32);
    game.png("assets/walk_n.png", 16);
    let root = game.write(
        "assets/manifest.json",
        r#"{"sheets": {
            "walk": {"path": "walk.png", "frame": [16, 16]},
            "lit": {"path": "walk.png", "frame": [16, 16], "count": 2, "normal_map": "walk_n.png"},
            "wide": {"path": "walk.png", "frame": [48, 16]}
        }}"#,
    );
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &[root], &game.0);
    let report: Vec<String> = errors
        .iter()
        .map(|e| format!("{}: {}", e.file.display(), e.message))
        .collect();
    assert_eq!(errors.len(), 2, "{report:#?}");
    assert!(
        report
            .iter()
            .any(|line| line.starts_with("assets/manifest.json: ")
                && line.contains("sheet 'wide' is invalid")
                && line.contains("larger than its image (32x32)")),
        "{report:#?}"
    );
    // The sheet's normal map is cut as the image is, so it must match it.
    assert!(
        report
            .iter()
            .any(|line| line.starts_with("assets/walk_n.png: ") && line.contains("normal_map")),
        "{report:#?}"
    );
    // Each frame that fits registers at its cell's size.
    let sprites = app.world_mut().resource::<AssetRegistry>();
    for n in 0..4 {
        let frame = sprites.get_sprite(&format!("walk_{n}")).expect("a frame");
        assert_eq!((frame.width, frame.height), (16, 16));
        assert_eq!(frame.rect, Some([n % 2 * 16, n / 2 * 16, 16, 16]));
    }
    assert!(sprites.get_sprite("wide_0").is_none());
}

#[test]
fn a_prefab_naming_engine_white_passes_the_check() {
    let game = Folder::new();
    game.write(
        "assets/prefabs/dot.json",
        r#"{"sprite": {"asset_id": "engine_white"}}"#,
    );
    let root = game.write(
        "assets/manifest.json",
        r#"{"prefabs": {"dot": {"path": "prefabs/dot.json"}}}"#,
    );
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &[root], &game.0);
    assert!(
        errors.is_empty(),
        "a prefab naming the reserved engine_white, which every load registers: {errors:#?}"
    );
    let white = app
        .world()
        .resource::<AssetRegistry>()
        .get_sprite(crate::asset_loader::ENGINE_WHITE)
        .map(|sprite| (sprite.width, sprite.height, sprite.alpha));
    assert_eq!(
        white,
        Some((1, 1, tungsten_core::SpriteAlpha::Opaque)),
        "the check registers engine_white's 1x1 opaque texel as a load does"
    );
}

#[test]
fn check_reports_a_reserved_sprite_and_material() {
    let game = Folder::new();
    game.write(
        "assets/tint.wgsl",
        "@fragment fn fs_main() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
    );
    game.png("assets/dot.png", 2);
    let root = game.write(
        "assets/manifest.json",
        r#"{"shaders": {"tint": {"path": "tint.wgsl"}},
            "materials": {"engine_glow": {"shader": "tint"}},
            "sprites": {"engine_white": {"path": "dot.png"}}}"#,
    );
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &[root], &game.0);
    let report: Vec<String> = errors
        .iter()
        .map(|e| format!("{}: {}", e.file.display(), e.message))
        .collect();
    for wanted in [
        "assets/manifest.json: material 'engine_glow' is reserved by the engine; rename it",
        "assets/dot.png: sprite 'engine_white' is reserved by the engine; rename it",
    ] {
        assert!(
            report.iter().any(|line| line == wanted),
            "a manifest declaring a name every load refuses: no `{wanted}` in {report:#?}"
        );
    }
}

#[test]
fn a_prefab_variant_naming_no_sprite_is_a_check_error() {
    let game = Folder::new();
    game.png("assets/sprites/crate.png", 16);
    game.png("assets/sprites/crate_b.png", 16);
    game.write(
        "assets/prefabs/crate.json",
        r#"{ "sprite": { "asset_id": "crate", "variants": ["crate_b", "crate_bb"] }, "scale": [2, 2] }"#,
    );
    game.write(
        "assets/prefabs/box.json",
        r#"{ "sprite": { "asset_id": "crate", "variants": ["crate_b"] } }"#,
    );
    let root = game.write(
        "assets/manifest.json",
        r#"{ "sprites": { "crate": { "path": "sprites/crate.png" }, "crate_b": { "path": "sprites/crate_b.png" } },
             "prefabs": { "crate": { "path": "prefabs/crate.json" }, "box": { "path": "prefabs/box.json" } } }"#,
    );
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &[root], &game.0);
    let report: Vec<String> = errors
        .iter()
        .map(|e| format!("{}: {}", e.file.display(), e.message))
        .collect();
    assert_eq!(
        report,
        [
            "assets/prefabs/crate.json: Failed to load prefab 'crate': invalid prefab 'assets/prefabs/crate.json': sprite.variants[1]: unknown sprite ID `crate_bb`; did you mean `crate_b`?"
        ],
        "the known variant and the scale pass"
    );
}

#[test]
fn check_reports_a_post_effect_whose_shader_is_missing() {
    let game = Folder::new();
    game.write("assets/shaders/heat.wgsl", "");
    let root = game.write(
        "assets/manifest.json",
        r#"{
            "shaders": {"heat": {"path": "shaders/heat.wgsl"}},
            "post_effects": {"heat": {"shader": "heat"}, "smoke": {"shader": "smoke"}}
        }"#,
    );
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &[root], &game.0);
    let report: Vec<String> = errors
        .iter()
        .map(|e| format!("{}: {}", e.file.display(), e.message))
        .collect();
    assert_eq!(
        report,
        ["assets/manifest.json: post effect 'smoke' references unknown shader 'smoke'"]
    );
    // The effects are in the registry a game's code reads, as a load
    // leaves them.
    let effects = app
        .world_mut()
        .resource::<tungsten_core::assets::PostEffectRegistry>();
    assert!(effects.pass("heat").is_some());
}

#[cfg(feature = "kit")]
#[test]
fn a_broken_item_base_or_affix_fails_the_check_with_its_field_path() {
    let rod = serde_json::json!({
        "name": "Rod", "icon": "rod", "tags": ["item.rod"], "slot": "main_hand",
        "implicit": [{ "stat": "damage", "modifier": { "pct": 0.1 } }],
        "weapon": { "damage": { "damage.fire": [1, 2] }, "use_time": 1 }
    });
    let bright = serde_json::json!({
        "kind": "prefix", "group": "bright", "weights": [{ "tag": "item.rod", "weight": 10 }],
        "tiers": [{ "level": 1, "weight": 1, "values": [[1, 3]] }],
        "lines": [{ "stat": "damage", "modifier": { "add": { "value": 0 } } }]
    });
    let edited = |good: &serde_json::Value, edit: &dyn Fn(&mut serde_json::Value)| {
        let mut value = good.clone();
        edit(&mut value);
        value
    };
    let cases = [
        (rod.clone(), bright.clone(), None),
        (
            edited(&rod, &|v| v["icon"] = "wand".into()),
            bright.clone(),
            Some(("rod", "field `icon`: unknown sprite `wand`")),
        ),
        (
            edited(&rod, &|v| v["tags"][0] = "item.staff".into()),
            bright.clone(),
            Some(("rod", "field `tags.0`: unknown tag `item.staff`")),
        ),
        (
            edited(&rod, &|v| v["implicit"][0]["stat"] = "glow".into()),
            bright.clone(),
            Some(("rod", "field `implicit.0.stat`: unknown stat `glow`")),
        ),
        (
            edited(&rod, &|v| {
                v["weapon"]["damage"] = serde_json::json!({ "damage.cold": [1, 2] });
            }),
            bright.clone(),
            Some((
                "rod",
                "field `weapon.damage.damage.cold`: unknown damage type `damage.cold`",
            )),
        ),
        (
            edited(&rod, &|v| {
                v.as_object_mut().unwrap().remove("weapon");
                v["implicit"][0]["local"] = true.into();
            }),
            bright.clone(),
            Some((
                "rod",
                "implicit.0: a local line folds into a `weapon` block",
            )),
        ),
        (
            edited(&rod, &|v| v["stack"] = 5.into()),
            bright.clone(),
            Some((
                "rod",
                "stack: an item worn or with a weapon block stacks to 1",
            )),
        ),
        (
            rod.clone(),
            edited(&bright, &|v| {
                v["tiers"] = serde_json::json!([
                    { "level": 5, "weight": 1, "values": [[1, 3]] },
                    { "level": 1, "weight": 1, "values": [[4, 6]] }
                ]);
            }),
            Some(("bright", "tiers.1.level: 1 after 5; tiers ascend by level")),
        ),
        (
            rod.clone(),
            edited(&bright, &|v| v["weights"][0]["tag"] = "item.staff".into()),
            Some(("bright", "field `weights.0.tag`: unknown tag `item.staff`")),
        ),
        (
            rod.clone(),
            edited(&bright, &|v| {
                v["lines"][0]["modifier"]["add"]["value"] = 1.into();
            }),
            Some((
                "bright",
                "lines.0: reads rolled value 1, past the 1 every tier rolls",
            )),
        ),
    ];
    for (base, affix, expected) in cases {
        let game = Folder::new();
        game.png("assets/sprites/rod.png", 16);
        game.write("assets/data/tags.json", r#"["item.rod", "damage.fire"]"#);
        game.write("assets/data/types.json", r#"{ "damage.fire": {} }"#);
        game.write("assets/data/rod.json", &base.to_string());
        game.write("assets/data/bright.json", &affix.to_string());
        let root = game.write(
            "assets/manifest.json",
            r#"{ "sprites": { "rod": { "path": "sprites/rod.png" } },
                 "data": { "tags": { "game": { "path": "data/tags.json" } },
                           "damage_types": { "fire": { "path": "data/types.json" } },
                           "item_bases": { "rod": { "path": "data/rod.json" } },
                           "affixes": { "bright": { "path": "data/bright.json" } } } }"#,
        );
        let mut app = game_world();
        let errors = check_files(app.world_mut(), &[root], &game.0);
        match expected {
            None => assert!(errors.is_empty(), "{errors:#?}"),
            Some((file, message)) => {
                assert_eq!(errors.len(), 1, "{message}: {errors:#?}");
                assert_eq!(
                    errors[0].file,
                    Path::new(&format!("assets/data/{file}.json")),
                    "{message}"
                );
                assert!(
                    errors[0].message.contains(message),
                    "{message}: {}",
                    errors[0].message
                );
            }
        }
    }
}

#[cfg(feature = "kit")]
#[test]
fn a_broken_shop_fails_the_check_with_its_field_path() {
    let good = serde_json::json!({
        "name": "Chandlery",
        "stock": [
            { "item": "rod" },
            { "item": "flask", "count": 2, "when": { "counter": { "name": "day", "min": 4, "target": "game" } } }
        ],
        "buys": { "any": ["item.rod"] },
        "scale": { "counter": "trust", "per": -0.1, "min": 0.5, "max": 1 }
    });
    let edited = |edit: &dyn Fn(&mut serde_json::Value)| {
        let mut value = good.clone();
        edit(&mut value);
        value
    };
    let cases = [
        (good.clone(), None),
        (
            edited(&|v| v["stock"][0]["item"] = "lantern".into()),
            Some("field `stock.0.item`: unknown item base `lantern`"),
        ),
        (
            edited(&|v| v["stock"][1]["when"] = serde_json::json!({ "stat": { "name": "glow" } })),
            Some("field `stock.1.when.stat.name`: unknown stat `glow`"),
        ),
        (
            edited(&|v| v["buys"] = serde_json::json!({ "any": ["item.staff"] })),
            Some("field `buys.any.0`: unknown tag `item.staff`"),
        ),
        (
            edited(&|v| v["stock"][1]["item"] = "rod".into()),
            Some("stock.1: `rod` listed twice"),
        ),
        (
            edited(&|v| v["currency"] = "Coins!".into()),
            Some("currency: `Coins!` is not a counter name"),
        ),
        (
            edited(&|v| v["scale"]["min"] = 2.into()),
            Some("min: 2 exceeds `max` 1"),
        ),
    ];
    for (shop, expected) in cases {
        let game = Folder::new();
        game.png("assets/sprites/rod.png", 16);
        game.write("assets/data/tags.json", r#"["item.rod"]"#);
        game.write(
            "assets/data/rod.json",
            r#"{ "name": "Rod", "icon": "rod", "tags": ["item.rod"] }"#,
        );
        game.write(
            "assets/data/flask.json",
            r#"{ "name": "Flask", "icon": "rod", "stack": 5 }"#,
        );
        game.write("assets/data/chandlery.json", &shop.to_string());
        let root = game.write(
            "assets/manifest.json",
            r#"{ "sprites": { "rod": { "path": "sprites/rod.png" } },
                 "data": { "tags": { "game": { "path": "data/tags.json" } },
                           "item_bases": { "rod": { "path": "data/rod.json" }, "flask": { "path": "data/flask.json" } },
                           "shops": { "chandlery": { "path": "data/chandlery.json" } } } }"#,
        );
        let mut app = game_world();
        let errors = check_files(app.world_mut(), &[root], &game.0);
        match expected {
            None => assert!(errors.is_empty(), "{errors:#?}"),
            Some(message) => {
                assert_eq!(errors.len(), 1, "{message}: {errors:#?}");
                assert_eq!(
                    errors[0].file,
                    Path::new("assets/data/chandlery.json"),
                    "{message}"
                );
                assert!(
                    errors[0].message.contains(message),
                    "{message}: {}",
                    errors[0].message
                );
            }
        }
    }
}

#[cfg(feature = "kit")]
#[test]
fn a_broken_conversation_fails_the_check_with_its_field_path() {
    let good = serde_json::json!({
        "speaker": "keeper",
        "start": "greet",
        "nodes": {
            "greet": { "lines": ["Evening."], "next": "offer" },
            "offer": { "choices": [{ "text": "Bye.", "back": true }, { "text": "More?", "next": "greet" }] }
        }
    });
    let broken = |edit: &dyn Fn(&mut serde_json::Value)| {
        let mut value = good.clone();
        edit(&mut value);
        value
    };
    let cases = [
        (good.clone(), None),
        (
            broken(&|v| v["nodes"]["greet"]["next"] = "farewell".into()),
            Some("nodes.greet.next: unknown node `farewell`"),
        ),
        (
            broken(&|v| v["nodes"]["lost"] = serde_json::json!({ "lines": ["?"] })),
            Some("nodes.lost: unreachable from `start`"),
        ),
        (
            broken(&|v| {
                v["nodes"]["offer"]["choices"][1]["when"] = serde_json::json!({ "flag": "f" });
                v["nodes"]["offer"]["choices"][0]["when"] = serde_json::json!({ "flag": "g" });
            }),
            Some("nodes.offer.choices: every choice has a `when`"),
        ),
        (
            broken(&|v| {
                v["nodes"]["greet"] = serde_json::json!({ "next": "loop" });
                v["nodes"]["loop"] = serde_json::json!({
                    "branch": [{ "when": { "flag": "f" }, "next": "greet" }, { "next": "offer" }]
                });
            }),
            Some("a cycle of nodes that may show nothing"),
        ),
        (
            broken(&|v| v["nodes"]["greet"]["lines"][0] = "x".repeat(2001).into()),
            Some("nodes.greet.lines.0.text: 2001 characters, past 2000"),
        ),
        (
            broken(&|v| {
                v["nodes"]["greet"]["lines"][0] =
                    serde_json::json!({ "speaker": "gull", "text": "Caw." });
            }),
            Some("field `nodes.greet.lines.0.speaker`: unknown speaker `gull`"),
        ),
    ];
    for (conversation, expected) in cases {
        let game = Folder::new();
        game.write("assets/data/keeper.json", r#"{ "name": "Old Tamsin" }"#);
        game.write("assets/data/evening.json", &conversation.to_string());
        let root = game.write(
            "assets/manifest.json",
            r#"{ "data": { "speakers": { "keeper": { "path": "data/keeper.json" } },
                          "dialogue": { "keeper.evening": { "path": "data/evening.json" } } } }"#,
        );
        let mut app = game_world();
        let errors = check_files(app.world_mut(), &[root], &game.0);
        match expected {
            None => assert!(errors.is_empty(), "{errors:#?}"),
            Some(message) => {
                assert_eq!(errors.len(), 1, "{message}: {errors:#?}");
                assert_eq!(
                    errors[0].file,
                    Path::new("assets/data/evening.json"),
                    "{message}"
                );
                assert!(
                    errors[0].message.contains(message),
                    "{message}: {}",
                    errors[0].message
                );
            }
        }
    }
}

#[test]
fn an_unknown_sprite_in_a_screen_fails_the_check() {
    let game = Folder::new();
    game.png("assets/gem.png", 16);
    game.write(
        "assets/ui/screens/bag.json",
        r#"{"version": 1, "root": {"kind": "screen", "width": 200, "children": [
            {"kind": "image", "sprite": "gem"},
            {"kind": "image", "sprite": "engine_white"},
            {"kind": "image", "sprite": "ruby"}]}}"#,
    );
    let root = game.write(
        "assets/manifest.json",
        r#"{"sprites": {"gem": {"path": "gem.png"}},
            "ui_screens": {"bag": {"path": "ui/screens/bag.json"}}}"#,
    );
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &[root], &game.0);
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert_eq!(errors[0].file, Path::new("assets/ui/screens/bag.json"));
    let message = &errors[0].message;
    assert!(
        message.contains("root.children[2].sprite") && message.contains("no sprite 'ruby'"),
        "{message}"
    );
}

#[test]
fn a_question_file_short_of_a_part_fails_the_check() {
    let game = Folder::new();
    let root = game.write(
        "assets/manifest.json",
        r#"{"ui_screens": {"question": {"path": "ui/question.json"}, "other": {"path": "ui/other.json"}}}"#,
    );
    let short = r#"{"version": 1, "root": {"kind": "screen", "width": 200, "children": [
        {"kind": "label", "key": "question", "text": "?"}, {"kind": "note", "key": "count", "text": "0"},
        {"kind": "button", "key": "no", "text": "No"}]}}"#;
    game.write("assets/ui/question.json", short);
    game.write("assets/ui/other.json", short);
    let errors = check_files(game_world().world_mut(), &[root], &game.0);
    assert_eq!(files(&errors), ["assets/ui/question.json"], "{errors:#?}");
    assert_eq!(
        errors[0].message,
        "ui screen 'question': a question's file needs a button keyed 'yes'"
    );
}

#[test]
fn check_reports_an_include_once_and_at_its_path() {
    let game = Folder::new();
    let root = game.write(
        "assets/manifest.json",
        r#"{"ui_screens": {"body": {"path": "ui/body.json"}, "law": {"path": "ui/law.json"},
                           "rail": {"path": "ui/rail.json"}}}"#,
    );
    let page = |rail: &str| {
        format!(
            r#"{{"version": 1, "root": {{"kind": "screen", "width": 200, "children": [
                {{"kind": "include", "screen": "{rail}"}}]}}}}"#
        )
    };
    game.write("assets/ui/body.json", &page("rail"));
    game.write("assets/ui/law.json", &page("rial"));
    game.write(
        "assets/ui/rail.json",
        r#"{"version": 1, "root": {"kind": "root", "layer": "game_popup", "children": [
            {"kind": "label", "bind": {"text": "nobody"}}]}}"#,
    );
    let errors = check_files(game_world().world_mut(), &[root], &game.0);
    let mut report: Vec<&str> = errors.iter().map(|e| e.message.as_str()).collect();
    report.sort_unstable();
    assert_eq!(
        report,
        [
            "ui screen 'law': root.children[0].screen: no ui screen 'rial' to include; did you mean `rail`?",
            "ui screen 'rail': root.children[0].bind.text: no text binding 'nobody'",
        ]
    );
}

#[test]
fn an_unknown_look_and_a_looks_unknown_sprite_fail_the_check() {
    let game = Folder::new();
    game.png("assets/slip.png", 16);
    let fonts = r#""tokens": {"fonts": {"body": "engine_mono", "heading": "engine_mono",
                                      "mono": "engine_mono"}}"#;
    game.write(
        "assets/ui/theme.json",
        &format!(
            r#"{{{fonts}, "looks": {{"menu": {{
                "picture": "slip", "focused": {{"frame": "corners"}},
                "disabled": {{"picture": "engine_white"}}}}}}}}"#
        ),
    );
    game.write(
        "assets/ui/deep.json",
        &format!(r#"{{{fonts}, "looks": {{"deep": {{}}}}}}"#),
    );
    game.write(
        "assets/ui/screens/pause.json",
        r#"{"version": 1, "root": {"kind": "screen", "width": 200, "children": [
            {"kind": "button", "text": "Resume", "look": "menu"},
            {"kind": "button", "text": "Saves", "look": "deep", "bind": {"look": "worn"}},
            {"kind": "button", "text": "Quit", "look": "mnu"},
            {"kind": "tab_rail", "look": "menu", "chosen": "open", "bind": {"value": "on"},
             "tabs": [{"key": "a", "caption": "A"}]}]}}"#,
    );
    let root = game.write(
        "assets/manifest.json",
        r#"{"sprites": {"slip": {"path": "slip.png"}},
            "ui_themes": {"main": {"path": "ui/theme.json"}, "deep": {"path": "ui/deep.json"}},
            "ui_screens": {"pause": {"path": "ui/screens/pause.json"}}}"#,
    );
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &[root], &game.0);
    let mut report: Vec<String> = errors
        .iter()
        .map(|e| format!("{}: {}", e.file.display(), e.message))
        .collect();
    report.sort();
    let screen = "assets/ui/screens/pause.json: ui screen 'pause': root.children";
    assert_eq!(
        report,
        [
            format!("{screen}[1].bind.look: no look binding 'worn'"),
            format!("{screen}[2].look: no look 'mnu'"),
            format!("{screen}[3].chosen: no look 'open'"),
            "assets/ui/theme.json: ui theme 'main': looks.menu.focused.frame: no sprite 'corners' is in the manifest".to_owned(),
        ]
    );
}

#[test]
fn orientation_of_an_isometric_tmj_is_reported_with_its_file() {
    let game = Folder::new();
    game.png("assets/sprites/hero.png", 16);
    let map = tmj("hero").replacen(
        "\"tilewidth\"",
        "\"orientation\": \"isometric\", \"tilewidth\"",
        1,
    );
    game.write("assets/maps/level.tmj", &map);
    let root = game.write(
        "assets/manifest.json",
        r#"{"sprites": {"hero": {"path": "sprites/hero.png"}},
            "tilemaps": {"level": {"path": "maps/level.tmj"}}}"#,
    );
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &[root], &game.0);
    let report: Vec<String> = errors
        .iter()
        .map(|e| format!("{}: {}", e.file.display(), e.message))
        .collect();
    assert_eq!(errors.len(), 1, "{report:#?}");
    assert!(
        report[0].starts_with("assets/maps/level.tmj: Failed to load tilemap 'level'")
            && report[0].contains("orientation 'isometric' is not supported")
            && report[0].contains("\"orientation\": \"isometric\""),
        "{report:#?}"
    );
}

// Redo 8.13: a room's floors table.

#[test]
fn storeyed_a_rooms_bad_floors_table_is_reported_with_its_file() {
    let game = Folder::new();
    game.png("assets/sprites/rock.png", 16);
    game.write(
        "assets/tilesets/cave.json",
        r#"{ "version": 1, "tiles": [{ "sprite": "rock" }] }"#,
    );
    game.write(
        "assets/rooms/house.json",
        r#"{ "version": 1, "cell": [16, 16], "size": [4, 4], "tileset": "cave",
             "layers": [{ "name": "solid", "kind": "collision" }],
             "floors": { "base": ["world"], "levels": [{ "floor": 1, "layers": ["attic"] }] } }"#,
    );
    let root = game.write(
        "assets/manifest.json",
        r#"{"sprites": {"rock": {"path": "sprites/rock.png"}},
            "physics_layers": {"world": 0, "upstairs": 1},
            "tilesets": {"cave": {"path": "tilesets/cave.json"}},
            "rooms": {"house": {"path": "rooms/house.json"}}}"#,
    );
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &[root], &game.0);
    let report: Vec<String> = errors
        .iter()
        .map(|e| format!("{}: {}", e.file.display(), e.message))
        .collect();
    assert_eq!(errors.len(), 1, "{report:#?}");
    assert_eq!(
        errors[0].file,
        Path::new("assets/rooms/house.json"),
        "{report:#?}"
    );
    assert!(
        report[0].contains("floors.levels[0].layers[0]")
            && report[0].contains("unknown physics layer `attic`"),
        "{report:#?}"
    );
}

#[test]
fn check_names_an_aseprite_file_whose_cel_does_not_compose() {
    use crate::aseprite_writer::{Ase, Cel, CelData, Frame, Layer, Tag, zlib_stored};

    let game = Folder::new();
    let file = |broken: bool| {
        let mut ase = Ase::new(2, 2, 32);
        ase.layers.push(Layer::image("art"));
        ase.frames.push(Frame::new(
            100,
            vec![Cel::image(0, 0, 0, 1, 1, vec![255; 4])],
        ));
        // Frame 1's cel inflates to the wrong size when broken.
        let pixels: &[u8] = if broken { &[255; 3] } else { &[255; 4] };
        let stream = zlib_stored(pixels);
        let cel = Cel {
            data: CelData::Zlib {
                width: 1,
                height: 1,
                stream,
            },
            ..Cel::image(0, 1, 1, 1, 1, Vec::new())
        };
        ase.frames.push(Frame::new(100, vec![cel]));
        ase.tags = vec![Tag::new("blink", 0, 1)];
        ase.to_bytes()
    };
    fs::create_dir_all(game.0.join("assets")).unwrap();
    fs::write(game.0.join("assets/hero.aseprite"), file(true)).unwrap();
    let root = game.write(
        "assets/manifest.json",
        r#"{"aseprite": {"hero": {"path": "hero.aseprite"}}}"#,
    );
    let mut app = game_world();
    let errors = check_files(app.world_mut(), std::slice::from_ref(&root), &game.0);
    let report: Vec<String> = errors
        .iter()
        .map(|e| format!("{}: {}", e.file.display(), e.message))
        .collect();
    // The file is named once for its cel, and its clip once for the
    // frames it lacks.
    assert_eq!(files(&errors), ["assets/hero.aseprite"; 2], "{report:#?}");
    assert!(
        report[0].starts_with("assets/hero.aseprite: Failed to decode '")
            && report[0].contains("frame 1"),
        "{report:#?}"
    );
    assert_eq!(
        report[1],
        "assets/hero.aseprite: Clip 'hero_blink' frame 0 references unknown sprite ID 'hero_0'"
    );

    // Whole, it checks clean, its frames and clip registered.
    fs::write(game.0.join("assets/hero.aseprite"), file(false)).unwrap();
    let mut app = game_world();
    let errors = check_files(app.world_mut(), &[root], &game.0);
    assert!(errors.is_empty(), "{errors:#?}");
    let sprites = app.world().resource::<AssetRegistry>();
    let frame = sprites.get_sprite("hero_1").expect("a frame");
    assert_eq!((frame.width, frame.height), (2, 2));
    assert_eq!(frame.rect, Some([2, 0, 2, 2]));
    let animations = app
        .world()
        .resource::<tungsten_core::assets::AnimationRegistry>();
    assert_eq!(
        animations.get("hero_blink").expect("the clip").frames.len(),
        2
    );
}

/// A 16-bit mono WAV of `samples` samples at 8 kHz.
fn wav(path: &Path, samples: u32) {
    let data = samples * 2;
    let mut bytes = b"RIFF".to_vec();
    bytes.extend_from_slice(&(36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&[1, 0, 1, 0]);
    bytes.extend_from_slice(&8000u32.to_le_bytes());
    bytes.extend_from_slice(&16000u32.to_le_bytes());
    bytes.extend_from_slice(&[2, 0, 16, 0]);
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data.to_le_bytes());
    for i in 0..samples {
        bytes.extend_from_slice(&((i % 64) as i16 * 100).to_le_bytes());
    }
    fs::write(path, bytes).unwrap();
}

/// A game of one entry a contract section (redo 8.3): a 4 x 4 sprite drawn
/// on rows 1 and 2, an 8 x 4 sheet of two 4 x 4 frames drawn to row 3, a
/// 2 x 2 Aseprite file of two frames (100 and 150 ms) each drawn on row 1
/// and tagged `spin`, a two-frame animation of 120 ms frames, a 0.5 s
/// sound, a particle config of `max_alive` 10, and a clear 2 x 2 sprite.
fn contract_game() -> Folder {
    use crate::aseprite_writer::{Ase, Cel, Frame, Layer, Tag};

    let game = Folder::new();
    let save = |rel: &str, image: image::RgbaImage| {
        let path = game.0.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        image.save(path).unwrap();
    };
    let ink = image::Rgba([200, 40, 40, 255]);
    let clear = image::Rgba([0; 4]);
    save(
        "assets/hero.png",
        image::RgbaImage::from_fn(4, 4, |_, y| if (1..=2).contains(&y) { ink } else { clear }),
    );
    save("assets/walk.png", image::RgbaImage::from_pixel(8, 4, ink));
    save(
        "assets/ghost.png",
        image::RgbaImage::from_pixel(2, 2, clear),
    );
    let mut ase = Ase::new(2, 2, 32);
    ase.layers.push(Layer::image("art"));
    for (x, duration) in [(0, 100), (1, 150)] {
        let cel = Cel::image(0, x, 1, 1, 1, vec![255; 4]);
        ase.frames.push(Frame::new(duration, vec![cel]));
    }
    ase.tags = vec![Tag::new("spin", 0, 1)];
    fs::write(game.0.join("assets/knight.aseprite"), ase.to_bytes()).unwrap();
    game.write(
        "assets/stride.json",
        r#"{"looping": true, "frames": [
            {"sprite": "walk_0", "duration_ms": 120}, {"sprite": "walk_1", "duration_ms": 120}
        ]}"#,
    );
    wav(&game.0.join("assets/jump.wav"), 4000);
    game.write(
        "assets/dust.json",
        r#"{"sprite": "hero", "max_alive": 10,
            "emission": {"kind": "continuous", "rate_hz": 10.0},
            "lifetime": {"min": 0.5, "max": 1.0},
            "initial_velocity": {"kind": "radial", "speed": {"min": 10.0, "max": 20.0}}}"#,
    );
    game
}

/// Checks `game` with `manifest` as its one root, each error as a report
/// line.
fn contract_report(game: &Folder, manifest: &str) -> Vec<String> {
    let root = game.write("assets/manifest.json", manifest);
    let mut app = game_world();
    check_files(app.world_mut(), &[root], &game.0)
        .iter()
        .map(|e| format!("{}: {}", e.file.display(), e.message))
        .collect()
}

#[test]
fn check_holds_each_file_to_its_contract() {
    let game = contract_game();
    let report = contract_report(
        &game,
        r#"{
            "sprites": {
                "hero": {"path": "hero.png", "anchor": [2, 3], "points": {"hand": [3, 1]},
                    "boxes": {"body": [0, 1, 4, 2]},
                    "expect": {"size": [4, 4], "feet": 2, "anchor": true,
                        "points": ["hand"], "boxes": ["body"]}},
                "ghost": {"path": "ghost.png"}
            },
            "sheets": {"walk": {"path": "walk.png", "frame": [4, 4], "anchor": [2, 4],
                "points": {"hand": [1, 1]}, "boxes": {"body": [0, 0, 4, 4]},
                "expect": {"size": [4, 4], "feet": 3, "anchor": true, "points": ["hand"],
                    "boxes": ["body"], "count": 2}}},
            "aseprite": {"knight": {"path": "knight.aseprite",
                "expect": {"size": [2, 2], "feet": 1, "anchor": false, "count": 2,
                    "clips": {"spin": {"frames": 2, "durations": [100, 150], "looping": true}}}}},
            "animations": {"stride": {"path": "stride.json",
                "expect": {"frames": 2, "duration": 120, "looping": true}}},
            "sounds": {"jump": {"path": "jump.wav", "expect": {"length": [0.5, 0.5]}}},
            "particles": {"dust": {"path": "dust.json", "expect": {"max_alive": 10}}}
        }"#,
    );
    assert!(report.is_empty(), "{report:#?}");

    // The same files, every field missed: each miss its own line on the
    // manifest, every one reported, a sheet's or an Aseprite file's naming
    // the first frame that misses.
    let report = contract_report(
        &game,
        r#"{
            "sprites": {
                "hero": {"path": "hero.png", "points": {"hand": [3, 1]},
                    "boxes": {"body": [0, 1, 4, 2]},
                    "expect": {"size": [4, 5], "feet": 3, "anchor": true,
                        "points": ["hand", "tip"], "boxes": ["body", "hurt"]}},
                "ghost": {"path": "ghost.png", "expect": {"feet": 1}}
            },
            "sheets": {"walk": {"path": "walk.png", "frame": [4, 4], "points": {"hand": [[1, 1]]},
                "expect": {"feet": 2, "points": ["hand"], "count": 3}}},
            "aseprite": {"knight": {"path": "knight.aseprite",
                "expect": {"size": [3, 3], "feet": 0, "count": 3,
                    "clips": {"spin": {"frames": 3, "durations": [100, 100], "looping": false},
                        "jump": {}}}}},
            "animations": {"stride": {"path": "stride.json",
                "expect": {"frames": 3, "duration": 100, "looping": false}}},
            "sounds": {"jump": {"path": "jump.wav", "expect": {"length": [1, 2]}}},
            "particles": {"dust": {"path": "dust.json", "expect": {"max_alive": 5}}}
        }"#,
    );
    let m = "assets/manifest.json";
    let expected = [
        format!(
            "{m}: sprites.ghost.expect.feet: expected 1, got no pixel of alpha above 0 in assets/ghost.png"
        ),
        format!("{m}: sprites.hero.expect.size: expected [4, 5], got [4, 4] in assets/hero.png"),
        format!("{m}: sprites.hero.expect.feet: expected 3, got 2 in assets/hero.png"),
        format!("{m}: sprites.hero.expect.anchor: expected true, got false in assets/hero.png"),
        format!(
            r#"{m}: sprites.hero.expect.points: expected ["hand", "tip"], got ["hand"] in assets/hero.png"#
        ),
        format!(
            r#"{m}: sprites.hero.expect.boxes: expected ["body", "hurt"], got ["body"] in assets/hero.png"#
        ),
        format!("{m}: sheets.walk.expect.feet: expected 2, got 3 on walk_0 in assets/walk.png"),
        format!(
            r#"{m}: sheets.walk.expect.points: expected ["hand"], got [] on walk_1 in assets/walk.png"#
        ),
        format!("{m}: sheets.walk.expect.count: expected 3, got 2 in assets/walk.png"),
        format!(
            "{m}: aseprite.knight.expect.size: expected [3, 3], got [2, 2] on knight_0 in assets/knight.aseprite"
        ),
        format!(
            "{m}: aseprite.knight.expect.feet: expected 0, got 1 on knight_0 in assets/knight.aseprite"
        ),
        format!("{m}: aseprite.knight.expect.count: expected 3, got 2 in assets/knight.aseprite"),
        format!(
            "{m}: aseprite.knight.expect.clips.jump: expected the clip `knight_jump`, got none in assets/knight.aseprite"
        ),
        format!(
            "{m}: aseprite.knight.expect.clips.spin.frames: expected 3, got 2 in assets/knight.aseprite"
        ),
        format!(
            "{m}: aseprite.knight.expect.clips.spin.durations: expected [100, 100], got [100, 150] in assets/knight.aseprite"
        ),
        format!(
            "{m}: aseprite.knight.expect.clips.spin.looping: expected false, got true in assets/knight.aseprite"
        ),
        format!("{m}: animations.stride.expect.frames: expected 3, got 2 in assets/stride.json"),
        format!(
            "{m}: animations.stride.expect.duration: expected 100, got [120, 120] in assets/stride.json"
        ),
        format!(
            "{m}: animations.stride.expect.looping: expected false, got true in assets/stride.json"
        ),
        format!(
            "{m}: sounds.jump.expect.length: expected [1, 2] seconds, got 0.5 seconds in assets/jump.wav"
        ),
        format!(
            "{m}: particles.dust.expect.max_alive: expected at most 5, got 10 in assets/dust.json"
        ),
    ];
    assert_eq!(report, expected, "{report:#?}");
}

/// A contract may say where an anchor is and which sprites a clip plays,
/// not only that there is an anchor and how many frames play.
#[test]
fn check_holds_an_anchors_point_and_a_clips_sprites() {
    use crate::aseprite_writer::{Ase, Cel, Frame, Layer, Slice, SliceKey, Tag};

    let game = contract_game();
    // Two frames tagged `spin`, the anchor a pixel lower on the second.
    let mut ase = Ase::new(2, 2, 32);
    ase.layers.push(Layer::image("art"));
    for x in [0, 1] {
        let cel = Cel::image(0, x, 1, 1, 1, vec![255; 4]);
        ase.frames.push(Frame::new(100, vec![cel]));
    }
    ase.tags = vec![Tag::new("spin", 0, 1)];
    let key = |frame, y| SliceKey::new(frame, [0, 0, 2, 2]).pivot([1, y]);
    ase.slices
        .push(Slice::new("anchor", vec![key(0, 1), key(1, 2)]));
    fs::write(game.0.join("assets/turn.aseprite"), ase.to_bytes()).unwrap();

    // Each clip's block names its sprites alone.
    let report = contract_report(
        &game,
        r#"{
            "sprites": {"hero": {"path": "hero.png", "anchor": [2, 3.1],
                "expect": {"anchor": [2, 3.1]}}},
            "sheets": {"walk": {"path": "walk.png", "frame": [4, 4], "anchor": [2, 3],
                "expect": {"anchor": [2, 3]}}},
            "aseprite": {"turn": {"path": "turn.aseprite",
                "expect": {"clips": {"spin": {"sprites": ["turn_0", "turn_1"]}}}}},
            "animations": {"stride": {"path": "stride.json",
                "expect": {"sprites": ["walk_0", "walk_1"]}}},
            "particles": {"dust": {"path": "dust.json"}}
        }"#,
    );
    assert!(report.is_empty(), "{report:#?}");

    let report = contract_report(
        &game,
        r#"{
            "sprites": {
                "ghost": {"path": "ghost.png", "anchor": [1, 1], "expect": {"anchor": false}},
                "hero": {"path": "hero.png", "expect": {"anchor": [2, 3.1]}}
            },
            "sheets": {"walk": {"path": "walk.png", "frame": [4, 4], "anchor": [2, 4],
                "expect": {"anchor": [2, 3]}}},
            "aseprite": {"turn": {"path": "turn.aseprite",
                "expect": {"anchor": [1, 1], "clips": {"spin": {"sprites": ["turn_0"]}}}}},
            "animations": {"stride": {"path": "stride.json",
                "expect": {"sprites": ["walk_1", "walk_0"]}}},
            "particles": {"dust": {"path": "dust.json"}}
        }"#,
    );
    let m = "assets/manifest.json";
    let expected = [
        format!("{m}: sprites.ghost.expect.anchor: expected false, got true in assets/ghost.png"),
        format!("{m}: sprites.hero.expect.anchor: expected [2, 3.1], got none in assets/hero.png"),
        format!(
            "{m}: sheets.walk.expect.anchor: expected [2, 3], got [2, 4] on walk_0 in assets/walk.png"
        ),
        format!(
            "{m}: aseprite.turn.expect.anchor: expected [1, 1], got [1, 2] on turn_1 in assets/turn.aseprite"
        ),
        format!(
            r#"{m}: aseprite.turn.expect.clips.spin.sprites: expected ["turn_0"], got ["turn_0", "turn_1"] in assets/turn.aseprite"#
        ),
        format!(
            r#"{m}: animations.stride.expect.sprites: expected ["walk_1", "walk_0"], got ["walk_0", "walk_1"] in assets/stride.json"#
        ),
    ];
    assert_eq!(report, expected, "{report:#?}");
}

#[test]
fn an_aseprite_clip_contract_holds_its_own_files_clip_alone() {
    let game = contract_game();
    // An animation file takes the clip's ID, so the load leaves the file's
    // clip out: the contract finds no clip of its file, not the animation.
    let report = contract_report(
        &game,
        r#"{
            "sheets": {"walk": {"path": "walk.png", "frame": [4, 4]}},
            "animations": {"knight_spin": {"path": "stride.json"}},
            "aseprite": {"knight": {"path": "knight.aseprite",
                "expect": {"clips": {"spin": {"frames": 2}}}}}
        }"#,
    );
    let contracts: Vec<&String> = report
        .iter()
        .filter(|line| line.contains(".expect."))
        .collect();
    assert_eq!(
        contracts,
        [
            "assets/manifest.json: aseprite.knight.expect.clips.spin: expected the clip `knight_spin`, got none in assets/knight.aseprite"
        ],
        "{report:#?}"
    );
    assert!(
        report
            .iter()
            .any(|line| line.contains("knight_spin") && !line.contains(".expect.")),
        "the duplicate ID is reported: {report:#?}"
    );
}

#[test]
fn a_contract_on_a_file_that_does_not_load_adds_no_line() {
    let game = Folder::new();
    game.write("assets/hero.png", "not a png");
    let report = contract_report(
        &game,
        r#"{"sprites": {"hero": {"path": "hero.png", "expect": {"size": [4, 4], "feet": 2}}}}"#,
    );
    // The file's own error alone.
    assert_eq!(report.len(), 1, "{report:#?}");
    assert!(
        report[0].starts_with("assets/hero.png: Failed to decode '"),
        "{report:#?}"
    );
}
