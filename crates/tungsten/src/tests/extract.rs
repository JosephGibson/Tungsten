use super::*;
use crate::extract_tilemaps;
use crate::testing::Harness;
use crate::{App, DebugHud};
use glam::Vec2;
use std::path::PathBuf;
use tungsten_core::assets::{LayerKind, TilemapRegistry, UvRect};
use tungsten_core::{
    AssetRegistry, CameraController, CameraRig, Config, FilterMode, FixedRig, Orientation, Plugin,
    Schedule, Sprite, SpriteAssetId, TextureHandle, TilemapData, TilemapInstance, TilemapLayer,
    Transform, Visibility, WorldLabel,
};
use tungsten_render::SpriteInstance;

fn new_app() -> App {
    let mut app = App::new(Config::default()).expect("App::new failed");
    // The text channel alone in `draw().text`.
    app.world_mut().resource_mut::<DebugHud>().enabled = false;
    app
}

/// Registers a 16 x 16 sprite on atlas page `page`.
fn register(world: &mut World, id: &str, page: u32) -> SpriteAssetId {
    world.resource_mut::<AssetRegistry>().register_sprite(
        id.to_string(),
        FilterMode::Nearest,
        16,
        16,
        PathBuf::from(format!("test/{id}.png")),
        TextureHandle(page),
        UvRect::FULL,
        None,
        None,
        None,
    )
}

fn spawn_sprite(world: &mut World, asset: SpriteAssetId, position: Vec2, z_order: i32) {
    let mut sprite = Sprite::new(asset);
    sprite.z_order = z_order;
    world.spawn_with((
        Transform {
            position,
            rotation: 0.0,
            scale: Vec2::ONE,
        },
        sprite,
        Visibility::default(),
    ));
}

/// A map `width` tiles wide at the origin, one render layer of tileset
/// entry 0, `tile`.
fn add_map(world: &mut World, tile: &str, width: u32, height: u32) {
    let mut map = TilemapData::new(16, 16, width, height);
    map.tileset = vec![tile.to_string()];
    map.layers = vec![TilemapLayer {
        name: "ground".to_string(),
        kind: LayerKind::Render,
        tiles: vec![0; (width * height) as usize],
    }];
    world
        .resource_mut::<TilemapRegistry>()
        .insert("map".to_string(), map);
    world.spawn_with((TilemapInstance::new("map", Vec2::ZERO),));
}

/// Every field of each batch and of its instances, as text.
fn batches_text(batches: &[SpriteBatch]) -> Vec<String> {
    batches
        .iter()
        .map(|batch| {
            format!(
                "{:?} {:?} {:?} {} {:?} {:?}",
                batch.texture,
                batch.filter,
                batch.material_id,
                batch.lit,
                batch.uniform_overrides,
                batch.instances
            )
        })
        .collect()
}

/// The draw list: one entry per instance with its batch's texture, filter,
/// lighting, material and overrides, so batch boundaries do not count.
fn draw_list(batches: &[SpriteBatch]) -> Vec<String> {
    batches
        .iter()
        .flat_map(|batch| {
            batch.instances.iter().map(move |instance| {
                format!(
                    "{:?} {:?} {} {:?} {:?} {:?}",
                    batch.texture,
                    batch.filter,
                    batch.lit,
                    batch.material_id,
                    batch.uniform_overrides,
                    instance
                )
            })
        })
        .collect()
}

fn debug_text<T: std::fmt::Debug>(items: &[T]) -> Vec<String> {
    items.iter().map(|item| format!("{item:?}")).collect()
}

/// One batch on page `page` with one instance at `z_norm`.
fn batch(page: u32, z_norm: f32) -> SpriteBatch {
    let mut batch = SpriteBatch::new(TextureHandle(page), FilterMode::Linear);
    let mut instance = SpriteInstance::whole([page as f32, 2.5], [3.0, 4.0], 0.25, [1, 2, 3, 4]);
    instance.z_norm = z_norm;
    batch.instances = vec![instance];
    batch
}

fn quad(page: u32) -> QuadInstance {
    QuadInstance {
        position: [page as f32, 1.0],
        size: [2.0, 3.0],
        color: [0.25, 0.5, 0.75, 1.0],
    }
}

fn section(content: &str) -> TextSection {
    TextSection {
        content: content.to_string(),
        font_id: "ui".to_string(),
        font_size: 16.0,
        line_height: 20.0,
        color: [255; 4],
        position: [10.0, 20.0],
        ..TextSection::default()
    }
}

/// Adds one sprite, quad and text contribution, each marked by `page`.
fn contribute(world: &mut World, name: &'static str, page: u32, z_norm: f32) {
    let extracts = world.resource_mut::<Extracts>();
    extracts.add_sprites(move |_| vec![batch(page, z_norm)]);
    extracts.add_quads(move |_| vec![quad(page)]);
    extracts.add_text(move |_| vec![section(name)]);
}

struct PluginA;

impl Plugin for PluginA {
    fn build(&self, _schedule: &mut Schedule, world: &mut World) {
        contribute(world, "a", 10, 0.0);
    }
}

struct PluginB;

impl Plugin for PluginB {
    fn build(&self, _schedule: &mut Schedule, world: &mut World) {
        contribute(world, "b", 11, 0.75);
    }
}

#[test]
fn default_draws_tilemaps_then_sprites() {
    // No map: the frame's batches are the sprite extract's own.
    let mut app = new_app();
    let quad_id = register(app.world_mut(), "quad", 0);
    spawn_sprite(app.world_mut(), quad_id, Vec2::new(40.0, 30.0), 0);
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    assert_eq!(draw.sprites.len(), 1);
    assert_eq!(
        batches_text(&draw.sprites),
        batches_text(&extract_sprites_default(harness.world()))
    );

    // A 2 x 1 map: its tiles at the far plane, then the sprite.
    register(harness.world_mut(), "tile", 1);
    add_map(harness.world_mut(), "tile", 2, 1);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    let mut expected = extract_tilemaps(harness.world());
    let tiles: usize = expected.iter().map(|batch| batch.instances.len()).sum();
    assert_eq!(tiles, 2);
    for tile in expected.iter_mut().flat_map(|batch| &mut batch.instances) {
        tile.z_norm = 1.0;
    }
    expected.extend(extract_sprites_default(harness.world()));
    assert_eq!(draw_list(&draw.sprites), draw_list(&expected));
}

