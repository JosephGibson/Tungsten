use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::path::{Component, Path, PathBuf};
use thiserror::Error;

use crate::assets::aseprite::{
    self, AsepriteDirection, AsepriteSlice, AsepriteSliceKey, AsepriteTag,
};
use crate::assets::contract::{self, Contract, ContractSection, Expect};
use crate::assets::derive::{EmissiveRecipe, MapRecipes, NormalRecipe};
use crate::assets::material::MaterialUniformDefaults;
use crate::assets::particle::ParticleMesh;
use crate::audio::{AudioBus, MAX_VOICES};
use crate::physics::PhysicsMaterial;

#[derive(Debug, Error)]
pub enum ManifestError {
    #[error("failed to read manifest '{path}': {source}")]
    Io {
        path: String,
        source: std::io::Error,
    },
    #[error("invalid manifest '{path}': {source}")]
    Parse {
        path: String,
        source: serde_json::Error,
    },
    #[error("sprite '{id}' references missing file: {path}")]
    MissingFile { id: String, path: String },
    #[error("sprite '{id}' references missing normal_map file: {path}")]
    MissingNormalMapFile { id: String, path: String },
    #[error("sprite '{id}' references missing emissive_mask file: {path}")]
    MissingEmissiveMaskFile { id: String, path: String },
    #[error("animation '{id}' references missing file: {path}")]
    MissingAnimationFile { id: String, path: String },
    #[error("font '{id}' references missing file: {path}")]
    MissingFontFile { id: String, path: String },
    #[error("sound '{id}' references missing file: {path}")]
    MissingSoundFile { id: String, path: String },
    #[error("tilemap '{id}' references missing file: {path}")]
    MissingTilemapFile { id: String, path: String },
    #[error("particle '{id}' references missing file: {path}")]
    MissingParticleFile { id: String, path: String },
    #[error("shader '{id}' references missing file: {path}")]
    MissingShaderFile { id: String, path: String },
    #[error("ui theme '{id}' references missing file: {path}")]
    MissingUiThemeFile { id: String, path: String },
    /// A `ui_screens` entry names a file that does not exist (redo 7.20).
    #[error("ui screen '{id}' references missing file: {path}")]
    MissingUiScreenFile {
        /// The screen's ID.
        id: String,
        /// The file the entry resolves to.
        path: String,
    },
    /// A `prefabs` entry names a file that does not exist (M51).
    #[error("prefab '{id}' references missing file: {path}")]
    MissingPrefabFile {
        /// The prefab's ID.
        id: String,
        /// The file the entry resolves to.
        path: String,
    },
    /// A `rooms` entry names a file that does not exist (redo 7.12).
    #[error("room '{id}' references missing file: {path}")]
    MissingRoomFile {
        /// The room's ID.
        id: String,
        /// The file the entry resolves to.
        path: String,
    },
    /// A `tilesets` entry names a file that does not exist (redo 7.12).
    #[error("tileset '{id}' references missing file: {path}")]
    MissingTilesetFile {
        /// The tileset's ID.
        id: String,
        /// The file the entry resolves to.
        path: String,
    },
    /// An ID both a room and a tilemap take (redo 7.12): a room's ID is its
    /// map's.
    #[error("'{id}' is both a room and a tilemap; a room's ID is its map's")]
    RoomIsTilemap {
        /// The ID.
        id: String,
    },
    /// A `data` entry names a file that does not exist (M61).
    #[error("data `{kind}` entry '{id}' references missing file: {path}")]
    MissingDataFile {
        /// The entry's kind.
        kind: String,
        /// The entry's ID.
        id: String,
        /// The file the entry resolves to.
        path: String,
    },
    /// One file backs two `prefabs` or `data` entries, in one manifest or
    /// across roots; an edit to it could reload only one (M61). Of several,
    /// the smallest pair is named.
    #[error("'{path}' backs both {first} and {second}; a file backs one prefab or data entry")]
    SharedFile {
        /// The shared file.
        path: String,
        /// The smaller entry, as `prefabs.<id>` or `data.<kind>.<id>`.
        first: String,
        /// The other entry.
        second: String,
    },
    #[error("material '{id}' references unknown shader '{shader}'")]
    MaterialShaderMissing { id: String, shader: String },
    /// A `post_effects` entry names a shader no `shaders` entry declares.
    #[error("post effect '{id}' references unknown shader '{shader}'")]
    PostEffectShaderMissing {
        /// The effect's manifest ID.
        id: String,
        /// The shader ID it names.
        shader: String,
    },
    #[error("particle mesh '{id}' is invalid: {reason}")]
    InvalidParticleMesh { id: String, reason: String },
    #[error("duplicate asset ID '{id}' across manifests")]
    DuplicateId { id: String },
    /// A second root that sets a boot group (redo 7.9).
    #[error("two manifests set a `boot` group; one root sets it")]
    BootGroupTwice,
    /// A `boot.hold` that is not finite or is below 0 (redo 7.11).
    #[error("boot.hold must be finite and at least 0 (got {hold})")]
    InvalidBootHold {
        /// The hold it set, in seconds.
        hold: f32,
    },
    /// A `boot` field naming an ID its section lacks (redo 7.9).
    #[error("boot.{field} names unknown {section} '{id}'")]
    UnknownBootAsset {
        /// `logo`, `bar` or `font`.
        field: &'static str,
        /// `sprites` or `fonts`.
        section: &'static str,
        /// The ID it names.
        id: String,
    },
    /// A `sprites` entry two of whose fields do not go together.
    #[error("sprite '{id}' is invalid: {reason}")]
    InvalidSprite {
        /// The sprite's ID.
        id: String,
        /// Which, and why.
        reason: String,
    },
    /// A `sheets` entry whose frames do not fit its image (redo 7.9).
    #[error("sheet '{id}' is invalid: {reason}")]
    InvalidSheet {
        /// The sheet's ID.
        id: String,
        /// What does not fit.
        reason: String,
    },
    /// An `aseprite` entry whose file does not read, or whose tags or
    /// slices do not make IDs or pass the caps (redo 8.3).
    #[error("aseprite '{id}' is invalid: {reason}")]
    InvalidAseprite {
        /// The entry's ID.
        id: String,
        /// Why, naming the file, its frame, chunk or layer, or the tag or
        /// slice.
        reason: String,
    },
    #[error("font family '{family}' references unknown font '{face}'")]
    FontFamilyFaceMissing { family: String, face: String },
    #[error("font_fallback names unknown font family '{family}'")]
    UnknownFallbackFamily { family: String },
    /// A `physics_layers` entry's name is not `[a-z][a-z0-9_]*` or its
    /// layer is not 0 to 31.
    #[error("physics layer '{name}' is invalid: {reason}")]
    InvalidPhysicsLayer {
        /// The name the entry gives.
        name: String,
        /// What is wrong with it.
        reason: String,
    },
    /// Two `physics_layers` names give one layer, in one manifest or across
    /// them.
    #[error("physics layer {layer} is named both '{first}' and '{second}'")]
    PhysicsLayerTaken {
        /// The layer, 0 to 31.
        layer: u32,
        /// The name that took it first, or the smaller in one manifest.
        first: String,
        /// The other name.
        second: String,
    },
    /// A `physics_materials` entry's coefficient is out of range.
    #[error("physics material '{id}' is invalid: {reason}")]
    InvalidPhysicsMaterial {
        /// The material's name.
        id: String,
        /// What is wrong with it.
        reason: String,
    },
    /// An entry's path is absolute or climbs out of its manifest's folder
    /// with `..`; every load refuses it, so a watcher never watches outside.
    #[error("{id} names '{path}', which is absolute or leaves its manifest's folder")]
    PathEscapes {
        /// The entry, as [`ManifestError::OutsideFolder`] names it.
        id: String,
        /// The path as the manifest wrote it.
        path: String,
    },
    /// A root or an entry resolves outside the game's folder, which
    /// [`ResolvedManifest::load_for_check`] bounds every path by (M70).
    #[error("{id} resolves to '{path}', outside the game's folder")]
    OutsideFolder {
        /// The entry as `<section>.<id>` (`data.<kind>.<id>` for a data
        /// entry, `sprites.<id>.normal_map` for a sprite's sibling map), or
        /// `manifest` for a root.
        id: String,
        /// The canonical path outside the folder.
        path: String,
    },
}

/// An error [`ResolvedManifest::load_for_check`] found, with the manifest
/// to fix: the root that declares the entry it is about, or the root that
/// did not read or parse (M70).
#[derive(Debug)]
#[non_exhaustive]
pub struct ManifestIssue {
    /// The manifest file, as the roots name it.
    pub manifest: PathBuf,
    /// What is wrong, as `load_and_merge_many` would say it.
    pub error: ManifestError,
}

/// Where the loading bodies send an error. `load`, `load_and_merge_many`
/// and `merge` stop at the first; `load_for_check` keeps each one with the
/// manifest to fix and goes on, leaving the entry out.
struct Sink<'a> {
    every: Option<Every<'a>>,
    folders: HashMap<PathBuf, Option<Folder>>,
}

/// A folder as a load has read it: its canonical path, and the names of the
/// plain files it holds.
struct Folder {
    path: PathBuf,
    files: HashSet<OsString>,
}

impl Folder {
    fn read(path: &Path) -> Option<Self> {
        let entries = std::fs::read_dir(path).ok()?.flatten();
        let plain = entries.filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()));
        Some(Self {
            files: plain.map(|entry| entry.file_name()).collect(),
            path: path.canonicalize().ok()?,
        })
    }
}

/// `load_for_check`'s side of a [`Sink`].
struct Every<'a> {
    issues: &'a mut Vec<ManifestIssue>,
    /// The game's folder, canonical: every root and entry lies inside it.
    folder: PathBuf,
    /// The root being loaded, as the roots name it.
    root: PathBuf,
    /// The root that first declared each entry a cross reference names, by
    /// `<section>.<id>`.
    declared: HashMap<String, PathBuf>,
}

impl Sink<'_> {
    /// The first-error loaders' sink.
    fn first() -> Sink<'static> {
        Sink {
            every: None,
            folders: HashMap::new(),
        }
    }

    /// The canonical path of `base_dir`'s `rel` when it names a plain file
    /// letter for letter. Its folder is read once for every file a load has
    /// there, where a path tested by itself walks the tree twice; any other
    /// path, a link or a name in another case among them, is `None`.
    fn plain_file(&mut self, base_dir: &Path, rel: &str) -> Option<PathBuf> {
        let (folder, name) = rel.rsplit_once('/').unwrap_or(("", rel));
        let folder = self.folders.entry(base_dir.join(folder));
        let folder = folder.or_insert_with_key(|path| Folder::read(path));
        let folder = folder.as_ref()?;
        let named = folder.files.contains(OsStr::new(name));
        named.then(|| folder.path.join(name))
    }

    /// Reports `error` about the root being loaded: an `Err` that stops a
    /// first-error loader, or `Ok` once kept.
    fn report(&mut self, error: ManifestError) -> Result<(), ManifestError> {
        match &mut self.every {
            None => Err(error),
            Some(every) => {
                every.issues.push(ManifestIssue {
                    manifest: every.root.clone(),
                    error,
                });
                Ok(())
            }
        }
    }

    /// Reports `error` about the entry `key`, naming the root that declared
    /// it.
    fn report_entry(&mut self, key: &str, error: ManifestError) -> Result<(), ManifestError> {
        match &mut self.every {
            None => Err(error),
            Some(every) => {
                let manifest = every
                    .declared
                    .get(key)
                    .cloned()
                    .unwrap_or_else(|| every.root.clone());
                every.issues.push(ManifestIssue { manifest, error });
                Ok(())
            }
        }
    }

    /// The folder every path must lie inside, when checking.
    fn folder(&self) -> Option<&Path> {
        self.every.as_ref().map(|every| every.folder.as_path())
    }
}

/// Whether `rel` stays inside the folder it is relative to: not absolute,
/// and no `..` that climbs above where it starts.
fn stays_inside(rel: &Path) -> bool {
    let mut depth = 0_usize;
    for component in rel.components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::CurDir => {}
            Component::ParentDir => match depth.checked_sub(1) {
                Some(up) => depth = up,
                None => return false,
            },
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    true
}

/// Resolves `rel` against `base_dir` to its canonical file, or reports it
/// escaping its manifest's folder, missing (`missing` builds that error from
/// the path) or outside the sink's folder (`entry` names the entry) and
/// gives `None`.
fn resolve_file(
    base_dir: &Path,
    rel: &str,
    sink: &mut Sink<'_>,
    entry: impl FnOnce() -> String,
    missing: impl FnOnce(String) -> ManifestError,
) -> Result<Option<PathBuf>, ManifestError> {
    if !stays_inside(Path::new(rel)) {
        sink.report(ManifestError::PathEscapes {
            id: entry(),
            path: rel.to_string(),
        })?;
        return Ok(None);
    }
    let full_path = if let Some(path) = sink.plain_file(base_dir, rel) {
        path
    } else {
        let path = base_dir.join(rel);
        if !path.exists() {
            sink.report(missing(path.display().to_string()))?;
            return Ok(None);
        }
        path.canonicalize().unwrap_or(path)
    };
    if let Some(folder) = sink.folder()
        && !full_path.starts_with(folder)
    {
        sink.report(ManifestError::OutsideFolder {
            id: entry(),
            path: full_path.display().to_string(),
        })?;
        return Ok(None);
    }
    Ok(Some(full_path))
}

/// A sprite's or sheet's files as its entry names them.
struct SpriteFiles<'a> {
    section: &'static str,
    path: &'a str,
    normal_map: Option<&'a str>,
    emissive_mask: Option<&'a str>,
}

