//! Default sprite extract: `Transform + Sprite + Visibility` -> [`SpriteBatch`].
//! The default sprite channel of [`Extracts`](crate::Extracts) draws the
//! tilemaps, then this.
//!
//! D-042: explicit `Visibility` required. Order: `(z_order, entity.id)`,
//! batched within z-runs. `z_norm` is derived from the same painter ordering;
//! no stock pipeline's depth reads it, a batch's depth under
//! `DepthSortMode::GpuDepth` being its place in the frame's list (redo
//! 7.15). The `Sprite` entities' batches are never marked solid: only the
//! tile layers' and the backdrops' are.
//!
//! M26: batch key extends with `(material_id, uniform_overrides_hash)` so
//! per-entity material animations never alias through one UBO upload. Same-
//! material same-override batches still collapse; the M25 default bytes are
//! byte-identical when no sprite carries `material_id`.
//!
//! M30 (`D-073`): a `ParallaxLayer` entity's instance position is remapped
//! against `CameraState.position` at extract time, so one view-projection still
//! draws every layer. The remap touches positions only — `BatchKey` and `z_norm`
//! are unchanged, and a sprite without `ParallaxLayer` extracts byte-identically
//! to pre-M30.
//!
//! Under `render.pixel_snap` (Sexton's look) a quad, placed from its point,
//! anchor, scale, lifts and flip, has its corners rounded to whole screen
//! pixels by [`CameraState::snap_rect`] before the shader turns it, a
//! backdrop's copies too, and the view draws from the camera's rounded
//! top-left, so a sprite drawn at its texel size covers each texel with one
//! screen pixel. Off, every position is as it falls.
//!
//! Per-sprite cost: one pass over the query writes an instance and a 16-byte
//! sort key per visible sprite; the keys are sorted (skipped when the query
//! already yields painter order) and a second pass gathers the instances into
//! their batches. A frame that is one batch in query order skips the second
//! pass: its instance list becomes the batch. The frame after such a one, on
//! kept buffers, starts keyless (7.14's C6, `D-294`): it writes a key for a
//! culled sprite alone, and when a sprite breaks the one batch (a second
//! class, a second `z_order`, a lower order) pass 1 runs again with keys,
//! once, and the next sixty frames start keyed. A sprite's interned asset ID
//! indexes the registry directly, with no hashing or string compare. An
//! archetype with no override block and no flip, the common one, takes a row
//! loop of its own (7.14's C6), which keeps what a sprite ID and material
//! resolve to while the next row names the same pair; the rest take the
//! general loop, and both write the same keys and instances.
//!
//! A sprite ID with no loaded asset, or a lit sprite carrying a material, logs
//! a warning once per ID for as long as `ExtractScratch` lives (every
//! `App`); the flags and the log sit in a cold helper outside the row loop.
//!
//! Redo 7.9 also draws a tile layer with a `z` among the sprites, for the
//! default base: its batches before the first z-run at or above its `z`,
//! each layer one place in the painter order, so under `gpu_depth` it takes
//! that place's depth. Without such a layer nothing changes.
//!
//! Redo 7.9: a `SpriteFlip` holding `true` mirrors the instance by a negative
//! UV width, about the sprite's anchor or, without one, in its own box; an
//! `Unlit` sprite with maps draws on the stock pipeline; a lit sprite keeps
//! its `UniformOverrideBlock`, whose flash lanes the lit shader reads. An
//! archetype holds a flip or the marker in every row or in none, so its first
//! row tells, and a frame without either looks nothing more up.
//!
//! `D-114`: a sprite drawn by the stock sprite or lit pipeline whose bound lies
//! wholly outside the camera's view writes no instance. The view is the one
//! render projects with: the surface size the app passes through
//! `ExtractScratch`, else `WindowSize`; without a camera or a size nothing is
//! culled. A culled sprite keeps its class and sort key, so batches open where
//! they did, `z_norm` counts it, and every kept instance and the order of every
//! non-empty batch equal the uncull extract's; batches culling empties are
//! dropped. Material sprites run their shader's own vertex stage and are kept.
//! With `ExtractScratch` in the world every buffer, the batches' instance
//! vectors included, is reused across frames. Output bytes are unchanged from
//! the tuple-sorting extract this replaced; `tests/sprite_extract.rs` keeps
//! that extract as the reference.
//!
//! Redo 8.12 (`D-333`): under the isometric view (`Orientation`) a sprite
//! draws at its ground point's view point, `Orientation::to_view` of its
//! `Transform.position`, and a parallax layer shifts that point; its anchor,
//! size, flip and turn then apply as in the plain view, and the view culls
//! the quad as drawn. A `DrawHeight` lifts the quad up the screen in either
//! view; an archetype that has one takes the general loop, as a flip does.
//! Pass 2 then merges neighbours: a z-run's batch, or a raised layer's,
//! goes on in the batch before it when that batch draws alike (texture,
//! filter, material, overrides, lighting and clip), solid only while both
//! were, so the order of every instance and how each draws are unchanged.
//! The plain view opens its batches as before.
//!
//! Redo 8.13 (`D-321`): under a `Floors` table a sprite with a `Floor`
//! draws a storey a floor up the screen and sorts in its floor's band,
//! `z_order + floor·2²²` clamped; one the focus's floor hides
//! (`FloorView`) keeps its key as a culled one does and writes no
//! instance. An archetype with a `Floor` takes the general loop, and so
//! does every archetype while floor 0 may hide, under a focus below it.
//! Without a table nothing changes.
//!
//! An entity whose `SpriteLayers` hold a picture draws them in place of its
//! own, as one body: one key, its own, so nothing sorts between two of them.
//! Pass 1 places its quad as any sprite's, then lays each picture on the
//! texels of that quad's frame, back to front, and pass 2 puts them after
//! everything before the key, each in the last batch when that one draws
//! alike, else in a new one. The batches of its `z_order` end there, so what
//! follows it in that order draws over all of it. Each picture is culled by
//! its own quad and the key never is, so what is in view draws in the same
//! order wherever the view is. A frame with the component in the world
//! starts keyed; without it nothing changes but one check an archetype.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::Hasher;

use glam::{BVec2, Vec2};
use tungsten_core::assets::{SpriteAssetId, TextureHandle};
use tungsten_core::components::{
    Backdrop, BackdropRepeat, DrawHeight, SpriteFlip, SpriteLayers, Unlit,
};
use tungsten_core::floors::Floor;

use crate::tilemap_extract::{FloorView, band};
use tungsten_core::tween::UniformOverrideBlock;
use tungsten_core::{
    AssetRegistry, CameraState, Entity, FilterMode, MaterialAssetId, OptionalColumn, Orientation,
    ParallaxLayer, Sprite, SpriteAsset, Time, Transform, Visibility, World,
    parallax_world_position,
};
use tungsten_render::{SpriteBatch, SpriteInstance};

use crate::app::WindowSize;
use crate::tilemap_extract::RaisedLayer;

/// Hash of a `UniformOverrideBlock`'s 256-byte payload, used as a batch-split
/// key so per-entity overrides cannot alias through one UBO upload.
fn override_key(block: &UniformOverrideBlock) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    hasher.write(&block.to_bytes());
    hasher.finish()
}

type BatchKey = (u32, FilterMode, Option<MaterialAssetId>, Option<u64>, bool);

/// One visible sprite in the sort: its painter order, its slot in the record
/// list and its batch class.
#[derive(Clone, Copy)]
struct SortKey {
    /// `(z_order, entity id)` packed so integer order is painter order.
    order: u64,
    /// Slot in the record list, or [`CULLED`]. A keyless frame writes keys
    /// for its culled sprites alone, each holding the record count at its
    /// place: the kept sprites before it. A stack's is its slot in the
    /// stacks.
    record: u32,
    /// Its batch class, or [`STACKED`].
    class: u32,
}

/// `SortKey::record` of a culled sprite, which has no record.
const CULLED: u32 = u32::MAX;

/// `SortKey::class` of a stack, whose pictures have a class each.
const STACKED: u32 = u32::MAX;

/// The pictures of one stack that are in view: `count` of
/// [`ExtractBuffers::pictures`] from `first`, back to front.
#[derive(Clone, Copy)]
struct Stack {
    first: u32,
    count: u32,
}

/// Flipping the sign bit maps `i32` order onto `u32` order. Entity IDs are
/// unique among live entities, so no two sprites share a value.
fn painter_order(z_order: i32, entity_id: u32) -> u64 {
    (u64::from(z_order as u32 ^ 0x8000_0000) << 32) | u64::from(entity_id)
}

