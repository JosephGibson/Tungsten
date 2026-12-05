//! `iso`: the isometric view at scale (redo 8.12), through the engine's
//! default extracts. `Orientation::Isometric` is the World's. A seeded
//! `cells` × `cells` map of 32-unit cells, built in code at startup, holds a
//! ground layer of four generated 64 × 32 floors and a standing layer (`z`
//! 0) of two generated 64 × 96 blocks on the `standing` share of its cells.
//! `actors` generated 48 × 64 sprites in four hues, anchored at their feet
//! and sorted by the kit's `DepthSort` (base 0), walk straight seeded lines
//! that bounce inside the map. Floors, blocks and actors share one atlas
//! page, unlit, under a fixed camera on the map's centre, so the merge draws
//! the frame in two sprite batches: the ground's, then the actors with the
//! standing diagonals among them. Judged on `extract`, `render_encode` and
//! `depth_sort`.

use std::f32::consts::TAU;
use std::fmt::Write as _;
use std::path::PathBuf;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::core::assets::UvRect;
use tungsten::core::assets::atlas::{PackInput, pack_shelf};
use tungsten::core::assets::tilemap::LayerDraw;
use tungsten::core::{
    AssetRegistry, CameraState, Entity, FilterMode, LayerKind, Orientation, Pcg32, Sprite,
    SpriteAlpha, SpriteAssetId, Stage, TileIndex, TilemapData, TilemapInstance, TilemapRegistry,
    Time, Transform, Visibility, World, splitmix64, system,
};
use tungsten::kit::{DepthSort, DepthSortPlugin};
use tungsten::{App, RenderCounts, view_box};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen::TextureSink;
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::VIEWPORT;

pub(crate) static BENCH: Bench = Bench {
    name: "iso",
    workload_version: 1,
    warmup: 60,
    gpu_timing: false,
    knobs: KNOBS,
    presets: PRESETS,
    row,
    validate: knobs::no_cross_checks,
    derived,
    engine_config: knobs::keep_engine_config,
    configure,
};

const KNOBS: &[Knob] = &[
    Knob::int("cells", 128, 8, 512).note("The map's side in cells of 32 ground units"),
    Knob::int("actors", 1_000, 1, 50_000)
        .scaled()
        .note("Depth-sorted actors walking straight lines that bounce inside the map"),
    Knob::float("standing", 0.25, 0.0, 1.0)
        .note("Share of cells whose standing layer holds a block"),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[("cells", Value::Int(24)), ("actors", Value::Int(50))],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The map's ID and a cell's side in ground units.
const MAP: &str = "bench_iso";
const CELL: u32 = 32;
/// The map's layers: the floors, then the blocks standing among the actors.
const GROUND: usize = 0;
const STANDING: usize = 1;
/// The generated sprites: each kind's variants and size in px.
const FLOORS: u32 = 4;
const FLOOR_PX: (u32, u32) = (64, 32);
const BLOCKS: u32 = 2;
const BLOCK_PX: (u32, u32) = (64, 96);
const ACTORS: u32 = 4;
const ACTOR_PX: (u32, u32) = (48, 64);
/// An actor's feet in its sprite: its anchor, drawn at its ground point.
const FEET: [f32; 2] = [24.0, 60.0];
/// The largest page the sprites pack on; they fill one.
const PAGE_MAX: u32 = 512;
/// An actor's pace in ground units a second, and how near the map's edge
/// it turns back.
const SPEED: (f32, f32) = (40.0, 80.0);
const MARGIN: f32 = 16.0;
/// The seed's salts for the map's cells and the actors' starts.
const MAP_SALT: u64 = 0x6973_6f6d_6170_7364;
const ACTOR_SALT: u64 = 0x6973_6f61_6374_6f72;
/// The bench's system: the actors' walk.
const WALK: &str = "iso_walk";

/// The resolved knobs the startup and the systems read.
#[derive(Debug, Clone, Copy)]
struct Params {
    cells: u32,
    actors: u32,
    standing: f32,
    seed: u64,
}

impl Params {
    fn new(cfg: &BenchConfig) -> Self {
        Self {
            cells: cfg.int("cells") as u32,
            actors: cfg.int("actors") as u32,
            standing: cfg.float("standing") as f32,
            seed: cfg.seed(),
        }
    }

    /// The map's side in ground units.
    fn side(&self) -> f32 {
        (self.cells * CELL) as f32
    }
}

fn row(_cfg: &BenchConfig) -> &'static str {
    "iso"
}

