use super::*;
use crate::WindowSize;
use glam::Vec2;
use std::collections::HashMap;
use std::path::PathBuf;
use tungsten_core::assets::{TilemapData, TilemapLayer, UvRect};

fn register(world: &mut World, id: &str, page: u32, filter: FilterMode, uv: UvRect) {
    register_as(world, id, page, filter, uv, false);
}

/// As [`register`], with a normal map when `lit`: the loader gives such a
/// sprite a lit atlas, under its albedo page's handle.
fn register_as(world: &mut World, id: &str, page: u32, filter: FilterMode, uv: UvRect, lit: bool) {
    world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing")
        .register_sprite(
            id.to_string(),
            filter,
            16,
            16,
            PathBuf::from(format!("test/{id}.png")),
            TextureHandle(page),
            uv,
            lit.then(|| PathBuf::from(format!("test/{id}_n.png"))),
            None,
            lit.then_some(TextureHandle(page)),
        );
}

fn layer(name: &str, kind: LayerKind, tiles: Vec<i32>) -> TilemapLayer {
    TilemapLayer {
        name: name.to_string(),
        kind,
        tiles,
    }
}

/// A world with a 1280 x 720 window, a camera at `camera` and one 16 px
/// tilemap, `width` tiles wide, at the origin.
fn world_with_map(camera: Vec2, tileset: &[&str], width: u32, layers: Vec<TilemapLayer>) -> World {
    let mut world = World::new();
    world.insert_resource(AssetRegistry::new());
    world.insert_resource(WindowSize {
        width: 1280,
        height: 720,
    });
    let mut state = CameraState::new();
    state.position = camera;
    world.insert_resource(state);

    let height = layers[0].tiles.len() as u32 / width;
    let mut map = TilemapData::new(16, 16, width, height);
    map.tileset = tileset.iter().map(ToString::to_string).collect();
    map.layers = layers;
    let mut tilemaps = TilemapRegistry::new();
    tilemaps.insert("map".to_string(), map);
    world.insert_resource(tilemaps);
    let e = world.spawn();
    world.insert(e, TilemapInstance::new("map", Vec2::ZERO));
    world
}

/// Every field of a batch and of its instances, as text.
fn batch_text(batch: &SpriteBatch) -> String {
    format!(
        "{:?} {:?} {:?} {} {:?} {:?}",
        batch.texture,
        batch.filter,
        batch.material_id,
        batch.lit,
        batch.uniform_overrides,
        batch.instances
    )
}

fn batches_text(batches: &[SpriteBatch]) -> Vec<String> {
    batches.iter().map(batch_text).collect()
}

/// The tilemap extract as it stood before tileset entries were cached and
/// the per-layer map became a first-seen list. A layer's batches come out of
/// a `HashMap`, so their order within the layer is arbitrary.
fn reference_extract(world: &World) -> Vec<Vec<SpriteBatch>> {
    let tilemaps = world.get_resource::<TilemapRegistry>().unwrap();
    let assets = world.get_resource::<AssetRegistry>().unwrap();
    let camera = world
        .get_resource::<CameraState>()
        .copied()
        .unwrap_or_default();
    let window = world.get_resource::<WindowSize>().copied().unwrap();
    let (view_min, view_max) = camera.visible_world_aabb(window.width as f32, window.height as f32);

    let mut layers_out = Vec::new();
    for (_entity, instance) in world.query::<(Entity, &TilemapInstance)>() {
        let data = tilemaps.get(&instance.id).unwrap();
        let tw = data.tile_width as f32;
        let th = data.tile_height as f32;
        let col_start = ((view_min.x - instance.origin.x) / tw).floor().max(0.0) as u32;
        let row_start = ((view_min.y - instance.origin.y) / th).floor().max(0.0) as u32;
        let col_end =
            (((view_max.x - instance.origin.x) / tw).ceil().max(0.0) as u32).min(data.width);
        let row_end =
            (((view_max.y - instance.origin.y) / th).ceil().max(0.0) as u32).min(data.height);
        if col_start >= col_end || row_start >= row_end {
            continue;
        }
        for layer in &data.layers {
            if layer.kind != LayerKind::Render {
                continue;
            }
            let mut per_texture: HashMap<u32, SpriteBatch> = HashMap::new();
            for row in row_start..row_end {
                for col in col_start..col_end {
                    let tile = layer.tiles[(row as usize) * (data.width as usize) + (col as usize)];
                    if tile < 0 {
                        continue;
                    }
                    let Some(sprite_id) = data.tileset.get(tile as usize) else {
                        continue;
                    };
                    let Some(asset) = assets.get_sprite(sprite_id) else {
                        continue;
                    };
                    per_texture
                        .entry(asset.atlas.0)
                        .or_insert_with(|| SpriteBatch::new(asset.atlas, asset.filter))
                        .instances
                        .push(SpriteInstance {
                            position: [
                                instance.origin.x + (col as f32) * tw,
                                instance.origin.y + (row as f32) * th,
                            ],
                            size: [tw, th],
                            rotation: 0.0,
                            color: [255; 4],
                            uv_min: asset.uv.min,
                            uv_size: [
                                asset.uv.max[0] - asset.uv.min[0],
                                asset.uv.max[1] - asset.uv.min[1],
                            ],
                            z_norm: 0.0,
                            _pad: 0.0,
                        });
                }
            }
            if !per_texture.is_empty() {
                layers_out.push(per_texture.into_values().collect());
            }
        }
    }
    layers_out
}

const HALF: UvRect = UvRect {
    min: [0.5, 0.0],
    max: [1.0, 0.5],
};

/// 96 x 60 tiles, larger than the view on both axes: three render layers on
/// one atlas page (one sparse, one empty), a collision layer, an unregistered
/// tileset entry and a tile index past the tileset.
fn single_page_world(camera: Vec2) -> World {
    let (width, height) = (96u32, 60u32);
    let count = (width * height) as usize;
    let ground: Vec<i32> = (0..count).map(|i| (i % 3) as i32).collect();
    let detail: Vec<i32> = (0..count)
        .map(|i| match i % 7 {
            0 => 1,
            3 => 3,
            5 => 9,
            _ => -1,
        })
        .collect();
    let mut world = world_with_map(
        camera,
        &["grass", "stone", "water", "unregistered"],
        width,
        vec![
            layer("ground", LayerKind::Render, ground),
            layer("solid", LayerKind::Collision, vec![0; count]),
            layer("detail", LayerKind::Render, detail),
            layer("empty", LayerKind::Render, vec![-1; count]),
        ],
    );
    register(&mut world, "grass", 0, FilterMode::Nearest, UvRect::FULL);
    register(&mut world, "stone", 0, FilterMode::Nearest, HALF);
    register(&mut world, "water", 0, FilterMode::Linear, HALF);
    world
}

#[test]
fn single_page_layers_match_reference() {
    for camera in [
        Vec2::new(640.0, 360.0),
        Vec2::new(700.5, 512.25),
        Vec2::new(-200.0, 100.0),
        Vec2::new(5000.0, 5000.0),
    ] {
        let world = single_page_world(camera);
        let batches = extract_tilemaps(&world);
        let reference: Vec<SpriteBatch> = reference_extract(&world).into_iter().flatten().collect();
        assert_eq!(
            batches_text(&batches),
            batches_text(&reference),
            "camera {camera}"
        );
    }
    // In view: one batch for each of the two layers that draw tiles.
    let world = single_page_world(Vec2::new(640.0, 360.0));
    assert_eq!(extract_tilemaps(&world).len(), 2);
}