/// Map painter order so the depth test reproduces "later-drawn wins". With
/// `depth_compare = LessEqual` and a 1.0 clear, a fragment passes when its
/// z ≤ the current depth. Keeping the first-drawn (most distant) at a larger z
/// and the last-drawn (closest) at 0 lets every subsequent overlap pass the
/// test, so the final visible pixel matches the CpuStable painter output.
#[inline]
fn z_norm(total: usize, idx_in_order: usize) -> f32 {
    (total as f32 - 1.0 - idx_in_order as f32) / total as f32
}

/// One distinct [`BatchKey`] of the frame: what a batch opened for it carries,
/// and the batch it opened in the current z-run.
struct BatchClass {
    texture: TextureHandle,
    filter: FilterMode,
    material_id: Option<MaterialAssetId>,
    uniform_overrides: Option<UniformOverrideBlock>,
    lit: bool,
    /// Z-run of `batch`; runs count from 1.
    run: u32,
    batch: u32,
}

impl BatchClass {
    /// An empty batch of it.
    fn open(&self) -> SpriteBatch {
        SpriteBatch {
            texture: self.texture,
            filter: self.filter,
            instances: Vec::new(),
            material_id: self.material_id,
            uniform_overrides: self.uniform_overrides,
            lit: self.lit,
            solid: false,
            clip: None,
        }
    }
}

/// Capacity classes of [`InstancePool`]: class `c` holds vectors with room
/// for at least `1 << c` instances.
const POOL_CLASSES: usize = 32;

/// Emptied instance vectors of the last frame's batches, binned by capacity,
/// so a batch gets a vector that fits it whatever order batches are built or
/// drawn in. Vectors a frame doesn't take are freed at the next refill.
#[derive(Default)]
pub(crate) struct InstancePool {
    bins: [Vec<Vec<SpriteInstance>>; POOL_CLASSES],
}

impl InstancePool {
    /// An empty vector with room for `len` instances: a pooled one of that
    /// capacity class or the next, else a new one.
    pub(crate) fn take(&mut self, len: usize) -> Vec<SpriteInstance> {
        let class = len.max(4).next_power_of_two().trailing_zeros() as usize;
        if class >= POOL_CLASSES {
            return Vec::with_capacity(len);
        }
        for bin in self.bins[class..].iter_mut().take(2) {
            if let Some(instances) = bin.pop() {
                return instances;
            }
        }
        Vec::with_capacity(1 << class)
    }

    /// Bins `instances`, emptied, for a later `take`: a raised layer's
    /// vector whose tiles went on in the batch before it (redo 8.12).
    fn give(&mut self, mut instances: Vec<SpriteInstance>) {
        let capacity = instances.capacity();
        if capacity == 0 {
            return;
        }
        instances.clear();
        let class = (capacity.ilog2() as usize).min(POOL_CLASSES - 1);
        self.bins[class].push(instances);
    }

    fn refill(&mut self, batches: &mut Vec<SpriteBatch>) {
        for bin in &mut self.bins {
            bin.clear();
        }
        for batch in batches.drain(..) {
            let mut instances = batch.instances;
            let capacity = instances.capacity();
            if capacity == 0 {
                continue;
            }
            instances.clear();
            let class = (capacity.ilog2() as usize).min(POOL_CLASSES - 1);
            self.bins[class].push(instances);
        }
    }
}

/// Sprite IDs a warning has named, one bit per [`SpriteAssetId`] index.
#[derive(Default)]
pub(crate) struct WarnedIds(Vec<u64>);

impl WarnedIds {
    /// Marks `id`; true the first time.
    fn first(&mut self, id: SpriteAssetId) -> bool {
        let index = id.index() as usize;
        let (word, bit) = (index / 64, 1u64 << (index % 64));
        if word >= self.0.len() {
            self.0.resize(word + 1, 0);
        }
        let first = self.0[word] & bit == 0;
        self.0[word] |= bit;
        first
    }

    #[cfg(test)]
    fn contains(&self, id: SpriteAssetId) -> bool {
        let index = id.index() as usize;
        self.0
            .get(index / 64)
            .is_some_and(|word| word & (1u64 << (index % 64)) != 0)
    }
}

/// What the default extract warns about, once per sprite ID.
#[derive(Clone, Copy)]
enum SpriteWarning {
    /// The ID names no loaded sprite, so the sprite draws nothing.
    NoAsset,
    /// A lit sprite carries this material; the lit shader draws it, taking
    /// only its block's flash lanes (`D-061`).
    LitMaterial(Option<MaterialAssetId>),
    /// A backdrop of this sprite repeats past [`BACKDROP_COPIES`] over the
    /// view, which drops the rest.
    BackdropCopies,
}

/// Logs `warning` about sprite `id` the first time these buffers meet it.
/// Cold and out of line: the row loop keeps only the branch tests that lead
/// here.
#[cold]
#[inline(never)]
fn warn_once(
    buffers: &mut SpriteWarnings,
    assets: &AssetRegistry,
    id: SpriteAssetId,
    warning: SpriteWarning,
) {
    let name = assets.sprite_name(id).unwrap_or("?");
    match warning {
        SpriteWarning::NoAsset => {
            if buffers.no_asset.first(id) {
                log::warn!("sprite '{name}' has no loaded asset; it draws nothing");
            }
        }
        SpriteWarning::LitMaterial(material) => {
            if buffers.lit_material.first(id) {
                log::warn!(
                    "lit sprite '{name}' carries material_id {material:?}; the lit shader draws it, taking only its block's flash lanes"
                );
            }
        }
        SpriteWarning::BackdropCopies => {
            if buffers.backdrop_copies.first(id) {
                log::warn!(
                    "backdrop sprite '{name}' repeats past {BACKDROP_COPIES} copies over the view; the rest draw nothing"
                );
            }
        }
    }
}

/// The sprite IDs each warning of the default extract has named.
#[derive(Default)]
pub(crate) struct SpriteWarnings {
    no_asset: WarnedIds,
    lit_material: WarnedIds,
    backdrop_copies: WarnedIds,
}

/// Buffers of the default sprite extract and the tilemap extract.
#[derive(Default)]
#[cfg_attr(test, allow(clippy::struct_excessive_bools))] // The tests' independent reference switches.
pub(crate) struct ExtractBuffers {
    keys: Vec<SortKey>,
    /// Second buffer of the radix sort.
    keys_swap: Vec<SortKey>,
    /// One instance per key, `z_norm` unset, in query order.
    records: Vec<SpriteInstance>,
    classes: Vec<BatchClass>,
    class_of: HashMap<BatchKey, u32>,
    /// One a stack in query order, and their pictures with each one's class,
    /// `z_norm` unset.
    stacks: Vec<Stack>,
    pictures: Vec<(SpriteInstance, u32)>,
    /// Instance counts of the batches the sprite extract built last time, in
    /// order: the capacity each batch asks the pool for.
    sprite_batch_lens: Vec<u32>,
    /// The same for the tilemap extract.
    pub(crate) tile_batch_lens: Vec<u32>,
    /// Per-map tileset cache of the tilemap extract.
    pub(crate) tileset: crate::tilemap_extract::TilesetCache,
    pub(crate) pool: InstancePool,
    /// The last frame's emptied batch list.
    batch_list: Vec<SpriteBatch>,
    /// Sprite IDs already warned about, so each warning comes once.
    warnings: SpriteWarnings,
    /// Tilemap IDs the tilemap extract found no map for, warned about once
    /// each.
    pub(crate) unknown_tilemaps: Vec<String>,
    /// Whether the tilemap extract warned that a map it draws isometric has
    /// tiles that are not square (redo 8.12): once, for the first.
    pub(crate) warned_not_square: bool,
    /// The sprites the last frame's pass 1 counted, culled ones included:
    /// the room its instance vector asks the pool for and the count
    /// `z_norm`'s first guess assumes. A keyless frame writes no key a kept
    /// sprite, so the keys' length no longer tells.
    last_total: usize,
    /// Whether the last frame ended as one batch, so this one may start
    /// keyless.
    one_batch: bool,
    /// Frames left that start keyed whatever the last one was:
    /// [`KEYED_HOLD`] after a restart.
    keyed_hold: u8,
    /// Runs pass 1's general loop over every archetype, as the extract did
    /// before plain archetypes took a loop of their own: the tests' reference
    /// for that loop.
    #[cfg(test)]
    general_only: bool,
    /// Starts every frame keyed, as the extract did before the keyless
    /// frame: the tests' reference for it.
    #[cfg(test)]
    keyed_only: bool,
    /// Opens a batch for every z-run and raised layer under the isometric
    /// view too, as the plain view does: the tests' reference for the merge.
    #[cfg(test)]
    unmerged: bool,
    /// Frames that ran pass 1 again with keys, for the tests.
    #[cfg(test)]
    restarts: u32,
    /// Frames that ended keyless, for the tests.
    #[cfg(test)]
    keyless_frames: u32,
}

/// Frames that start keyed after a keyless pass 1 ran again with keys, so a
/// game that flips between one batch and several restarts once in sixty.
const KEYED_HOLD: u8 = 60;