#[test]
fn default_tiles_stay_under_sprites_under_gpu_depth() {
    let mut app = new_app();
    let world = app.world_mut();
    register(world, "tile", 1);
    let quad_id = register(world, "quad", 0);
    add_map(world, "tile", 4, 2);
    spawn_sprite(world, quad_id, Vec2::new(8.0, 8.0), 0);
    spawn_sprite(world, quad_id, Vec2::new(12.0, 12.0), 1);
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");

    // The extract writes `z_norm` under either sort; `gpu_depth` tests it
    // with `LessEqual` against a 1.0 clear.
    let depths = |page: u32| -> Vec<f32> {
        draw.sprites
            .iter()
            .filter(|batch| batch.texture == TextureHandle(page))
            .flat_map(|batch| batch.instances.iter().map(|instance| instance.z_norm))
            .collect()
    };
    let tiles = depths(1);
    assert_eq!(tiles.len(), 8);
    assert!(tiles.iter().all(|&z| z == 1.0), "{tiles:?}");
    // In draw order: the later-drawn sprite has the lower value.
    let sprites = depths(0);
    assert_eq!(sprites.len(), 2);
    assert!(1.0 > sprites[0] && sprites[0] > sprites[1], "{sprites:?}");
}

#[test]
fn contributions_follow_the_default_in_registration_order() {
    let mut app = new_app();
    app.add_plugin(PluginA);
    app.add_plugin(PluginB);
    contribute(app.world_mut(), "game", 12, 0.0);
    let quad_id = register(app.world_mut(), "quad", 0);
    spawn_sprite(app.world_mut(), quad_id, Vec2::new(40.0, 30.0), 0);
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");

    // B's batch keeps the nonzero `z_norm` its closure wrote.
    let mut expected = extract_sprites_default(harness.world());
    assert_eq!(expected.len(), 1);
    expected.extend([batch(10, 0.0), batch(11, 0.75), batch(12, 0.0)]);
    assert_eq!(batches_text(&draw.sprites), batches_text(&expected));
    assert_eq!(
        debug_text(&draw.quads),
        debug_text(&[quad(10), quad(11), quad(12)])
    );
    assert_eq!(
        debug_text(&draw.text),
        debug_text(&[section("a"), section("b"), section("game")])
    );
}

#[test]
fn replace_keeps_contributions() {
    // Alone, the replacement is all the channel draws: the sprite in the
    // world went with the default.
    let mut app = new_app();
    let quad_id = register(app.world_mut(), "quad", 0);
    spawn_sprite(app.world_mut(), quad_id, Vec2::new(40.0, 30.0), 0);
    app.set_extract_sprites(|_| vec![batch(20, 0.0)]);
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    assert_eq!(batches_text(&draw.sprites), batches_text(&[batch(20, 0.0)]));

    // With A, added before or after the replace: the replacement's, then A's.
    for plugin_first in [true, false] {
        let mut app = new_app();
        if plugin_first {
            app.add_plugin(PluginA);
        }
        app.set_extract_sprites(|_| vec![batch(20, 0.0)]);
        if !plugin_first {
            app.add_plugin(PluginA);
        }
        let mut harness = Harness::new(app);
        harness.step(1);
        let draw = harness.draw().expect("a completed frame");
        assert_eq!(
            batches_text(&draw.sprites),
            batches_text(&[batch(20, 0.0), batch(10, 0.0)]),
            "plugin first: {plugin_first}"
        );
    }
}

#[test]
fn last_replace_wins() {
    let mut app = new_app();
    app.set_extract_sprites(|_| vec![batch(20, 0.0)]);
    app.set_extract_quads(|_| vec![quad(20)]);
    app.set_extract_text(|_| vec![section("first")]);
    let extracts = app.world_mut().resource_mut::<Extracts>();
    extracts.replace_sprites(|_| vec![batch(21, 0.0)]);
    extracts.replace_quads(|_| vec![quad(21)]);
    extracts.replace_text(|_| vec![section("second")]);
    app.set_extract_text(|_| vec![section("third")]);
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    assert_eq!(batches_text(&draw.sprites), batches_text(&[batch(21, 0.0)]));
    assert_eq!(debug_text(&draw.quads), debug_text(&[quad(21)]));
    assert_eq!(debug_text(&draw.text), debug_text(&[section("third")]));
}

/// A harness on an 800 x 600 window at scale 1, with the camera at the
/// origin.
fn label_harness() -> Harness {
    let mut app = new_app();
    let world = app.world_mut();
    world.insert_resource(crate::WindowSize {
        width: 800,
        height: 600,
    });
    world.insert_resource(tungsten_core::ScaleFactor::default());
    Harness::new(app)
}

fn push_label(harness: &mut Harness, label: WorldLabel) {
    harness
        .world_mut()
        .resource_mut::<WorldLabels>()
        .push(label);
}

fn label_counts(harness: &Harness) -> (u32, u32, u32) {
    let counts = harness.world().resource::<crate::RenderCounts>();
    (
        counts.world_labels,
        counts.world_labels_culled,
        counts.world_labels_dropped,
    )
}

fn drawn_labels(harness: &Harness) -> Vec<WorldLabelRun> {
    harness.draw().expect("a frame ran").world_labels.clone()
}

#[test]
fn world_labels_project_through_the_camera() {
    let mut harness = label_harness();
    harness.world_mut().resource_mut::<CameraController>().rig =
        CameraRig::fixed(FixedRig::Corner(Vec2::new(100.0, 50.0))).with_zoom(2.0);
    let label = WorldLabel::new("12", Vec2::new(150.0, 80.0), "sans", 14.0)
        .with_offset(Vec2::new(4.0, -10.0))
        .with_pivot(Vec2::new(0.0, 0.5))
        .with_line_height(18.0)
        .with_color([255, 0, 0, 255]);
    push_label(&mut harness, label.clone());
    harness.step(1);
    let runs = drawn_labels(&harness);
    assert_eq!(runs.len(), 1);
    let run = &runs[0];
    // (150 - 100) * 2 + 4, (80 - 50) * 2 - 10.
    assert_eq!(run.position, [104.0, 50.0]);
    assert_eq!(run.pivot, [0.0, 0.5]);
    assert_eq!(run.content, "12");
    assert_eq!(run.font_id, "sans");
    assert_eq!((run.font_size, run.line_height), (14.0, 18.0));
    assert_eq!(run.color, [255, 0, 0, 255]);
    assert_eq!(run.scale, 1.0);

    // The offset is in UI units: it scales with the display; the anchor's
    // projection does not.
    harness
        .world_mut()
        .resource_mut::<tungsten_core::ScaleFactor>()
        .set_ui_scale(2.0);
    push_label(&mut harness, label);
    harness.step(1);
    let run = &drawn_labels(&harness)[0];
    assert_eq!(run.position, [108.0, 40.0]);
    assert_eq!(run.scale, 2.0);
}