/// Two layers that alternate between two atlas pages, all in view: the first
/// tile of layer "a" is on page 0, that of layer "b" on page 1.
fn two_page_world() -> World {
    let (width, height) = (40u32, 20u32);
    let tiles: Vec<i32> = (0..(width * height) as i32)
        .map(|i| i32::from(i % 5 != 0))
        .collect();
    let mut flipped = tiles.clone();
    flipped[0] = 1;
    let mut world = world_with_map(
        Vec2::ZERO,
        &["page0_tile", "page1_tile"],
        width,
        vec![
            layer("a", LayerKind::Render, tiles),
            layer("b", LayerKind::Render, flipped),
        ],
    );
    register(
        &mut world,
        "page0_tile",
        0,
        FilterMode::Nearest,
        UvRect::FULL,
    );
    register(&mut world, "page1_tile", 1, FilterMode::Linear, HALF);
    world
}

#[test]
fn layer_on_two_pages_opens_batches_in_first_seen_order() {
    let world = two_page_world();
    let batches = extract_tilemaps(&world);
    let pages: Vec<u32> = batches.iter().map(|batch| batch.texture.0).collect();
    assert_eq!(pages, vec![0, 1, 1, 0]);

    // Same batches as the reference, whose order within a layer is arbitrary.
    let reference = reference_extract(&world);
    assert_eq!(reference.len(), 2);
    for (index, expected) in reference.iter().enumerate() {
        let mut actual = batches_text(&batches[2 * index..2 * index + 2]);
        let mut expected = batches_text(expected);
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected, "layer {index}");
    }
}

#[test]
fn tileset_entry_resolves_once_per_map() {
    let mut world = World::new();
    world.insert_resource(AssetRegistry::new());
    register(&mut world, "grass", 3, FilterMode::Linear, HALF);
    let assets = world.get_resource::<AssetRegistry>().unwrap();
    let ids = ["grass", "unregistered"];

    let mut cache = TilesetCache::default();
    cache.begin(ids.len(), 1);
    let mut lookups = 0;
    for tile in [0usize, 1, 0, 0, 1, 2, 2, 0] {
        let sprite = cache.get(tile, || {
            lookups += 1;
            assets.get_sprite(ids[tile])
        });
        match tile {
            0 => {
                let sprite = sprite.expect("grass resolves");
                assert_eq!(sprite.atlas, TextureHandle(3));
                assert_eq!(sprite.filter, FilterMode::Linear);
                assert_eq!(sprite.uv_min, [0.5, 0.0]);
                assert_eq!(sprite.uv_size, [0.5, 0.5]);
            }
            // An unregistered ID and an index past the tileset draw nothing.
            _ => assert!(sprite.is_none()),
        }
    }
    // One lookup each for entries 0 and 1; index 2 is outside the tileset.
    assert_eq!(lookups, 2);

    // The next map starts unresolved.
    cache.begin(ids.len(), 1);
    assert!(
        cache
            .get(0, || {
                lookups += 1;
                assets.get_sprite(ids[0])
            })
            .is_some()
    );
    assert_eq!(lookups, 3);
}

#[test]
fn scratch_reuse_leaves_output_unchanged() {
    let mut world = single_page_world(Vec2::new(640.0, 360.0));
    let expected = batches_text(&extract_tilemaps(&world));
    world.insert_resource(ExtractScratch::default());

    for frame in 0..3 {
        let batches = extract_tilemaps(&world);
        assert_eq!(batches_text(&batches), expected, "frame {frame}");
        let scratch = world.get_resource::<ExtractScratch>().unwrap();
        scratch.recycle(batches);
    }

    // A view of other tiles: batch sizes change, nothing of the last frame leaks.
    world.get_resource_mut::<CameraState>().unwrap().position = Vec2::new(900.0, 700.0);
    let moved = batches_text(&extract_tilemaps(&world));
    world.remove_resource::<ExtractScratch>();
    assert_eq!(moved, batches_text(&extract_tilemaps(&world)));
    assert_ne!(moved, expected);
}

#[test]
fn tiles_cull_at_the_surface_size_not_a_pending_window_size() {
    let mut world = single_page_world(Vec2::new(640.0, 360.0));
    let full = batches_text(&extract_tilemaps(&world));
    world.insert_resource(WindowSize {
        width: 320,
        height: 180,
    });
    let shrunk = batches_text(&extract_tilemaps(&world));
    assert_ne!(shrunk, full, "a smaller view culls tiles");

    // A pending shrink: `WindowSize` is ahead, the surface still 1280 x 720.
    let scratch = ExtractScratch::default();
    scratch.set_viewport(1280, 720);
    world.insert_resource(scratch);
    assert_eq!(batches_text(&extract_tilemaps(&world)), full);
}

/// Two instances of one 4 x 2 map, the second 160 px below the first. Its
/// render layers `back`, `mid` and `front`, in that file order around a
/// collision layer, each draw one sprite on a page of their own: 10, 11, 12.
fn two_map_world() -> World {
    let mut world = world_with_map(
        Vec2::ZERO,
        &["back_tile", "mid_tile", "front_tile"],
        4,
        vec![
            layer("back", LayerKind::Render, vec![0; 8]),
            layer("solid", LayerKind::Collision, vec![0; 8]),
            layer("mid", LayerKind::Render, vec![1; 8]),
            layer("front", LayerKind::Render, vec![2; 8]),
        ],
    );
    let second = world.spawn();
    world.insert(second, TilemapInstance::new("map", Vec2::new(0.0, 160.0)));
    register(
        &mut world,
        "back_tile",
        10,
        FilterMode::Nearest,
        UvRect::FULL,
    );
    register(
        &mut world,
        "mid_tile",
        11,
        FilterMode::Nearest,
        UvRect::FULL,
    );
    register(&mut world, "front_tile", 12, FilterMode::Nearest, HALF);
    world
}

#[test]
fn layer_form_draws_named_render_layers_in_map_order() {
    let world = two_map_world();
    let all = extract_tilemaps(&world);
    let pages: Vec<u32> = all.iter().map(|batch| batch.texture.0).collect();
    assert_eq!(pages, [10, 11, 12, 10, 11, 12]);
    assert_eq!(all[0].instances[0].position, [0.0, 0.0]);
    assert_eq!(all[3].instances[0].position, [0.0, 160.0]);

    // Map by map, each map's layers in file order whatever the names' order.
    // An unknown name draws nothing, and a collision layer never draws.
    let named = extract_tilemap_layers(&world, &["front", "missing", "solid", "back"]);
    let expected: Vec<String> = all
        .iter()
        .filter(|batch| batch.texture.0 != 11)
        .map(batch_text)
        .collect();
    assert_eq!(batches_text(&named), expected);

    assert!(extract_tilemap_layers(&world, &["missing", "solid"]).is_empty());
    assert!(extract_tilemap_layers(&world, &[]).is_empty());
}

/// One 8 x 2 map on one atlas page. Layer `mixed` alternates a lit sprite
/// (even columns) with an unlit one (odd columns); layer `plain` is all unlit.
fn lit_world() -> World {
    let mixed: Vec<i32> = (0..16).map(|i| i % 2).collect();
    let mut world = world_with_map(
        Vec2::ZERO,
        &["lit_tile", "plain_tile"],
        8,
        vec![
            layer("mixed", LayerKind::Render, mixed),
            layer("plain", LayerKind::Render, vec![1; 16]),
        ],
    );
    register_as(
        &mut world,
        "lit_tile",
        0,
        FilterMode::Nearest,
        UvRect::FULL,
        true,
    );
    register(&mut world, "plain_tile", 0, FilterMode::Nearest, HALF);
    world
}

