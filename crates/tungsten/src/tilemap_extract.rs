//! Tilemap-to-sprite extraction; caller owns batch ordering. A render
//! layer's `LayerDraw` (redo 7.9) tints its tiles and, when unlit, draws a
//! lit tileset on the stock pipeline; the default sprite base draws a layer
//! with a `z` among the sprites, while these extracts keep every layer in
//! file order. A whole tile (S-178) draws at its sprite's own size from its
//! cell's bottom-left, and the view's cell range widens left and down by
//! the map's widest and tallest whole tile, so one whose cell is out of view
//! still draws its part in view.
//!
//! Under the isometric view (redo 8.12, `D-333`) a cell of side `c`, the
//! map's tile width, is the ground square from `origin + (col, row) × c`,
//! and every tile draws at its sprite's own size with its bottom centre on
//! the cell's bottom vertex, `to_view` of the square's far corner: a 2c × c
//! floor fills the cell's diamond and a taller block stands on it. A map
//! whose tiles are not square draws on its tile width, the first such map
//! warned about once. The
//! cells come from `ground_rect` of the view, widened by how far the
//! tallest and widest tile reach past a diamond, and each tile's drawn rect
//! is then culled against the view. Layers draw diagonal by diagonal, back
//! to front, a layer drawn whole opening a batch at each change of page. In
//! the default base a layer with a `z` stands: each diagonal
//! of it goes into `raised` on its own, at the layer's `z` plus the rounded
//! view height of its cells' ground centre, as `DepthSort` rounds an
//! actor's, so the sort draws each among the sprites.
//!
//! A tile of a layer with a `z` gives way before a [`ViewFocus`] under the
//! view: when its cell's centre draws lower on the screen than the focus's
//! point and its drawn rect meets the focus's box, it draws its `cut` tile
//! in its place, or without one its tint's alpha times the least `fade` of
//! the focuses it hides, its batch then not solid. The extract reads the
//! [`MAX_FOCUSES`] visible focuses nearest the view's centre a frame, each
//! where its sprite draws, and the map's cells stay as they are.

use glam::Vec2;
use tungsten_core::assets::{LayerKind, TextureHandle, TileIndex, TilemapData, TilemapRegistry};
use tungsten_core::{
    AssetRegistry, CameraState, DrawHeight, Entity, FilterMode, Orientation, ParallaxLayer,
    SpriteAsset, TilemapInstance, Transform, ViewFocus, Visibility, World, parallax_world_position,
};
use tungsten_render::{SpriteBatch, SpriteInstance};

use crate::sprite_extract::{ExtractScratch, InstancePool, render_viewport};

/// What a tile instance needs from its sprite asset.
#[derive(Clone, Copy)]
pub(crate) struct TileSprite {
    atlas: TextureHandle,
    filter: FilterMode,
    /// Whether the sprite has a lit atlas, which draws it on the lit
    /// pipeline (`D-061`).
    lit: bool,
    uv_min: [f32; 2],
    uv_size: [f32; 2],
    /// The sprite's own size in pixels, which a whole tile draws at.
    size: [f32; 2],
    /// Whether its quads draw only clear and opaque fragments
    /// (`SpriteAlpha::solid`), tint aside.
    solid: bool,
}

#[derive(Clone, Copy, Default)]
enum TileSlot {
    #[default]
    Unresolved,
    Missing,
    Found(TileSprite),
}

/// One tilemap's tileset during an extract call: an entry resolves against
/// the asset registry the first time a visible tile uses it, and never again.
#[derive(Default)]
pub(crate) struct TilesetCache {
    slots: Vec<TileSlot>,
}

impl TilesetCache {
    /// Starts a map whose tileset has `len` entries.
    fn begin(&mut self, len: usize) {
        self.slots.clear();
        self.slots.resize(len, TileSlot::Unresolved);
    }

    /// The sprite of tileset entry `tile`; `resolve` runs on its first use.
    /// `None` for an entry outside the tileset or without a registered sprite.
    #[inline]
    fn get<'a>(
        &mut self,
        tile: usize,
        resolve: impl FnOnce() -> Option<&'a SpriteAsset>,
    ) -> Option<TileSprite> {
        let slot = self.slots.get_mut(tile)?;
        if let TileSlot::Unresolved = slot {
            *slot = match resolve() {
                Some(asset) => TileSlot::Found(TileSprite {
                    atlas: asset.atlas,
                    filter: asset.filter,
                    lit: asset.lit_atlas.is_some(),
                    uv_min: asset.uv.min,
                    uv_size: [
                        asset.uv.max[0] - asset.uv.min[0],
                        asset.uv.max[1] - asset.uv.min[1],
                    ],
                    size: [asset.width as f32, asset.height as f32],
                    solid: asset.alpha.solid(asset.filter),
                }),
                None => TileSlot::Missing,
            };
        }
        match *slot {
            TileSlot::Found(sprite) => Some(sprite),
            TileSlot::Unresolved | TileSlot::Missing => None,
        }
    }
}

