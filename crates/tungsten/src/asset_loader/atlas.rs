//! Sprite atlases: decode, pack and upload at load, in-place hot reload of a
//! sprite that fits its packed cell, and repack of one filter class. A file
//! decodes once however many sprites it backs: a sheet's frames are cut from
//! it as their own images would be (redo 7.9). An Aseprite file decodes
//! to a strip of its frames composed side by side, cut as a sheet is (redo
//! 8.3). A sprite whose entry gives a recipe derives its normal map or
//! emissive mask from its own cut, and the map goes up the path a decoded
//! sibling takes (redo 8.3). A sprite whose entry packs it by its drawn box
//! keeps that box of its cut alone, on pages of such sprites, and registers
//! at its whole size.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use tungsten_core::assets::aseprite;
use tungsten_core::assets::atlas::pack_shelf_held;
use tungsten_core::assets::manifest::{ResolvedSprite, SpritePack, is_aseprite_path};
use tungsten_core::assets::{
    AtlasPage, FilterMode, MapRecipes, PackInput, PackResult, PackedSprite, ResolvedManifest,
    TextureHandle, UvRect, drawn_box, oversized, pack_shelf,
};
use tungsten_core::{AssetRegistry, SpriteAlpha, World};
use tungsten_render::Renderer;

use super::LoadTarget;

/// Live atlas pages plus sprite packed rects for hot reload.
#[derive(Debug, Default)]
pub struct AtlasRegistry {
    pub nearest_pages: Vec<TextureHandle>,
    pub linear_pages: Vec<TextureHandle>,
    /// Pixel size of each live page; an in-place reload derives its UV from it.
    pub page_sizes: HashMap<TextureHandle, AtlasPage>,
    pub packed: HashMap<String, PackedSprite>,
    /// Each sprite's derived-map recipes by ID, where its entry gives one
    /// (redo 8.3): a reload and a repack derive its maps by them.
    pub recipes: HashMap<String, MapRecipes>,
    /// The sprites whose entry packs them by their drawn box, by ID: a
    /// reload and a repack cut each.
    drawn: HashSet<String>,
    /// The sprite that stopped the nearest and the linear class's last
    /// repack, while the class is owed it: it kept the pages of before, and
    /// a reload of that sprite's files, or of the manifest, tries again.
    owed: [Option<String>; 2],
}

impl AtlasRegistry {
    /// The sprite that stopped the last repack of `filter`'s class, while
    /// the class is owed it.
    pub(super) fn owed(&self, filter: FilterMode) -> Option<&str> {
        self.owed[usize::from(filter == FilterMode::Linear)].as_deref()
    }

    /// How sprite `id`'s entry packs it, as the last load or manifest
    /// reload read it.
    pub(super) fn pack_of(&self, id: &str) -> Option<SpritePack> {
        self.drawn.contains(id).then_some(SpritePack::Drawn)
    }

    /// Holds `pack` for sprite `id`; whether that changed it.
    pub(super) fn set_pack(&mut self, id: &str, pack: Option<SpritePack>) -> bool {
        if pack == Some(SpritePack::Drawn) {
            self.drawn.insert(id.to_string())
        } else {
            self.drawn.remove(id)
        }
    }

    fn set_owed(&mut self, filter: FilterMode, stopped_by: Option<String>) {
        self.owed[usize::from(filter == FilterMode::Linear)] = stopped_by;
    }

    #[must_use]
    pub fn page_handles(&self, filter: FilterMode) -> &[TextureHandle] {
        match filter {
            FilterMode::Nearest => &self.nearest_pages,
            FilterMode::Linear => &self.linear_pages,
        }
    }

    pub fn page_handles_mut(&mut self, filter: FilterMode) -> &mut Vec<TextureHandle> {
        match filter {
            FilterMode::Nearest => &mut self.nearest_pages,
            FilterMode::Linear => &mut self.linear_pages,
        }
    }
}

/// Decoded CPU-side sprite awaiting atlas packing.
pub(super) struct Decoded {
    pub(super) id: String,
    path: PathBuf,
    /// Its pixels' size, the whole sprite's or its kept box's.
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    /// M29 optional sibling normal-map path (for hot-reload + load-side decode).
    normal_path: Option<PathBuf>,
    /// M29 optional sibling emissive-mask path.
    emissive_path: Option<PathBuf>,
    /// M29 decoded sibling normal-map RGBA, dimensions == albedo.
    normal_rgba: Option<Vec<u8>>,
    /// M29 decoded sibling emissive RGB-promoted to RGBA, dimensions == albedo.
    emissive_rgba: Option<Vec<u8>>,
    /// Redo 8.3: the recipes its maps derived by, from the manifest entry.
    recipes: MapRecipes,
    /// M46 nine-slice insets from the manifest entry; `None` on a repack,
    /// which keeps the registered ones.
    nine_slice: Option<[u32; 4]>,
    /// Redo 7.9: the sheet frame and anchor from the manifest entry,
    /// registered with the sprite; `None` on a repack, as `nine_slice`.
    rect: Option<[u32; 4]>,
    anchor: Option<[f32; 2]>,
    /// Redo 7.10p: the named points from the manifest entry; empty on a
    /// repack, which keeps the registered ones.
    points: BTreeMap<String, [f32; 2]>,
    /// Redo 8.3: the named boxes from the manifest entry; empty on a
    /// repack, as `points`.
    boxes: BTreeMap<String, [f32; 4]>,
    /// Its place in a stack from the manifest entry; none on a repack, as
    /// `points`.
    place: Option<i32>,
    /// How its entry packs it.
    pack: Option<SpritePack>,
    /// Redo 7.15: what its whole cut holds, measured where it was cut from
    /// its file, while its pixels are warm; the pack registers it. A measure
    /// inside the pack reads every sprite's pixels cold and lengthens the
    /// load's longest slice.
    measured: Measured,
}

/// What a sprite's whole cut holds, and the part of it that is packed.
#[derive(Debug, Clone, Copy)]
struct Measured {
    /// Its size, which it registers at.
    size: [u32; 2],
    /// What its alpha channel holds (redo 7.15).
    alpha: SpriteAlpha,
    /// The box of its texels that are not clear (redo 7.15).
    drawn: [u32; 4],
    /// The box its cell keeps, when it packs by its drawn box; `None` when
    /// it packs whole.
    kept: Option<[u32; 4]>,
}

impl Decoded {
    /// Its named points, as the packed sprite registers them.
    #[cfg(test)]
    pub(super) fn points(&self) -> &BTreeMap<String, [f32; 2]> {
        &self.points
    }

    /// Its named boxes, as the packed sprite registers them.
    #[cfg(test)]
    pub(super) fn boxes(&self) -> &BTreeMap<String, [f32; 4]> {
        &self.boxes
    }

    /// Its normal map, as the pack draws it, when it is lit.
    #[cfg(test)]
    pub(super) fn normal(&self) -> Option<&[u8]> {
        self.normal_rgba.as_deref()
    }

    /// Its emissive mask, as the pack draws it, when it is lit.
    #[cfg(test)]
    pub(super) fn emissive(&self) -> Option<&[u8]> {
        self.emissive_rgba.as_deref()
    }
}