#[test]
fn lit_tiles_batch_apart_from_unlit_on_one_page() {
    let world = lit_world();
    let batches = extract_tilemaps(&world);
    let shape: Vec<(u32, bool, usize)> = batches
        .iter()
        .map(|batch| (batch.texture.0, batch.lit, batch.instances.len()))
        .collect();
    assert_eq!(shape, [(0, true, 8), (0, false, 8), (0, false, 16)]);

    // Row by row: the lit batch holds the even columns, the unlit the odd.
    let columns = |batch: &SpriteBatch| -> Vec<[f32; 2]> {
        batch.instances.iter().map(|tile| tile.position).collect()
    };
    let cells = |first: u32| -> Vec<[f32; 2]> {
        (0..2u32)
            .flat_map(|row| {
                (first..8)
                    .step_by(2)
                    .map(move |col| [col as f32 * 16.0, row as f32 * 16.0])
            })
            .collect()
    };
    assert_eq!(columns(&batches[0]), cells(0));
    assert_eq!(columns(&batches[1]), cells(1));
    assert!(
        batches[0]
            .instances
            .iter()
            .all(|tile| tile.uv_min == [0.0, 0.0])
    );
    assert!(
        batches[1]
            .instances
            .iter()
            .all(|tile| tile.uv_min == [0.5, 0.0])
    );

    // An unlit layer keeps the bytes it had before tiles could be lit.
    let reference = reference_extract(&world);
    assert_eq!(batches_text(&batches[2..]), batches_text(&reference[1]));
}

#[test]
fn every_render_layer_name_matches_extract_tilemaps() {
    for camera in [
        Vec2::new(640.0, 360.0),
        Vec2::new(700.5, 512.25),
        Vec2::new(-200.0, 100.0),
    ] {
        let world = single_page_world(camera);
        assert_eq!(
            batches_text(&extract_tilemap_layers(
                &world,
                &["ground", "solid", "detail", "empty"]
            )),
            batches_text(&extract_tilemaps(&world)),
            "camera {camera}"
        );
    }
    for (world, names) in [
        (two_page_world(), &["b", "a"][..]),
        (two_map_world(), &["back", "mid", "front"][..]),
        (lit_world(), &["mixed", "plain"][..]),
    ] {
        assert_eq!(
            batches_text(&extract_tilemap_layers(&world, names)),
            batches_text(&extract_tilemaps(&world)),
            "{names:?}"
        );
    }
}

#[test]
fn an_unknown_tilemap_id_is_warned_about_once() {
    // A typo or an instance spawned before its map loads warned on every
    // extract, several times a frame, into an uncapped log.
    let mut world = single_page_world(Vec2::new(640.0, 360.0));
    let e = world.spawn();
    world.insert(e, TilemapInstance::new("missing", Vec2::ZERO));
    world.insert_resource(ExtractScratch::default());
    let expected = batches_text(&extract_tilemaps(&world));
    for _ in 0..3 {
        let batches = extract_tilemaps(&world);
        assert_eq!(batches_text(&batches), expected);
        let _ = extract_tilemap_layers(&world, &["ground"]);
    }
    let warned = ExtractScratch::with(&world, |buffers| buffers.unknown_tilemaps.clone());
    assert_eq!(warned, ["missing"]);
}

/// Sets how layer `layer` of `world`'s one map draws.
fn set_draw(world: &mut World, layer: usize, draw: tungsten_core::assets::tilemap::LayerDraw) {
    let tilemaps = world.resource_mut::<TilemapRegistry>();
    let mut map = tilemaps.get("map").expect("the map").clone();
    map.set_layer_draw(layer, draw);
    tilemaps.insert("map".to_string(), map);
}

#[test]
fn a_tinted_layer_tints_its_tiles() {
    use tungsten_core::assets::tilemap::LayerDraw;
    let mut world = world_with_map(
        Vec2::ZERO,
        &["ground"],
        2,
        vec![
            layer("ground", LayerKind::Render, vec![0, 0]),
            layer("haze", LayerKind::Render, vec![0, -1]),
        ],
    );
    register(&mut world, "ground", 0, FilterMode::Nearest, UvRect::FULL);
    let tint = [0x33, 0x66, 0x99, 0x80];
    set_draw(
        &mut world,
        1,
        LayerDraw {
            tint,
            ..LayerDraw::DEFAULT
        },
    );
    let batches = extract_tilemaps(&world);
    let colours: Vec<[u8; 4]> = batches
        .iter()
        .flat_map(|batch| batch.instances.iter().map(|tile| tile.color))
        .collect();
    assert_eq!(colours, [[255; 4], [255; 4], tint], "only the haze's tile");
}

#[test]
fn an_unlit_layer_draws_unlit() {
    use tungsten_core::assets::tilemap::LayerDraw;
    let mut world = world_with_map(
        Vec2::ZERO,
        &["glow"],
        2,
        vec![
            layer("near", LayerKind::Render, vec![0, 0]),
            layer("far", LayerKind::Render, vec![0, 0]),
        ],
    );
    register_as(
        &mut world,
        "glow",
        0,
        FilterMode::Nearest,
        UvRect::FULL,
        true,
    );
    set_draw(
        &mut world,
        1,
        LayerDraw {
            unlit: true,
            ..LayerDraw::DEFAULT
        },
    );
    let batches = extract_tilemaps(&world);
    assert_eq!(batches.len(), 2, "a batch a layer");
    assert!(batches[0].lit, "the lit tileset draws lit");
    assert!(!batches[1].lit, "the unlit layer on the stock pipeline");
    assert_eq!(batches[1].texture, TextureHandle(0), "its albedo page");
    assert_eq!(batches[1].instances.len(), 2);
}

/// Registers `id` as a `width` × `height` sprite on page 7.
fn register_sized(world: &mut World, id: &str, width: u32, height: u32) {
    world.resource_mut::<AssetRegistry>().register_sprite(
        id.to_string(),
        FilterMode::Nearest,
        width,
        height,
        PathBuf::from(format!("test/{id}.png")),
        TextureHandle(7),
        UvRect::FULL,
        None,
        None,
        None,
    );
}

/// A 200 × 60 map of 16 px cells, its view at `camera`: tiles `rock`
/// (16 × 16), `arch` (48 × 32) and `tall` (48 × 48), the last two whole
/// when `whole`, placed at `tiles` (tile, col, row) in one render layer.
fn whole_world(camera: Vec2, whole: bool, tiles: &[(i32, u32, u32)]) -> World {
    whole_world_at(camera, whole, tiles, 1)
}

/// [`whole_world`] with its sprites drawn at `texels` texels a world px and
/// the map's `texels` set to it.
fn whole_world_at(camera: Vec2, whole: bool, tiles: &[(i32, u32, u32)], texels: u32) -> World {
    let (width, height) = (200u32, 60u32);
    let mut cells = vec![-1; (width * height) as usize];
    for &(tile, col, row) in tiles {
        cells[(row * width + col) as usize] = tile;
    }
    let mut world = world_with_map(
        camera,
        &["rock", "arch", "tall"],
        width,
        vec![layer("art", LayerKind::Render, cells)],
    );
    register_sized(&mut world, "rock", 16 * texels, 16 * texels);
    register_sized(&mut world, "arch", 48 * texels, 32 * texels);
    register_sized(&mut world, "tall", 48 * texels, 48 * texels);
    let tilemaps = world.resource_mut::<TilemapRegistry>();
    let mut map = tilemaps.get("map").unwrap().clone();
    if whole {
        for tile in [1, 2] {
            let mut props = tungsten_core::assets::TileProps::default();
            props.whole = true;
            map.set_tile_props(tile, props);
        }
    }
    map.set_texels(texels);
    tilemaps.insert("map".to_string(), map);
    world
}