/// World resource that lets [`extract_sprites_default`] and the tilemap
/// extracts ([`extract_tilemaps`](crate::extract_tilemaps) and
/// [`extract_tilemap_layers`](crate::extract_tilemap_layers)) reuse their
/// buffers across frames. `App` inserts it and hands each frame's batches
/// back after the render stage; without it the extracts allocate per call.
/// It also carries the surface size render projects with, which the sprite
/// extract culls against (`D-114`).
#[derive(Default)]
pub(crate) struct ExtractScratch(RefCell<ExtractBuffers>, Cell<Option<(u32, u32)>>);

impl ExtractScratch {
    /// Runs `f` on the scratch buffers of `world`, or on buffers of its own
    /// when the resource is absent or already borrowed (a nested extract).
    pub(crate) fn with<R>(world: &World, f: impl FnOnce(&mut ExtractBuffers) -> R) -> R {
        match world
            .get_resource::<Self>()
            .and_then(|scratch| scratch.0.try_borrow_mut().ok())
        {
            Some(mut buffers) => f(&mut buffers),
            None => f(&mut ExtractBuffers::default()),
        }
    }

    /// Records the surface size render projects this frame with. A pending
    /// resize leaves `WindowSize` ahead of it.
    pub(crate) fn set_viewport(&self, width: u32, height: u32) {
        self.1.set(Some((width, height)));
    }

    fn viewport(&self) -> Option<(u32, u32)> {
        self.1.get()
    }

    /// Takes a drawn frame's batches back: their instance vectors serve the
    /// next frame's batches.
    pub(crate) fn recycle(&self, mut batches: Vec<SpriteBatch>) {
        let mut buffers = self.0.borrow_mut();
        buffers.pool.refill(&mut batches);
        buffers.batch_list = batches;
    }
}

/// Default sprite extract: the `Sprite` entities, which the default sprite
/// channel of [`Extracts`](crate::Extracts) draws after the tilemaps.
#[must_use]
pub fn extract_sprites_default(world: &World) -> Vec<SpriteBatch> {
    let Some(assets) = world.get_resource::<AssetRegistry>() else {
        return Vec::new();
    };
    let view = view_bounds(world);
    ExtractScratch::with(world, |buffers| {
        extract_into(world, assets, view, buffers, &mut [])
    })
}

/// [`extract_sprites_default`] with `raised`, tile layers sorted by `z`,
/// drawn among the sprites: each before the first sprite whose `z_order` is
/// at or above its `z`, the rest after every sprite.
pub(crate) fn extract_sprites_among(world: &World, raised: &mut [RaisedLayer]) -> Vec<SpriteBatch> {
    let Some(assets) = world.get_resource::<AssetRegistry>() else {
        return Vec::new();
    };
    let view = view_bounds(world);
    ExtractScratch::with(world, |buffers| {
        extract_into(world, assets, view, buffers, raised)
    })
}

/// Most copies one backdrop draws in a frame.
const BACKDROP_COPIES: usize = 1 << 16;

/// The default base's backdrops ([`Backdrop`]), by `z_order` then entity:
/// their copies over the camera's view, on the stock pipeline at the far
/// plane. Empty, and no buffer touched, without a backdrop. Backdrops that
/// follow one another on one page share a batch while they agree on being
/// solid (redo 7.15): a sprite whose alpha is two-level under a nearest
/// sampler, tinted with an alpha of 255.
pub(crate) fn extract_backdrops(world: &World) -> Vec<SpriteBatch> {
    let mut found: Vec<(i32, u32, Backdrop, Transform)> = world
        .query::<(Entity, &Backdrop, &Transform, Option<&Visibility>)>()
        .filter(|(.., visibility)| visibility.is_none_or(|visibility| visibility.visible))
        .map(|(entity, backdrop, transform, _)| {
            (backdrop.z_order, entity.id(), *backdrop, *transform)
        })
        .collect();
    let Some(assets) = world.get_resource::<AssetRegistry>() else {
        return Vec::new();
    };
    if found.is_empty() {
        return Vec::new();
    }
    found.sort_by_key(|&(z_order, entity, ..)| (z_order, entity));
    let drawn = world
        .get_resource::<CameraState>()
        .copied()
        .unwrap_or_default();
    let camera = drawn.position;
    let view = view_bounds(world);
    let elapsed = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
    ExtractScratch::with(world, |buffers| {
        let mut out: Vec<SpriteBatch> = Vec::new();
        for (_, _, backdrop, transform) in found {
            let Some(asset) = assets.sprite(backdrop.sprite) else {
                warn_once(
                    &mut buffers.warnings,
                    assets,
                    backdrop.sprite,
                    SpriteWarning::NoAsset,
                );
                continue;
            };
            let size = Vec2::new(asset.width as f32, asset.height as f32) * transform.scale.abs();
            if size.x <= 0.0 || size.y <= 0.0 {
                continue;
            }
            let uv_min = Vec2::from(asset.uv.min);
            let uv_size = Vec2::from(asset.uv.max) - uv_min;
            let kept = asset.kept_span();
            let solid = asset.alpha.solid(asset.filter) && backdrop.tint[3] == 255;
            let batch = match out.last_mut() {
                Some(batch)
                    if batch.texture == asset.atlas
                        && batch.filter == asset.filter
                        && batch.solid == solid =>
                {
                    batch
                }
                _ => {
                    let mut batch = SpriteBatch::new(asset.atlas, asset.filter);
                    batch.solid = solid;
                    out.push(batch);
                    out.last_mut().unwrap()
                }
            };
            // A copy of it, or the part of one that `kept` holds.
            let copy = |position: Vec2, size: Vec2, uv_min: Vec2, uv_size: Vec2, kept| {
                // On whole screen pixels under `render.pixel_snap`.
                let (position, size) = drawn.snap_rect(position, size);
                let whole = SpriteInstance {
                    position: position.to_array(),
                    size: size.to_array(),
                    rotation: 0.0,
                    color: backdrop.tint,
                    uv_min: uv_min.to_array(),
                    uv_size: uv_size.to_array(),
                    z_norm: 1.0,
                    _pad: 0.0,
                };
                match kept {
                    Some(span) => kept_part(whole, span),
                    None => whole,
                }
            };
            if backdrop.fill
                && let Some((min, max)) = view
            {
                let copy = copy(min, max - min, uv_min, uv_size, kept);
                batch.instances.push(copy);
                continue;
            }
            // The foot stretches the last texel row: a cut sprite draws the
            // part of it that it keeps, or no foot where it keeps none.
            let foot = backdrop.foot && kept.is_none_or(|(_, max)| max[1] >= 1.0);
            let foot_kept = kept.map(|(min, max)| ([min[0], 0.0], [max[0], 1.0]));
            let (across, down) = match backdrop.repeat {
                BackdropRepeat::None => (false, false),
                BackdropRepeat::X => (true, false),
                BackdropRepeat::Y => (false, true),
                BackdropRepeat::Xy => (true, true),
            };
            // The drift on the game clock, within one copy along a repeat so
            // a long run keeps its precision.
            let drift = |speed: f32, period: f32, repeats: bool| {
                let travelled = f64::from(speed) * elapsed;
                let travelled = if repeats {
                    travelled.rem_euclid(f64::from(period))
                } else {
                    travelled
                };
                travelled as f32
            };
            let origin = parallax_world_position(transform.position, backdrop.factor, camera)
                + Vec2::new(
                    drift(backdrop.drift.x, size.x, across),
                    drift(backdrop.drift.y, size.y, down),
                );
            let span = |start: f32, step: f32, low: f32, high: f32, repeats: bool| {
                if repeats {
                    let first = ((low - start) / step).floor() as i64;
                    first..((high - start) / step).ceil().max(first as f32 + 1.0) as i64
                } else {
                    0..1
                }
            };
            let (columns, rows) = match view {
                Some((min, max)) => (
                    span(origin.x, size.x, min.x, max.x, across),
                    span(origin.y, size.y, min.y, max.y, down),
                ),
                None => (0..1, 0..1),
            };
            let copies = columns.clone().count().saturating_mul(rows.clone().count());
            if copies > BACKDROP_COPIES {
                warn_once(
                    &mut buffers.warnings,
                    assets,
                    backdrop.sprite,
                    SpriteWarning::BackdropCopies,
                );
            }
            let mut left = BACKDROP_COPIES;
            'copies: for row in rows {
                for column in columns.clone() {
                    if left == 0 {
                        break 'copies;
                    }
                    left -= 1;
                    let at = origin + Vec2::new(column as f32, row as f32) * size;
                    batch.instances.push(copy(at, size, uv_min, uv_size, kept));
                    // The foot: the last texel row's centre, stretched from
                    // the copy's bottom to the view's.
                    if foot
                        && !down
                        && let Some((_, max)) = view
                        && max.y > at.y + size.y
                    {
                        let row_centre = uv_min.y + uv_size.y * (1.0 - 0.5 / asset.height as f32);
                        batch.instances.push(copy(
                            Vec2::new(at.x, at.y + size.y),
                            Vec2::new(size.x, max.y - at.y - size.y),
                            Vec2::new(uv_min.x, row_centre),
                            Vec2::new(uv_size.x, 0.0),
                            foot_kept,
                        ));
                    }
                }
            }
        }
        out
    })
}