/// One image file decoded with its siblings; every sprite on it cuts its
/// pixels from it (redo 7.9).
pub(super) struct DecodedFile {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    /// The normal map, when it decoded at the image's size.
    normal: Option<Vec<u8>>,
    /// The emissive mask premultiplied into opaque RGBA, likewise.
    emissive: Option<Vec<u8>>,
    /// An Aseprite strip's frame size (redo 8.3): a rect cuts it only as
    /// one whole frame, so a rect from another canvas cuts nothing.
    frame: Option<[u32; 2]>,
}

/// A sprite's pixels, cut from its file: the image and the siblings that
/// decoded.
pub(crate) struct Cut {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
    pub(crate) normal: Option<Vec<u8>>,
    pub(crate) emissive: Option<Vec<u8>>,
}

impl Cut {
    /// A clear `width × height` cut, with a flat normal map and a dark
    /// emissive mask where its sprite names them (redo 8.3).
    fn clear(width: u32, height: u32, normal: bool, emissive: bool) -> Self {
        let texels = width as usize * height as usize;
        Self {
            width,
            height,
            rgba: vec![0; texels * 4],
            normal: normal.then(|| flat_normal_canvas(texels)),
            emissive: emissive.then(|| vec![0; texels * 4]),
        }
    }

    /// Its maps derived from its own pixels where `recipes` gives one (redo
    /// 8.3), in place of a decoded sibling's: the emissive mask premultiplied
    /// as a decoded one is.
    pub(super) fn derive(&mut self, recipes: &MapRecipes) {
        if let Some(recipe) = recipes.normal {
            self.normal = Some(recipe.derive(&self.rgba, self.width, self.height));
        }
        if let Some(recipe) = &recipes.emissive {
            self.emissive = Some(premultiplied(&recipe.derive(&self.rgba)));
        }
    }

    /// Measures the whole cut, then leaves of it what its entry's `pack`
    /// packs: all of it, or its kept box, its maps with it. After
    /// [`Self::derive`], since a map derives from the whole.
    fn pack_as(&mut self, pack: Option<SpritePack>, filter: FilterMode) -> Measured {
        let size = [self.width, self.height];
        let drawn = drawn_box(&self.rgba, self.width);
        let kept = match pack {
            Some(SpritePack::Drawn) => Some(kept_box(drawn, size, filter)),
            _ => None,
        };
        let measured = Measured {
            size,
            alpha: SpriteAlpha::measure(&self.rgba),
            drawn,
            kept,
        };
        if let Some(kept) = kept.filter(|&[_, _, width, height]| [width, height] != size) {
            let maps = [&mut self.normal, &mut self.emissive];
            for map in maps.into_iter().flatten() {
                *map = crop(map, self.width, kept);
            }
            self.rgba = crop(&self.rgba, self.width, kept);
            [_, _, self.width, self.height] = kept;
        }
        measured
    }
}

/// The box a sprite of `size` keeps of itself when it packs by the box
/// `drawn` of its texels that are not clear: that box, a texel wider each
/// way under a linear sampler, which mixes neighbours. A clear one keeps a
/// texel.
fn kept_box(drawn: [u32; 4], size: [u32; 2], filter: FilterMode) -> [u32; 4] {
    let [x, y, width, height] = drawn;
    if width == 0 {
        return [0, 0, 1, 1];
    }
    let reach = u32::from(filter == FilterMode::Linear);
    let axis = |start: u32, len: u32, texels: u32| {
        let low = start.saturating_sub(reach);
        (low, (start + len + reach).min(texels) - low)
    };
    let (left, across) = axis(x, width, size[0]);
    let (top, down) = axis(y, height, size[1]);
    [left, top, across, down]
}

/// The texels of `[x, y, width, height]` in the RGBA image `src`, `stride`
/// texels wide.
fn crop(src: &[u8], stride: u32, [x, y, width, height]: [u32; 4]) -> Vec<u8> {
    let mut out = Vec::with_capacity(width as usize * height as usize * 4);
    for row in y..y + height {
        let start = (row as usize * stride as usize + x as usize) * 4;
        out.extend_from_slice(&src[start..start + width as usize * 4]);
    }
    out
}

/// The Aseprite file at `path` composed (redo 8.3, `D-336`): every frame
/// into one strip, frame n at x = n·width, where its entry's frames are
/// cut; and its frame's `[width, height]`.
pub(crate) fn aseprite_strip(path: &Path) -> anyhow::Result<(image::RgbaImage, [u32; 2])> {
    let bytes = std::fs::read(path)?;
    let file = aseprite::parse(&bytes)?;
    let (width, height) = (file.width() as usize, file.height() as usize);
    let strip_width = file.frame_count() * width;
    let mut strip = vec![0u8; strip_width * height * 4];
    for frame in 0..file.frame_count() {
        let rgba = file.compose(frame)?;
        blit_rows(
            &mut strip,
            strip_width,
            (frame * width, 0),
            &rgba,
            width,
            height,
        );
    }
    let strip = image::RgbaImage::from_raw(strip_width as u32, height as u32, strip)
        .ok_or_else(|| anyhow::anyhow!("an Aseprite strip of the wrong length"))?;
    Ok((strip, [file.width(), file.height()]))
}

/// The size of the image at `path` from its header (redo 8.3): an Aseprite
/// file's strip of every frame side by side, else the image's.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn image_size(path: &Path) -> anyhow::Result<(u32, u32)> {
    if is_aseprite_path(path) {
        let bytes = std::fs::read(path)?;
        let file = aseprite::parse(&bytes)?;
        return Ok((file.frame_count() as u32 * file.width(), file.height()));
    }
    Ok(image::image_dimensions(path)?)
}

impl DecodedFile {
    /// Decodes the image at `path` (an Aseprite file as its strip, redo
    /// 8.3) and its siblings; a sibling that fails goes to `report` with
    /// its manifest field, as in [`decode_sprite_siblings`], and comes back
    /// `None`.
    pub(super) fn open(
        path: &Path,
        normal: Option<&Path>,
        emissive: Option<&Path>,
        report: impl FnMut(&str, String),
    ) -> anyhow::Result<Self> {
        let (image, frame) = if is_aseprite_path(path) {
            let (strip, frame) = aseprite_strip(path)?;
            (strip, Some(frame))
        } else {
            (image::open(path)?.to_rgba8(), None)
        };
        let (width, height) = image.dimensions();
        let siblings = decode_sprite_siblings(normal, emissive, (width, height), report);
        Ok(Self {
            width,
            height,
            rgba: image.into_raw(),
            normal: siblings.normal,
            emissive: siblings.emissive,
            frame,
        })
    }

    /// The pixels `rect` (`[x, y, width, height]`) covers, or the whole
    /// file's for `None`; `None` when the rect leaves the image, or cuts an
    /// Aseprite strip other than at one whole frame.
    pub(super) fn cut(&self, rect: Option<[u32; 4]>) -> Option<Cut> {
        if let (Some([frame_w, frame_h]), Some([x, y, width, height])) = (self.frame, rect)
            && (width != frame_w || height != frame_h || y != 0 || x % frame_w != 0)
        {
            return None;
        }
        let [x, y, width, height] = rect.unwrap_or([0, 0, self.width, self.height]);
        if x.checked_add(width)? > self.width || y.checked_add(height)? > self.height {
            return None;
        }
        let crop = |src: &[u8]| crop(src, self.width, [x, y, width, height]);
        Some(Cut {
            width,
            height,
            rgba: crop(&self.rgba),
            normal: self.normal.as_deref().map(crop),
            emissive: self.emissive.as_deref().map(crop),
        })
    }

