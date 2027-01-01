//! Sprite atlases: decode, pack and upload at load, in-place hot reload of a
//! sprite that fits its packed cell, and repack of one filter class. A file
//! decodes once however many sprites it backs: a sheet's frames are cut from
//! it as their own images would be (redo 7.9). An Aseprite file decodes
//! to a strip of its frames composed side by side, cut as a sheet is (redo
//! 8.3). A sprite whose entry gives a recipe derives its normal map or
//! emissive mask from its own cut, and the map goes up the path a decoded
//! sibling takes (redo 8.3). A sprite whose entry packs it by its drawn box
//! keeps that box of its cut alone, on pages of such sprites, and registers
//! at its whole size. Lit and under a nearest filter, such a sprite goes up
//! as words of the class's palettes, 4 bytes a texel in place of 12, while
//! they have room for what it brings ([`PagePalettes`]). A load and a repack
//! hold what waits for a page and no more: once the pictures of a kind fill
//! one it is drawn, uploaded a part at a time and let go ([`Class`]). Their
//! files decode on the systems' map workers, some ahead of their turn, where
//! the World has them ([`Files`]).

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::ops::Range;
use std::path::{Path, PathBuf};

use tungsten_core::assets::aseprite;
use tungsten_core::assets::atlas::pack_shelf_held;
use tungsten_core::assets::manifest::{ResolvedSprite, SpritePack, is_aseprite_path};
use tungsten_core::assets::{
    AtlasPage, FilterMode, MapRecipes, PackInput, PackedSprite, ResolvedManifest, TextureHandle,
    UvRect, drawn_box, oversized, pack_shelf,
};
use tungsten_core::workers::{self, SystemWorkers};
use tungsten_core::{AssetRegistry, SpriteAlpha, World};
use tungsten_render::sprite::PageKind;
use tungsten_render::{PagePalettes, Renderer};

use super::{LoadTarget, PageTarget};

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
    /// What the words of palette pages number, from the first picture on
    /// that goes on one.
    pub(super) palettes: Option<Palettes>,
    /// Which pages are palette pages.
    palette_pages: HashSet<TextureHandle>,
}

/// The palettes of every palette page: one set for all of them, as the
/// renderer holds one, and how much of it the renderer has. A load, a repack
/// and a reload all add to this one and take nothing from it, so a word on a
/// page keeps its meaning, whichever of them fails.
#[derive(Debug, Default)]
pub(super) struct Palettes {
    pub(super) set: PagePalettes,
    pub(super) written: [usize; 2],
}

impl Palettes {
    /// Gives `target` what it lacks of the set.
    fn write(&mut self, target: &mut dyn PageTarget) {
        target.write_palettes(&self.set, self.written);
        self.written = self.set.counts();
    }
}