#[test]
fn world_labels_cull_outside_the_view() {
    let mut harness = label_harness();
    // The margin is 64 UI units around the 800 x 600 view.
    for (text, x, y) in [
        ("left in", -60.0, 10.0),
        ("left out", -70.0, 10.0),
        ("right in", 860.0, 10.0),
        ("right out", 870.0, 10.0),
        ("below out", 10.0, 670.0),
        ("centre", 400.0, 300.0),
    ] {
        push_label(
            &mut harness,
            WorldLabel::new(text, Vec2::new(x, y), "mono", 11.0),
        );
    }
    harness.step(1);
    let kept: Vec<_> = drawn_labels(&harness)
        .into_iter()
        .map(|run| run.content)
        .collect();
    assert_eq!(kept, ["left in", "right in", "centre"]);
    assert_eq!(label_counts(&harness), (3, 3, 0));

    // A tighter margin culls the near ones too.
    harness
        .world_mut()
        .resource_mut::<WorldLabels>()
        .set_cull_margin(0.0);
    push_label(
        &mut harness,
        WorldLabel::new("left in", Vec2::new(-60.0, 10.0), "mono", 11.0),
    );
    harness.step(1);
    assert!(drawn_labels(&harness).is_empty());
    assert_eq!(label_counts(&harness), (0, 1, 0));
}

#[test]
fn world_labels_cap_drops_the_latest() {
    let mut harness = label_harness();
    harness.world_mut().resource_mut::<WorldLabels>().set_cap(2);
    push_label(
        &mut harness,
        WorldLabel::new("off", Vec2::new(-500.0, 0.0), "mono", 11.0),
    );
    for text in ["a", "b", "c", "d"] {
        push_label(
            &mut harness,
            WorldLabel::new(text, Vec2::new(10.0, 10.0), "mono", 11.0),
        );
    }
    harness.step(1);
    let kept: Vec<_> = drawn_labels(&harness)
        .into_iter()
        .map(|run| run.content)
        .collect();
    // Culled labels do not count against the cap.
    assert_eq!(kept, ["a", "b"]);
    assert_eq!(label_counts(&harness), (2, 1, 2));
}

#[test]
fn world_labels_last_one_frame() {
    let mut harness = label_harness();
    push_label(
        &mut harness,
        WorldLabel::new("hit", Vec2::new(10.0, 10.0), "mono", 11.0),
    );
    harness.step(1);
    assert_eq!(drawn_labels(&harness).len(), 1);
    assert!(harness.world().resource::<WorldLabels>().is_empty());
    harness.step(1);
    assert!(drawn_labels(&harness).is_empty());
    assert_eq!(label_counts(&harness), (0, 0, 0));
}

#[test]
fn hidden_ui_hides_world_labels() {
    let mut harness = label_harness();
    harness
        .world_mut()
        .resource_mut::<UiDebug>()
        .hide_game_layers = true;
    push_label(
        &mut harness,
        WorldLabel::new("hit", Vec2::new(10.0, 10.0), "mono", 11.0),
    );
    harness.step(1);
    assert!(drawn_labels(&harness).is_empty());
    assert!(harness.world().resource::<WorldLabels>().is_empty());
    assert_eq!(label_counts(&harness), (0, 0, 0));
}

#[test]
fn label_scale_snaps_to_eighths() {
    let mut harness = label_harness();
    for scale in [1.0, 1.06, 1.07, 1.3, 1.6, 0.05] {
        push_label(
            &mut harness,
            WorldLabel::new("n", Vec2::new(10.0, 10.0), "mono", 11.0).with_scale(scale),
        );
    }
    harness.step(1);
    let scales: Vec<f32> = drawn_labels(&harness).iter().map(|run| run.scale).collect();
    // 0.05 snaps to 0 and draws nothing, counted as culled.
    assert_eq!(scales, [1.0, 1.0, 1.125, 1.25, 1.625]);
    assert_eq!(label_counts(&harness), (5, 1, 0));
    assert_eq!(LABEL_SCALE_STEP, 0.125);

    // The display's scale enters before the snap.
    harness
        .world_mut()
        .resource_mut::<tungsten_core::ScaleFactor>()
        .set_ui_scale(1.5);
    push_label(
        &mut harness,
        WorldLabel::new("n", Vec2::new(10.0, 10.0), "mono", 11.0).with_scale(1.1),
    );
    harness.step(1);
    // 1.1 * 1.5 = 1.65 snaps to 1.625.
    assert_eq!(drawn_labels(&harness)[0].scale, 1.625);
}

/// Sets layer 0 of the map `add_map` registered to draw at `z` among the
/// sprites.
fn raise(world: &mut World, z: i32) {
    use tungsten_core::assets::tilemap::LayerDraw;
    let tilemaps = world.resource_mut::<TilemapRegistry>();
    let mut map = tilemaps.get("map").expect("the map").clone();
    map.set_layer_draw(
        0,
        LayerDraw {
            z: Some(z),
            ..LayerDraw::DEFAULT
        },
    );
    tilemaps.insert("map".to_string(), map);
}

/// A 2 × 1 map at `z` 1 on page 1 among three sprites, page 2 at
/// `z_order` 0 and 1, page 3 at 2: each drawn batch's page and depths.
fn raised_frame() -> Vec<(u32, Vec<f32>)> {
    let mut app = new_app();
    let world = app.world_mut();
    register(world, "tile", 1);
    let low = register(world, "low", 2);
    let high = register(world, "high", 3);
    add_map(world, "tile", 2, 1);
    raise(world, 1);
    spawn_sprite(world, high, Vec2::new(4.0, 4.0), 2);
    spawn_sprite(world, low, Vec2::new(0.0, 0.0), 0);
    spawn_sprite(world, low, Vec2::new(8.0, 0.0), 1);
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    draw.sprites
        .iter()
        .map(|batch| {
            let depths = batch.instances.iter().map(|tile| tile.z_norm).collect();
            (batch.texture.0, depths)
        })
        .collect()
}

#[test]
fn a_z_layer_draws_between_lower_and_higher_sprites() {
    let drawn = raised_frame();
    // The layer after the sprite under its `z`, before the one at it.
    let pages: Vec<u32> = drawn.iter().map(|&(page, _)| page).collect();
    assert_eq!(pages, [2, 1, 2, 3]);
    assert_eq!(drawn[1].1.len(), 2, "both tiles");
}

#[test]
fn a_z_layer_takes_its_places_depth_under_gpu_depth() {
    // Four places, three sprites and the layer: the first drawn at 3/4,
    // the last at 0, both tiles at the layer's one.
    let depths: Vec<Vec<f32>> = raised_frame()
        .into_iter()
        .map(|(_, depths)| depths)
        .collect();
    assert_eq!(depths, [vec![0.75], vec![0.5, 0.5], vec![0.25], vec![0.0]]);
}