    /// The whole file as one sprite's pixels, without a copy.
    fn into_cut(self) -> Cut {
        Cut {
            width: self.width,
            height: self.height,
            rgba: self.rgba,
            normal: self.normal,
            emissive: self.emissive,
        }
    }
}

/// The sprites of `manifest` by the file they decode from, an image and its
/// siblings: each file's sprites by ID, the files by path, so a load decodes
/// each once, in one order every run.
pub(super) fn sprites_by_file(manifest: &ResolvedManifest) -> Vec<Vec<(&String, &ResolvedSprite)>> {
    let mut files: HashMap<(&Path, Option<&Path>, Option<&Path>), Vec<_>> = HashMap::new();
    for (id, sprite) in &manifest.sprites {
        let key = (
            sprite.path.as_path(),
            sprite.normal_path.as_deref(),
            sprite.emissive_path.as_deref(),
        );
        files.entry(key).or_default().push((id, sprite));
    }
    let mut files: Vec<_> = files.into_iter().collect();
    files.sort_by(|a, b| a.0.cmp(&b.0));
    files
        .into_iter()
        .map(|(_, mut sprites)| {
            sprites.sort_by(|a, b| a.0.cmp(b.0));
            sprites
        })
        .collect()
}

/// One file's sprites decoded: the file once, each sprite cut from it.
pub(super) fn decode_file_sprites(
    sprites: &[(&String, &ResolvedSprite)],
) -> anyhow::Result<Vec<Decoded>> {
    let (first_id, first) = sprites[0];
    let file = DecodedFile::open(
        &first.path,
        first.normal_path.as_deref(),
        first.emissive_path.as_deref(),
        |field, why| log::error!("sprite '{first_id}' {field} {why}; sprite stays unlit"),
    )
    .map_err(|e| anyhow::anyhow!("Failed to decode '{}': {}", first.path.display(), e))?;
    let decoded = |id: &String, sprite: &ResolvedSprite, mut cut: Cut| {
        // Redo 8.3: a recipe derives the maps from this sprite's cut alone.
        cut.derive(&sprite.recipes);
        let measured = cut.pack_as(sprite.pack, sprite.filter);
        // M29: emissive without normal stays unlit; lit-path requires a normal.
        let lit = cut.normal.is_some();
        Decoded {
            id: id.clone(),
            path: sprite.path.clone(),
            width: cut.width,
            height: cut.height,
            pack: sprite.pack,
            measured,
            rgba: cut.rgba,
            normal_path: if lit {
                sprite.normal_path.clone()
            } else {
                None
            },
            emissive_path: if lit {
                sprite.emissive_path.clone()
            } else {
                None
            },
            emissive_rgba: if lit { cut.emissive } else { None },
            normal_rgba: cut.normal,
            recipes: sprite.recipes.clone(),
            nine_slice: sprite.nine_slice,
            rect: sprite.rect,
            anchor: sprite.anchor,
            points: sprite.points.clone(),
            boxes: sprite.boxes.clone(),
            place: sprite.place,
        }
    };
    if let [(id, sprite)] = sprites
        && sprite.rect.is_none()
    {
        return Ok(vec![decoded(id, sprite, file.into_cut())]);
    }
    sprites
        .iter()
        .map(|&(id, sprite)| {
            let cut = file.cut(sprite.rect).ok_or_else(|| {
                anyhow::anyhow!(
                    "Sprite '{id}''s frame {:?} leaves '{}' ({}x{})",
                    sprite.rect,
                    sprite.path.display(),
                    file.width,
                    file.height
                )
            })?;
            Ok(decoded(id, sprite, cut))
        })
        .collect()
}

/// Every sprite of `manifest` decoded, each file once, by filter: nearest,
/// then linear.
pub(super) fn decode_sprites(manifest: &ResolvedManifest) -> anyhow::Result<[Vec<Decoded>; 2]> {
    let mut by_filter: [Vec<Decoded>; 2] = Default::default();
    for sprites in sprites_by_file(manifest) {
        for entry in decode_file_sprites(&sprites)? {
            let filter = manifest.sprites[&entry.id].filter;
            by_filter[usize::from(filter == FilterMode::Linear)].push(entry);
        }
    }
    Ok(by_filter)
}

/// Decoded M29 siblings of one sprite: the normal map as RGBA and the
/// emissive mask premultiplied by its alpha into opaque RGBA.
#[derive(Default)]
pub(crate) struct SpriteSiblings {
    normal: Option<Vec<u8>>,
    emissive: Option<Vec<u8>>,
}

/// Decode the normal-map and emissive-mask siblings of an albedo of `size`. A
/// sibling that fails to decode or has another size comes back `None`, and
/// `report` gets its manifest field (`normal_map`, `emissive_mask`) and why.
pub(crate) fn decode_sprite_siblings(
    normal_path: Option<&Path>,
    emissive_path: Option<&Path>,
    size: (u32, u32),
    mut report: impl FnMut(&str, String),
) -> SpriteSiblings {
    let mut decode = |field: &str, path: Option<&Path>| {
        let path = path?;
        match image::open(path) {
            Ok(img) => {
                let img = img.to_rgba8();
                if img.dimensions() == size {
                    Some(img.into_raw())
                } else {
                    report(
                        field,
                        format!("dimensions {:?} != albedo {size:?}", img.dimensions()),
                    );
                    None
                }
            }
            Err(e) => {
                report(field, format!("decode failed at '{}': {e}", path.display()));
                None
            }
        }
    };
    let normal = decode("normal_map", normal_path);
    let emissive = decode("emissive_mask", emissive_path).map(|raw| premultiplied(&raw));
    SpriteSiblings { normal, emissive }
}

/// An emissive mask's RGBA premultiplied by its alpha into opaque RGBA, as
/// the lit pages hold it.
fn premultiplied(raw: &[u8]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(raw.len());
    for px in raw.as_chunks::<4>().0 {
        let alpha = px[3] as f32 / 255.0;
        let red = (px[0] as f32 * alpha) as u8;
        let green = (px[1] as f32 * alpha) as u8;
        let blue = (px[2] as f32 * alpha) as u8;
        rgb.extend_from_slice(&[red, green, blue, 255]);
    }
    rgb
}

/// Flat-normal RGBA canvas of `texels` texels: tangent-space (0.5, 0.5, 1.0).
fn flat_normal_canvas(texels: usize) -> Vec<u8> {
    [128, 128, 255, 255].repeat(texels)
}

/// Copy `height` rows of `width` RGBA texels from the tightly packed `src`
/// into `dst`, a canvas `dst_width` texels wide, with the first texel at
/// (`x`, `y`).
fn blit_rows(
    dst: &mut [u8],
    dst_width: usize,
    (x, y): (usize, usize),
    src: &[u8],
    width: usize,
    height: usize,
) {
    let stride = width * 4;
    for row in 0..height {
        let dst_start = ((y + row) * dst_width + x) * 4;
        dst[dst_start..dst_start + stride].copy_from_slice(&src[row * stride..(row + 1) * stride]);
    }
}