/// Extract visible render layers as sprite batches; collision layers skipped.
///
/// A layer yields one batch per atlas page and lighting, in the order its
/// visible tiles (row by row) first use each. A tile whose sprite has a lit
/// atlas draws in a lit batch, as a sprite does (`D-061`), unless its layer
/// is unlit; each tile takes its layer's tint as its colour. Every instance
/// has `z_norm` 0. A batch is solid (redo 7.15) while every tile in it is:
/// its sprite's alpha two-level under a nearest sampler and its layer's tint
/// at an alpha of 255.
#[must_use]
pub fn extract_tilemaps(world: &World) -> Vec<SpriteBatch> {
    extract_layers(world, None, None)
}

/// A layer the default sprite base draws among the sprites, or under the
/// isometric view one diagonal of it: its `z` and its batches.
pub(crate) type RaisedLayer = (i32, Vec<SpriteBatch>);

/// [`extract_tilemaps`] for the default sprite base: the layers without a
/// `z`, while each layer with one goes into `raised`, map by map in file
/// order, a diagonal at a time from the back under the isometric view,
/// untouched when no layer has one.
pub(crate) fn extract_tiles_raising(
    world: &World,
    raised: &mut Vec<RaisedLayer>,
) -> Vec<SpriteBatch> {
    extract_layers(world, None, Some(raised))
}

/// The named render layers of every tilemap, map by map, each map's layers in
/// file order; a name no map has draws nothing; collision layers never draw.
/// The batches are [`extract_tilemaps`]'s for those layers, so naming every
/// render layer draws what it draws.
#[must_use]
pub fn extract_tilemap_layers(world: &World, layers: &[&str]) -> Vec<SpriteBatch> {
    extract_layers(world, Some(layers), None)
}