/// A raised layer's `z` as the order bits [`painter_order`] gives a
/// `z_order`.
#[inline]
fn raised_order(z: i32) -> u32 {
    z as u32 ^ 0x8000_0000
}

/// Moves `layer`'s batches to the end of `out`, every tile at `z_norm`.
/// With `merge` (redo 8.12) a batch that draws as `out`'s last goes on in
/// it, and its emptied vector goes back to `pool`.
fn place_layer(
    out: &mut Vec<SpriteBatch>,
    layer: &mut Vec<SpriteBatch>,
    z_norm: f32,
    merge: bool,
    pool: &mut InstancePool,
) {
    for mut batch in layer.drain(..) {
        for tile in &mut batch.instances {
            tile.z_norm = z_norm;
        }
        if merge
            && let Some(last) = out.last_mut()
            && draws_alike(last, &batch)
        {
            // Solid while all it holds was: an empty batch, a run whose
            // sprites the view culled, holds nothing.
            if last.instances.is_empty() {
                last.solid = batch.solid;
                std::mem::swap(&mut last.instances, &mut batch.instances);
            } else {
                last.solid &= batch.solid;
                last.instances.extend_from_slice(&batch.instances);
            }
            pool.give(batch.instances);
            continue;
        }
        out.push(batch);
    }
}

/// Whether two batches draw alike: one texture, filter, material, override
/// block, lighting and clip, so either's instances draw in the other's
/// pipeline with the same uniforms (redo 8.12's merge).
fn draws_alike(a: &SpriteBatch, b: &SpriteBatch) -> bool {
    a.texture == b.texture
        && a.filter == b.filter
        && a.material_id == b.material_id
        && a.lit == b.lit
        && a.clip == b.clip
        && a.uniform_overrides == b.uniform_overrides
}

/// The size render projects with: the surface size the app passed, else
/// `WindowSize`, which a pending resize leaves ahead of the surface (`D-114`).
pub(crate) fn render_viewport(world: &World) -> Option<(u32, u32)> {
    world
        .get_resource::<ExtractScratch>()
        .and_then(ExtractScratch::viewport)
        .or_else(|| {
            world
                .get_resource::<WindowSize>()
                .map(|size| (size.width, size.height))
        })
}

/// The world box the default extract culls by (redo 7.9): the camera's
/// visible box at the size render projects with. `None`, which culls
/// nothing, without a camera or a size. A game's own extract culls by it.
#[must_use]
pub fn view_box(world: &World) -> Option<(Vec2, Vec2)> {
    view_bounds(world)
}

/// The part of a quad a cut sprite's cell holds, by fractions of the whole
/// quad ([`SpriteAsset::kept_span`]).
pub(crate) type KeptSpan = ([f32; 2], [f32; 2]);

/// The part of `whole`, the instance of a cut sprite's whole quad, that its
/// cell holds: `span` of it, which stays where the whole one drew it, a
/// turned one's too, since it turns about its own centre and that turned
/// about the whole's. For a flipped quad the span is the mirrored one
/// ([`mirrored`]).
pub(crate) fn kept_part(whole: SpriteInstance, (min, max): KeptSpan) -> SpriteInstance {
    let (min, extent) = (Vec2::from(min), Vec2::from(max) - Vec2::from(min));
    let (position, size) = (Vec2::from(whole.position), Vec2::from(whole.size));
    let part = size * extent;
    let position = if whole.rotation == 0.0 {
        position + size * min
    } else {
        let arm = size * (min + extent * 0.5 - 0.5);
        position + size * 0.5 + Vec2::from_angle(whole.rotation).rotate(arm) - part * 0.5
    };
    let uv_size = Vec2::from(whole.uv_size);
    SpriteInstance {
        position: position.to_array(),
        size: part.to_array(),
        uv_min: (Vec2::from(whole.uv_min) + uv_size * min).to_array(),
        uv_size: (uv_size * extent).to_array(),
        ..whole
    }
}

/// `span` of a quad turned over left to right.
fn mirrored((min, max): KeptSpan) -> KeptSpan {
    ([1.0 - max[0], min[1]], [1.0 - min[0], max[1]])
}

/// The instance that draws `asset` over `size` from its top-left
/// `position`, turned by `rotation` about its centre, tinted `color`, at
/// `z_norm` (redo 7.9): the asset's UVs, as the default extract writes
/// them, for a game's own extract. A sprite packed by its drawn box draws
/// the part of that quad its cell holds. `position` is a view point: under
/// the isometric view, [`Orientation::to_view`] of a ground point.
#[must_use]
pub fn sprite_instance(
    asset: &SpriteAsset,
    position: Vec2,
    size: Vec2,
    rotation: f32,
    color: [u8; 4],
    z_norm: f32,
) -> SpriteInstance {
    let whole = SpriteInstance {
        position: position.to_array(),
        size: size.to_array(),
        rotation,
        color,
        uv_min: asset.uv.min,
        uv_size: [
            asset.uv.max[0] - asset.uv.min[0],
            asset.uv.max[1] - asset.uv.min[1],
        ],
        z_norm,
        _pad: 0.0,
    };
    match asset.kept_span() {
        Some(span) => kept_part(whole, span),
        None => whole,
    }
}

/// Sprite batches built an instance at a time, for a game's own extract
/// (redo 7.9): an instance joins the last batch when it draws alike, on the
/// same page, filter and lighting, and opens one otherwise, so the batches
/// draw in push order.
#[derive(Default)]
pub struct Batches {
    batches: Vec<SpriteBatch>,
}

impl Batches {
    /// No batches yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Pushes `instance`, drawn from `asset`'s page with its filter and
    /// lighting; its position is a view point, as [`sprite_instance`]'s.
    pub fn push(&mut self, asset: &SpriteAsset, instance: SpriteInstance) {
        let lit = asset.lit_atlas.is_some();
        match self.batches.last_mut() {
            Some(batch)
                if batch.texture == asset.atlas
                    && batch.filter == asset.filter
                    && batch.lit == lit =>
            {
                batch.instances.push(instance);
            }
            _ => {
                let mut batch = SpriteBatch::new(asset.atlas, asset.filter);
                batch.lit = lit;
                batch.instances.push(instance);
                self.batches.push(batch);
            }
        }
    }

    /// The batches, in push order.
    #[must_use]
    pub fn into_batches(self) -> Vec<SpriteBatch> {
        self.batches
    }
}

/// Most tiles one [`beam`] lays.
const BEAM_TILES: usize = 1 << 16;

/// Lays `asset` along the segment from `from` to `to`, `width` across (redo
/// 7.9): tiles of the sprite's own aspect at that width, turned along the
/// segment, their pattern moved `offset` world pixels toward `to`, so a
/// growing offset scrolls it; the tiles at the ends are cut short by their
/// UVs where the segment ends. A sprite packed by its drawn box lays the
/// part of each tile its cell holds. A segment or width of 0 lays nothing. The
/// ends are view points: under the isometric view, [`Orientation::to_view`]
/// of ground points.
#[allow(clippy::too_many_arguments)] // a beam's own description
pub fn beam(
    batches: &mut Batches,
    asset: &SpriteAsset,
    from: Vec2,
    to: Vec2,
    width: f32,
    offset: f32,
    color: [u8; 4],
    z_norm: f32,
) {
    let along = to - from;
    let length = along.length();
    if !(length > 0.0 && width > 0.0 && asset.width > 0 && asset.height > 0 && offset.is_finite()) {
        return;
    }
    let direction = along / length;
    let rotation = direction.y.atan2(direction.x);
    let tile = asset.width as f32 * width / asset.height as f32;
    let uv_min = Vec2::from(asset.uv.min);
    let uv_size = Vec2::from(asset.uv.max) - uv_min;
    let kept = asset.kept_span();
    let mut start = offset.rem_euclid(tile);
    if start > 0.0 {
        start -= tile;
    }
    for _ in 0..BEAM_TILES {
        if start >= length {
            break;
        }
        let (mut near, mut far) = (start.max(0.0), (start + tile).min(length));
        if let Some((min, max)) = kept {
            // What the segment's ends and the kept box both leave of it.
            near = near.max(start + min[0] * tile);
            far = far.min(start + max[0] * tile);
            if near >= far {
                start += tile;
                continue;
            }
        }
        let (u0, u1) = ((near - start) / tile, (far - start) / tile);
        let centre = from + direction * (near + far) * 0.5;
        let size = Vec2::new(far - near, width);
        let mut quad = SpriteInstance {
            position: (centre - size * 0.5).to_array(),
            size: size.to_array(),
            rotation,
            color,
            uv_min: [uv_min.x + u0 * uv_size.x, uv_min.y],
            uv_size: [(u1 - u0) * uv_size.x, uv_size.y],
            z_norm,
            _pad: 0.0,
        };
        if let Some((min, max)) = kept {
            quad = kept_part(quad, ([0.0, min[1]], [1.0, max[1]]));
        }
        batches.push(asset, quad);
        start += tile;
    }
}