/// RGBA canvases for the pages of a pack, one a page: albedo, and on a page
/// with maps, flat-normal and zero-emissive canvases holding the lit
/// siblings.
pub(super) struct PageCanvases {
    pub(super) albedo: Vec<Vec<u8>>,
    /// Empty for a page with no maps; so is `emissive`.
    normal: Vec<Vec<u8>>,
    emissive: Vec<Vec<u8>>,
}

/// Blit every packed sprite of `pack` into its page canvases, `lit` saying
/// which pages carry maps.
fn blit_pages(pack: &PackResult, by_id: &HashMap<&str, &Decoded>, lit: &[bool]) -> PageCanvases {
    let texels = |page: &AtlasPage| (page.width as usize) * (page.height as usize);
    let maps = |blank: fn(usize) -> Vec<u8>| -> Vec<Vec<u8>> {
        let pages = pack.pages.iter().zip(lit);
        pages
            .map(|(page, lit)| blank(if *lit { texels(page) } else { 0 }))
            .collect()
    };
    let clear = |texels: usize| vec![0u8; texels * 4];
    let mut canvases = PageCanvases {
        albedo: pack.pages.iter().map(|p| clear(texels(p))).collect(),
        normal: maps(flat_normal_canvas),
        emissive: maps(clear),
    };
    for packed in &pack.sprites {
        let src = by_id[packed.id.as_str()];
        let page = packed.page as usize;
        let page_width = pack.pages[page].width as usize;
        let at = (packed.x as usize, packed.y as usize);
        let (width, height) = (packed.width as usize, packed.height as usize);
        blit_rows(
            &mut canvases.albedo[page],
            page_width,
            at,
            &src.rgba,
            width,
            height,
        );
        if let Some(normal) = &src.normal_rgba {
            blit_rows(
                &mut canvases.normal[page],
                page_width,
                at,
                normal,
                width,
                height,
            );
        }
        if let Some(emissive) = &src.emissive_rgba {
            blit_rows(
                &mut canvases.emissive[page],
                page_width,
                at,
                emissive,
                width,
                height,
            );
        }
    }
    canvases
}

/// Upload each page canvas under its handle, then its maps when it has them;
/// the lit pipeline samples the picture already there.
fn upload_pages(
    target: &mut dyn LoadTarget,
    handles: &[TextureHandle],
    pack: &PackResult,
    canvases: &PageCanvases,
    filter: FilterMode,
) {
    for (index, page) in pack.pages.iter().enumerate() {
        target.upload_texture(
            handles[index],
            &canvases.albedo[index],
            page.width,
            page.height,
            filter,
        );
        if !canvases.normal[index].is_empty() {
            target.upload_lit_texture(
                handles[index],
                &canvases.normal[index],
                &canvases.emissive[index],
                page.width,
                page.height,
                filter,
            );
        }
    }
}

/// The pack inputs of `decoded`, and the sprite that keeps them from packing,
/// with why, when one is larger than a page of `max_dim` with the 1 px
/// padding holds.
fn pack_inputs<'a>(
    decoded: impl IntoIterator<Item = &'a Decoded>,
    max_dim: u32,
) -> (Vec<PackInput<'a>>, Option<(&'a str, String)>) {
    let inputs: Vec<PackInput<'a>> = decoded
        .into_iter()
        .map(|d| PackInput {
            id: d.id.as_str(),
            width: d.width,
            height: d.height,
        })
        .collect();
    let too_large = oversized(&inputs, max_dim, 1).map(|input| {
        let side = max_dim.saturating_sub(2);
        let why = format!(
            "sprite '{}' ({}x{}) is larger than an atlas page holds ({side}x{side} px)",
            input.id, input.width, input.height
        );
        (input.id, why)
    });
    (inputs, too_large)
}

/// UV of the whole quad of a sprite of `size`, whose pixels start at `cell`'s
/// top-left on a page of size `page`, with the half-texel inset; assumes no
/// mipmaps. A picture smaller than its cell, one reloaded in place, has the
/// UV a fresh pack gives it (B3). With `kept` the cell holds that box of the
/// sprite alone, so its UV starts that much before the cell and runs past
/// it: the extracts draw the kept part (`SpriteAsset::kept_span`).
pub(super) fn quad_uv(
    cell: &PackedSprite,
    page: AtlasPage,
    size: [u32; 2],
    kept: Option<[u32; 4]>,
) -> UvRect {
    let [left, top, ..] = kept.unwrap_or_default();
    let axis = |start: u32, before: u32, texels: u32, page: u32| {
        let start = start as f32 - before as f32;
        let page = page as f32;
        ((start + 0.5) / page, (start + texels as f32 - 0.5) / page)
    };
    let (u0, u1) = axis(cell.x, left, size[0], page.width);
    let (v0, v1) = axis(cell.y, top, size[1], page.height);
    UvRect {
        min: [u0, v0],
        max: [u1, v1],
    }
}

/// One filter class's sprites on its pages, and which pages carry maps:
/// three packs, each on pages of its own. What packs whole is packed as it
/// was before a sprite could choose, on pages of powers of two, all with
/// maps when any of it is lit. What packs by its drawn box has pages as
/// high as what they hold, the lit's with maps and the rest's without, so
/// no plain picture carries maps for a lit one's sake.
fn shelve(decoded: &[Decoded], max_dim: u32) -> (PackResult, Vec<bool>) {
    let lit = |d: &&Decoded| d.normal_rgba.is_some();
    let (whole, drawn): (Vec<&Decoded>, Vec<&Decoded>) =
        decoded.iter().partition(|d| d.measured.kept.is_none());
    let (drawn_lit, drawn_plain): (Vec<&Decoded>, Vec<&Decoded>) = drawn.into_iter().partition(lit);
    let whole_lit = whole.iter().any(lit);
    let mut all = PackResult {
        pages: Vec::new(),
        sprites: Vec::new(),
    };
    let mut maps = Vec::new();
    for (sprites, held, lit) in [
        (whole, false, whole_lit),
        (drawn_lit, true, true),
        (drawn_plain, true, false),
    ] {
        let (inputs, _) = pack_inputs(sprites, max_dim);
        let packed = if held {
            pack_shelf_held(&inputs, max_dim, 1)
        } else {
            pack_shelf(&inputs, max_dim, 1)
        };
        let first = all.pages.len() as u32;
        all.pages.extend(packed.pages);
        all.sprites
            .extend(packed.sprites.into_iter().map(|sprite| PackedSprite {
                page: first + sprite.page,
                ..sprite
            }));
        maps.resize(all.pages.len(), lit);
    }
    (all, maps)
}

/// The CPU half of one filter class's pack: `decoded` shelf-packed, and
/// each page's canvases with every sprite blitted in.
pub(super) fn pack_pages(decoded: &[Decoded], max_dim: u32) -> (PackResult, PageCanvases) {
    let (pack, lit) = shelve(decoded, max_dim);
    let by_id: HashMap<&str, &Decoded> = decoded.iter().map(|d| (d.id.as_str(), d)).collect();
    let canvases = blit_pages(&pack, &by_id, &lit);
    (pack, canvases)
}