/// The tilemap extract: every render layer, or only those `names` lists;
/// with `raised`, a layer with a `z` goes there instead.
fn extract_layers(
    world: &World,
    names: Option<&[&str]>,
    mut raised: Option<&mut Vec<RaisedLayer>>,
) -> Vec<SpriteBatch> {
    let Some(tilemaps) = world.get_resource::<TilemapRegistry>() else {
        return vec![];
    };
    let Some(assets) = world.get_resource::<AssetRegistry>() else {
        return vec![];
    };
    let iso = Orientation::of(world).is_isometric();
    let camera = world
        .get_resource::<CameraState>()
        .copied()
        .unwrap_or_default();
    // Culls at the size render projects with, as the sprite extract does.
    let (width, height) = render_viewport(world).unwrap_or((1280, 720));

    let (view_min, view_max) = camera.visible_world_aabb(width as f32, height as f32);
    // The view's focuses, read once a frame and only under the view.
    let focus = iso.then(|| focuses(world, camera.position, (view_min + view_max) * 0.5));

    ExtractScratch::with(world, |buffers| {
        let tileset = &mut buffers.tileset;
        let pool = &mut buffers.pool;
        let batch_lens = &mut buffers.tile_batch_lens;
        let unknown = &mut buffers.unknown_tilemaps;
        let warned_not_square = &mut buffers.warned_not_square;
        let mut out: Vec<SpriteBatch> = Vec::new();

        for (_entity, instance) in world.query::<(Entity, &TilemapInstance)>() {
            let Some(data) = tilemaps.get(&instance.id) else {
                if !unknown.contains(&instance.id) {
                    log::warn!(
                        "extract_tilemaps: no tilemap registered for '{}'; it draws nothing",
                        instance.id
                    );
                    unknown.push(instance.id.clone());
                }
                continue;
            };
            if iso {
                if data.tile_width != data.tile_height && !*warned_not_square {
                    log::warn!(
                        "extract_tilemaps: '{}' draws isometric on its tile width {}, though its \
                         tiles are {} x {}, not square; a later map like it goes unwarned",
                        instance.id,
                        data.tile_width,
                        data.tile_width,
                        data.tile_height
                    );
                    *warned_not_square = true;
                }
                isometric_map(
                    data,
                    instance.origin,
                    assets,
                    (view_min, view_max),
                    names,
                    raised.as_deref_mut(),
                    &mut out,
                    (&mut *tileset, &mut *pool, batch_lens.as_slice()),
                    focus.as_ref().map_or(&[], |(list, count)| &list[..*count]),
                );
                continue;
            }

            let tw = data.tile_width as f32;
            let th = data.tile_height as f32;

            // World AABB -> tilemap-local grid range.
            let local_min_x = view_min.x - instance.origin.x;
            let local_min_y = view_min.y - instance.origin.y;
            let local_max_x = view_max.x - instance.origin.x;
            let local_max_y = view_max.y - instance.origin.y;

            let col_start = (local_min_x / tw).floor().max(0.0) as u32;
            let row_start = (local_min_y / th).floor().max(0.0) as u32;
            let col_end = ((local_max_x / tw).ceil().max(0.0) as u32).min(data.width);
            let row_end = ((local_max_y / th).ceil().max(0.0) as u32).min(data.height);
            // Whole tiles reach up and right from their cells: cells left of
            // the view and below it hold the ones that can reach into it.
            let has_whole = data.whole_tiles().next().is_some();
            let (left, below) = if has_whole {
                whole_reach(data, assets)
            } else {
                (0, 0)
            };
            let wide_col_start = col_start.saturating_sub(left);
            let wide_row_end = row_end.saturating_add(below).min(data.height);

            if wide_col_start >= col_end || row_start >= wide_row_end {
                continue;
            }

            tileset.begin(data.tileset.len());

            for (index, layer) in data.layers.iter().enumerate() {
                if layer.kind != LayerKind::Render
                    || names.is_some_and(|names| !names.contains(&layer.name.as_str()))
                {
                    continue;
                }
                let draw = data.layer_draw(index);
                // A raised layer's batches are a list of their own; the
                // others' go on in `out`, whose capacity hints they keep.
                let (target, hints) = match (raised.as_deref_mut(), draw.z) {
                    (Some(raised), Some(z)) => {
                        raised.push((z, Vec::new()));
                        (&mut raised.last_mut().unwrap().1, None)
                    }
                    _ => (&mut out, Some(&*batch_lens)),
                };

                // Per-layer batches preserve layer draw order: this layer's
                // batches are `target[layer_start..]`, one per atlas page and
                // lighting.
                let layer_start = target.len();
                let mut last: Option<(TextureHandle, bool, usize)> = None;

                for row in row_start..wide_row_end {
                    for col in wide_col_start..col_end {
                        let idx = (row as usize) * (data.width as usize) + (col as usize);
                        let tile = layer.tiles[idx];
                        if tile < 0 {
                            continue;
                        }
                        let whole = has_whole && data.tile_props(tile).whole;
                        if !whole && (col < col_start || row >= row_end) {
                            continue;
                        }
                        let tile = tile as usize;
                        let Some(sprite) = tileset.get(tile, || {
                            data.tileset
                                .get(tile)
                                .and_then(|sprite_id| assets.get_sprite(sprite_id))
                        }) else {
                            continue;
                        };
                        let lit = sprite.lit && !draw.unlit;

                        let batch = match last {
                            Some((atlas, last_lit, batch))
                                if atlas == sprite.atlas && last_lit == lit =>
                            {
                                batch
                            }
                            _ => {
                                let opened = target[layer_start..].iter().position(|batch| {
                                    batch.texture == sprite.atlas && batch.lit == lit
                                });
                                let batch = if let Some(offset) = opened {
                                    layer_start + offset
                                } else {
                                    let len = hints
                                        .and_then(|hints| hints.get(target.len()))
                                        .map_or(0, |&len| len as usize);
                                    let mut batch = SpriteBatch::new(sprite.atlas, sprite.filter);
                                    batch.lit = lit;
                                    // Solid until a tile of it is not.
                                    batch.solid = true;
                                    batch.instances = pool.take(len);
                                    target.push(batch);
                                    target.len() - 1
                                };
                                last = Some((sprite.atlas, lit, batch));
                                batch
                            }
                        };

                        let world_x = instance.origin.x + (col as f32) * tw;
                        let world_y = instance.origin.y + (row as f32) * th;
                        let (position, size) = if whole {
                            let [w, h] = sprite.size;
                            ([world_x, world_y + th - h], [w, h])
                        } else {
                            ([world_x, world_y], [tw, th])
                        };
                        if !(sprite.solid && draw.tint[3] == 255) {
                            target[batch].solid = false;
                        }
                        target[batch].instances.push(SpriteInstance {
                            position,
                            size,
                            rotation: 0.0,
                            color: draw.tint,
                            uv_min: sprite.uv_min,
                            uv_size: sprite.uv_size,
                            z_norm: 0.0,
                            _pad: 0.0,
                        });
                    }
                }
                // A raised layer with nothing in view takes no place.
                if draw.z.is_some()
                    && let Some(raised) = raised.as_deref_mut()
                    && raised.last().is_some_and(|(_, batches)| batches.is_empty())
                {
                    raised.pop();
                }
            }
        }

        batch_lens.clear();
        batch_lens.extend(out.iter().map(|batch| batch.instances.len() as u32));
        out
    })
}