/// The world-space box render shows: the camera's visible box at
/// [`render_viewport`]. `None`, which culls nothing, without a camera or a
/// size.
fn view_bounds(world: &World) -> Option<(Vec2, Vec2)> {
    let camera = world.get_resource::<CameraState>()?;
    let (width, height) = render_viewport(world)?;
    Some(camera.visible_world_aabb(width as f32, height as f32))
}

/// Where an anchored sprite's quad starts from its entity's position (redo
/// 7.9): `R(c − a) − (c − a) − a`, `a` the anchor scaled with the sprite and
/// `c` the quad's centre. The anchor lands on the position, and the shader's
/// turn about the centre turns the quad about the anchor.
#[inline]
pub(crate) fn anchor_offset(anchor: [f32; 2], scale: Vec2, size: Vec2, rotation: f32) -> Vec2 {
    let anchor = Vec2::from(anchor) * scale;
    let arm = size * 0.5 - anchor;
    let turned = if rotation == 0.0 {
        arm
    } else {
        Vec2::from_angle(rotation).rotate(arm)
    };
    turned - arm - anchor
}

/// Whether a quad at top-left `position` with `size` (either sign) lies wholly
/// outside `view`. A rotated quad turns about its centre, so its bound is the
/// square of half-side `(|w| + |h|) / 2` there, which covers every angle. A
/// quad that touches the view is inside. Both bounds are computed and one is
/// selected: turned and unturned sprites mix within an archetype, and a branch
/// on the angle mispredicts.
#[inline]
fn outside_view(position: Vec2, size: Vec2, rotation: f32, (min, max): (Vec2, Vec2)) -> bool {
    let far = position + size;
    let centre = position + size * 0.5;
    let half = Vec2::splat(size.abs().element_sum() * 0.5);
    let turned = BVec2::splat(rotation != 0.0);
    let lo = Vec2::select(turned, centre - half, position.min(far));
    let hi = Vec2::select(turned, centre + half, position.max(far));
    (hi.cmplt(min) | lo.cmpgt(max)).any()
}

/// Pass 1's running state across archetypes.
struct Pass1 {
    last_class: Option<(BatchKey, u32)>,
    last_order: u64,
    in_painter_order: bool,
    set_bits: u64,
    common_bits: u64,
    culled: usize,
}

/// The batch class of a sprite of `asset` drawn with `material` and
/// `block`, whose hash comes with it, lit or not: the last one again, one the
/// frame has, or a new one.
fn class_for(
    last: &mut Option<(BatchKey, u32)>,
    (classes, class_of): (&mut Vec<BatchClass>, &mut HashMap<BatchKey, u32>),
    asset: &SpriteAsset,
    material: Option<MaterialAssetId>,
    (block, hash): (Option<&UniformOverrideBlock>, Option<u64>),
    lit: bool,
) -> u32 {
    let key: BatchKey = (asset.atlas.0, asset.filter, material, hash, lit);
    match *last {
        Some((last_key, class)) if last_key == key => class,
        _ => {
            let class = *class_of.entry(key).or_insert_with(|| {
                classes.push(BatchClass {
                    texture: asset.atlas,
                    filter: asset.filter,
                    material_id: material,
                    uniform_overrides: block.copied(),
                    lit,
                    run: 0,
                    batch: 0,
                });
                (classes.len() - 1) as u32
            });
            *last = Some((key, class));
            class
        }
    }
}

/// The grid a stack's pictures lie on: the texels of its entity's frame,
/// where the frame's quad is drawn.
struct StackGrid {
    /// The first texel's top-left, in view pixels.
    origin: Vec2,
    /// A texel's size there: the entity's scale.
    texel: Vec2,
    /// The frame's size in texels.
    frame: Vec2,
    rotation: f32,
    flip: bool,
}

/// How far up and left of its quad's corner a stack lies, in texels. On the
/// corner itself a pixel's centre can fall on a texel's edge, where two
/// pictures that meet there may each leave the pixel to the other; so far
/// off it none does, at any scale a game draws its texels at.
const STACK_LEAN: f32 = 1.0 / 64.0;

impl StackGrid {
    /// The grid of `asset`'s frame, its quad's corner drawn at `corner`.
    fn new(corner: Vec2, asset: &SpriteAsset, transform: &Transform, flip: bool) -> Self {
        Self {
            origin: corner - transform.scale.abs() * STACK_LEAN,
            texel: transform.scale,
            frame: Vec2::new(asset.width as f32, asset.height as f32),
            rotation: transform.rotation,
            flip,
        }
    }

    /// The instance that draws `picture` with its top-left `at` texels from
    /// the frame's: a quad over the texels its cell holds, its UVs at their
    /// edges, so each covers its texel of the grid whole. A flip turns it
    /// over inside the frame, and a turn turns it about the frame's centre.
    fn lay(&self, picture: &SpriteAsset, at: [i32; 2], color: [u8; 4]) -> SpriteInstance {
        let whole = [0, 0, picture.width, picture.height];
        let [left, top, width, height] = picture.kept.unwrap_or(whole);
        // The registered UVs end on the outer texels' centres.
        let edges = |axis: usize, start: u32, len: u32, texels: u32| {
            let (min, max) = (picture.uv.min[axis], picture.uv.max[axis]);
            if texels < 2 {
                return (min, 0.0);
            }
            let texel = (max - min) / (texels - 1) as f32;
            (min + (start as f32 - 0.5) * texel, len as f32 * texel)
        };
        let (mut u, mut across) = edges(0, left, width, picture.width);
        let (v, down) = edges(1, top, height, picture.height);
        let extent = Vec2::new(width as f32, height as f32);
        let mut from = Vec2::new(at[0] as f32 + left as f32, at[1] as f32 + top as f32);
        if self.flip {
            from.x = self.frame.x - from.x - extent.x;
            (u, across) = (u + across, -across);
        }
        let size = self.texel * extent;
        let mut position = self.origin + self.texel * from;
        if self.rotation != 0.0 {
            let arm = self.texel * (from + (extent - self.frame) * 0.5);
            let centre = self.origin + self.texel * self.frame * 0.5;
            position = centre + Vec2::from_angle(self.rotation).rotate(arm) - size * 0.5;
        }
        SpriteInstance {
            position: position.to_array(),
            size: size.to_array(),
            rotation: self.rotation,
            color,
            uv_min: [u, v],
            uv_size: [across, down],
            z_norm: 0.0,
            _pad: 0.0,
        }
    }
}

/// `a` times `b`, a channel at a time, 255 being one.
fn tinted(a: [u8; 4], b: [u8; 4]) -> [u8; 4] {
    std::array::from_fn(|n| ((u32::from(a[n]) * u32::from(b[n]) + 127) / 255) as u8)
}

/// The buffers pass 1 writes.
struct Pass1Out<'a> {
    keys: &'a mut Vec<SortKey>,
    records: &'a mut Vec<SpriteInstance>,
    classes: &'a mut Vec<BatchClass>,
    class_of: &'a mut HashMap<BatchKey, u32>,
    warnings: &'a mut SpriteWarnings,
}

/// What a sprite ID and material resolve to in one archetype, kept while the
/// next row names the same pair.
#[derive(Clone, Copy)]
struct Resolved {
    id: SpriteAssetId,
    material: Option<MaterialAssetId>,
    class: u32,
    /// Whether the stock pipelines draw it, so the view culls it.
    culls: bool,
    base: Vec2,
    anchor: Option<[f32; 2]>,
    uv_min: [f32; 2],
    uv_size: [f32; 2],
    /// The part of its quad its cell holds, for a cut sprite.
    kept: Option<KeptSpan>,
}