/// The fixed camera's top-left: the capture viewport centred on the view
/// point of the map's ground centre.
fn camera_position(side: f32) -> Vec2 {
    Orientation::Isometric.to_view(Vec2::splat(side * 0.5)) - VIEWPORT * 0.5
}

fn derived(cfg: &BenchConfig) -> Json {
    let params = Params::new(cfg);
    let map = tilemap(&params);
    let blocks = map.layers[STANDING]
        .tiles
        .iter()
        .filter(|&&tile| tile >= 0)
        .count();
    let camera = camera_position(params.side());
    json!({
        "cell": CELL,
        "side": params.side(),
        "blocks": blocks,
        "camera": [camera.x, camera.y],
    })
}

fn floor_id(variant: u32) -> String {
    format!("bench_iso_floor{variant}")
}

fn block_id(variant: u32) -> String {
    format!("bench_iso_block{variant}")
}

fn actor_id(variant: u32) -> String {
    format!("bench_iso_actor{variant}")
}

/// Calls `pixel(x, y)` at every pixel centre of a `width` × `height` image,
/// in px from its top-left, and collects the RGBA it returns in [0, 1].
fn paint(width: u32, height: u32, mut pixel: impl FnMut(f32, f32) -> [f32; 4]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for py in 0..height {
        for px in 0..width {
            for channel in pixel(px as f32 + 0.5, py as f32 + 0.5) {
                rgba.push((channel.clamp(0.0, 1.0) * 255.0).round() as u8);
            }
        }
    }
    rgba
}

/// Texel noise in [0, 1) at pixel centre `(x, y)`, by `salt`.
fn noise(x: f32, y: f32, salt: u32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(0x8da6_b343)
        .wrapping_add((y as u32).wrapping_mul(0xd816_3841))
        .wrapping_add(salt.wrapping_mul(0xcb1a_b31f));
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    ((h ^ (h >> 15)) & 0xff) as f32 / 256.0
}

/// Floor `variant`: a 64 × 32 diamond of stone in one of four tones, its
/// rim darker so the cells read.
fn floor_rgba(variant: u32) -> Vec<u8> {
    const TONES: [[f32; 3]; 4] = [
        [0.46, 0.40, 0.32],
        [0.40, 0.43, 0.38],
        [0.35, 0.33, 0.31],
        [0.52, 0.46, 0.35],
    ];
    let [r, g, b] = TONES[(variant % 4) as usize];
    let (width, height) = FLOOR_PX;
    let (half_w, half_h) = (width as f32 * 0.5, height as f32 * 0.5);
    paint(width, height, |x, y| {
        let d = (x - half_w).abs() / half_w + (y - half_h).abs() / half_h;
        if d > 1.0 {
            return [0.0; 4];
        }
        let shade = if d > 0.9 {
            0.7
        } else {
            0.85 + 0.15 * noise(x, y, variant)
        };
        [r * shade, g * shade, b * shade, 1.0]
    })
}

/// Block `variant`: a 64 × 96 cube standing on a cell's diamond, its top
/// face the diamond lifted 64 px, its left face in half shade and its right
/// in shadow.
fn block_rgba(variant: u32) -> Vec<u8> {
    const STONES: [[f32; 3]; 2] = [[0.60, 0.60, 0.64], [0.64, 0.38, 0.30]];
    let [r, g, b] = STONES[(variant % 2) as usize];
    let (width, height) = BLOCK_PX;
    let half = width as f32 * 0.5;
    let rise = height as f32 - half;
    paint(width, height, |x, y| {
        let top = (x - half).abs() / half + (y - half * 0.5).abs() / (half * 0.5);
        let shade = if top <= 1.0 {
            1.0
        } else {
            // The faces hang `rise` px from the top face's lower edges.
            let edge = half * 0.5 + (half - (x - half).abs()) * 0.5;
            if y < edge || y > edge + rise {
                return [0.0; 4];
            }
            if x < half { 0.72 } else { 0.5 }
        };
        let grain = 0.9 + 0.1 * noise(x, y, 0x0b10 + variant);
        [r * shade * grain, g * shade * grain, b * shade * grain, 1.0]
    })
}