/// Most [`ViewFocus`]es the tile extract reads a frame (redo 8.12).
pub(crate) const MAX_FOCUSES: usize = 4;

/// A [`ViewFocus`] as the tile extract tests it: its point's view height and
/// its box in view space.
#[derive(Clone, Copy, Default)]
struct Focus {
    /// `to_view` of its ground point: a tile whose cell's centre draws
    /// lower than this stands in front of it.
    y: f32,
    min: Vec2,
    max: Vec2,
    fade: f32,
}

/// The frame's focuses: of the visible ones, the [`MAX_FOCUSES`] whose
/// drawn point is nearest `centre`, the view's, nearest first, so which
/// ones count never hangs on the query's order. Each stands where the
/// sprite extract draws its entity: its view point, shifted by a parallax
/// layer as the camera at `camera_position` shifts it, lifted by its
/// [`DrawHeight`].
fn focuses(world: &World, camera_position: Vec2, centre: Vec2) -> ([Focus; MAX_FOCUSES], usize) {
    const ISO: Orientation = Orientation::Isometric;
    let mut out = [Focus::default(); MAX_FOCUSES];
    let mut near = [0.0_f32; MAX_FOCUSES];
    let mut count = 0;
    for (transform, focus, height, visibility, parallax) in world.query::<(
        &Transform,
        &ViewFocus,
        Option<&DrawHeight>,
        Option<&Visibility>,
        Option<&ParallaxLayer>,
    )>() {
        if visibility.is_some_and(|visibility| !visibility.visible) {
            continue;
        }
        let mut point = ISO.to_view(transform.position);
        if let Some(layer) = parallax {
            point = parallax_world_position(point, layer.scroll_factor, camera_position);
        }
        let drawn = point - Vec2::new(0.0, height.map_or(0.0, |height| height.0));
        let distance = drawn.distance_squared(centre);
        // Kept nearest first; past the last, the farthest drops.
        let mut at = count;
        while at > 0 && near[at - 1] > distance {
            at -= 1;
        }
        if at == MAX_FOCUSES {
            continue;
        }
        let kept = count.min(MAX_FOCUSES - 1);
        out.copy_within(at..kept, at + 1);
        near.copy_within(at..kept, at + 1);
        out[at] = Focus {
            y: point.y,
            min: drawn - Vec2::new(focus.size.x * 0.5, focus.size.y),
            max: drawn + Vec2::new(focus.size.x * 0.5, 0.0),
            fade: focus.fade,
        };
        near[at] = distance;
        count = (count + 1).min(MAX_FOCUSES);
    }
    (out, count)
}

/// The least `fade` of the focuses a standing tile hides, its cell's centre
/// at view height `foot` and its drawn rect from `top_left` over `size`;
/// `None` when it hides none.
fn hidden_fade(focuses: &[Focus], foot: f32, top_left: Vec2, size: Vec2) -> Option<f32> {
    let far = top_left + size;
    focuses
        .iter()
        .filter(|focus| {
            foot > focus.y
                && top_left.x < focus.max.x
                && far.x > focus.min.x
                && top_left.y < focus.max.y
                && far.y > focus.min.y
        })
        .map(|focus| focus.fade)
        .reduce(f32::min)
}