impl SpriteFiles<'_> {
    /// The image and its siblings resolved against `base_dir`, or `None`
    /// once the sink kept a file that did not resolve.
    #[allow(clippy::type_complexity)] // the three paths `ResolvedSprite` keeps
    fn resolve(
        &self,
        base_dir: &Path,
        id: &str,
        sink: &mut Sink<'_>,
    ) -> Result<Option<(PathBuf, Option<PathBuf>, Option<PathBuf>)>, ManifestError> {
        let section = self.section;
        let full_path = resolve_file(
            base_dir,
            self.path,
            sink,
            || format!("{section}.{id}"),
            |path| ManifestError::MissingFile {
                id: id.to_string(),
                path,
            },
        )?;
        let normal_path = match self.normal_map {
            Some(rel) => Some(resolve_file(
                base_dir,
                rel,
                sink,
                || format!("{section}.{id}.normal_map"),
                |path| ManifestError::MissingNormalMapFile {
                    id: id.to_string(),
                    path,
                },
            )?),
            None => None,
        };
        let emissive_path = match self.emissive_mask {
            Some(rel) => Some(resolve_file(
                base_dir,
                rel,
                sink,
                || format!("{section}.{id}.emissive_mask"),
                |path| ManifestError::MissingEmissiveMaskFile {
                    id: id.to_string(),
                    path,
                },
            )?),
            None => None,
        };
        let (Some(full_path), Some(normal_path), Some(emissive_path)) = (
            full_path,
            normal_path.map_or(Some(None), |p| p.map(Some)),
            emissive_path.map_or(Some(None), |p| p.map(Some)),
        ) else {
            return Ok(None);
        };
        Ok(Some((full_path, normal_path, emissive_path)))
    }
}

/// Raw manifest JSON. An ID repeated inside one section is a parse error
/// (`D-017`); `merge` refuses one repeated across manifests.
#[derive(Debug, Clone, Deserialize, Default)]
pub struct RawManifest {
    #[serde(default, deserialize_with = "unique_ids")]
    pub sprites: HashMap<String, SpriteEntry>,
    /// Sprite sheets (redo 7.9): each frame registers as sprite
    /// `<sheet>_<n>`, so its IDs share the `sprites` namespace.
    #[serde(default, deserialize_with = "unique_ids")]
    pub sheets: HashMap<String, SheetEntry>,
    /// Aseprite files (redo 8.3, `D-336`): each frame registers as sprite
    /// `<id>_<n>` and each tag as animation `<id>_<tag>`, so their IDs share
    /// the `sprites` and `animations` namespaces.
    #[serde(default, deserialize_with = "unique_ids")]
    pub aseprite: HashMap<String, AsepriteEntry>,
    #[serde(default, deserialize_with = "unique_ids")]
    pub animations: HashMap<String, AnimationEntry>,
    #[serde(default, deserialize_with = "unique_ids")]
    pub fonts: HashMap<String, FontEntry>,
    #[serde(default, deserialize_with = "sound_entries")]
    pub sounds: HashMap<String, SoundEntry>,
    #[serde(default, deserialize_with = "unique_ids")]
    pub tilemaps: HashMap<String, TilemapEntry>,
    #[serde(default, deserialize_with = "unique_ids")]
    pub particles: HashMap<String, ParticleEntry>,
    #[serde(default, deserialize_with = "unique_ids")]
    pub shaders: HashMap<String, ShaderEntry>,
    #[serde(default, deserialize_with = "unique_ids")]
    pub materials: HashMap<String, MaterialEntry>,
    /// A game's own post effects (`D-308`).
    #[serde(default, deserialize_with = "unique_ids")]
    pub post_effects: HashMap<String, PostEffectEntry>,
    #[serde(default, deserialize_with = "unique_ids")]
    pub particle_meshes: HashMap<String, ParticleMeshEntry>,
    /// Font families: a family ID and the `fonts` face IDs it groups (`D-115`).
    #[serde(default, deserialize_with = "unique_ids")]
    pub font_families: HashMap<String, FontFamilyEntry>,
    /// Family IDs in order of preference for glyphs a style's family lacks.
    #[serde(default)]
    pub font_fallback: Vec<String>,
    /// UI themes: a theme ID and the theme file it loads (M2, w01 §14).
    #[serde(default, deserialize_with = "unique_ids")]
    pub ui_themes: HashMap<String, UiThemeEntry>,
    /// UI screens: a screen ID and the screen file it loads (redo 7.20).
    #[serde(default, deserialize_with = "unique_ids")]
    pub ui_screens: HashMap<String, UiScreenEntry>,
    /// Prefabs: a prefab ID and the prefab file it loads (M51).
    #[serde(default, deserialize_with = "unique_ids")]
    pub prefabs: HashMap<String, PrefabEntry>,
    /// Tilesets: a tileset ID and the tileset file every room on it shares
    /// (redo 7.12).
    #[serde(default, deserialize_with = "unique_ids")]
    pub tilesets: HashMap<String, TilesetEntry>,
    /// Rooms: a room ID, which its map takes, and the room file it loads
    /// (redo 7.12).
    #[serde(default, deserialize_with = "unique_ids")]
    pub rooms: HashMap<String, RoomEntry>,
    /// Data entries by kind, then ID, each with the file it loads (M61). A
    /// kind, or an ID within a kind, repeated in one manifest is a parse
    /// error; a plugin registers each kind.
    #[serde(default, deserialize_with = "data_sections")]
    pub data: BTreeMap<String, BTreeMap<String, DataEntry>>,
    /// Physics layer names: a name, `[a-z][a-z0-9_]*`, and its layer, 0 to
    /// 31 (`D-178`). A name or a layer given twice, in one manifest or
    /// across them, fails the load.
    #[serde(default, deserialize_with = "unique_ids")]
    pub physics_layers: HashMap<String, u32>,
    /// Physics materials: a name and its contact coefficients; `materials`
    /// names the render's (`D-058`).
    #[serde(default, deserialize_with = "unique_ids")]
    pub physics_materials: HashMap<String, PhysicsMaterialEntry>,
    /// The boot group (redo 7.9): what the window shows while the rest
    /// loads. One root at most sets it.
    #[serde(default)]
    pub boot: Option<BootGroup>,
}

/// The `boot` section (redo 7.9): the assets the window shows while the
/// rest of the manifest loads, each optional and each an ID its section
/// declares in the merged graph, and the seconds the view shows at least
/// (redo 7.11). Unknown keys fail the parse.
///
/// ```json
/// "boot": { "logo": "studio_logo", "bar": "load_bar", "font": "sans", "hold": 1.5 }
/// ```
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BootGroup {
    /// A sprite drawn at the window's centre.
    #[serde(default)]
    pub logo: Option<String>,
    /// A sprite drawn under the logo, stretched to the progress.
    #[serde(default)]
    pub bar: Option<String>,
    /// A font the progress prints in.
    #[serde(default)]
    pub font: Option<String>,
    /// The seconds the boot view shows at least, from the first boot frame:
    /// finite and at least 0, which the load checks; none is 0. A load that
    /// runs longer ends the boot when it ends.
    #[serde(default)]
    pub hold: Option<f32>,
}

impl BootGroup {
    /// Whether it sets nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.logo.is_none() && self.bar.is_none() && self.font.is_none() && self.hold.is_none()
    }
}

/// A `physics_materials` entry: each coefficient optional, unknown fields
/// failing. `friction` finite and at least 0, `= 0`; `restitution` in
/// 0..=1, `= 0`; `rolling` finite and at least 0, `= 0`.
#[derive(Debug, Clone, Copy, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PhysicsMaterialEntry {
    /// Coulomb friction.
    pub friction: Option<f32>,
    /// Restitution.
    pub restitution: Option<f32>,
    /// Rolling resistance.
    pub rolling: Option<f32>,
}

impl PhysicsMaterialEntry {
    /// The material, or why a coefficient is out of range.
    fn resolve(self) -> Result<PhysicsMaterial, String> {
        let at_least_zero = |field: &str, value: Option<f32>| match value {
            Some(value) if !(value.is_finite() && value >= 0.0) => Err(format!(
                "`{field}` must be finite and at least 0 (got {value})"
            )),
            value => Ok(value.unwrap_or(0.0)),
        };
        let restitution = match self.restitution {
            Some(value) if !(0.0..=1.0).contains(&value) => {
                return Err(format!("`restitution` must be in 0..=1 (got {value})"));
            }
            value => value.unwrap_or(0.0),
        };
        Ok(PhysicsMaterial {
            friction: at_least_zero("friction", self.friction)?,
            restitution,
            rolling: at_least_zero("rolling", self.rolling)?,
        })
    }
}

/// A sheet frame `n`'s named points: each every-frame point, and each
/// listed point the list reaches.
fn frame_points(points: &BTreeMap<String, SheetPoint>, n: usize) -> BTreeMap<String, [f32; 2]> {
    points
        .iter()
        .filter_map(|(name, point)| Some((name.clone(), point.at(n)?)))
        .collect()
}

/// A sheet frame `n`'s named boxes, as [`frame_points`] gives its points.
fn frame_boxes(boxes: &BTreeMap<String, SheetBox>, n: usize) -> BTreeMap<String, [f32; 4]> {
    boxes
        .iter()
        .filter_map(|(name, at)| {
            let at = match at {
                SheetBox::Every(at) => *at,
                SheetBox::Frames(frames) => *frames.get(n)?,
            };
            Some((name.clone(), at))
        })
        .collect()
}

/// Whether `name` is `[a-z][a-z0-9_]*`.
pub(super) fn valid_layer_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_lowercase())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// How the atlas packs a sprite, an entry's `pack`. Without one it packs
/// the whole picture, its clear margin too.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpritePack {
    /// Only the box of its texels that are not clear, a texel wider each way
    /// under a linear filter. It keeps its size, anchor, points and boxes,
    /// and draws where the whole would; a material that draws outside its
    /// figure finds no room there. Not beside `nine_slice`.
    Drawn,
}

/// A `sprites` entry: one image. Unknown keys fail the parse.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpriteEntry {
    pub path: String,
    #[serde(default = "default_filter")]
    pub filter: FilterMode,
    /// M29 sibling tangent-space normal map; same dimensions as `path`. Or
    /// a recipe deriving it from the image (redo 8.3).
    #[serde(default, deserialize_with = "normal_source")]
    pub normal_map: Option<MapSource<NormalRecipe>>,
    /// M29 sibling emissive mask; alpha or luma authored, decoded into RGB.
    /// Or a recipe deriving it from the image (redo 8.3).
    #[serde(default, deserialize_with = "emissive_source")]
    pub emissive_mask: Option<MapSource<EmissiveRecipe>>,
    /// M2 nine-slice insets `[left, top, right, bottom]` in source pixels: a
    /// UI image of this sprite keeps the corners at source size and
    /// stretches the edges and the centre (Q5).
    #[serde(default)]
    pub nine_slice: Option<[u32; 4]>,
    /// How the atlas packs it: whole, or `"drawn"`, by its drawn box alone.
    #[serde(default)]
    pub pack: Option<SpritePack>,
    /// The point drawn at the entity's position and turned about, `[x, y]`
    /// in source pixels (redo 7.9); unset, the sprite draws from its
    /// top-left and turns about its centre.
    #[serde(default)]
    pub anchor: Option<[f32; 2]>,
    /// Named points, `{ "<name>": [x, y] }` in source pixels (redo 7.10p):
    /// a fuse's tip, a muzzle; [`sprite_point`](crate::sprite_point) reads
    /// where one is drawn. Names are `[a-z][a-z0-9_]*`.
    #[serde(default, deserialize_with = "sprite_points")]
    pub points: BTreeMap<String, [f32; 2]>,
    /// Named boxes, `{ "<name>": [x, y, width, height] }` in source pixels
    /// (redo 8.3): a body, a hurtbox. Names are `[a-z][a-z0-9_]*`, `x` and
    /// `y` finite, the width and height finite and above 0.
    #[serde(default, deserialize_with = "sprite_boxes")]
    pub boxes: BTreeMap<String, [f32; 4]>,
    /// Where it stands among the pictures of a stack
    /// ([`SpriteAsset::place`](super::SpriteAsset)).
    #[serde(default)]
    pub place: Option<i32>,
    /// What code assumes of the image (redo 8.3): its `size`, `feet`,
    /// `anchor`, `points` and `boxes`, which `tungsten check` holds it to.
    #[serde(default, deserialize_with = "sprite_expect")]
    pub expect: Option<Expect>,
}

/// A sheet's named point, or its anchor: `[x, y]` on every frame, or
/// `[[x, y], null, …]` one a frame, a frame at a `null` or past the list
/// without it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum SheetPoint {
    /// The same point on every frame.
    Every([f32; 2]),
    /// One point a frame, from the first; `None` for a frame without it.
    Frames(Vec<Option<[f32; 2]>>),
}

impl SheetPoint {
    /// Frame `n`'s.
    fn at(&self, n: usize) -> Option<[f32; 2]> {
        match self {
            Self::Every(at) => Some(*at),
            Self::Frames(points) => points.get(n).copied().flatten(),
        }
    }
}

/// A sheet's `anchor`, in the shapes a point takes, its refusal naming the
/// field.
fn sheet_anchor<'de, D>(deserializer: D) -> Result<Option<SheetPoint>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<serde_json::Value>::deserialize(deserializer)?;
    value.map(SheetPoint::deserialize).transpose().map_err(|_| {
        serde::de::Error::custom(
            "anchor: expected `[x, y]`, or a list of them, one a frame, `null` for none",
        )
    })
}