/// Actor `variant`: a 48 × 64 figure in one of four hues, a head over a
/// body, standing on a soft shadow centred on its feet ([`FEET`]).
fn actor_rgba(variant: u32) -> Vec<u8> {
    const HUES: [[f32; 3]; 4] = [
        [0.86, 0.34, 0.30],
        [0.30, 0.54, 0.90],
        [0.38, 0.76, 0.36],
        [0.90, 0.74, 0.28],
    ];
    let [r, g, b] = HUES[(variant % 4) as usize];
    let (width, height) = ACTOR_PX;
    let [feet_x, feet_y] = FEET;
    let inside = |(x, y): (f32, f32), (cx, cy): (f32, f32), (rx, ry): (f32, f32)| {
        ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0
    };
    paint(width, height, |x, y| {
        if inside((x, y), (feet_x, 15.0), (9.0, 9.0)) {
            [0.94, 0.80, 0.66, 1.0]
        } else if inside((x, y), (feet_x, 40.0), (11.0, 17.0)) {
            let shade = 0.8 + 0.2 * (1.0 - (x - feet_x).abs() / 11.0);
            [r * shade, g * shade, b * shade, 1.0]
        } else if inside((x, y), (feet_x, feet_y), (14.0, 4.0)) {
            [0.0, 0.0, 0.0, 0.35]
        } else {
            [0.0; 4]
        }
    })
}

/// One generated sprite: its ID, size in px, RGBA and anchor.
struct Generated {
    id: String,
    size: (u32, u32),
    rgba: Vec<u8>,
    anchor: Option<[f32; 2]>,
}

/// The row's sprites on one page: generated, packed by the engine's shelf
/// packer, uploaded once and registered each at its own size, so floors,
/// blocks and actors share one batch key; the actors anchored at their
/// feet. UVs are inset by half a texel, as the manifest loader's are.
fn register_sprites(world: &mut World, textures: &mut dyn TextureSink) {
    let floors = (0..FLOORS).map(|variant| Generated {
        id: floor_id(variant),
        size: FLOOR_PX,
        rgba: floor_rgba(variant),
        anchor: None,
    });
    let blocks = (0..BLOCKS).map(|variant| Generated {
        id: block_id(variant),
        size: BLOCK_PX,
        rgba: block_rgba(variant),
        anchor: None,
    });
    let actors = (0..ACTORS).map(|variant| Generated {
        id: actor_id(variant),
        size: ACTOR_PX,
        rgba: actor_rgba(variant),
        anchor: Some(FEET),
    });
    let sprites: Vec<Generated> = floors.chain(blocks).chain(actors).collect();
    let inputs: Vec<PackInput<'_>> = sprites
        .iter()
        .map(|sprite| PackInput {
            id: &sprite.id,
            width: sprite.size.0,
            height: sprite.size.1,
        })
        .collect();
    let packed = pack_shelf(&inputs, PAGE_MAX, 1);
    assert_eq!(packed.pages.len(), 1, "iso: the sprites fill one page");
    let page = packed.pages[0];
    let mut rgba = vec![0; (page.width * page.height * 4) as usize];
    for (sprite, placed) in sprites.iter().zip(&packed.sprites) {
        let row_bytes = (placed.width * 4) as usize;
        for row in 0..placed.height {
            let src = (row * placed.width * 4) as usize;
            let dst = (((placed.y + row) * page.width + placed.x) * 4) as usize;
            rgba[dst..dst + row_bytes].copy_from_slice(&sprite.rgba[src..src + row_bytes]);
        }
    }
    let handle = textures.allocate_texture_handle();
    textures.upload_texture(handle, &rgba, page.width, page.height, FilterMode::Nearest);
    let (page_w, page_h) = (page.width as f32, page.height as f32);
    let registry = world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing");
    for (sprite, placed) in sprites.iter().zip(&packed.sprites) {
        let (x, y) = (placed.x as f32, placed.y as f32);
        let (w, h) = (placed.width as f32, placed.height as f32);
        registry.register_sprite(
            sprite.id.clone(),
            FilterMode::Nearest,
            placed.width,
            placed.height,
            PathBuf::from(format!("__generated__/{}.png", sprite.id)),
            handle,
            UvRect {
                min: [(x + 0.5) / page_w, (y + 0.5) / page_h],
                max: [(x + w - 0.5) / page_w, (y + h - 0.5) / page_h],
            },
            None,
            None,
            None,
        );
        // Measured as the loader measures a file's pixels, so the cutout
        // floors and blocks batch solid as an isometric game's art does.
        registry.set_sprite_alpha(&sprite.id, SpriteAlpha::measure(&sprite.rgba));
        if sprite.anchor.is_some() {
            registry.set_sprite_frame(&sprite.id, None, sprite.anchor);
        }
    }
}

