//! D-053 headless hot-reload tests; GPU upload paths covered by smoke suite.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use tungsten_core::assets::{
    AnimationData, AnimationRegistry, FilterMode, ParticleConfig, ParticleConfigRegistry,
    ParticleMesh, ParticleMeshRegistry, ParticleRender, ResolvedManifest, ResolvedParticleMesh,
    TilemapData, TilemapLayer, TilemapRegistry, UvRect,
};
use tungsten_core::ecs::{Entity, World};
use tungsten_core::ui::{Theme, UiScreenRegistry, UiThemeRegistry, UiTree, screen_build};
use tungsten_core::workers::SystemWorkers;
use tungsten_core::{AssetRegistry, TextureHandle};

use super::reload::{apply_boxes, apply_nine_slice, apply_points};
use super::*;
use tungsten_render::sprite::TextureHandles;

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn tempdir() -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("tungsten_reload_{}_{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    let mut f = fs::File::create(path).unwrap();
    f.write_all(contents.as_bytes()).unwrap();
}

fn seed_sprite(world: &mut World, id: &str) {
    world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing")
        .register_sprite(
            id.to_string(),
            FilterMode::Nearest,
            16,
            16,
            PathBuf::from(format!("__test__/{id}.png")),
            TextureHandle(0),
            UvRect::FULL,
            None,
            None,
            None,
        );
}

fn seed_world() -> World {
    let mut world = World::new();
    world.insert_resource(AssetRegistry::new());
    world.insert_resource(AnimationRegistry::new());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(ParticleConfigRegistry::new());
    world.insert_resource(tungsten_core::assets::ShaderRegistry::new());
    world
}

fn build_minimal_tmj(sprite_id: &str) -> String {
    format!(
        r#"{{
            "tilewidth": 16, "tileheight": 16,
            "width": 1, "height": 1,
            "tilesets": [{{"firstgid": 1, "tiles": [
                {{"id": 0, "properties": [{{"name": "sprite_id", "value": "{sprite_id}"}}]}}
            ]}}],
            "layers": [{{"type": "tilelayer", "name": "bg", "data": [1]}}]
        }}"#
    )
}

fn build_minimal_particle_json(sprite_id: &str) -> String {
    format!(
        r#"{{
            "sprite": "{sprite_id}",
            "max_alive": 100,
            "seed": 1,
            "blend": "alpha",
            "emission": {{"kind": "continuous", "rate_hz": 10.0}},
            "lifetime": {{"min": 0.5, "max": 1.0}},
            "initial_velocity": {{
                "kind": "radial",
                "speed": {{"min": 10.0, "max": 20.0}}
            }},
            "gravity": [0.0, 0.0],
            "drag_per_sec": 0.0,
            "angular_velocity": {{"min": 0.0, "max": 0.0}},
            "start_scale": {{"min": 1.0, "max": 1.0}},
            "scale_over_life": [[0.0, 1.0], [1.0, 1.0]],
            "color_over_life": [[0.0, [1.0, 1.0, 1.0, 1.0]], [1.0, [1.0, 1.0, 1.0, 1.0]]],
            "alpha_over_life": [[0.0, 1.0], [1.0, 1.0]],
            "tint": [1.0, 1.0, 1.0, 1.0]
        }}"#
    )
}

#[test]
fn reload_animation_replaces_registry_entry() {
    let dir = tempdir();
    let anim_path = dir.join("walk.json");
    write(
        &anim_path,
        r#"{"looping": true, "frames": [{"sprite": "walk_0", "duration_ms": 100}]}"#,
    );

    let mut world = seed_world();
    let initial = AnimationData::load(&anim_path, world.get_resource_mut().unwrap())
        .expect("initial animation parse should succeed");
    world
        .get_resource_mut::<AnimationRegistry>()
        .unwrap()
        .insert_with_path("walk".into(), initial, anim_path.clone());

    write(
        &anim_path,
        r#"{"looping": false, "frames": [{"sprite": "walk_1", "duration_ms": 250}]}"#,
    );
    reload_animation("walk", &anim_path, &mut world).unwrap();

    let reg = world.get_resource::<AnimationRegistry>().unwrap();
    let data = reg.get("walk").expect("animation should still exist");
    assert!(!data.looping, "reload must pick up the new `looping` field");
    assert_eq!(data.frames.len(), 1);
    assert_eq!(data.frames[0].duration_ms, 250);
}

#[test]
fn reload_animation_preserves_previous_on_parse_error() {
    let dir = tempdir();
    let anim_path = dir.join("walk.json");
    write(
        &anim_path,
        r#"{"looping": true, "frames": [{"sprite": "walk_0", "duration_ms": 100}]}"#,
    );

    let mut world = seed_world();
    let initial = AnimationData::load(&anim_path, world.get_resource_mut().unwrap()).unwrap();
    world
        .get_resource_mut::<AnimationRegistry>()
        .unwrap()
        .insert_with_path("walk".into(), initial, anim_path.clone());

    write(&anim_path, "not valid json!");
    reload_animation("walk", &anim_path, &mut world).unwrap();

    let reg = world.get_resource::<AnimationRegistry>().unwrap();
    let data = reg.get("walk").expect("last-known-good must be preserved");
    assert_eq!(data.frames[0].duration_ms, 100);
}

#[test]
fn reload_animation_resolves_frames_to_the_registry_ids() {
    let dir = tempdir();
    let anim_path = dir.join("run.json");
    write(
        &anim_path,
        r#"{"looping": true, "frames": [
            {"sprite": "run_0", "duration_ms": 100},
            {"sprite": "run_1", "duration_ms": 100}
        ]}"#,
    );

    let mut world = seed_world();
    let (run_0, run_1) = {
        let sprites = world.get_resource_mut::<AssetRegistry>().unwrap();
        (
            sprites.intern_sprite("run_0"),
            sprites.intern_sprite("run_1"),
        )
    };
    let initial = AnimationData::load(&anim_path, world.get_resource_mut().unwrap()).unwrap();
    let ids = |data: &AnimationData| data.frames.iter().map(|f| f.sprite).collect::<Vec<_>>();
    assert_eq!(ids(&initial), [run_0, run_1]);
    world
        .get_resource_mut::<AnimationRegistry>()
        .unwrap()
        .insert_with_path("run".into(), initial, anim_path.clone());

    write(
        &anim_path,
        r#"{"looping": true, "frames": [
            {"sprite": "run_1", "duration_ms": 80},
            {"sprite": "run_0", "duration_ms": 80},
            {"sprite": "run_1", "duration_ms": 80}
        ]}"#,
    );
    reload_animation("run", &anim_path, &mut world).unwrap();

    let reg = world.get_resource::<AnimationRegistry>().unwrap();
    assert_eq!(ids(reg.get("run").unwrap()), [run_1, run_0, run_1]);
    assert_eq!(
        world
            .get_resource::<AssetRegistry>()
            .unwrap()
            .sprite_id("run_1"),
        Some(run_1),
        "reload interned no second ID"
    );
}

#[test]
fn scene_sprite_named_before_registration_draws_once_registered() {
    use tungsten_core::assets::{SceneData, SceneEntry, SceneSprite, SceneTransform};
    use tungsten_core::{CommandBuffer, Sprite};

    let mut world = seed_world();
    world.insert_resource(CommandBuffer::new());
    let data = SceneData {
        entities: vec![SceneEntry {
            transform: SceneTransform {
                position: [4.0, 8.0],
                rotation: 0.0,
                scale: [1.0, 1.0],
            },
            sprite: Some(SceneSprite {
                asset_id: "late".into(),
                color: [255; 4],
                z_order: 0,
                variants: Vec::new(),
            }),
            visible: true,
            tag: None,
            tweens: Vec::new(),
            components: std::collections::BTreeMap::new(),
        }],
    };
    spawn_scene(&mut world, &data, "gameplay");
    let buf = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush(buf);

    let late = world
        .get_resource::<AssetRegistry>()
        .unwrap()
        .sprite_id("late");
    assert!(late.is_some(), "spawn interned the scene's name");
    let spawned: Vec<_> = world
        .query::<(Entity, &Sprite)>()
        .map(|(_, s)| s.asset_id)
        .collect();
    assert_eq!(spawned, [late.unwrap()]);
    assert!(crate::sprite_extract::extract_sprites_default(&world).is_empty());

    let registered = world
        .get_resource_mut::<AssetRegistry>()
        .unwrap()
        .register_sprite(
            "late".into(),
            FilterMode::Nearest,
            16,
            16,
            PathBuf::from("test/late.png"),
            TextureHandle(0),
            UvRect::FULL,
            None,
            None,
            None,
        );
    assert_eq!(Some(registered), late);
    let batches = crate::sprite_extract::extract_sprites_default(&world);
    let positions: Vec<[f32; 2]> = batches
        .iter()
        .flat_map(|b| b.instances.iter().map(|i| i.position))
        .collect();
    assert_eq!(positions, [[4.0, 8.0]]);
}

#[test]
fn reload_tilemap_replaces_registry_entry() {
    let dir = tempdir();
    let tmj = dir.join("map.tmj");
    write(&tmj, &build_minimal_tmj("ground"));

    let mut world = seed_world();
    seed_sprite(&mut world, "ground");
    seed_sprite(&mut world, "water");

    let initial = TilemapData::load(&tmj).unwrap();
    world
        .get_resource_mut::<TilemapRegistry>()
        .unwrap()
        .insert_with_path("level".into(), initial, tmj.clone());

    write(&tmj, &build_minimal_tmj("water"));
    reload_tilemap("level", &tmj, &mut world).unwrap();

    let reg = world.get_resource::<TilemapRegistry>().unwrap();
    let data = reg.get("level").expect("tilemap should still exist");
    assert_eq!(data.tileset, vec!["water".to_string()]);
}

#[test]
fn reload_tilemap_rejects_unknown_sprite_id() {
    let dir = tempdir();
    let tmj = dir.join("map.tmj");
    write(&tmj, &build_minimal_tmj("ground"));

    let mut world = seed_world();
    seed_sprite(&mut world, "ground");

    let initial = TilemapData::load(&tmj).unwrap();
    world
        .get_resource_mut::<TilemapRegistry>()
        .unwrap()
        .insert_with_path("level".into(), initial, tmj.clone());

    write(&tmj, &build_minimal_tmj("not_a_real_sprite"));
    reload_tilemap("level", &tmj, &mut world).unwrap();

    let reg = world.get_resource::<TilemapRegistry>().unwrap();
    let data = reg.get("level").expect("stale data must be kept");
    assert_eq!(
        data.tileset,
        vec!["ground".to_string()],
        "unknown sprite-id reload must be rejected and leave last-known-good"
    );
}

#[test]
fn reload_particle_swaps_arc_under_same_asset_id() {
    let dir = tempdir();
    let cfg_path = dir.join("spark.json");
    write(&cfg_path, &build_minimal_particle_json("ex10_spark"));

    let mut world = seed_world();
    seed_sprite(&mut world, "ex10_spark");

    let initial = ParticleConfig::load(&cfg_path).unwrap();
    let initial_id = world
        .get_resource_mut::<ParticleConfigRegistry>()
        .unwrap()
        .register("spark".into(), cfg_path.clone(), initial);

    // D-050: stable AssetId across particle reloads.
    let bumped = build_minimal_particle_json("ex10_spark")
        .replace("\"max_alive\": 100", "\"max_alive\": 250");
    write(&cfg_path, &bumped);
    reload_particle("spark", &cfg_path, &mut world).unwrap();

    let reg = world.get_resource::<ParticleConfigRegistry>().unwrap();
    let id_after = reg.id_for_name("spark").expect("particle still registered");
    assert_eq!(
        initial_id, id_after,
        "asset id must stay stable across reloads"
    );
    assert_eq!(reg.get(id_after).unwrap().max_alive, 250);
}

#[test]
fn reload_particle_preserves_previous_on_unknown_sprite() {
    let dir = tempdir();
    let cfg_path = dir.join("spark.json");
    write(&cfg_path, &build_minimal_particle_json("ex10_spark"));

    let mut world = seed_world();
    seed_sprite(&mut world, "ex10_spark");

    let initial = ParticleConfig::load(&cfg_path).unwrap();
    world
        .get_resource_mut::<ParticleConfigRegistry>()
        .unwrap()
        .register("spark".into(), cfg_path.clone(), initial);

    write(&cfg_path, &build_minimal_particle_json("ghost_sprite"));
    reload_particle("spark", &cfg_path, &mut world).unwrap();

    let reg = world.get_resource::<ParticleConfigRegistry>().unwrap();
    let id = reg.id_for_name("spark").unwrap();
    assert_eq!(
        reg.get(id).unwrap().sprite,
        "ex10_spark",
        "unknown-sprite reload must be rejected and leave last-known-good"
    );
}

fn build_minimal_mesh_particle_json(mesh_id: &str) -> String {
    format!(
        r#"{{
            "render": {{"kind": "mesh", "mesh": "{mesh_id}"}},
            "max_alive": 100,
            "emission": {{"kind": "continuous", "rate_hz": 10.0}},
            "lifetime": {{"min": 0.5, "max": 1.0}},
            "initial_velocity": {{
                "kind": "radial",
                "speed": {{"min": 10.0, "max": 20.0}}
            }}
        }}"#
    )
}

fn triangle(width: f32) -> ParticleMesh {
    ParticleMesh {
        vertices: vec![[0.0, -7.0], [width, 7.0], [-width, 7.0]],
        indices: vec![0, 1, 2],
    }
}

fn manifest_with_meshes(meshes: &[(&str, ParticleMesh)]) -> ResolvedManifest {
    let mut manifest = ResolvedManifest::default();
    for (id, mesh) in meshes {
        manifest.particle_meshes.insert(
            (*id).to_string(),
            ResolvedParticleMesh {
                source_manifest: PathBuf::from("manifest.json"),
                mesh: mesh.clone(),
            },
        );
    }
    manifest
}

#[test]
fn diff_particle_meshes_reports_added_changed_removed() {
    let mut registry = ParticleMeshRegistry::new();
    registry.insert("keep", triangle(6.0));
    registry.insert("edit", triangle(6.0));
    registry.insert("gone_b", triangle(6.0));
    registry.insert("gone_a", triangle(6.0));

    let manifest = manifest_with_meshes(&[
        ("keep", triangle(6.0)),
        ("edit", triangle(9.0)),
        ("new_b", triangle(6.0)),
        ("new_a", triangle(6.0)),
    ]);
    let diff = diff_particle_meshes(&registry, &manifest);
    assert_eq!(diff.added, ["new_a", "new_b"]);
    assert_eq!(diff.changed, ["edit"]);
    assert_eq!(diff.removed, ["gone_a", "gone_b"]);

    let same = manifest_with_meshes(&[
        ("keep", triangle(6.0)),
        ("edit", triangle(6.0)),
        ("gone_a", triangle(6.0)),
        ("gone_b", triangle(6.0)),
    ]);
    assert_eq!(
        diff_particle_meshes(&registry, &same),
        ParticleMeshDiff::default()
    );
}

#[test]
fn reload_particle_accepts_registered_mesh() {
    let dir = tempdir();
    let cfg_path = dir.join("trail.json");
    write(&cfg_path, &build_minimal_particle_json("ex10_spark"));

    let mut world = seed_world();
    seed_sprite(&mut world, "ex10_spark");
    let mut meshes = ParticleMeshRegistry::new();
    meshes.insert("tri", triangle(6.0));
    world.insert_resource(meshes);

    let initial = ParticleConfig::load(&cfg_path).unwrap();
    let initial_id = world
        .get_resource_mut::<ParticleConfigRegistry>()
        .unwrap()
        .register("trail".into(), cfg_path.clone(), initial);

    write(&cfg_path, &build_minimal_mesh_particle_json("tri"));
    reload_particle("trail", &cfg_path, &mut world).unwrap();

    let reg = world.get_resource::<ParticleConfigRegistry>().unwrap();
    assert_eq!(reg.id_for_name("trail"), Some(initial_id));
    assert_eq!(
        reg.get(initial_id).unwrap().render,
        ParticleRender::Mesh { mesh: "tri".into() },
        "a mesh config naming a registered mesh must swap in"
    );
}

#[test]
fn reload_particle_preserves_previous_on_unknown_mesh() {
    let dir = tempdir();
    let cfg_path = dir.join("trail.json");
    write(&cfg_path, &build_minimal_particle_json("ex10_spark"));

    let mut world = seed_world();
    seed_sprite(&mut world, "ex10_spark");
    let mut meshes = ParticleMeshRegistry::new();
    meshes.insert("tri", triangle(6.0));
    world.insert_resource(meshes);

    let initial = ParticleConfig::load(&cfg_path).unwrap();
    let id = world
        .get_resource_mut::<ParticleConfigRegistry>()
        .unwrap()
        .register("trail".into(), cfg_path.clone(), initial);

    write(&cfg_path, &build_minimal_mesh_particle_json("ghost_mesh"));
    reload_particle("trail", &cfg_path, &mut world).unwrap();

    let reg = world.get_resource::<ParticleConfigRegistry>().unwrap();
    let cfg = reg.get(id).unwrap();
    assert_eq!(
        cfg.render,
        ParticleRender::Quad,
        "unknown-mesh reload must be rejected and leave last-known-good"
    );
    assert_eq!(cfg.sprite, "ex10_spark");
}

#[test]
fn load_all_merged_populates_loaded_manifest_resource() {
    // Merge step is renderer-free; end-to-end composition lives in core tests.
    let empty: &[PathBuf] = &[];
    let merged = tungsten_core::assets::ResolvedManifest::load_and_merge_many(empty)
        .expect("empty merge should succeed");
    let mut world = seed_world();
    world.insert_resource(tungsten_core::assets::LoadedManifest::new(merged));

    let resource = world
        .get_resource::<tungsten_core::assets::LoadedManifest>()
        .expect("LoadedManifest resource missing");
    assert!(resource.as_resolved().sprites.is_empty());
}

#[test]
fn in_place_shrink_uv_spans_the_new_size() {
    // B3: a 64x64 cell reloaded in place with a 32x32 image keeps the image at
    // the cell's top-left. The entry's UV must span that image, (new_w - 1,
    // new_h - 1) texels inside the half-texel inset, as a fresh pack produces;
    // the UV of the whole cell draws it squeezed into the smaller quad.
    let page = tungsten_core::assets::AtlasPage {
        width: 512,
        height: 256,
    };
    let cell = tungsten_core::assets::PackedSprite {
        id: "s".to_string(),
        page: 0,
        x: 128,
        y: 64,
        width: 64,
        height: 64,
    };
    let uv = super::atlas::quad_uv(&cell, page, [32, 32], None);
    let texels = |a: f32, b: f32, size: u32| (b - a) * size as f32;
    let span = [
        texels(uv.min[0], uv.max[0], page.width),
        texels(uv.min[1], uv.max[1], page.height),
    ];
    assert!(
        (span[0] - 31.0).abs() < 1e-3 && (span[1] - 31.0).abs() < 1e-3,
        "UV spans {span:?} texels; a fresh 32x32 pack spans [31.0, 31.0]"
    );
    let origin = [uv.min[0] * 512.0, uv.min[1] * 256.0];
    assert!(
        (origin[0] - 128.5).abs() < 1e-3 && (origin[1] - 64.5).abs() < 1e-3,
        "UV starts at texel {origin:?}, not the cell's inset corner"
    );
}

#[allow(dead_code)]
fn _touch_imports(_layer: TilemapLayer) {}

#[test]
fn fonts_load_in_sorted_id_order() {
    let mut manifest = ResolvedManifest::default();
    let ids = ["sans_bold", "mono", "zeta", "sans", "alpha", "mono_bold"];
    for id in ids {
        manifest.fonts.insert(
            id.to_string(),
            tungsten_core::assets::ResolvedFont {
                path: PathBuf::from(format!("{id}.ttf")),
            },
        );
    }
    let mut sorted = ids;
    sorted.sort_unstable();
    let order: Vec<&str> = font_load_order(&manifest)
        .into_iter()
        .map(String::as_str)
        .collect();
    assert_eq!(order, sorted);
}

// ---- M46: ui themes and nine-slice insets ----

fn theme_json(text_color: &str) -> String {
    format!(r#"{{ "tokens": {{ "colors": {{ "text": "{text_color}" }} }} }}"#)
}

/// A manifest whose `ui_themes` are `themes` (ID, file text), written under
/// `dir`, with `sans` and `mono` families declared.
fn theme_manifest(dir: &Path, themes: &[(&str, &str)]) -> ResolvedManifest {
    let mut manifest = ResolvedManifest::default();
    for family in ["sans", "mono"] {
        manifest.font_families.insert(
            family.to_string(),
            tungsten_core::assets::ResolvedFontFamily::new(vec![family.to_string()]),
        );
    }
    for (id, text) in themes {
        let path = dir.join("ui").join("themes").join(format!("{id}.json"));
        write(&path, text);
        manifest.ui_themes.insert(
            (*id).to_string(),
            tungsten_core::assets::ResolvedUiTheme { path },
        );
    }
    manifest
}

#[test]
fn the_theme_token_check_accepts_the_engine_family() {
    let dir = tempdir();
    let manifest = theme_manifest(&dir, &[]);
    let mut theme = Theme::default();
    theme.tokens.fonts.mono = crate::ENGINE_FONT_ID.to_string();
    theme.tokens.fonts.heading = "display".to_string();
    assert_eq!(
        unknown_font_tokens(&theme, &manifest),
        [("heading", "display")],
        "engine_mono is the engine's; sans is the manifest's"
    );
}

#[test]
fn ui_themes_load_into_the_registry_with_their_paths() {
    let dir = tempdir();
    let manifest = theme_manifest(&dir, &[("dark", &theme_json("#ff0000")), ("light", "{}")]);
    let mut world = World::new();
    load_ui_themes(&manifest, &mut world).unwrap();
    let registry = world.get_resource::<UiThemeRegistry>().unwrap();
    assert_eq!(registry.ids(), ["dark", "light"]);
    assert_eq!(
        registry.get("dark").unwrap().tokens.colors.text,
        [255, 0, 0, 255]
    );
    assert_eq!(registry.get("light"), Some(&Theme::default()));
    let paths = world.get_resource::<UiThemePaths>().unwrap();
    assert_eq!(
        paths.id_for_path(&manifest.ui_themes["dark"].path),
        Some("dark")
    );
    assert_eq!(paths.id_for_path(Path::new("elsewhere.json")), None);

    let bad = theme_manifest(&dir, &[("broken", "{ \"kinds\": { \"progress\": {} } }")]);
    let err = load_ui_themes(&bad, &mut world).unwrap_err();
    assert!(err.to_string().contains("ui theme 'broken'"), "{err}");
}

#[test]
fn reloading_the_applied_theme_restyles_the_tree_and_another_does_not() {
    let dir = tempdir();
    let manifest = theme_manifest(
        &dir,
        &[
            ("dark", &theme_json("#ff0000")),
            ("light", &theme_json("#000000")),
        ],
    );
    let mut world = World::new();
    load_ui_themes(&manifest, &mut world).unwrap();
    let dark = world
        .get_resource::<UiThemeRegistry>()
        .unwrap()
        .get("dark")
        .unwrap()
        .clone();
    let mut tree = UiTree::new();
    tree.add_root(
        tungsten_core::ui::UiLayer::Game,
        tungsten_core::ui::LayoutStyle::default(),
    );
    tree.set_theme_asset("dark", dark);
    tree.clear_paint_dirty();
    let epoch = tree.theme_epoch();
    world.insert_resource(tree);

    // The applied theme's file changes: the registry and the tree follow.
    let dark_path = manifest.ui_themes["dark"].path.clone();
    write(&dark_path, &theme_json("#00ff00"));
    reload_ui_theme("dark", &dark_path, &mut world).unwrap();
    let tree = world.get_resource::<UiTree>().unwrap();
    assert_eq!(tree.theme_epoch(), epoch.next());
    assert!(tree.is_paint_dirty());
    assert!(tree.is_layout_dirty());
    assert_eq!(tree.theme().tokens.colors.text, [0, 255, 0, 255]);
    assert_eq!(tree.theme_id(), Some("dark"));
    assert_eq!(
        world
            .get_resource::<UiThemeRegistry>()
            .unwrap()
            .get("dark")
            .unwrap()
            .tokens
            .colors
            .text,
        [0, 255, 0, 255]
    );

    // Another theme's file changes: the registry follows, the tree does not.
    world
        .get_resource_mut::<UiTree>()
        .unwrap()
        .clear_paint_dirty();
    let light_path = manifest.ui_themes["light"].path.clone();
    write(&light_path, &theme_json("#0000ff"));
    reload_ui_theme("light", &light_path, &mut world).unwrap();
    let tree = world.get_resource::<UiTree>().unwrap();
    assert_eq!(tree.theme_epoch(), epoch.next());
    assert!(!tree.is_paint_dirty());
    assert_eq!(
        world
            .get_resource::<UiThemeRegistry>()
            .unwrap()
            .get("light")
            .unwrap()
            .tokens
            .colors
            .text,
        [0, 0, 255, 255]
    );

    // A bad file keeps the previous theme, in the registry and on the tree.
    write(&dark_path, "{ not json");
    reload_ui_theme("dark", &dark_path, &mut world).unwrap();
    let tree = world.get_resource::<UiTree>().unwrap();
    assert_eq!(tree.theme_epoch(), epoch.next());
    assert_eq!(tree.theme().tokens.colors.text, [0, 255, 0, 255]);
    assert_eq!(
        world
            .get_resource::<UiThemeRegistry>()
            .unwrap()
            .get("dark")
            .unwrap()
            .tokens
            .colors
            .text,
        [0, 255, 0, 255]
    );
}

#[test]
fn a_manifest_reload_adds_a_new_theme_and_keeps_a_removed_one() {
    let dir = tempdir();
    let first = theme_manifest(&dir, &[("dark", &theme_json("#ff0000"))]);
    let mut world = World::new();
    load_ui_themes(&first, &mut world).unwrap();

    let second = theme_manifest(&dir, &[("light", "{}"), ("broken", "[]")]);
    reload_ui_themes_from_manifest(&second, &mut world);
    let registry = world.get_resource::<UiThemeRegistry>().unwrap();
    assert_eq!(
        registry.ids(),
        ["dark", "light"],
        "the removed theme stays, the new one loads, the broken one does not"
    );
    assert_eq!(
        registry.get("dark").unwrap().tokens.colors.text,
        [255, 0, 0, 255],
        "an existing entry keeps its theme"
    );
    let paths = world.get_resource::<UiThemePaths>().unwrap();
    assert_eq!(
        paths.id_for_path(&second.ui_themes["light"].path),
        Some("light")
    );
}

#[test]
fn nine_slice_insets_apply_once_per_change_and_move_the_sprite_epoch() {
    let mut world = seed_world();
    seed_sprite(&mut world, "frame");
    let registry = world.get_resource_mut::<AssetRegistry>().unwrap();
    let epoch = registry.sprite_epoch();
    assert!(apply_nine_slice(registry, "frame", Some([4, 4, 4, 4])));
    assert_eq!(registry.sprite_epoch(), epoch + 1);
    assert_eq!(
        registry.get_sprite("frame").unwrap().nine_slice,
        Some([4, 4, 4, 4])
    );
    assert!(
        !apply_nine_slice(registry, "frame", Some([4, 4, 4, 4])),
        "equal insets change nothing"
    );
    assert_eq!(registry.sprite_epoch(), epoch + 1);
    assert!(apply_nine_slice(registry, "frame", None));
    assert_eq!(registry.sprite_epoch(), epoch + 2);
    assert!(!apply_nine_slice(registry, "missing", Some([1, 1, 1, 1])));
    assert_eq!(registry.sprite_epoch(), epoch + 2);
}

/// A game component the scene tests register.
#[derive(Debug, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Health {
    max: u32,
}