/// A sheet's `place`: one number for every frame, or a list, one a frame, a
/// frame at a `null` or past the list without one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum SheetPlace {
    /// The same place for every frame.
    Every(i32),
    /// One place a frame, from the first; `None` for a frame without one.
    Frames(Vec<Option<i32>>),
}

impl SheetPlace {
    /// Frame `n`'s.
    fn at(&self, n: usize) -> Option<i32> {
        match self {
            Self::Every(place) => Some(*place),
            Self::Frames(places) => places.get(n).copied().flatten(),
        }
    }
}

/// A `points` map, each name `[a-z][a-z0-9_]*`.
fn sprite_points<'de, D, T>(deserializer: D) -> Result<BTreeMap<String, T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    let points = BTreeMap::<String, T>::deserialize(deserializer)?;
    if let Some(name) = points.keys().find(|name| !valid_layer_name(name)) {
        return Err(serde::de::Error::custom(format!(
            "points: `{name}` is not a point name (`[a-z][a-z0-9_]*`)"
        )));
    }
    Ok(points)
}

/// A sheet's named box (redo 8.3): `[x, y, width, height]` on every frame,
/// or `[[x, y, width, height], …]` one a frame, a frame past the list
/// without it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum SheetBox {
    /// The same box on every frame.
    Every([f32; 4]),
    /// One box a frame, from the first.
    Frames(Vec<[f32; 4]>),
}

/// Box `value` at `path` (`boxes.<name>`, a frame's `[n]` after it), or
/// why it is refused: `[x, y, width, height]`, `x` and `y` finite, the
/// width and height finite and above 0.
fn parse_box(path: &str, value: serde_json::Value) -> Result<[f32; 4], String> {
    let rect: [f32; 4] = serde_json::from_value(value)
        .map_err(|e| format!("{path}: expected `[x, y, width, height]` ({e})"))?;
    let [x, y, width, height] = rect;
    if !x.is_finite() || !y.is_finite() {
        return Err(format!("{path}: `x` and `y` must be finite (got {rect:?})"));
    }
    if !(width.is_finite() && width > 0.0 && height.is_finite() && height > 0.0) {
        return Err(format!(
            "{path}: the width and height must be finite and above 0 (got {rect:?})"
        ));
    }
    Ok(rect)
}

/// A `boxes` map, each name `[a-z][a-z0-9_]*` as a point's, each value
/// read by `parse` with the box's path, so every refusal names it.
fn parse_boxes<'de, D, T>(
    deserializer: D,
    parse: impl Fn(&str, serde_json::Value) -> Result<T, String>,
) -> Result<BTreeMap<String, T>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let raw = BTreeMap::<String, serde_json::Value>::deserialize(deserializer)?;
    let mut boxes = BTreeMap::new();
    for (name, value) in raw {
        if !valid_layer_name(&name) {
            return Err(serde::de::Error::custom(format!(
                "boxes: `{name}` is not a box name (`[a-z][a-z0-9_]*`)"
            )));
        }
        let at = parse(&format!("boxes.{name}"), value).map_err(serde::de::Error::custom)?;
        boxes.insert(name, at);
    }
    Ok(boxes)
}

/// A sprite's `boxes` map, read by [`parse_boxes`].
fn sprite_boxes<'de, D>(deserializer: D) -> Result<BTreeMap<String, [f32; 4]>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    parse_boxes(deserializer, parse_box)
}

/// A sheet's `boxes` map, read by [`parse_boxes`]: a list of lists is one
/// box a frame, each frame's path `boxes.<name>[n]`; anything else is one
/// box on every frame, so an empty list is refused.
fn sheet_boxes<'de, D>(deserializer: D) -> Result<BTreeMap<String, SheetBox>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    parse_boxes(deserializer, |path, value| match value {
        serde_json::Value::Array(frames)
            if frames.first().is_some_and(serde_json::Value::is_array) =>
        {
            frames
                .into_iter()
                .enumerate()
                .map(|(n, frame)| parse_box(&format!("{path}[{n}]"), frame))
                .collect::<Result<Vec<_>, _>>()
                .map(SheetBox::Frames)
        }
        value => parse_box(path, value).map(SheetBox::Every),
    })
}

/// A `sheets` entry (redo 7.9): one PNG cut into `frame`-sized cells, left
/// to right, then top to bottom. The first `count` cells, every whole cell
/// unless set, register as sprites `<sheet>_<n>` from 0, or `<sheet>_<name>`
/// by its `names` ([`Self::frame_id`]), each with the sheet's filter, its
/// siblings cropped alike and its anchor. Unknown keys fail the parse.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SheetEntry {
    /// The image, relative to the manifest.
    pub path: String,
    /// A cell's `[width, height]` in pixels.
    pub frame: [u32; 2],
    /// How many cells are frames, from the first; as many as its `names`
    /// when it has them.
    #[serde(default)]
    pub count: Option<u32>,
    /// The frames' names, one a frame from the first, each
    /// `[a-z][a-z0-9_]*` and no two alike: frame n registers as
    /// `<sheet>_<name>` in place of `<sheet>_<n>`.
    #[serde(default)]
    pub names: Option<Vec<String>>,
    /// Every frame's filter, `nearest` unless set.
    #[serde(default = "default_filter")]
    pub filter: FilterMode,
    /// A normal map of the image's size, cut as the image is, or a recipe
    /// deriving each frame's from the frame alone (redo 8.3).
    #[serde(default, deserialize_with = "normal_source")]
    pub normal_map: Option<MapSource<NormalRecipe>>,
    /// An emissive mask of the image's size, cut as the image is, or a
    /// recipe deriving each frame's from the frame alone (redo 8.3).
    #[serde(default, deserialize_with = "emissive_source")]
    pub emissive_mask: Option<MapSource<EmissiveRecipe>>,
    /// How the atlas packs each frame: whole, or `"drawn"`, by the frame's
    /// own drawn box alone.
    #[serde(default)]
    pub pack: Option<SpritePack>,
    /// The frames' anchor in a frame's pixels: `[x, y]` for every frame, or
    /// `[[x, y], null, …]` one a frame, a frame at a `null` or past the list
    /// without one.
    #[serde(default, deserialize_with = "sheet_anchor")]
    pub anchor: Option<SheetPoint>,
    /// Named points in a frame's pixels (redo 7.10p): `[x, y]` on every
    /// frame, or `[[x, y], null, …]` one a frame, a frame at a `null` or
    /// past the list without the point.
    #[serde(default, deserialize_with = "sprite_points")]
    pub points: BTreeMap<String, SheetPoint>,
    /// Named boxes in a frame's pixels (redo 8.3): `[x, y, width, height]`
    /// on every frame, or `[[x, y, width, height], …]` one a frame, a frame
    /// past the list without the box.
    #[serde(default, deserialize_with = "sheet_boxes")]
    pub boxes: BTreeMap<String, SheetBox>,
    /// Where its frames stand among the pictures of a stack: a number for
    /// all of them, or a list, one a frame.
    #[serde(default)]
    pub place: Option<SheetPlace>,
    /// What code assumes of each frame (redo 8.3): a sprite's fields and
    /// the frames' `count`, which `tungsten check` holds the sheet to.
    #[serde(default, deserialize_with = "sheet_expect")]
    pub expect: Option<Expect>,
}

impl SheetEntry {
    /// The sprite frame `n` of the sheet `id` registers as: `<id>_<name>` by
    /// its [`names`](Self::names), else `<id>_<n>`.
    #[must_use]
    pub fn frame_id(&self, id: &str, n: usize) -> String {
        match self.names.as_ref().and_then(|names| names.get(n)) {
            Some(name) => format!("{id}_{name}"),
            None => format!("{id}_{n}"),
        }
    }

    /// How many frames it says it has: its [`count`](Self::count), else one
    /// for each of its [`names`](Self::names); `None` for one of every whole
    /// cell of its image.
    #[must_use]
    pub fn frame_count(&self) -> Option<u32> {
        let named = || self.names.as_ref().map(|names| names.len() as u32);
        self.count.or_else(named)
    }

    /// Why its `names` are refused.
    fn check_names(&self) -> Result<(), String> {
        let Some(names) = &self.names else {
            return Ok(());
        };
        if names.is_empty() {
            return Err("`names` must name a frame at least".into());
        }
        if let Some(count) = self.count
            && count as usize != names.len()
        {
            return Err(format!(
                "`names` has {} for a `count` of {count}",
                names.len()
            ));
        }
        for (n, name) in names.iter().enumerate() {
            if !valid_layer_name(name) {
                return Err(format!(
                    "`names`: `{name}` is not a frame's name (`[a-z][a-z0-9_]*`)"
                ));
            }
            if names[..n].contains(name) {
                return Err(format!("`names` says `{name}` twice"));
            }
        }
        Ok(())
    }
}

/// The cells a sheet of `frame`-sized cells over the PNG at `path` takes
/// as frames, `[x, y, width, height]` each, read from its header: the
/// first `count`, else every whole cell.
fn sheet_frames(path: &Path, frame: [u32; 2], count: Option<u32>) -> Result<Vec<[u32; 4]>, String> {
    let [frame_w, frame_h] = frame;
    if frame_w == 0 || frame_h == 0 {
        return Err("`frame` must be at least 1 x 1".into());
    }
    let (width, height) = png_size(path)?;
    if frame_w > width || frame_h > height {
        return Err(format!(
            "`frame` {frame_w}x{frame_h} is larger than its image ({width}x{height})"
        ));
    }
    let (columns, rows) = (width / frame_w, height / frame_h);
    let cells = columns.checked_mul(rows).ok_or_else(|| {
        format!(
            "`frame` {frame_w}x{frame_h} cuts its image ({width}x{height}) into more than {} cells",
            u32::MAX
        )
    })?;
    let count = count.unwrap_or(cells);
    if count == 0 {
        return Err("`count` must be at least 1".into());
    }
    if count > cells {
        return Err(format!(
            "`count` {count} is past its {cells} cells ({columns} x {rows} of {frame_w}x{frame_h})"
        ));
    }
    Ok((0..count)
        .map(|n| {
            [
                n % columns * frame_w,
                n / columns * frame_h,
                frame_w,
                frame_h,
            ]
        })
        .collect())
}

/// A PNG's `(width, height)` from its header, without decoding it: what a
/// sheet's cells are cut by, and what `tungsten asset add` checks a PNG by
/// (redo 8.3).
///
/// # Errors
///
/// The file cannot be read, or it does not open with a PNG's signature and
/// header chunk; the message names the path.
pub fn png_size(path: &Path) -> Result<(u32, u32), String> {
    use std::io::Read;
    let mut head = [0u8; 24];
    std::fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut head))
        .map_err(|e| format!("cannot read '{}': {e}", path.display()))?;
    if head[..8] != *b"\x89PNG\r\n\x1a\n" || head[12..16] != *b"IHDR" {
        return Err(format!("'{}' is not a PNG", path.display()));
    }
    let word = |at: usize| u32::from_be_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    Ok((word(16), word(20)))
}

/// An `aseprite` entry (redo 8.3, `D-336`): an `.aseprite` or `.ase` file
/// read as it is. Frame n registers as sprite `<id>_<n>` from 0, at the
/// canvas size; the slice `anchor` gives each frame's anchor, and every
/// other slice a point and a box of its name; each tag registers the clip
/// `<id>_<tag>`, and a file of several frames and no tag the looping clip
/// `<id>`. A tag's or slice's name is normalised: ASCII letters lowercased,
/// each run of characters outside `a-z0-9` one `_`, trimmed at the ends; a
/// name that leaves nothing or starts with a digit, or two names alike,
/// fail the load. Unknown keys fail the parse.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AsepriteEntry {
    /// The file, relative to the manifest.
    pub path: String,
    /// Every frame's filter, `nearest` unless set.
    #[serde(default = "default_filter")]
    pub filter: FilterMode,
    /// A recipe deriving each frame's normal map from the frame alone
    /// (redo 8.3); a file is refused.
    #[serde(default, deserialize_with = "normal_recipe")]
    pub normal_map: Option<NormalRecipe>,
    /// A recipe deriving each frame's emissive mask from the frame alone
    /// (redo 8.3); a file is refused.
    #[serde(default, deserialize_with = "emissive_recipe")]
    pub emissive_mask: Option<EmissiveRecipe>,
    /// What code assumes of the file (redo 8.3): a sheet's fields, the
    /// canvas's `size`, and the `clips` by tag, which `tungsten check`
    /// holds it to.
    #[serde(default, deserialize_with = "aseprite_expect")]
    pub expect: Option<Expect>,
}

/// Where a sprite's or sheet's normal map or emissive mask comes from (redo
/// 8.3): a file of the image's size, or a recipe deriving it from the
/// image's own pixels.
#[derive(Debug, Clone, PartialEq)]
pub enum MapSource<R> {
    /// The file, relative to the manifest.
    File(String),
    /// The recipe.
    Recipe(R),
}

impl<R: Clone> MapSource<R> {
    /// Its file, when it names one.
    fn file(&self) -> Option<&str> {
        match self {
            Self::File(path) => Some(path),
            Self::Recipe(_) => None,
        }
    }

    /// Its recipe, when it is one.
    fn recipe(&self) -> Option<R> {
        match self {
            Self::File(_) => None,
            Self::Recipe(recipe) => Some(recipe.clone()),
        }
    }
}

/// The recipes of an entry's `normal_map` and `emissive_mask`.
fn map_recipes(
    normal: Option<&MapSource<NormalRecipe>>,
    emissive: Option<&MapSource<EmissiveRecipe>>,
) -> MapRecipes {
    MapRecipes {
        normal: normal.and_then(MapSource::recipe),
        emissive: emissive.and_then(MapSource::recipe),
    }
}