/// Pass 1 over an archetype with no override block and no flip: the general
/// loop's keys and instances, row for row. Without `KEYED` it writes a key
/// for a culled sprite alone, holding the record count at its place.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn plain_rows<const KEYED: bool, P: Fn(usize, &Transform) -> Vec2>(
    st: &mut Pass1,
    out: &mut Pass1Out<'_>,
    assets: &AssetRegistry,
    (view, camera): (Option<(Vec2, Vec2)>, &CameraState),
    unlit: bool,
    last_total: usize,
    (entities, transforms, sprites, visibilities): (
        &[Entity],
        &[Transform],
        &[Sprite],
        &[Visibility],
    ),
    place: P,
) {
    let mut last_class = st.last_class;
    let mut last_order = st.last_order;
    let mut in_painter_order = st.in_painter_order;
    let (mut set_bits, mut common_bits) = (st.set_bits, st.common_bits);
    let mut culled = st.culled;
    let mut memo: Option<Resolved> = None;
    let rows = entities
        .iter()
        .zip(transforms)
        .zip(sprites)
        .zip(visibilities)
        .enumerate();
    for (row, (((&e, t), s), v)) in rows {
        if !v.visible {
            continue;
        }
        let resolved = match memo {
            Some(kept) if kept.id == s.asset_id && kept.material == s.material_id => kept,
            _ => {
                let Some(asset) = assets.sprite(s.asset_id) else {
                    warn_once(out.warnings, assets, s.asset_id, SpriteWarning::NoAsset);
                    continue;
                };
                let lit = asset.lit_atlas.is_some() && !unlit;
                let effective_material = if lit { None } else { s.material_id };
                if lit && s.material_id.is_some() {
                    let warning = SpriteWarning::LitMaterial(s.material_id);
                    warn_once(out.warnings, assets, s.asset_id, warning);
                }
                let key: BatchKey = (asset.atlas.0, asset.filter, effective_material, None, lit);
                let class = match last_class {
                    Some((last_key, class)) if last_key == key => class,
                    _ => {
                        let classes = &mut *out.classes;
                        let class = *out.class_of.entry(key).or_insert_with(|| {
                            classes.push(BatchClass {
                                texture: asset.atlas,
                                filter: asset.filter,
                                material_id: effective_material,
                                uniform_overrides: None,
                                lit,
                                run: 0,
                                batch: 0,
                            });
                            (classes.len() - 1) as u32
                        });
                        last_class = Some((key, class));
                        class
                    }
                };
                let kept = Resolved {
                    id: s.asset_id,
                    material: s.material_id,
                    class,
                    culls: effective_material.is_none(),
                    base: Vec2::new(asset.width as f32, asset.height as f32),
                    anchor: asset.anchor,
                    uv_min: asset.uv.min,
                    uv_size: [
                        asset.uv.max[0] - asset.uv.min[0],
                        asset.uv.max[1] - asset.uv.min[1],
                    ],
                    kept: asset.kept_span(),
                };
                memo = Some(kept);
                kept
            }
        };
        let mut position = place(row, t);
        let size = resolved.base * t.scale;
        if let Some(anchor) = resolved.anchor {
            position += anchor_offset(anchor, t.scale, size, t.rotation);
        }
        // On whole screen pixels under `render.pixel_snap`, before the
        // shader's turn.
        let (position, size) = camera.snap_rect(position, size);
        let order = painter_order(s.z_order, e.id());
        in_painter_order &= order >= last_order;
        last_order = order;
        set_bits |= order;
        common_bits &= order;
        // The sprite's place among those counted so far, culled or kept.
        let index = if KEYED {
            out.keys.len()
        } else {
            out.records.len() + culled
        };
        if resolved.culls && view.is_some_and(|view| outside_view(position, size, t.rotation, view))
        {
            culled += 1;
            out.keys.push(SortKey {
                order,
                record: if KEYED {
                    CULLED
                } else {
                    out.records.len() as u32
                },
                class: resolved.class,
            });
            continue;
        }
        if KEYED {
            out.keys.push(SortKey {
                order,
                record: out.records.len() as u32,
                class: resolved.class,
            });
        }
        out.records.push(SpriteInstance {
            position: [position.x, position.y],
            size: [size.x, size.y],
            rotation: t.rotation,
            color: s.color,
            uv_min: resolved.uv_min,
            uv_size: resolved.uv_size,
            z_norm: z_norm(last_total, index),
            _pad: 0.0,
        });
        if let Some(span) = resolved.kept
            && let Some(whole) = out.records.last_mut()
        {
            *whole = kept_part(*whole, span);
        }
    }
    st.last_class = last_class;
    st.last_order = last_order;
    st.in_painter_order = in_painter_order;
    st.set_bits = set_bits;
    st.common_bits = common_bits;
    st.culled = culled;
}