/// A marker whose definition hides the entity, overriding the entry's
/// `visible`.
#[derive(serde::Deserialize)]
struct Hidden;

fn scene_world() -> World {
    let mut world = seed_world();
    world.insert_resource(tungsten_core::CommandBuffer::new());
    world.register_component::<Health>("health");
    world.register_component_with(
        "hidden",
        |_: Hidden, _: &tungsten_core::SpawnContext<'_>| {
            (tungsten_core::Visibility { visible: false },)
        },
    );
    world
}

fn scene_from(world: &World, src: &str) -> tungsten_core::assets::SceneData {
    let dir = tempdir();
    let path = dir.join("scene.json");
    write(&path, src);
    let data = load_scene(world, &path);
    fs::remove_dir_all(&dir).unwrap();
    data.unwrap()
}

fn flush(world: &mut World) {
    let buf = world
        .remove_resource::<tungsten_core::CommandBuffer>()
        .unwrap();
    world.flush(buf);
    world.insert_resource(tungsten_core::CommandBuffer::new());
}

#[test]
fn a_scene_entry_spawns_its_components_beside_its_fields() {
    use crate::state::SceneEntity;
    use tungsten_core::{Transform, Visibility};

    let mut world = scene_world();
    let data = scene_from(
        &world,
        r#"{ "entities": [ {
            "transform": { "position": [3.0, 4.0] },
            "components": { "health": { "max": 12 } }
        } ] }"#,
    );
    spawn_scene(&mut world, &data, "gameplay");
    flush(&mut world);

    let spawned: Vec<_> = world
        .query::<(&Health, &Transform, &Visibility, &SceneEntity)>()
        .map(|(health, transform, visibility, scene)| {
            (
                health.max,
                transform.position,
                visibility.visible,
                scene.state_id,
            )
        })
        .collect();
    assert_eq!(spawned, [(12, glam::Vec2::new(3.0, 4.0), true, "gameplay")]);
}

#[test]
fn a_component_overrides_a_field_of_the_same_type() {
    use tungsten_core::Visibility;

    let mut world = scene_world();
    let data = scene_from(
        &world,
        r#"{ "entities": [ {
            "transform": { "position": [0.0, 0.0] },
            "visible": true,
            "components": { "hidden": null }
        } ] }"#,
    );
    spawn_scene(&mut world, &data, "gameplay");
    flush(&mut world);
    let visible: Vec<_> = world.query::<&Visibility>().map(|v| v.visible).collect();
    assert_eq!(visible, [false]);
}

#[test]
fn an_unregistered_component_panics_before_anything_is_queued() {
    let mut world = scene_world();
    // Checked against another World's registry, so it skipped this one's.
    let mut other = World::new();
    other.register_component::<Health>("helth");
    let data = scene_from(
        &other,
        r#"{ "entities": [ {
            "transform": { "position": [0.0, 0.0] },
            "sprite": { "asset_id": "never" },
            "components": { "helth": { "max": 1 } }
        } ] }"#,
    );
    let payload = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        spawn_scene(&mut world, &data, "gameplay");
    }))
    .expect_err("an unknown component must panic");
    let message = payload
        .downcast_ref::<String>()
        .cloned()
        .unwrap_or_default();
    assert_eq!(message, "scene entities[0]: unknown component `helth`");
    assert!(
        world
            .get_resource::<tungsten_core::CommandBuffer>()
            .unwrap()
            .is_empty()
    );
    assert!(
        world
            .get_resource::<AssetRegistry>()
            .unwrap()
            .sprite_id("never")
            .is_none(),
        "no sprite name interned"
    );
}

#[test]
fn load_scene_checks_against_the_worlds_registry() {
    let dir = tempdir();
    let path = dir.join("scene.json");
    write(
        &path,
        r#"{ "entities": [ {
            "transform": { "position": [0.0, 0.0] },
            "components": { "health": { "max": 1 } }
        } ] }"#,
    );
    let unregistered = load_scene(&World::new(), &path).unwrap_err().to_string();
    assert!(
        unregistered.ends_with("entities[0]: unknown component `health`"),
        "{unregistered}"
    );
    assert!(load_scene(&scene_world(), &path).is_ok());
    fs::remove_dir_all(&dir).unwrap();
}

/// A state that loads and spawns a scene file on enter.
struct SceneState(PathBuf);

impl crate::state::GameState for SceneState {
    fn id(&self) -> crate::state::StateId {
        "scene"
    }

    fn on_enter(&mut self, ctx: &mut crate::state::StateContext) {
        let data = load_scene(ctx.world, &self.0).unwrap();
        spawn_scene(ctx.world, &data, "scene");
    }

    fn on_exit(&mut self, _ctx: &mut crate::state::StateContext) {}

    fn update(&mut self, _world: &mut World) {}
}

#[test]
fn an_app_registered_component_spawns_from_a_scene_and_leaves_with_its_state() {
    use crate::state::StateStack;

    let dir = tempdir();
    let path = dir.join("scene.json");
    write(
        &path,
        r#"{ "entities": [ {
            "transform": { "position": [0.0, 0.0] },
            "components": { "health": { "max": 30 } }
        } ] }"#,
    );
    let mut app = crate::App::new(tungsten_core::Config::default()).unwrap();
    app.register_component::<Health>("health");
    app.world_mut()
        .resource_mut::<StateStack>()
        .request_push(SceneState(path));
    let mut harness = crate::testing::Harness::new(app);
    harness.step(1);
    let healths: Vec<_> = harness.world().query::<&Health>().map(|h| h.max).collect();
    assert_eq!(healths, [30]);

    harness
        .world_mut()
        .resource_mut::<StateStack>()
        .request_pop();
    harness.step(1);
    assert_eq!(harness.world().query::<&Health>().count(), 0);
    fs::remove_dir_all(&dir).unwrap();
}

/// A world with the umbrella's scene components.
fn umbrella_components_world() -> World {
    let mut world = seed_world();
    world.insert_resource(tungsten_core::CommandBuffer::new());
    register_extract_components(&mut world);
    register_squash_stretch(&mut world);
    register_particle_emitter(&mut world);
    world
}

#[test]
fn the_umbrella_components_spawn_with_their_values() {
    use tungsten_core::{
        Easing, Light, LightKind, ParallaxLayer, ParticleEmitter, ParticleEmitterState,
        SpriteSquashStretch, SquashTrigger, TilemapInstance,
    };

    let mut world = umbrella_components_world();
    let dir = tempdir();
    let config_path = dir.join("embers.json");
    write(&config_path, &build_minimal_particle_json("spark"));
    let config = ParticleConfig::load(&config_path).unwrap();
    fs::remove_dir_all(&dir).unwrap();
    let embers = world.resource_mut::<ParticleConfigRegistry>().register(
        "embers".into(),
        config_path,
        config,
    );
    world
        .resource_mut::<TilemapRegistry>()
        .insert("arena".into(), TilemapData::new(16, 16, 1, 1));
    let data = scene_from(
        &world,
        r#"{ "entities": [
            { "transform": { "position": [7.0, 9.0] }, "components": {
                "particle_emitter": { "config": "embers", "seed": 9 },
                "tilemap": { "id": "arena" }
            } },
            { "transform": { "position": [0.0, 0.0] }, "components": {
                "particle_emitter": { "config": "embers" }
            } },
            { "transform": { "position": [0.0, 0.0] }, "components": {
                "light": { "kind": "point", "radius": 40.0, "color": [1.0, 0.5, 0.0], "intensity": 2.0, "priority": 3 },
                "parallax_layer": { "scroll_factor": [0.5, 0.25] },
                "squash_stretch": { "on": "on_land", "amount": [1.3, 0.7], "duration": 0.2, "easing": "cubic_out" }
            } },
            { "transform": { "position": [0.0, 0.0] }, "components": {
                "light": { "kind": "directional", "angle": 1.5, "color": [0.2, 0.2, 0.2] },
                "squash_stretch": { "on": "manual", "amount": [1.1, 1.1], "duration": 0.5 }
            } }
        ] }"#,
    );
    spawn_scene(&mut world, &data, "gameplay");
    flush(&mut world);

    let mut emitters: Vec<_> = world
        .query::<(&ParticleEmitter, &ParticleEmitterState)>()
        .map(|(emitter, state)| (emitter.config, emitter.seed_override, state.first_tick_done))
        .collect();
    emitters.sort_by_key(|emitter| emitter.1);
    assert_eq!(emitters, [(embers, None, false), (embers, Some(9), false)]);
    let maps: Vec<_> = world
        .query::<&TilemapInstance>()
        .map(|map| (map.id.clone(), map.origin))
        .collect();
    assert_eq!(
        maps,
        [("arena".to_owned(), glam::Vec2::new(7.0, 9.0))],
        "the entry's position is the map's top-left"
    );

    let mut lights: Vec<Light> = world.query::<&Light>().copied().collect();
    lights.sort_by(|a, b| a.intensity.total_cmp(&b.intensity));
    assert_eq!(
        lights,
        [
            Light {
                kind: LightKind::Directional { angle: 1.5 },
                color: glam::Vec3::new(0.2, 0.2, 0.2),
                intensity: 1.0,
                priority: 0,
            },
            Light {
                kind: LightKind::Point { radius: 40.0 },
                color: glam::Vec3::new(1.0, 0.5, 0.0),
                intensity: 2.0,
                priority: 3,
            },
        ]
    );
    let layers: Vec<ParallaxLayer> = world.query::<&ParallaxLayer>().copied().collect();
    assert_eq!(layers, [ParallaxLayer::new(glam::Vec2::new(0.5, 0.25))]);
    let mut squashes: Vec<SpriteSquashStretch> =
        world.query::<&SpriteSquashStretch>().copied().collect();
    squashes.sort_by(|a, b| a.duration.total_cmp(&b.duration));
    assert_eq!(
        squashes,
        [
            SpriteSquashStretch {
                on: SquashTrigger::OnLand,
                amount: glam::Vec2::new(1.3, 0.7),
                duration: 0.2,
                easing: Easing::CubicOut,
            },
            SpriteSquashStretch {
                on: SquashTrigger::Manual,
                amount: glam::Vec2::new(1.1, 1.1),
                duration: 0.5,
                easing: Easing::Linear,
            },
        ]
    );
}

#[test]
fn a_cone_light_parses_its_beam_and_refuses_bad_values() {
    use tungsten_core::{Light, LightKind};
    let mut world = umbrella_components_world();
    let data = scene_from(
        &world,
        r#"{ "entities": [
            { "transform": { "position": [3.0, 4.0] }, "components": {
                "light": { "kind": "cone", "radius": 80.0, "facing": 1.5707964, "spread": 0.8,
                           "color": [1.0, 0.8, 0.5], "intensity": 1.5, "priority": 2 }
            } }
        ] }"#,
    );
    spawn_scene(&mut world, &data, "gameplay");
    flush(&mut world);
    let lights: Vec<Light> = world.query::<&Light>().copied().collect();
    let mut cone = Light::cone(glam::Vec3::new(1.0, 0.8, 0.5), 80.0, 1.570_796_4, 0.8);
    cone.intensity = 1.5;
    cone.priority = 2;
    assert_eq!(lights, [cone]);
    // A quarter turn is 16,384 steps; 0.8 rad is 64.9 of the half turn's
    // 255, rounded to 65.
    assert_eq!(
        cone.kind,
        LightKind::Cone {
            radius: 80.0,
            facing: 16_384,
            spread: 65
        }
    );
    for (value, expected) in [
        (
            r#"{ "kind": "cone", "radius": 0.0, "facing": 0.0, "spread": 1.0, "color": [1.0, 1.0, 1.0] }"#,
            "`radius` must be finite and > 0 (got 0)",
        ),
        (
            r#"{ "kind": "cone", "radius": 9.0, "facing": 1e40, "spread": 1.0, "color": [1.0, 1.0, 1.0] }"#,
            "`facing` must be finite (got inf)",
        ),
        (
            r#"{ "kind": "cone", "radius": 9.0, "facing": 0.0, "spread": 0.0, "color": [1.0, 1.0, 1.0] }"#,
            "`spread` must be finite, > 0 and <= π (got 0)",
        ),
        (
            r#"{ "kind": "cone", "radius": 9.0, "facing": 0.0, "spread": 3.5, "color": [1.0, 1.0, 1.0] }"#,
            "`spread` must be finite, > 0 and <= π (got 3.5)",
        ),
        (
            r#"{ "kind": "cone", "radius": 9.0, "spread": 1.0, "color": [1.0, 1.0, 1.0] }"#,
            "missing field `facing`",
        ),
        (
            r#"{ "kind": "cone", "radius": 9.0, "facing": 0.0, "spread": 1.0, "color": [1.0, 1.0, 1.0], "angle": 1 }"#,
            "unknown field `angle`",
        ),
    ] {
        let src = format!(
            r#"{{ "entities": [ {{ "transform": {{ "position": [0.0, 0.0] }}, "components": {{ "light": {value} }} }} ] }}"#
        );
        let dir = tempdir();
        let path = dir.join("scene.json");
        write(&path, &src);
        let err = load_scene(&world, &path).unwrap_err().to_string();
        fs::remove_dir_all(&dir).unwrap();
        assert!(err.contains(expected), "{value}: {err}");
    }
}

#[test]
fn the_umbrella_components_reject_bad_values() {
    let world = umbrella_components_world();
    let cases = [
        (
            "light",
            r#"{ "kind": "point", "radius": 0.0, "color": [1.0, 1.0, 1.0] }"#,
            "`radius` must be finite and > 0 (got 0)",
        ),
        (
            "light",
            r#"{ "kind": "point", "radius": 4.0, "color": [1.0, -0.1, 1.0] }"#,
            "`color` channels must be finite and >= 0 (got [1, -0.1, 1])",
        ),
        (
            "light",
            r#"{ "kind": "directional", "angle": 0.0, "color": [1.0, 1.0, 1.0], "intensity": -1.0 }"#,
            "`intensity` must be finite and >= 0 (got -1)",
        ),
        (
            "light",
            r#"{ "kind": "directional", "angle": 1e40, "color": [1.0, 1.0, 1.0] }"#,
            "`angle` must be finite (got inf)",
        ),
        (
            "light",
            r#"{ "kind": "spot", "radius": 4.0, "color": [1.0, 1.0, 1.0] }"#,
            "unknown variant `spot`",
        ),
        (
            "light",
            r#"{ "kind": "point", "radius": 4.0, "color": [1.0, 1.0, 1.0], "falloff": 2 }"#,
            "unknown field `falloff`",
        ),
        (
            "light",
            r#"{ "kind": "point", "radius": 4.0 }"#,
            "missing field `color`",
        ),
        (
            "light",
            r#"{ "kind": "point", "radius": 4.0, "color": [1.0, 1.0, 1.0], "priority": 256 }"#,
            "invalid value: integer `256`, expected u8",
        ),
        (
            "light",
            r#"{ "kind": "directional", "angle": 0.0, "color": [1.0, 1.0, 1.0], "priority": -1 }"#,
            "invalid value: integer `-1`, expected u8",
        ),
        (
            "light",
            r#"{ "kind": "point", "radius": 4.0, "color": [1.0, 1.0, 1.0], "priority": 1.5 }"#,
            "invalid type: floating point `1.5`, expected u8",
        ),
        (
            "parallax_layer",
            r#"{ "scroll_factor": [1e40, 0.0] }"#,
            "`scroll_factor` must be finite (got [inf, 0])",
        ),
        (
            "parallax_layer",
            r#"{ "scroll_factor": [1.0, 1.0], "depth": 2 }"#,
            "unknown field `depth`",
        ),
        (
            "squash_stretch",
            r#"{ "on": "on_land", "amount": [1.0, 0.0], "duration": 0.2 }"#,
            "`amount` must be finite and > 0 on both axes (got [1, 0])",
        ),
        (
            "squash_stretch",
            r#"{ "on": "on_land", "amount": [1.2, 0.8], "duration": 0.0 }"#,
            "`duration` must be finite and > 0 (got 0)",
        ),
        (
            "squash_stretch",
            r#"{ "on": "on_jump", "amount": [1.2, 0.8], "duration": 0.2 }"#,
            "unknown variant `on_jump`",
        ),
        (
            "squash_stretch",
            r#"{ "on": "on_land", "amount": [1.2, 0.8], "duration": 0.2, "easing": "wobbly" }"#,
            "unknown variant `wobbly`",
        ),
        (
            "particle_emitter",
            r#"{ "config": "embers" }"#,
            "field `config`: unknown particle config `embers`",
        ),
        (
            "particle_emitter",
            r#"{ "config": "embers", "rate": 2 }"#,
            "unknown field `rate`",
        ),
        (
            "particle_emitter",
            r#"{ "seed": 2 }"#,
            "missing field `config`",
        ),
        (
            "particle_emitter",
            r#"{ "config": "embers", "seed": -1 }"#,
            "field `seed`: invalid value: integer `-1`",
        ),
        (
            "tilemap",
            r#"{ "id": "cave" }"#,
            "field `id`: unknown tilemap `cave`",
        ),
        (
            "tilemap",
            r#"{ "id": "cave", "layer": 1 }"#,
            "unknown field `layer`",
        ),
    ];
    for (name, value, expected) in cases {
        let src = format!(
            r#"{{ "entities": [ {{ "transform": {{ "position": [0.0, 0.0] }}, "components": {{ "{name}": {value} }} }} ] }}"#
        );
        let dir = tempdir();
        let path = dir.join("scene.json");
        write(&path, &src);
        let err = load_scene(&world, &path).unwrap_err().to_string();
        fs::remove_dir_all(&dir).unwrap();
        assert!(
            err.contains(&format!("entities[0]: component `{name}`")) && err.contains(expected),
            "{name} {value}: {err}"
        );
    }
}

#[test]
fn a_scene_naming_the_four_engine_components_spawns_them_and_steps_the_bodies() {
    use crate::state::StateStack;
    use tungsten_core::{Light, ParallaxLayer, Position, RigidBody, SpriteSquashStretch};

    let dir = tempdir();
    let path = dir.join("scene.json");
    write(
        &path,
        r#"{ "entities": [
            { "transform": { "position": [100.0, 50.0] }, "components": {
                "rigid_body": { "kind": "dynamic", "shape": { "kind": "circle", "radius": 4.0 },
                                "velocity": [60.0, 0.0] },
                "light": { "kind": "point", "radius": 30.0, "color": [1.0, 1.0, 1.0] },
                "parallax_layer": { "scroll_factor": [1.0, 1.0] },
                "squash_stretch": { "on": "on_land", "amount": [1.2, 0.8], "duration": 0.1 }
            } },
            { "transform": { "position": [-200.0, 50.0] }, "components": {
                "rigid_body": { "kind": "static", "shape": { "kind": "aabb", "half_extents": [16.0, 4.0] } }
            } }
        ] }"#,
    );
    let mut app = crate::App::new(tungsten_core::Config::default()).unwrap();
    app.world_mut()
        .resource_mut::<StateStack>()
        .request_push(SceneState(path));
    let mut harness = crate::testing::Harness::new(app);
    harness.step(1);
    let world = harness.world();
    assert_eq!(world.query::<&Light>().count(), 1);
    assert_eq!(world.query::<&ParallaxLayer>().count(), 1);
    assert_eq!(world.query::<&SpriteSquashStretch>().count(), 1);
    let bodies = |world: &World| {
        let mut bodies: Vec<(bool, glam::Vec2)> = world
            .query::<(&RigidBody, &Position)>()
            .map(|(body, position)| (body.inv_mass > 0.0, position.0))
            .collect();
        bodies.sort_by_key(|body| body.0);
        bodies
    };
    let spawned = bodies(world);
    assert_eq!(spawned.len(), 2);

    harness.step(1);
    let stepped = bodies(harness.world());
    let (still, moving) = (stepped[0], stepped[1]);
    assert_eq!(still, spawned[0], "the static body stays");
    assert!(
        moving.1.x > spawned[1].1.x,
        "{moving:?} after {:?}",
        spawned[1]
    );
    assert_eq!(moving.1.y, spawned[1].1.y);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn load_sounds_gives_a_sound_its_manifest_bus_and_voice_limit() {
    let dir = tempdir();
    let blip =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/kit/shooter/sounds/blip.ogg");
    fs::copy(&blip, dir.join("blip.ogg")).unwrap();
    write(
        &dir.join("manifest.json"),
        r#"{"sounds": {
            "theme": {"path": "blip.ogg", "looping": true, "volume": 0.4, "bus": "music"},
            "hit": {"path": "blip.ogg", "volume": 0.8, "max_voices": 3}
        }}"#,
    );
    let manifest = ResolvedManifest::load(dir.join("manifest.json")).unwrap();
    let mut world = World::new();
    load_sounds(&manifest, &mut world).unwrap();
    let sounds = world.resource::<SoundRegistry>();
    let theme = sounds.get_by_id("theme").unwrap();
    let hit = sounds.get_by_id("hit").unwrap();
    assert_eq!(
        (sounds.get_bus(theme), sounds.get_max_voices(theme)),
        (tungsten_core::AudioBus::Music, 64)
    );
    assert_eq!(
        (sounds.get_bus(hit), sounds.get_max_voices(hit)),
        (tungsten_core::AudioBus::Effects, 3)
    );
    assert!(sounds.get_looping(theme) && (sounds.get_volume(hit) - 0.8).abs() < 1e-6);
}