/// A map field `field` read by `parse` (redo 8.3): a string is a file, an
/// object a recipe, `null` neither.
fn map_source<'de, D, R>(
    deserializer: D,
    field: &str,
    parse: fn(&str, serde_json::Map<String, serde_json::Value>) -> Result<R, String>,
) -> Result<Option<MapSource<R>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error;
    match Option::<serde_json::Value>::deserialize(deserializer)? {
        None => Ok(None),
        Some(serde_json::Value::String(path)) => Ok(Some(MapSource::File(path))),
        Some(serde_json::Value::Object(fields)) => parse(field, fields)
            .map(|recipe| Some(MapSource::Recipe(recipe)))
            .map_err(D::Error::custom),
        Some(other) => Err(D::Error::custom(format!(
            "{field}: expected a file's path or a recipe object (got {other})"
        ))),
    }
}

/// A sprite's or sheet's `normal_map`: a file or a recipe.
fn normal_source<'de, D>(deserializer: D) -> Result<Option<MapSource<NormalRecipe>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    map_source(deserializer, "normal_map", parse_normal_recipe)
}

/// A sprite's or sheet's `emissive_mask`: a file or a recipe.
fn emissive_source<'de, D>(deserializer: D) -> Result<Option<MapSource<EmissiveRecipe>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    map_source(deserializer, "emissive_mask", parse_emissive_recipe)
}

/// An `aseprite` entry's map at `field`: a recipe alone.
fn recipe_only<'de, D, R: Clone>(
    deserializer: D,
    field: &str,
    parse: fn(&str, serde_json::Map<String, serde_json::Value>) -> Result<R, String>,
) -> Result<Option<R>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match map_source(deserializer, field, parse)? {
        Some(MapSource::File(path)) => Err(serde::de::Error::custom(format!(
            "{field}: an `aseprite` entry derives its maps by a recipe; '{path}' names a file"
        ))),
        source => Ok(source.as_ref().and_then(MapSource::recipe)),
    }
}

/// An `aseprite` entry's `normal_map`: a recipe.
fn normal_recipe<'de, D>(deserializer: D) -> Result<Option<NormalRecipe>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    recipe_only(deserializer, "normal_map", parse_normal_recipe)
}

/// An `aseprite` entry's `emissive_mask`: a recipe.
fn emissive_recipe<'de, D>(deserializer: D) -> Result<Option<EmissiveRecipe>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    recipe_only(deserializer, "emissive_mask", parse_emissive_recipe)
}

/// A normal map's recipe at `field`, or why it is refused (redo 8.3):
/// `{ "derive": "bevel" }`, with optional `edge` (0.6) and `dome` (0.25),
/// each finite and at least 0, or `{ "derive": "relief" }`, with optional
/// `scale` (1.1), finite and above 0. Unknown fields are refused.
fn parse_normal_recipe(
    field: &str,
    mut fields: serde_json::Map<String, serde_json::Value>,
) -> Result<NormalRecipe, String> {
    let kind = match fields.remove("derive") {
        Some(serde_json::Value::String(kind)) => kind,
        Some(other) => {
            return Err(format!(
                "{field}: `derive` must be `bevel` or `relief` (got {other})"
            ));
        }
        None => {
            return Err(format!(
                "{field}: a recipe names how it derives, `\"derive\": \"bevel\"` or `\"derive\": \"relief\"`"
            ));
        }
    };
    let mut number = |name: &str, default: f64, above_0: bool| match fields.remove(name) {
        None => Ok(default),
        Some(value) => {
            let number = value
                .as_f64()
                .filter(|n| n.is_finite() && if above_0 { *n > 0.0 } else { *n >= 0.0 });
            number.ok_or_else(|| {
                let rule = if above_0 { "above 0" } else { "at least 0" };
                format!("{field}: `{name}` must be a finite number {rule} (got {value})")
            })
        }
    };
    // 01's numbers, `NormalRecipe::BEVEL`'s and `NormalRecipe::RELIEF`'s.
    let (recipe, takes) = match kind.as_str() {
        "bevel" => {
            let edge = number("edge", 0.6, false)?;
            let dome = number("dome", 0.25, false)?;
            (NormalRecipe::Bevel { edge, dome }, "`edge` and `dome`")
        }
        "relief" => (
            NormalRecipe::Relief {
                scale: number("scale", 1.1, true)?,
            },
            "`scale`",
        ),
        other => {
            return Err(format!(
                "{field}: `derive` must be `bevel` or `relief` (got `{other}`)"
            ));
        }
    };
    if let Some(unknown) = fields.keys().next() {
        return Err(format!(
            "{field}: unknown field `{unknown}`; a `{kind}` recipe takes {takes}"
        ));
    }
    Ok(recipe)
}

/// The most colours an emissive recipe lists (redo 8.3).
const MAX_GLOW_COLORS: usize = 64;

/// An emissive mask's recipe at `field`, or why it is refused (redo 8.3):
/// `{ "colors": [...] }`, 1 to 64 colours, each `#rrggbb` (opaque) or
/// `#rrggbbaa`. Unknown fields are refused.
fn parse_emissive_recipe(
    field: &str,
    mut fields: serde_json::Map<String, serde_json::Value>,
) -> Result<EmissiveRecipe, String> {
    let colors = match fields.remove("colors") {
        Some(serde_json::Value::Array(colors)) => colors,
        Some(other) => {
            return Err(format!(
                "{field}: `colors` must be a list of colours (got {other})"
            ));
        }
        None => return Err(format!("{field}: a recipe lists the `colors` that glow")),
    };
    if let Some(unknown) = fields.keys().next() {
        return Err(format!(
            "{field}: unknown field `{unknown}`; a recipe takes `colors`"
        ));
    }
    if !(1..=MAX_GLOW_COLORS).contains(&colors.len()) {
        return Err(format!(
            "{field}: `colors` lists 1 to {MAX_GLOW_COLORS} colours (got {})",
            colors.len()
        ));
    }
    colors
        .iter()
        .enumerate()
        .map(|(n, color)| {
            let text = color.as_str().ok_or_else(|| {
                format!("{field}: colors[{n}] must be `#rrggbb` or `#rrggbbaa` (got {color})")
            })?;
            crate::ui::theme_file::parse_color(text)
                .map_err(|e| format!("{field}: colors[{n}]: {e}"))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(EmissiveRecipe::new)
}

/// An entry's `expect` block in `section` (redo 8.3), or `None` when it
/// is absent or `null`.
fn expect_in<'de, D>(deserializer: D, section: ContractSection) -> Result<Option<Expect>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    if value.is_null() {
        return Ok(None);
    }
    contract::parse_expect(section, &value)
        .map(Some)
        .map_err(serde::de::Error::custom)
}

fn sprite_expect<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Expect>, D::Error> {
    expect_in(d, ContractSection::Sprites)
}

fn sheet_expect<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Expect>, D::Error> {
    expect_in(d, ContractSection::Sheets)
}

fn aseprite_expect<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Expect>, D::Error> {
    expect_in(d, ContractSection::Aseprite)
}

fn animation_expect<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Expect>, D::Error> {
    expect_in(d, ContractSection::Animations)
}

fn sound_expect<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Expect>, D::Error> {
    expect_in(d, ContractSection::Sounds)
}

fn particle_expect<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Expect>, D::Error> {
    expect_in(d, ContractSection::Particles)
}

/// Whether `path` names an Aseprite file: its extension is `aseprite` or
/// `ase`, in any case (redo 8.3).
#[must_use]
pub fn is_aseprite_path(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("aseprite") || ext.eq_ignore_ascii_case("ase"))
}

/// A clip expands to at most this many frames (redo 8.3): the format allows
/// 65,535 frames and a repeat of 65,535, so a 1 × 1 file inside the pixel
/// cap could otherwise ask for 2²⁸ frame records.
const MAX_CLIP_FRAMES: u64 = 4096;

/// A file's clips expand to at most this many frames in all (redo 8.3).
const MAX_FILE_CLIP_FRAMES: u64 = 65_536;

/// A name made fit to be part of an ID (redo 8.3): ASCII letters
/// lowercased, each run of characters outside `a-z0-9` one `_`, trimmed at
/// the ends. `None` when that leaves nothing or starts with a digit, so a
/// clip's ID never reads as a frame's `<id>_<n>`. An `aseprite` entry names
/// its clips and its frames' points and boxes by its tags' and slices'
/// names this way, and `tungsten asset add` names an added file's entry by
/// the file's stem.
///
/// ```
/// use tungsten_core::assets::manifest::normalise_name;
///
/// assert_eq!(normalise_name("Walk Left").as_deref(), Some("walk_left"));
/// assert_eq!(normalise_name("--Hero  02--").as_deref(), Some("hero_02"));
/// assert_eq!(normalise_name("2 fast"), None);
/// assert_eq!(normalise_name("!!"), None);
/// ```
#[must_use]
pub fn normalise_name(name: &str) -> Option<String> {
    let mut out = String::with_capacity(name.len());
    let mut gap = false;
    for c in name.chars().map(|c| c.to_ascii_lowercase()) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            if gap && !out.is_empty() {
                out.push('_');
            }
            gap = false;
            out.push(c);
        } else {
            gap = true;
        }
    }
    let leads_with_digit = out.starts_with(|c: char| c.is_ascii_digit());
    (!out.is_empty() && !leads_with_digit).then_some(out)
}

/// [`normalise_name`] of a `what` (`tag`, `slice`) named `name`, or why
/// it cannot be.
fn normalised(what: &str, name: &str) -> Result<String, String> {
    normalise_name(name).ok_or_else(|| {
        format!("{what} `{name}` makes no name: it needs a letter or digit, and a letter first")
    })
}

/// Whether `tag` plays back and forth.
fn ping_pong(tag: &AsepriteTag) -> bool {
    matches!(
        tag.direction,
        AsepriteDirection::PingPong | AsepriteDirection::PingPongReverse
    )
}

/// How many frames [`tag_frames`] gives `tag`, without building them.
fn tag_frame_count(tag: &AsepriteTag) -> u64 {
    let n = u64::from(tag.to - tag.from) + 1;
    match (ping_pong(tag), u64::from(tag.repeat)) {
        (false, 0) => n,
        (false, passes) => n * passes,
        (true, 0) => n + n.saturating_sub(2),
        (true, passes) => n + (passes - 1) * (n - 1),
    }
}

/// The frames `tag` plays, in order (redo 8.3), as Aseprite plays them:
/// forward from..=to, reverse to..=from, a ping-pong out and back and a
/// ping-pong reverse back and out, never playing a turn's end frame twice.
/// A repeat of 0 is one cycle, which loops (a ping-pong's there and back);
/// N is N passes, a ping-pong's each one way, then the clip holds.
fn tag_frames(tag: &AsepriteTag) -> Vec<u16> {
    let out: Vec<u16> = (tag.from..=tag.to).collect();
    let back: Vec<u16> = out.iter().rev().copied().collect();
    let (first, second) = match tag.direction {
        AsepriteDirection::Forward | AsepriteDirection::PingPong => (&out, &back),
        AsepriteDirection::Reverse | AsepriteDirection::PingPongReverse => (&back, &out),
    };
    let mut frames = first.clone();
    match (ping_pong(tag), tag.repeat) {
        (false, 0) => {}
        (false, passes) => frames = first.repeat(usize::from(passes)),
        (true, 0) => {
            if let [_, middle @ .., _] = second.as_slice() {
                frames.extend_from_slice(middle);
            }
        }
        (true, passes) => {
            for pass in 1..passes {
                let way = if pass % 2 == 1 { second } else { first };
                frames.extend_from_slice(&way[1..]);
            }
        }
    }
    frames
}

/// A slice key's point in canvas pixels (redo 8.3): its pivot, which is
/// relative to its origin, else its bounds' centre.
fn key_point(key: &AsepriteSliceKey) -> [f32; 2] {
    let [dx, dy] = key.pivot.map_or(
        [f64::from(key.width) / 2.0, f64::from(key.height) / 2.0],
        |[px, py]| [f64::from(px), f64::from(py)],
    );
    [
        (f64::from(key.x) + dx) as f32,
        (f64::from(key.y) + dy) as f32,
    ]
}

/// A slice key's bounds as a box, `[x, y, width, height]` in canvas pixels.
fn key_box(key: &AsepriteSliceKey) -> [f32; 4] {
    [
        key.x as f32,
        key.y as f32,
        key.width as f32,
        key.height as f32,
    ]
}

/// Each slice in `marks` that frame `n` shows, by name, as `read` takes
/// its key.
fn marked<T>(
    marks: &BTreeMap<String, &AsepriteSlice>,
    n: u32,
    read: fn(&AsepriteSliceKey) -> T,
) -> BTreeMap<String, T> {
    marks
        .iter()
        .filter_map(|(name, slice)| Some((name.clone(), read(slice.at(n)?))))
        .collect()
}

/// What an `aseprite` entry registers (redo 8.3): its frames as sprites and
/// its clips, each by ID.
struct AsepriteParts {
    frames: Vec<(String, ResolvedSprite)>,
    clips: Vec<(String, ResolvedClip)>,
}