/// Build one filter-class atlas; half-texel UV inset assumes no mipmaps.
/// The pages a load would pack `manifest`'s sprites on, none larger than
/// `max_dim` a side, with each one's filter and whether it carries maps. No
/// page is drawn, and a file's texels are let go before the next is read.
/// With `drawn` every sprite that may packs by its drawn box, whatever its
/// entry says: all but one with insets and an Aseprite file's frames.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn art_pages(
    manifest: &ResolvedManifest,
    max_dim: u32,
    drawn: bool,
) -> anyhow::Result<Vec<(AtlasPage, FilterMode, bool)>> {
    let mut by_filter: [Vec<Decoded>; 2] = Default::default();
    for sprites in sprites_by_file(manifest) {
        let chosen: Vec<ResolvedSprite> = sprites
            .iter()
            .map(|&(_, sprite)| {
                let mut sprite = sprite.clone();
                if drawn && sprite.nine_slice.is_none() && !is_aseprite_path(&sprite.path) {
                    sprite.pack = Some(SpritePack::Drawn);
                }
                sprite
            })
            .collect();
        let sprites: Vec<_> = sprites.iter().map(|&(id, _)| id).zip(&chosen).collect();
        for mut entry in decode_file_sprites(&sprites)? {
            // A load says so in its log alone and draws the sprite without,
            // on a page a third the size.
            if let Some(map) = &manifest.sprites[&entry.id].normal_path
                && entry.normal_rgba.is_none()
            {
                let (map, id) = (map.display(), &entry.id);
                anyhow::bail!("Failed to load '{map}', the normal map of sprite '{id}'");
            }
            entry.rgba = Vec::new();
            entry.normal_rgba = entry.normal_rgba.map(|_| Vec::new());
            entry.emissive_rgba = None;
            let filter = manifest.sprites[&entry.id].filter;
            by_filter[usize::from(filter == FilterMode::Linear)].push(entry);
        }
    }
    let mut pages = Vec::new();
    for (filter, decoded) in [FilterMode::Nearest, FilterMode::Linear]
        .iter()
        .zip(&by_filter)
    {
        if let (_, Some((_, why))) = pack_inputs(decoded, max_dim) {
            anyhow::bail!("Failed to pack sprites: {why}");
        }
        let (pack, maps) = shelve(decoded, max_dim);
        pages.extend(
            pack.pages
                .into_iter()
                .zip(maps)
                .map(|(page, maps)| (page, *filter, maps)),
        );
    }
    Ok(pages)
}

fn build_atlas_for_filter(
    filter: FilterMode,
    decoded: &[Decoded],
    target: &mut dyn LoadTarget,
    registry: &mut AssetRegistry,
    atlas_registry: &mut AtlasRegistry,
    max_dim: u32,
) -> Vec<TextureHandle> {
    if decoded.is_empty() {
        atlas_registry.page_handles_mut(filter).clear();
        return Vec::new();
    }

    // `load_sprites` refused oversized sprites before calling this.
    let (pack, canvases) = pack_pages(decoded, max_dim);
    let by_id: HashMap<&str, &Decoded> = decoded.iter().map(|d| (d.id.as_str(), d)).collect();
    let page_handles: Vec<TextureHandle> = pack
        .pages
        .iter()
        .map(|_| target.allocate_texture_handle())
        .collect();
    upload_pages(target, &page_handles, &pack, &canvases, filter);

    for packed in &pack.sprites {
        let src = by_id[packed.id.as_str()];
        let Measured {
            size,
            alpha,
            drawn,
            kept,
        } = src.measured;
        let uv = quad_uv(packed, pack.pages[packed.page as usize], size, kept);
        let atlas = page_handles[packed.page as usize];
        // Lit by its normal map, a decoded sibling's or a recipe's (redo 8.3).
        let lit_atlas = src.normal_rgba.is_some().then_some(atlas);
        registry.register_sprite(
            src.id.clone(),
            filter,
            size[0],
            size[1],
            src.path.clone(),
            atlas,
            uv,
            src.normal_path.clone(),
            src.emissive_path.clone(),
            lit_atlas,
        );
        // Redo 7.15: what its alpha channel holds, and where, measured at
        // its decode.
        registry.set_sprite_alpha(&src.id, alpha);
        registry.set_sprite_drawn(&src.id, drawn);
        registry.set_sprite_kept(&src.id, kept);
        atlas_registry.set_pack(&src.id, src.pack);
        // M46: the manifest's nine-slice insets, carried onto the asset.
        if src.nine_slice.is_some() {
            registry.set_sprite_nine_slice(&src.id, src.nine_slice);
        }
        // Redo 7.9: a sheet frame's place and the anchor.
        if src.rect.is_some() || src.anchor.is_some() {
            registry.set_sprite_frame(&src.id, src.rect, src.anchor);
        }
        // Redo 7.10p: its named points.
        if !src.points.is_empty() {
            registry.set_sprite_points(&src.id, src.points.clone());
        }
        // Redo 8.3: its named boxes.
        if !src.boxes.is_empty() {
            registry.set_sprite_boxes(&src.id, src.boxes.clone());
        }
        registry.set_sprite_place(&src.id, src.place);
        // Redo 8.3: its recipes, which a reload and a repack derive by.
        if src.recipes.is_empty() {
            atlas_registry.recipes.remove(&src.id);
        } else {
            atlas_registry
                .recipes
                .insert(src.id.clone(), src.recipes.clone());
        }
        atlas_registry.packed.insert(src.id.clone(), packed.clone());
    }

    for (handle, page) in page_handles.iter().zip(&pack.pages) {
        atlas_registry.page_sizes.insert(*handle, *page);
    }
    atlas_registry
        .page_handles_mut(filter)
        .clone_from(&page_handles);
    page_handles
}

/// Load sprites into filter-class atlases and update `AtlasRegistry`.
pub fn load_sprites(
    manifest: &ResolvedManifest,
    world: &mut World,
    renderer: &mut Renderer,
) -> anyhow::Result<()> {
    let [decoded_nearest, decoded_linear] = decode_sprites(manifest)?;
    let max_dim = renderer.max_2d_texture_dimension();
    for decoded in [&decoded_nearest, &decoded_linear] {
        if let (_, Some((_, why))) = pack_inputs(decoded, max_dim) {
            anyhow::bail!("Failed to pack sprites: {why}");
        }
    }
    // Sorted-name interning gives a manifest the same sprite IDs every run;
    // the packer registers in `HashMap` order.
    world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing")
        .intern_sprites(manifest.sprites.keys().map(String::as_str));
    let nearest = pack_filter(FilterMode::Nearest, &decoded_nearest, world, renderer)?;
    let linear = pack_filter(FilterMode::Linear, &decoded_linear, world, renderer)?;
    log::info!(
        "Packed {} sprites → {} atlas pages ({nearest} nearest + {linear} linear)",
        decoded_nearest.len() + decoded_linear.len(),
        nearest + linear,
    );
    Ok(())
}

/// One filter class's decoded sprites packed, uploaded and registered on
/// `AtlasRegistry`, refused when one is larger than a page; their names
/// must be interned. The pages' count. A load unit (redo 7.9).
pub(super) fn pack_filter(
    filter: FilterMode,
    decoded: &[Decoded],
    world: &mut World,
    target: &mut dyn LoadTarget,
) -> anyhow::Result<usize> {
    let max_dim = target.max_2d_texture_dimension();
    if let (_, Some((_, why))) = pack_inputs(decoded, max_dim) {
        anyhow::bail!("Failed to pack sprites: {why}");
    }
    // Borrow split: `AtlasRegistry` plus `AssetRegistry`.
    let mut atlas_registry = world
        .get_resource_mut::<AtlasRegistry>()
        .map(std::mem::take)
        .unwrap_or_default();
    let pages = {
        let registry = world
            .get_resource_mut::<AssetRegistry>()
            .expect("AssetRegistry resource missing");
        build_atlas_for_filter(
            filter,
            decoded,
            target,
            registry,
            &mut atlas_registry,
            max_dim,
        )
        .len()
    };
    world.insert_resource(atlas_registry);
    Ok(pages)
}