#[test]
fn the_loader_inserts_physics_names_and_a_reload_replaces_them() {
    use glam::Vec2;
    use tungsten_core::physics::{PhysicsLayers, PhysicsMaterial, PhysicsMaterials, RigidBody};
    use tungsten_core::schedule::{Plugin, Schedule};

    // A manifest naming a layer and a material, and a prefab naming both.
    let dir = tempdir();
    write(
        &dir.join("prefabs/crate.json"),
        r#"{ "components": { "rigid_body": { "kind": "dynamic",
            "shape": { "kind": "aabb", "half_extents": [8.0, 8.0] },
            "layers": ["walls"], "material": "ice" } } }"#,
    );
    let root = dir.join("manifest.json");
    write(
        &root,
        r#"{ "physics_layers": { "walls": 3 },
             "physics_materials": { "ice": { "friction": 0.05, "restitution": 0.25 } },
             "prefabs": { "crate": { "path": "prefabs/crate.json" } } }"#,
    );
    let manifest = ResolvedManifest::load(&root).unwrap();
    let mut world = seed_world();
    tungsten_core::physics::PhysicsPlugin.build(&mut Schedule::new(), &mut world);
    // Before the names load, the prefab names what the World lacks.
    assert!(load_prefabs(&manifest, &mut world).is_err());
    load_physics_names(&manifest, &mut world);
    load_prefabs(&manifest, &mut world).unwrap();
    let ice = PhysicsMaterial {
        friction: 0.05,
        restitution: 0.25,
        rolling: 0.0,
    };
    assert_eq!(world.resource::<PhysicsLayers>().bit("walls"), Some(1 << 3));
    let materials = world.resource::<PhysicsMaterials>();
    assert_eq!((materials.get("ice"), materials.version()), (Some(ice), 0));
    let spawned = world.spawn_prefab("crate", Vec2::ZERO).unwrap();
    let body = *world.get::<RigidBody>(spawned).unwrap();
    assert_eq!(
        (body.layers, body.friction, body.restitution),
        (1 << 3, 0.05, 0.25)
    );

    // A reload replaces both, the materials' version moving on.
    let mut next = ResolvedManifest::default();
    next.physics_layers.insert("water".to_owned(), 5);
    next.physics_materials.insert(
        "mud".to_owned(),
        PhysicsMaterial {
            friction: 0.9,
            ..PhysicsMaterial::default()
        },
    );
    load_physics_names(&next, &mut world);
    let layers = world.resource::<PhysicsLayers>();
    assert_eq!(
        (layers.bit("walls"), layers.bit("water")),
        (None, Some(1 << 5))
    );
    let materials = world.resource::<PhysicsMaterials>();
    assert_eq!(materials.get("ice"), None);
    assert_eq!(materials.get("mud").map(|mud| mud.friction), Some(0.9));
    assert_eq!(materials.version(), 1);
}

/// Four 16 × 16 cells, each one colour, as a 32 × 32 sheet at `dir/walk.png`
/// and as four files `dir/walk_<n>.png`; the colour of cell `n`.
fn write_walk_frames(dir: &Path, shade: u8) -> [[u8; 4]; 4] {
    let colours = [
        [shade, 0, 0, 255],
        [0, shade, 0, 255],
        [0, 0, shade, 255],
        [shade, shade, 0, 128],
    ];
    let mut sheet = image::RgbaImage::new(32, 32);
    for (n, colour) in colours.iter().enumerate() {
        let (cx, cy) = (n as u32 % 2 * 16, n as u32 / 2 * 16);
        for y in 0..16 {
            for x in 0..16 {
                sheet.put_pixel(cx + x, cy + y, image::Rgba(*colour));
            }
        }
        image::RgbaImage::from_pixel(16, 16, image::Rgba(*colour))
            .save(dir.join(format!("walk_{n}.png")))
            .unwrap();
    }
    sheet.save(dir.join("walk.png")).unwrap();
    colours
}

#[test]
fn a_sheets_frames_pack_as_their_own_images_would() {
    let dir = tempdir();
    write_walk_frames(&dir, 200);
    let sheet = dir.join("sheet.json");
    write(
        &sheet,
        r#"{"sheets": {"walk": {"path": "walk.png", "frame": [16, 16]}}}"#,
    );
    let files = dir.join("files.json");
    write(
        &files,
        r#"{"sprites": {
            "walk_0": {"path": "walk_0.png"}, "walk_1": {"path": "walk_1.png"},
            "walk_2": {"path": "walk_2.png"}, "walk_3": {"path": "walk_3.png"}
        }}"#,
    );
    let pack = |manifest: &Path| {
        let manifest = ResolvedManifest::load(manifest).unwrap();
        let (world, target) = load_on(&manifest, HeadlessTarget::of_side(256));
        let atlas = world.resource::<AtlasRegistry>();
        assert!(atlas.linear_pages.is_empty());
        let mut placed: Vec<_> = atlas
            .packed
            .values()
            .map(|p| (p.id.clone(), p.page, p.x, p.y, p.width, p.height))
            .collect();
        placed.sort();
        let pages = atlas.nearest_pages.iter();
        let pages: Vec<_> = pages.map(|page| target.pages[page].clone()).collect();
        let sizes: Vec<_> = pages.iter().map(|page| page.size).collect();
        let albedo: Vec<_> = pages.into_iter().map(|page| page.picture).collect();
        (sizes, placed, albedo)
    };
    let (sheet_pages, sheet_placed, sheet_albedo) = pack(&sheet);
    let (file_pages, file_placed, file_albedo) = pack(&files);
    assert_eq!(sheet_placed.len(), 4);
    assert_eq!(sheet_pages, file_pages);
    assert_eq!(sheet_placed, file_placed, "the same cells, so the same UVs");
    assert!(sheet_albedo == file_albedo, "the same pixels on the pages");
}

#[test]
fn a_sheet_edit_crops_every_frame_from_one_decode() {
    let dir = tempdir();
    write_walk_frames(&dir, 200);
    // The edit: every cell a new shade, cut from one decode of the file.
    let colours = write_walk_frames(&dir, 90);
    let rects: Vec<_> = (0..4)
        .map(|n| Some([n % 2 * 16, n / 2 * 16, 16, 16]))
        .chain([Some([24, 24, 16, 16])])
        .collect();
    let cuts = super::atlas::reload_cuts(&dir.join("walk.png"), None, None, &rects, |_, why| {
        panic!("no sibling: {why}")
    })
    .unwrap();
    for (n, colour) in colours.iter().enumerate() {
        let cut = cuts[n].as_ref().expect("a cell inside the image");
        assert_eq!((cut.width, cut.height), (16, 16));
        assert!(cut.rgba.chunks(4).all(|texel| texel == colour), "frame {n}");
        assert!(cut.normal.is_none() && cut.emissive.is_none());
    }
    assert!(
        cuts[4].is_none(),
        "a frame that leaves the image cuts nothing"
    );
}

/// A 16-bit mono WAV of `samples` samples at 8 kHz.
fn write_wav(path: &Path, samples: u32) {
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

/// A game folder with a manifest of every kind a plan has a unit for, a
/// sheet among its sprites and a boot group; the manifest's path.
fn plan_game(boot: &str) -> PathBuf {
    let dir = tempdir();
    write_walk_frames(&dir, 200);
    image::RgbaImage::from_pixel(8, 12, image::Rgba([9, 9, 9, 255]))
        .save(dir.join("hero.png"))
        .unwrap();
    image::RgbaImage::new(24, 6)
        .save(dir.join("panel.png"))
        .unwrap();
    write(
        &dir.join("run.json"),
        r#"{"looping": true, "frames": [{"sprite": "walk_0", "duration_ms": 100}, {"sprite": "walk_3", "duration_ms": 100}]}"#,
    );
    write(
        &dir.join("idle.json"),
        r#"{"looping": false, "frames": [{"sprite": "hero", "duration_ms": 50}]}"#,
    );
    write(&dir.join("sans.ttf"), "not parsed headless");
    write_wav(&dir.join("step.wav"), 400);
    write_wav(&dir.join("hum.wav"), 900);
    write(&dir.join("level.tmj"), &build_minimal_tmj("walk_1"));
    write(
        &dir.join("spark.json"),
        &build_minimal_particle_json("hero"),
    );
    let manifest = dir.join("manifest.json");
    write(
        &manifest,
        &format!(
            r#"{{
                "sprites": {{"hero": {{"path": "hero.png"}}, "panel": {{"path": "panel.png", "filter": "linear"}}}},
                "sheets": {{"walk": {{"path": "walk.png", "frame": [16, 16], "anchor": [8, 15]}}}},
                "animations": {{"run": {{"path": "run.json"}}, "idle": {{"path": "idle.json"}}}},
                "fonts": {{"sans": {{"path": "sans.ttf"}}}},
                "sounds": {{"step": {{"path": "step.wav"}}, "hum": {{"path": "hum.wav", "looping": true}}}},
                "tilemaps": {{"level": {{"path": "level.tmj"}}}},
                "particles": {{"spark": {{"path": "spark.json"}}}}
                {boot}
            }}"#
        ),
    );
    manifest
}

/// What a load leaves in the World, as text that does not hang on map
/// order: every sprite and page, animation, sound, map, particle config and
/// font.
fn loaded(world: &World, manifest: &ResolvedManifest) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    let sprites = world.resource::<AssetRegistry>();
    let mut names: Vec<&str> = sprites.sprite_names().collect();
    names.sort_unstable();
    for name in names {
        let s = sprites.get_sprite(name).unwrap();
        let id = sprites.sprite_id(name).unwrap().index();
        let _ = writeln!(
            out,
            "sprite {name} #{id} {:?} {:?} {}x{} {:?} {:?} {:?} {:?}",
            s.atlas, s.uv, s.width, s.height, s.filter, s.lit_atlas, s.rect, s.anchor
        );
    }
    let atlas = world.resource::<AtlasRegistry>();
    let mut sizes: Vec<_> = atlas
        .page_sizes
        .iter()
        .map(|(h, p)| (h.0, p.width, p.height))
        .collect();
    sizes.sort_unstable();
    let mut packed: Vec<_> = atlas
        .packed
        .values()
        .map(|p| (p.id.clone(), p.page, p.x, p.y, p.width, p.height))
        .collect();
    packed.sort();
    let _ = writeln!(
        out,
        "pages {:?} {:?} {sizes:?}\npacked {packed:?}",
        atlas.nearest_pages, atlas.linear_pages
    );
    let animations = world.resource::<AnimationRegistry>();
    let mut ids: Vec<&str> = animations.ids().collect();
    ids.sort_unstable();
    for id in ids {
        let _ = writeln!(
            out,
            "animation {id} {}",
            animations.get(id).unwrap().frames.len()
        );
    }
    let sounds = world.resource::<SoundRegistry>();
    let mut ids: Vec<&String> = manifest.sounds.keys().collect();
    ids.sort();
    for id in ids {
        let handle = sounds.get_by_id(id).unwrap();
        let _ = writeln!(
            out,
            "sound {id} {} {} {}",
            sounds.get(handle).unwrap().samples.len(),
            sounds.get_volume(handle),
            sounds.get_looping(handle)
        );
    }
    let maps = world.resource::<TilemapRegistry>();
    let mut ids: Vec<&str> = maps.ids().collect();
    ids.sort_unstable();
    let particles = world.resource::<ParticleConfigRegistry>();
    let mut configs: Vec<&str> = particles.names().collect();
    configs.sort_unstable();
    let fonts = world.resource::<FontRegistry>();
    let _ = writeln!(
        out,
        "maps {ids:?} particles {configs:?} sans {}",
        fonts.contains_id("sans")
    );
    out
}

/// A World as a window's start builds it, for a load to land in.
fn load_world() -> World {
    let mut app = crate::App::new(tungsten_core::Config::default()).unwrap();
    std::mem::take(app.world_mut())
}

#[test]
fn a_plan_lists_load_alls_units_in_order() {
    let manifest = ResolvedManifest::load(plan_game("")).unwrap();
    let path = |name: &str| manifest.sprites[name].path.clone();
    let mut world = load_world();
    let plan = LoadPlan::new(manifest.clone(), &mut world);
    let mut files = vec![path("hero"), path("panel"), path("walk_0")];
    files.sort();
    let mut expected: Vec<LoadUnit> = files.into_iter().map(LoadUnit::Sprites).collect();
    expected.extend([
        LoadUnit::Pack(FilterMode::Nearest),
        LoadUnit::Pack(FilterMode::Linear),
        LoadUnit::Animation("idle".into()),
        LoadUnit::Animation("run".into()),
        LoadUnit::Font("sans".into()),
        LoadUnit::FontFamilies,
        LoadUnit::Themes,
        LoadUnit::Shaders,
        LoadUnit::Materials,
        LoadUnit::PostEffects,
        LoadUnit::Sound("hum".into()),
        LoadUnit::Sound("step".into()),
        LoadUnit::Tilemap("level".into()),
        LoadUnit::ParticleMeshes,
        LoadUnit::Particles,
        LoadUnit::PhysicsNames,
        LoadUnit::Prefabs,
        LoadUnit::CrossChecks,
    ]);
    assert_eq!(plan.units(), expected.as_slice());
    assert_eq!(plan.done(), 0);
    // Every name, sheet frames included, is interned before any unit, in
    // sorted order.
    let sprites = world.resource::<AssetRegistry>();
    let ids: Vec<u32> = ["hero", "panel", "walk_0", "walk_3"]
        .iter()
        .map(|name| sprites.sprite_id(name).unwrap().index())
        .collect();
    assert!(ids.windows(2).all(|pair| pair[0] < pair[1]), "{ids:?}");
}

#[test]
fn a_plan_run_in_slices_registers_and_packs_what_load_all_does() {
    let manifest = ResolvedManifest::load(plan_game("")).unwrap();
    // All at once, as `load_all` runs them.
    let mut at_once = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(manifest.clone(), &mut at_once);
    while plan.run_next_into(&mut at_once, &mut target).unwrap() {}
    // A slice of one unit each, the World handed back between them.
    let mut sliced = load_world();
    let mut sliced_target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(manifest.clone(), &mut sliced);
    let mut slices = 0;
    while !plan.is_finished() {
        assert!(plan.run_next_into(&mut sliced, &mut sliced_target).unwrap());
        slices += 1;
    }
    assert!(!plan.run_next_into(&mut sliced, &mut sliced_target).unwrap());
    assert_eq!(slices, plan.units().len());
    let text = loaded(&at_once, &manifest);
    assert_eq!(text, loaded(&sliced, &manifest));
    assert_eq!(target.uploads, sliced_target.uploads);
    // The pack's pages are the counter's from 0, the sheet's frames on them.
    assert!(text.contains("sprite walk_2 "), "{text}");
    assert_eq!(target.uploads[0], TextureHandle(0));
    let timings = plan.timings();
    assert!(timings.units >= timings.sprites + timings.sounds + timings.pack);
}

#[test]
fn a_load_measures_each_sprites_alpha_from_its_pixels() {
    use tungsten_core::SpriteAlpha;
    // `plan_game`'s sprites: an opaque file, a wholly clear one, and a sheet
    // whose fourth cell is half clear.
    let manifest_path = plan_game("");
    let dir = manifest_path.parent().unwrap().to_path_buf();
    // A cutout beside them: one clear texel in an opaque image.
    let mut hill = image::RgbaImage::from_pixel(4, 4, image::Rgba([5, 5, 5, 255]));
    hill.put_pixel(0, 0, image::Rgba([0, 0, 0, 0]));
    hill.save(dir.join("hero.png")).unwrap();
    let manifest = ResolvedManifest::load(&manifest_path).unwrap();
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(manifest, &mut world);
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    let sprites = world.resource::<AssetRegistry>();
    let alpha = |name: &str| sprites.get_sprite(name).unwrap().alpha;
    assert_eq!(alpha("hero"), SpriteAlpha::Cutout);
    assert_eq!(alpha("panel"), SpriteAlpha::Cutout, "every texel clear");
    // A sheet's frames are measured a frame, not a file.
    for frame in ["walk_0", "walk_1", "walk_2"] {
        assert_eq!(alpha(frame), SpriteAlpha::Opaque, "{frame}");
    }
    assert_eq!(alpha("walk_3"), SpriteAlpha::Blend);
    // The engine's white texel.
    assert_eq!(alpha(ENGINE_WHITE), SpriteAlpha::Opaque);
    // And where each one's texels are not clear: all of the hero but its
    // corner, so its whole box; none of the panel; all of a frame.
    let drawn = |name: &str| sprites.get_sprite(name).unwrap().drawn;
    assert_eq!(drawn("hero"), [0, 0, 4, 4]);
    assert_eq!(drawn("panel"), [0; 4]);
    assert_eq!(drawn("walk_3"), [0, 0, 16, 16]);
}

#[test]
fn a_load_measures_a_strips_clear_rows() {
    // Sixteen rows, the top five clear: the box a strip's batch is clipped
    // to starts at the sixth.
    let dir = tempdir();
    let mut strip = image::RgbaImage::new(8, 16);
    for y in 5..16 {
        for x in 0..8 {
            strip.put_pixel(x, y, image::Rgba([40, 60, 80, 255]));
        }
    }
    strip.save(dir.join("ridge.png")).unwrap();
    let manifest_path = dir.join("manifest.json");
    write(
        &manifest_path,
        r#"{"sprites": {"ridge": {"path": "ridge.png"}}}"#,
    );
    let manifest = ResolvedManifest::load(&manifest_path).unwrap();
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(manifest, &mut world);
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    let sprites = world.resource::<AssetRegistry>();
    let ridge = sprites.get_sprite("ridge").unwrap();
    assert_eq!(ridge.alpha, tungsten_core::SpriteAlpha::Cutout);
    assert_eq!(ridge.drawn, [0, 5, 8, 11]);
    assert_eq!(ridge.drawn_span(), ([0.0, 4.5 / 15.0], [1.0, 1.0]));
}

#[test]
fn a_reloads_cut_measures_as_the_edited_pixels() {
    use tungsten_core::SpriteAlpha;
    let dir = tempdir();
    write_walk_frames(&dir, 200);
    let rects: Vec<_> = (0..4)
        .map(|n| Some([n % 2 * 16, n / 2 * 16, 16, 16]))
        .collect();
    let cut = |dir: &Path| {
        super::atlas::reload_cuts(&dir.join("walk.png"), None, None, &rects, |_, why| {
            panic!("no sibling: {why}")
        })
        .unwrap()
    };
    let measured = |cuts: &[Option<super::atlas::Cut>]| -> Vec<SpriteAlpha> {
        cuts.iter()
            .map(|cut| SpriteAlpha::measure(&cut.as_ref().unwrap().rgba))
            .collect()
    };
    let before = measured(&cut(&dir));
    assert_eq!(
        before,
        [
            SpriteAlpha::Opaque,
            SpriteAlpha::Opaque,
            SpriteAlpha::Opaque,
            SpriteAlpha::Blend
        ]
    );
    // The edit: the first cell gains a clear texel, the fourth turns opaque.
    let mut sheet = image::open(dir.join("walk.png")).unwrap().to_rgba8();
    sheet.put_pixel(3, 3, image::Rgba([0, 0, 0, 0]));
    for y in 16..32 {
        for x in 16..32 {
            sheet.put_pixel(x, y, image::Rgba([7, 7, 7, 255]));
        }
    }
    sheet.save(dir.join("walk.png")).unwrap();
    assert_eq!(
        measured(&cut(&dir)),
        [
            SpriteAlpha::Cutout,
            SpriteAlpha::Opaque,
            SpriteAlpha::Opaque,
            SpriteAlpha::Opaque
        ]
    );
}

#[test]
fn the_boot_group_loads_first() {
    let with_group = ResolvedManifest::load(plan_game(
        r#", "boot": {"logo": "hero", "bar": "walk_1", "font": "sans"}"#,
    ))
    .unwrap();
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let plan = LoadPlan::new(with_group.clone(), &mut world);
    let assets = load_boot_group(plan.manifest(), &mut target, &mut TextureHandles::new()).unwrap();
    // Before any unit: the logo and the bar each on a reserved page of its
    // own, the bar cut from its sheet.
    assert_eq!(plan.done(), 0);
    let logo = assets.logo.unwrap();
    let bar = assets.bar.unwrap();
    assert_eq!(
        (logo.texture, logo.size),
        (TextureHandle(u32::MAX), [8, 12])
    );
    assert_eq!(
        (bar.texture, bar.size),
        (TextureHandle(u32::MAX - 1), [16, 16])
    );
    assert_eq!(assets.font.as_deref(), Some("sans"));
    assert_eq!(assets.pages(), [logo.texture, bar.texture]);
    assert_eq!(target.uploads, assets.pages());

    // The full load then registers and packs what a load without the group
    // does, under the counter's handles.
    let mut plan = plan;
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    let plain = ResolvedManifest::load(plan_game("")).unwrap();
    let mut plain_world = load_world();
    let mut plain_target = HeadlessTarget::default();
    let mut plain_plan = LoadPlan::new(plain.clone(), &mut plain_world);
    while plain_plan
        .run_next_into(&mut plain_world, &mut plain_target)
        .unwrap()
    {}
    // The two folders differ, so compare without the paths.
    assert_eq!(loaded(&world, &with_group), loaded(&plain_world, &plain));
    assert_eq!(target.uploads[2..], plain_target.uploads[..]);
}

#[test]
fn a_unit_that_fails_fails_the_plan() {
    let manifest_path = plan_game("");
    write(
        &manifest_path.with_file_name("run.json"),
        "{ not an animation",
    );
    let manifest = ResolvedManifest::load(&manifest_path).unwrap();
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(manifest, &mut world);
    let err = loop {
        match plan.run_next_into(&mut world, &mut target) {
            Ok(true) => {}
            Ok(false) => panic!("the plan ended without the broken animation's error"),
            Err(err) => break err,
        }
    };
    assert!(
        matches!(&plan.units()[plan.done()], LoadUnit::Animation(id) if id == "run"),
        "the failing unit is not counted done: {:?}",
        plan.units()[plan.done()]
    );
    assert!(format!("{err:#}").contains("run.json"), "{err:#}");
}

/// Two sounds loaded from a manifest at `dir`, as a window's load leaves
/// them: `step` at 0.8 on effects, `hum` looping on music with 2 voices.
fn sound_world(dir: &Path) -> World {
    write_wav(&dir.join("step.wav"), 400);
    write_wav(&dir.join("hum.wav"), 900);
    let manifest = dir.join("sounds.json");
    write(
        &manifest,
        r#"{"sounds": {"step": {"path": "step.wav", "volume": 0.8},
            "hum": {"path": "hum.wav", "looping": true, "bus": "music", "max_voices": 2}}}"#,
    );
    let mut world = load_world();
    load_sounds(&ResolvedManifest::load(&manifest).unwrap(), &mut world).unwrap();
    world
}

#[test]
fn a_manifest_reload_adds_sounds_and_refreshes_their_defaults() {
    let dir = tempdir();
    let mut world = sound_world(&dir);
    let sounds = world.resource::<SoundRegistry>();
    let (step, hum) = (
        sounds.get_by_id("step").unwrap(),
        sounds.get_by_id("hum").unwrap(),
    );
    let revision = sounds.revision();
    write_wav(&dir.join("chime.wav"), 300);
    let edited = dir.join("edited.json");
    write(
        &edited,
        r#"{"sounds": {"step": {"path": "step.wav", "volume": 0.5, "max_voices": 4},
            "hum": {"path": "hum.wav", "looping": false, "bus": "effects"},
            "chime": {"path": "chime.wav", "bus": "music"}}}"#,
    );
    let removed =
        reload::reload_manifest_sounds(&ResolvedManifest::load(&edited).unwrap(), &mut world);
    assert!(removed.is_empty());
    let sounds = world.resource::<SoundRegistry>();
    // The kept sounds keep their handles and take their entries.
    assert_eq!(sounds.get_by_id("step"), Some(step));
    assert_eq!(
        (sounds.get_volume(step), sounds.get_max_voices(step)),
        (0.5, 4)
    );
    assert_eq!(sounds.get_by_id("hum"), Some(hum));
    assert!(!sounds.get_looping(hum));
    assert_eq!(sounds.get_bus(hum), tungsten_core::AudioBus::Effects);
    assert_eq!(sounds.get_max_voices(hum), 64);
    // The new one registers, on its path, with its entry.
    let chime = sounds.get_by_id("chime").expect("a new sound registers");
    assert_eq!(sounds.get(chime).unwrap().samples.len(), 300);
    assert_eq!(sounds.get_bus(chime), tungsten_core::AudioBus::Music);
    let chime_path = dir.join("chime.wav").canonicalize().unwrap();
    assert_eq!(sounds.id_for_path(&chime_path), Some("chime"));
    assert!(sounds.revision() > revision, "the app restarts the audio");

    // An edit to a sound's file decodes it again under its handle.
    write_wav(&dir.join("step.wav"), 1_000);
    let step_path = dir.join("step.wav").canonicalize().unwrap();
    assert!(reload::reload_sound(&step_path, &mut world));
    let sounds = world.resource::<SoundRegistry>();
    assert_eq!(sounds.get(step).unwrap().samples.len(), 1_000);
    assert_eq!(sounds.get_volume(step), 0.5);
    assert!(!reload::reload_sound(&dir.join("none.wav"), &mut world));
}