/// The isometric view's cells and layers of one map (redo 8.12): what
/// [`extract_layers`] draws of it, each tile on its cell's diamond, a layer
/// diagonal by diagonal from the back, and a standing layer's diagonals into
/// `raised` one by one.
#[allow(clippy::too_many_arguments)]
fn isometric_map(
    data: &TilemapData,
    origin: Vec2,
    assets: &AssetRegistry,
    (view_min, view_max): (Vec2, Vec2),
    names: Option<&[&str]>,
    mut raised: Option<&mut Vec<RaisedLayer>>,
    out: &mut Vec<SpriteBatch>,
    (tileset, pool, hints): (&mut TilesetCache, &mut InstancePool, &[u32]),
    focuses: &[Focus],
) {
    const ISO: Orientation = Orientation::Isometric;
    if data.tile_width == 0 || data.width == 0 || data.height == 0 {
        return;
    }
    let c = data.tile_width as f32;
    tileset.begin(data.tileset.len());
    // How far a tile's drawn rect reaches past its cell's diamond: half a
    // cell above and below at its bottom corners, and the tallest and widest
    // sprites' excess over a floor's 2c x c.
    let (mut wide, mut tall) = (0.0f32, 0.0f32);
    for tile in 0..data.tileset.len() {
        if let Some(sprite) = tileset.get(tile, || assets.get_sprite(&data.tileset[tile])) {
            wide = wide.max(sprite.size[0]);
            tall = tall.max(sprite.size[1]);
        }
    }
    let side = (wide - 2.0 * c).max(0.0) * 0.5;
    let (ground_min, ground_max) = ISO.ground_rect(
        view_min - Vec2::new(side, c * 0.5),
        view_max + Vec2::new(side, (tall - c).max(0.0) + c * 0.5),
    );
    let low = (ground_min - origin) / c;
    let high = (ground_max - origin) / c;
    let col_lo = low.x.floor().max(0.0) as u32;
    let row_lo = low.y.floor().max(0.0) as u32;
    let col_hi = (high.x.ceil().max(0.0) as u32).min(data.width);
    let row_hi = (high.y.ceil().max(0.0) as u32).min(data.height);
    if col_lo >= col_hi || row_lo >= row_hi {
        return;
    }
    let width = data.width as usize;

    for (index, layer) in data.layers.iter().enumerate() {
        if layer.kind != LayerKind::Render
            || names.is_some_and(|names| !names.contains(&layer.name.as_str()))
        {
            continue;
        }
        let draw = data.layer_draw(index);
        let standing = draw.z.filter(|_| raised.is_some());
        // A layer with a `z` stands, and gives way before a focus.
        let occludes = draw.z.is_some() && !focuses.is_empty();
        let layer_start = out.len();
        let mut last: Option<(TextureHandle, bool, usize)> = None;
        for diagonal in col_lo + row_lo..col_hi + row_hi - 1 {
            // The diagonal's cells in range, left to right on the screen.
            let first = col_lo.max((diagonal + 1).saturating_sub(row_hi));
            let end = (col_hi - 1).min(diagonal - row_lo) + 1;
            if first >= end {
                continue;
            }
            let (target, start, len) = match (standing, raised.as_deref_mut()) {
                (Some(z), Some(raised)) => {
                    let foot = standing_foot(origin, c, first, diagonal - first);
                    raised.push((standing_depth(z, foot), Vec::new()));
                    last = None;
                    let group = &mut raised.last_mut().expect("just pushed").1;
                    (group, 0, Some((end - first) as usize))
                }
                _ => (&mut *out, layer_start, None),
            };
            for col in first..end {
                let row = diagonal - col;
                let tile = layer.tiles[row as usize * width + col as usize];
                if tile < 0 {
                    continue;
                }
                let tile = tile as usize;
                let Some(mut sprite) = tileset.get(tile, || {
                    data.tileset
                        .get(tile)
                        .and_then(|sprite_id| assets.get_sprite(sprite_id))
                }) else {
                    continue;
                };
                let corner = origin + Vec2::new(col as f32 + 1.0, row as f32 + 1.0) * c;
                let bottom = ISO.to_view(corner);
                let [w, h] = sprite.size;
                let mut top_left = Vec2::new(bottom.x - w * 0.5, bottom.y - h);
                let mut color = draw.tint;
                if occludes
                    && let Some(fade) =
                        hidden_fade(focuses, bottom.y - c * 0.5, top_left, Vec2::new(w, h))
                {
                    // Its `cut` tile in its place, on the same bottom
                    // centre; without one, faded.
                    let cut = data.tile_props(tile as TileIndex).cut;
                    let variant = usize::try_from(cut).ok().and_then(|cut| {
                        tileset.get(cut, || {
                            data.tileset
                                .get(cut)
                                .and_then(|sprite_id| assets.get_sprite(sprite_id))
                        })
                    });
                    if let Some(variant) = variant {
                        sprite = variant;
                        let [w, h] = sprite.size;
                        top_left = Vec2::new(bottom.x - w * 0.5, bottom.y - h);
                    } else {
                        color[3] = (f32::from(color[3]) * fade).round() as u8;
                    }
                }
                let [w, h] = sprite.size;
                if top_left.x > view_max.x
                    || top_left.x + w < view_min.x
                    || top_left.y > view_max.y
                    || bottom.y < view_min.y
                {
                    continue;
                }
                let lit = sprite.lit && !draw.unlit;
                let batch = match last {
                    Some((atlas, last_lit, batch)) if atlas == sprite.atlas && last_lit == lit => {
                        batch
                    }
                    _ => {
                        // No two tiles of a standing diagonal overlap, so a
                        // tile joins its page's batch in the group; a layer
                        // drawn whole keeps its diagonals' order, a new batch
                        // at each change of page.
                        let opened = len.and_then(|_| {
                            target[start..]
                                .iter()
                                .position(|batch| batch.texture == sprite.atlas && batch.lit == lit)
                        });
                        let batch = if let Some(offset) = opened {
                            start + offset
                        } else {
                            let len = len.unwrap_or_else(|| {
                                hints.get(target.len()).map_or(0, |&len| len as usize)
                            });
                            let mut batch = SpriteBatch::new(sprite.atlas, sprite.filter);
                            batch.lit = lit;
                            // Solid until a tile of it is not.
                            batch.solid = true;
                            batch.instances = pool.take(len);
                            target.push(batch);
                            target.len() - 1
                        };
                        last = Some((sprite.atlas, lit, batch));
                        batch
                    }
                };
                if !(sprite.solid && color[3] == 255) {
                    target[batch].solid = false;
                }
                target[batch].instances.push(SpriteInstance {
                    position: top_left.to_array(),
                    size: [w, h],
                    rotation: 0.0,
                    color,
                    uv_min: sprite.uv_min,
                    uv_size: sprite.uv_size,
                    z_norm: 0.0,
                    _pad: 0.0,
                });
            }
            // A diagonal with nothing in view takes no place.
            if standing.is_some()
                && let Some(raised) = raised.as_deref_mut()
                && raised.last().is_some_and(|(_, batches)| batches.is_empty())
            {
                raised.pop();
            }
        }
    }
}