/// `world`'s palettes, for a load to add to.
pub(super) fn palettes_of(world: &mut World) -> &mut Option<Palettes> {
    if world.get_resource::<AtlasRegistry>().is_none() {
        world.insert_resource(AtlasRegistry::default());
    }
    &mut world.resource_mut::<AtlasRegistry>().palettes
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

    /// Holds `pages` as `filter`'s live ones.
    fn set_pages(&mut self, filter: FilterMode, pages: &[(TextureHandle, AtlasPage, PageKind)]) {
        for &(page, size, kind) in pages {
            self.page_sizes.insert(page, size);
            if kind == PageKind::Palette {
                self.palette_pages.insert(page);
            } else {
                self.palette_pages.remove(&page);
            }
        }
        *self.page_handles_mut(filter) = pages.iter().map(|page| page.0).collect();
    }

    /// Makes `cut` what page `page` holds of it: on a palette page its words
    /// in its picture's place, and no maps, `target` given what the palettes
    /// lacked of it. False when they have no room for that.
    fn fit(&mut self, page: TextureHandle, cut: &mut Cut, target: &mut dyn PageTarget) -> bool {
        if !self.palette_pages.contains(&page) {
            return true;
        }
        let (Some(palettes), Some(normal)) = (&mut self.palettes, cut.normal.take()) else {
            return false;
        };
        let glow = cut.emissive.take();
        let Some(words) = palettes.set.pack(&cut.rgba, &normal, glow.as_deref()) else {
            return false;
        };
        cut.rgba = words;
        palettes.write(target);
        true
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
    filter: FilterMode,
    /// Its pixels' size, the whole sprite's or its kept box's.
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    /// M29 decoded sibling normal-map RGBA, dimensions == albedo.
    normal_rgba: Option<Vec<u8>>,
    /// M29 decoded sibling emissive RGB-promoted to RGBA, dimensions == albedo.
    emissive_rgba: Option<Vec<u8>>,
    /// Redo 7.15: what its whole cut holds, measured where it was cut from
    /// its file, while its pixels are warm; the pack registers it. A measure
    /// inside the pack reads every sprite's pixels cold and lengthens the
    /// load's longest slice.
    measured: Measured,
    /// Whether it ends the repack it is for: a map its entry names did not
    /// decode.
    lost: bool,
    /// Its words and what they bring, where a worker packed it for a palette
    /// page ahead of its turn ([`PagePalettes::pack_ahead`]): its texels are
    /// let go.
    ahead: Option<(Vec<u8>, [Vec<u64>; 2])>,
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
    /// Its normal map, when it goes on a palette page if there is room: lit,
    /// packed by its drawn box and under a nearest filter.
    fn for_palettes(&self) -> Option<&Vec<u8>> {
        let chosen = self.measured.kept.is_some() && self.filter == FilterMode::Nearest;
        self.normal_rgba.as_ref().filter(|_| chosen)
    }

    /// Packs it ahead of its turn against `set` and lets its texels go. What
    /// `set` has no room for keeps them, and is refused when its turn comes.
    fn pack_ahead(&mut self, set: &PagePalettes) {
        let glow = self.emissive_rgba.as_deref();
        let words = |normal: &Vec<u8>| set.pack_ahead(&self.rgba, normal, glow);
        self.ahead = self.for_palettes().and_then(words);
        if self.ahead.is_some() {
            let maps = [&mut self.normal_rgba, &mut self.emissive_rgba];
            let maps = maps.into_iter().flatten().chain([&mut self.rgba]);
            maps.for_each(|texels| *texels = Vec::new());
        }
    }

    /// Its picture, as the pack draws it, and its size.
    #[cfg(test)]
    pub(super) fn picture(&self) -> (&[u8], [u32; 2]) {
        (&self.rgba, [self.width, self.height])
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

/// One file's sprites decoded: the file once, each sprite cut from it. For a
/// `repack` a frame its file no longer holds (an Aseprite frame or a sheet
/// cell the file dropped, kept stale) is clear, so the rest of the class
/// still repacks (redo 8.3); a load fails by one.
pub(super) fn decode_file_sprites(
    sprites: &[(&String, &ResolvedSprite)],
    repack: bool,
) -> anyhow::Result<Vec<Decoded>> {
    let (first_id, first) = sprites[0];
    let then = if repack {
        "keeping previous atlas"
    } else {
        "sprite stays unlit"
    };
    let file = DecodedFile::open(
        &first.path,
        first.normal_path.as_deref(),
        first.emissive_path.as_deref(),
        |field, why| log::error!("sprite '{first_id}' {field} {why}; {then}"),
    )
    .map_err(|e| anyhow::anyhow!("Failed to decode '{}': {}", first.path.display(), e))?;
    let decoded = |id: &String, sprite: &ResolvedSprite, mut cut: Cut| {
        let lost = (sprite.normal_path.is_some() && cut.normal.is_none())
            || (sprite.emissive_path.is_some() && cut.emissive.is_none());
        let lost = repack && lost;
        // Redo 8.3: a recipe derives the maps from this sprite's cut alone.
        cut.derive(&sprite.recipes);
        let measured = cut.pack_as(sprite.pack, sprite.filter);
        // M29: emissive without normal stays unlit; lit-path requires a normal.
        let lit = cut.normal.is_some();
        Decoded {
            id: id.clone(),
            filter: sprite.filter,
            width: cut.width,
            height: cut.height,
            measured,
            rgba: cut.rgba,
            emissive_rgba: if lit { cut.emissive } else { None },
            normal_rgba: cut.normal,
            lost,
            ahead: None,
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
            let cut = file.cut(sprite.rect).or_else(|| {
                let [_, _, width, height] = sprite.rect.filter(|_| repack)?;
                let path = sprite.path.display();
                log::warn!("sprite '{id}''s frame leaves '{path}'; it draws clear");
                let normal = sprite.normal_path.is_some();
                let emissive = sprite.emissive_path.is_some();
                Some(Cut::clear(width, height, normal, emissive))
            });
            let cut = cut.ok_or_else(|| {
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

/// `ids` and their entries in `manifest`.
fn entries_of<'a>(
    manifest: &'a ResolvedManifest,
    ids: &'a [String],
) -> Vec<(&'a String, &'a ResolvedSprite)> {
    ids.iter().map(|id| (id, &manifest.sprites[id])).collect()
}

/// About what the files decoded ahead hold for each of the workers, in bytes.
const AHEAD: u64 = 10 << 20;

/// How many files' headers are read at a time to tell what they hold.
const HEADERS: usize = 384;

/// What `sprites`' file holds decoded, in bytes: the picture, each sprite's
/// cut of it, and the maps of each. An Aseprite file, which is composed from
/// its layers and not read by `image`, counts as more than any batch may hold,
/// so it decodes alone.
fn decoded_bytes(sprites: &[(&String, &ResolvedSprite)]) -> u64 {
    let (_, first) = sprites[0];
    if is_aseprite_path(&first.path) {
        return u64::MAX;
    }
    // A file that does not open fails when it is decoded.
    let (width, height) = image::image_dimensions(&first.path).unwrap_or_default();
    let bytes = |[width, height]: [u32; 2], maps: [bool; 2]| {
        let texels = u64::from(width).saturating_mul(u64::from(height));
        texels.saturating_mul(4 + 4 * maps.map(u64::from).iter().sum::<u64>())
    };
    let cuts = sprites.iter().map(|(_, sprite)| {
        let size = sprite.rect.map_or([width, height], |[_, _, w, h]| [w, h]);
        let normal = sprite.normal_path.is_some() || sprite.recipes.normal.is_some();
        let emissive = sprite.emissive_path.is_some() || sprite.recipes.emissive.is_some();
        bytes(size, [normal, emissive])
    });
    let cuts = cuts.fold(0, u64::saturating_add);
    // A sprite that is its whole file takes the file's texels as they are.
    if sprites.len() == 1 && first.rect.is_none() {
        return cuts;
    }
    let maps = [first.normal_path.is_some(), first.emissive_path.is_some()];
    cuts.saturating_add(bytes([width, height], maps))
}

/// The image files of a load or a repack on their way from the disk, in the
/// order their pictures go to their pages. Where the World has map workers
/// that fork (`D-311`), the files after the next one decode with it, a file
/// a participant at a time, and wait here: as many as hold about [`AHEAD`]
/// for each. What comes of them, and the first that fails, is what decoding
/// each at its turn gives.
pub(super) struct Files {
    /// Each file's sprites by ID.
    pub(super) sprites: Vec<Vec<String>>,
    repack: bool,
    /// The file whose turn is next.
    next: usize,
    /// What each file holds decoded, of those whose header was read.
    bytes: Vec<u64>,
    /// The files decoded ahead, from the next one on.
    ready: VecDeque<anyhow::Result<Vec<Decoded>>>,
    /// The palettes' counts when those were packed against them.
    ends: [usize; 2],
}

/// What the workers read while files decode ahead, lent to them by value.
struct Batch {
    manifest: ResolvedManifest,
    sprites: Vec<Vec<String>>,
    repack: bool,
    palettes: Palettes,
    /// The file that the map's first item stands for.
    first: usize,
}

impl Batch {
    fn bytes(&self, files: Range<usize>, out: &mut Vec<u64>) {
        let sprites = self.sprites[self.first..][files].iter();
        out.extend(sprites.map(|ids| decoded_bytes(&entries_of(&self.manifest, ids))));
    }

    fn decode(&self, files: Range<usize>, out: &mut Vec<anyhow::Result<Vec<Decoded>>>) {
        for ids in &self.sprites[self.first..][files] {
            let mut pictures = decode_file_sprites(&entries_of(&self.manifest, ids), self.repack);
            let taken = pictures.iter_mut().flatten().filter(|one| !one.lost);
            taken.for_each(|picture| picture.pack_ahead(&self.palettes.set));
            out.push(pictures);
        }
    }
}

impl Files {
    /// The files of `manifest`'s sprites, for a load or a `repack`.
    pub(super) fn new(manifest: &ResolvedManifest, repack: bool) -> Self {
        let sprites = sprites_by_file(manifest).into_iter();
        let ids = |file: Vec<(&String, _)>| file.into_iter().map(|(id, _)| id.clone()).collect();
        Self {
            sprites: sprites.map(ids).collect(),
            repack,
            next: 0,
            bytes: Vec::new(),
            ready: VecDeque::new(),
            ends: [0; 2],
        }
    }

    /// How many files wait, decoded ahead of their turn.
    #[cfg(test)]
    pub(super) fn ahead(&self) -> usize {
        self.ready.len()
    }

    /// The pictures of file `file`, whose sprites are in `manifest`, which the
    /// files were made of. They are asked for in order, and one that is asked
    /// for again, after an error, is decoded again.
    pub(super) fn decode(
        &mut self,
        file: usize,
        manifest: &mut ResolvedManifest,
        world: &mut World,
    ) -> anyhow::Result<Vec<Decoded>> {
        if file != self.next {
            self.ready.clear();
            self.next = file;
        }
        if self.ready.is_empty() && workers::forks(world, self.sprites.len() - file, 1, 2) {
            self.decode_ahead(manifest, world);
        }
        self.next += 1;
        let mut ready = self.ready.pop_front();
        // The pictures packed ahead join the palettes in turn. Once one has
        // no room left the file is decoded again, and its pictures are taken
        // from that one read as they are where nothing forks.
        let joins = |picture: &mut Decoded| {
            let Some((words, lacked)) = &mut picture.ahead else {
                return true;
            };
            let palettes = palettes_of(world).get_or_insert_default();
            palettes.set.merge(words, lacked, self.ends)
        };
        if let Some(Ok(pictures)) = &mut ready
            && !pictures.iter_mut().all(joins)
        {
            ready = None;
        }
        ready.unwrap_or_else(|| {
            let sprites = entries_of(manifest, &self.sprites[file]);
            decode_file_sprites(&sprites, self.repack)
        })
    }

    /// Decodes the next file on the workers, and with it those after it that
    /// keep to [`AHEAD`].
    fn decode_ahead(&mut self, manifest: &mut ResolvedManifest, world: &mut World) {
        let workers = world.get_resource::<SystemWorkers>();
        let most = AHEAD * workers.map_or(1, SystemWorkers::participants) as u64;
        let palettes = palettes_of(world).take();
        let begun = palettes.is_some();
        let mut batch = Batch {
            manifest: std::mem::take(manifest),
            sprites: std::mem::take(&mut self.sprites),
            repack: self.repack,
            palettes: palettes.unwrap_or_default(),
            first: 0,
        };
        self.ends = batch.palettes.set.counts();
        let (mut end, mut held) = (self.next, 0_u64);
        while end < batch.sprites.len() {
            while self.bytes.len() <= end {
                batch.first = self.bytes.len();
                let some = HEADERS.min(batch.sprites.len() - batch.first);
                batch = workers::map(world, batch, some, 16, 2, &mut self.bytes, Batch::bytes);
            }
            held = held.saturating_add(self.bytes[end]);
            if held > most && end > self.next {
                break;
            }
            end += 1;
        }
        batch.first = self.next;
        let (mut ready, files) = (Vec::new(), end - self.next);
        batch = workers::map(world, batch, files, 1, 2, &mut ready, Batch::decode);
        self.ready = ready.into();
        *manifest = batch.manifest;
        self.sprites = batch.sprites;
        *palettes_of(world) = begun.then_some(batch.palettes);
    }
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

/// A flat normal map's texel: tangent-space (0.5, 0.5, 1.0).
const FLAT_NORMAL: [u8; 4] = [128, 128, 255, 255];

/// Flat-normal RGBA canvas of `texels` texels.
fn flat_normal_canvas(texels: usize) -> Vec<u8> {
    FLAT_NORMAL.repeat(texels)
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

/// The pictures that may share a page. What packs whole has pages of powers
/// of two, as it had before a sprite could choose. What packs by its drawn
/// box has pages as high as what they hold: the lit's palette pages, or with
/// maps for a linear one and one the palettes have no room for, and the
/// rest's without, so no plain picture carries maps for a lit one's sake.
#[derive(Clone, Copy, PartialEq)]
enum Group {
    Whole,
    Palette,
    DrawnLit,
    DrawnPlain,
}

/// A picture on its way to a page, and then on it.
struct Waiting {
    id: String,
    measured: Measured,
    lit: bool,
    /// Its cell's size.
    size: [u32; 2],
    /// Where its texels start in each of its [`Store`]'s buffers that has any.
    at: [Option<usize>; 3],
}

/// The pictures of one group that wait for a page.
#[derive(Default)]
struct Store {
    waiting: Vec<Waiting>,
    /// Their texels end to end, a buffer a map: the pictures, the normal
    /// maps, the emissive masks. A buffer this large goes back to the system
    /// when it is let go, where one a picture would stay with the allocator.
    texels: [Vec<u8>; 3],
    /// The texels their cells take, each with the padding beside it.
    cells: u64,
}

impl Store {
    /// Puts `picture`, and the texels of each map it has, at the end.
    fn push(&mut self, mut picture: Waiting, maps: [Option<&[u8]>; 3]) {
        for ((at, texels), map) in picture.at.iter_mut().zip(&mut self.texels).zip(maps) {
            *at = map.map(|map| {
                texels.extend_from_slice(map);
                texels.len() - map.len()
            });
        }
        let [width, height] = picture.size.map(u64::from);
        self.cells += (width + 1) * (height + 1);
        self.waiting.push(picture);
    }
}

/// One filter class on its way to its pages, a load's or a repack's: what
/// waits for a page, a store a [`Group`]; the pages drawn; and the pictures
/// on them, a cell's `page` being its page's place here.
#[derive(Default)]
pub(super) struct Class {
    stores: [Store; 4],
    pages: Vec<(TextureHandle, AtlasPage, PageKind)>,
    placed: Vec<(Waiting, PackedSprite)>,
    /// The pictures that the palettes had no room for.
    refused: usize,
}

impl Class {
    /// Takes `picture` in with its group, and once the group's cells pass a
    /// page's area draws its full pages on `target`. What goes on a palette
    /// page adds what it brings to `palettes`. A picture larger than a page
    /// holds is refused: its ID, and why.
    fn take(
        &mut self,
        mut picture: Decoded,
        palettes: &mut Option<Palettes>,
        target: &mut dyn PageTarget,
    ) -> Result<(), (String, String)> {
        let side = target.max_2d_texture_dimension();
        let too_large = pack_inputs([&picture], side).1.map(|(_, why)| why);
        if let Some(why) = too_large {
            return Err((picture.id, why));
        }
        let ahead = picture.ahead.take().map(|(words, _)| words);
        let (normal, emissive) = (&picture.normal_rgba, &picture.emissive_rgba);
        let (lit, cut) = (normal.is_some(), picture.measured.kept.is_some());
        let words = ahead.or_else(|| {
            let normal = picture.for_palettes()?;
            let set = &mut palettes.get_or_insert_default().set;
            let words = set.pack(&picture.rgba, normal, emissive.as_deref());
            self.refused += usize::from(words.is_none());
            words
        });
        let group = match (cut, lit) {
            (false, _) => Group::Whole,
            (true, true) if words.is_some() => Group::Palette,
            (true, true) => Group::DrawnLit,
            (true, false) => Group::DrawnPlain,
        };
        let maps = match &words {
            Some(words) => [Some(words), None, None],
            None => [Some(&picture.rgba), normal.as_ref(), emissive.as_ref()],
        };
        let waiting = Waiting {
            id: picture.id,
            measured: picture.measured,
            lit,
            size: [picture.width, picture.height],
            at: [None; 3],
        };
        let kept = maps.map(|map| map.filter(|_| target.draws()).map(Vec::as_slice));
        let store = &mut self.stores[group as usize];
        store.push(waiting, kept);
        if store.cells > u64::from(side).pow(2) {
            self.draw(group, picture.filter, false, palettes, target);
        }
        #[cfg(test)]
        target.holds(picture.filter, self.held());
        Ok(())
    }

    /// Draws what still waits: the class is whole.
    fn finish(
        &mut self,
        filter: FilterMode,
        palettes: &mut Option<Palettes>,
        target: &mut dyn PageTarget,
    ) {
        for group in [
            Group::Whole,
            Group::Palette,
            Group::DrawnLit,
            Group::DrawnPlain,
        ] {
            self.draw(group, filter, true, palettes, target);
        }
        #[cfg(test)]
        target.holds(filter, self.held());
    }

    /// Shelves `group`'s pictures and draws their pages on `target`: all but
    /// the last, which may have room yet and whose pictures wait on, or with
    /// `rest` that one too.
    fn draw(
        &mut self,
        group: Group,
        filter: FilterMode,
        rest: bool,
        palettes: &mut Option<Palettes>,
        target: &mut dyn PageTarget,
    ) {
        let store = std::mem::take(&mut self.stores[group as usize]);
        let inputs = store.waiting.iter().map(|picture| PackInput {
            id: &picture.id,
            width: picture.size[0],
            height: picture.size[1],
        });
        let (inputs, side) = (
            inputs.collect::<Vec<_>>(),
            target.max_2d_texture_dimension(),
        );
        let pack = if group == Group::Whole {
            pack_shelf(&inputs, side, 1)
        } else {
            pack_shelf_held(&inputs, side, 1)
        };
        let first = self.pages.len() as u32;
        let drawn = pack.pages.len() - usize::from(!rest);
        for (index, &size) in pack.pages[..drawn].iter().enumerate() {
            let pictures = store.waiting.iter().zip(&pack.sprites);
            let pictures: Vec<_> = pictures
                .filter(|(_, cell)| cell.page as usize == index)
                .collect();
            // Of whole pictures, a page carries maps when one on it is lit.
            let kind = if group == Group::Palette {
                PageKind::Palette
            } else if pictures.iter().any(|(picture, _)| picture.lit) {
                PageKind::Lit
            } else {
                PageKind::Plain
            };
            let page = target.allocate_texture_handle();
            target.open_page(page, kind, size.width, size.height, filter);
            if target.draws() {
                draw_page((page, size, kind), &pictures, &store.texels, target);
                if let (Group::Palette, Some(palettes)) = (group, &mut *palettes) {
                    palettes.write(target);
                    target.finish_uploads();
                }
            }
            self.pages.push((page, size, kind));
        }
        for (picture, mut cell) in store.waiting.into_iter().zip(pack.sprites) {
            if cell.page as usize >= drawn {
                let bytes = cell.width as usize * cell.height as usize * 4;
                let maps = [0, 1, 2].map(|map| {
                    let at = picture.at[map]?;
                    Some(&store.texels[map][at..at + bytes])
                });
                self.stores[group as usize].push(picture, maps);
            } else {
                cell.page += first;
                self.placed.push((picture, cell));
            }
        }
    }

    /// Drops the pages drawn so far, when the class fails.
    fn drop_pages(&self, target: &mut dyn PageTarget) {
        for &(page, ..) in &self.pages {
            target.drop_texture(page);
        }
    }

    /// What the log says past the number of its pages: how many are palette
    /// pages, when one is, and how many sprites the palettes refused.
    fn palette_note(&self) -> String {
        let pages = self.pages.iter();
        let pages = match pages.filter(|page| page.2 == PageKind::Palette).count() {
            0 => String::new(),
            1 => ", 1 of them a palette page".to_string(),
            several => format!(", {several} of them palette pages"),
        };
        match self.refused {
            0 => pages,
            refused => format!("{pages}; sprites the palettes had no room for: {refused}"),
        }
    }

    /// The texels of every picture that waits.
    #[cfg(test)]
    fn held(&self) -> usize {
        let stores = self.stores.iter();
        stores.map(|store| store.texels[0].len() / 4).sum()
    }
}

/// The rows of a page drawn at a time: 16 MiB a map, on the widest.
const BAND: u32 = 512;

/// Draws `pictures` into their cells of a page, from the maps in `texels`:
/// [`BAND`] rows at a time, the picture and then a lit page's maps, each
/// part's staging copy let go before the next is drawn. Where a page holds
/// nothing it is clear, its normal flat and its glow dark.
fn draw_page(
    (page, size, kind): (TextureHandle, AtlasPage, PageKind),
    pictures: &[(&Waiting, &PackedSprite)],
    texels: &[Vec<u8>; 3],
    target: &mut dyn PageTarget,
) {
    let (width, lit) = (size.width as usize, kind == PageKind::Lit);
    // Map `map` of every picture where it falls in `part`, whose first row
    // is `top`, over `blank`.
    let draw = |map: usize, blank: [u8; 4], part: &mut [u8], top: u32| {
        part.as_chunks_mut().0.fill(blank);
        let end = top + (part.len() / (width * 4)) as u32;
        for (picture, cell) in pictures {
            let (from, to) = (cell.y.max(top), (cell.y + cell.height).min(end));
            if let Some(at) = picture.at[map].filter(|_| from < to) {
                let row = cell.width as usize;
                let src = &texels[map][at + (from - cell.y) as usize * row * 4..];
                let at = (cell.x as usize, (from - top) as usize);
                blit_rows(part, width, at, src, row, (to - from) as usize);
            }
        }
    };
    let bytes = |rows: u32| width * rows as usize * 4;
    let mut part = vec![0; bytes(BAND.min(size.height))];
    let mut glow = vec![0; if lit { part.len() } else { 0 }];
    for top in (0..size.height).step_by(BAND as usize) {
        let rows = BAND.min(size.height - top);
        let part = &mut part[..bytes(rows)];
        draw(0, [0; 4], part, top);
        target.write_subtexture(page, part, 0, top, size.width, rows);
        target.finish_uploads();
        if lit {
            let glow = &mut glow[..bytes(rows)];
            draw(1, FLAT_NORMAL, part, top);
            draw(2, [0; 4], glow, top);
            target.write_subtexture_lit(page, part, glow, 0, top, size.width, rows);
            target.finish_uploads();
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

/// A target that lists the pages of a load and draws none.
#[cfg(any(test, feature = "testing"))]
struct ListedPages {
    side: u32,
    pages: Vec<(AtlasPage, FilterMode, PageKind)>,
}

#[cfg(any(test, feature = "testing"))]
impl PageTarget for ListedPages {
    fn draws(&self) -> bool {
        false
    }
    fn max_2d_texture_dimension(&self) -> u32 {
        self.side
    }
    fn allocate_texture_handle(&mut self) -> TextureHandle {
        TextureHandle(self.pages.len() as u32)
    }
    fn upload_texture(&mut self, _: TextureHandle, _: &[u8], _: u32, _: u32, _: FilterMode) {}
    fn open_page(
        &mut self,
        _: TextureHandle,
        kind: PageKind,
        width: u32,
        height: u32,
        filter: FilterMode,
    ) {
        self.pages.push((AtlasPage { width, height }, filter, kind));
    }
    fn write_palettes(&mut self, _: &PagePalettes, _: [usize; 2]) {}
    fn write_subtexture(&mut self, _: TextureHandle, _: &[u8], _: u32, _: u32, _: u32, _: u32) {}
    fn write_subtexture_lit(
        &mut self,
        _: TextureHandle,
        _: &[u8],
        _: &[u8],
        _: u32,
        _: u32,
        _: u32,
        _: u32,
    ) {
    }
    fn finish_uploads(&mut self) {}
    fn move_page(&mut self, _: TextureHandle, _: TextureHandle) {}
    fn drop_texture(&mut self, _: TextureHandle) {}
}

/// The pages a load would pack `manifest`'s sprites on, none larger than
/// `max_dim` a side, with each one's filter and kind. No page is drawn, and
/// a file's texels are let go before the next is read.
/// With `drawn` every sprite that may packs by its drawn box, whatever its
/// entry says: all but one with insets and an Aseprite file's frames.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn art_pages(
    manifest: &ResolvedManifest,
    max_dim: u32,
    drawn: bool,
) -> anyhow::Result<Vec<(AtlasPage, FilterMode, PageKind)>> {
    let (mut classes, mut palettes) = (<[Class; 2]>::default(), None);
    let mut listed = ListedPages {
        side: max_dim,
        pages: Vec::new(),
    };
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
        let pictures = decode_file_sprites(&sprites, false)?;
        for entry in &pictures {
            // A load says so in its log alone and draws the sprite without:
            // with no normals on a page a third the size, and with no glow
            // its colors are not in the palettes.
            let (sprite, lit) = (&manifest.sprites[&entry.id], entry.normal_rgba.is_some());
            let missing = match (&sprite.normal_path, &sprite.emissive_path) {
                (Some(map), _) if !lit => Some((map, "normal map")),
                (_, Some(map)) if lit && entry.emissive_rgba.is_none() => {
                    Some((map, "emissive mask"))
                }
                _ => None,
            };
            if let Some((map, what)) = missing {
                let (map, id) = (map.display(), &entry.id);
                anyhow::bail!("Failed to load '{map}', the {what} of sprite '{id}'");
            }
        }
        take_file(&mut classes, Ok(pictures), &mut palettes, &mut listed)?;
    }
    for (filter, class) in [FilterMode::Nearest, FilterMode::Linear]
        .iter()
        .zip(&mut classes)
    {
        class.finish(*filter, &mut palettes, &mut listed);
    }
    Ok(listed.pages)
}

/// Takes in the pictures that one file `decoded` to, each with its filter's
/// class. A file that did not decode, or a picture larger than a page holds,
/// ends the load: the pages drawn so far are dropped, and none of their
/// sprites registers.
pub(super) fn take_file(
    classes: &mut [Class; 2],
    decoded: anyhow::Result<Vec<Decoded>>,
    palettes: &mut Option<Palettes>,
    target: &mut dyn PageTarget,
) -> anyhow::Result<()> {
    let taken = decoded.and_then(|pictures| {
        pictures.into_iter().try_for_each(|picture| {
            let class = &mut classes[usize::from(picture.filter == FilterMode::Linear)];
            let taken = class.take(picture, palettes, target);
            taken.map_err(|(_, why)| anyhow::anyhow!("Failed to pack sprites: {why}"))
        })
    });
    if taken.is_err() {
        for class in std::mem::take(classes) {
            class.drop_pages(target);
        }
    }
    taken
}

/// Registers the sprites of `class`, whose pages are all drawn, each as its
/// entry in `sprites` has it.
fn register_class(
    filter: FilterMode,
    class: &Class,
    sprites: &HashMap<String, ResolvedSprite>,
    registry: &mut AssetRegistry,
    atlas_registry: &mut AtlasRegistry,
) {
    for (src, packed) in &class.placed {
        let sprite = &sprites[&src.id];
        let Measured {
            size,
            alpha,
            drawn,
            kept,
        } = src.measured;
        let (atlas, page, _) = class.pages[packed.page as usize];
        let uv = quad_uv(packed, page, size, kept);
        // Lit by its normal map, a decoded sibling's or a recipe's (redo 8.3).
        let lit_atlas = src.lit.then_some(atlas);
        registry.register_sprite(
            src.id.clone(),
            filter,
            size[0],
            size[1],
            sprite.path.clone(),
            atlas,
            uv,
            sprite.normal_path.clone().filter(|_| src.lit),
            sprite.emissive_path.clone().filter(|_| src.lit),
            lit_atlas,
        );
        // Redo 7.15: what its alpha channel holds, and where, measured at
        // its decode.
        registry.set_sprite_alpha(&src.id, alpha);
        registry.set_sprite_drawn(&src.id, drawn);
        registry.set_sprite_kept(&src.id, kept);
        atlas_registry.set_pack(&src.id, sprite.pack);
        // M46: the manifest's nine-slice insets, carried onto the asset.
        if sprite.nine_slice.is_some() {
            registry.set_sprite_nine_slice(&src.id, sprite.nine_slice);
        }
        // Redo 7.9: a sheet frame's place and the anchor.
        if sprite.rect.is_some() || sprite.anchor.is_some() {
            registry.set_sprite_frame(&src.id, sprite.rect, sprite.anchor);
        }
        // Redo 7.10p: its named points.
        if !sprite.points.is_empty() {
            registry.set_sprite_points(&src.id, sprite.points.clone());
        }
        // Redo 8.3: its named boxes.
        if !sprite.boxes.is_empty() {
            registry.set_sprite_boxes(&src.id, sprite.boxes.clone());
        }
        registry.set_sprite_place(&src.id, sprite.place);
        // Redo 8.3: its recipes, which a reload and a repack derive by.
        if sprite.recipes.is_empty() {
            atlas_registry.recipes.remove(&src.id);
        } else {
            atlas_registry
                .recipes
                .insert(src.id.clone(), sprite.recipes.clone());
        }
        atlas_registry.packed.insert(src.id.clone(), packed.clone());
    }

    atlas_registry.set_pages(filter, &class.pages);
}

/// Load sprites into filter-class atlases and update `AtlasRegistry`. A load
/// that fails leaves no page and registers no sprite.
pub fn load_sprites(
    manifest: &ResolvedManifest,
    world: &mut World,
    renderer: &mut Renderer,
) -> anyhow::Result<()> {
    load_sprites_into(manifest, world, renderer)
}

/// [`load_sprites`] on any target of pages.
pub(super) fn load_sprites_into(
    manifest: &ResolvedManifest,
    world: &mut World,
    target: &mut dyn PageTarget,
) -> anyhow::Result<()> {
    let mut classes: [Class; 2] = Default::default();
    for sprites in sprites_by_file(manifest) {
        let pictures = decode_file_sprites(&sprites, false);
        take_file(&mut classes, pictures, palettes_of(world), target)?;
    }
    // Sorted-name interning gives a manifest the same sprite IDs every run;
    // the sprites register in the order they are drawn.
    world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing")
        .intern_sprites(manifest.sprites.keys().map(String::as_str));
    let ([nearest, linear], sprites) = (classes, &manifest.sprites);
    let (near, nearest, note) = pack_filter(FilterMode::Nearest, nearest, sprites, world, target);
    let (far, linear, _) = pack_filter(FilterMode::Linear, linear, sprites, world, target);
    log::info!(
        "Packed {} sprites → {} atlas pages ({nearest} nearest + {linear} linear){note}",
        near + far,
        nearest + linear,
    );
    Ok(())
}

/// One filter class's last pages drawn and its sprites registered on
/// `AtlasRegistry`, each as its entry in `sprites` has it; their names must
/// be interned. How many sprites, on how many pages, and what the log says
/// past that. A load unit (redo 7.9).
pub(super) fn pack_filter(
    filter: FilterMode,
    mut class: Class,
    sprites: &HashMap<String, ResolvedSprite>,
    world: &mut World,
    target: &mut dyn PageTarget,
) -> (usize, usize, String) {
    class.finish(filter, palettes_of(world), target);
    // Borrow split: `AtlasRegistry` plus `AssetRegistry`.
    let mut atlas_registry = world
        .get_resource_mut::<AtlasRegistry>()
        .map(std::mem::take)
        .unwrap_or_default();
    let registry = world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing");
    register_class(filter, &class, sprites, registry, &mut atlas_registry);
    world.insert_resource(atlas_registry);
    let (sprites, pages) = (class.placed.len(), class.pages.len());
    (sprites, pages, class.palette_note())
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
        let fits = cut.width <= cell.width && cut.height <= cell.height;
        let atlas = world.resource_mut::<AtlasRegistry>();
        if fits && atlas.fit(sprite.atlas, &mut cut, target) {
            // On a palette page the words have taken the maps in.
            let maps = sprite.lit && cut.normal.is_some();
            write_in_place(target, sprite.atlas, cell, &cut, maps);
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
            let why = if fits {
                "brings more than the palettes have room for".to_string()
            } else {
                let (cell_w, cell_h) = (cell.width, cell.height);
                format!("grew ({old_w}x{old_h} → {width}x{height}) past its {cell_w}x{cell_h} cell")
            };
            log::warn!("Sprite '{id}' {why}; rebuilding {:?} atlas", sprite.filter);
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

/// Writes `cut` into its packed `cell` on page `atlas`: the image, or its
/// words, at the cell's top-left and a transparent tail ([`quad_uv`]), and
/// with `lit`, flat-default normal and zero emissive cells under the siblings.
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

/// Repack one filter class; decode failure keeps last-known-good atlas, and
/// the class is owed the repack: the next reload of the files of the sprite
/// that stopped it, or of the manifest, tries again. A sprite with a recipe
/// derives its maps again from its cut (redo 8.3); one without a file,
/// `engine_white`, is on no page of the class and stays as it is. Its new
/// pages are drawn beside the last ones and take their handles once all are.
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
    // What a repack needs of each registered sprite, as its entry has it: its
    // files, its frame, its recipes (redo 8.3) and how it packs.
    let sprites: HashMap<String, ResolvedSprite> = {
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
                    let sprite = ResolvedSprite {
                        path: asset.path.clone(),
                        filter,
                        normal_path: asset
                            .normal_path
                            .clone()
                            .filter(|_| recipes.normal.is_none()),
                        emissive_path: asset
                            .emissive_path
                            .clone()
                            .filter(|_| recipes.emissive.is_none()),
                        recipes,
                        nine_slice: None,
                        pack: atlas_reg.and_then(|ar| ar.pack_of(id)),
                        place: None,
                        rect: asset.rect,
                        anchor: None,
                        points: BTreeMap::new(),
                        boxes: BTreeMap::new(),
                    };
                    Some((id.to_string(), sprite))
                } else {
                    None
                }
            })
            .collect()
    };

    if sprites.is_empty() {
        let stale: Vec<TextureHandle> = world
            .get_resource_mut::<AtlasRegistry>()
            .map(|ar| {
                let stale = std::mem::take(ar.page_handles_mut(filter));
                for h in &stale {
                    ar.page_sizes.remove(h);
                    ar.palette_pages.remove(h);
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
    let mut manifest = ResolvedManifest {
        sprites,
        ..Default::default()
    };
    let (mut files, mut class) = (Files::new(&manifest, true), Class::default());
    // What stops it: the sprite, why, and whether the repack fails by that
    // or is only logged.
    let taken = (0..files.sprites.len()).try_for_each(|file| {
        let first = files.sprites[file][0].clone();
        let pictures = files.decode(file, &mut manifest, world);
        let pictures = pictures.map_err(|why| (first, format!("{why:#}"), false))?;
        pictures.into_iter().try_for_each(|picture| {
            if picture.lost {
                let why = format!("sprite '{}' has an invalid lit sibling", picture.id);
                return Err((picture.id, why, true));
            }
            let taken = class.take(picture, palettes_of(world), target);
            taken.map_err(|(id, why)| (id, why, false))
        })
    });
    if let Err((stopped_by, why, fails)) = taken {
        class.drop_pages(target);
        world
            .resource_mut::<AtlasRegistry>()
            .set_owed(filter, Some(stopped_by));
        let why = format!("Rebuild {filter:?} atlas: {why}; keeping previous atlas");
        anyhow::ensure!(!fails, why);
        log::error!("{why}");
        return Ok(());
    }
    class.finish(filter, palettes_of(world), target);

    let mut atlas_registry = world
        .get_resource_mut::<AtlasRegistry>()
        .map(std::mem::take)
        .unwrap_or_default();
    let old_handles: Vec<TextureHandle> = atlas_registry.page_handles(filter).to_vec();

    for ((page, ..), &h) in class.pages.iter_mut().zip(&old_handles) {
        target.move_page(*page, h);
        *page = h;
    }
    for &h in old_handles.iter().skip(class.pages.len()) {
        target.drop_texture(h);
        atlas_registry.page_sizes.remove(&h);
        atlas_registry.palette_pages.remove(&h);
    }

    {
        let registry = world
            .get_resource_mut::<AssetRegistry>()
            .expect("AssetRegistry resource missing");
        for (src, packed) in &class.placed {
            let Measured {
                size,
                alpha,
                drawn,
                kept,
            } = src.measured;
            let (atlas, page, _) = class.pages[packed.page as usize];
            registry.update_sprite_entry(
                &src.id,
                atlas,
                quad_uv(packed, page, size, kept),
                size[0],
                size[1],
            );
            registry.set_sprite_alpha(&src.id, alpha);
            registry.set_sprite_drawn(&src.id, drawn);
            registry.set_sprite_kept(&src.id, kept);
            // Rebuild lit-atlas marker after a repack.
            registry.update_sprite_lit_atlas(&src.id, src.lit.then_some(atlas));
        }
    }

    for (_, packed) in &class.placed {
        atlas_registry
            .packed
            .insert(packed.id.clone(), packed.clone());
    }
    atlas_registry.set_pages(filter, &class.pages);
    atlas_registry.set_owed(filter, None);
    let (sprites, pages, note) = (class.placed.len(), class.pages.len(), class.palette_note());
    log::info!("Repacked {sprites} {filter:?} sprites → {pages} atlas pages{note}");

    world.insert_resource(atlas_registry);
    Ok(())
}