#[test]
fn a_removed_sound_stays_and_warns() {
    let dir = tempdir();
    let mut world = sound_world(&dir);
    let hum = world.resource::<SoundRegistry>().get_by_id("hum").unwrap();
    let edited = dir.join("edited.json");
    write(
        &edited,
        r#"{"sounds": {"step": {"path": "step.wav", "volume": 0.8}}}"#,
    );
    let removed =
        reload::reload_manifest_sounds(&ResolvedManifest::load(&edited).unwrap(), &mut world);
    assert_eq!(removed, ["hum"], "warned once, by ID");
    let sounds = world.resource::<SoundRegistry>();
    assert_eq!(
        sounds.get_by_id("hum"),
        Some(hum),
        "it stays, as a removed sprite does"
    );
    assert_eq!(sounds.get(hum).unwrap().samples.len(), 900);
    assert!(sounds.get_looping(hum));
}

#[test]
fn an_unknown_frame_sound_fails_the_load() {
    let manifest_path = plan_game("");
    write(
        &manifest_path.with_file_name("run.json"),
        r#"{"looping": true, "frames": [
            {"sprite": "walk_0", "duration_ms": 100, "sound": "step"},
            {"sprite": "walk_3", "duration_ms": 100, "sound": "squeak"}
        ]}"#,
    );
    let manifest = ResolvedManifest::load(&manifest_path).unwrap();
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(manifest, &mut world);
    let err = loop {
        match plan.run_next_into(&mut world, &mut target) {
            Ok(true) => {}
            Ok(false) => panic!("the load took a frame naming an unknown sound"),
            Err(err) => break err,
        }
    };
    assert_eq!(
        plan.units()[plan.done()],
        LoadUnit::CrossChecks,
        "checked once the sounds load"
    );
    assert!(
        err.to_string()
            .contains("frame 1 references unknown sound ID 'squeak'"),
        "{err}"
    );

    // A reload naming an unknown sound keeps the previous clip.
    let path = manifest_path.with_file_name("idle.json");
    write(
        &path,
        r#"{"looping": false, "frames": [{"sprite": "hero", "duration_ms": 50, "sound": "nope"}]}"#,
    );
    let before = world
        .resource::<AnimationRegistry>()
        .get("idle")
        .unwrap()
        .frames
        .len();
    reload::reload_animation("idle", &path, &mut world).unwrap();
    let idle = world.resource::<AnimationRegistry>().get("idle").unwrap();
    assert_eq!(idle.frames.len(), before);
    assert!(idle.frames[0].sound.is_none());
}

#[test]
fn engine_white_takes_an_id_after_the_manifests() {
    let manifest = ResolvedManifest::load(plan_game("")).unwrap();
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(manifest.clone(), &mut world);
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    let sprites = world.resource::<AssetRegistry>();
    // The manifest's names keep their sorted IDs; the white texel follows.
    let mut names: Vec<&String> = manifest.sprites.keys().collect();
    names.sort();
    for (index, name) in names.iter().enumerate() {
        assert_eq!(
            sprites.sprite_id(name).unwrap().index() as usize,
            index,
            "{name}"
        );
    }
    let white = sprites.sprite_id(ENGINE_WHITE).unwrap();
    assert_eq!(white.index() as usize, names.len());
    let texel = sprites.sprite(white).unwrap();
    assert_eq!((texel.width, texel.height), (1, 1));
    assert_eq!(
        (texel.filter, texel.uv, texel.lit_atlas),
        (FilterMode::Nearest, UvRect::FULL, None)
    );
    // Its texture, made after every page, is the target's last upload.
    assert_eq!(target.uploads.last(), Some(&texel.atlas));
    // The reserved glow follows the manifest's materials, on its shader.
    let materials = world.resource::<MaterialRegistry>();
    let glow = materials.get(ENGINE_GLOW).expect("engine_glow");
    assert_eq!(materials.shader_name_for_id(glow), Some("glow"));
    assert_eq!(
        materials.defaults_for_id(glow).unwrap().f32s,
        engine_glow_defaults().f32s
    );
}

#[test]
fn a_manifest_engine_glow_material_fails_the_load() {
    let dir = tempdir();
    write(
        &dir.join("tint.wgsl"),
        "@fragment fn fs_main() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
    );
    image::RgbaImage::new(2, 2)
        .save(dir.join("dot.png"))
        .unwrap();
    for (section, wanted) in [
        (
            r#""materials": { "engine_glow": { "shader": "tint" } }"#,
            "material 'engine_glow' is reserved",
        ),
        (
            r#""sprites": { "engine_white": { "path": "dot.png" } }"#,
            "sprite 'engine_white' is reserved",
        ),
    ] {
        let manifest = dir.join("manifest.json");
        write(
            &manifest,
            &format!(r#"{{ "shaders": {{ "tint": {{ "path": "tint.wgsl" }} }}, {section} }}"#),
        );
        let manifest = ResolvedManifest::load(&manifest).unwrap();
        let mut world = load_world();
        let mut target = HeadlessTarget::default();
        let mut plan = LoadPlan::new(manifest, &mut world);
        let err = plan.run_next_into(&mut world, &mut target).unwrap_err();
        assert!(format!("{err:#}").contains(wanted), "{err:#}");
        assert_eq!(plan.done(), 0, "before any unit");
        assert!(target.uploads.is_empty(), "nothing uploaded");
    }
}

#[test]
fn the_hit_flash_material_loads_without_a_manifest_entry() {
    let manifest = ResolvedManifest::load(plan_game("")).unwrap();
    assert!(!manifest.materials.contains_key("damage_flash"));
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(manifest.clone(), &mut world);
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    let materials = world.resource::<MaterialRegistry>();
    let glow = materials.get(ENGINE_GLOW).expect("engine_glow");
    let flash = materials.get("damage_flash").expect("the engine's flash");
    assert_eq!(flash.0, glow.0 + 1, "after the stock glow");
    assert_eq!(materials.shader_name_for_id(flash), Some("damage_flash"));
    assert_eq!(
        materials.defaults_for_id(flash).unwrap().vec4[0],
        [1.0, 0.2, 0.1, 1.0]
    );
    // Allocated again, it keeps its ID.
    let mut again = world.resource::<MaterialRegistry>().clone();
    assert_eq!(allocate_hit_flash(&manifest, &mut again), Some(flash));
    // The headless harness finds it too.
    let mut harness =
        crate::testing::Harness::new(crate::App::new(tungsten_core::Config::default()).unwrap());
    harness.load_manifest(plan_game("")).unwrap();
    let materials = harness.world().resource::<MaterialRegistry>();
    assert!(materials.get("damage_flash").is_some(), "a headless load");
}

#[test]
fn a_manifest_hit_flash_material_is_kept() {
    let dir = tempdir();
    write(
        &dir.join("tint.wgsl"),
        "@fragment fn fs_main() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
    );
    let manifest = dir.join("manifest.json");
    write(
        &manifest,
        r#"{ "shaders": { "tint": { "path": "tint.wgsl" } },
            "materials": { "damage_flash": { "shader": "tint",
                "uniform_defaults": { "vec4": [[0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 0.0, 0.0],
                    [0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0]] } } } }"#,
    );
    let manifest = ResolvedManifest::load(&manifest).unwrap();
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(manifest.clone(), &mut world);
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    let materials = world.resource::<MaterialRegistry>();
    let flash = materials.get("damage_flash").expect("the manifest's");
    assert_eq!(flash.0, 0, "the manifest's ID, before the glow");
    assert_eq!(materials.shader_name_for_id(flash), Some("tint"));
    assert_eq!(
        materials.defaults_for_id(flash).unwrap().vec4[0],
        [0.0, 0.0, 1.0, 1.0],
        "its own colour"
    );
    let mut harness =
        crate::testing::Harness::new(crate::App::new(tungsten_core::Config::default()).unwrap());
    harness.load_manifest(dir.join("manifest.json")).unwrap();
    let materials = harness.world().resource::<MaterialRegistry>();
    let flash = materials.get("damage_flash").unwrap();
    assert_eq!(
        materials.shader_name_for_id(flash),
        Some("tint"),
        "headless too"
    );
}

#[test]
fn a_manifest_reload_warns_of_no_reserved_entry() {
    let dir = tempdir();
    write(
        &dir.join("tint.wgsl"),
        "@fragment fn fs_main() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
    );
    image::RgbaImage::new(2, 2)
        .save(dir.join("dot.png"))
        .unwrap();
    let manifest = dir.join("manifest.json");
    write(
        &manifest,
        r#"{ "shaders": { "tint": { "path": "tint.wgsl" } },
            "materials": { "tinted": { "shader": "tint" } },
            "sprites": { "dot": { "path": "dot.png" } } }"#,
    );
    let manifest = ResolvedManifest::load(&manifest).unwrap();
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(manifest, &mut world);
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    // A new graph that lists nothing: the game's sprite and material warn,
    // the engine's own entries, which no manifest lists, do not.
    let mut lines = reload::removed_warnings(&world, &ResolvedManifest::default());
    lines.sort();
    assert_eq!(
        lines,
        [
            "Manifest reload: material 'tinted' removed — keeping stale",
            "Manifest reload: sprite 'dot' removed — keeping stale",
        ],
        "a reload dropping the game's entries warns of them alone, not of the engine's"
    );
}

// ---- redo 7.20: screen files ----

/// Writes `screens` (ID, file text) under `dir` and lists them in
/// `manifest`'s `ui_screens`.
fn add_screens(manifest: &mut ResolvedManifest, dir: &Path, screens: &[(&str, &str)]) {
    for (id, text) in screens {
        let path = dir.join("ui").join("screens").join(format!("{id}.json"));
        write(&path, text);
        manifest.ui_screens.insert(
            (*id).to_string(),
            tungsten_core::assets::manifest::ResolvedUiScreen { path },
        );
    }
}

const PAUSE: &str = r#"{"version": 1, "root": {"kind": "screen", "width": 260,
    "children": [{"kind": "button", "key": "resume", "text": "Resume", "on": "pop"}]}}"#;

#[test]
fn screen_files_load_in_the_themes_unit() {
    let plain = ResolvedManifest::load(plan_game("")).unwrap();
    let mut screens = plain.clone();
    let dir = tempdir();
    add_screens(&mut screens, &dir, &[("pause", PAUSE), ("over", PAUSE)]);
    let units = |manifest: &ResolvedManifest| {
        let mut world = load_world();
        LoadPlan::new(manifest.clone(), &mut world).units().to_vec()
    };
    assert_eq!(
        units(&screens),
        units(&plain),
        "screens add no unit to the plan"
    );
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(screens.clone(), &mut world);
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    assert_eq!(
        world.resource::<UiScreenRegistry>().ids(),
        ["over", "pause"]
    );
    let paths = world.resource::<UiScreenPaths>();
    assert_eq!(
        paths.id_for_path(&screens.ui_screens["pause"].path),
        Some("pause")
    );
}

#[test]
fn a_manifest_without_screens_inserts_no_screen_resource() {
    let manifest = ResolvedManifest::load(plan_game("")).unwrap();
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(manifest, &mut world);
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    assert!(!world.has_resource::<UiScreenRegistry>());
    assert!(!world.has_resource::<UiScreenPaths>());
    assert!(
        world.has_resource::<UiThemeRegistry>(),
        "the themes' as ever"
    );
}

#[test]
fn a_bad_screen_file_fails_the_load() {
    let mut manifest = ResolvedManifest::default();
    let dir = tempdir();
    let bad = r#"{"version": 1, "root": {"kind": "screen", "width": 1, "childern": []}}"#;
    add_screens(&mut manifest, &dir, &[("pause", PAUSE), ("broken", bad)]);
    let mut world = World::new();
    let error = load_ui_screens(&manifest, &mut world)
        .expect_err("a bad file fails")
        .to_string();
    assert!(
        error.starts_with("Failed to load ui screen 'broken': invalid ui screen"),
        "{error}"
    );
    assert!(error.contains("root.childern: unknown field"), "{error}");
}

#[test]
fn a_screen_reload_rebuilds_every_live_screen_of_its_file() {
    let dir = tempdir();
    let mut manifest = ResolvedManifest::default();
    add_screens(&mut manifest, &dir, &[("pause", PAUSE)]);
    let mut world = World::new();
    world.insert_resource(UiTree::new());
    load_ui_screens(&manifest, &mut world).unwrap();
    let built = [(); 2].map(|()| screen_build::build(&mut world, "pause").expect("built"));
    let path = manifest.ui_screens["pause"].path.clone();
    write(&path, &PAUSE.replace("Resume", "Continue"));
    let errors = reload_json_files(&[path], &mut world, false);
    assert!(errors.is_empty(), "{errors:?}");
    for screen in built {
        assert_eq!(screen_build::revision(&world, screen.root), Some(1));
        let resume = screen_build::node(&world, screen.root, "resume").expect("rebuilt");
        assert_eq!(world.resource::<UiTree>().plain_text(resume), "Continue");
    }
}

#[test]
fn a_screen_file_that_fails_keeps_the_previous_screen() {
    let dir = tempdir();
    let mut manifest = ResolvedManifest::default();
    add_screens(&mut manifest, &dir, &[("pause", PAUSE)]);
    let mut world = World::new();
    world.insert_resource(UiTree::new());
    load_ui_screens(&manifest, &mut world).unwrap();
    let built = screen_build::build(&mut world, "pause").expect("built");
    let resume = screen_build::node(&world, built.root, "resume").unwrap();
    let path = manifest.ui_screens["pause"].path.clone();
    write(
        &path,
        r#"{"version": 1, "root": {"kind": "screen", "widht": 1}}"#,
    );
    reload_json_files(&[path], &mut world, false);
    assert_eq!(screen_build::revision(&world, built.root), Some(0));
    assert!(
        world.resource::<UiTree>().contains(resume),
        "the screen stands"
    );
    let kept = world.resource::<UiScreenRegistry>().get("pause").unwrap();
    assert_eq!(
        kept,
        &tungsten_core::ui::ScreenFile::from_json(PAUSE).unwrap()
    );
}

/// A bare root for another file to take in, holding a label `key`.
fn strip(key: &str, text: &str) -> String {
    format!(
        r#"{{"version": 1, "root": {{"kind": "root", "layer": "game_popup",
            "children": [{{"kind": "label", "key": "{key}", "text": "{text}"}}]}}}}"#
    )
}

/// A screen that includes `rail`, then holds a label `key`.
fn page(key: &str) -> String {
    format!(
        r#"{{"version": 1, "root": {{"kind": "screen", "width": 260, "children": [
            {{"kind": "include", "screen": "rail"}}, {{"kind": "label", "key": "{key}", "text": "own"}}]}}}}"#
    )
}

#[test]
fn a_screen_that_does_not_link_fails_the_load() {
    let dir = tempdir();
    let mut manifest = ResolvedManifest::default();
    add_screens(&mut manifest, &dir, &[("body", &page("list"))]);
    let mut world = World::new();
    let error = load_ui_screens(&manifest, &mut world).expect_err("no rail");
    assert_eq!(
        error.to_string(),
        "Failed to load ui screen 'body': root.children[0].screen: no ui screen 'rail' to include"
    );
    add_screens(&mut manifest, &dir, &[("rail", &strip("tab", "Body"))]);
    load_ui_screens(&manifest, &mut world).unwrap();
    let body = world.resource::<UiScreenRegistry>().get("body").unwrap();
    assert_eq!(body.keys(), ["tab", "list"]);
}

#[test]
fn an_included_files_reload_rebuilds_the_screens_that_include_it() {
    let dir = tempdir();
    let mut manifest = ResolvedManifest::default();
    let files = [
        ("body", page("list")),
        ("rail", strip("tab", "Body")),
        ("pause", PAUSE.into()),
    ];
    for (id, text) in &files {
        add_screens(&mut manifest, &dir, &[(id, text)]);
    }
    let mut world = World::new();
    world.insert_resource(UiTree::new());
    load_ui_screens(&manifest, &mut world).unwrap();
    let [body, pause] =
        ["body", "pause"].map(|id| screen_build::build(&mut world, id).expect("built").root);
    let path = |id: &str| manifest.ui_screens[id].path.clone();
    let text = |world: &World, key: &str| {
        let node = screen_build::node(world, body, key).expect("built");
        world.resource::<UiTree>().plain_text(node).clone()
    };

    write(&path("rail"), &strip("tab", "Skills"));
    assert_eq!(
        reload_json_files(&[path("rail")], &mut world, false),
        [""; 0]
    );
    assert_eq!(text(&world, "tab"), "Skills");
    assert_eq!(screen_build::revision(&world, pause), Some(0), "it alone");

    // A key that goes from one file to another in one save is in both for
    // no reload.
    write(&path("rail"), &strip("list", "List"));
    write(&path("body"), &page("tab"));
    let both = [path("body"), path("rail")];
    assert_eq!(reload_json_files(&both, &mut world, false), [""; 0]);
    assert_eq!(
        (text(&world, "list"), text(&world, "tab")),
        ("List".into(), "own".into())
    );

    // One that does not load holds back the others of its save, or the key
    // that went to it would be in neither.
    write(&path("body"), &page("law"));
    write(&path("rail"), "{");
    let errors = reload_json_files(&both, &mut world, false);
    let kept = "; keeping the previous screens until they are saved together again";
    assert!(errors.len() == 1 && errors[0].ends_with(kept), "{errors:?}");
    assert_eq!(text(&world, "tab"), "own");

    // Files that do not link keep the last ones that did.
    write(&path("rail"), &strip("tab", "Law"));
    let errors = reload_json_files(&[path("rail")], &mut world, false);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("key 'tab' is used twice"), "{errors:?}");
    assert!(errors[0].ends_with("until it is saved again"), "{errors:?}");
    assert_eq!(text(&world, "list"), "List");
    let kept = world.resource::<UiScreenRegistry>().get("body").unwrap();
    assert_eq!(kept.keys(), ["list", "tab"]);
}

#[test]
fn a_manifest_reload_drops_a_new_screen_that_does_not_link() {
    let dir = tempdir();
    let mut manifest = ResolvedManifest::default();
    add_screens(&mut manifest, &dir, &[("pause", PAUSE)]);
    let mut world = World::new();
    load_ui_screens(&manifest, &mut world).unwrap();
    add_screens(
        &mut manifest,
        &dir,
        &[("body", &page("list")), ("law", PAUSE)],
    );
    reload_ui_screens_from_manifest(&manifest, &mut world);
    let ids = |world: &World| world.resource::<UiScreenRegistry>().ids().join(" ");
    assert_eq!(ids(&world), "law pause");
    add_screens(&mut manifest, &dir, &[("rail", &strip("tab", "Body"))]);
    reload_ui_screens_from_manifest(&manifest, &mut world);
    assert_eq!(
        ids(&world),
        "body law pause rail",
        "once what it takes in is there"
    );
}

#[test]
fn a_manifest_reload_loads_a_new_screen() {
    let dir = tempdir();
    let mut manifest = ResolvedManifest::default();
    add_screens(&mut manifest, &dir, &[("pause", PAUSE)]);
    let mut world = World::new();
    load_ui_screens(&manifest, &mut world).unwrap();
    let mut grown = manifest.clone();
    add_screens(&mut grown, &dir, &[("over", PAUSE)]);
    reload_ui_screens_from_manifest(&grown, &mut world);
    assert_eq!(
        world.resource::<UiScreenRegistry>().ids(),
        ["over", "pause"]
    );
    let over = &grown.ui_screens["over"].path;
    assert_eq!(
        world.resource::<UiScreenPaths>().id_for_path(over),
        Some("over")
    );
    // A graph that never listed screens inserts nothing.
    let mut bare = World::new();
    reload_ui_screens_from_manifest(&ResolvedManifest::default(), &mut bare);
    assert!(!bare.has_resource::<UiScreenRegistry>() && !bare.has_resource::<UiScreenPaths>());
}

#[test]
fn points_reach_the_registry_on_every_path() {
    let dir = tempdir();
    write_walk_frames(&dir, 200);
    let manifest = dir.join("sheet.json");
    write(
        &manifest,
        r#"{"sheets": {"walk": {"path": "walk.png", "frame": [16, 16], "points": {"hand": [[3, 9], [4, 9]]}}}}"#,
    );
    let resolved = ResolvedManifest::load(&manifest).unwrap();
    // Packed: each frame registers with its points.
    let world = headless(&resolved);
    let sprites = world.resource::<AssetRegistry>();
    let hands = ["walk_0", "walk_1", "walk_2", "walk_3"]
        .map(|id| sprites.get_sprite(id).unwrap().point("hand"));
    assert_eq!(
        hands,
        [Some([3.0, 9.0]), Some([4.0, 9.0]), None, None],
        "frame by frame"
    );
    // Checked headless: the metadata path registers them.
    let mut registry = AssetRegistry::new();
    for (id, sprite) in &resolved.sprites {
        super::check::register_metadata(
            &mut registry,
            id,
            sprite,
            (32, 32),
            TextureHandle(0),
            false,
        );
    }
    let point = |registry: &AssetRegistry, id: &str| registry.get_sprite(id).unwrap().point("hand");
    assert_eq!(point(&registry, "walk_1"), Some([4.0, 9.0]));
    assert_eq!(point(&registry, "walk_2"), None);
    // A reload that moves a point sets it once, the epoch moving with it.
    let moved = [("hand".to_string(), [6.0, 10.0])].into();
    let epoch = registry.sprite_epoch();
    assert!(apply_points(&mut registry, "walk_1", &moved));
    assert_eq!(point(&registry, "walk_1"), Some([6.0, 10.0]));
    assert!(registry.sprite_epoch() > epoch);
    assert!(!apply_points(&mut registry, "walk_1", &moved), "unchanged");
    assert!(!apply_points(&mut registry, "missing", &moved));
}

#[test]
fn boxes_reach_the_registry_on_every_path() {
    let dir = tempdir();
    write_walk_frames(&dir, 200);
    let manifest = dir.join("sheet.json");
    write(
        &manifest,
        r#"{"sheets": {"walk": {"path": "walk.png", "frame": [16, 16],
            "boxes": {"body": [4, 2, 8, 14], "hurt": [[3, 3, 6, 9], [4, 3, 6, 9]]}}}}"#,
    );
    let resolved = ResolvedManifest::load(&manifest).unwrap();
    // Packed: each frame registers with its boxes.
    let world = headless(&resolved);
    let sprites = world.resource::<AssetRegistry>();
    let hurts = ["walk_0", "walk_1", "walk_2", "walk_3"].map(|id| sprites.sprite_box(id, "hurt"));
    assert_eq!(
        hurts,
        [
            Some([3.0, 3.0, 6.0, 9.0]),
            Some([4.0, 3.0, 6.0, 9.0]),
            None,
            None
        ],
        "frame by frame"
    );
    // Checked headless: the metadata path registers them, read back.
    let mut registry = AssetRegistry::new();
    for (id, sprite) in &resolved.sprites {
        super::check::register_metadata(
            &mut registry,
            id,
            sprite,
            (32, 32),
            TextureHandle(0),
            false,
        );
    }
    assert_eq!(
        registry.sprite_box("walk_1", "hurt"),
        Some([4.0, 3.0, 6.0, 9.0])
    );
    assert_eq!(registry.sprite_box("walk_2", "hurt"), None);
    assert_eq!(
        registry.sprite_box("walk_3", "body"),
        Some([4.0, 2.0, 8.0, 14.0])
    );
    // A manifest reload that moves a box sets it once, the epoch moving
    // with it; the reloaded manifest's boxes are what it applies.
    write(
        &manifest,
        r#"{"sheets": {"walk": {"path": "walk.png", "frame": [16, 16],
            "boxes": {"body": [4, 2, 8, 14], "hurt": [[3, 3, 6, 9], [5, 4, 6, 8]]}}}}"#,
    );
    let reloaded = ResolvedManifest::load(&manifest).unwrap();
    let moved = &reloaded.sprites["walk_1"].boxes;
    let epoch = registry.sprite_epoch();
    assert!(apply_boxes(&mut registry, "walk_1", moved));
    assert_eq!(
        registry.sprite_box("walk_1", "hurt"),
        Some([5.0, 4.0, 6.0, 8.0])
    );
    assert!(registry.sprite_epoch() > epoch);
    assert!(!apply_boxes(&mut registry, "walk_1", moved), "unchanged");
    assert!(!apply_boxes(
        &mut registry,
        "walk_0",
        &reloaded.sprites["walk_0"].boxes
    ));
    assert!(!apply_boxes(&mut registry, "missing", moved));
}