/// Entry `id`'s Aseprite file at `path` read for its frames, anchors,
/// points, boxes and clips (redo 8.3), inflating nothing, or why it is
/// refused. Every clip is counted against the caps before any is built.
fn aseprite_parts(
    id: &str,
    path: &Path,
    filter: FilterMode,
    recipes: &MapRecipes,
) -> Result<AsepriteParts, String> {
    if !is_aseprite_path(path) {
        return Err(format!(
            "'{}' is not an `.aseprite` or `.ase` file",
            path.display()
        ));
    }
    let bytes =
        std::fs::read(path).map_err(|e| format!("cannot read '{}': {e}", path.display()))?;
    let file = aseprite::parse(&bytes).map_err(|e| format!("'{}': {e}", path.display()))?;

    // The slices by name: `anchor`, then the points and boxes.
    let mut anchor = None;
    let mut marks: BTreeMap<String, &AsepriteSlice> = BTreeMap::new();
    let mut names: HashMap<String, &str> = HashMap::new();
    for slice in file.slices() {
        let name = normalised("slice", &slice.name)?;
        if let Some(first) = names.insert(name.clone(), &slice.name) {
            return Err(format!(
                "slices `{first}` and `{}` both make the name `{name}`",
                slice.name
            ));
        }
        if name != "anchor" {
            marks.insert(name, slice);
            continue;
        }
        if let Some(key) = slice.keys.first()
            && key.frame != 0
        {
            return Err(format!(
                "slice `{}`'s first key is at frame {}; an anchor's is at frame 0",
                slice.name, key.frame
            ));
        }
        anchor = Some(slice);
    }

    // The tags by name, each clip counted before any is built.
    let mut tags = Vec::with_capacity(file.tags().len());
    let mut names: HashMap<String, &str> = HashMap::new();
    let mut total = 0_u64;
    for tag in file.tags() {
        let name = normalised("tag", &tag.name)?;
        if let Some(first) = names.insert(name.clone(), &tag.name) {
            return Err(format!(
                "tags `{first}` and `{}` both make the name `{name}`",
                tag.name
            ));
        }
        let count = tag_frame_count(tag);
        if count > MAX_CLIP_FRAMES {
            return Err(format!(
                "tag `{}` plays {count} frames, past {MAX_CLIP_FRAMES} a clip",
                tag.name
            ));
        }
        total += count;
        if total > MAX_FILE_CLIP_FRAMES {
            return Err(format!(
                "the clips reach {total} frames at tag `{}`, past {MAX_FILE_CLIP_FRAMES} a file",
                tag.name
            ));
        }
        tags.push((name, tag));
    }
    let frame_count = file.frame_count();
    let untagged = tags.is_empty() && frame_count > 1;
    if untagged && frame_count as u64 > MAX_CLIP_FRAMES {
        return Err(format!(
            "the untagged clip over every frame plays {frame_count} frames, past {MAX_CLIP_FRAMES} a clip"
        ));
    }

    let (width, height) = (file.width(), file.height());
    let frames = (0..frame_count as u32)
        .map(|n| {
            let sprite = ResolvedSprite {
                path: path.to_path_buf(),
                filter,
                normal_path: None,
                emissive_path: None,
                recipes: recipes.clone(),
                nine_slice: None,
                pack: None,
                rect: Some([n * width, 0, width, height]),
                place: None,
                anchor: anchor.and_then(|slice| slice.at(n)).map(key_point),
                points: marked(&marks, n, key_point),
                boxes: marked(&marks, n, key_box),
            };
            (format!("{id}_{n}"), sprite)
        })
        .collect();

    let durations = file.durations();
    let clip = |order: Vec<u16>, looping: bool| ResolvedClip {
        path: path.to_path_buf(),
        looping,
        frames: order
            .into_iter()
            .map(|n| (format!("{id}_{n}"), durations[usize::from(n)]))
            .collect(),
    };
    let mut clips: Vec<(String, ResolvedClip)> = tags
        .into_iter()
        .map(|(name, tag)| {
            (
                format!("{id}_{name}"),
                clip(tag_frames(tag), tag.repeat == 0),
            )
        })
        .collect();
    if untagged {
        clips.push((
            id.to_string(),
            clip((0..frame_count).map(|n| n as u16).collect(), true),
        ));
    }
    Ok(AsepriteParts { frames, clips })
}

/// A `ui_themes` entry: the theme file's path, relative to the manifest.
#[derive(Debug, Clone, Deserialize)]
pub struct UiThemeEntry {
    pub path: String,
}

/// A `ui_screens` entry: the screen file's path, relative to the manifest.
#[derive(Debug, Clone, Deserialize)]
pub struct UiScreenEntry {
    /// The screen file's path.
    pub path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterMode {
    Nearest,
    Linear,
}

fn default_filter() -> FilterMode {
    FilterMode::Nearest
}

/// An `animations` entry. Unknown keys fail the parse.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimationEntry {
    pub path: String,
    /// What code assumes of the clip (redo 8.3): its `frames`, the `sprites`
    /// it plays, its `durations` or `duration`, and `looping`, which
    /// `tungsten check` holds it to.
    #[serde(default, deserialize_with = "animation_expect")]
    pub expect: Option<Expect>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FontEntry {
    pub path: String,
}

/// A font family entry: the `fonts` IDs of its faces (`D-115`).
#[non_exhaustive]
#[derive(Debug, Clone, Deserialize)]
pub struct FontFamilyEntry {
    /// Face IDs from the `fonts` section; a style picks one by weight and
    /// italic.
    pub faces: Vec<String>,
}

/// A `sounds` entry. Unknown keys fail the parse.
#[non_exhaustive]
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoundEntry {
    pub path: String,
    /// Default loop flag.
    #[serde(default)]
    pub looping: bool,
    /// Base volume before master volume: finite and at least 0.
    #[serde(default = "default_volume", deserialize_with = "sound_volume")]
    pub volume: f32,
    /// The bus it plays on, `"music"` or `"effects"`; effects by default.
    #[serde(default)]
    pub bus: AudioBus,
    /// The voices of it that play at once, 1 to [`MAX_VOICES`]; that many
    /// by default, so only the mixer's pool bounds a sound that names none.
    #[serde(default = "default_max_voices", deserialize_with = "sound_max_voices")]
    pub max_voices: u32,
    /// What code assumes of the sound (redo 8.3): the `length` its decoded
    /// samples lie within, which `tungsten check` holds it to.
    #[serde(default, deserialize_with = "sound_expect")]
    pub expect: Option<Expect>,
}

/// The `sounds` section: entries by ID, refusing a repeated ID, with a bad
/// entry's error naming its ID.
fn sound_entries<'de, D>(deserializer: D) -> Result<HashMap<String, SoundEntry>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct Sounds;

    impl<'de> serde::de::Visitor<'de> for Sounds {
        type Value = HashMap<String, SoundEntry>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an object of sounds by ID")
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> Result<Self::Value, A::Error> {
            let mut entries = HashMap::with_capacity(map.size_hint().unwrap_or(0));
            while let Some(id) = map.next_key::<String>()? {
                if entries.contains_key(&id) {
                    return Err(serde::de::Error::custom(format_args!(
                        "duplicate ID `{id}` in one section"
                    )));
                }
                // Read as a value first, so the entry's own error carries
                // the ID and the file's position once.
                let value: serde_json::Value = map.next_value()?;
                let entry = serde_json::from_value(value).map_err(|error| {
                    serde::de::Error::custom(format_args!("sound `{id}`: {error}"))
                })?;
                entries.insert(id, entry);
            }
            Ok(entries)
        }
    }

    deserializer.deserialize_map(Sounds)
}

/// A manifest section, entries by ID, refusing an ID it repeats: serde's
/// map would keep the last one (`D-017`).
fn unique_ids<'de, D, T>(deserializer: D) -> Result<HashMap<String, T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct Section<T>(std::marker::PhantomData<T>);

    impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Section<T> {
        type Value = HashMap<String, T>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an object of entries by ID")
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> Result<Self::Value, A::Error> {
            let mut entries = HashMap::with_capacity(map.size_hint().unwrap_or(0));
            while let Some(id) = map.next_key::<String>()? {
                if entries.contains_key(&id) {
                    return Err(serde::de::Error::custom(format_args!(
                        "duplicate ID `{id}` in one section"
                    )));
                }
                let entry = map.next_value()?;
                entries.insert(id, entry);
            }
            Ok(entries)
        }
    }

    deserializer.deserialize_map(Section(std::marker::PhantomData))
}

/// The `data` section: kinds, each an object of entries by ID, refusing a
/// kind or an ID within a kind that it repeats.
fn data_sections<'de, D>(
    deserializer: D,
) -> Result<BTreeMap<String, BTreeMap<String, DataEntry>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct Kinds;

    impl<'de> serde::de::Visitor<'de> for Kinds {
        type Value = BTreeMap<String, BTreeMap<String, DataEntry>>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an object of data kinds")
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> Result<Self::Value, A::Error> {
            let mut kinds = BTreeMap::new();
            while let Some(kind) = map.next_key::<String>()? {
                if kinds.contains_key(&kind) {
                    return Err(serde::de::Error::custom(format_args!(
                        "duplicate data kind `{kind}` in one manifest"
                    )));
                }
                let DataSection(entries) = map.next_value()?;
                kinds.insert(kind, entries);
            }
            Ok(kinds)
        }
    }

    deserializer.deserialize_map(Kinds)
}

/// One data kind's entries by ID, refusing a repeated ID.
struct DataSection(BTreeMap<String, DataEntry>);

impl<'de> Deserialize<'de> for DataSection {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let entries: HashMap<String, DataEntry> = unique_ids(deserializer)?;
        Ok(Self(entries.into_iter().collect()))
    }
}

/// A sound's `volume`, which the mixer multiplies by: finite and at least
/// 0 (`1e39` narrows to an infinite `f32`).
fn sound_volume<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    let volume = f32::deserialize(deserializer)?;
    if volume.is_finite() && volume >= 0.0 {
        Ok(volume)
    } else {
        Err(serde::de::Error::custom(format!(
            "sound volume {volume} is not a finite number of at least 0"
        )))
    }
}

fn default_volume() -> f32 {
    1.0
}

/// A sound's `max_voices`: 1 to [`MAX_VOICES`].
fn sound_max_voices<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    let limit = u64::deserialize(deserializer)?;
    if (1..=u64::from(MAX_VOICES)).contains(&limit) {
        Ok(limit as u32)
    } else {
        Err(serde::de::Error::custom(format!(
            "max_voices {limit} is outside 1..={MAX_VOICES}"
        )))
    }
}

fn default_max_voices() -> u32 {
    MAX_VOICES
}

#[derive(Debug, Clone, Deserialize)]
pub struct TilemapEntry {
    pub path: String,
}

/// A `prefabs` entry: the prefab file's path, relative to the manifest.
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct PrefabEntry {
    /// The prefab file, relative to the manifest.
    pub path: String,
}

/// A `tilesets` entry: the tileset file's path, relative to the manifest
/// (redo 7.12).
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct TilesetEntry {
    /// The tileset file, relative to the manifest.
    pub path: String,
}

/// A `rooms` entry: the room file's path, relative to the manifest (redo
/// 7.12).
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct RoomEntry {
    /// The room file, relative to the manifest.
    pub path: String,
}

/// A `data` entry: the data file's path, relative to the manifest (M61).
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct DataEntry {
    /// The data file, relative to the manifest.
    pub path: String,
}

/// A `particles` entry. Unknown keys fail the parse.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParticleEntry {
    pub path: String,
    /// What code assumes of the config (redo 8.3): the most its
    /// `max_alive` may be, which `tungsten check` holds it to.
    #[serde(default, deserialize_with = "particle_expect")]
    pub expect: Option<Expect>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ShaderEntry {
    pub path: String,
}

/// M26 material entry: a WGSL shader id plus an authored `UniformOverrideBlock`
/// default payload. Material serialisation lives inside the manifest — there
/// is no standalone per-material JSON file in M26.
#[derive(Debug, Clone, Deserialize)]
pub struct MaterialEntry {
    /// Stable shader id (must exist under `shaders`).
    pub shader: String,
    #[serde(default)]
    pub uniform_defaults: MaterialUniformDefaults,
}

/// A game's own post effect (`D-308`): a whole WGSL module on the stock post
/// prefix, by its `shaders` ID, and the defaults of the block it reads. Its
/// pass is `PostPass::Custom`, built by `PostEffectRegistry::pass`.
#[derive(Debug, Clone, Deserialize)]
pub struct PostEffectEntry {
    /// Stable shader id (must exist under `shaders`).
    pub shader: String,
    /// The defaults of the block the shader reads, as a material's are;
    /// absent, the type's default.
    #[serde(default)]
    pub uniform_defaults: MaterialUniformDefaults,
}

/// M31 particle mesh entry (`D-093`): inline geometry, like `materials`; there
/// is no standalone mesh file.
pub type ParticleMeshEntry = ParticleMesh;

/// D-052 loaded merged manifest resource.
#[derive(Debug, Clone, Default)]
pub struct LoadedManifest(pub ResolvedManifest);

impl LoadedManifest {
    #[must_use]
    pub fn new(manifest: ResolvedManifest) -> Self {
        Self(manifest)
    }

    #[must_use]
    pub fn as_resolved(&self) -> &ResolvedManifest {
        &self.0
    }
}