#[test]
fn a_map_without_z_layers_draws_as_before() {
    use tungsten_core::assets::tilemap::LayerDraw;
    // A tinted, unlit layer without a `z` stays under every sprite, at the
    // far plane, as the old base drew its tiles.
    let mut app = new_app();
    let world = app.world_mut();
    register(world, "tile", 1);
    let quad_id = register(world, "quad", 0);
    add_map(world, "tile", 2, 1);
    let tilemaps = world.resource_mut::<TilemapRegistry>();
    let mut map = tilemaps.get("map").unwrap().clone();
    map.set_layer_draw(
        0,
        LayerDraw {
            unlit: true,
            tint: [9, 8, 7, 6],
            ..LayerDraw::DEFAULT
        },
    );
    tilemaps.insert("map".to_string(), map);
    spawn_sprite(world, quad_id, Vec2::new(40.0, 30.0), -5);
    spawn_sprite(world, quad_id, Vec2::new(20.0, 30.0), 5);
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    let mut expected = extract_tilemaps(harness.world());
    for tile in expected.iter_mut().flat_map(|batch| &mut batch.instances) {
        tile.z_norm = 1.0;
    }
    expected.extend(extract_sprites_default(harness.world()));
    assert_eq!(draw_list(&draw.sprites), draw_list(&expected));
    assert_eq!(draw.sprites[0].instances[0].color, [9, 8, 7, 6]);

    // A raised layer out of view takes no place: the sprites keep their
    // depths.
    raise(harness.world_mut(), 0);
    harness.world_mut().resource_mut::<CameraController>().rig =
        CameraRig::fixed(FixedRig::Corner(Vec2::new(-5_000.0, 0.0)));
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    assert_eq!(
        draw_list(&draw.sprites),
        draw_list(&extract_sprites_default(harness.world()))
    );
}

#[test]
fn under_and_over_tile_slots_draw_in_their_places() {
    let slots = |app: &mut App| {
        let extracts = app.world_mut().resource_mut::<Extracts>();
        extracts.add_sprites(|_| vec![batch(32, 0.0)]);
        extracts.add_sprites_over_tiles(|_| vec![batch(31, 0.5)]);
        extracts.add_sprites_under_tiles(|_| vec![batch(30, 0.25)]);
    };
    let mut app = new_app();
    let world = app.world_mut();
    register(world, "tile", 1);
    let quad_id = register(world, "quad", 0);
    add_map(world, "tile", 1, 1);
    spawn_sprite(world, quad_id, Vec2::new(40.0, 30.0), 0);
    slots(&mut app);
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    let placed: Vec<(u32, f32)> = draw
        .sprites
        .iter()
        .map(|batch| (batch.texture.0, batch.instances[0].z_norm))
        .collect();
    // Under the tiles, the tiles, over them, the sprite, then the added;
    // both slots at the far plane.
    assert_eq!(
        placed,
        [(30, 1.0), (1, 1.0), (31, 1.0), (0, 0.0), (32, 0.0)]
    );

    // A replaced base draws after both slots, in their order.
    let mut app = new_app();
    slots(&mut app);
    app.set_extract_sprites(|_| vec![batch(20, 0.0)]);
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    let placed: Vec<(u32, f32)> = draw
        .sprites
        .iter()
        .map(|batch| (batch.texture.0, batch.instances[0].z_norm))
        .collect();
    assert_eq!(placed, [(30, 1.0), (31, 1.0), (20, 0.0), (32, 0.0)]);
}

#[test]
fn a_backdrop_repeats_across_the_view_and_runs_on_its_foot() {
    use tungsten_core::components::{Backdrop, BackdropRepeat};
    let mut app = new_app();
    let world = app.world_mut();
    let hills = register(world, "hills", 4);
    let quad_id = register(world, "quad", 0);
    spawn_sprite(world, quad_id, Vec2::new(40.0, 30.0), -100);
    world.spawn_with((
        Transform::from_position(Vec2::new(8.0, 600.0)),
        Backdrop {
            tint: [10, 20, 30, 255],
            repeat: BackdropRepeat::X,
            foot: true,
            ..Backdrop::new(hills)
        },
    ));
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    let (min, max) = {
        let world = harness.world();
        let (width, height) = crate::sprite_extract::render_viewport(world).unwrap();
        world
            .resource::<tungsten_core::CameraState>()
            .visible_world_aabb(width as f32, height as f32)
    };
    // The backdrop first, under even a sprite at -100.
    assert_eq!(draw.sprites[0].texture, TextureHandle(4));
    assert_eq!(draw.sprites[1].texture, TextureHandle(0));
    let copies: Vec<&SpriteInstance> = draw.sprites[0]
        .instances
        .iter()
        .filter(|copy| copy.size == [16.0, 16.0])
        .collect();
    let feet: Vec<&SpriteInstance> = draw.sprites[0]
        .instances
        .iter()
        .filter(|copy| copy.size != [16.0, 16.0])
        .collect();
    // Copies 16 px apart from 8 + 16k, from the one over the view's left
    // edge to the one over its right, each with its foot.
    let first = ((min.x - 8.0) / 16.0).floor() * 16.0 + 8.0;
    assert_eq!(copies[0].position, [first, 600.0]);
    assert!(copies.last().unwrap().position[0] + 16.0 >= max.x);
    assert!(
        copies
            .windows(2)
            .all(|pair| pair[1].position[0] - pair[0].position[0] == 16.0)
    );
    assert_eq!(feet.len(), copies.len());
    let foot = feet[0];
    assert_eq!(foot.position, [first, 616.0]);
    assert_eq!(foot.size, [16.0, max.y - 616.0]);
    // The last texel row's centre, held down the foot.
    assert_eq!(foot.uv_min, [0.0, 1.0 - 0.5 / 16.0]);
    assert_eq!(foot.uv_size, [1.0, 0.0]);
    assert!(
        draw.sprites[0]
            .instances
            .iter()
            .all(|copy| copy.color == [10, 20, 30, 255] && copy.z_norm == 1.0)
    );
}