fn extract_into(
    world: &World,
    assets: &AssetRegistry,
    view: Option<(Vec2, Vec2)>,
    buffers: &mut ExtractBuffers,
    raised: &mut [RaisedLayer],
) -> Vec<SpriteBatch> {
    #[cfg(test)]
    let (plain_loop, keyed_only) = (!buffers.general_only, buffers.keyed_only);
    #[cfg(not(test))]
    let (plain_loop, keyed_only) = (true, false);
    // Under the isometric view (redo 8.12) sprites draw at their view points
    // and pass 2 merges batches that draw alike.
    let iso = Orientation::of(world).is_isometric();
    #[cfg(test)]
    let merge = iso && !buffers.unmerged;
    #[cfg(not(test))]
    let merge = iso;
    let ExtractBuffers {
        keys,
        keys_swap,
        records,
        classes,
        class_of,
        stacks,
        pictures,
        sprite_batch_lens,
        pool,
        batch_list,
        warnings,
        last_total: kept_total,
        one_batch,
        keyed_hold,
        #[cfg(test)]
        restarts,
        #[cfg(test)]
        keyless_frames,
        ..
    } = buffers;
    let camera = world
        .get_resource::<CameraState>()
        .copied()
        .unwrap_or_default();
    let camera_position = camera.position;
    // The floors' view, one resource lookup without a table (redo 8.13).
    let floors = FloorView::of(world);
    let floors = floors.as_ref();
    let ground_hides = floors.is_some_and(|floors| floors.may_hide(0));

    // Pass 1: an instance per visible sprite with a resolved asset that
    // culling keeps, in query order, and a key per such sprite, kept or
    // culled. The vectors keep their capacity across frames; when the last
    // frame's records left as a batch, the pool hands that vector back.
    let last_total = *kept_total;
    if records.capacity() == 0 {
        *records = pool.take(last_total);
    }
    // The frame after a one-batch frame starts keyless: only pass 2, the sort
    // and a count change read a kept sprite's key, and a frame that stays one
    // batch runs none of the first two. A keyless pass writes a key for a
    // culled sprite alone, and gives way to a keyed one, from the first
    // archetype, after the archetype that breaks the one batch.
    // A stack has a key of its own kind, so a world with the component
    // starts keyed too.
    let any_stack = world.has_any::<SpriteLayers>();
    let mut keyed = keyed_only || !*one_batch || *keyed_hold > 0 || !raised.is_empty() || any_stack;
    *keyed_hold = keyed_hold.saturating_sub(1);
    let st = loop {
        keys.clear();
        records.clear();
        classes.clear();
        class_of.clear();
        stacks.clear();
        pictures.clear();
        let mut st = Pass1 {
            last_class: None,
            last_order: 0,
            in_painter_order: true,
            set_bits: 0,
            common_bits: u64::MAX,
            culled: 0,
        };
        let mut one_batch_so_far = true;
        // The slice form: each archetype's rows as its columns' slices. An
        // archetype with no override block and no flip, the common one,
        // takes the plain loop, which keeps what a sprite ID and material
        // resolve to while the pair repeats; the rest take the general one.
        let archetypes = world.query_slices::<(
            Entity,
            &Transform,
            &Sprite,
            &Visibility,
            Option<&UniformOverrideBlock>,
            Option<&ParallaxLayer>,
        )>();
        for (_, columns) in archetypes {
            let (entities, transforms, sprites, visibilities, override_blocks, parallaxes) =
                columns;
            let first = entities.first();
            let flips = first.is_some_and(|&e| world.has::<SpriteFlip>(e));
            let unlit = first.is_some_and(|&e| world.has::<Unlit>(e));
            let lifts = first.is_some_and(|&e| world.has::<DrawHeight>(e));
            let floored = floors.is_some() && first.is_some_and(|&e| world.has::<Floor>(e));
            let layered = any_stack && first.is_some_and(|&e| world.has::<SpriteLayers>(e));
            if keyed {
                keys.reserve(entities.len());
            }
            if plain_loop
                && override_blocks.is_none()
                && !flips
                && !lifts
                && !floored
                && !ground_hides
                && !layered
            {
                let mut out = Pass1Out {
                    keys,
                    records,
                    classes,
                    class_of,
                    warnings,
                };
                let columns = (entities, transforms, sprites, visibilities);
                // Eight loops: keyed or not, with a parallax column or none,
                // in the plain view or the isometric one.
                macro_rules! rows {
                    ($keyed:literal, $place:expr) => {
                        plain_rows::<$keyed, _>(
                            &mut st,
                            &mut out,
                            assets,
                            (view, &camera),
                            unlit,
                            last_total,
                            columns,
                            $place,
                        )
                    };
                }
                const ISO: Orientation = Orientation::Isometric;
                match (keyed, parallaxes, iso) {
                    (true, None, false) => rows!(true, |_, t| t.position),
                    (false, None, false) => rows!(false, |_, t| t.position),
                    (true, Some(layers), false) => rows!(true, |row, t| {
                        parallax_world_position(
                            t.position,
                            layers[row].scroll_factor,
                            camera_position,
                        )
                    }),
                    (false, Some(layers), false) => rows!(false, |row, t| {
                        parallax_world_position(
                            t.position,
                            layers[row].scroll_factor,
                            camera_position,
                        )
                    }),
                    (true, None, true) => rows!(true, |_, t| ISO.to_view(t.position)),
                    (false, None, true) => rows!(false, |_, t| ISO.to_view(t.position)),
                    (true, Some(layers), true) => rows!(true, |row, t| {
                        parallax_world_position(
                            ISO.to_view(t.position),
                            layers[row].scroll_factor,
                            camera_position,
                        )
                    }),
                    (false, Some(layers), true) => rows!(false, |row, t| {
                        parallax_world_position(
                            ISO.to_view(t.position),
                            layers[row].scroll_factor,
                            camera_position,
                        )
                    }),
                }
            } else {
                let rows = entities
                    .iter()
                    .zip(transforms)
                    .zip(sprites)
                    .zip(visibilities)
                    .zip(OptionalColumn(override_blocks.map(<[_]>::iter)))
                    .zip(OptionalColumn(parallaxes.map(<[_]>::iter)));
                rows.for_each(|(((((&e, t), s), v), override_block), parallax)| {
                    if !v.visible {
                        return;
                    }
                    let Some(asset) = assets.sprite(s.asset_id) else {
                        warn_once(warnings, assets, s.asset_id, SpriteWarning::NoAsset);
                        return;
                    };

                    // The pictures it draws in place of its own.
                    let layers = if layered {
                        world
                            .get::<SpriteLayers>(e)
                            .map_or(&[][..], |layers| &layers.0)
                    } else {
                        &[]
                    };

                    let override_hash = override_block.map(override_key);
                    // M29: lit wins over material when both are present. The collision
                    // is intentionally a non-goal in M29 (`D-061`); warn once per
                    // sprite ID so debug logs surface the conflict rather than
                    // silently dropping the material. An unlit sprite draws on the
                    // stock pipeline, maps or not.
                    let lit = asset.lit_atlas.is_some() && !unlit;
                    let effective_material = if lit { None } else { s.material_id };
                    let class = if layers.is_empty() {
                        if lit && s.material_id.is_some() {
                            let warning = SpriteWarning::LitMaterial(s.material_id);
                            warn_once(warnings, assets, s.asset_id, warning);
                        }
                        class_for(
                            &mut st.last_class,
                            (&mut *classes, &mut *class_of),
                            asset,
                            effective_material,
                            (override_block, override_hash),
                            lit,
                        )
                    } else {
                        STACKED
                    };

                    // The drawn point: the view's, shifted by a parallax layer
                    // and lifted by a `DrawHeight` (redo 8.12).
                    let point = if iso {
                        Orientation::Isometric.to_view(t.position)
                    } else {
                        t.position
                    };
                    let mut position = match parallax {
                        Some(layer) => {
                            parallax_world_position(point, layer.scroll_factor, camera_position)
                        }
                        None => point,
                    };
                    if lifts && let Some(height) = world.get::<DrawHeight>(e) {
                        position.y -= height.0;
                    }
                    // Its floor's lift, band and hiding (redo 8.13).
                    let floor = if floored {
                        world.get::<Floor>(e).map_or(0, |floor| floor.0)
                    } else {
                        0
                    };
                    let mut hidden = false;
                    if let Some(floors) = floors {
                        position.y -= floors.lift(floor);
                        hidden = floors.hidden(floor, t.position);
                    }
                    let size = Vec2::new(
                        asset.width as f32 * t.scale.x,
                        asset.height as f32 * t.scale.y,
                    );
                    let flip = flips && world.get::<SpriteFlip>(e).is_some_and(|flip| flip.0);
                    if let Some(anchor) = asset.anchor {
                        // A flipped sprite mirrors about its anchor: the mirrored
                        // image's anchor lands on the entity.
                        let anchor = if flip {
                            [asset.width as f32 - anchor[0], anchor[1]]
                        } else {
                            anchor
                        };
                        position += anchor_offset(anchor, t.scale, size, t.rotation);
                    }
                    // On whole screen pixels under `render.pixel_snap`,
                    // after the lifts, the flip and the anchor and before
                    // the shader's turn.
                    let (position, size) = camera.snap_rect(position, size);
                    let order = painter_order(band(s.z_order, floor), e.id());
                    st.in_painter_order &= order >= st.last_order;
                    st.last_order = order;
                    st.set_bits |= order;
                    st.common_bits &= order;
                    if class == STACKED {
                        // One key, in view or not, and the pictures that are.
                        let first = pictures.len() as u32;
                        let grid = StackGrid::new(position, asset, t, flip);
                        for layer in layers.iter().filter(|_| !hidden) {
                            let Some(picture) = assets.sprite(layer.sprite) else {
                                warn_once(warnings, assets, layer.sprite, SpriteWarning::NoAsset);
                                continue;
                            };
                            // As a sprite of its own would, but that one lit
                            // under a material warns of nothing: a flash sets
                            // one on the whole stack.
                            let lit = picture.lit_atlas.is_some() && !unlit;
                            let material = if lit { None } else { s.material_id };
                            let instance =
                                grid.lay(picture, layer.at, tinted(layer.color, s.color));
                            let (at, size) = (instance.position.into(), instance.size.into());
                            if material.is_none()
                                && view.is_some_and(|view| outside_view(at, size, t.rotation, view))
                            {
                                continue;
                            }
                            let class = class_for(
                                &mut st.last_class,
                                (&mut *classes, &mut *class_of),
                                picture,
                                material,
                                (override_block, override_hash),
                                lit,
                            );
                            pictures.push((instance, class));
                        }
                        keys.push(SortKey {
                            order,
                            record: stacks.len() as u32,
                            class,
                        });
                        stacks.push(Stack {
                            first,
                            count: pictures.len() as u32 - first,
                        });
                        return;
                    }
                    let index = if keyed {
                        keys.len()
                    } else {
                        records.len() + st.culled
                    };
                    if hidden
                        || (effective_material.is_none()
                            && view
                                .is_some_and(|view| outside_view(position, size, t.rotation, view)))
                    {
                        st.culled += 1;
                        keys.push(SortKey {
                            order,
                            record: if keyed { CULLED } else { records.len() as u32 },
                            class,
                        });
                        return;
                    }
                    if keyed {
                        keys.push(SortKey {
                            order,
                            record: records.len() as u32,
                            class,
                        });
                    }
                    let mut uv_min = asset.uv.min;
                    let mut uv_size = [
                        asset.uv.max[0] - asset.uv.min[0],
                        asset.uv.max[1] - asset.uv.min[1],
                    ];
                    if flip {
                        // A negative width samples right to left.
                        uv_min[0] = asset.uv.max[0];
                        uv_size[0] = -uv_size[0];
                    }
                    records.push(SpriteInstance {
                        position: [position.x, position.y],
                        size: [size.x, size.y],
                        rotation: t.rotation,
                        color: s.color,
                        uv_min,
                        uv_size,
                        // Right for the single-batch case below when the count
                        // repeats last frame's; rewritten otherwise.
                        z_norm: z_norm(last_total, index),
                        _pad: 0.0,
                    });
                    if let Some(span) = asset.kept_span()
                        && let Some(whole) = records.last_mut()
                    {
                        *whole = kept_part(*whole, if flip { mirrored(span) } else { span });
                    }
                });
            }
            // Keyless so far, the frame must still be the one batch the
            // single-batch path below takes: in painter order, one class,
            // one `z_order`.
            if !keyed
                && (!st.in_painter_order
                    || classes.len() > 1
                    || (!classes.is_empty() && (st.set_bits ^ st.common_bits) >> 32 != 0))
            {
                one_batch_so_far = false;
                break;
            }
        }
        if one_batch_so_far {
            break st;
        }
        keyed = true;
        *keyed_hold = KEYED_HOLD;
        #[cfg(test)]
        {
            *restarts += 1;
        }
    };
    let Pass1 {
        in_painter_order,
        set_bits,
        common_bits,
        culled,
        ..
    } = st;

    // Bits of the order that differ between sprites. The orders are distinct,
    // so any correct sort gives the one painter order a stable sort by
    // `(z_order, entity id)` gave.
    let varying_bits = set_bits ^ common_bits;
    if !in_painter_order {
        sort_keys(keys, keys_swap, varying_bits);
    }

    // A keyless pass wrote a key for each culled sprite alone, and ended
    // only as the one batch.
    let total = if keyed {
        keys.len()
    } else {
        records.len() + culled
    };
    let single = total > 0
        && (!keyed
            || (in_painter_order
                && classes.len() == 1
                && varying_bits >> 32 == 0
                && raised.is_empty()
                && stacks.is_empty()));
    *kept_total = total;
    *one_batch = single;
    #[cfg(test)]
    {
        *keyless_frames += u32::from(!keyed);
    }
    let mut out = std::mem::take(batch_list);
    if single {
        // One class in one z-run, already in painter order: the records are
        // the batch's instances, and their `z_norm` stands when pass 1
        // assumed the right count. The keys are in query order, so a kept
        // key's record sits at its slot.
        let mut instances = std::mem::take(records);
        if total != last_total && keyed {
            for (idx_in_order, key) in keys.iter().enumerate() {
                if key.record != CULLED {
                    instances[key.record as usize].z_norm = z_norm(total, idx_in_order);
                }
            }
        } else if total != last_total {
            // Keyless, an instance's place is its slot plus the culled
            // sprites before it, each of which left the record count at its
            // place.
            let mut culls = keys.iter().map(|key| key.record as usize).peekable();
            let mut culled_before = 0;
            for (slot, instance) in instances.iter_mut().enumerate() {
                while culls.next_if(|&at| at <= slot).is_some() {
                    culled_before += 1;
                }
                instance.z_norm = z_norm(total, slot + culled_before);
            }
        }
        if instances.is_empty() {
            *records = instances;
        } else {
            let class = &classes[0];
            out.push(SpriteBatch {
                texture: class.texture,
                filter: class.filter,
                instances,
                material_id: class.material_id,
                uniform_overrides: class.uniform_overrides,
                lit: class.lit,
                solid: false,
                clip: None,
            });
        }
    } else {
        // Pass 2: batch by effective material state inside each z-run. A
        // class opens a new batch in every z-run it appears in, at its first
        // sprite, culled or not; a span of sprites sharing z and class goes in
        // at once. A batch takes its instance vector at its first kept sprite.
        // A raised layer goes in before the first z-run at or above its `z`,
        // one place of `places` in the depth order.
        let places = total + raised.len();
        let mut layers_placed = 0;
        let mut run = 0u32;
        let mut run_z: Option<u32> = None;
        let mut start = 0;
        while start < total {
            let first = keys[start];
            let z = (first.order >> 32) as u32;
            let same_span =
                |key: &&SortKey| key.class == first.class && (key.order >> 32) as u32 == z;
            // Culled keys of the span, counted only on frames that cull.
            let mut span_culled = 0;
            let end = start
                + if culled == 0 {
                    keys[start..].iter().take_while(same_span).count()
                } else {
                    keys[start..]
                        .iter()
                        .take_while(same_span)
                        .inspect(|key| span_culled += usize::from(key.record == CULLED))
                        .count()
                };
            if run_z != Some(z) {
                run_z = Some(z);
                run += 1;
                while let Some((layer_z, layer)) = raised.get_mut(layers_placed)
                    && raised_order(*layer_z) <= z
                {
                    place_layer(
                        &mut out,
                        layer,
                        z_norm(places, start + layers_placed),
                        merge,
                        pool,
                    );
                    layers_placed += 1;
                }
            }
            if first.class == STACKED {
                for (offset, key) in keys[start..end].iter().enumerate() {
                    let stack = stacks[key.record as usize];
                    let z_norm = z_norm(places, start + layers_placed + offset);
                    for &(picture, class) in
                        &pictures[stack.first as usize..][..stack.count as usize]
                    {
                        // In the last batch or a new one, never one before.
                        let opened = classes[class as usize].open();
                        if !(out.last()).is_some_and(|last| draws_alike(last, &opened)) {
                            out.push(opened);
                        }
                        let batch = out.len() - 1;
                        let SpriteBatch {
                            instances, solid, ..
                        } = &mut out[batch];
                        *solid = false;
                        if instances.capacity() == 0 {
                            let len = sprite_batch_lens.get(batch).map_or(0, |&len| len as usize);
                            *instances = pool.take(len);
                        }
                        instances.push(SpriteInstance { z_norm, ..picture });
                    }
                }
                // What follows in this order draws over them: its batches
                // open anew.
                run += 1;
                start = end;
                continue;
            }
            let class = &mut classes[first.class as usize];
            if class.run != run {
                class.run = run;
                let opened = class.open();
                // Merging, the run goes on in the batch before it when that
                // batch draws alike.
                if merge
                    && let Some(last) = out.last_mut()
                    && draws_alike(last, &opened)
                {
                    class.batch = (out.len() - 1) as u32;
                } else {
                    class.batch = out.len() as u32;
                    out.push(opened);
                }
            }
            let batch = class.batch as usize;
            let span = &keys[start..end];
            if span_culled < span.len() {
                if merge {
                    // A sprite's batch is never solid, nor one it went on in.
                    out[batch].solid = false;
                }
                let instances = &mut out[batch].instances;
                if instances.capacity() == 0 {
                    let len = sprite_batch_lens.get(batch).map_or(0, |&len| len as usize);
                    *instances = pool.take(len);
                }
                let first_place = start + layers_placed;
                let gather = |(offset, key): (usize, &SortKey)| {
                    let mut instance = records[key.record as usize];
                    instance.z_norm = z_norm(places, first_place + offset);
                    instance
                };
                if span_culled == 0 {
                    instances.extend(span.iter().enumerate().map(gather));
                } else {
                    instances.extend(
                        span.iter()
                            .enumerate()
                            .filter(|(_, key)| key.record != CULLED)
                            .map(gather),
                    );
                }
            }
            start = end;
        }
        while let Some((_, layer)) = raised.get_mut(layers_placed) {
            place_layer(
                &mut out,
                layer,
                z_norm(places, total + layers_placed),
                merge,
                pool,
            );
            layers_placed += 1;
        }
        if culled > 0 {
            out.retain(|batch| !batch.instances.is_empty());
        }
    }

    sprite_batch_lens.clear();
    sprite_batch_lens.extend(out.iter().map(|batch| batch.instances.len() as u32));
    out
}