/// Manifest with resolved paths.
#[derive(Debug, Clone, Default)]
pub struct ResolvedManifest {
    pub sprites: HashMap<String, ResolvedSprite>,
    pub animations: HashMap<String, ResolvedAnimation>,
    /// The clips Aseprite files' tags give, by ID (redo 8.3); no ID is a
    /// sprite's or an animation file's.
    pub clips: HashMap<String, ResolvedClip>,
    pub fonts: HashMap<String, ResolvedFont>,
    pub sounds: HashMap<String, ResolvedSound>,
    pub tilemaps: HashMap<String, ResolvedTilemap>,
    pub particles: HashMap<String, ResolvedParticle>,
    pub shaders: HashMap<String, ResolvedShader>,
    pub materials: HashMap<String, ResolvedMaterial>,
    /// A game's own post effects by ID (`D-308`).
    pub post_effects: HashMap<String, ResolvedPostEffect>,
    pub particle_meshes: HashMap<String, ResolvedParticleMesh>,
    /// Font families by family ID (`D-115`).
    pub font_families: HashMap<String, ResolvedFontFamily>,
    /// The fallback chain: family IDs in order of preference, each once.
    pub font_fallback: Vec<String>,
    /// UI themes by ID (M2).
    pub ui_themes: HashMap<String, ResolvedUiTheme>,
    /// UI screens by ID (redo 7.20).
    pub ui_screens: HashMap<String, ResolvedUiScreen>,
    /// Prefabs by ID (M51).
    pub prefabs: HashMap<String, ResolvedPrefab>,
    /// Tilesets by ID (redo 7.12).
    pub tilesets: HashMap<String, ResolvedFile>,
    /// Rooms by ID, each its map's ID too (redo 7.12).
    pub rooms: HashMap<String, ResolvedFile>,
    /// Data entries by kind, then ID (M61).
    pub data: BTreeMap<String, BTreeMap<String, ResolvedDataEntry>>,
    /// Physics layer names and their layers, 0 to 31 (`D-178`).
    pub physics_layers: HashMap<String, u32>,
    /// Physics materials by name.
    pub physics_materials: HashMap<String, PhysicsMaterial>,
    /// The boot group, empty unless a root sets one (redo 7.9).
    pub boot: BootGroup,
    /// Each entry's contract, sorted by section, then ID (redo 8.3): what
    /// `tungsten check` holds the entry's file to. Nothing at run time
    /// reads one.
    pub contracts: Vec<Contract>,
}

#[derive(Debug, Clone)]
pub struct ResolvedSprite {
    pub path: PathBuf,
    pub filter: FilterMode,
    pub normal_path: Option<PathBuf>,
    pub emissive_path: Option<PathBuf>,
    /// The maps it derives from its own pixels, where its entry gives a
    /// recipe in a file's place (redo 8.3).
    pub recipes: MapRecipes,
    /// Nine-slice insets `[left, top, right, bottom]` in source pixels.
    pub nine_slice: Option<[u32; 4]>,
    /// How the atlas packs it; `None` for whole.
    pub pack: Option<SpritePack>,
    /// Its place in a stack.
    pub place: Option<i32>,
    /// A sheet frame's `[x, y, width, height]` in its file (redo 7.9);
    /// `None` for a whole file.
    pub rect: Option<[u32; 4]>,
    /// The point drawn at the entity's position, in source pixels.
    pub anchor: Option<[f32; 2]>,
    /// Named points in source pixels, a sheet frame's its own (redo
    /// 7.10p).
    pub points: BTreeMap<String, [f32; 2]>,
    /// Named boxes, `[x, y, width, height]` in source pixels, a sheet
    /// frame's its own (redo 8.3).
    pub boxes: BTreeMap<String, [f32; 4]>,
}

/// A UI theme: the theme file's resolved path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedUiTheme {
    pub path: PathBuf,
}

/// A UI screen: the screen file's resolved path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedUiScreen {
    /// The screen file.
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct ResolvedAnimation {
    pub path: PathBuf,
}

/// A clip from an Aseprite file (redo 8.3): a tag's, or a file's with no
/// tag, as [`AnimationData::from_clip`](crate::assets::AnimationData::from_clip)
/// builds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedClip {
    /// The Aseprite file.
    pub path: PathBuf,
    /// Whether it loops: its tag's repeat is 0, or the file has no tag.
    pub looping: bool,
    /// Each frame's sprite ID and duration in milliseconds, in the order
    /// it plays.
    pub frames: Vec<(String, u32)>,
}

#[derive(Debug, Clone)]
pub struct ResolvedFont {
    pub path: PathBuf,
}

/// A font family: the `fonts` IDs of its faces, as the manifest lists them.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedFontFamily {
    /// Face IDs from the `fonts` section.
    pub faces: Vec<String>,
}

impl ResolvedFontFamily {
    /// A family of these face IDs.
    #[must_use]
    pub fn new(faces: Vec<String>) -> Self {
        Self { faces }
    }
}

#[non_exhaustive]
#[derive(Debug, Clone)]
pub struct ResolvedSound {
    pub path: PathBuf,
    pub looping: bool,
    pub volume: f32,
    /// The bus it plays on.
    pub bus: AudioBus,
    /// The voices of it that play at once, 1 to [`MAX_VOICES`].
    pub max_voices: u32,
}

#[derive(Debug, Clone)]
pub struct ResolvedTilemap {
    pub path: PathBuf,
}

/// A prefab: the prefab file's resolved path.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ResolvedPrefab {
    /// The prefab file, canonical when it resolves.
    pub path: PathBuf,
}

impl ResolvedPrefab {
    /// A prefab loaded from `path`.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

/// A room's or a tileset's resolved file (redo 7.12).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ResolvedFile {
    /// The file, canonical when it resolves.
    pub path: PathBuf,
}

impl ResolvedFile {
    /// An entry loaded from `path`.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

/// A data entry: the data file's resolved path (M61).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ResolvedDataEntry {
    /// The data file, canonical when it resolves.
    pub path: PathBuf,
}

impl ResolvedDataEntry {
    /// A data entry loaded from `path`.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

#[derive(Debug, Clone)]
pub struct ResolvedParticle {
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct ResolvedShader {
    pub path: PathBuf,
}

/// Resolved material: shader resolution is deferred to asset load (ID
/// allocation is a runtime, not a parse-time, concern).
#[derive(Debug, Clone)]
pub struct ResolvedMaterial {
    /// Manifest path that this entry was parsed from; fed back into the
    /// hot-reload routing to locate the source manifest after an edit.
    pub source_manifest: PathBuf,
    /// Name of the shader entry this material targets; resolved to a
    /// `ShaderAssetId` by `tungsten::asset_loader::load_materials`.
    pub shader: String,
    pub uniform_defaults: MaterialUniformDefaults,
}

/// Resolved post effect, as [`ResolvedMaterial`] is: its shader's name is
/// resolved at asset load.
#[derive(Debug, Clone)]
pub struct ResolvedPostEffect {
    /// Manifest path that this entry was parsed from.
    pub source_manifest: PathBuf,
    /// Name of the shader entry the effect draws with.
    pub shader: String,
    /// The entry's block defaults, which the effect's pass starts from.
    pub uniform_defaults: MaterialUniformDefaults,
}

/// Resolved particle mesh: validated geometry plus the manifest it came from.
#[derive(Debug, Clone)]
pub struct ResolvedParticleMesh {
    /// Manifest path that this entry was parsed from.
    pub source_manifest: PathBuf,
    pub mesh: ParticleMesh,
}

impl ResolvedManifest {
    /// Load one manifest, resolve paths relative to its parent and check that
    /// every material's shader is declared in the same file. Roots that refer
    /// to each other load through [`Self::load_and_merge_many`].
    pub fn load(manifest_path: impl AsRef<Path>) -> Result<Self, ManifestError> {
        let mut sink = Sink::first();
        let result = Self::load_unvalidated(manifest_path.as_ref(), &mut sink)?;
        result.validate_cross_refs(&mut sink)?;
        Ok(result)
    }