#[test]
fn backdrops_share_a_batch_while_they_agree_on_being_solid() {
    use tungsten_core::SpriteAlpha;
    use tungsten_core::components::Backdrop;
    let mut app = new_app();
    let world = app.world_mut();
    // One page, four backdrops back to front: the sky, a cloud bank, the
    // hills and the hills again, faded.
    let sky = register(world, "sky", 4);
    let clouds = register(world, "clouds", 4);
    let hills = register(world, "hills", 4);
    let sprites = world.resource_mut::<AssetRegistry>();
    sprites.set_sprite_alpha("sky", SpriteAlpha::Opaque);
    sprites.set_sprite_alpha("clouds", SpriteAlpha::Blend);
    sprites.set_sprite_alpha("hills", SpriteAlpha::Cutout);
    let layer = |sprite, z_order, tint| Backdrop {
        z_order,
        tint,
        ..Backdrop::new(sprite)
    };
    for backdrop in [
        layer(sky, 0, [255; 4]),
        layer(clouds, 1, [255; 4]),
        layer(hills, 2, [9, 9, 9, 255]),
        layer(hills, 3, [255, 255, 255, 200]),
    ] {
        world.spawn_with((Transform::from_position(Vec2::ZERO), backdrop));
    }
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    let marks: Vec<(u32, bool, usize)> = draw
        .sprites
        .iter()
        .map(|batch| (batch.texture.0, batch.solid, batch.instances.len()))
        .collect();
    // The order stands; a batch ends where the mark changes.
    assert_eq!(
        marks,
        [(4, true, 1), (4, false, 1), (4, true, 1), (4, false, 1)]
    );

    // Unmeasured, as every backdrop was before the measure: one batch.
    let mut app = new_app();
    let world = app.world_mut();
    let sky = register(world, "sky", 4);
    let hills = register(world, "hills", 4);
    for (sprite, z_order) in [(sky, 0), (hills, 1)] {
        world.spawn_with((
            Transform::from_position(Vec2::ZERO),
            Backdrop {
                z_order,
                ..Backdrop::new(sprite)
            },
        ));
    }
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    assert_eq!(draw.sprites.len(), 1);
    assert!(!draw.sprites[0].solid);
    assert_eq!(draw.sprites[0].instances.len(), 2);
}

// Redo 8.12: standing tiles among the sprites under the isometric view.

/// Registers a `width` x `height` sprite on atlas page `page`.
fn register_sized(world: &mut World, id: &str, page: u32, (width, height): (u32, u32)) {
    world.resource_mut::<AssetRegistry>().register_sprite(
        id.to_string(),
        FilterMode::Nearest,
        width,
        height,
        PathBuf::from(format!("test/{id}.png")),
        TextureHandle(page),
        UvRect::FULL,
        None,
        None,
        None,
    );
}

/// Where [`isometric_room`]'s map starts on the ground: its view lies wholly
/// in the app camera's, which shows the world from its top-left corner.
const ROOM: Vec2 = Vec2::new(160.0, 0.0);

/// An app under the isometric view with a 5 x 5 map of 16 px cells at
/// [`ROOM`]: tileset entry 0, `floor`, over every cell of a ground layer, and
/// entry 1, `wall`, in a layer standing at `z` 0 on each of `walls`.
fn isometric_room(walls: &[(u32, u32)]) -> App {
    use tungsten_core::assets::tilemap::LayerDraw;
    let mut app = new_app();
    let world = app.world_mut();
    world.insert_resource(Orientation::Isometric);
    let mut map = TilemapData::new(16, 16, 5, 5);
    map.tileset = vec!["floor".to_string(), "wall".to_string()];
    let mut standing = vec![-1; 25];
    for &(col, row) in walls {
        standing[(row * 5 + col) as usize] = 1;
    }
    map.layers = vec![
        TilemapLayer {
            name: "floor".to_string(),
            kind: LayerKind::Render,
            tiles: vec![0; 25],
        },
        TilemapLayer {
            name: "walls".to_string(),
            kind: LayerKind::Render,
            tiles: standing,
        },
    ];
    map.set_layer_draw(
        1,
        LayerDraw {
            z: Some(0),
            ..LayerDraw::DEFAULT
        },
    );
    world
        .resource_mut::<TilemapRegistry>()
        .insert("map".to_string(), map);
    world.spawn_with((TilemapInstance::new("map", ROOM),));
    app
}

/// An actor on page `page` standing at ground `ROOM + at`, sorted as
/// `DepthSort` sorts it from a base of 0: by the rounded view height of its
/// point.
fn spawn_actor(world: &mut World, page: u32, at: Vec2) {
    let at = ROOM + at;
    let id = format!("actor{page}_{}_{}", at.x, at.y);
    let asset = {
        register_sized(world, &id, page, (16, 16));
        world.resource::<AssetRegistry>().sprite_id(&id).unwrap()
    };
    let z = Orientation::Isometric.to_view(at).y.round() as i32;
    spawn_sprite(world, asset, at, z);
}

/// The frame's drawn batches: each one's page, instance count and solidity.
fn isometric_frame(app: App) -> Vec<(u32, usize, bool)> {
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    draw.sprites
        .iter()
        .map(|batch| (batch.texture.0, batch.instances.len(), batch.solid))
        .collect()
}

#[test]
fn isometric_actors_behind_and_in_front_of_a_standing_wall_draw_around_it() {
    // The wall stands on cell (2, 2); its cells' ground centre, ROOM +
    // (40, 40), draws 120 down the screen, so its diagonal sorts at z 120.
    let mut app = isometric_room(&[(2, 2)]);
    let world = app.world_mut();
    register_sized(world, "floor", 5, (32, 16));
    register_sized(world, "wall", 1, (32, 40));
    // The cell behind (1, 2) sorts at 112, the one beside it (3, 1) at
    // 120, a tie, and the one in front (3, 2) at 128.
    spawn_actor(world, 2, Vec2::new(24.0, 40.0));
    spawn_actor(world, 3, Vec2::new(56.0, 24.0));
    spawn_actor(world, 4, Vec2::new(56.0, 40.0));
    let pages: Vec<u32> = isometric_frame(app)
        .iter()
        .map(|&(page, _, _)| page)
        .collect();
    // The floor under all; behind, the wall, then at the tie the actor
    // beside it after the tile; in front, last.
    assert_eq!(pages, [5, 2, 1, 3, 4]);
}

#[test]
fn isometric_a_ground_layers_solid_batch_stays_apart_from_the_merge() {
    use tungsten_core::SpriteAlpha;
    // Floors, walls and actors on one page, all opaque and nearest: the
    // walls and actors merge into one batch, which a sprite makes unsolid;
    // the ground layer's batch stays its own and solid.
    let mut app = isometric_room(&[(2, 2), (0, 4), (4, 0)]);
    let world = app.world_mut();
    register_sized(world, "floor", 1, (32, 16));
    register_sized(world, "wall", 1, (32, 40));
    for id in ["floor", "wall"] {
        world
            .resource_mut::<AssetRegistry>()
            .set_sprite_alpha(id, SpriteAlpha::Opaque);
    }
    spawn_actor(world, 1, Vec2::new(24.0, 40.0));
    spawn_actor(world, 1, Vec2::new(56.0, 40.0));
    assert_eq!(isometric_frame(app), [(1, 25, true), (1, 5, false)]);
}