/// Every instance drawn, as (position, size), sorted.
fn drawn(world: &World) -> Vec<([f32; 2], [f32; 2])> {
    let mut drawn: Vec<([f32; 2], [f32; 2])> = extract_tilemaps(world)
        .iter()
        .flat_map(|batch| batch.instances.iter().map(|i| (i.position, i.size)))
        .collect();
    drawn.sort_by(|a, b| a.partial_cmp(b).unwrap());
    drawn
}

#[test]
fn a_whole_tile_draws_at_its_sprites_size_from_its_cells_bottom_left() {
    let world = whole_world(Vec2::ZERO, true, &[(0, 0, 3), (1, 1, 3), (2, 5, 4)]);
    assert_eq!(
        drawn(&world),
        [
            ([0.0, 48.0], [16.0, 16.0]),
            // The arch's cell (1, 3) spans y 48 to 64: its sprite rises 32
            // from that bottom.
            ([16.0, 32.0], [48.0, 32.0]),
            ([80.0, 32.0], [48.0, 48.0]),
        ]
    );
}

#[test]
fn a_whole_tile_whose_cell_is_out_of_view_draws_its_part_in_view() {
    // The view spans x 640 to 1920, y 0 to 720: columns 40 to 119, rows 0
    // to 44. `arch` at column 38 reaches x 656; `tall` at row 46 reaches up
    // to y 704; the rocks beside them, and an arch too far left, stay out.
    let world = whole_world(
        Vec2::new(640.0, 0.0),
        true,
        &[
            (1, 38, 10),
            (0, 39, 10),
            (2, 50, 46),
            (0, 51, 46),
            (1, 30, 10),
            (0, 40, 10),
        ],
    );
    assert_eq!(
        drawn(&world),
        [
            ([608.0, 144.0], [48.0, 32.0]),
            ([640.0, 160.0], [16.0, 16.0]),
            ([800.0, 704.0], [48.0, 48.0]),
        ]
    );
}

#[test]
fn a_tile_without_whole_draws_at_its_cells_size() {
    let world = whole_world(Vec2::ZERO, false, &[(1, 1, 3), (2, 38, 2)]);
    assert_eq!(
        drawn(&world),
        [([16.0, 48.0], [16.0, 16.0]), ([608.0, 32.0], [16.0, 16.0])]
    );
    // Without whole tiles the view's range is not widened: a view starting
    // past the arch's column draws nothing of it.
    let world = whole_world(Vec2::new(640.0, 0.0), false, &[(1, 38, 10)]);
    assert!(drawn(&world).is_empty());
}

/// Sets what `id`'s alpha channel holds, as a load's measure would.
fn set_alpha(world: &mut World, id: &str, alpha: tungsten_core::SpriteAlpha) {
    world
        .resource_mut::<AssetRegistry>()
        .set_sprite_alpha(id, alpha);
}

#[test]
fn a_layers_batch_is_solid_while_every_tile_in_it_is() {
    use tungsten_core::SpriteAlpha;
    use tungsten_core::assets::tilemap::LayerDraw;
    let solids = |world: &World| -> Vec<bool> {
        extract_tilemaps(world)
            .iter()
            .map(|batch| batch.solid)
            .collect()
    };
    let build = || {
        let mut world = world_with_map(
            Vec2::ZERO,
            &["rock", "moss", "mist"],
            2,
            vec![
                layer("ground", LayerKind::Render, vec![0, 1]),
                layer("air", LayerKind::Render, vec![2, -1]),
            ],
        );
        for id in ["rock", "moss", "mist"] {
            register(&mut world, id, 0, FilterMode::Nearest, UvRect::FULL);
        }
        world
    };
    // Unmeasured sprites, as a headless load's: nothing is solid.
    let mut world = build();
    assert_eq!(solids(&world), [false, false]);
    // An opaque and a cutout tile make a solid batch; a blend one does not.
    set_alpha(&mut world, "rock", SpriteAlpha::Opaque);
    set_alpha(&mut world, "moss", SpriteAlpha::Cutout);
    assert_eq!(solids(&world), [true, false]);
    // One tile that is not solid takes its batch with it, whichever comes
    // first.
    let mut mixed = build();
    set_alpha(&mut mixed, "rock", SpriteAlpha::Opaque);
    assert_eq!(solids(&mixed), [false, false]);
    let mut mixed = build();
    set_alpha(&mut mixed, "moss", SpriteAlpha::Opaque);
    assert_eq!(solids(&mixed), [false, false]);
    // A layer's tint below an alpha of 255 fades every tile of it.
    set_alpha(&mut world, "mist", SpriteAlpha::Cutout);
    assert_eq!(solids(&world), [true, true]);
    set_draw(
        &mut world,
        1,
        LayerDraw {
            tint: [255, 255, 255, 254],
            ..LayerDraw::DEFAULT
        },
    );
    assert_eq!(solids(&world), [true, false]);
    // A tint that keeps its alpha keeps the mark, and so does an unlit layer.
    set_draw(
        &mut world,
        1,
        LayerDraw {
            tint: [10, 20, 30, 255],
            unlit: true,
            ..LayerDraw::DEFAULT
        },
    );
    assert_eq!(solids(&world), [true, true]);
}

#[test]
fn a_linear_sampled_tile_is_never_solid() {
    use tungsten_core::SpriteAlpha;
    let mut world = world_with_map(
        Vec2::ZERO,
        &["rock"],
        1,
        vec![layer("ground", LayerKind::Render, vec![0])],
    );
    register(&mut world, "rock", 0, FilterMode::Linear, UvRect::FULL);
    set_alpha(&mut world, "rock", SpriteAlpha::Opaque);
    let batches = extract_tilemaps(&world);
    assert_eq!(batches.len(), 1);
    assert!(!batches[0].solid);
}

// Redo 8.12: tiles through the isometric view.

/// A world under the isometric view with a 1280 x 720 window, a camera at
/// `camera` and one map of `cell` px cells at the origin, its tileset's
/// sprites registered at the given sizes on page 7.
///
/// The camera's position is its view's top-left corner: [`CENTRED`] shows
/// the origin at the window's centre.
const CENTRED: Vec2 = Vec2::new(-640.0, -360.0);

fn isometric_world(
    camera: Vec2,
    cell: (u32, u32),
    tileset: &[(&str, u32, u32)],
    width: u32,
    layers: Vec<TilemapLayer>,
) -> World {
    let mut world = world_with_map(
        camera,
        &tileset.iter().map(|&(id, _, _)| id).collect::<Vec<_>>(),
        width,
        layers,
    );
    for &(id, w, h) in tileset {
        register_sized(&mut world, id, w, h);
    }
    let tilemaps = world.resource_mut::<TilemapRegistry>();
    let mut map = tilemaps.get("map").unwrap().clone();
    map.tile_width = cell.0;
    map.tile_height = cell.1;
    tilemaps.insert("map".to_string(), map);
    world.insert_resource(Orientation::Isometric);
    world
}

#[test]
fn isometric_a_floor_fills_its_cells_diamond() {
    // A 2 x 2 map of 32 px cells, a 64 x 32 floor in each.
    let world = isometric_world(
        CENTRED,
        (32, 32),
        &[("floor", 64, 32)],
        2,
        vec![layer("ground", LayerKind::Render, vec![0; 4])],
    );
    // Cell (col, row)'s diamond has its top vertex at to_view((col, row)
    // x 32) and its bottom at to_view of the far corner: the floor's box
    // spans its left and right vertices, half a cell down.
    assert_eq!(
        drawn(&world),
        [
            ([-64.0, 16.0], [64.0, 32.0]),
            ([-32.0, 0.0], [64.0, 32.0]),
            ([-32.0, 32.0], [64.0, 32.0]),
            ([0.0, 16.0], [64.0, 32.0]),
        ]
    );
}