/// The seeded map: a floor on every cell of the ground layer, and a block
/// on the `standing` share of the cells of the standing layer, which stands
/// among the actors at `z` 0, their `DepthSort`'s base.
fn tilemap(params: &Params) -> TilemapData {
    let mut map = TilemapData::new(CELL, CELL, params.cells, params.cells);
    let floors: Vec<TileIndex> = (0..FLOORS).map(|v| map.add_tile(floor_id(v))).collect();
    let blocks: Vec<TileIndex> = (0..BLOCKS).map(|v| map.add_tile(block_id(v))).collect();
    let ground = map.add_layer("ground", LayerKind::Render);
    let standing = map.add_layer("standing", LayerKind::Render);
    debug_assert_eq!((ground, standing), (GROUND, STANDING));
    map.set_layer_draw(
        STANDING,
        LayerDraw {
            z: Some(0),
            ..LayerDraw::DEFAULT
        },
    );
    let mut rng = Pcg32::seeded(splitmix64(params.seed ^ MAP_SALT));
    for row in 0..params.cells {
        for col in 0..params.cells {
            let roll = rng.next_u32();
            map.set_tile(GROUND, col, row, floors[(roll % FLOORS) as usize]);
            if rng.next_f32_unit() < params.standing {
                let block = blocks[(roll / FLOORS % BLOCKS) as usize];
                map.set_tile(STANDING, col, row, block);
            }
        }
    }
    map
}

/// An actor's walk: its velocity on the ground, in units a second.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Walk(Vec2);

/// The map's side in ground units, inside which the actors walk.
#[derive(Debug, Clone, Copy)]
struct Field(f32);

/// The actors on seeded points inside the map, each heading a seeded way
/// at a seeded pace, the four hues in turn.
fn spawn_actors(world: &mut World, params: Params) {
    let registry = world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing");
    let hues: Vec<SpriteAssetId> = (0..ACTORS)
        .map(|variant| registry.intern_sprite(&actor_id(variant)))
        .collect();
    let (low, high) = (MARGIN, params.side() - MARGIN);
    let mut rng = Pcg32::seeded(splitmix64(params.seed ^ ACTOR_SALT));
    for index in 0..params.actors {
        let at = Vec2::new(rng.next_range(low, high), rng.next_range(low, high));
        let heading = Vec2::from_angle(rng.next_f32_unit() * TAU);
        let pace = rng.next_range(SPEED.0, SPEED.1);
        world.spawn_with((
            Transform::from_position(at),
            Sprite::new(hues[(index % ACTORS) as usize]),
            Visibility::default(),
            DepthSort::new(),
            Walk(heading * pace),
        ));
    }
}

/// Startup's World part: the sprites on their page, the map registered
/// after manifest composition, which replaces the registry, and placed at
/// the origin, then the actors.
fn build(world: &mut World, textures: &mut dyn TextureSink, params: Params) {
    register_sprites(world, textures);
    world
        .get_resource_mut::<TilemapRegistry>()
        .expect("TilemapRegistry resource missing")
        .insert(MAP.to_string(), tilemap(&params));
    let entity = world.spawn();
    world.insert(entity, TilemapInstance::new(MAP, Vec2::ZERO));
    spawn_actors(world, params);
}

/// The startup hook's World part at `cfg`, for the counter guards, which
/// run no renderer.
#[cfg(test)]
pub(crate) fn startup(world: &mut World, textures: &mut dyn TextureSink, cfg: &BenchConfig) {
    build(world, textures, Params::new(cfg));
}

/// `at` past an edge of `low..=high` folded back inside it, and `velocity`
/// turned away from that edge.
fn bounce(at: &mut f32, velocity: &mut f32, low: f32, high: f32) {
    if *at < low {
        *at = (2.0 * low - *at).min(high);
        *velocity = velocity.abs();
    } else if *at > high {
        *at = (2.0 * high - *at).max(low);
        *velocity = -velocity.abs();
    }
}

/// [`WALK`]: each actor a frame on along its line, turned back at the
/// map's edges.
fn walk(world: &mut World) {
    let dt = world.get_resource::<Time>().map_or(0.0, Time::delta);
    let Some(&Field(side)) = world.get_resource::<Field>() else {
        return;
    };
    let (low, high) = (MARGIN, side - MARGIN);
    for (transform, walk) in world.query_mut::<(&mut Transform, &mut Walk)>() {
        let mut at = transform.position + walk.0 * dt;
        bounce(&mut at.x, &mut walk.0.x, low, high);
        bounce(&mut at.y, &mut walk.0.y, low, high);
        transform.position = at;
    }
}