#[test]
fn isometric_a_standing_layer_draws_diagonal_by_diagonal_from_the_back() {
    let every: Vec<(u32, u32)> = (0..5)
        .flat_map(|row| (0..5).map(move |col| (col, row)))
        .collect();
    let mut app = isometric_room(&every);
    let world = app.world_mut();
    register_sized(world, "floor", 5, (32, 16));
    register_sized(world, "wall", 1, (32, 40));
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    // One merged batch of the 25 walls after the floor's, each drawn
    // after every wall behind it: bottoms down the screen, then left to
    // right along a diagonal.
    assert_eq!(draw.sprites.len(), 2);
    let feet: Vec<(f32, f32)> = draw.sprites[1]
        .instances
        .iter()
        .map(|i| (i.position[1] + i.size[1], i.position[0]))
        .collect();
    assert_eq!(feet.len(), 25);
    assert!(feet.windows(2).all(|pair| pair[0] < pair[1]), "{feet:?}");
}

#[test]
fn a_world_labels_point_is_its_anchors_drawn_point_through_the_view() {
    let mut harness = label_harness();
    let world = harness.world_mut();
    world.insert_resource(Orientation::Isometric);
    world.resource_mut::<CameraController>().rig =
        CameraRig::fixed(FixedRig::Corner(Vec2::new(100.0, 50.0))).with_zoom(2.0);
    let label = WorldLabel::new("12", Vec2::new(200.0, 100.0), "sans", 14.0)
        .with_offset(Vec2::new(4.0, -10.0));
    push_label(&mut harness, label.clone());
    harness.step(1);
    // Ground (200, 100) draws at view (100, 150): (100 - 100) * 2 + 4,
    // (150 - 50) * 2 - 10, the camera's screen point plus the offset.
    let runs = drawn_labels(&harness);
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].position, [4.0, 190.0]);
    let camera = *harness.world().resource::<CameraState>();
    let expected = Orientation::Isometric.screen_at(&camera, label.anchor) + label.offset;
    assert_eq!(runs[0].position, expected.to_array());
    // The plain view would draw it at (204, 90).
    assert_ne!(runs[0].position, [204.0, 90.0]);
}

// Redo 8.13: floors drawn in bands.

use std::collections::BTreeMap;
use tungsten_core::{Above, Entity, Floor, Floors, PhysicsLayers, PrefabRegistry, ViewFocus};

/// Where the floors' maps start on the ground: under either view their
/// tiles, lifted or not, lie wholly in the app camera's view.
const HOUSE: Vec2 = Vec2::new(320.0, 64.0);

/// Physics layers `world`, layer 0, and `world_N` for each level `N`, and
/// a [`Floors`] table of those levels over the base `world`, `storey`
/// apart, drawing the floors above the focus's as `above` says.
fn floors_table(world: &mut World, storey: f32, above: Above, levels: &[i8]) {
    let names: Vec<String> = levels
        .iter()
        .map(|floor| format!("world_{floor}"))
        .collect();
    let physics = PhysicsLayers::new(
        std::iter::once(("world".to_owned(), 0)).chain(names.iter().cloned().zip(1..)),
    );
    let copies: Vec<[&str; 1]> = names.iter().map(|name| [name.as_str()]).collect();
    let levels: Vec<(i8, &[&str])> = (levels.iter().copied())
        .zip(copies.iter().map(|copy| &copy[..]))
        .collect();
    let table = Floors::new(storey, above, &["world"], &levels, &physics).expect("a table");
    world.insert_resource(physics);
    world.insert_resource(table);
}

/// Map `id` at [`HOUSE`], `width` x `height` cells of 16 px, with a render
/// layer per `(tile, floor)` over every cell, each of its own tileset entry.
fn add_floored_map(
    world: &mut World,
    id: &str,
    (width, height): (u32, u32),
    layers: &[(&str, i8)],
) {
    use tungsten_core::assets::tilemap::LayerDraw;
    let mut map = TilemapData::new(16, 16, width, height);
    map.tileset = layers.iter().map(|&(tile, _)| tile.to_string()).collect();
    map.layers = (0..layers.len())
        .map(|entry| TilemapLayer {
            name: format!("layer_{entry}"),
            kind: LayerKind::Render,
            tiles: vec![entry as i32; (width * height) as usize],
        })
        .collect();
    for (index, &(_, floor)) in layers.iter().enumerate() {
        map.set_layer_draw(
            index,
            LayerDraw {
                floor,
                ..LayerDraw::DEFAULT
            },
        );
    }
    world
        .resource_mut::<TilemapRegistry>()
        .insert(id.to_string(), map);
    world.spawn_with((TilemapInstance::new(id, HOUSE),));
}

/// A sprite on page `page` at ground `HOUSE + at`, its `z_order` `z`, on
/// floor `floor`.
fn spawn_on(world: &mut World, page: u32, at: Vec2, z: i32, floor: i8) -> Entity {
    let id = format!("sprite_{page}");
    let known = world.resource::<AssetRegistry>().sprite_id(&id);
    let asset = known.unwrap_or_else(|| register(world, &id, page));
    let mut sprite = Sprite::new(asset);
    sprite.z_order = z;
    let entity = world.spawn_with((
        Transform::from_position(HOUSE + at),
        sprite,
        Visibility::default(),
    ));
    if floor != 0 {
        world.insert(entity, Floor(floor));
    }
    entity
}

/// A focus at ground `HOUSE + at` on floor `floor`.
fn spawn_focus(world: &mut World, at: Vec2, floor: i8) {
    let entity = world.spawn_with((Transform::from_position(HOUSE + at), ViewFocus::default()));
    if floor != 0 {
        world.insert(entity, Floor(floor));
    }
}

/// The frame's instances in draw order: each one's page and top-left.
fn drawn_pages(app: App) -> Vec<(u32, [f32; 2])> {
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a completed frame");
    (draw.sprites.iter())
        .flat_map(|batch| (batch.instances.iter()).map(move |i| (batch.texture.0, i.position)))
        .collect()
}

/// The pages drawn, in order, each run of one page once.
fn page_runs(drawn: &[(u32, [f32; 2])]) -> Vec<u32> {
    let mut pages: Vec<u32> = drawn.iter().map(|&(page, _)| page).collect();
    pages.dedup();
    pages
}