#[test]
fn isometric_a_tall_block_stands_on_its_cells_bottom_vertex() {
    // A 64 x 80 block on cell (1, 1) of 32 px cells: its bottom centre on
    // to_view((64, 64)) = (0, 64), so it rises 80 from there.
    let mut cells = vec![-1; 9];
    cells[4] = 0;
    let world = isometric_world(
        CENTRED,
        (32, 32),
        &[("block", 64, 80)],
        3,
        vec![layer("walls", LayerKind::Render, cells)],
    );
    assert_eq!(drawn(&world), [([-32.0, -16.0], [64.0, 80.0])]);
}

#[test]
fn isometric_the_cell_range_loses_no_tile() {
    const ISO: Orientation = Orientation::Isometric;
    // A 48 x 48 map of 32 px cells: floors, tall blocks, art wider than a
    // cell and small props, some cells empty, seen from cameras on, around
    // and past the map at several zooms and turns.
    let sizes = [(64u32, 32u32), (64, 96), (96, 40), (16, 16)];
    let tileset = [
        ("floor", sizes[0].0, sizes[0].1),
        ("block", sizes[1].0, sizes[1].1),
        ("wide", sizes[2].0, sizes[2].1),
        ("prop", sizes[3].0, sizes[3].1),
    ];
    let (width, height) = (48u32, 48u32);
    let mut rng = tungsten_core::Pcg32::seeded(812);
    let cells: Vec<i32> = (0..width * height)
        .map(|_| (rng.next_u32() % 5) as i32 - 1)
        .collect();
    let mut world = isometric_world(
        CENTRED,
        (32, 32),
        &tileset,
        width,
        vec![layer("art", LayerKind::Render, cells.clone())],
    );
    let cameras = [
        (Vec2::ZERO, 1.0, 0.0),
        (Vec2::new(0.0, 768.0), 1.0, 0.0),
        (Vec2::new(-700.0, 900.0), 2.0, 0.0),
        (Vec2::new(900.0, 400.0), 0.5, 0.0),
        (Vec2::new(300.0, 1500.0), 3.0, 0.4),
        (Vec2::new(0.0, -500.0), 1.0, 0.0),
        (Vec2::new(-1600.0, 800.0), 1.0, 0.0),
        (Vec2::new(0.0, 1600.0), 4.0, 1.2),
    ];
    for (position, zoom, rotation) in cameras {
        let camera = world.resource_mut::<CameraState>();
        camera.position = position;
        camera.zoom = zoom;
        camera.rotation = rotation;
        let (min, max) = world
            .resource::<CameraState>()
            .visible_world_aabb(1280.0, 720.0);
        let mut expected: Vec<([f32; 2], [f32; 2])> = cells
            .iter()
            .enumerate()
            .filter(|&(_, &tile)| tile >= 0)
            .map(|(index, &tile)| {
                let (col, row) = (index as u32 % width, index as u32 / width);
                let (w, h) = sizes[tile as usize];
                let (w, h) = (w as f32, h as f32);
                let bottom = ISO.to_view(Vec2::new(col as f32 + 1.0, row as f32 + 1.0) * 32.0);
                ([bottom.x - w * 0.5, bottom.y - h], [w, h])
            })
            .filter(|&(at, [w, h])| {
                at[0] <= max.x && at[0] + w >= min.x && at[1] <= max.y && at[1] + h >= min.y
            })
            .collect();
        expected.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let got = drawn(&world);
        assert_eq!(got.len(), expected.len(), "{position} x{zoom}");
        assert!(got == expected, "{position} x{zoom}: the tiles differ");
    }
}

#[test]
fn isometric_a_map_whose_tiles_are_not_square_draws_on_its_tile_width_warned_once() {
    // 32 x 16 tiles: the cells are 32 px squares all the same.
    let world = isometric_world(
        CENTRED,
        (32, 16),
        &[("floor", 64, 32)],
        2,
        vec![layer("ground", LayerKind::Render, vec![0; 2])],
    );
    let mut world = world;
    world.insert_resource(ExtractScratch::default());
    for _ in 0..3 {
        assert_eq!(
            drawn(&world),
            [([-32.0, 0.0], [64.0, 32.0]), ([0.0, 16.0], [64.0, 32.0])]
        );
    }
    let (warned, unknown) = ExtractScratch::with(&world, |buffers| {
        (buffers.warned_not_square, buffers.unknown_tilemaps.clone())
    });
    assert!(warned);
    assert!(unknown.is_empty(), "the unknown IDs' warning is its own");
}

#[test]
fn isometric_a_layer_drawn_whole_keeps_its_diagonals_order_across_pages() {
    // Tall blocks on pages 7 and 8 down one column, so each overlaps the
    // one behind it: a page change opens a batch rather than going back
    // to the page's first.
    let cells = vec![0, 1, 0, 1];
    let mut world = isometric_world(
        CENTRED,
        (32, 32),
        &[("block_a", 64, 96)],
        1,
        vec![layer("walls", LayerKind::Render, cells)],
    );
    world.resource_mut::<AssetRegistry>().register_sprite(
        "block_b".to_string(),
        FilterMode::Nearest,
        64,
        96,
        PathBuf::from("test/block_b.png"),
        TextureHandle(8),
        UvRect::FULL,
        None,
        None,
        None,
    );
    let tilemaps = world.resource_mut::<TilemapRegistry>();
    let mut map = tilemaps.get("map").unwrap().clone();
    map.tileset.push("block_b".to_string());
    tilemaps.insert("map".to_string(), map);
    let batches = extract_tilemaps(&world);
    let order: Vec<(u32, f32)> = batches
        .iter()
        .flat_map(|batch| {
            let page = batch.texture.0;
            batch
                .instances
                .iter()
                .map(move |i| (page, i.position[1] + i.size[1]))
        })
        .collect();
    // Rows 0 to 3 of column 0, their bottoms 16 apart down the screen.
    assert_eq!(order, [(7, 32.0), (8, 48.0), (7, 64.0), (8, 80.0)]);
    assert_eq!(batches.len(), 4);
}

// Redo 8.12: standing tiles give way before a view focus.

/// A 5 x 5 map of 32 px cells under the isometric view, the origin at the
/// window's centre: `floor` (64 x 32) on every cell of a ground layer, and
/// `(tile, col, row)` in a layer standing at `z` 0: 1 `wall` (64 x 96, its
/// `cut` 2, `wall_cut`, 64 x 48) or 3 `pillar` (64 x 112, no `cut`), all
/// opaque; and a focus at each `(ground point, size, fade)`.
fn occlusion_world(standing: &[(i32, u32, u32)], focuses: &[(Vec2, Vec2, f32)]) -> World {
    use tungsten_core::SpriteAlpha;
    use tungsten_core::assets::tilemap::LayerDraw;
    let mut cells = vec![-1; 25];
    for &(tile, col, row) in standing {
        cells[(row * 5 + col) as usize] = tile;
    }
    let mut world = isometric_world(
        CENTRED,
        (32, 32),
        &[
            ("floor", 64, 32),
            ("wall", 64, 96),
            ("wall_cut", 64, 48),
            ("pillar", 64, 112),
        ],
        5,
        vec![
            layer("ground", LayerKind::Render, vec![0; 25]),
            layer("walls", LayerKind::Render, cells),
        ],
    );
    for id in ["floor", "wall", "wall_cut", "pillar"] {
        set_alpha(&mut world, id, SpriteAlpha::Opaque);
    }
    let tilemaps = world.resource_mut::<TilemapRegistry>();
    let mut map = tilemaps.get("map").unwrap().clone();
    map.set_layer_draw(
        1,
        LayerDraw {
            z: Some(0),
            ..LayerDraw::DEFAULT
        },
    );
    let mut props = tungsten_core::assets::TileProps::default();
    props.cut = 2;
    map.set_tile_props(1, props);
    tilemaps.insert("map".to_string(), map);
    for &(at, size, fade) in focuses {
        world.spawn_with((
            tungsten_core::Transform::from_position(at),
            ViewFocus { size, fade },
        ));
    }
    world
}