/// Below this many keys a comparison sort beats the radix passes.
const RADIX_SORT_MIN: usize = 1024;

/// What the radix passes read of `keys`' orders: a bias they take off every
/// order first, and the bits two of the biased orders can differ in. An
/// order's z half sits on either side of the sign bit's flip
/// ([`painter_order`]), so a z of −20 to 15 differs in all four of its
/// bytes; less the lowest z half among the keys, the orders keep their
/// order and that half spans as few bytes as the z's range, one here. The
/// entity half keeps `varying_bits`' word.
fn radix_plan(keys: &[SortKey], varying_bits: u64) -> (u64, u64) {
    let (low, high) = keys.iter().fold((u32::MAX, 0), |(low, high), key| {
        let z = (key.order >> 32) as u32;
        (low.min(z), high.max(z))
    });
    let span = high.saturating_sub(low);
    let z_bits = if span == 0 {
        0
    } else {
        u32::MAX >> span.leading_zeros()
    };
    (
        u64::from(low.min(high)) << 32,
        (u64::from(z_bits) << 32) | (varying_bits & u64::from(u32::MAX)),
    )
}

/// Sorts `keys` by `order`. Large inputs take a least-significant-digit radix
/// sort over the bytes [`radix_plan`] names, whose cost does not depend on
/// how shuffled the keys arrive.
fn sort_keys(keys: &mut Vec<SortKey>, swap: &mut Vec<SortKey>, varying_bits: u64) {
    if keys.len() < RADIX_SORT_MIN {
        keys.sort_unstable_by_key(|key| key.order);
        return;
    }
    let (bias, varying_bits) = radix_plan(keys, varying_bits);
    // Every pass overwrites all of `swap`, so its old content can stay.
    swap.resize(
        keys.len(),
        SortKey {
            order: 0,
            record: 0,
            class: 0,
        },
    );
    for shift in (0..u64::BITS).step_by(8) {
        // A byte no two orders differ in needs no pass.
        if (varying_bits >> shift) as u8 == 0 {
            continue;
        }
        let digit = |key: &SortKey| (((key.order - bias) >> shift) & 0xff) as usize;
        let mut starts = [0usize; 256];
        for key in keys.iter() {
            starts[digit(key)] += 1;
        }
        let mut next = 0;
        for start in &mut starts {
            let count = *start;
            *start = next;
            next += count;
        }
        for key in keys.iter() {
            let slot = &mut starts[digit(key)];
            swap[*slot] = *key;
            *slot += 1;
        }
        std::mem::swap(keys, swap);
    }
}

#[cfg(test)]
#[path = "tests/sprite_extract.rs"]
mod tests;