#[test]
fn in_bands_a_floor_1_ground_tile_draws_after_floor_0s_sprites_and_before_floor_1s() {
    for orientation in [Orientation::Orthogonal, Orientation::Isometric] {
        let mut app = new_app();
        let world = app.world_mut();
        world.insert_resource(orientation);
        floors_table(world, 0.0, Above::Hide, &[1]);
        register(world, "ground_0", 1);
        register(world, "ground_1", 4);
        add_floored_map(world, "map", (2, 2), &[("ground_0", 0), ("ground_1", 1)]);
        spawn_on(world, 2, Vec2::new(8.0, 8.0), 5, 0);
        spawn_on(world, 3, Vec2::new(8.0, 8.0), -5, 1);
        // Floor 0's ground, the lowest floor's, under every sprite; floor
        // 1's at 2^21, after floor 0's sprite at 5 and before floor 1's at
        // 2^22 - 5.
        assert_eq!(
            page_runs(&drawn_pages(app)),
            [1, 2, 4, 3],
            "{orientation:?}"
        );
    }
}

#[test]
fn in_bands_a_basement_sprite_draws_under_floor_0s_ground() {
    let mut app = new_app();
    let world = app.world_mut();
    floors_table(world, 0.0, Above::Hide, &[-1]);
    register(world, "ground_0", 1);
    add_floored_map(world, "map", (2, 2), &[("ground_0", 0)]);
    spawn_on(world, 2, Vec2::new(8.0, 8.0), 100, -1);
    spawn_on(world, 3, Vec2::new(8.0, 8.0), -100, 0);
    // Floor 0 is above the lowest floor, -1: its ground goes among the
    // sprites at -2^21, over the basement's band and under floor 0's.
    assert_eq!(page_runs(&drawn_pages(app)), [2, 1, 3]);
}

#[test]
fn in_bands_two_maps_draw_under_one_table() {
    let mut app = new_app();
    let world = app.world_mut();
    floors_table(world, 0.0, Above::Hide, &[-1, 1]);
    register(world, "ground_0", 1);
    register(world, "upper", 4);
    add_floored_map(world, "upstairs", (2, 2), &[("upper", 1)]);
    add_floored_map(world, "downstairs", (2, 2), &[("ground_0", 0)]);
    spawn_on(world, 2, Vec2::new(8.0, 8.0), 0, 0);
    spawn_on(world, 3, Vec2::new(8.0, 8.0), 0, -1);
    // The basement actor, with no basement ground, under floor 0's ground;
    // the floor-0 actor over it; the other map's floor-1 ground over both.
    assert_eq!(page_runs(&drawn_pages(app)), [3, 1, 2, 4]);
}

#[test]
fn in_bands_floor_1s_tiles_and_sprites_draw_a_storey_up() {
    for orientation in [Orientation::Orthogonal, Orientation::Isometric] {
        let mut app = new_app();
        let world = app.world_mut();
        world.insert_resource(orientation);
        floors_table(world, 24.0, Above::Hide, &[1]);
        register(world, "ground_0", 1);
        register(world, "ground_1", 4);
        add_floored_map(world, "map", (1, 1), &[("ground_0", 0), ("ground_1", 1)]);
        spawn_on(world, 2, Vec2::new(8.0, 8.0), 0, 0);
        spawn_on(world, 3, Vec2::new(8.0, 8.0), 0, 1);
        let drawn = drawn_pages(app);
        let at = |page: u32| drawn.iter().find(|&&(p, _)| p == page).expect("drawn").1;
        assert_eq!(at(4), [at(1)[0], at(1)[1] - 24.0], "{orientation:?}");
        assert_eq!(at(3), [at(2)[0], at(2)[1] - 24.0], "{orientation:?}");
    }
}

/// Ground on floors 0, 1 and 2, pages 1, 4 and 5, and a sprite on each,
/// pages 2, 3 and 6, under a hiding table with levels 1 and 2 and a focus
/// on `focus`, or none: the pages drawn, each run once.
fn stacked(focus: Option<i8>) -> Vec<u32> {
    let mut app = new_app();
    let world = app.world_mut();
    floors_table(world, 0.0, Above::Hide, &[1, 2]);
    for (id, page) in [("ground_0", 1), ("ground_1", 4), ("ground_2", 5)] {
        register(world, id, page);
    }
    add_floored_map(
        world,
        "map",
        (2, 2),
        &[("ground_0", 0), ("ground_1", 1), ("ground_2", 2)],
    );
    for (page, floor) in [(2, 0), (3, 1), (6, 2)] {
        spawn_on(world, page, Vec2::new(8.0, 8.0), 0, floor);
    }
    if let Some(floor) = focus {
        spawn_focus(world, Vec2::new(24.0, 24.0), floor);
    }
    page_runs(&drawn_pages(app))
}

#[test]
fn in_bands_hide_with_the_focus_on_0_skips_floors_1_and_2() {
    assert_eq!(stacked(Some(0)), [1, 2]);
}

#[test]
fn in_bands_hide_with_the_focus_on_1_skips_floor_2_alone() {
    assert_eq!(stacked(Some(1)), [1, 2, 4, 3]);
}

#[test]
fn in_bands_no_focus_draws_every_floor() {
    assert_eq!(stacked(None), [1, 2, 4, 3, 5, 6]);
}

/// What each room's spawn gives its entities.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Hall;

/// Under `orientation`, room `hall`, 8 x 8 cells of 16 px at [`HOUSE`],
/// whose table cuts away the floors above the focus's, a storey of 16 and
/// level 1, with its place `hall` a cutaway over cells (2, 2) to (3, 3);
/// over it a map with a layer on each floor of `floors`, page 3 + floor,
/// floor 2 a roof's above the top level; and a focus on floor 0 at ground
/// `HOUSE + focus`. The tiles drawn on each page.
fn cutaway(orientation: Orientation, focus: Vec2, floors: &[i8]) -> BTreeMap<u32, usize> {
    use tungsten_core::assets::room::Room;
    let mut app = new_app();
    let world = app.world_mut();
    world.insert_resource(orientation);
    world.insert_resource(PhysicsLayers::new([
        ("world".to_owned(), 0),
        ("world_1".to_owned(), 1),
    ]));
    world.insert_resource(PrefabRegistry::new());
    let room = serde_json::json!({ "version": 1, "cell": [16, 16], "size": [8, 8],
        "floors": { "storey": 16, "above": "cut", "base": ["world"],
                    "levels": [{ "floor": 1, "layers": ["world_1"] }] },
        "places": [{ "id": "hall", "rect": [2, 2, 2, 2], "cutaway": true }] });
    world
        .insert_room("hall", Room::from_json(&room.to_string()).unwrap())
        .unwrap();
    world
        .spawn_room("hall", HOUSE.to_array(), &(Hall,))
        .unwrap();
    let layers: Vec<(String, i8)> = (floors.iter())
        .map(|&floor| (format!("floor_{floor}"), floor))
        .collect();
    for (id, floor) in &layers {
        register(world, id, 3 + *floor as u32);
    }
    let named: Vec<(&str, i8)> = (layers.iter())
        .map(|(id, floor)| (id.as_str(), *floor))
        .collect();
    add_floored_map(world, "over", (8, 8), &named);
    spawn_focus(world, focus, 0);
    let mut pages = BTreeMap::new();
    for (page, _) in drawn_pages(app) {
        *pages.entry(page).or_default() += 1;
    }
    pages
}