/// The default focus box.
const BOX: Vec2 = Vec2::new(48.0, 64.0);

/// The standing layer's instances, drawn after the floors: each one's
/// top-left, size and alpha, and whether its batch is solid.
fn standing_drawn(world: &World) -> Vec<([f32; 2], [f32; 2], u8, bool)> {
    extract_tilemaps(world)
        .iter()
        .flat_map(|batch| {
            batch
                .instances
                .iter()
                .filter(|i| i.size != [64.0, 32.0])
                .map(|i| (i.position, i.size, i.color[3], batch.solid))
        })
        .collect()
}

#[test]
fn occlusion_a_wall_in_front_of_a_focus_draws_its_cut_variant() {
    // The wall on cell (2, 2) stands at view height 80 from x -32 to 32,
    // y 0 to 96; a focus in cell (1, 1) stands at (0, 48), its box from
    // (-24, -16) to (24, 48): the wall gives way to its 64 x 48 cut on the
    // same bottom centre, (0, 96).
    let world = occlusion_world(&[(1, 2, 2)], &[(Vec2::new(48.0, 48.0), BOX, 0.35)]);
    assert_eq!(
        standing_drawn(&world),
        [([-32.0, 48.0], [64.0, 48.0], 255, true)]
    );
}

#[test]
fn occlusion_a_wall_without_a_cut_fades_and_its_batch_is_not_solid() {
    let world = occlusion_world(&[(3, 2, 2)], &[(Vec2::new(48.0, 48.0), BOX, 0.35)]);
    // 255 x 0.35 = 89.25.
    assert_eq!(
        standing_drawn(&world),
        [([-32.0, -16.0], [64.0, 112.0], 89, false)]
    );
}

#[test]
fn occlusion_a_wall_behind_the_focus_draws_whole() {
    // A focus in cell (3, 3) stands at view height 112, in front of the
    // wall's 80.
    let world = occlusion_world(&[(1, 2, 2)], &[(Vec2::new(112.0, 112.0), BOX, 0.35)]);
    assert_eq!(
        standing_drawn(&world),
        [([-32.0, 0.0], [64.0, 96.0], 255, true)]
    );
}

#[test]
fn occlusion_a_wall_in_front_but_outside_the_focus_box_draws_whole() {
    // A focus in cell (3, 0) stands at (96, 64), behind the wall, its box
    // from x 72 to 120, clear of the wall's 32.
    let world = occlusion_world(&[(3, 2, 2)], &[(Vec2::new(112.0, 16.0), BOX, 0.35)]);
    assert_eq!(
        standing_drawn(&world),
        [([-32.0, -16.0], [64.0, 112.0], 255, true)]
    );
}

#[test]
fn occlusion_a_tile_hiding_two_focuses_fades_by_the_lesser() {
    // Pillars on cells (2, 2) and (4, 0), at x -32 to 32 and 96 to 160.
    // A wide focus fading to 0.5 at view (64, 60) hides both; a small one
    // fading to 0.25 at (0, 48) hides the first alone.
    let world = occlusion_world(
        &[(3, 2, 2), (3, 4, 0)],
        &[
            (Vec2::new(92.0, 28.0), Vec2::new(200.0, 64.0), 0.5),
            (Vec2::new(48.0, 48.0), BOX, 0.25),
        ],
    );
    let alphas: Vec<([f32; 2], u8)> = standing_drawn(&world)
        .iter()
        .map(|&(at, _, alpha, _)| (at, alpha))
        .collect();
    // 255 x 0.25 = 63.75 and 255 x 0.5 = 127.5, both rounded.
    assert_eq!(alphas, [([-32.0, -16.0], 64), ([96.0, -16.0], 128)]);
}

#[test]
fn occlusion_an_orthogonal_frame_ignores_focuses_and_cuts() {
    let focus = [(Vec2::new(48.0, 48.0), BOX, 0.35)];
    let mut focused = occlusion_world(&[(1, 2, 2), (3, 3, 3)], &focus);
    let mut bare = occlusion_world(&[(1, 2, 2), (3, 3, 3)], &[]);
    assert_ne!(
        batches_text(&extract_tilemaps(&focused)),
        batches_text(&extract_tilemaps(&bare)),
        "under the view the focus changes the frame"
    );
    for world in [&mut focused, &mut bare] {
        world.remove_resource::<Orientation>();
    }
    assert_eq!(
        batches_text(&extract_tilemaps(&focused)),
        batches_text(&extract_tilemaps(&bare))
    );
}

#[test]
fn occlusion_a_ground_layer_leaves_a_wall_whole() {
    use tungsten_core::assets::tilemap::LayerDraw;
    let mut world = occlusion_world(&[(1, 2, 2)], &[(Vec2::new(48.0, 48.0), BOX, 0.35)]);
    let tilemaps = world.resource_mut::<TilemapRegistry>();
    let mut map = tilemaps.get("map").unwrap().clone();
    map.set_layer_draw(1, LayerDraw::DEFAULT);
    tilemaps.insert("map".to_string(), map);
    assert_eq!(
        standing_drawn(&world),
        [([-32.0, 0.0], [64.0, 96.0], 255, true)]
    );
}

/// The entity of the focus standing at `at`.
fn focus_at(world: &World, at: Vec2) -> Entity {
    world
        .query::<(Entity, &Transform, &ViewFocus)>()
        .find(|(_, transform, _)| transform.position == at)
        .map(|(entity, ..)| entity)
        .unwrap()
}

#[test]
fn occlusion_the_four_visible_focuses_nearest_the_view_count() {
    // Four focuses at view (0, -20 - k), 20 to 23 from the view's centre,
    // their boxes above the pillar's top; a fifth at view (0, 48), 48 from
    // it, before the pillar on cell (2, 2).
    let near: Vec<Vec2> = (0..4).map(|k| Vec2::splat(-20.0 - k as f32)).collect();
    let mut focuses: Vec<(Vec2, Vec2, f32)> = near.iter().map(|&at| (at, BOX, 0.35)).collect();
    focuses.push((Vec2::new(48.0, 48.0), BOX, 0.35));
    let mut world = occlusion_world(&[(3, 2, 2)], &focuses);
    let whole = [([-32.0, -16.0], [64.0, 112.0], 255, true)];
    assert_eq!(standing_drawn(&world), whole, "the fifth goes unread");
    // A hidden focus counts for nothing: the fifth takes its place.
    let hidden = focus_at(&world, near[0]);
    world.insert(hidden, Visibility { visible: false });
    assert_eq!(
        standing_drawn(&world),
        [([-32.0, -16.0], [64.0, 112.0], 89, false)]
    );
    let fifth = focus_at(&world, Vec2::new(48.0, 48.0));
    world.insert(fifth, Visibility { visible: false });
    assert_eq!(
        standing_drawn(&world),
        whole,
        "a hidden focus hides nothing"
    );
}

#[test]
fn occlusion_a_focus_on_a_parallax_layer_stands_where_its_sprite_draws() {
    // Ground (388, 68) is view (320, 228); a scroll factor of 0.5 under the
    // camera at (-640, -360) draws it at (0, 48), before the pillar.
    let at = Vec2::new(388.0, 68.0);
    let mut world = occlusion_world(&[(3, 2, 2)], &[(at, BOX, 0.35)]);
    assert_eq!(
        standing_drawn(&world),
        [([-32.0, -16.0], [64.0, 112.0], 255, true)]
    );
    let focus = focus_at(&world, at);
    world.insert(focus, ParallaxLayer::new(Vec2::splat(0.5)));
    assert_eq!(
        standing_drawn(&world),
        [([-32.0, -16.0], [64.0, 112.0], 89, false)]
    );
}