    /// Parse one manifest and resolve its paths, leaving references between
    /// entries unchecked. A checking sink takes a root that does not read or
    /// parse as an empty manifest, and leaves out each entry it reports.
    fn load_unvalidated(manifest_path: &Path, sink: &mut Sink<'_>) -> Result<Self, ManifestError> {
        let contents = match std::fs::read_to_string(manifest_path) {
            Ok(contents) => contents,
            Err(e) => {
                sink.report(ManifestError::Io {
                    path: manifest_path.display().to_string(),
                    source: e,
                })?;
                return Ok(Self::default());
            }
        };

        let raw: RawManifest = match serde_json::from_str(&contents) {
            Ok(raw) => raw,
            Err(e) => {
                sink.report(ManifestError::Parse {
                    path: manifest_path.display().to_string(),
                    source: e,
                })?;
                return Ok(Self::default());
            }
        };

        let base_dir = manifest_path.parent().unwrap_or(Path::new("."));

        let mut result = ResolvedManifest::default();

        for (id, entry) in raw.sprites {
            if entry.pack.is_some() && entry.nine_slice.is_some() {
                // Its slices are cut from the whole, which a cut one is not.
                let reason = "`pack` and `nine_slice` do not go together".into();
                sink.report(ManifestError::InvalidSprite { id, reason })?;
                continue;
            }
            let files = SpriteFiles {
                section: "sprites",
                path: &entry.path,
                normal_map: entry.normal_map.as_ref().and_then(MapSource::file),
                emissive_mask: entry.emissive_mask.as_ref().and_then(MapSource::file),
            };
            // A sprite with a file that did not resolve is left out.
            let Some((full_path, normal_path, emissive_path)) =
                files.resolve(base_dir, &id, sink)?
            else {
                continue;
            };
            if let Some(expect) = entry.expect {
                result.contracts.push(Contract {
                    manifest: manifest_path.to_path_buf(),
                    section: ContractSection::Sprites,
                    id: id.clone(),
                    file: full_path.clone(),
                    frames: vec![id.clone()],
                    expect,
                });
            }
            result.sprites.insert(
                id,
                ResolvedSprite {
                    path: full_path,
                    filter: entry.filter,
                    normal_path,
                    emissive_path,
                    recipes: map_recipes(entry.normal_map.as_ref(), entry.emissive_mask.as_ref()),
                    nine_slice: entry.nine_slice,
                    pack: entry.pack,
                    place: entry.place,
                    rect: None,
                    anchor: entry.anchor,
                    points: entry.points,
                    boxes: entry.boxes,
                },
            );
        }

        // Redo 7.9: each sheet's frames, after the sprites whose IDs they
        // must not take (`D-017`).
        let mut sheets: Vec<(String, SheetEntry)> = raw.sheets.into_iter().collect();
        sheets.sort_by(|a, b| a.0.cmp(&b.0));
        for (id, entry) in sheets {
            let files = SpriteFiles {
                section: "sheets",
                path: &entry.path,
                normal_map: entry.normal_map.as_ref().and_then(MapSource::file),
                emissive_mask: entry.emissive_mask.as_ref().and_then(MapSource::file),
            };
            let recipes = map_recipes(entry.normal_map.as_ref(), entry.emissive_mask.as_ref());
            let Some((full_path, normal_path, emissive_path)) =
                files.resolve(base_dir, &id, sink)?
            else {
                continue;
            };
            let count = entry.frame_count();
            let named = entry.check_names();
            let frames = match named.and_then(|()| sheet_frames(&full_path, entry.frame, count)) {
                Ok(frames) => frames,
                Err(reason) => {
                    sink.report(ManifestError::InvalidSheet { id, reason })?;
                    continue;
                }
            };
            let mut registered = Vec::new();
            for (n, rect) in frames.into_iter().enumerate() {
                let frame_id = entry.frame_id(&id, n);
                if result.sprites.contains_key(&frame_id) {
                    sink.report(ManifestError::DuplicateId { id: frame_id })?;
                    continue;
                }
                registered.push(frame_id.clone());
                result.sprites.insert(
                    frame_id,
                    ResolvedSprite {
                        path: full_path.clone(),
                        filter: entry.filter,
                        normal_path: normal_path.clone(),
                        emissive_path: emissive_path.clone(),
                        recipes: recipes.clone(),
                        nine_slice: None,
                        pack: entry.pack,
                        place: entry.place.as_ref().and_then(|place| place.at(n)),
                        rect: Some(rect),
                        anchor: entry.anchor.as_ref().and_then(|anchor| anchor.at(n)),
                        points: frame_points(&entry.points, n),
                        boxes: frame_boxes(&entry.boxes, n),
                    },
                );
            }
            if let Some(expect) = entry.expect {
                result.contracts.push(Contract {
                    manifest: manifest_path.to_path_buf(),
                    section: ContractSection::Sheets,
                    id,
                    file: full_path,
                    frames: registered,
                    expect,
                });
            }
        }

        for (id, entry) in raw.animations {
            let Some(full_path) = resolve_file(
                base_dir,
                &entry.path,
                sink,
                || format!("animations.{id}"),
                |path| ManifestError::MissingAnimationFile {
                    id: id.clone(),
                    path,
                },
            )?
            else {
                continue;
            };
            if let Some(expect) = entry.expect {
                result.contracts.push(Contract {
                    manifest: manifest_path.to_path_buf(),
                    section: ContractSection::Animations,
                    id: id.clone(),
                    file: full_path.clone(),
                    frames: Vec::new(),
                    expect,
                });
            }
            result
                .animations
                .insert(id, ResolvedAnimation { path: full_path });
        }

        // Redo 8.3: each Aseprite file's frames and clips, after the
        // sprites, sheets and animations whose IDs they must not take.
        let mut files: Vec<(String, AsepriteEntry)> = raw.aseprite.into_iter().collect();
        files.sort_by(|a, b| a.0.cmp(&b.0));
        for (id, entry) in files {
            let files = SpriteFiles {
                section: "aseprite",
                path: &entry.path,
                normal_map: None,
                emissive_mask: None,
            };
            let Some((full_path, _, _)) = files.resolve(base_dir, &id, sink)? else {
                continue;
            };
            let recipes = MapRecipes {
                normal: entry.normal_map,
                emissive: entry.emissive_mask,
            };
            let parts = match aseprite_parts(&id, &full_path, entry.filter, &recipes) {
                Ok(parts) => parts,
                Err(reason) => {
                    sink.report(ManifestError::InvalidAseprite { id, reason })?;
                    continue;
                }
            };
            let mut registered = Vec::new();
            for (frame_id, sprite) in parts.frames {
                if result.sprites.contains_key(&frame_id) || result.clips.contains_key(&frame_id) {
                    sink.report(ManifestError::DuplicateId { id: frame_id })?;
                    continue;
                }
                registered.push(frame_id.clone());
                result.sprites.insert(frame_id, sprite);
            }
            for (clip_id, clip) in parts.clips {
                if result.sprites.contains_key(&clip_id)
                    || result.animations.contains_key(&clip_id)
                    || result.clips.contains_key(&clip_id)
                {
                    sink.report(ManifestError::DuplicateId { id: clip_id })?;
                    continue;
                }
                result.clips.insert(clip_id, clip);
            }
            if let Some(expect) = entry.expect {
                result.contracts.push(Contract {
                    manifest: manifest_path.to_path_buf(),
                    section: ContractSection::Aseprite,
                    id,
                    file: full_path,
                    frames: registered,
                    expect,
                });
            }
        }

        for (id, entry) in raw.fonts {
            let Some(full_path) = resolve_file(
                base_dir,
                &entry.path,
                sink,
                || format!("fonts.{id}"),
                |path| ManifestError::MissingFontFile {
                    id: id.clone(),
                    path,
                },
            )?
            else {
                continue;
            };
            result.fonts.insert(id, ResolvedFont { path: full_path });
        }

        // Faces are checked against the merged graph, as material shaders are.
        for (id, entry) in raw.font_families {
            result
                .font_families
                .insert(id, ResolvedFontFamily { faces: entry.faces });
        }
        append_fallback(&mut result.font_fallback, raw.font_fallback);

        for (id, entry) in raw.sounds {
            let Some(full_path) = resolve_file(
                base_dir,
                &entry.path,
                sink,
                || format!("sounds.{id}"),
                |path| ManifestError::MissingSoundFile {
                    id: id.clone(),
                    path,
                },
            )?
            else {
                continue;
            };
            if let Some(expect) = entry.expect {
                result.contracts.push(Contract {
                    manifest: manifest_path.to_path_buf(),
                    section: ContractSection::Sounds,
                    id: id.clone(),
                    file: full_path.clone(),
                    frames: Vec::new(),
                    expect,
                });
            }
            result.sounds.insert(
                id,
                ResolvedSound {
                    path: full_path,
                    looping: entry.looping,
                    volume: entry.volume,
                    bus: entry.bus,
                    max_voices: entry.max_voices,
                },
            );
        }

        for (id, entry) in raw.tilemaps {
            let Some(full_path) = resolve_file(
                base_dir,
                &entry.path,
                sink,
                || format!("tilemaps.{id}"),
                |path| ManifestError::MissingTilemapFile {
                    id: id.clone(),
                    path,
                },
            )?
            else {
                continue;
            };
            result
                .tilemaps
                .insert(id, ResolvedTilemap { path: full_path });
        }

        for (id, entry) in raw.particles {
            let Some(full_path) = resolve_file(
                base_dir,
                &entry.path,
                sink,
                || format!("particles.{id}"),
                |path| ManifestError::MissingParticleFile {
                    id: id.clone(),
                    path,
                },
            )?
            else {
                continue;
            };
            if let Some(expect) = entry.expect {
                result.contracts.push(Contract {
                    manifest: manifest_path.to_path_buf(),
                    section: ContractSection::Particles,
                    id: id.clone(),
                    file: full_path.clone(),
                    frames: Vec::new(),
                    expect,
                });
            }
            result
                .particles
                .insert(id, ResolvedParticle { path: full_path });
        }

        for (id, entry) in raw.shaders {
            let Some(full_path) = resolve_file(
                base_dir,
                &entry.path,
                sink,
                || format!("shaders.{id}"),
                |path| ManifestError::MissingShaderFile {
                    id: id.clone(),
                    path,
                },
            )?
            else {
                continue;
            };
            result
                .shaders
                .insert(id, ResolvedShader { path: full_path });
        }

        for (id, entry) in raw.ui_themes {
            let Some(full_path) = resolve_file(
                base_dir,
                &entry.path,
                sink,
                || format!("ui_themes.{id}"),
                |path| ManifestError::MissingUiThemeFile {
                    id: id.clone(),
                    path,
                },
            )?
            else {
                continue;
            };
            result
                .ui_themes
                .insert(id, ResolvedUiTheme { path: full_path });
        }

        for (id, entry) in raw.ui_screens {
            let Some(full_path) = resolve_file(
                base_dir,
                &entry.path,
                sink,
                || format!("ui_screens.{id}"),
                |path| ManifestError::MissingUiScreenFile {
                    id: id.clone(),
                    path,
                },
            )?
            else {
                continue;
            };
            result
                .ui_screens
                .insert(id, ResolvedUiScreen { path: full_path });
        }

        for (id, entry) in raw.prefabs {
            let Some(full_path) = resolve_file(
                base_dir,
                &entry.path,
                sink,
                || format!("prefabs.{id}"),
                |path| ManifestError::MissingPrefabFile {
                    id: id.clone(),
                    path,
                },
            )?
            else {
                continue;
            };
            result
                .prefabs
                .insert(id, ResolvedPrefab { path: full_path });
        }

        for (id, entry) in raw.tilesets {
            let Some(full_path) = resolve_file(
                base_dir,
                &entry.path,
                sink,
                || format!("tilesets.{id}"),
                |path| ManifestError::MissingTilesetFile {
                    id: id.clone(),
                    path,
                },
            )?
            else {
                continue;
            };
            result.tilesets.insert(id, ResolvedFile::new(full_path));
        }

        for (id, entry) in raw.rooms {
            let Some(full_path) = resolve_file(
                base_dir,
                &entry.path,
                sink,
                || format!("rooms.{id}"),
                |path| ManifestError::MissingRoomFile {
                    id: id.clone(),
                    path,
                },
            )?
            else {
                continue;
            };
            result.rooms.insert(id, ResolvedFile::new(full_path));
        }

        for (kind, entries) in raw.data {
            let section = result.data.entry(kind.clone()).or_default();
            for (id, entry) in entries {
                let Some(full_path) = resolve_file(
                    base_dir,
                    &entry.path,
                    sink,
                    || format!("data.{kind}.{id}"),
                    |path| ManifestError::MissingDataFile {
                        kind: kind.clone(),
                        id: id.clone(),
                        path,
                    },
                )?
                else {
                    continue;
                };
                section.insert(id, ResolvedDataEntry { path: full_path });
            }
        }

        // The material -> shader reference is checked by the caller, on this
        // file alone (`load`) or on the merged graph (`load_and_merge_many`).
        let source_manifest = manifest_path
            .canonicalize()
            .unwrap_or_else(|_| manifest_path.to_path_buf());
        for (id, entry) in raw.materials {
            result.materials.insert(
                id,
                ResolvedMaterial {
                    source_manifest: source_manifest.clone(),
                    shader: entry.shader,
                    uniform_defaults: entry.uniform_defaults,
                },
            );
        }
        for (id, entry) in raw.post_effects {
            result.post_effects.insert(
                id,
                ResolvedPostEffect {
                    source_manifest: source_manifest.clone(),
                    shader: entry.shader,
                    uniform_defaults: entry.uniform_defaults,
                },
            );
        }

        // Sorted, so the layer or material an error names does not depend
        // on map order; a layer two names give keeps the smaller name.
        let mut layers: Vec<(String, u32)> = raw.physics_layers.into_iter().collect();
        layers.sort();
        for (name, layer) in layers {
            let reason = if !valid_layer_name(&name) {
                Some("a name must match [a-z][a-z0-9_]*".to_owned())
            } else if layer >= u32::BITS {
                Some(format!("a layer must be 0 to 31 (got {layer})"))
            } else {
                None
            };
            if let Some(reason) = reason {
                sink.report(ManifestError::InvalidPhysicsLayer { name, reason })?;
                continue;
            }
            if let Some((first, _)) = result.physics_layers.iter().find(|&(_, &l)| l == layer) {
                sink.report(ManifestError::PhysicsLayerTaken {
                    layer,
                    first: first.clone(),
                    second: name,
                })?;
                continue;
            }
            result.physics_layers.insert(name, layer);
        }
        let mut materials: Vec<(String, PhysicsMaterialEntry)> =
            raw.physics_materials.into_iter().collect();
        materials.sort_by(|a, b| a.0.cmp(&b.0));
        for (id, entry) in materials {
            match entry.resolve() {
                Ok(material) => {
                    result.physics_materials.insert(id, material);
                }
                Err(reason) => sink.report(ManifestError::InvalidPhysicsMaterial { id, reason })?,
            }
        }
        // Redo 7.9: the boot group, its IDs checked on the whole graph.
        result.boot = raw.boot.unwrap_or_default();

        // Sorted, so the mesh an error names does not depend on map order.
        let mut meshes: Vec<(String, ParticleMeshEntry)> =
            raw.particle_meshes.into_iter().collect();
        meshes.sort_by(|a, b| a.0.cmp(&b.0));
        for (id, mesh) in meshes {
            if let Err(reason) = mesh.validate() {
                sink.report(ManifestError::InvalidParticleMesh { id, reason })?;
                continue;
            }
            result.particle_meshes.insert(
                id,
                ResolvedParticleMesh {
                    source_manifest: source_manifest.clone(),
                    mesh,
                },
            );
        }
        result
            .contracts
            .sort_by(|a, b| (a.section, &a.id).cmp(&(b.section, &b.id)));

        Ok(result)
    }

    /// Load ordered roots into one graph; duplicate IDs are fatal (D-017).
    /// References between entries are checked once, on the merged graph, so a
    /// material may name a shader that another root declares, whatever the
    /// order of the roots (D-089).
    pub fn load_and_merge_many(
        roots: &[impl AsRef<Path>],
    ) -> Result<ResolvedManifest, ManifestError> {
        let mut sink = Sink::first();
        let mut merged = ResolvedManifest::default();
        for root in roots {
            let next = ResolvedManifest::load_unvalidated(root.as_ref(), &mut sink)?;
            merged.merge_entries(next, false, &mut sink)?;
        }
        merged.validate_cross_refs(&mut sink)?;
        Ok(merged)
    }

    /// Loads `roots` as [`Self::load_and_merge_many`] does, past every error,
    /// for `tungsten check`: a root that does not read or parse, or lies
    /// outside `folder`, is one issue and adds nothing; an entry whose file is
    /// missing or resolves outside `folder` (both canonicalized), a particle
    /// mesh that fails its check and an ID an earlier root declared are an
    /// issue each and are left out, the first declaration kept; then every
    /// material shader, family face and fallback family the graph lacks, and
    /// every file that backs two entries, is an issue. Returns the graph of
    /// what resolved and the issues, root by root, then the graph's sorted
    /// by ID. A root's own issues are sorted by their message.
    ///
    /// ```
    /// use tungsten_core::assets::{ManifestError, ResolvedManifest};
    ///
    /// let dir = std::env::temp_dir().join(format!("tungsten_check_doc_{}", std::process::id()));
    /// std::fs::create_dir_all(&dir).unwrap();
    /// std::fs::write(dir.join("hero.png"), b"").unwrap();
    /// let root = dir.join("manifest.json");
    /// std::fs::write(
    ///     &root,
    ///     r#"{ "sprites": { "hero": { "path": "hero.png" }, "gem": { "path": "gem.png" } },
    ///          "materials": { "glow": { "shader": "glow" } } }"#,
    /// )
    /// .unwrap();
    ///
    /// let (graph, issues) = ResolvedManifest::load_for_check(&[&root], &dir);
    /// assert!(graph.sprites.contains_key("hero"));
    /// assert_eq!(issues.len(), 2);
    /// assert!(issues.iter().all(|issue| issue.manifest == root));
    /// assert!(matches!(issues[0].error, ManifestError::MissingFile { .. }));
    /// assert!(matches!(issues[1].error, ManifestError::MaterialShaderMissing { .. }));
    /// std::fs::remove_dir_all(&dir).unwrap();
    /// ```
    #[must_use]
    pub fn load_for_check(roots: &[impl AsRef<Path>], folder: &Path) -> (Self, Vec<ManifestIssue>) {
        let mut issues = Vec::new();
        let mut sink = Sink {
            every: Some(Every {
                issues: &mut issues,
                folder: folder
                    .canonicalize()
                    .unwrap_or_else(|_| folder.to_path_buf()),
                root: PathBuf::new(),
                declared: HashMap::new(),
            }),
            folders: HashMap::new(),
        };
        let mut merged = ResolvedManifest::default();
        // A checking sink never stops a body, so each `Err` arm is unused.
        for root in roots {
            let root = root.as_ref();
            let Some(every) = sink.every.as_mut() else {
                break;
            };
            every.root = root.to_path_buf();
            let first = every.issues.len();
            if let Ok(canonical) = root.canonicalize()
                && !canonical.starts_with(&every.folder)
            {
                every.issues.push(ManifestIssue {
                    manifest: root.to_path_buf(),
                    error: ManifestError::OutsideFolder {
                        id: "manifest".to_owned(),
                        path: canonical.display().to_string(),
                    },
                });
                continue;
            }
            let Ok(next) = Self::load_unvalidated(root, &mut sink) else {
                continue;
            };
            if let Some(every) = sink.every.as_mut() {
                next.declare(&mut every.declared, root);
            }
            let _ = merged.merge_entries(next, false, &mut sink);
            if let Some(every) = sink.every.as_mut() {
                every.issues[first..].sort_by_cached_key(|issue| issue.error.to_string());
            }
        }
        let _ = merged.validate_cross_refs(&mut sink);
        drop(sink);
        (merged, issues)
    }