#[test]
fn draw_height_a_scene_gives_it_and_a_height_not_finite_is_refused() {
    use tungsten_core::DrawHeight;

    let mut world = umbrella_components_world();
    let data = scene_from(
        &world,
        r#"{ "entities": [
            { "transform": { "position": [0.0, 0.0] }, "components": { "draw_height": 24 } },
            { "transform": { "position": [0.0, 0.0] }, "components": { "draw_height": -4.5 } }
        ] }"#,
    );
    spawn_scene(&mut world, &data, "gameplay");
    flush(&mut world);
    let mut heights: Vec<f32> = world
        .query::<&DrawHeight>()
        .map(|height| height.0)
        .collect();
    heights.sort_by(f32::total_cmp);
    assert_eq!(heights, [-4.5, 24.0]);

    for (value, expected) in [
        ("1e40", "`draw_height` must be finite (got inf)"),
        (r#""high""#, "invalid type: string"),
        (r#"{ "height": 4 }"#, "invalid type: map"),
    ] {
        let src = format!(
            r#"{{ "entities": [ {{ "transform": {{ "position": [0.0, 0.0] }}, "components": {{ "draw_height": {value} }} }} ] }}"#
        );
        let dir = tempdir();
        let path = dir.join("scene.json");
        write(&path, &src);
        let err = load_scene(&world, &path).unwrap_err().to_string();
        fs::remove_dir_all(&dir).unwrap();
        assert!(err.contains(expected), "{value}: {err}");
    }
}

#[test]
fn view_focus_a_scene_gives_its_box_and_fade_and_refuses_one_out_of_range() {
    use tungsten_core::ViewFocus;

    let mut world = umbrella_components_world();
    let data = scene_from(
        &world,
        r#"{ "entities": [
            { "transform": { "position": [0.0, 0.0] }, "components": { "view_focus": {} } },
            { "transform": { "position": [0.0, 0.0] }, "components": {
                "view_focus": { "size": [32, 80], "fade": 0.5 }
            } }
        ] }"#,
    );
    spawn_scene(&mut world, &data, "gameplay");
    flush(&mut world);
    let mut focuses: Vec<ViewFocus> = world.query::<&ViewFocus>().copied().collect();
    focuses.sort_by(|a, b| a.fade.total_cmp(&b.fade));
    assert_eq!(
        focuses,
        [
            ViewFocus::default(),
            ViewFocus {
                size: glam::Vec2::new(32.0, 80.0),
                fade: 0.5
            }
        ]
    );

    for (value, expected) in [
        (
            r#"{ "fade": 1.5 }"#,
            "`fade` must be within 0 and 1 (got 1.5)",
        ),
        (
            r#"{ "size": [0, 64] }"#,
            "`size` must be finite and > 0 (got [0, 64])",
        ),
        (r#"{ "box": [1, 1] }"#, "unknown field `box`"),
    ] {
        let src = format!(
            r#"{{ "entities": [ {{ "transform": {{ "position": [0.0, 0.0] }}, "components": {{ "view_focus": {value} }} }} ] }}"#
        );
        let dir = tempdir();
        let path = dir.join("scene.json");
        write(&path, &src);
        let err = load_scene(&world, &path).unwrap_err().to_string();
        fs::remove_dir_all(&dir).unwrap();
        assert!(err.contains(expected), "{value}: {err}");
    }
}

/// A 4 × 2 image whose left 2 × 2 is opaque, its top-left pixel 01's ember
/// orange, and whose right half is clear: a sheet of two 2 × 2 cells, the
/// first drawn and the second not.
fn write_half_drawn(path: &Path) -> Vec<u8> {
    let mut image = image::RgbaImage::new(4, 2);
    for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        image.put_pixel(x, y, image::Rgba([60, 70, 80, 255]));
    }
    image.put_pixel(0, 0, image::Rgba([255, 134, 58, 255]));
    image.save(path).unwrap();
    image.into_raw()
}

/// The `width`-wide RGBA `rgba` cropped to `[x, y, w, h]`.
fn crop(rgba: &[u8], width: u32, [x, y, w, h]: [u32; 4]) -> Vec<u8> {
    let mut out = Vec::new();
    for row in y..y + h {
        let start = ((row * width + x) * 4) as usize;
        out.extend_from_slice(&rgba[start..start + (w * 4) as usize]);
    }
    out
}

#[test]
fn a_recipe_sprite_loads_lit_with_the_maps_its_files_would_give() {
    use tungsten_core::assets::derive::{bevel, emissive};
    let dir = tempdir();
    let rgba = write_half_drawn(&dir.join("lamp.png"));
    // The same maps written as files, as a decoded sibling reads them.
    let glow = [[255, 134, 58, 255]];
    let normal = bevel(&rgba, 4, 2, 0.6, 0.25);
    image::RgbaImage::from_raw(4, 2, normal.clone())
        .unwrap()
        .save(dir.join("lamp_n.png"))
        .unwrap();
    image::RgbaImage::from_raw(4, 2, emissive(&rgba, &glow))
        .unwrap()
        .save(dir.join("lamp_e.png"))
        .unwrap();
    let manifest_path = dir.join("manifest.json");
    write(
        &manifest_path,
        r##"{"sprites": {
            "lamp": {"path": "lamp.png", "normal_map": {"derive": "bevel"}, "emissive_mask": {"colors": ["#ff863a"]}},
            "filed": {"path": "lamp.png", "normal_map": "lamp_n.png", "emissive_mask": "lamp_e.png"},
            "dim": {"path": "lamp.png", "emissive_mask": {"colors": ["#ff863a"]}}
        }}"##,
    );
    let manifest = ResolvedManifest::load(&manifest_path).unwrap();
    let nearest = decoded(&manifest);
    let decoded = |id: &str| nearest.iter().find(|d| d.id == id).unwrap();
    // The derived maps go up the path the decoded files take, byte for byte.
    assert_eq!(decoded("lamp").normal(), Some(normal.as_slice()));
    assert_eq!(decoded("lamp").normal(), decoded("filed").normal());
    assert_eq!(decoded("lamp").emissive(), decoded("filed").emissive());
    assert_eq!(
        &decoded("lamp").emissive().unwrap()[..8],
        [255, 134, 58, 255, 0, 0, 0, 255]
    );
    // M29: an emissive mask without a normal map stays unlit.
    assert_eq!(decoded("dim").normal(), None);
    assert_eq!(decoded("dim").emissive(), None);

    // Loaded, the recipe's sprite is lit as the files' is, and its recipes
    // are held for a reload and a repack.
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(manifest, &mut world);
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    let sprites = world.resource::<AssetRegistry>();
    let lamp = sprites.get_sprite("lamp").unwrap();
    assert_eq!(lamp.lit_atlas, Some(lamp.atlas));
    assert_eq!((&lamp.normal_path, &lamp.emissive_path), (&None, &None));
    assert!(sprites.get_sprite("filed").unwrap().lit_atlas.is_some());
    assert_eq!(sprites.get_sprite("dim").unwrap().lit_atlas, None);
    let held = &world.resource::<AtlasRegistry>().recipes;
    let mut ids: Vec<_> = held.keys().map(String::as_str).collect();
    ids.sort_unstable();
    assert_eq!(ids, ["dim", "lamp"]);
}

#[test]
fn a_lit_page_takes_twelve_bytes_a_texel() {
    let dir = tempdir();
    write_half_drawn(&dir.join("lamp.png"));
    let manifest_path = dir.join("manifest.json");
    // One lit sprite makes the nearest page a lit one; the linear page has
    // no maps.
    write(
        &manifest_path,
        r#"{"sprites": {
            "lamp": {"path": "lamp.png", "normal_map": {"derive": "bevel"}},
            "hill": {"path": "lamp.png", "filter": "linear"}
        }}"#,
    );
    let mut world = load_world();
    let mut target = HeadlessTarget::default();
    let mut plan = LoadPlan::new(ResolvedManifest::load(&manifest_path).unwrap(), &mut world);
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    let atlas = world.resource::<AtlasRegistry>();
    let bytes_a_texel = |page: TextureHandle| {
        let size = atlas.page_sizes[&page];
        let texels = size.width as usize * size.height as usize;
        assert_eq!(target.pages[&page].bytes() % texels, 0);
        target.pages[&page].bytes() / texels
    };
    // The picture once, for both pipelines, and its two maps.
    assert_eq!(bytes_a_texel(atlas.nearest_pages[0]), 12);
    assert_eq!(bytes_a_texel(atlas.linear_pages[0]), 4);
}

#[test]
fn a_sheet_cell_and_an_aseprite_frame_derive_apart_from_their_neighbours() {
    use crate::aseprite_writer::{Ase, Cel, Frame, Layer};
    use tungsten_core::assets::derive::{bevel, relief};
    let dir = tempdir();
    let rgba = write_half_drawn(&dir.join("keg.png"));
    // The same two frames in an Aseprite file: the first drawn, the second
    // clear.
    let mut ase = Ase::new(2, 2, 32);
    ase.layers.push(Layer::image("art"));
    let drawn = crop(&rgba, 4, [0, 0, 2, 2]);
    ase.frames.push(Frame::new(
        100,
        vec![Cel::image(0, 0, 0, 2, 2, drawn.clone())],
    ));
    ase.frames.push(Frame::new(100, Vec::new()));
    fs::write(dir.join("hero.aseprite"), ase.to_bytes()).unwrap();
    let manifest_path = dir.join("manifest.json");
    write(
        &manifest_path,
        r#"{
            "sheets": {"keg": {"path": "keg.png", "frame": [2, 2], "normal_map": {"derive": "bevel"}}},
            "aseprite": {"hero": {"path": "hero.aseprite", "normal_map": {"derive": "relief"}}}
        }"#,
    );
    let manifest = ResolvedManifest::load(&manifest_path).unwrap();
    let nearest = decoded(&manifest);
    let normal = |id: &str| {
        nearest
            .iter()
            .find(|d| d.id == id)
            .unwrap()
            .normal()
            .unwrap()
            .to_vec()
    };
    // Each cell derives from itself alone: its edge pixel reads itself past
    // the cell, where the whole image would read the clear cell beside it.
    let alone = bevel(&drawn, 2, 2, 0.6, 0.25);
    assert_eq!(normal("keg_0"), alone);
    assert_ne!(
        alone,
        crop(&bevel(&rgba, 4, 2, 0.6, 0.25), 4, [0, 0, 2, 2]),
        "the whole image's crop differs"
    );
    assert_eq!(normal("keg_1"), [128, 128, 255, 0].repeat(4));
    // An Aseprite frame drawn to every pixel wraps within itself.
    assert_eq!(normal("hero_0"), relief(&drawn, 2, 2, 1.1));
    assert_ne!(
        normal("hero_0"),
        crop(&relief(&rgba, 4, 2, 1.1), 4, [0, 0, 2, 2])
    );
    assert_eq!(normal("hero_1"), [128, 128, 255, 0].repeat(4));

    // An edit's recut derives again, from the new pixels.
    let mut edited = image::RgbaImage::from_raw(4, 2, rgba.clone()).unwrap();
    edited.put_pixel(1, 1, image::Rgba([0, 0, 0, 0]));
    edited.save(dir.join("keg.png")).unwrap();
    let rects = [Some([0, 0, 2, 2])];
    let mut cuts = super::atlas::reload_cuts(&dir.join("keg.png"), None, None, &rects, |_, why| {
        panic!("no sibling: {why}")
    })
    .unwrap();
    let mut cut = cuts.remove(0).unwrap();
    cut.derive(&manifest.sprites["keg_0"].recipes);
    assert_eq!(cut.normal.unwrap(), bevel(&cut.rgba, 2, 2, 0.6, 0.25));
    assert_ne!(cut.rgba, drawn);
}

/// `dir/manifest.json` holding sprite `lamp` on `lamp.png` with the
/// entry's `rest` (more fields, a comma first), loaded.
fn lamp_manifest(dir: &Path, rest: &str) -> ResolvedManifest {
    let path = dir.join("manifest.json");
    write(
        &path,
        &format!(r#"{{"sprites": {{"lamp": {{"path": "lamp.png"{rest}}}}}}}"#),
    );
    ResolvedManifest::load(&path).unwrap()
}

/// A world with `manifest` loaded headless.
fn headless(manifest: &ResolvedManifest) -> World {
    whole_load(manifest).0
}

/// A world with `manifest` loaded whole, and the target that holds its pages.
fn whole_load(manifest: &ResolvedManifest) -> (World, HeadlessTarget) {
    load_on(manifest, HeadlessTarget::default())
}

/// A world with `manifest` loaded whole on `target`, and the target.
fn load_on(manifest: &ResolvedManifest, target: HeadlessTarget) -> (World, HeadlessTarget) {
    load_into(manifest, load_world(), target)
}

/// `world` with `manifest` loaded whole into it on `target`, and the target.
fn load_into(
    manifest: &ResolvedManifest,
    mut world: World,
    mut target: HeadlessTarget,
) -> (World, HeadlessTarget) {
    let mut plan = LoadPlan::new(manifest.clone(), &mut world);
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    (world, target)
}

/// Every sprite of `manifest`, cut from its file as a load cuts it.
fn decoded(manifest: &ResolvedManifest) -> Vec<super::atlas::Decoded> {
    super::atlas::sprites_by_file(manifest)
        .iter()
        .flat_map(|sprites| super::atlas::decode_file_sprites(sprites, false).unwrap())
        .collect()
}

/// The recipes `world` holds for `lamp`.
fn held_lamp(world: &World) -> Option<tungsten_core::assets::MapRecipes> {
    world
        .resource::<AtlasRegistry>()
        .recipes
        .get("lamp")
        .cloned()
}

#[test]
fn a_manifest_reload_holds_changed_recipes_and_rebuilds_their_class() {
    use tungsten_core::assets::NormalRecipe;
    let dir = tempdir();
    write_half_drawn(&dir.join("lamp.png"));
    write_half_drawn(&dir.join("lamp_n.png"));
    let relief = lamp_manifest(&dir, r#", "normal_map": {"derive": "relief", "scale": 2}"#);
    let plain = lamp_manifest(&dir, "");

    // Loaded with a recipe: lit, and the same manifest again rebuilds
    // nothing; another number rebuilds the nearest class to derive by it.
    let mut world = headless(&relief);
    assert_eq!(stage_manifest_sprites(&relief, &mut world), [false, false]);
    let bevel = lamp_manifest(&dir, r#", "normal_map": {"derive": "bevel"}"#);
    assert_eq!(stage_manifest_sprites(&bevel, &mut world), [true, false]);
    assert_eq!(held_lamp(&world).unwrap().normal, Some(NormalRecipe::BEVEL));
    // A file in the recipe's place: the recipe is kept until the next load,
    // since the registry takes no new sibling path for a sprite it holds.
    let filed = lamp_manifest(&dir, r#", "normal_map": "lamp_n.png""#);
    assert_eq!(stage_manifest_sprites(&filed, &mut world), [false, false]);
    assert_eq!(held_lamp(&world).unwrap().normal, Some(NormalRecipe::BEVEL));

    // Loaded without one: a recipe added is held and rebuilds the class.
    let mut world = headless(&plain);
    assert_eq!(held_lamp(&world), None);
    assert_eq!(stage_manifest_sprites(&relief, &mut world), [true, false]);
    assert_eq!(
        held_lamp(&world).unwrap().normal,
        Some(NormalRecipe::Relief { scale: 2.0 })
    );
    // No rebuild ran here, as when one fails: the sprite is still unlit
    // under its recipe, so the same manifest rebuilds the class again.
    assert_eq!(stage_manifest_sprites(&relief, &mut world), [true, false]);
    // Taken away: dropped, and the class rebuilds without it; after that,
    // the same manifest needs nothing.
    assert_eq!(stage_manifest_sprites(&plain, &mut world), [true, false]);
    assert_eq!(held_lamp(&world), None);
    assert_eq!(stage_manifest_sprites(&plain, &mut world), [false, false]);
}

#[test]
fn an_in_place_reload_lights_each_sprite_on_a_file_by_its_own_state() {
    use tungsten_core::assets::derive::{bevel, relief};
    let dir = tempdir();
    let rgba = write_half_drawn(&dir.join("lamp.png"));
    let manifest_path = dir.join("manifest.json");
    write(
        &manifest_path,
        r#"{"sprites": {
            "lamp": {"path": "lamp.png", "normal_map": {"derive": "bevel"}},
            "plain": {"path": "lamp.png"}
        }}"#,
    );
    let world = headless(&ResolvedManifest::load(&manifest_path).unwrap());
    // The registry names a file by its canonical path, as a reload does.
    let lamp = dir.join("lamp.png").canonicalize().unwrap();
    // One lit by its recipe and one unlit, on one file: neither stops the
    // other's reload.
    let prepared = super::atlas::prepare_reload(&lamp, &world)
        .unwrap()
        .unwrap();
    let mut sprites: Vec<_> = prepared
        .sprites
        .iter()
        .map(|(target, cut)| {
            let cut = cut.as_ref().unwrap();
            (target.id.as_str(), target.lit, cut.normal.clone())
        })
        .collect();
    sprites.sort_by_key(|sprite| sprite.0);
    assert_eq!(
        sprites,
        [
            ("lamp", true, Some(bevel(&rgba, 4, 2, 0.6, 0.25))),
            ("plain", false, None)
        ]
    );

    // A recipe in a file's place: the file the registry still names is not
    // read, even once deleted, and the recipe derives the map.
    write_half_drawn(&dir.join("lamp_n.png"));
    let filed = lamp_manifest(&dir, r#", "normal_map": "lamp_n.png""#);
    let mut world = headless(&filed);
    let relieved = lamp_manifest(&dir, r#", "normal_map": {"derive": "relief"}"#);
    assert_eq!(stage_manifest_sprites(&relieved, &mut world), [true, false]);
    fs::remove_file(dir.join("lamp_n.png")).unwrap();
    let prepared = super::atlas::prepare_reload(&lamp, &world)
        .unwrap()
        .unwrap();
    let (target, cut) = &prepared.sprites[0];
    assert!(target.lit);
    assert_eq!(cut.as_ref().unwrap().normal, Some(relief(&rgba, 4, 2, 1.1)));
}

/// `dir/<name>.png`, `size` texels of one colour, red at `shade`; its path as
/// the registry names it.
fn write_flat(dir: &Path, name: &str, [width, height]: [u32; 2], shade: u8) -> PathBuf {
    let path = dir.join(format!("{name}.png"));
    image::RgbaImage::from_pixel(width, height, image::Rgba([shade, 40, 60, 255]))
        .save(&path)
        .unwrap();
    path.canonicalize().unwrap()
}

/// `dir/manifest.json` with a nearest sprite for each of `names`, on the file
/// of its name, loaded.
fn flat_manifest(dir: &Path, names: &[&str]) -> ResolvedManifest {
    let entries: Vec<String> = names
        .iter()
        .map(|name| format!(r#""{name}": {{"path": "{name}.png"}}"#))
        .collect();
    let path = dir.join("manifest.json");
    write(
        &path,
        &format!(r#"{{"sprites": {{{}}}}}"#, entries.join(", ")),
    );
    ResolvedManifest::load(&path).unwrap()
}

/// Sprite `id` as the registry sizes it and the shade its cell holds on its
/// page, one over all of it; no shade without a cell.
fn on_its_page(world: &World, target: &HeadlessTarget, id: &str) -> ([u32; 2], Option<u8>) {
    let asset = world
        .resource::<AssetRegistry>()
        .get_sprite(id)
        .expect("a registered sprite");
    let shade = world
        .resource::<AtlasRegistry>()
        .packed
        .get(id)
        .map(|cell| {
            let page = &target.pages[&asset.atlas];
            let at = [cell.x, cell.y, asset.width, asset.height];
            let texels = crop(&page.picture, page.size[0], at);
            assert!(texels.chunks(4).all(|texel| texel == &texels[..4]), "{id}");
            texels[0]
        });
    ([asset.width, asset.height], shade)
}

#[test]
fn a_nearest_class_repacks_after_a_start() {
    let dir = tempdir();
    write_flat(&dir, "barrel", [8, 8], 50);
    write_flat(&dir, "crate", [8, 8], 100);
    // The whole load, as a game's start: it registers `engine_white`, which
    // is nearest and has no file.
    let (mut world, mut target) = whole_load(&flat_manifest(&dir, &["barrel", "crate"]));
    let sprite = |world: &World, id: &str| {
        let asset = world.resource::<AssetRegistry>().get_sprite(id).unwrap();
        (
            asset.atlas,
            asset.uv,
            asset.width,
            asset.height,
            asset.alpha,
        )
    };
    let (page, white) = (
        sprite(&world, "crate").0,
        sprite(&world, super::ENGINE_WHITE),
    );

    let grown = write_flat(&dir, "crate", [16, 12], 200);
    super::atlas::reload_file(&grown, &mut world, &mut target).unwrap();
    assert_eq!(
        on_its_page(&world, &target, "crate"),
        ([16, 12], Some(200)),
        "its new size and cell"
    );
    let cell = &world.resource::<AtlasRegistry>().packed["crate"];
    assert_eq!([cell.width, cell.height], [16, 12]);
    assert_eq!(on_its_page(&world, &target, "barrel"), ([8, 8], Some(50)));
    assert_eq!(sprite(&world, "crate").0, page, "the page's handle is kept");
    assert_eq!(sprite(&world, super::ENGINE_WHITE), white);
}

#[test]
fn a_failed_repack_is_owed_until_it_finishes() {
    let dir = tempdir();
    let broken = write_flat(&dir, "barrel", [8, 8], 50);
    write_flat(&dir, "crate", [8, 8], 100);
    let manifest = flat_manifest(&dir, &["barrel", "crate"]);
    let (mut world, mut target) = whole_load(&manifest);

    // A picture that no longer decodes stops the repack another's growth
    // asks for, and the one a new sprite does: both wait.
    fs::write(&broken, "half saved").unwrap();
    let grown = write_flat(&dir, "crate", [16, 16], 200);
    super::atlas::reload_file(&grown, &mut world, &mut target).unwrap();
    assert_eq!(on_its_page(&world, &target, "crate"), ([8, 8], Some(100)));
    write_flat(&dir, "lamp", [6, 6], 150);
    let more = flat_manifest(&dir, &["barrel", "crate", "lamp"]);
    reload_manifest_sprites(&more, &mut world, &mut target);
    assert_eq!(on_its_page(&world, &target, "lamp"), ([0, 0], None));
    // Mended, it fits its cell, and all three are in.
    write_flat(&dir, "barrel", [8, 8], 70);
    super::atlas::reload_file(&broken, &mut world, &mut target).unwrap();
    assert_eq!(on_its_page(&world, &target, "barrel"), ([8, 8], Some(70)));
    assert_eq!(on_its_page(&world, &target, "crate"), ([16, 16], Some(200)));
    assert_eq!(on_its_page(&world, &target, "lamp"), ([6, 6], Some(150)));
    // Nothing is owed once it ended: a file that fits is written in place.
    let uploads = target.uploads.len();
    super::atlas::reload_file(&broken, &mut world, &mut target).unwrap();
    assert_eq!(target.uploads.len(), uploads);

    // What stopped it is mended in its own file: another's reload, or the new
    // sprite's, does not read the class again.
    fs::write(&broken, "half saved").unwrap();
    let new = write_flat(&dir, "stool", [4, 4], 30);
    let more = flat_manifest(&dir, &["barrel", "crate", "lamp", "stool"]);
    reload_manifest_sprites(&more, &mut world, &mut target);
    write_flat(&dir, "barrel", [8, 8], 90);
    for path in [&grown, &new] {
        super::atlas::reload_file(path, &mut world, &mut target).unwrap();
        assert_eq!(on_its_page(&world, &target, "stool"), ([0, 0], None));
    }
    super::atlas::reload_file(&broken, &mut world, &mut target).unwrap();
    assert_eq!(on_its_page(&world, &target, "stool"), ([4, 4], Some(30)));
    assert_eq!(on_its_page(&world, &target, "barrel"), ([8, 8], Some(90)));

    // A picture no page holds stops it as well, until it is smaller.
    write_flat(&dir, "crate", [8192, 1], 210);
    super::atlas::reload_file(&grown, &mut world, &mut target).unwrap();
    write_flat(&dir, "stool", [5, 5], 32);
    super::atlas::reload_file(&new, &mut world, &mut target).unwrap();
    assert_eq!(on_its_page(&world, &target, "crate"), ([16, 16], Some(200)));
    assert_eq!(on_its_page(&world, &target, "stool"), ([4, 4], Some(30)));
    write_flat(&dir, "crate", [16, 16], 220);
    super::atlas::reload_file(&grown, &mut world, &mut target).unwrap();
    assert_eq!(on_its_page(&world, &target, "crate"), ([16, 16], Some(220)));
    assert_eq!(on_its_page(&world, &target, "stool"), ([5, 5], Some(32)));

    // Or by the manifest, saved again as it was.
    fs::write(&broken, "half saved").unwrap();
    write_flat(&dir, "stool", [9, 9], 35);
    super::atlas::reload_file(&new, &mut world, &mut target).unwrap();
    assert_eq!(on_its_page(&world, &target, "stool"), ([5, 5], Some(32)));
    write_flat(&dir, "barrel", [8, 8], 95);
    reload_manifest_sprites(&more, &mut world, &mut target);
    assert_eq!(on_its_page(&world, &target, "stool"), ([9, 9], Some(35)));
    assert_eq!(on_its_page(&world, &target, "barrel"), ([8, 8], Some(95)));
}

#[test]
fn a_mended_file_repacks_though_its_maps_are_no_longer_its_cells() {
    let dir = tempdir();
    let lamp = write_flat(&dir, "lamp", [8, 8], 100);
    let path = dir.join("manifest.json");
    let manifest = |maps: &str| {
        let json = format!(
            r#"{{"sprites": {{
                "lamp": {{"path": "lamp.png"{maps}}},
                "lamp_smooth": {{"path": "lamp.png", "filter": "linear"}}
            }}}}"#
        );
        write(&path, &json);
        ResolvedManifest::load(&path).unwrap()
    };
    let lit = manifest(r#", "normal_map": {"derive": "bevel"}"#);
    let (mut world, mut target) = whole_load(&lit);
    let is_lit = |world: &World| {
        let assets = world.resource::<AssetRegistry>();
        assets.get_sprite("lamp").unwrap().lit_atlas.is_some()
    };
    assert!(is_lit(&world));

    // Its recipe goes while its file is half saved: the repack that would
    // unlight it stops there, its cell still lit.
    fs::write(&lamp, "half saved").unwrap();
    reload_manifest_sprites(&manifest(""), &mut world, &mut target);
    assert!(is_lit(&world));
    // Mended, its new picture shows on every sprite of the file, the other
    // class's too.
    write_flat(&dir, "lamp", [8, 8], 200);
    super::atlas::reload_file(&lamp, &mut world, &mut target).unwrap();
    assert!(!is_lit(&world));
    for id in ["lamp", "lamp_smooth"] {
        assert_eq!(
            on_its_page(&world, &target, id),
            ([8, 8], Some(200)),
            "{id}"
        );
    }
}

#[test]
fn one_class_repacks_though_the_other_is_stopped() {
    let dir = tempdir();
    write_flat(&dir, "crate", [8, 8], 100);
    write_half_drawn(&dir.join("lamp.png"));
    let normal = dir.join("lamp_n.png");
    write_half_drawn(&normal);
    let path = dir.join("manifest.json");
    write(
        &path,
        r#"{"sprites": {
            "crate": {"path": "crate.png"},
            "crate_smooth": {"path": "crate.png", "filter": "linear"},
            "lamp": {"path": "lamp.png", "normal_map": "lamp_n.png"}
        }}"#,
    );
    let (mut world, mut target) = whole_load(&ResolvedManifest::load(&path).unwrap());

    // The crate grows on both, and a map of the nearest class is broken.
    let normal = normal.canonicalize().unwrap();
    fs::write(&normal, "half saved").unwrap();
    let grown = write_flat(&dir, "crate", [16, 16], 200);
    assert!(super::atlas::reload_file(&grown, &mut world, &mut target).is_err());
    assert_eq!(on_its_page(&world, &target, "crate"), ([8, 8], Some(100)));
    let smooth = on_its_page(&world, &target, "crate_smooth");
    assert_eq!(smooth, ([16, 16], Some(200)));
    // The map mended, the nearest class has it too.
    write_half_drawn(&normal);
    super::atlas::reload_file(&normal, &mut world, &mut target).unwrap();
    assert_eq!(on_its_page(&world, &target, "crate"), ([16, 16], Some(200)));
}

/// `dir/<name>.png`, `size` texels, clear but for the box `drawn`, whose
/// texels all differ and hold `shade` in their blue; its path as the
/// registry names it.
fn write_boxed(dir: &Path, name: &str, size: [u32; 2], drawn: [u32; 4], shade: u8) -> PathBuf {
    let [x, y, width, height] = drawn;
    let image = image::RgbaImage::from_fn(size[0], size[1], |col, row| {
        let inside = (x..x + width).contains(&col) && (y..y + height).contains(&row);
        image::Rgba(if inside {
            [10 + col as u8 * 5, 10 + row as u8 * 5, shade, 255]
        } else {
            [0; 4]
        })
    });
    let path = dir.join(format!("{name}.png"));
    image.save(&path).unwrap();
    path.canonicalize().unwrap()
}

/// `dir/manifest.json` holding `json`, loaded.
fn manifest_of(dir: &Path, json: &str) -> ResolvedManifest {
    let path = dir.join("manifest.json");
    write(&path, json);
    ResolvedManifest::load(&path).unwrap()
}

/// A normal's or a glow's texel without the alpha that no shader reads.
fn opaque([x, y, z, _]: [u8; 4]) -> [u8; 4] {
    [x, y, z, 255]
}

/// A texel of a lit page where nothing is drawn: clear, its normal flat and
/// its glow dark.
const BLANK: [[u8; 4]; 3] = [[0; 4], [128, 128, 255, 255], [0, 0, 0, 255]];

/// Page `handle`'s layers: its picture, and on a lit one its normals and its
/// glows. A palette page's are read from its words by the palettes as the
/// target was last written them, and are blank where it is clear.
fn layers(target: &HeadlessTarget, handle: TextureHandle) -> Vec<Vec<u8>> {
    let page = &target.pages[&handle];
    if page.palette {
        let [colors, normals, glows] = &target.palettes;
        let texels = page.picture.as_chunks::<4>().0.iter().map(|word| {
            let word = u32::from_le_bytes(*word);
            if word == 0 {
                return BLANK;
            }
            let (pair, normal) = (word & 0x1fff, word >> 13);
            [
                colors[&pair],
                opaque(normals[&normal]),
                opaque(glows[&pair]),
            ]
        });
        let texels: Vec<_> = texels.collect();
        let layer = |map: usize| texels.iter().flat_map(|texel| texel[map]).collect();
        return (0..3).map(layer).collect();
    }
    let maps = page.maps.iter().flatten().map(|map| {
        let texels = map.as_chunks::<4>().0.iter();
        texels.flat_map(|&texel| opaque(texel)).collect()
    });
    std::iter::once(page.picture.clone()).chain(maps).collect()
}

/// The box of sprite `id` its cell holds, and that box's texels on its
/// page's [`layers`].
fn held(world: &World, target: &HeadlessTarget, id: &str) -> ([u32; 4], Vec<Vec<u8>>) {
    let asset = world.resource::<AssetRegistry>().get_sprite(id).unwrap();
    let cell = &world.resource::<AtlasRegistry>().packed[id];
    let page = &target.pages[&asset.atlas];
    let kept = asset.kept.unwrap_or([0, 0, asset.width, asset.height]);
    // The quad's UVs are the whole sprite's, whose box is in the cell.
    let size = [asset.width, asset.height];
    for axis in 0..2 {
        let first = [cell.x, cell.y][axis] as f32 - kept[axis] as f32;
        let side = page.size[axis] as f32;
        let (low, high) = (asset.uv.min[axis] * side, asset.uv.max[axis] * side);
        assert!((low - first - 0.5).abs() < 1e-3, "{id}: {low}, {first}");
        let last = first + size[axis] as f32 - 0.5;
        assert!((high - last).abs() < 1e-3, "{id}: {high}, {last}");
    }
    let at = [cell.x, cell.y, kept[2], kept[3]];
    let layers = layers(target, asset.atlas).into_iter();
    let texels = layers.map(|rgba| crop(&rgba, page.size[0], at)).collect();
    (kept, texels)
}

#[test]
fn a_manifest_that_chooses_nothing_packs_as_it_did() {
    use tungsten_core::assets::{PackInput, pack_shelf};
    let dir = tempdir();
    write_boxed(&dir, "lamp", [16, 24], [4, 4, 6, 9], 90);
    write_boxed(&dir, "rug", [40, 12], [0, 0, 40, 12], 120);
    write_boxed(&dir, "walk", [32, 16], [2, 3, 5, 9], 150);
    let (world, target) = whole_load(&manifest_of(
        &dir,
        r#"{"sprites": {
                "lamp": {"path": "lamp.png", "normal_map": {"derive": "bevel"}},
                "rug": {"path": "rug.png"},
                "hill": {"path": "rug.png", "filter": "linear"}
            },
            "sheets": {
                "walk": {"path": "walk.png", "frame": [16, 16]},
                "mist": {"path": "walk.png", "frame": [16, 16], "filter": "linear"}
            }}"#,
    ));
    let atlas = world.resource::<AtlasRegistry>();
    let assets = world.resource::<AssetRegistry>();
    let classes = [
        (
            FilterMode::Nearest,
            ["lamp", "rug", "walk_0", "walk_1"],
            true,
        ),
        (FilterMode::Linear, ["hill", "mist_0", "mist_1", ""], false),
    ];
    for (filter, ids, lit) in classes {
        let sprites = ids
            .iter()
            .filter_map(|id| Some((*id, assets.get_sprite(id)?)));
        let inputs: Vec<PackInput<'_>> = sprites
            .map(|(id, asset)| {
                assert_eq!(asset.kept, None);
                PackInput {
                    id,
                    width: asset.width,
                    height: asset.height,
                }
            })
            .collect();
        // Whole sprites on one shelf pack, pages of powers of two, and maps
        // on every one when any of the class is lit.
        let pack = pack_shelf(&inputs, 8192, 1);
        let pages = atlas.page_handles(filter);
        assert_eq!(pages.len(), pack.pages.len());
        for (handle, page) in pages.iter().zip(&pack.pages) {
            assert_eq!(atlas.page_sizes[handle], *page);
            assert_eq!(target.pages[handle].size, [page.width, page.height]);
            assert_eq!(target.pages[handle].maps.is_some(), lit);
        }
        for cell in &pack.sprites {
            assert_eq!(atlas.packed[&cell.id], *cell);
            held(&world, &target, &cell.id);
        }
    }
}