// Redo 8.13: floors drawn in bands.

#[test]
fn in_bands_band_keys_keep_each_floor_apart_and_clamp() {
    assert_eq!(band(5, 0), 5);
    assert_eq!(band(0, 1), 1 << 22);
    assert_eq!(band(-5, -1), -5 - (1 << 22));
    // A `z_order` within ±2^21 keeps to its floor's band.
    assert!(band((1 << 21) - 1, 0) < band(-(1 << 21), 1));
    assert_eq!(band(i32::MAX, 16), i32::MAX);
    assert_eq!(band(i32::MIN, -16), i32::MIN);
}

#[test]
fn in_bands_a_cutaway_widens_by_a_storey_a_floor_toward_the_lift() {
    let mut view = FloorView {
        iso: true,
        storey: 16.0,
        above: Above::Cut,
        lowest: 0,
        focus: Some(0),
        cuts: [(Vec2::ZERO, Vec2::ZERO); MAX_CUTS],
        cut_count: 1,
    };
    view.cuts[0] = (Vec2::splat(32.0), Vec2::splat(64.0));
    // Floor 1: the area widened by 16 toward +x and +y.
    assert!(view.hidden(1, Vec2::new(40.0, 40.0)));
    assert!(view.hidden(1, Vec2::new(79.0, 79.0)));
    assert!(!view.hidden(1, Vec2::new(80.0, 40.0)));
    assert!(!view.hidden(1, Vec2::new(31.0, 40.0)));
    // Floor 2 by 32; floor 0, the focus's, never.
    assert!(view.hidden(2, Vec2::new(95.0, 95.0)));
    assert!(!view.hidden(0, Vec2::new(40.0, 40.0)));
    // The plain view widens toward +y alone.
    view.iso = false;
    assert!(view.hidden(1, Vec2::new(40.0, 79.0)));
    assert!(!view.hidden(1, Vec2::new(70.0, 40.0)));
}

/// A render layer on floor 1 over every cell, its tiles' top-lefts with
/// the camera's top-left at `camera`: under a table with a storey of 32 when
/// `floored`, else none; a 1 x 50 map in the plain view, a 64 x 64 one
/// under the isometric view.
fn floor_1_tiles(iso: bool, floored: bool, camera: Vec2) -> Vec<[f32; 2]> {
    use tungsten_core::PhysicsLayers;
    use tungsten_core::assets::tilemap::LayerDraw;
    let mut world = if iso {
        let tiles = vec![0; 64 * 64];
        let upper = vec![layer("upper", LayerKind::Render, tiles)];
        isometric_world(camera, (16, 16), &[("floor", 32, 16)], 64, upper)
    } else {
        let upper = vec![layer("upper", LayerKind::Render, vec![0; 50])];
        let mut world = world_with_map(camera, &["floor"], 1, upper);
        register(&mut world, "floor", 1, FilterMode::Nearest, UvRect::FULL);
        world
    };
    set_draw(
        &mut world,
        0,
        LayerDraw {
            floor: 1,
            ..LayerDraw::DEFAULT
        },
    );
    if floored {
        let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
        let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
        let table = Floors::new(32.0, Above::Hide, &["world"], &levels, &physics).unwrap();
        world.insert_resource(table);
    }
    (extract_tilemaps(&world).iter())
        .flat_map(|batch| batch.instances.iter().map(|i| i.position))
        .collect()
}

#[test]
fn in_bands_a_lifted_tile_is_culled_where_it_draws() {
    // The plain view from y 0 to 720 over a column of 50 rows lifted 32:
    // rows 2 to 46 draw, from 0 to 704. Rows 0 and 1, in view on the
    // ground, draw above it; 45 and 46, under it, draw in it.
    let lifted = floor_1_tiles(false, true, Vec2::ZERO);
    let ys: Vec<f32> = lifted.iter().map(|at| at[1]).collect();
    let rows: Vec<f32> = (2..=46).map(|row| row as f32 * 16.0 - 32.0).collect();
    assert_eq!(ys, rows);
    // Under either view, what a camera 32 lower sees of the layer
    // unlifted, 32 higher: the view's edges cut through both maps, all four
    // through the isometric one's diamond.
    for (iso, camera) in [(false, Vec2::ZERO), (true, Vec2::new(-640.0, 152.0))] {
        let lifted = floor_1_tiles(iso, true, camera);
        let unlifted = floor_1_tiles(iso, false, camera + Vec2::new(0.0, 32.0));
        let moved: Vec<[f32; 2]> = unlifted.iter().map(|at| [at[0], at[1] - 32.0]).collect();
        assert!(!lifted.is_empty());
        assert_eq!(lifted, moved, "isometric {iso}");
    }
}

#[test]
fn in_bands_occlusion_fades_the_focus_floors_walls_alone() {
    use tungsten_core::PhysicsLayers;
    use tungsten_core::assets::tilemap::LayerDraw;
    // The pillar of `occlusion_world` in front of the focus and a copy of
    // it standing on floor 1, which a table cutting away nothing draws
    // whole, a storey of 0 on the same place: only floor 0's, the focus's,
    // fades.
    let mut world = occlusion_world(&[(3, 2, 2)], &[(Vec2::new(48.0, 48.0), BOX, 0.35)]);
    let tilemaps = world.resource_mut::<TilemapRegistry>();
    let mut map = tilemaps.get("map").unwrap().clone();
    let pillars = map.layers[1].tiles.clone();
    map.layers.push(layer("upper", LayerKind::Render, pillars));
    map.set_layer_draw(
        2,
        LayerDraw {
            z: Some(0),
            floor: 1,
            ..LayerDraw::DEFAULT
        },
    );
    tilemaps.insert("map".to_string(), map);
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(0.0, Above::Cut, &["world"], &levels, &physics).unwrap();
    world.insert_resource(table);
    assert_eq!(
        standing_drawn(&world),
        [
            ([-32.0, -16.0], [64.0, 112.0], 89, false),
            ([-32.0, -16.0], [64.0, 112.0], 255, true)
        ]
    );
}

// Sexton's look: a tileset's `texels`, which a tile's sprite size is
// divided by wherever the extract, the scripts and the editor read it.

/// `world`'s one map at `texels` texels a world px.
fn at_texels(mut world: World, texels: u32) -> World {
    let tilemaps = world.resource_mut::<TilemapRegistry>();
    let mut map = tilemaps.get("map").expect("the map").clone();
    map.set_texels(texels);
    tilemaps.insert("map".to_string(), map);
    world
}

#[test]
fn texels_an_orthogonal_whole_tile_at_three_draws_the_quad_a_1x_one_draws() {
    let placed = [(0, 0, 3), (1, 1, 3), (2, 5, 4)];
    let one = drawn(&whole_world(Vec2::ZERO, true, &placed));
    assert_eq!(one.len(), 3);
    assert_eq!(drawn(&whole_world_at(Vec2::ZERO, true, &placed, 3)), one);
    // The view's widened range reads the sizes over `texels`: the parts
    // of whole tiles whose cells are out of view draw as at 1x, and no
    // more cells are visited than reach in.
    let reaching = [
        (1, 38, 10),
        (0, 39, 10),
        (2, 50, 46),
        (0, 51, 46),
        (1, 30, 10),
        (0, 40, 10),
    ];
    let camera = Vec2::new(640.0, 0.0);
    let one = drawn(&whole_world(camera, true, &reaching));
    assert_eq!(one.len(), 3);
    assert_eq!(drawn(&whole_world_at(camera, true, &reaching, 3)), one);
    // A tile that is not whole draws at its cell's size at any texels.
    let plain = [(1, 1, 3), (2, 38, 2)];
    assert_eq!(
        drawn(&whole_world_at(Vec2::ZERO, false, &plain, 3)),
        drawn(&whole_world(Vec2::ZERO, false, &plain))
    );
}