    /// Records `root` as the declaring root of each entry a cross reference
    /// can name, unless an earlier root declared it.
    fn declare(&self, declared: &mut HashMap<String, PathBuf>, root: &Path) {
        let keys = self
            .materials
            .keys()
            .map(|id| format!("materials.{id}"))
            .chain(
                self.post_effects
                    .keys()
                    .map(|id| format!("post_effects.{id}")),
            )
            .chain(
                self.font_families
                    .keys()
                    .map(|id| format!("font_families.{id}")),
            )
            .chain(
                self.font_fallback
                    .iter()
                    .map(|family| format!("font_fallback.{family}")),
            )
            .chain(self.prefabs.keys().map(|id| format!("prefabs.{id}")))
            .chain(self.rooms.keys().map(|id| format!("rooms.{id}")))
            .chain(self.data.iter().flat_map(|(kind, entries)| {
                entries.keys().map(move |id| format!("data.{kind}.{id}"))
            }));
        for key in keys {
            declared.entry(key).or_insert_with(|| root.to_path_buf());
        }
    }

    /// Every material's shader must be declared in this graph, and so must
    /// every font family's faces and every family in the fallback chain; and
    /// no file may back two prefab or data entries. Failures go to the sink
    /// by kind, each kind sorted by ID, so the first does not depend on map
    /// order.
    fn validate_cross_refs(&self, sink: &mut Sink<'_>) -> Result<(), ManifestError> {
        let mut missing: Vec<(&String, &ResolvedMaterial)> = self
            .materials
            .iter()
            .filter(|(_, material)| !self.shaders.contains_key(&material.shader))
            .collect();
        missing.sort_by(|a, b| a.0.cmp(b.0));
        for (id, material) in missing {
            sink.report_entry(
                &format!("materials.{id}"),
                ManifestError::MaterialShaderMissing {
                    id: id.clone(),
                    shader: material.shader.clone(),
                },
            )?;
        }
        let mut missing: Vec<(&String, &ResolvedPostEffect)> = self
            .post_effects
            .iter()
            .filter(|(_, effect)| !self.shaders.contains_key(&effect.shader))
            .collect();
        missing.sort_by(|a, b| a.0.cmp(b.0));
        for (id, effect) in missing {
            sink.report_entry(
                &format!("post_effects.{id}"),
                ManifestError::PostEffectShaderMissing {
                    id: id.clone(),
                    shader: effect.shader.clone(),
                },
            )?;
        }
        self.validate_font_refs(sink)?;
        self.validate_shared_files(sink)?;
        self.validate_rooms(sink)?;
        self.validate_boot(sink)
    }

    /// No ID is both a room and a tilemap (redo 7.12): a room's map is
    /// registered under the room's ID. Sorted by ID.
    fn validate_rooms(&self, sink: &mut Sink<'_>) -> Result<(), ManifestError> {
        let mut both: Vec<&String> = self
            .rooms
            .keys()
            .filter(|id| self.tilemaps.contains_key(*id))
            .collect();
        both.sort();
        for id in both {
            sink.report_entry(
                &format!("rooms.{id}"),
                ManifestError::RoomIsTilemap { id: id.clone() },
            )?;
        }
        Ok(())
    }

    /// Each file backs one prefab or data entry, since an edit routes to
    /// one (M61); each shared file is reported with its smallest pair of
    /// entries, the files in that pair's order.
    fn validate_shared_files(&self, sink: &mut Sink<'_>) -> Result<(), ManifestError> {
        let mut holders: HashMap<&Path, Vec<String>> = HashMap::new();
        for (id, prefab) in &self.prefabs {
            holders
                .entry(prefab.path.as_path())
                .or_default()
                .push(format!("prefabs.{id}"));
        }
        for (kind, entries) in &self.data {
            for (id, entry) in entries {
                holders
                    .entry(entry.path.as_path())
                    .or_default()
                    .push(format!("data.{kind}.{id}"));
            }
        }
        let mut shared: Vec<(String, String, &Path)> = holders
            .into_iter()
            .filter(|(_, names)| names.len() > 1)
            .map(|(path, mut names)| {
                names.sort();
                let second = names.swap_remove(1);
                let first = names.swap_remove(0);
                (first, second, path)
            })
            .collect();
        shared.sort();
        for (first, second, path) in shared {
            sink.report_entry(
                &second.clone(),
                ManifestError::SharedFile {
                    path: path.display().to_string(),
                    first,
                    second,
                },
            )?;
        }
        Ok(())
    }

    /// Every family face names a `fonts` entry and every chain entry a family
    /// (`D-115`); faces by family ID, then face ID, then chain entries by ID.
    fn validate_font_refs(&self, sink: &mut Sink<'_>) -> Result<(), ManifestError> {
        let mut missing_faces: Vec<(&String, &String)> = self
            .font_families
            .iter()
            .flat_map(|(family, entry)| entry.faces.iter().map(move |face| (family, face)))
            .filter(|(_, face)| !self.fonts.contains_key(*face))
            .collect();
        missing_faces.sort();
        for (family, face) in missing_faces {
            sink.report_entry(
                &format!("font_families.{family}"),
                ManifestError::FontFamilyFaceMissing {
                    family: family.clone(),
                    face: face.clone(),
                },
            )?;
        }
        let mut unknown: Vec<&String> = self
            .font_fallback
            .iter()
            .filter(|family| !self.font_families.contains_key(*family))
            .collect();
        unknown.sort();
        for family in unknown {
            sink.report_entry(
                &format!("font_fallback.{family}"),
                ManifestError::UnknownFallbackFamily {
                    family: family.clone(),
                },
            )?;
        }
        Ok(())
    }

    /// Merge another manifest; duplicate IDs are fatal (D-017), a data ID
    /// within its kind. A merged material's shader must already be in the
    /// graph or arrive with it, and so must a family's faces and a chain
    /// entry's family (`D-115`); no file may back two prefab or data entries.
    pub fn merge(&mut self, other: ResolvedManifest) -> Result<(), ManifestError> {
        self.merge_entries(other, true, &mut Sink::first())
    }

    /// `merge`, with the reference checks optional: a caller that merges
    /// several roots checks them once at the end instead. A checking sink
    /// keeps the first declaration of a repeated ID.
    fn merge_entries(
        &mut self,
        other: ResolvedManifest,
        check_refs: bool,
        sink: &mut Sink<'_>,
    ) -> Result<(), ManifestError> {
        // Redo 8.3: a contract goes where its entry goes, so one whose
        // entry an earlier root declared is left out with it.
        let contracts: Vec<Contract> = (other.contracts.into_iter())
            .filter(|contract| !self.declares(contract))
            .collect();
        // Redo 8.3: a clip's ID is no sprite's or animation's, whichever
        // root gives which.
        merge_section_beside(
            &mut self.sprites,
            other.sprites,
            |id| self.clips.contains_key(id),
            sink,
        )?;
        merge_section_beside(
            &mut self.animations,
            other.animations,
            |id| self.clips.contains_key(id),
            sink,
        )?;
        merge_section_beside(
            &mut self.clips,
            other.clips,
            |id| self.sprites.contains_key(id) || self.animations.contains_key(id),
            sink,
        )?;
        merge_section(&mut self.fonts, other.fonts, sink)?;
        merge_section(&mut self.sounds, other.sounds, sink)?;
        merge_section(&mut self.tilemaps, other.tilemaps, sink)?;
        merge_section(&mut self.particles, other.particles, sink)?;
        merge_section(&mut self.shaders, other.shaders, sink)?;
        for (id, material) in other.materials {
            if self.materials.contains_key(&id) {
                sink.report(ManifestError::DuplicateId { id })?;
                continue;
            }
            // Re-validate cross-ref: when a material merges in from a sibling
            // manifest, the shader may live in the merged graph we just built.
            if check_refs && !self.shaders.contains_key(&material.shader) {
                sink.report(ManifestError::MaterialShaderMissing {
                    id,
                    shader: material.shader,
                })?;
                continue;
            }
            self.materials.insert(id, material);
        }
        for (id, effect) in other.post_effects {
            if self.post_effects.contains_key(&id) {
                sink.report(ManifestError::DuplicateId { id })?;
                continue;
            }
            if check_refs && !self.shaders.contains_key(&effect.shader) {
                sink.report(ManifestError::PostEffectShaderMissing {
                    id,
                    shader: effect.shader,
                })?;
                continue;
            }
            self.post_effects.insert(id, effect);
        }
        merge_section(&mut self.particle_meshes, other.particle_meshes, sink)?;
        merge_section(&mut self.font_families, other.font_families, sink)?;
        merge_section(&mut self.ui_themes, other.ui_themes, sink)?;
        merge_section(&mut self.ui_screens, other.ui_screens, sink)?;
        merge_section(&mut self.prefabs, other.prefabs, sink)?;
        merge_section(&mut self.tilesets, other.tilesets, sink)?;
        merge_section(&mut self.rooms, other.rooms, sink)?;
        for (kind, entries) in other.data {
            let section = self.data.entry(kind.clone()).or_default();
            for (id, entry) in entries {
                if section.contains_key(&id) {
                    sink.report(ManifestError::DuplicateId {
                        id: format!("data.{kind}.{id}"),
                    })?;
                    continue;
                }
                section.insert(id, entry);
            }
        }
        append_fallback(&mut self.font_fallback, other.font_fallback);
        // Sorted, so the name an error gives does not depend on map order.
        let mut layers: Vec<(String, u32)> = other.physics_layers.into_iter().collect();
        layers.sort();
        for (name, layer) in layers {
            if self.physics_layers.contains_key(&name) {
                sink.report(ManifestError::DuplicateId {
                    id: format!("physics_layers.{name}"),
                })?;
                continue;
            }
            if let Some((first, _)) = self.physics_layers.iter().find(|&(_, &l)| l == layer) {
                sink.report(ManifestError::PhysicsLayerTaken {
                    layer,
                    first: first.clone(),
                    second: name,
                })?;
                continue;
            }
            self.physics_layers.insert(name, layer);
        }
        for (id, material) in other.physics_materials {
            if self.physics_materials.contains_key(&id) {
                sink.report(ManifestError::DuplicateId {
                    id: format!("physics_materials.{id}"),
                })?;
                continue;
            }
            self.physics_materials.insert(id, material);
        }
        // Redo 7.9: one root at most sets the boot group.
        if !other.boot.is_empty() {
            if self.boot.is_empty() {
                self.boot = other.boot;
            } else {
                sink.report(ManifestError::BootGroupTwice)?;
            }
        }
        self.contracts.extend(contracts);
        (self.contracts).sort_by(|a, b| (a.section, &a.id).cmp(&(b.section, &b.id)));
        if check_refs {
            self.validate_font_refs(sink)?;
            self.validate_shared_files(sink)?;
            self.validate_boot(sink)?;
        }
        Ok(())
    }

    /// Whether this graph already holds what `contract`'s entry registers:
    /// one of its frames, or its clip, sound or particle config's ID.
    fn declares(&self, contract: &Contract) -> bool {
        let sprite = |id: &String| self.sprites.contains_key(id) || self.clips.contains_key(id);
        match contract.section {
            ContractSection::Sprites | ContractSection::Sheets | ContractSection::Aseprite => {
                contract.frames.iter().any(sprite)
            }
            ContractSection::Animations => {
                self.animations.contains_key(&contract.id) || self.clips.contains_key(&contract.id)
            }
            ContractSection::Sounds => self.sounds.contains_key(&contract.id),
            ContractSection::Particles => self.particles.contains_key(&contract.id),
        }
    }

    /// The boot group's sprites and font must be declared in this graph
    /// (redo 7.9, `D-089`), and its hold finite and at least 0 (redo 7.11).
    fn validate_boot(&self, sink: &mut Sink<'_>) -> Result<(), ManifestError> {
        let boot = &self.boot;
        if let Some(hold) = boot.hold
            && !(hold.is_finite() && hold >= 0.0)
        {
            sink.report(ManifestError::InvalidBootHold { hold })?;
        }
        for (field, id) in [("logo", &boot.logo), ("bar", &boot.bar)] {
            if let Some(id) = id
                && !self.sprites.contains_key(id)
            {
                sink.report(ManifestError::UnknownBootAsset {
                    field,
                    section: "sprites",
                    id: id.clone(),
                })?;
            }
        }
        if let Some(id) = &boot.font
            && !self.fonts.contains_key(id)
        {
            sink.report(ManifestError::UnknownBootAsset {
                field: "font",
                section: "fonts",
                id: id.clone(),
            })?;
        }
        Ok(())
    }
}

/// Moves `other`'s entries into `section`; an ID it already holds is a
/// [`ManifestError::DuplicateId`] (D-017), the first kept.
fn merge_section<T>(
    section: &mut HashMap<String, T>,
    other: HashMap<String, T>,
    sink: &mut Sink<'_>,
) -> Result<(), ManifestError> {
    merge_section_beside(section, other, |_| false, sink)
}

/// [`merge_section`], an ID that `taken` holds elsewhere a
/// [`ManifestError::DuplicateId`] too (redo 8.3).
fn merge_section_beside<T>(
    section: &mut HashMap<String, T>,
    other: HashMap<String, T>,
    taken: impl Fn(&str) -> bool,
    sink: &mut Sink<'_>,
) -> Result<(), ManifestError> {
    for (id, entry) in other {
        if section.contains_key(&id) || taken(&id) {
            sink.report(ManifestError::DuplicateId { id })?;
            continue;
        }
        section.insert(id, entry);
    }
    Ok(())
}

/// Appends `more` to the chain in order, skipping families already in it, so
/// each keeps its first position (`D-115`).
fn append_fallback(chain: &mut Vec<String>, more: Vec<String>) {
    for family in more {
        if !chain.contains(&family) {
            chain.push(family);
        }
    }
}

#[cfg(test)]
#[path = "../tests/assets/manifest.rs"]
mod tests;