/// Hot-reload sprite; D-031 requires between-frame drain before handle drops.
///
/// `path` may point to the albedo PNG, the M29 normal-map sibling, or the
/// emissive-mask sibling. Every sprite on the file reloads with `id`, as
/// [`reload_sprite_file`] reloads them; `filter` is `id`'s, kept for
/// callers.
pub fn reload_sprite(
    id: &str,
    path: &Path,
    filter: FilterMode,
    world: &mut World,
    renderer: &mut Renderer,
) -> anyhow::Result<()> {
    log::trace!(
        "reload_sprite '{id}' ({filter:?}) triggered by '{}'",
        path.display()
    );
    reload_sprite_file(path, world, renderer)
}

/// What an in-place reload of one sprite needs from the registries.
pub(super) struct ReloadTarget {
    pub(super) id: String,
    filter: FilterMode,
    atlas: TextureHandle,
    size: (u32, u32),
    rect: Option<[u32; 4]>,
    cell: Option<(PackedSprite, AtlasPage)>,
    /// Redo 8.3: the recipes its maps derive by.
    recipes: MapRecipes,
    /// How its entry packs it.
    pack: Option<SpritePack>,
    /// Whether it draws lit, its own state: entries on one file may differ
    /// (redo 8.3).
    pub(super) lit: bool,
    /// Whether its emissive mask is a file, which must decode when it is
    /// lit.
    emissive_file: bool,
}

/// An in-place reload before its upload (redo 8.3): the image file, and
/// each sprite on it with its new cut, `None` for a frame that leaves it.
pub(super) struct PreparedReload {
    albedo: PathBuf,
    pub(super) sprites: Vec<(ReloadTarget, Option<Cut>)>,
}

/// The in-place reload's half before the upload (redo 8.3): the sprites on
/// the file `path` names (an albedo, normal map or emissive mask), the
/// image decoded once with the first lit sprite's sibling files, each only
/// where no recipe stands in its place, and each sprite's pixels cut from
/// it, its maps derived by its recipes. `None` when no sprite is on the
/// file or the image fails to decode, each logged. A lit sprite whose
/// sibling did not decode fails it before any sprite is written.
pub(super) fn prepare_reload(path: &Path, world: &World) -> anyhow::Result<Option<PreparedReload>> {
    let asset_reg = world
        .get_resource::<AssetRegistry>()
        .expect("AssetRegistry resource missing");
    let atlas_reg = world.get_resource::<AtlasRegistry>();
    let mut targets = Vec::new();
    let mut albedo = None;
    let mut siblings: Option<(Option<PathBuf>, Option<PathBuf>)> = None;
    for &sprite_id in asset_reg.sprite_ids_for_path(path) {
        let (Some(name), Some(asset)) = (
            asset_reg.sprite_name(sprite_id),
            asset_reg.sprite(sprite_id),
        ) else {
            continue;
        };
        albedo.get_or_insert_with(|| asset.path.clone());
        let recipes = atlas_reg
            .and_then(|ar| ar.recipes.get(name).cloned())
            .unwrap_or_default();
        let normal_file = asset
            .normal_path
            .clone()
            .filter(|_| recipes.normal.is_none());
        let emissive_file = asset
            .emissive_path
            .clone()
            .filter(|_| recipes.emissive.is_none());
        let lit = asset.lit_atlas.is_some();
        if lit && siblings.is_none() && (normal_file.is_some() || emissive_file.is_some()) {
            siblings = Some((normal_file, emissive_file.clone()));
        }
        targets.push(ReloadTarget {
            id: name.to_string(),
            filter: asset.filter,
            atlas: asset.atlas,
            size: (asset.width, asset.height),
            rect: asset.rect,
            cell: atlas_reg.and_then(|ar| {
                Some((
                    ar.packed.get(name)?.clone(),
                    *ar.page_sizes.get(&asset.atlas)?,
                ))
            }),
            recipes,
            pack: atlas_reg.and_then(|ar| ar.pack_of(name)),
            lit,
            emissive_file: emissive_file.is_some(),
        });
    }
    let Some(albedo) = albedo else {
        log::error!(
            "Hot reload sprite file '{}': no sprite registered",
            path.display()
        );
        return Ok(None);
    };
    let names = || {
        targets
            .iter()
            .map(|target| target.id.as_str())
            .collect::<Vec<_>>()
            .join("', '")
    };
    let (normal, emissive) = siblings.unwrap_or_default();
    let rects: Vec<Option<[u32; 4]>> = targets.iter().map(|target| target.rect).collect();
    let cuts = match reload_cuts(
        &albedo,
        normal.as_deref(),
        emissive.as_deref(),
        &rects,
        |field, why| log::error!("Hot reload sprite '{}': {field} {why}", names()),
    ) {
        Ok(cuts) => cuts,
        Err(e) => {
            log::error!(
                "Hot reload sprite '{}': failed to decode '{}': {e}",
                names(),
                albedo.display()
            );
            return Ok(None);
        }
    };
    log::trace!(
        "reload_sprite_file '{}' triggered by '{}'",
        albedo.display(),
        path.display()
    );
    let mut sprites = Vec::with_capacity(targets.len());
    for (target, mut cut) in targets.into_iter().zip(cuts) {
        if let Some(cut) = &mut cut {
            // Redo 8.3: a recipe derives the maps from the new pixels.
            cut.derive(&target.recipes);
            // M29 sibling decode: required when the sprite carried lit data;
            // failures log and leave the previous lit bundle byte-identical.
            if target.lit
                && (cut.normal.is_none() || (target.emissive_file && cut.emissive.is_none()))
            {
                anyhow::bail!(
                    "Hot reload sprite '{}': invalid lit sibling; keeping previous bundle",
                    target.id
                );
            }
        }
        sprites.push((target, cut));
    }
    Ok(Some(PreparedReload { albedo, sprites }))
}

/// Hot-reloads every sprite on the file `path` (an albedo, normal map or
/// emissive mask) from one decode (redo 7.9): each sprite, or sheet frame,
/// that still fits its packed cell is written in place; when one grew, or
/// stopped its filter class's last repack, the class repacks. The registry's
/// metadata decides which siblings decode, so the lit bundle stays
/// consistent; a failed decode or an invalid lit sibling keeps the previous
/// pixels. Each sprite is lit, or not, by its own state, and a recipe
/// derives its maps from its new pixels where its file would decode (redo
/// 8.3).
pub fn reload_sprite_file(
    path: &Path,
    world: &mut World,
    renderer: &mut Renderer,
) -> anyhow::Result<()> {
    reload_file(path, world, renderer)
}