#[test]
fn chosen_frames_share_no_page_with_the_rest() {
    let dir = tempdir();
    for (name, shade) in [("lamp", 90), ("crate", 120), ("wall", 150), ("rug", 180)] {
        write_boxed(&dir, name, [16, 24], [4, 5, 6, 9], shade);
    }
    let (world, target) = whole_load(&manifest_of(
        &dir,
        r#"{"sprites": {
            "lamp": {"path": "lamp.png", "pack": "drawn", "normal_map": {"derive": "bevel"}},
            "crate": {"path": "crate.png", "pack": "drawn"},
            "wall": {"path": "wall.png", "normal_map": {"derive": "bevel"}},
            "rug": {"path": "rug.png"},
            "mist": {"path": "rug.png", "pack": "drawn", "filter": "linear"}
        }}"#,
    ));
    let page = |id: &str| {
        let asset = world.resource::<AssetRegistry>().get_sprite(id).unwrap();
        let page = &target.pages[&asset.atlas];
        assert_eq!((asset.width, asset.height), (16, 24), "its whole size");
        let maps = held(&world, &target, id).1.len() == 3;
        (asset.atlas, page.size, maps)
    };
    // The rest on a page as before; a lit one's cut with maps and a plain
    // one's without, each page a power of two wide and as high as the cell
    // it holds, with a texel round it.
    assert_eq!(page("wall"), page("rug"));
    let (rest, size, maps) = page("wall");
    assert_eq!((size, maps), ([64, 32], true));
    let (lamp, size, maps) = page("lamp");
    assert_eq!((size, maps), ([8, 11], true));
    let (crates, size, maps) = page("crate");
    assert_eq!((size, maps), ([8, 11], false));
    assert!(rest != lamp && rest != crates && lamp != crates);
    // A linear filter mixes neighbours, so its box is a texel wider.
    assert_eq!(page("mist").1, [16, 13]);
    assert_eq!(held(&world, &target, "crate").0, [4, 5, 6, 9]);
    assert_eq!(held(&world, &target, "mist").0, [3, 4, 8, 11]);
}