#[test]
fn in_bands_cut_inside_a_cutaway_hides_the_widened_rect_and_draws_the_rest() {
    // The focus in cell (2, 2) stands in `hall`, cells (2, 2) to (3, 3):
    // floor 1's tiles hide where their cells' ground centres lie in it
    // widened by a storey, 16 px, toward +y, cells (2, 2) to (3, 4) in the
    // plain view, and toward +x too under the isometric one, (2, 2) to
    // (4, 4); the rest of the 64 draw.
    let inside = Vec2::new(40.0, 40.0);
    let plain = cutaway(Orientation::Orthogonal, inside, &[1]);
    assert_eq!(plain, BTreeMap::from([(4, 64 - 2 * 3)]));
    let isometric = cutaway(Orientation::Isometric, inside, &[1]);
    assert_eq!(isometric, BTreeMap::from([(4, 64 - 3 * 3)]));
}

#[test]
fn in_bands_cut_outside_every_cutaway_draws_everything() {
    // The focus in cell (6, 6), outside `hall`: nothing above it hides.
    let outside = Vec2::new(104.0, 104.0);
    for orientation in [Orientation::Orthogonal, Orientation::Isometric] {
        let drawn = cutaway(orientation, outside, &[1, 2]);
        assert_eq!(drawn, BTreeMap::from([(4, 64), (5, 64)]), "{orientation:?}");
    }
}

#[test]
fn in_bands_the_roof_is_cut_over_its_place() {
    // The roof, on floor 2 above the top level, widened by two storeys:
    // cells (2, 2) to (3, 5) in the plain view, (2, 2) to (5, 5) under
    // the isometric one.
    let inside = Vec2::new(40.0, 40.0);
    let plain = cutaway(Orientation::Orthogonal, inside, &[1, 2]);
    assert_eq!(plain, BTreeMap::from([(4, 64 - 2 * 3), (5, 64 - 2 * 4)]));
    let isometric = cutaway(Orientation::Isometric, inside, &[1, 2]);
    assert_eq!(
        isometric,
        BTreeMap::from([(4, 64 - 3 * 3), (5, 64 - 4 * 4)])
    );
}

#[test]
fn in_bands_a_hidden_sprite_stays_hidden_in_a_one_batch_frame() {
    // Sprites alone on one page at one `z_order`: from the second frame the
    // extract takes its one-batch path, which hides the upper one too.
    let mut app = new_app();
    let world = app.world_mut();
    floors_table(world, 0.0, Above::Hide, &[1]);
    spawn_on(world, 2, Vec2::new(8.0, 8.0), 0, 0);
    spawn_on(world, 2, Vec2::new(40.0, 8.0), 0, 1);
    spawn_on(world, 2, Vec2::new(72.0, 8.0), 0, 0);
    spawn_focus(world, Vec2::ZERO, 0);
    let mut harness = Harness::new(app);
    for frame in 0..3 {
        harness.step(1);
        let draw = harness.draw().expect("a completed frame");
        let xs: Vec<f32> = (draw.sprites.iter())
            .flat_map(|batch| batch.instances.iter().map(|i| i.position[0]))
            .collect();
        assert_eq!(xs, [HOUSE.x + 8.0, HOUSE.x + 72.0], "frame {frame}");
    }
}

#[test]
fn upstairs_a_label_is_lifted_and_hidden_below_the_focuss_floor() {
    let label = |text: &str| WorldLabel::new(text, Vec2::new(150.0, 80.0), "sans", 14.0);
    for focus in [1, 0] {
        let mut harness = label_harness();
        let world = harness.world_mut();
        floors_table(world, 24.0, Above::Hide, &[1]);
        spawn_focus(world, Vec2::ZERO, focus);
        push_label(&mut harness, label("up").with_floor(1));
        push_label(&mut harness, label("down").with_floor(0));
        push_label(&mut harness, label("any"));
        harness.step(1);
        let runs: Vec<(String, [f32; 2])> = drawn_labels(&harness)
            .into_iter()
            .map(|run| (run.content, run.position))
            .collect();
        // With the focus upstairs the floor-1 label draws a storey up and
        // the floor-0 one, below the focus's floor, not at all; with the
        // focus downstairs, `hide` leaves out floor 1's. The label on no
        // floor draws at its anchor either way.
        let first = if focus == 1 {
            ("up".to_string(), [150.0, 56.0])
        } else {
            ("down".to_string(), [150.0, 80.0])
        };
        let any = ("any".to_string(), [150.0, 80.0]);
        assert_eq!(runs, [first, any], "the focus on {focus}");
        assert_eq!(label_counts(&harness), (2, 1, 0));
    }
}

#[test]
fn upstairs_the_extracts_and_cores_view_floor_agree() {
    use crate::sprite_extract::render_viewport;
    use crate::tilemap_extract::FloorView;
    use tungsten_core::camera::view_floor;
    for orientation in [Orientation::Orthogonal, Orientation::Isometric] {
        let mut app = new_app();
        let world = app.world_mut();
        world.insert_resource(orientation);
        floors_table(world, 24.0, Above::Cut, &[1, 2]);
        spawn_focus(world, Vec2::new(8.0, 8.0), 0);
        spawn_focus(world, Vec2::new(300.0, 200.0), 1);
        spawn_focus(world, Vec2::new(-200.0, 400.0), 2);
        for corner in [
            Vec2::ZERO,
            Vec2::new(-400.0, 300.0),
            Vec2::new(200.0, -100.0),
        ] {
            world.resource_mut::<CameraState>().position = corner;
            let camera = *world.resource::<CameraState>();
            let (width, height) = render_viewport(world).unwrap_or((1280, 720));
            let (min, max) = camera.visible_world_aabb(width as f32, height as f32);
            let core = view_floor(world, (min + max) * 0.5).map(|(floor, _)| floor);
            let extracts = FloorView::of(world).and_then(|view| view.focus);
            assert!(core.is_some());
            assert_eq!(extracts, core, "{orientation:?} at {corner}");
        }
    }
}