/// [`reload_sprite_file`] on any load target.
pub(super) fn reload_file(
    path: &Path,
    world: &mut World,
    target: &mut dyn LoadTarget,
) -> anyhow::Result<()> {
    // What stopped a class's repack is mended in its files, or nowhere:
    // while they are as they were, another file's reload does not read the
    // class again.
    let (mut repack, classes): (Vec<FilterMode>, Vec<FilterMode>) = {
        let assets = world
            .get_resource::<AssetRegistry>()
            .expect("AssetRegistry resource missing");
        let on_file = assets.sprite_ids_for_path(path);
        let holds = |filter: &FilterMode| {
            let sprites = on_file.iter().filter_map(|&id| assets.sprite(id));
            sprites.into_iter().any(|sprite| sprite.filter == *filter)
        };
        let stopped = |filter: &FilterMode| {
            world
                .get_resource::<AtlasRegistry>()
                .and_then(|atlas| assets.sprite_id(atlas.owed(*filter)?))
                .is_some_and(|sprite| on_file.contains(&sprite))
        };
        let filters = [FilterMode::Nearest, FilterMode::Linear];
        (
            filters.into_iter().filter(stopped).collect(),
            filters.into_iter().filter(holds).collect(),
        )
    };
    let (albedo, sprites) = match prepare_reload(path, world) {
        Ok(Some(PreparedReload { albedo, sprites })) => (albedo, sprites),
        Ok(None) => return Ok(()),
        // Its maps are not what its cell was packed with. A repack reads
        // them as the manifest has them since, so every class with a sprite
        // on the file has one.
        Err(why) if !repack.is_empty() => {
            log::info!("{why:#}; repacking its file's sprites instead");
            repack = classes;
            (path.to_path_buf(), Vec::new())
        }
        Err(e) => return Err(e),
    };
    for (sprite, cut) in sprites {
        let id = sprite.id.as_str();
        let Some(mut cut) = cut else {
            log::error!(
                "Hot reload sprite '{id}': its frame leaves '{}'",
                albedo.display()
            );
            continue;
        };
        let Some((cell, page)) = &sprite.cell else {
            // A sprite the manifest added gets its first cell from the
            // repack its class is owed.
            let owed = world
                .get_resource::<AtlasRegistry>()
                .and_then(|atlas| atlas.owed(sprite.filter));
            if let Some(stopped_by) = owed {
                log::warn!(
                    "Hot reload sprite '{id}': in no atlas until '{stopped_by}' lets its class repack"
                );
            } else {
                log::error!(
                    "Hot reload sprite '{id}': no atlas-registry entry; keeping previous state"
                );
            }
            continue;
        };
        let Measured {
            size,
            alpha,
            drawn,
            kept,
        } = cut.pack_as(sprite.pack, sprite.filter);
        let [width, height] = size;
        if cut.width <= cell.width && cut.height <= cell.height {
            write_in_place(target, sprite.atlas, cell, &cut, sprite.lit);
            let uv = quad_uv(cell, *page, size, kept);
            let registry = world
                .get_resource_mut::<AssetRegistry>()
                .expect("AssetRegistry resource missing");
            registry.update_sprite_entry(id, sprite.atlas, uv, width, height);
            // The new pixels' alpha, measured again (redo 7.15), and the
            // box of them the cell now holds.
            registry.set_sprite_alpha(id, alpha);
            registry.set_sprite_drawn(id, drawn);
            registry.set_sprite_kept(id, kept);
            log::info!(
                "Hot-reloaded sprite '{id}' ({width}x{height}, {:?}) in-place",
                sprite.filter
            );
        } else {
            let (old_w, old_h) = sprite.size;
            log::warn!(
                "Sprite '{id}' grew ({old_w}x{old_h} → {width}x{height}) past its {}x{} cell; rebuilding {:?} atlas",
                cell.width,
                cell.height,
                sprite.filter
            );
            if !repack.contains(&sprite.filter) {
                repack.push(sprite.filter);
            }
        }
    }
    // Each, whatever the one before came to.
    let mut done = Ok(());
    for filter in repack {
        done = done.and(repack_filter(filter, world, target));
    }
    done
}

/// The reload's half before the upload (redo 7.9): the file at `path`
/// decoded once with the siblings given, and each sprite's pixels cut from
/// it by its frame (`None`, the whole file), `None` for a frame that leaves
/// the image. A sibling that fails goes to `report`.
pub(crate) fn reload_cuts(
    path: &Path,
    normal: Option<&Path>,
    emissive: Option<&Path>,
    rects: &[Option<[u32; 4]>],
    report: impl FnMut(&str, String),
) -> anyhow::Result<Vec<Option<Cut>>> {
    let file = DecodedFile::open(path, normal, emissive, report)?;
    Ok(rects.iter().map(|&rect| file.cut(rect)).collect())
}

/// Writes `cut` into its packed `cell` on page `atlas`: the image at the
/// cell's top-left and a transparent tail ([`quad_uv`]), and with `lit`,
/// flat-default normal and zero emissive cells under the siblings.
fn write_in_place(
    target: &mut dyn LoadTarget,
    atlas: TextureHandle,
    cell: &PackedSprite,
    cut: &Cut,
    lit: bool,
) {
    let (px, py, pw, ph) = (cell.x, cell.y, cell.width, cell.height);
    let cell_w = pw as usize;
    let cell_h = ph as usize;
    let nw = cut.width as usize;
    let nh = cut.height as usize;
    let mut canvas = vec![0u8; cell_w * cell_h * 4];
    blit_rows(&mut canvas, cell_w, (0, 0), &cut.rgba, nw, nh);
    target.write_subtexture(atlas, &canvas, px, py, pw, ph);
    if lit {
        let mut normal_cell = flat_normal_canvas(cell_w * cell_h);
        let mut emissive_cell = vec![0u8; cell_w * cell_h * 4];
        if let Some(normal) = &cut.normal {
            blit_rows(&mut normal_cell, cell_w, (0, 0), normal, nw, nh);
        }
        if let Some(emissive) = &cut.emissive {
            blit_rows(&mut emissive_cell, cell_w, (0, 0), emissive, nw, nh);
        }
        target.write_subtexture_lit(atlas, &normal_cell, &emissive_cell, px, py, pw, ph);
    }
}

/// What a repack needs of one registered sprite: its files, its frame, its
/// recipes (redo 8.3) and how it packs.
struct RepackEntry {
    id: String,
    path: PathBuf,
    normal_path: Option<PathBuf>,
    emissive_path: Option<PathBuf>,
    rect: Option<[u32; 4]>,
    recipes: MapRecipes,
    pack: Option<SpritePack>,
}

/// Repack one filter class; decode failure keeps last-known-good atlas, and
/// the class is owed the repack: the next reload of the files of the sprite
/// that stopped it, or of the manifest, tries again. A sprite with a recipe
/// derives its maps again from its cut (redo 8.3); one without a file,
/// `engine_white`, is on no page of the class and stays as it is.
pub fn rebuild_atlas_for_filter(
    filter: FilterMode,
    world: &mut World,
    renderer: &mut Renderer,
) -> anyhow::Result<()> {
    repack_filter(filter, world, renderer)
}