/// The tiles the isometric tile extract draws: standing (a layer with a
/// `z`) and ground.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TilesDrawn {
    pub(crate) standing: u32,
    pub(crate) ground: u32,
}

/// The tiles the isometric tile extract draws over the view the frame
/// renders: each render layer's tile whose drawn rect, its sprite's size
/// with its bottom centre on its cell's bottom vertex, meets the view, by
/// the extract's own test. The cells come from a range wider than the
/// extract's, so a tile in view that its range missed counts here and not
/// there.
pub(crate) fn tiles_drawn(world: &World) -> TilesDrawn {
    const ISO: Orientation = Orientation::Isometric;
    let mut drawn = TilesDrawn::default();
    let (Some(maps), Some(assets), Some((view_min, view_max))) = (
        world.get_resource::<TilemapRegistry>(),
        world.get_resource::<AssetRegistry>(),
        view_box(world),
    ) else {
        return drawn;
    };
    for (_, instance) in world.query::<(Entity, &TilemapInstance)>() {
        let Some(map) = maps.get(&instance.id) else {
            continue;
        };
        let c = map.tile_width as f32;
        let sizes: Vec<Option<Vec2>> = map
            .tileset
            .iter()
            .map(|id| {
                assets
                    .get_sprite(id)
                    .map(|asset| Vec2::new(asset.width as f32, asset.height as f32))
            })
            .collect();
        let reach = sizes.iter().flatten().fold(Vec2::ZERO, |a, &b| a.max(b));
        let (ground_min, ground_max) = ISO.ground_rect(view_min - reach, view_max + reach);
        let low = ((ground_min - instance.origin) / c).floor() - 1.0;
        let high = ((ground_max - instance.origin) / c).ceil() + 1.0;
        let columns = low.x.max(0.0) as u32..(high.x.max(0.0) as u32).min(map.width);
        let rows = low.y.max(0.0) as u32..(high.y.max(0.0) as u32).min(map.height);
        for (index, layer) in map.layers.iter().enumerate() {
            if layer.kind != LayerKind::Render {
                continue;
            }
            let count = if map.layer_draw(index).z.is_some() {
                &mut drawn.standing
            } else {
                &mut drawn.ground
            };
            for row in rows.clone() {
                for col in columns.clone() {
                    let tile = layer.tiles[row as usize * map.width as usize + col as usize];
                    let Some(size) = usize::try_from(tile)
                        .ok()
                        .and_then(|tile| sizes.get(tile).copied().flatten())
                    else {
                        continue;
                    };
                    let corner =
                        instance.origin + Vec2::new(col as f32 + 1.0, row as f32 + 1.0) * c;
                    let bottom = ISO.to_view(corner);
                    let top_left = Vec2::new(bottom.x - size.x * 0.5, bottom.y - size.y);
                    if top_left.x <= view_max.x
                        && top_left.x + size.x >= view_min.x
                        && top_left.y <= view_max.y
                        && bottom.y >= view_min.y
                    {
                        *count += 1;
                    }
                }
            }
        }
    }
    drawn
}

/// The `bench:` counters, read from the frame's final state: the actors,
/// the standing and ground tiles drawn and the frame's sprite batches.
#[derive(Debug, Default)]
pub(crate) struct IsoCounts;

impl FrameCounters for IsoCounts {
    fn write(&self, world: &World, line: &mut String) {
        let actors = world.query::<&Walk>().count();
        let tiles = tiles_drawn(world);
        let batches = world
            .get_resource::<RenderCounts>()
            .map_or(0, |counts| counts.sprite_batches);
        let _ = write!(
            line,
            " actors={actors} standing={} ground={} batches={batches}",
            tiles.standing, tiles.ground
        );
    }

    fn reset(&mut self) {}
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    let params = Params::new(cfg);
    app.add_plugin(DepthSortPlugin);
    {
        let world = app.world_mut();
        world.insert_resource(Orientation::Isometric);
        world.insert_resource(Field(params.side()));
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            *camera = CameraState {
                position: camera_position(params.side()),
                ..CameraState::new()
            };
        }
        world.insert_resource(BenchCounters::new(IsoCounts));
    }
    app.on_startup(move |world, renderer| build(world, renderer, params));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<IsoCounts>),
    );
    app.add_system_named(WALK, walk);
}