#[test]
fn texels_an_isometric_tile_at_three_draws_the_quad_a_1x_one_draws() {
    use tungsten_core::assets::tilemap::LayerDraw;
    // A floor on each cell of a 2 x 2 map of 32 px cells, and a wall
    // standing on cell (1, 1) in a layer with a `z`.
    let world = |floor: (u32, u32), wall: (u32, u32), texels: u32| {
        let mut world = isometric_world(
            CENTRED,
            (32, 32),
            &[("floor", floor.0, floor.1), ("wall", wall.0, wall.1)],
            2,
            vec![
                layer("ground", LayerKind::Render, vec![0; 4]),
                layer("walls", LayerKind::Render, vec![-1, -1, -1, 1]),
            ],
        );
        set_draw(
            &mut world,
            1,
            LayerDraw {
                z: Some(1),
                ..LayerDraw::DEFAULT
            },
        );
        at_texels(world, texels)
    };
    let one = drawn(&world((64, 32), (64, 96), 1));
    assert_eq!(one.len(), 5);
    assert!(one.contains(&([-32.0, -32.0], [64.0, 96.0])), "{one:?}");
    assert_eq!(drawn(&world((192, 96), (192, 288), 3)), one);
}

#[test]
fn texels_a_tall_tiles_excess_under_three_is_a_1x_walls() {
    // The scripts' fitted camera reads the World's maps.
    let walls = |size: (u32, u32), texels: u32| {
        let world = isometric_world(
            CENTRED,
            (32, 32),
            &[("wall", size.0, size.1)],
            1,
            vec![layer("walls", LayerKind::Render, vec![0])],
        );
        at_texels(world, texels)
    };
    assert_eq!(
        crate::script::tallest_tile_excess(&walls((64, 96), 1)),
        64.0
    );
    assert_eq!(
        crate::script::tallest_tile_excess(&walls((192, 288), 3)),
        64.0
    );
    // The editor's reads a room compiled on its tileset.
    let room = |size: (u32, u32), texels: u32| {
        let mut world = World::new();
        world.insert_resource(AssetRegistry::new());
        register_sized(&mut world, "wall", size.0, size.1);
        let mut rooms = tungsten_core::assets::RoomRegistry::new();
        let tileset =
            format!(r#"{{ "version": 1, "texels": {texels}, "tiles": [{{ "sprite": "wall" }}] }}"#);
        rooms.insert_tileset(
            "set",
            tungsten_core::assets::Tileset::from_json(&tileset).unwrap(),
        );
        world.insert_resource(rooms);
        let yard = tungsten_core::assets::Room::from_json(
            r#"{ "version": 1, "cell": [32, 32], "size": [2, 2], "tileset": "set",
                 "layers": [{ "name": "walls", "z": 1 }],
                 "shapes": [{ "id": "wall", "rect": [0, 0, 1, 1], "tile": "wall", "layers": ["walls"] }] }"#,
        )
        .unwrap();
        world.insert_room("yard", yard).unwrap();
        world
    };
    assert_eq!(
        crate::level_editor::tallest_tile_excess(&room((64, 96), 1), "yard"),
        64.0
    );
    assert_eq!(
        crate::level_editor::tallest_tile_excess(&room((192, 288), 3), "yard"),
        64.0
    );
}

// Sexton's look: `render.pixel_snap`, each tile's quad top-left on whole
// screen pixels.

/// `world`'s camera at a fractional top-left at zoom 3, `pixel_snap` as
/// given, and its one map moved to the fractional `origin`.
fn snapped(mut world: World, pixel_snap: bool, origin: Vec2) -> (World, CameraState) {
    let camera = CameraState {
        position: Vec2::new(-639.25, -360.375),
        zoom: 3.0,
        pixel_snap,
        ..CameraState::new()
    };
    world.insert_resource(camera);
    let instance = world
        .query::<(Entity, &TilemapInstance)>()
        .map(|(entity, _)| entity)
        .next()
        .expect("the map's instance");
    world.insert(instance, TilemapInstance::new("map", origin));
    (world, camera)
}

/// Every tile quad's top-left, sorted.
fn tile_corners(world: &World) -> Vec<Vec2> {
    drawn(world)
        .into_iter()
        .map(|(position, _)| Vec2::from(position))
        .collect()
}

fn assert_on_whole_pixels(camera: &CameraState, corners: &[Vec2]) {
    assert!(!corners.is_empty());
    for &corner in corners {
        let screen = camera.world_to_screen(corner);
        assert!(
            (screen - screen.round()).abs().max_element() < 2e-3,
            "{corner} draws at {screen}"
        );
    }
}

#[test]
fn pixel_snap_puts_a_tile_at_a_fractional_point_on_whole_screen_pixels() {
    let origin = Vec2::new(-600.3, -340.7);
    // Orthogonal: plain cells and a whole tile.
    let tiles = [(0, 0, 3), (1, 1, 3), (2, 5, 4)];
    let (world, camera) = snapped(whole_world(Vec2::ZERO, true, &tiles), true, origin);
    let corners = tile_corners(&world);
    assert_eq!(corners.len(), 3);
    assert_on_whole_pixels(&camera, &corners);
    let (loose, _) = snapped(whole_world(Vec2::ZERO, true, &tiles), false, origin);
    let unsnapped = tile_corners(&loose);
    // Off, as it falls: the rock at cell (0, 3), and each moved by at most
    // half a screen pixel.
    assert!(unsnapped.contains(&(origin + Vec2::new(0.0, 48.0))));
    for (a, b) in corners.iter().zip(&unsnapped) {
        assert!((*a - *b).abs().max_element() <= 0.5 / 3.0 + 1e-4);
    }
    // Isometric: a floor on each of 2 x 2 cells.
    let floors = || {
        isometric_world(
            CENTRED,
            (32, 32),
            &[("floor", 64, 32)],
            2,
            vec![layer("ground", LayerKind::Render, vec![0; 4])],
        )
    };
    // A ground origin whose cells draw inside the camera's view.
    let iso_origin = Vec2::new(-500.3, 0.7);
    let (world, camera) = snapped(floors(), true, iso_origin);
    let corners = tile_corners(&world);
    assert_eq!(corners.len(), 4);
    assert_on_whole_pixels(&camera, &corners);
    let (loose, _) = snapped(floors(), false, iso_origin);
    for (a, b) in corners.iter().zip(&tile_corners(&loose)) {
        assert!((*a - *b).abs().max_element() <= 0.5 / 3.0 + 1e-4);
    }
}

#[test]
fn pixel_snap_neighbouring_cells_meet_at_a_zoom_of_fractional_cells() {
    // 16 px cells at zoom 1.1 are 17.6 screen px: each quad's corners are
    // rounded, so a cell's right edge is its neighbour's left.
    let mut world = whole_world(Vec2::ZERO, false, &[(0, 1, 3), (0, 2, 3), (0, 3, 3)]);
    let camera = CameraState {
        position: Vec2::new(0.37, 0.0),
        zoom: 1.1,
        pixel_snap: true,
        ..CameraState::new()
    };
    world.insert_resource(camera);
    let quads = drawn(&world);
    assert_eq!(quads.len(), 3);
    for pair in quads.windows(2) {
        let right = camera.world_to_screen(Vec2::from(pair[0].0) + Vec2::from(pair[0].1));
        let left = camera.world_to_screen(Vec2::from(pair[1].0));
        assert!((right.x - left.x).abs() < 2e-3, "{right} and {left}");
    }
}