/// [`rebuild_atlas_for_filter`] on any load target.
pub(super) fn repack_filter(
    filter: FilterMode,
    world: &mut World,
    target: &mut dyn LoadTarget,
) -> anyhow::Result<()> {
    if world.get_resource::<AtlasRegistry>().is_none() {
        world.insert_resource(AtlasRegistry::default());
    }
    let owe = |world: &mut World, stopped_by: String| {
        world
            .resource_mut::<AtlasRegistry>()
            .set_owed(filter, Some(stopped_by));
    };
    let entries: Vec<RepackEntry> = {
        let registry = world
            .get_resource::<AssetRegistry>()
            .expect("AssetRegistry resource missing");
        let atlas_reg = world.get_resource::<AtlasRegistry>();
        registry
            .sprite_names()
            .filter_map(|id| {
                let asset = registry.get_sprite(id)?;
                if asset.filter == filter && !asset.path.as_os_str().is_empty() {
                    let recipes: MapRecipes = atlas_reg
                        .and_then(|ar| ar.recipes.get(id).cloned())
                        .unwrap_or_default();
                    // Redo 8.3: a recipe stands in its file's place, so a
                    // file the registry still names is not read.
                    Some(RepackEntry {
                        id: id.to_string(),
                        path: asset.path.clone(),
                        normal_path: asset
                            .normal_path
                            .clone()
                            .filter(|_| recipes.normal.is_none()),
                        emissive_path: asset
                            .emissive_path
                            .clone()
                            .filter(|_| recipes.emissive.is_none()),
                        rect: asset.rect,
                        recipes,
                        pack: atlas_reg.and_then(|ar| ar.pack_of(id)),
                    })
                } else {
                    None
                }
            })
            .collect()
    };

    if entries.is_empty() {
        let stale: Vec<TextureHandle> = world
            .get_resource_mut::<AtlasRegistry>()
            .map(|ar| {
                let stale = std::mem::take(ar.page_handles_mut(filter));
                for h in &stale {
                    ar.page_sizes.remove(h);
                }
                ar.set_owed(filter, None);
                stale
            })
            .unwrap_or_default();
        for h in stale {
            target.drop_texture(h);
        }
        return Ok(());
    }

    // Redo 7.9: each file decodes once, its sprites cut from it.
    let mut decoded: Vec<Decoded> = Vec::with_capacity(entries.len());
    let mut files: HashMap<(PathBuf, Option<PathBuf>, Option<PathBuf>), DecodedFile> =
        HashMap::new();
    for RepackEntry {
        id,
        path,
        normal_path,
        emissive_path,
        rect,
        recipes,
        pack,
    } in entries
    {
        let key = (path.clone(), normal_path.clone(), emissive_path.clone());
        if !files.contains_key(&key) {
            let file = match DecodedFile::open(
                &path,
                normal_path.as_deref(),
                emissive_path.as_deref(),
                |field, why| {
                    log::error!(
                        "Rebuild {filter:?} atlas: sprite '{id}' {field} {why}; keeping previous atlas"
                    );
                },
            ) {
                Ok(file) => file,
                Err(e) => {
                    log::error!(
                        "Rebuild {:?} atlas: decode '{}' ({}) failed: {e}; keeping previous atlas",
                        filter,
                        id,
                        path.display()
                    );
                    owe(world, id);
                    return Ok(());
                }
            };
            files.insert(key.clone(), file);
        }
        // Redo 8.3: a frame its file no longer holds (an Aseprite frame
        // or a sheet cell the file dropped, kept stale) packs clear, so the
        // rest of the class still repacks.
        let mut cut = files[&key].cut(rect).unwrap_or_else(|| {
            log::warn!(
                "Rebuild {filter:?} atlas: sprite '{id}''s frame leaves '{}'; it draws clear",
                path.display()
            );
            let [_, _, width, height] = rect.unwrap_or_default();
            Cut::clear(
                width,
                height,
                normal_path.is_some(),
                emissive_path.is_some(),
            )
        });
        // Redo 8.3: a recipe derives the maps from the cut alone.
        cut.derive(&recipes);
        if (normal_path.is_some() && cut.normal.is_none())
            || (emissive_path.is_some() && cut.emissive.is_none())
        {
            owe(world, id.clone());
            anyhow::bail!(
                "Rebuild {filter:?} atlas: sprite '{id}' has an invalid lit sibling; keeping previous atlas"
            );
        }
        let measured = cut.pack_as(pack, filter);
        let lit = cut.normal.is_some();
        decoded.push(Decoded {
            id,
            path,
            width: cut.width,
            height: cut.height,
            pack,
            measured,
            rgba: cut.rgba,
            normal_path: if lit { normal_path } else { None },
            emissive_path: if lit { emissive_path } else { None },
            emissive_rgba: if lit { cut.emissive } else { None },
            normal_rgba: cut.normal,
            recipes,
            nine_slice: None,
            rect: None,
            anchor: None,
            points: BTreeMap::new(),
            boxes: BTreeMap::new(),
            place: None,
        });
    }
    drop(files);

    let max_dim = target.max_2d_texture_dimension();
    if let (_, Some((id, why))) = pack_inputs(&decoded, max_dim) {
        log::error!("Rebuild {filter:?} atlas: {why}; keeping previous atlas");
        owe(world, id.to_string());
        return Ok(());
    }
    let (pack, canvases) = pack_pages(&decoded, max_dim);

    let mut atlas_registry = world
        .get_resource_mut::<AtlasRegistry>()
        .map(std::mem::take)
        .unwrap_or_default();
    let old_handles: Vec<TextureHandle> = atlas_registry.page_handles(filter).to_vec();

    let mut new_handles: Vec<TextureHandle> = Vec::with_capacity(pack.pages.len());
    for i in 0..pack.pages.len() {
        if i < old_handles.len() {
            new_handles.push(old_handles[i]);
        } else {
            new_handles.push(target.allocate_texture_handle());
        }
    }
    for &h in old_handles.iter().skip(new_handles.len()) {
        target.drop_texture(h);
        atlas_registry.page_sizes.remove(&h);
    }

    let by_id: HashMap<&str, &Decoded> = decoded.iter().map(|d| (d.id.as_str(), d)).collect();
    upload_pages(target, &new_handles, &pack, &canvases, filter);

    {
        let registry = world
            .get_resource_mut::<AssetRegistry>()
            .expect("AssetRegistry resource missing");
        for packed in &pack.sprites {
            let src = by_id[packed.id.as_str()];
            let Measured {
                size,
                alpha,
                drawn,
                kept,
            } = src.measured;
            registry.update_sprite_entry(
                &src.id,
                new_handles[packed.page as usize],
                quad_uv(packed, pack.pages[packed.page as usize], size, kept),
                size[0],
                size[1],
            );
            registry.set_sprite_alpha(&src.id, alpha);
            registry.set_sprite_drawn(&src.id, drawn);
            registry.set_sprite_kept(&src.id, kept);
            // Rebuild lit-atlas marker after a repack.
            let lit_atlas = if src.normal_rgba.is_some() {
                Some(new_handles[packed.page as usize])
            } else {
                None
            };
            registry.update_sprite_lit_atlas(&src.id, lit_atlas);
        }
    }

    for packed in &pack.sprites {
        atlas_registry
            .packed
            .insert(packed.id.clone(), packed.clone());
    }
    for (handle, page) in new_handles.iter().zip(&pack.pages) {
        atlas_registry.page_sizes.insert(*handle, *page);
    }
    *atlas_registry.page_handles_mut(filter) = new_handles;
    atlas_registry.set_owed(filter, None);

    world.insert_resource(atlas_registry);
    Ok(())
}