/// A standing tile's foot under the isometric view (redo 8.12): the ground
/// centre of cell (`col`, `row`) of a map at `origin` whose cells are `c`
/// wide. The extract sorts a standing diagonal by it and the `view`
/// overlay marks it.
pub(crate) fn standing_foot(origin: Vec2, c: f32, col: u32, row: u32) -> Vec2 {
    origin + (Vec2::new(col as f32, row as f32) + 0.5) * c
}

/// A standing tile's z under the isometric view: its layer's `z` plus the
/// rounded view height of its `foot` ([`standing_foot`]), the key its
/// diagonal sorts at among the sprites.
pub(crate) fn standing_depth(z: i32, foot: Vec2) -> i32 {
    depth(z, Orientation::Isometric.to_view(foot).y)
}

/// A standing diagonal's sort key: its layer's `z` plus its view height
/// rounded, as `DepthSort` sets an actor's `z_order`.
fn depth(z: i32, y: f32) -> i32 {
    (f64::from(z) + f64::from(y).round()).clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32
}

/// How many cells left and below the view a whole tile of `data` can reach
/// into it from: its widest whole sprite's extra columns and its tallest's
/// extra rows; `(0, 0)` for a map without whole tiles.
fn whole_reach(data: &TilemapData, assets: &AssetRegistry) -> (u32, u32) {
    let cells = |pixels: u32, cell: u32| pixels.div_ceil(cell.max(1)).saturating_sub(1);
    data.whole_tiles()
        .filter_map(|tile: TileIndex| data.tileset.get(tile as usize))
        .filter_map(|sprite| assets.get_sprite(sprite))
        .fold((0, 0), |(left, below), asset| {
            (
                left.max(cells(asset.width, data.tile_width)),
                below.max(cells(asset.height, data.tile_height)),
            )
        })
}

#[cfg(test)]
#[path = "tests/tilemap_extract.rs"]
mod tests;