#[test]
fn a_lit_frames_maps_are_cut_with_its_picture() {
    let dir = tempdir();
    // Two frames of 16 px, the second clear, and a lamp to its picture's
    // corner whose map is a file.
    write_boxed(&dir, "walk", [32, 16], [3, 2, 7, 11], 90);
    write_boxed(&dir, "lamp", [12, 12], [5, 6, 7, 6], 120);
    write_boxed(&dir, "lamp_n", [12, 12], [0, 0, 12, 12], 200);
    let manifest = |pack: &str| {
        let json = format!(
            r##"{{"sheets": {{
                "walk": {{"path": "walk.png", "frame": [16, 16], "anchor": [8, 15]{pack},
                         "normal_map": {{"derive": "bevel"}}, "emissive_mask": {{"colors": ["#19145a"]}}}},
                "soft": {{"path": "walk.png", "frame": [16, 16], "filter": "linear"{pack},
                         "normal_map": {{"derive": "relief"}}}}
            }}, "sprites": {{
                "lamp": {{"path": "lamp.png", "normal_map": "lamp_n.png"{pack}}}
            }}}}"##
        );
        manifest_of(&dir, &json)
    };
    let (whole_world, whole_target) = whole_load(&manifest(""));
    let (world, target) = whole_load(&manifest(r#", "pack": "drawn""#));
    let boxes = [
        ("walk_0", [3, 2, 7, 11]),
        ("walk_1", [0, 0, 1, 1]),
        ("soft_0", [2, 1, 9, 13]),
        ("soft_1", [0, 0, 1, 1]),
        ("lamp", [5, 6, 7, 6]),
    ];
    for (id, kept) in boxes {
        let (all, whole) = held(&whole_world, &whole_target, id);
        let (cut_to, cut) = held(&world, &target, id);
        assert_eq!(cut_to, kept, "{id}");
        assert_eq!(
            (whole.len(), cut.len()),
            (3, 3),
            "{id}: a picture, two maps"
        );
        let whole = [0, 1, 2].map(|map| crop(&whole[map], all[2], kept));
        assert_eq!(cut[0], whole[0], "{id}");
        for at in (0..cut[0].len()).step_by(4) {
            // A linear one's maps are textures of their own. A nearest one's
            // are in its words, and where it is clear nothing reads them.
            if cut[0][at + 3] > 0 || id.starts_with("soft") {
                for map in [1, 2] {
                    assert_eq!(cut[map][at..at + 4], whole[map][at..at + 4], "{id}");
                }
            }
        }
        // What is measured of it is the whole's, and so is what it keeps.
        let of = |world: &World| {
            let asset = world.resource::<AssetRegistry>().get_sprite(id).unwrap();
            (
                asset.width,
                asset.height,
                asset.alpha,
                asset.drawn,
                asset.anchor,
            )
        };
        assert_eq!(of(&world), of(&whole_world), "{id}");
    }
    let glow = &held(&world, &target, "walk_0").1[2];
    assert!(glow.chunks(4).any(|texel| texel[0] > 0), "a glow to cut");
}

/// The manifest of sprite `crate` with `rest` of its entry, a comma first,
/// beside a plain `rug`.
fn crate_manifest(dir: &Path, rest: &str) -> ResolvedManifest {
    let json = format!(
        r#"{{"sprites": {{"crate": {{"path": "crate.png"{rest}}}, "rug": {{"path": "rug.png"}}}}}}"#
    );
    manifest_of(dir, &json)
}

#[test]
fn a_cut_frame_reloads_in_its_cell_or_repacks() {
    let dir = tempdir();
    let path = write_boxed(&dir, "crate", [16, 16], [4, 4, 6, 6], 90);
    write_boxed(&dir, "rug", [16, 16], [0, 0, 16, 16], 120);
    let (mut world, mut target) = whole_load(&crate_manifest(&dir, r#", "pack": "drawn""#));
    let rug = held(&world, &target, "rug");
    let uploads = target.uploads.len();
    let mut edit = |size: [u32; 2], drawn: [u32; 4], shade: u8| {
        write_boxed(&dir, "crate", size, drawn, shade);
        super::atlas::reload_file(&path, &mut world, &mut target).unwrap();
        let picture = image::open(&path).unwrap().into_rgba8().into_raw();
        let (kept, texels) = held(&world, &target, "crate");
        assert_eq!(kept, drawn);
        assert_eq!(texels[0], crop(&picture, size[0], drawn));
        let asset = world.resource::<AssetRegistry>().get_sprite("crate");
        let asset = asset.unwrap();
        assert_eq!([asset.width, asset.height], size);
        assert_eq!(asset.drawn, drawn);
        let cell = &world.resource::<AtlasRegistry>().packed["crate"];
        let at = [cell.x, cell.y, cell.width, cell.height];
        let page = &target.pages[&asset.atlas];
        let drawn_texels = crop(&page.picture, page.size[0], at)
            .chunks(4)
            .filter(|texel| texel[3] > 0)
            .count();
        assert_eq!(drawn_texels as u32, drawn[2] * drawn[3], "a clear tail");
        assert_eq!(held(&world, &target, "rug"), rug);
        (target.uploads.len() > uploads, [cell.width, cell.height])
    };
    // Moved in its picture, or in a larger one, a box that fits the cell is
    // written there; a wider one repacks.
    assert_eq!(edit([16, 16], [9, 1, 5, 6], 100), (false, [6, 6]));
    assert_eq!(edit([20, 18], [14, 12, 6, 6], 110), (false, [6, 6]));
    assert_eq!(edit([20, 18], [2, 3, 9, 4], 120), (true, [9, 4]));
}

#[test]
fn a_changed_choice_repacks_its_class() {
    let dir = tempdir();
    write_boxed(&dir, "crate", [16, 16], [4, 4, 6, 6], 90);
    write_boxed(&dir, "rug", [16, 16], [0, 0, 16, 16], 120);
    let (mut world, mut target) = whole_load(&crate_manifest(&dir, ""));
    let choices = [
        (r#", "pack": "drawn""#, Some([4, 4, 6, 6]), None),
        (r#", "nine_slice": [1, 1, 1, 1]"#, None, Some([1; 4])),
        (r#", "pack": "drawn""#, Some([4, 4, 6, 6]), None),
        ("", None, None),
    ];
    for (rest, kept, insets) in choices {
        let manifest = crate_manifest(&dir, rest);
        reload_manifest_sprites(&manifest, &mut world, &mut target);
        let asset = world.resource::<AssetRegistry>().get_sprite("crate");
        let asset = asset.unwrap();
        assert_eq!((asset.kept, asset.insets()), (kept, insets), "{rest}");
        let picture = image::open(&asset.path).unwrap().into_rgba8().into_raw();
        let (held_box, texels) = held(&world, &target, "crate");
        assert_eq!(texels[0], crop(&picture, 16, held_box), "{rest}");
        // The same manifest again asks for nothing.
        let uploads = target.uploads.len();
        reload_manifest_sprites(&manifest, &mut world, &mut target);
        assert_eq!(target.uploads.len(), uploads, "{rest}");
    }
}

#[test]
fn a_failed_repack_keeps_the_cell_and_its_part_and_the_next_mends_it() {
    let dir = tempdir();
    let path = write_boxed(&dir, "crate", [16, 16], [4, 4, 6, 6], 90);
    write_boxed(&dir, "rug", [16, 16], [0, 0, 16, 16], 120);
    let (mut world, mut target) = whole_load(&crate_manifest(&dir, r#", "pack": "drawn""#));
    let before = held(&world, &target, "crate");

    // Slices in place of the cut, on a file half saved: the cell is still
    // the cut one, so its part draws, and no slice of it.
    fs::write(&path, "half saved").unwrap();
    let sliced = crate_manifest(&dir, r#", "nine_slice": [1, 1, 1, 1]"#);
    reload_manifest_sprites(&sliced, &mut world, &mut target);
    assert_eq!(held(&world, &target, "crate"), before);
    let crate_of = |world: &World| {
        let asset = world.resource::<AssetRegistry>().get_sprite("crate");
        let asset = asset.unwrap();
        (asset.kept, asset.nine_slice, asset.insets())
    };
    let slices = Some([1; 4]);
    assert_eq!(crate_of(&world), (Some([4, 4, 6, 6]), slices, None));

    write_boxed(&dir, "crate", [16, 16], [4, 4, 6, 6], 90);
    super::atlas::reload_file(&path, &mut world, &mut target).unwrap();
    assert_eq!(crate_of(&world), (None, slices, slices));
    let picture = image::open(&path).unwrap().into_rgba8().into_raw();
    assert_eq!(
        held(&world, &target, "crate"),
        ([0, 0, 16, 16], vec![picture])
    );
}

#[test]
fn a_place_reaches_the_registry_and_follows_the_manifest() {
    let dir = tempdir();
    let path = write_boxed(&dir, "crate", [16, 16], [4, 4, 6, 6], 90);
    write_boxed(&dir, "rug", [16, 16], [0, 0, 16, 16], 120);
    let manifest = crate_manifest(&dir, r#", "place": 40"#);
    let (mut world, mut target) = whole_load(&manifest);
    let place = |assets: &AssetRegistry| assets.get_sprite("crate").unwrap().place;
    let of = |world: &World| place(world.resource::<AssetRegistry>());
    assert_eq!(of(&world), Some(40));
    // A check without pixels registers it too.
    let mut registry = AssetRegistry::new();
    let sprite = &manifest.sprites["crate"];
    let page = TextureHandle(0);
    super::check::register_metadata(&mut registry, "crate", sprite, (16, 16), page, false);
    assert_eq!(place(&registry), Some(40));
    // Its picture's new cell keeps it; the manifest's reload sets it.
    write_boxed(&dir, "crate", [24, 24], [0, 0, 24, 24], 100);
    super::atlas::reload_file(&path, &mut world, &mut target).unwrap();
    let grown = world.resource::<AssetRegistry>().get_sprite("crate");
    assert_eq!((of(&world), grown.unwrap().width), (Some(40), 24));
    for (rest, wanted) in [(r#", "place": -7"#, Some(-7)), ("", None)] {
        reload_manifest_sprites(&crate_manifest(&dir, rest), &mut world, &mut target);
        assert_eq!(of(&world), wanted);
    }
}

/// `count` pictures, `p000` on, each of 9 to 15 texels a side and like no
/// other, in `dir`; and a manifest of them, each entry with `rest`'s for its
/// number, a comma first.
fn many_pictures(dir: &Path, count: u32, rest: impl Fn(u32) -> String) -> ResolvedManifest {
    let entries: Vec<String> = (0..count)
        .map(|n| {
            let (width, height) = (9 + n * 5 % 7, 9 + n * 3 % 7);
            let whole = [0, 0, width, height];
            write_boxed(dir, &format!("p{n:03}"), [width, height], whole, n as u8);
            format!(r#""p{n:03}": {{"path": "p{n:03}.png"{}}}"#, rest(n))
        })
        .collect();
    manifest_of(
        dir,
        &format!(r#"{{"sprites": {{{}}}}}"#, entries.join(", ")),
    )
}

/// An entry's maps, derived, for one picture in three.
fn a_third_lit(n: u32) -> &'static str {
    match n % 3 {
        0 => r##", "normal_map": {"derive": "bevel"}, "emissive_mask": {"colors": ["#0a0a05"]}"##,
        _ => "",
    }
}

/// That every sprite of `manifest` is on its page as its file has it, with
/// its maps on a page that carries them, a plain one's flat and dark; and
/// that the pages are clear around them, flat and dark.
fn assert_drawn(manifest: &ResolvedManifest, world: &World, target: &HeadlessTarget) {
    let assets = world.resource::<AssetRegistry>();
    let atlas = world.resource::<AtlasRegistry>();
    let pages = target.pages.keys();
    let mut around: HashMap<TextureHandle, Vec<Vec<u8>>> =
        pages.map(|&page| (page, layers(target, page))).collect();
    for picture in decoded(manifest) {
        let (id, (rgba, [width, height])) = (&picture.id, picture.picture());
        let shown = held(world, target, id).1;
        let lit = picture.normal().is_some();
        assert!(shown.len() == 3 || !lit, "{id}: maps for a lit one");
        let map = |map: &[u8]| -> Vec<u8> {
            let texels = map.as_chunks::<4>().0.iter();
            texels.flat_map(|&texel| opaque(texel)).collect()
        };
        let wanted = [
            Some(rgba.to_vec()),
            picture.normal().map(map),
            picture.emissive().map(map),
        ];
        let texels = (width * height) as usize;
        for (shown, (wanted, blank)) in shown.iter().zip(wanted.into_iter().zip(BLANK)) {
            assert!(*shown == wanted.unwrap_or(blank.repeat(texels)), "{id}");
        }
        let (cell, page) = (&atlas.packed[id], assets.get_sprite(id).unwrap().atlas);
        let at = [cell.x, cell.y, cell.width, cell.height];
        for (layer, blank) in around.get_mut(&page).unwrap().iter_mut().zip(BLANK) {
            write_cell(layer, target.pages[&page].size, &blank.repeat(texels), at);
        }
    }
    for (layer, blank) in around.values().flat_map(|layers| layers.iter().zip(BLANK)) {
        assert!(layer.chunks(4).all(|at| at == blank), "blank around them");
    }
}

/// A page of [`HeadlessTarget::of_side`]`(64)`, in texels.
const SMALL_PAGE: usize = 64 * 64;

#[test]
fn a_page_is_let_go_before_the_next_file_is_read() {
    // Packed whole, a third lit; then by their boxes, the lit apart.
    for (pack, groups) in [("", 1), (r#", "pack": "drawn""#, 2)] {
        let dir = tempdir();
        let manifest = many_pictures(&dir, 120, |n| format!("{}{pack}", a_third_lit(n)));
        let mut world = load_world();
        let mut target = HeadlessTarget::of_side(64);
        let mut plan = LoadPlan::new(manifest.clone(), &mut world);
        for file in 0..120 {
            let (pages, held) = (target.pages.len(), target.held());
            plan.run_next_into(&mut world, &mut target).unwrap();
            // Less than a page of each group waits, and no staging copy; a
            // file that fills a page lets that page's pictures go.
            assert!(
                target.held() < groups * SMALL_PAGE,
                "{file}: {}",
                target.held()
            );
            assert_eq!(target.staged, 0, "{file}");
            assert_eq!(target.pages.len() > pages, target.held() < held, "{file}");
            // Nothing registers before its class is whole.
            assert_eq!(world.resource::<AssetRegistry>().sprite_names().count(), 0);
        }
        assert!(target.pages.len() > 3, "{}", target.pages.len());
        while plan.run_next_into(&mut world, &mut target).unwrap() {}
        assert_eq!((target.held(), target.staged), (0, 0));
        assert_drawn(&manifest, &world, &target);
        // A count of the art has the load's pages.
        let opened = target
            .uploads
            .iter()
            .filter_map(|page| target.pages.get(page));
        let opened: Vec<_> = opened
            .map(|page| (page.size, page.maps.is_some(), page.palette))
            .collect();
        let listed = art_pages(&manifest, 64, false).unwrap().into_iter();
        let listed: Vec<_> = listed
            .map(|(page, _, kind)| {
                let size = [page.width, page.height];
                (size, kind == PageKind::Lit, kind == PageKind::Palette)
            })
            .collect();
        assert_eq!(listed, opened);
    }
}

#[test]
fn a_kinds_last_pictures_wait_for_the_pack() {
    use tungsten_core::assets::atlas::pack_shelf_held;
    use tungsten_core::assets::{PackInput, PackedSprite, pack_shelf};
    let dir = tempdir();
    // Four nearest pictures of every kind, a page a kind, among 120 of a
    // linear class.
    let nearest = [
        (3, r#", "normal_map": {"derive": "bevel"}"#),
        (20, ""),
        (
            37,
            r#", "pack": "drawn", "normal_map": {"derive": "relief"}"#,
        ),
        (119, r#", "pack": "drawn""#),
    ];
    let manifest = many_pictures(&dir, 124, |n| {
        let chosen = nearest.iter().find(|(at, _)| *at == n);
        chosen.map_or(r#", "filter": "linear""#.into(), |(_, rest)| {
            (*rest).to_string()
        })
    });
    let mut world = load_world();
    let mut target = HeadlessTarget::of_side(64);
    let mut plan = LoadPlan::new(manifest.clone(), &mut world);
    for _ in 0..124 {
        plan.run_next_into(&mut world, &mut target).unwrap();
    }
    // Every page so far is the linear class's, and its last pictures and the
    // nearest ones wait.
    let (early, waiting) = (target.pages.len(), target.held());
    assert!(early > 3, "{early}");
    plan.run_next_into(&mut world, &mut target).unwrap();
    let pages = world.resource::<AtlasRegistry>().nearest_pages.clone();
    assert_eq!((pages.len(), target.pages.len()), (3, early + 3));
    assert!(target.held() > 0 && target.held() < waiting);
    plan.run_next_into(&mut world, &mut target).unwrap();
    assert_eq!(target.held(), 0);
    assert!(target.pages.len() > early + 3, "the linear class's last");

    // The nearest class has the sizes, cells and UVs it has beside no other:
    // the packer's, a pack a kind, in one order.
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    assert_drawn(&manifest, &world, &target);
    let assets = world.resource::<AssetRegistry>();
    let atlas = world.resource::<AtlasRegistry>();
    let kinds: [(&[&str], _); 3] = [
        (
            &["p003", "p020"],
            pack_shelf as fn(&[PackInput<'_>], _, _) -> _,
        ),
        (&["p037"], pack_shelf_held),
        (&["p119"], pack_shelf_held),
    ];
    let input = |id| {
        let asset = assets.get_sprite(id).unwrap();
        PackInput {
            id,
            width: asset.width,
            height: asset.height,
        }
    };
    for (index, (ids, packer)) in kinds.into_iter().enumerate() {
        let inputs: Vec<PackInput<'_>> = ids.iter().map(|id| input(id)).collect();
        let pack = packer(&inputs, 64, 1);
        assert_eq!([atlas.page_sizes[&pages[index]]], pack.pages.as_slice());
        for cell in pack.sprites {
            let asset = assets.get_sprite(&cell.id).unwrap();
            assert_eq!(asset.atlas, pages[index]);
            let page = index as u32;
            assert_eq!(atlas.packed[&cell.id], PackedSprite { page, ..cell });
        }
    }
    // A page drawn early is a full one, so the linear class takes a page more
    // at most than one pack of it all.
    let linear = assets.sprite_names().map(input);
    let linear: Vec<_> = linear
        .filter(|input| assets.get_sprite(input.id).unwrap().filter == FilterMode::Linear)
        .collect();
    let (pages, whole) = (atlas.linear_pages.len(), pack_shelf(&linear, 64, 1));
    assert_eq!(linear.len(), 120);
    assert!(pages <= whole.pages.len() + 1, "{pages} pages");
}

#[test]
fn a_page_goes_up_a_band_of_rows_at_a_time() {
    // Two pictures side by side over the first band's end, and one under
    // them, on a page of a band and a part. It has maps, since each has more
    // colors than the palettes take.
    let dir = tempdir();
    for (name, width, height) in [("tall", 300, 600), ("wide", 700, 560), ("low", 90, 200)] {
        image::RgbaImage::from_fn(width, height, |x, y| {
            image::Rgba([x as u8, y as u8, (x / 256 * 16 + y / 256) as u8, 255])
        })
        .save(dir.join(format!("{name}.png")))
        .unwrap();
    }
    let manifest = manifest_of(
        &dir,
        r##"{"sprites": {
            "tall": {"path": "tall.png", "pack": "drawn", "normal_map": {"derive": "relief"},
                     "emissive_mask": {"colors": ["#010203"]}},
            "wide": {"path": "wide.png", "pack": "drawn", "normal_map": {"derive": "bevel"}},
            "low": {"path": "low.png", "pack": "drawn", "normal_map": {"derive": "bevel"}}
        }}"##,
    );
    let (world, target) = load_on(&manifest, HeadlessTarget::of_side(1024));
    let pages = &world.resource::<AtlasRegistry>().nearest_pages;
    assert_eq!(pages.len(), 1);
    assert_eq!(target.pages[&pages[0]].size, [1024, 803]);
    // The two maps of a band are the most staged at once.
    assert_eq!(target.most_staged, 2 * 1024 * 512 * 4);
    assert_drawn(&manifest, &world, &target);
}

#[test]
fn a_repack_holds_a_page_at_a_time_and_keeps_its_handles() {
    let dir = tempdir();
    let manifest = many_pictures(&dir, 120, |n| a_third_lit(n).to_string());
    let (mut world, mut target) = load_on(&manifest, HeadlessTarget::of_side(64));
    let handles = |world: &World| world.resource::<AtlasRegistry>().nearest_pages.clone();
    let first = handles(&world);
    assert!(first.len() > 3, "{}", first.len());
    let mut edit = |name: &str, side: u32, shade: u8, world: &mut World| {
        let path = write_boxed(&dir, name, [side; 2], [0, 0, side, side], shade);
        target.most_held = 0;
        super::atlas::reload_file(&path, world, &mut target).unwrap();
        (target.most_held, target.staged, target.pages.clone())
    };

    // The first file grows past its cell, which packs the class again, a
    // page at a time, under the handles it had.
    let (held, staged, pages) = edit("p000", 30, 200, &mut world);
    assert!(held > 0 && held < SMALL_PAGE, "{held}");
    assert_eq!(staged, 0);
    let second = handles(&world);
    let kept = first.len().min(second.len());
    assert_eq!(second[..kept], first[..kept]);
    assert_eq!(pages.len(), second.len(), "no fresh page is left over");
    let assets = world.resource::<AssetRegistry>();
    assert_eq!(assets.get_sprite("p000").unwrap().width, 30);

    // Most of them shrink in their cells, then one grows: the class needs
    // fewer pages, and the ones over go.
    for n in 1..110 {
        assert_eq!(edit(&format!("p{n:03}"), 4, n, &mut world).0, 0);
    }
    edit("p000", 31, 210, &mut world);
    let third = handles(&world);
    assert!(third.len() < second.len(), "{} pages", third.len());
    assert_eq!(third, second[..third.len()]);
    assert_eq!(target.pages.len(), third.len());
    assert_drawn(&manifest, &world, &target);
}

#[test]
fn a_failed_repack_drops_its_fresh_pages() {
    let dir = tempdir();
    let manifest = many_pictures(&dir, 120, |n| a_third_lit(n).to_string());
    let (mut world, mut target) = load_on(&manifest, HeadlessTarget::of_side(64));
    let (pages, handles) = (
        target.pages.clone(),
        world.resource::<AtlasRegistry>().nearest_pages.clone(),
    );
    let last = dir.join("p119.png").canonicalize().unwrap();
    // The first file grows, and the last does not decode, or is larger than
    // a page: the pages drawn before it is read go, and the old ones stand.
    let breaks: [(&str, &dyn Fn()); 2] = [
        ("half saved", &|| fs::write(&last, "half saved").unwrap()),
        ("too large", &|| {
            write_flat(&dir, "p119", [63, 4], 9);
        }),
    ];
    for (how, broken) in breaks {
        broken();
        let opened = target.uploads.len();
        let grown = write_boxed(&dir, "p000", [30; 2], [0, 0, 30, 30], 200);
        super::atlas::reload_file(&grown, &mut world, &mut target).unwrap();
        assert!(target.uploads.len() > opened + 3, "{how}: pages were drawn");
        assert!(target.pages == pages, "{how}: the last pages stand");
        let atlas = world.resource::<AtlasRegistry>();
        assert_eq!(atlas.nearest_pages, handles, "{how}");
        assert_eq!(atlas.owed(FilterMode::Nearest), Some("p119"), "{how}");
    }
    // Mended, the class is packed with both.
    write_boxed(&dir, "p119", [12; 2], [0, 0, 12, 12], 59);
    super::atlas::reload_file(&last, &mut world, &mut target).unwrap();
    let atlas = world.resource::<AtlasRegistry>();
    assert_eq!(atlas.owed(FilterMode::Nearest), None);
    assert_eq!(target.pages.len(), atlas.nearest_pages.len());
    assert_drawn(&manifest, &world, &target);
}

#[test]
fn a_failed_load_drops_its_pages_and_registers_none() {
    let dir = tempdir();
    let manifest = many_pictures(&dir, 120, |n| a_third_lit(n).to_string());
    fs::write(dir.join("p119.png"), "half saved").unwrap();
    type Load = fn(&ResolvedManifest, &mut World, &mut HeadlessTarget) -> anyhow::Result<()>;
    let loads: [(&str, Load); 2] = [
        ("a plan", |manifest, world, target| {
            let mut plan = LoadPlan::new(manifest.clone(), world);
            while plan.run_next_into(world, target)? {}
            Ok(())
        }),
        ("load_sprites", |manifest, world, target| {
            super::atlas::load_sprites_into(manifest, world, target)
        }),
    ];
    for (how, load) in loads {
        let mut world = load_world();
        let mut target = HeadlessTarget::of_side(64);
        let err = load(&manifest, &mut world, &mut target).unwrap_err();
        assert!(format!("{err:#}").contains("p119.png"), "{how}: {err:#}");
        assert!(target.uploads.len() > 3, "{how}: pages were drawn");
        assert!(target.pages.is_empty(), "{how}: and dropped");
        let assets = world.resource::<AssetRegistry>();
        assert_eq!(assets.sprite_names().count(), 0, "{how}");
        let atlas = world.get_resource::<AtlasRegistry>();
        assert!(atlas.is_none_or(|atlas| atlas.nearest_pages.is_empty()));
    }
    // Mended, both load it, alike.
    write_boxed(&dir, "p119", [12; 2], [0, 0, 12, 12], 59);
    let [by_plan, by_call] = loads.map(|(_, load)| {
        let mut world = load_world();
        let mut target = HeadlessTarget::of_side(64);
        load(&manifest, &mut world, &mut target).unwrap();
        assert_drawn(&manifest, &world, &target);
        target.pages
    });
    assert_eq!(by_plan, by_call);
}

/// A world whose palettes have room for `room` pairs, the clear one counted,
/// and normals.
fn world_with_room(room: [usize; 2]) -> World {
    let mut world = load_world();
    *super::atlas::palettes_of(&mut world) = Some(super::atlas::Palettes {
        set: PagePalettes::with_room(room),
        written: [0; 2],
    });
    world
}

/// How many pairs and normals the palettes of `world` hold.
fn palette_counts(world: &World) -> [usize; 2] {
    let atlas = world.resource::<AtlasRegistry>();
    atlas.palettes.as_ref().unwrap().set.counts()
}

/// The entry of a lit picture packed by its box, its maps derived from it:
/// every color of it an edge, and one of them a glow.
const LIT_DRAWN: &str = r##", "pack": "drawn", "normal_map": {"derive": "bevel"},
    "emissive_mask": {"colors": ["#1e145a"]}"##;

#[test]
fn a_lit_drawn_picture_packs_at_four_bytes_a_texel() {
    let dir = tempdir();
    // Clear texels in its box, of colors of their own, and translucent ones.
    image::RgbaImage::from_fn(24, 18, |x, y| {
        image::Rgba([
            x as u8 * 10,
            y as u8 * 10,
            90,
            [255, 0, 130][(x + y * 2) as usize % 3],
        ])
    })
    .save(dir.join("lace.png"))
    .unwrap();
    // Two frames, and a lamp whose maps are files.
    write_boxed(&dir, "walk", [32, 16], [3, 2, 20, 11], 90);
    write_boxed(&dir, "lamp", [12, 12], [5, 6, 7, 6], 120);
    write_boxed(&dir, "lamp_n", [12, 12], [0, 0, 12, 12], 200);
    write_boxed(&dir, "lamp_e", [12, 12], [6, 7, 3, 3], 250);
    let manifest = manifest_of(
        &dir,
        &format!(
            r#"{{"sprites": {{
                "lace": {{"path": "lace.png"{LIT_DRAWN}}},
                "lamp": {{"path": "lamp.png", "pack": "drawn", "normal_map": "lamp_n.png",
                         "emissive_mask": "lamp_e.png"}}
            }}, "sheets": {{"walk": {{"path": "walk.png", "frame": [16, 16]{LIT_DRAWN}}}}}}}"#
        ),
    );
    // With no room for a texel the same pictures are on a page with maps.
    let (world, target) = whole_load(&manifest);
    let target_of = HeadlessTarget::default;
    let (maps_world, maps) = load_into(&manifest, world_with_room([0, 0]), target_of());
    let only = |world: &World| {
        let pages = &world.resource::<AtlasRegistry>().nearest_pages;
        assert_eq!(pages.len(), 1);
        pages[0]
    };
    let (page, maps_page) = (only(&world), only(&maps_world));
    let (words, with_maps) = (&target.pages[&page], &maps.pages[&maps_page]);
    assert!(words.palette && with_maps.maps.is_some() && page == maps_page);
    assert_eq!(words.size, with_maps.size);
    let texels = (words.size[0] * words.size[1]) as usize;
    assert_eq!(
        [words.bytes(), with_maps.bytes()],
        [texels * 4, texels * 12]
    );
    for id in ["lace", "lamp", "walk_0", "walk_1"] {
        let of = |world: &World| {
            let asset = world.resource::<AssetRegistry>().get_sprite(id).unwrap();
            let cell = world.resource::<AtlasRegistry>().packed[id].clone();
            (cell, asset.uv, asset.kept, asset.lit_atlas)
        };
        assert_eq!(of(&world), of(&maps_world), "{id}");
    }
    let (shown, wanted) = (layers(&target, page), layers(&maps, maps_page));
    let mut drawn = 0;
    for at in (0..texels * 4).step_by(4) {
        let texel = |layers: &[Vec<u8>]| [0, 1, 2].map(|map| layers[map][at..at + 4].to_vec());
        if wanted[0][at + 3] == 0 {
            assert_eq!(words.picture[at..at + 4], [0; 4], "a clear one is word 0");
        } else {
            assert_eq!(texel(&shown), texel(&wanted));
            drawn += 1;
        }
    }
    // Two in three of the lace, the lamp and both frames.
    assert_eq!(drawn, 24 * 18 * 2 / 3 + 7 * 6 + 20 * 11);
    assert!(shown[2].chunks(4).any(|glow| glow[0] > 0), "a glow to read");
}

#[test]
fn a_picture_past_the_palettes_keeps_its_maps() {
    let dir = tempdir();
    // One color and one normal each, and between them one of 48 colors.
    for (name, shade) in [("a", 40), ("c", 80), ("flat", 128)] {
        write_flat(&dir, name, [8, 6], shade);
    }
    write_boxed(&dir, "b", [8, 6], [0, 0, 8, 6], 120);
    let entry = |id: &str| {
        format!(r#""{id}": {{"path": "{id}.png", "pack": "drawn", "normal_map": "flat.png"}}"#)
    };
    let sprites = ["a", "b", "c"].map(entry).join(", ");
    let manifest = manifest_of(&dir, &format!(r#"{{"sprites": {{{sprites}}}}}"#));
    // Room for two colors beside the clear one, or for 48: then the first
    // takes one, and the next has one too few.
    for pairs in [3, 49] {
        let target = HeadlessTarget::default();
        let (world, target) = load_into(&manifest, world_with_room([pairs, 1]), target);
        let page = |id: &str| {
            let asset = world.resource::<AssetRegistry>().get_sprite(id).unwrap();
            assert_eq!(asset.lit_atlas, Some(asset.atlas), "{id}");
            asset.atlas
        };
        assert_eq!(page("a"), page("c"), "{pairs}");
        assert!(target.pages[&page("a")].palette, "{pairs}");
        assert!(target.pages[&page("b")].maps.is_some(), "{pairs}");
        assert_eq!(palette_counts(&world), [3, 1], "{pairs}: none of the 48");
        assert_drawn(&manifest, &world, &target);
    }
    // The log counts both, and says nothing of a class with neither.
    let note = |mut world: World, manifest: &ResolvedManifest| {
        let (mut target, mut classes) = (HeadlessTarget::default(), Default::default());
        for sprites in super::atlas::sprites_by_file(manifest) {
            let pictures = super::atlas::decode_file_sprites(&sprites, false);
            let palettes = super::atlas::palettes_of(&mut world);
            super::atlas::take_file(&mut classes, pictures, palettes, &mut target).unwrap();
        }
        let ([nearest, _], sprites) = (classes, &manifest.sprites);
        let (world, target) = (&mut world, &mut target);
        super::atlas::pack_filter(FilterMode::Nearest, nearest, sprites, world, target)
    };
    let one = ", 1 of them a palette page";
    assert_eq!(
        note(world_with_room([3, 1]), &manifest),
        (
            3,
            2,
            format!("{one}; sprites the palettes had no room for: 1")
        )
    );
    assert_eq!(note(load_world(), &manifest), (3, 1, one.to_string()));
    let plain = flat_manifest(&dir, &["a", "c"]);
    assert_eq!(note(load_world(), &plain), (2, 1, String::new()));
}

#[test]
fn a_changed_picture_shows_on_its_palette_page() {
    let dir = tempdir();
    let path = write_boxed(&dir, "lamp", [16, 16], [4, 4, 6, 6], 90);
    write_boxed(&dir, "wall", [16, 16], [0, 0, 16, 16], 120);
    let normals = write_boxed(&dir, "wall_n", [16, 16], [0, 0, 16, 16], 200);
    let manifest = manifest_of(
        &dir,
        &format!(
            r#"{{"sprites": {{"lamp": {{"path": "lamp.png"{LIT_DRAWN}}},
                "wall": {{"path": "wall.png", "pack": "drawn", "normal_map": "wall_n.png"}}}}}}"#
        ),
    );
    let (mut world, mut target) = whole_load(&manifest);
    let uploads = target.uploads.len();
    let mut edit = |path: &Path| {
        let counts = palette_counts(&world);
        super::atlas::reload_file(path, &mut world, &mut target).unwrap();
        assert_eq!(target.uploads.len(), uploads, "in its cell");
        // Each reads as a start with the change has it, and round them the
        // page is clear.
        let (fresh_world, fresh) = whole_load(&manifest);
        for id in ["lamp", "wall"] {
            let of = |world: &World, target: &HeadlessTarget| held(world, target, id);
            assert_eq!(of(&world, &target), of(&fresh_world, &fresh), "{id}");
        }
        let atlas = world.resource::<AtlasRegistry>();
        let page = &target.pages[&atlas.nearest_pages[0]];
        let cell = &atlas.packed["lamp"];
        let at = [cell.x, cell.y, cell.width, cell.height];
        let words = crop(&page.picture, page.size[0], at);
        let drawn = words.chunks(4).filter(|word| *word != [0; 4]).count();
        (palette_counts(&world) != counts, drawn)
    };
    // New colors in a smaller box, whose tail is clear; then a wall's
    // normals alone; then colors the palettes have.
    write_boxed(&dir, "lamp", [16, 16], [5, 3, 5, 6], 200);
    assert_eq!(edit(&path), (true, 30));
    write_boxed(&dir, "wall_n", [16, 16], [0, 0, 16, 16], 210);
    assert_eq!(edit(&normals), (true, 30));
    write_boxed(&dir, "lamp", [16, 16], [4, 4, 6, 6], 90);
    assert_eq!(edit(&path), (false, 36));
}

#[test]
fn a_full_palette_repacks_at_a_reload() {
    let dir = tempdir();
    write_flat(&dir, "lamp", [8, 8], 40);
    write_flat(&dir, "wall", [8, 8], 80);
    write_flat(&dir, "flat", [8, 8], 128);
    let entry = |id: &str| {
        format!(r#""{id}": {{"path": "{id}.png", "pack": "drawn", "normal_map": "flat.png"}}"#)
    };
    let sprites = ["lamp", "wall"].map(entry).join(", ");
    let manifest = manifest_of(&dir, &format!(r#"{{"sprites": {{{sprites}}}}}"#));
    // Both fit, and the palettes are full.
    let target = HeadlessTarget::default();
    let (mut world, mut target) = load_into(&manifest, world_with_room([3, 1]), target);
    let kinds = |world: &World, target: &HeadlessTarget| {
        ["lamp", "wall"].map(|id| {
            let asset = world.resource::<AssetRegistry>().get_sprite(id).unwrap();
            let page = &target.pages[&asset.atlas];
            (page.palette, page.maps.is_some())
        })
    };
    let (palette, maps) = ((true, false), (false, true));
    assert_eq!(kinds(&world, &target), [palette, palette]);
    // A color they have is written in place. A new one has no room, so the
    // class repacks and the picture is on a page with maps. With both there
    // the palette page's handle has that page, and a color the palettes have
    // is written to it as it is.
    for (id, shade, opened, pages) in [
        ("lamp", 80, 0, [palette, palette]),
        ("lamp", 90, 2, [maps, palette]),
        ("wall", 100, 1, [maps, maps]),
        ("lamp", 80, 0, [maps, maps]),
    ] {
        let uploads = target.uploads.len();
        let path = write_flat(&dir, id, [8, 8], shade);
        super::atlas::reload_file(&path, &mut world, &mut target).unwrap();
        assert_eq!(target.uploads.len(), uploads + opened, "{id} {shade}");
        assert_eq!(kinds(&world, &target), pages, "{id} {shade}");
        assert_eq!(palette_counts(&world), [3, 1], "{id} {shade}");
        assert_drawn(&manifest, &world, &target);
    }
}

#[test]
fn a_failed_repack_leaves_the_palette_pages_right() {
    let dir = tempdir();
    let manifest = many_pictures(&dir, 120, |_| LIT_DRAWN.to_string());
    // A color each, so that the palettes have room for them all.
    for (id, sprite) in &manifest.sprites {
        let (width, height) = image::image_dimensions(&sprite.path).unwrap();
        write_flat(&dir, id, [width, height], id[1..].parse().unwrap());
    }
    let (mut world, mut target) = load_on(&manifest, HeadlessTarget::of_side(64));
    let counts = palette_counts(&world);
    let handles = world.resource::<AtlasRegistry>().nearest_pages.clone();
    assert!(handles.len() > 3, "{}", handles.len());
    let shown = |target: &HeadlessTarget| -> Vec<_> {
        handles.iter().map(|&page| layers(target, page)).collect()
    };
    let before = shown(&target);
    // The first grows, with colors of its own, and the last is half saved.
    // The one before it has new ones too, and waits for its page as the
    // repack fails.
    let [first, waits, last] = ["p000", "p118", "p119"].map(|id| {
        let path = dir.join(format!("{id}.png")).canonicalize().unwrap();
        (fs::read(&path).unwrap(), path)
    });
    fs::write(&last.1, "half saved").unwrap();
    write_boxed(&dir, "p000", [30; 2], [0, 0, 30, 30], 200);
    let cell = &world.resource::<AtlasRegistry>().packed["p118"];
    let (width, height) = (cell.width, cell.height);
    write_boxed(&dir, "p118", [width, height], [0, 0, width, height], 240);
    super::atlas::reload_file(&first.1, &mut world, &mut target).unwrap();
    let atlas = world.resource::<AtlasRegistry>();
    assert_eq!(atlas.owed(FilterMode::Nearest), Some("p119"));
    assert!(palette_counts(&world)[0] > counts[0] + 30 * 30);
    assert!(target.palettes[0].len() > counts[0], "pages were drawn");
    assert_eq!(shown(&target), before);

    // Its colors are in the set since, and the device has had none of them.
    for (bytes, path) in [&first, &last] {
        fs::write(path, bytes).unwrap();
    }
    let counts = palette_counts(&world);
    assert!(target.palettes[0].len() < counts[0], "some were not drawn");
    super::atlas::reload_file(&waits.1, &mut world, &mut target).unwrap();
    assert_eq!(palette_counts(&world), counts);
    assert_drawn(&manifest, &world, &target);
}

#[test]
fn a_second_load_goes_on_with_the_palettes() {
    // The renderer has one set of palettes, and the first load's sprites
    // still draw from their page.
    type Load = fn(
        &ResolvedManifest,
        &mut World,
        &mut HeadlessTarget,
        &mut dyn FnMut(&mut World, &mut HeadlessTarget),
    );
    let loads: [Load; 2] = [
        // As a plan runs, made before the first one's picture changes.
        |manifest, world, target, change| {
            let mut plan = LoadPlan::new(manifest.clone(), world);
            change(world, target);
            while plan.run_next_into(world, target).unwrap() {}
        },
        |manifest, world, target, change| {
            change(world, target);
            super::atlas::load_sprites_into(manifest, world, target).unwrap();
        },
    ];
    for load in loads {
        let [first, second] = [(0, "lamp"), (100, "wall")].map(|(shade, id)| {
            let dir = tempdir();
            write_boxed(&dir, id, [16, 16], [4, 4, 6, 6], shade);
            let sprite = format!(r#""{id}": {{"path": "{id}.png"{LIT_DRAWN}}}"#);
            (
                manifest_of(&dir, &format!(r#"{{"sprites": {{{sprite}}}}}"#)),
                dir,
            )
        });
        let (mut world, mut target) = whole_load(&first.0);
        // Each as a start with the change has it.
        let assert_held = |world: &World, target: &HeadlessTarget, manifest, id: &str| {
            let (fresh_world, fresh) = whole_load(manifest);
            assert_eq!(
                held(world, target, id),
                held(&fresh_world, &fresh, id),
                "{id}"
            );
        };
        let change = |world: &mut World, target: &mut HeadlessTarget, shade: u8| {
            let path = write_boxed(&first.1, "lamp", [16, 16], [4, 4, 6, 6], shade);
            let (counts, uploads) = (palette_counts(world), target.uploads.len());
            super::atlas::reload_file(&path, world, target).unwrap();
            assert!(palette_counts(world)[0] > counts[0]);
            assert_eq!(target.uploads.len(), uploads, "in its cell");
            assert_held(world, target, &first.0, "lamp");
        };
        load(&second.0, &mut world, &mut target, &mut |world, target| {
            change(world, target, 50);
        });
        assert_held(&world, &target, &first.0, "lamp");
        assert_held(&world, &target, &second.0, "wall");
        // The first one's page is a palette page still.
        change(&mut world, &mut target, 150);
        assert_held(&world, &target, &second.0, "wall");
    }
}

/// `world` with map workers that fork every map of more than one item.
fn forked(mut world: World, participants: usize) -> World {
    world.insert_resource(SystemWorkers::forced(participants, 1));
    world
}

/// What a load leaves: each sprite as the registry and its atlas have it,
/// then the pages and the palettes, the World's and the device's, byte for
/// byte.
fn left_by(world: &World, target: &HeadlessTarget) -> (Vec<String>, impl PartialEq + use<>) {
    let (assets, atlas) = (
        world.resource::<AssetRegistry>(),
        world.resource::<AtlasRegistry>(),
    );
    let sprites = assets.sprite_names().map(|id| {
        let held = (
            atlas.packed.get(id),
            atlas.pack_of(id),
            atlas.recipes.get(id),
        );
        format!("{id} {held:?} {:?}", assets.get_sprite(id))
    });
    let pages = [&atlas.nearest_pages, &atlas.linear_pages].map(|pages| format!("{pages:?}"));
    let palettes = atlas.palettes.as_ref();
    let bytes = (
        atlas.page_sizes.clone(),
        palettes.map(|palettes| (palettes.set.clone(), palettes.written)),
        target.uploads.clone(),
        target.pages.clone(),
        target.palettes.clone(),
    );
    (sprites.chain(pages).collect(), bytes)
}

/// `dir/<name>.aseprite`: a frame of four texels. Such a file decodes alone,
/// so it ends the batch before it.
fn write_aseprite(dir: &Path, name: &str) {
    use crate::aseprite_writer::{Ase, Cel, Frame, Layer};
    let mut ase = Ase::new(2, 2, 32);
    ase.layers.push(Layer::image("art"));
    let texels = [200, 30, 60, 255].repeat(4);
    let cel = Cel::image(0, 0, 0, 2, 2, texels);
    ase.frames.push(Frame::new(100, vec![cel]));
    fs::write(dir.join(format!("{name}.aseprite")), ase.to_bytes()).unwrap();
}

#[test]
fn a_load_on_workers_is_the_serial_one() {
    let dir = tempdir();
    // Every kind of picture, more of them than the headers read at a time,
    // those on palette pages sharing colors with the ones before them; and
    // an Aseprite file between them and a sheet after, so three batches.
    let lit = r##", "normal_map": {"derive": "bevel"}, "emissive_mask": {"colors": ["#1e1405"]}"##;
    let drawn = r#", "pack": "drawn""#;
    let linear = r#", "filter": "linear""#;
    let kinds = [
        String::new(),
        lit.to_string(),
        drawn.to_string(),
        format!("{lit}{drawn}"),
        linear.to_string(),
        format!("{lit}{drawn}{linear}"),
    ];
    let mut manifest = many_pictures(&dir, 400, |n| kinds[n as usize % 6].clone());
    for n in 0..400 {
        let (width, height) = (9 + n * 5 % 7, 9 + n * 3 % 7);
        let drawn = [n % 3, n % 2, width - 3, height - 2];
        let name = format!("p{n:03}");
        write_boxed(&dir, &name, [width, height], drawn, (n / 18) as u8);
    }
    write_aseprite(&dir, "p150_hero");
    write_boxed(&dir, "walk", [48, 12], [2, 1, 43, 10], 5);
    let rest = manifest_of(
        &dir,
        &format!(
            r#"{{"aseprite": {{"hero": {{"path": "p150_hero.aseprite"}}}},
                "sheets": {{"walk": {{"path": "walk.png", "frame": [12, 12]{lit}{drawn}}}}}}}"#
        ),
    );
    manifest.merge(rest).unwrap();

    // The load, then a repack of each class.
    let load = |world: World| {
        let target = HeadlessTarget::of_side(64);
        let (mut world, mut target) = load_into(&manifest, world, target);
        let loaded = left_by(&world, &target);
        for filter in [FilterMode::Nearest, FilterMode::Linear] {
            super::atlas::repack_filter(filter, &mut world, &mut target).unwrap();
        }
        let repacked = left_by(&world, &target);
        (world, target, [loaded, repacked])
    };
    let (world, target, serial) = load(load_world());
    assert_drawn(&manifest, &world, &target);
    let palette_pages = target.pages.values().filter(|page| page.palette).count();
    assert!(palette_pages > 1, "{palette_pages}");
    assert!(target.pages.values().any(|page| page.maps.is_some()));
    for participants in [1, 2, 3, 6] {
        let (world, _, found) = load(forked(load_world(), participants));
        assert_eq!(
            world.resource::<SystemWorkers>().started(),
            participants > 1
        );
        for (when, (found, wanted)) in ["loaded", "repacked"].iter().zip(found.iter().zip(&serial))
        {
            assert_eq!(found.0, wanted.0, "{when} by {participants}");
            assert!(found.1 == wanted.1, "{when} by {participants}: the bytes");
        }
    }
}

#[test]
fn a_batch_refuses_what_the_serial_load_refuses() {
    let dir = tempdir();
    // `dir/<name>.png`: four frames of 8 texels a side in stripes, each
    // frame's colors `step` on from the last one's, some texels clear.
    let stripes = |name: String, first: u32, step: u32| {
        let image = image::RgbaImage::from_fn(32, 8, |x, y| {
            let n = first + x / 8 * step + x % 8 % 6;
            let [red, green, blue, _] = n.wrapping_mul(0x009E_3779).to_le_bytes();
            let alpha = if (x + y) % 7 == 0 { 0 } else { 255 };
            image::Rgba([red, green, blue, alpha])
        });
        image.save(dir.join(format!("{name}.png"))).unwrap();
    };
    // Sheets that bring some colors and normals each, but for every fifth,
    // which has the first one's. Two Aseprite files part them in three.
    let mut sheets = Vec::new();
    for n in 0..30 {
        let first = if n % 5 == 4 { 0 } else { n * 4 };
        stripes(format!("s{n:02}"), first * 3, 3);
        stripes(format!("s{n:02}_n"), first * 2, 2);
        let glow = ["", r#", "emissive_mask": "s00_n.png""#][n as usize % 2];
        sheets.push(format!(
            r#""s{n:02}": {{"path": "s{n:02}.png", "frame": [8, 8], "pack": "drawn",
                "normal_map": "s{n:02}_n.png"{glow}}}"#
        ));
    }
    write_aseprite(&dir, "s09_a");
    write_aseprite(&dir, "s19_b");
    let manifest = manifest_of(
        &dir,
        &format!(
            r#"{{"sheets": {{{}}}, "aseprite": {{"a": {{"path": "s09_a.aseprite"}},
                "b": {{"path": "s19_b.aseprite"}}}}}}"#,
            sheets.join(", ")
        ),
    );
    let load = |world: World| {
        let (world, target) = load_into(&manifest, world, HeadlessTarget::of_side(64));
        (left_by(&world, &target), palette_counts(&world), target)
    };
    let all = load(load_world()).1;
    let half = [all[0] / 2, all[1] / 2];
    for room in [[half[0], all[1]], [all[0], half[1]], half] {
        let (serial, _, target) = load(world_with_room(room));
        let pages = target.pages.values();
        let refused = pages.filter(|page| page.maps.is_some()).count();
        assert!(refused > 0, "{room:?} of {all:?}");
        for participants in [1, 2, 3, 6] {
            let (found, ..) = load(forked(world_with_room(room), participants));
            assert_eq!(found.0, serial.0, "{room:?} by {participants}");
            assert!(found.1 == serial.1, "{room:?} by {participants}: the bytes");
        }
    }
}

#[test]
fn the_first_broken_file_is_the_loads_error() {
    let dir = tempdir();
    // A third go on a palette page. Two of one size have a glow in a file of
    // its own.
    write_flat(&dir, "glow", [10, 11], 0);
    let manifest = many_pictures(&dir, 60, |n| match n {
        10 | 45 => r#", "pack": "drawn", "normal_map": {"derive": "bevel"},
            "emissive_mask": "glow.png""#
            .to_string(),
        _ if n % 3 == 0 => LIT_DRAWN.to_string(),
        _ => String::new(),
    });
    let paths = ["p044", "p051"].map(|id| dir.join(format!("{id}.png")));
    let whole = paths.clone().map(|path| fs::read(path).unwrap());
    let mend = || {
        for (path, bytes) in paths.iter().zip(&whole) {
            fs::write(path, bytes).unwrap();
        }
    };
    // The first does not decode, or is larger than a page; a later one does
    // not decode either way.
    let breaks: [&dyn Fn(); 2] = [&|| fs::write(&paths[0], "half saved").unwrap(), &|| {
        write_flat(&dir, "p044", [63, 4], 9);
    }];

    // What a load fails by, asked again where it stopped; and a repack of a
    // load that finished, which then has a glow of another size before both.
    let fail = |participants: usize| {
        let new_world = || match participants {
            0 => load_world(),
            _ => forked(load_world(), participants),
        };
        let (mut errors, mut left) = (Vec::new(), Vec::new());
        for broken in breaks {
            mend();
            let target = HeadlessTarget::of_side(64);
            let (mut world, mut repacked) = load_into(&manifest, new_world(), target);
            let pages = repacked.pages.clone();
            fs::write(&paths[1], "half saved").unwrap();
            broken();

            let (mut failed, mut target) = (new_world(), HeadlessTarget::of_side(64));
            let mut plan = LoadPlan::new(manifest.clone(), &mut failed);
            let mut error = || loop {
                match plan.run_next_into(&mut failed, &mut target) {
                    Ok(more) => assert!(more, "it loaded"),
                    Err(why) => return format!("{why:#}"),
                }
            };
            let (first, again) = (error(), error());
            assert_eq!(first, again);
            assert_eq!(plan.done(), 44);
            assert!(!target.uploads.is_empty() && target.pages.is_empty());
            let assets = failed.resource::<AssetRegistry>();
            assert_eq!(assets.sprite_names().count(), 0);
            errors.push(first);

            for side in [11, 5] {
                write_flat(&dir, "glow", [10, side], 0);
                let nearest = FilterMode::Nearest;
                let repack = super::atlas::repack_filter(nearest, &mut world, &mut repacked);
                let owed = world.resource::<AtlasRegistry>().owed(nearest).unwrap();
                errors.push(format!("{repack:?} {owed}"));
                assert!(repacked.pages == pages, "the last pages stand");
                left.push(left_by(&world, &repacked));
            }
            write_flat(&dir, "glow", [10, 11], 0);
        }
        mend();
        (errors, left)
    };
    let (serial, serial_left) = fail(0);
    let lost = "sprite 'p010' has an invalid lit sibling; keeping previous atlas) p010";
    for (error, wanted) in serial.iter().zip([
        "p044.png'",
        "Ok(()) p044",
        lost,
        "'p044' (63x4) is larger than an atlas page",
        "Ok(()) p044",
        lost,
    ]) {
        assert!(error.contains(wanted), "{error}: {wanted}");
    }
    for participants in [1, 2, 3, 6] {
        let (errors, left) = fail(participants);
        assert_eq!(errors, serial, "{participants}");
        for (at, (found, wanted)) in left.iter().zip(&serial_left).enumerate() {
            assert_eq!(found.0, wanted.0, "repack {at} by {participants}");
            assert!(found.1 == wanted.1, "repack {at} by {participants}: bytes");
        }
    }
}

/// Redo 8.3: a repack draws a frame that its file no longer holds clear, and
/// the rest of its class as it was.
#[test]
fn a_frame_its_file_lost_repacks_clear() {
    let dir = tempdir();
    write_boxed(&dir, "lamp", [4, 4], [1, 1, 2, 2], 90);
    let sheet_of = |frames: u32| {
        for name in ["walk", "walk_n"] {
            let size = [frames * 4, 4];
            write_boxed(&dir, name, size, [0, 0, size[0], size[1]], 120);
        }
    };
    sheet_of(3);
    let manifest = manifest_of(
        &dir,
        r#"{"sprites": {"lamp": {"path": "lamp.png"}},
            "sheets": {"walk": {"path": "walk.png", "frame": [4, 4],
                "normal_map": "walk_n.png"}}}"#,
    );
    for world in [load_world(), forked(load_world(), 3)] {
        sheet_of(3);
        let (mut world, mut target) = load_into(&manifest, world, HeadlessTarget::of_side(64));
        let rest = |world: &World, target: &HeadlessTarget| {
            ["lamp", "walk_0", "walk_1"].map(|id| held(world, target, id))
        };
        let before = rest(&world, &target);

        sheet_of(2);
        let nearest = FilterMode::Nearest;
        super::atlas::repack_filter(nearest, &mut world, &mut target).unwrap();
        assert_eq!(world.resource::<AtlasRegistry>().owed(nearest), None);
        assert_eq!(rest(&world, &target), before);
        let clear = BLANK.map(|texel| texel.repeat(16)).to_vec();
        assert_eq!(held(&world, &target, "walk_2"), ([0, 0, 4, 4], clear));
    }
}

#[test]
fn a_batch_keeps_to_its_budget() {
    let dir = tempdir();
    // Of a MiB each: 24 plain, one that 64 entries name whole, and eight
    // with two maps. Then an Aseprite file and two small ones.
    let mut entries = Vec::new();
    let mut entry = |id: String, file: String, rest: &str| {
        entries.push(format!(r#""{id}": {{"path": "{file}"{rest}}}"#));
    };
    let picture = write_flat(&dir, "a00", [512, 512], 50);
    let mut named = |name: String, ids: usize, rest: &str| {
        let file = format!("{name}.png");
        if name != "a00" {
            fs::copy(&picture, dir.join(&file)).unwrap();
        }
        (0..ids).for_each(|id| entry(format!("{name}_{id}"), file.clone(), rest));
    };
    (0..24).for_each(|n| named(format!("a{n:02}"), 1, ""));
    named("b".to_string(), 64, "");
    (0..8).for_each(|n| named(format!("c{n}"), 1, a_third_lit(0)));
    write_aseprite(&dir, "d");
    for name in ["e0", "e1"] {
        write_flat(&dir, name, [4, 4], 50);
        entry(name.to_string(), format!("{name}.png"), "");
    }
    let manifest = manifest_of(
        &dir,
        &format!(
            r#"{{"sprites": {{{}}}, "aseprite": {{"d": {{"path": "d.aseprite"}}}}}}"#,
            entries.join(", ")
        ),
    );

    // How many files each batch decodes, whose pictures keep to 10 MiB a
    // participant where there is more than one.
    for (participants, batches) in [
        (1, vec![1; 36]),
        (2, vec![20, 4, 1, 6, 2, 1, 2]),
        (3, vec![24, 1, 8, 1, 2]),
    ] {
        let mut world = forked(World::new(), participants);
        let mut manifest = manifest.clone();
        let mut files = super::atlas::Files::new(&manifest, false);
        let (mut found, mut count, mut bytes) = (Vec::new(), 0, 0);
        for file in 0..files.sprites.len() {
            let pictures = files.decode(file, &mut manifest, &mut world).unwrap();
            for picture in &pictures {
                let maps = [picture.normal(), picture.emissive()];
                let maps = maps.into_iter().flatten().chain([picture.picture().0]);
                bytes += maps.map(<[u8]>::len).sum::<usize>();
            }
            count += 1;
            if files.ahead() == 0 {
                assert!(count == 1 || bytes <= participants * (10 << 20), "{bytes}");
                found.push(std::mem::take(&mut count));
                bytes = 0;
            }
        }
        assert_eq!(found, batches, "{participants}");
        assert_eq!(manifest.sprites.len(), 24 + 64 + 8 + 1 + 2, "given back");
        // None of them is for a palette page, so there are no palettes.
        let atlas = world.get_resource::<AtlasRegistry>();
        assert!(atlas.is_none_or(|atlas| atlas.palettes.is_none()));
    }
}

#[test]
fn the_art_counts_a_palette_page_at_four_bytes() {
    use crate::testing::{ArtPage, art_pages};
    let dir = tempdir();
    for (name, shade) in [("lamp", 90), ("wall", 120), ("rug", 150)] {
        write_boxed(&dir, name, [16, 24], [4, 5, 6, 9], shade);
    }
    write_flat(&dir, "glow", [16, 24], 0);
    let derived = r#""normal_map": {"derive": "bevel"}"#;
    let manifest = |lamp: &str| {
        let sprites = format!(
            r#"{{"sprites": {{"lamp": {{"path": "lamp.png", {lamp}}},
                "wall": {{"path": "wall.png", {derived}}},
                "rug": {{"path": "rug.png", "pack": "drawn"}}}}}}"#
        );
        manifest_of(&dir, &sprites);
        dir.join("manifest.json")
    };
    let lit = format!(r#""pack": "drawn", {derived}, "emissive_mask": "glow.png""#);
    let pages = art_pages(manifest(&lit), 8192, false).unwrap();
    let of = |page: &ArtPage| {
        (
            [page.width, page.height],
            page.maps,
            page.palette,
            page.bytes(),
        )
    };
    // The palettes with the page, two of 128 x 64 texels and one of 1024 x
    // 512: every page of them has room for.
    let palettes = (128 * 64 * 2 + 1024 * 512) * 4;
    let wanted = [
        ([32, 32], true, false, 32 * 32 * 12),
        ([8, 11], false, true, 8 * 11 * 4 + palettes),
        ([8, 11], false, false, 8 * 11 * 4),
    ];
    assert_eq!(pages.iter().map(of).collect::<Vec<_>>(), wanted);
    // Every one that may by its drawn box: the wall is on the lamp's page.
    let pages = art_pages(manifest(&lit), 8192, true).unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(
        of(&pages[0]),
        ([16, 11], false, true, 16 * 11 * 4 + palettes)
    );

    // A load draws a picture without the glow that does not load, and the
    // palettes without its colors, so the count refuses it. One that is not
    // lit has no glow to miss.
    write_flat(&dir, "glow", [16, 23], 0);
    let error = art_pages(manifest(&lit), 8192, false)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("glow.png', the emissive mask of sprite 'lamp'"),
        "{error}"
    );
    let plain = r#""pack": "drawn", "emissive_mask": "glow.png""#;
    assert_eq!(art_pages(manifest(plain), 8192, false).unwrap().len(), 2);
}
