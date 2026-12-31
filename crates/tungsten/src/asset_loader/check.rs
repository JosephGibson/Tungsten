//! `tungsten check`'s content stage (M70, `D-182`): every file the game's
//! manifests name, and every unlisted JSON file under a manifest's folder as
//! a scene, loaded with the engine's own per-file loaders into the game's
//! World, past every error. `App::run` calls it in place of the window when
//! `TUNGSTEN_CHECK` names a report file.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use tungsten_core::assets::manifest::{ResolvedSprite, is_aseprite_path};
use tungsten_core::assets::{
    AnchorExpect, AnimationData, AnimationRegistry, ClipExpect, Contract, ContractSection,
    Durations, FilterMode, MaterialRegistry, ParticleConfig, ParticleConfigRegistry,
    ParticleMeshRegistry, PrefabRegistry, ResolvedManifest, SceneData, SoundData, SoundRegistry,
    SpriteAsset, StagedLoad, StagedLoadError, TilemapData, TilemapRegistry, UvRect, drawn_box,
};
use tungsten_core::ui::{
    ScreenFile, ScreenFileError, ScreenNames, Theme, ThemeFile, UiBindings, UiScreenRegistry,
    UiThemeRegistry, UiTree, widgets,
};
use tungsten_core::{AssetRegistry, SpriteAlpha, TextureHandle, World};

use super::atlas::{aseprite_strip, decode_sprite_siblings};
use super::{
    UiScreenPaths, UiThemePaths, missing_particle_render_ref, prefab, unknown_font_tokens,
};
use crate::screens::{QUESTION, ScreenRegistry};

/// One error the check found: the file to fix, relative to the game's
/// folder and `/`-separated, and what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckError {
    pub(crate) file: PathBuf,
    pub(crate) message: String,
}

/// The handle a checked sprite is registered under: no renderer allocates
/// one (`D-048`), and nothing draws from a check's World.
const NO_TEXTURE: TextureHandle = TextureHandle(u32::MAX);

/// Loads `roots` and everything they name into `world`, in the harness's
/// order, each registry inserted before what checks against it, and returns
/// every error, in the order found. `game_dir` is the game's folder: every
/// root and entry must lie inside it, and every path the errors name is
/// made relative to it. The plugins have built, so prefabs, data entries,
/// map objects and scenes check against every registered component and
/// data kind; a new section loader gains its line here in the same change.
pub(crate) fn check_files(
    world: &mut World,
    roots: &[PathBuf],
    game_dir: &Path,
) -> Vec<CheckError> {
    let mut errors = Errors::default();

    // 1. The manifest roots, merged, each path inside the game's folder.
    let (manifest, issues) = ResolvedManifest::load_for_check(roots, game_dir);
    for issue in issues {
        errors.push(&issue.manifest, issue.error.to_string());
    }

    // 1b. The reserved names, which every load refuses, each reported.
    let (white, glow) = (super::ENGINE_WHITE, super::ENGINE_GLOW);
    if let Some(sprite) = manifest.sprites.get(white) {
        let message = format!("sprite '{white}' is reserved by the engine; rename it");
        errors.push(&sprite.path, message);
    }
    if let Some(material) = manifest.materials.get(glow) {
        let message = format!("material '{glow}' is reserved by the engine; rename it");
        errors.push(&material.source_manifest, message);
    }

    // 2. Sprites and their siblings, registered so every later reference,
    // and a game's own asset check, finds them.
    check_sprites(&manifest, world, &mut errors);

    // 3. Animations, then each frame's sprite.
    let mut animations = AnimationRegistry::new();
    for id in sorted(manifest.animations.keys()) {
        let path = &manifest.animations[id].path;
        let sprites = asset_registry(world);
        let data = match AnimationData::load(path, sprites) {
            Ok(data) => data,
            Err(e) => {
                errors.push(path, format!("Failed to load animation '{id}': {e}"));
                continue;
            }
        };
        for (i, frame) in data.frames.iter().enumerate() {
            if sprites.sprite(frame.sprite).is_none() {
                let name = sprites.sprite_name(frame.sprite).unwrap_or("?");
                errors.push(
                    path,
                    format!("Animation '{id}' frame {i} references unknown sprite ID '{name}'"),
                );
            }
        }
        animations.insert_with_path(id.clone(), data, path.clone());
    }
    // 3b. Aseprite files' clips (redo 8.3), each clip's first frame its
    // file lacks reported once.
    for id in sorted(manifest.clips.keys()) {
        let clip = &manifest.clips[id];
        let sprites = asset_registry(world);
        let data = AnimationData::from_clip(clip, sprites);
        if let Some((i, frame)) = (data.frames.iter().enumerate())
            .find(|(_, frame)| sprites.sprite(frame.sprite).is_none())
        {
            let name = sprites.sprite_name(frame.sprite).unwrap_or("?");
            errors.push(
                &clip.path,
                format!("Clip '{id}' frame {i} references unknown sprite ID '{name}'"),
            );
        }
        animations.insert(id.clone(), data);
    }
    world.insert_resource(animations);

    // 4. UI themes; each font token against the families and each look's
    // sprites against the manifest.
    let mut themes = UiThemeRegistry::new();
    let mut theme_paths = UiThemePaths::default();
    for id in sorted(manifest.ui_themes.keys()) {
        let path = &manifest.ui_themes[id].path;
        let theme = match ThemeFile::load(path) {
            Ok(file) => file.into_theme(),
            Err(e) => {
                errors.push(path, format!("Failed to load ui theme '{id}': {e}"));
                continue;
            }
        };
        for (token, family) in unknown_font_tokens(&theme, &manifest) {
            errors.push(
                path,
                format!(
                    "ui theme '{id}': fonts.{token} names family '{family}', which no font_families entry declares"
                ),
            );
        }
        for (name, look) in &theme.names.looks {
            for (field, sprite) in look.sprites() {
                if !lists_sprite(&manifest, world, sprite) {
                    errors.push(
                        path,
                        format!(
                            "ui theme '{id}': looks.{name}.{field}: no sprite '{sprite}' is in the manifest"
                        ),
                    );
                }
            }
        }
        themes.insert(id.clone(), theme);
        theme_paths.register(id.clone(), path.clone());
    }
    world.insert_resource(themes);
    world.insert_resource(theme_paths);

    // 4b. Screen files (redo 7.20), each against the names the plugins
    // registered and the themes give.
    check_screens(&manifest, world, &mut errors);

    // 5. Materials, post effects and particle meshes, as metadata: no
    // renderer uploads them.
    let mut materials = world
        .remove_resource::<MaterialRegistry>()
        .unwrap_or_default();
    for id in sorted(manifest.materials.keys()) {
        let material = &manifest.materials[id];
        materials.allocate(
            id,
            material.source_manifest.clone(),
            material.shader.clone(),
            material.uniform_defaults,
        );
    }
    world.insert_resource(materials);
    super::allocate_post_effects(&manifest, world);
    let mut meshes = world
        .remove_resource::<ParticleMeshRegistry>()
        .unwrap_or_default();
    for id in sorted(manifest.particle_meshes.keys()) {
        meshes.insert(id, manifest.particle_meshes[id].mesh.clone());
    }
    world.insert_resource(meshes);

    // 6. Sounds.
    let mut sounds = SoundRegistry::new();
    for id in sorted(manifest.sounds.keys()) {
        let entry = &manifest.sounds[id];
        match SoundData::decode(&entry.path) {
            Ok(data) => {
                let handle = sounds.register(id.clone(), data, entry.volume, entry.looping);
                sounds.set_bus(handle, entry.bus);
                sounds.set_max_voices(handle, entry.max_voices);
            }
            Err(e) => errors.push(&entry.path, format!("Failed to decode sound '{id}': {e}")),
        }
    }
    world.insert_resource(sounds);

    // 7. Tilemaps, then each tileset entry's sprite.
    let mut tilemaps = TilemapRegistry::new();
    for id in sorted(manifest.tilemaps.keys()) {
        let path = &manifest.tilemaps[id].path;
        let data = match TilemapData::load(path) {
            Ok(data) => data,
            Err(e) => {
                errors.push(path, format!("Failed to load tilemap '{id}': {e}"));
                continue;
            }
        };
        let sprites = asset_registry(world);
        for (i, sprite) in data.tileset.iter().enumerate() {
            if sprites.get_sprite(sprite).is_none() {
                errors.push(
                    path,
                    format!("Tilemap '{id}' tileset[{i}] references unknown sprite ID '{sprite}'"),
                );
            }
        }
        tilemaps.insert_with_path(id.clone(), data, path.clone());
    }
    world.insert_resource(tilemaps);

    // 8. Particle configs, then the sprite or mesh each draws with.
    let mut particles = ParticleConfigRegistry::new();
    let mut loaded: Vec<(&String, &PathBuf, std::sync::Arc<ParticleConfig>)> = Vec::new();
    for id in sorted(manifest.particles.keys()) {
        let path = &manifest.particles[id].path;
        match ParticleConfig::load(path) {
            Ok(config) => {
                particles.register(id.clone(), path.clone(), config.clone());
                loaded.push((id, path, config));
            }
            Err(e) => errors.push(path, format!("Failed to load particle config '{id}': {e}")),
        }
    }
    world.insert_resource(particles);
    for (id, path, config) in loaded {
        if let Some((kind, name)) = missing_particle_render_ref(&config, world) {
            errors.push(
                path,
                format!("Particle config '{id}' references unknown {kind} ID '{name}'"),
            );
        }
    }

    // 8b. Each entry's contract (redo 8.3), against what the stages before
    // registered.
    check_contracts(&manifest, world, &mut errors);

    // 9. The physics layer names and materials, which bodies name; the
    // tilesets and rooms (redo 7.12), whose collision layers name them, each
    // room's map registered; then the data entries and prefabs, in two
    // phases, and each prefab's sprite.
    super::load_physics_names(&manifest, world);
    super::room::check_rooms(&manifest, world, |path, message| {
        errors.push(path, message);
    });
    check_prefabs_and_data(&manifest, world, &mut errors);

    // 10. Each map's and each room's objects against the prefabs, and each
    // room's tileset sprites.
    if let Some(maps) = world.get_resource::<TilemapRegistry>() {
        for id in sorted(manifest.tilemaps.keys()) {
            if let Some(data) = maps.get(id)
                && let Err(e) = world.check_map_objects(id, data)
            {
                errors.push(&manifest.tilemaps[id].path, e.to_string());
            }
        }
        for id in sorted(manifest.rooms.keys()) {
            let Some(data) = maps.get(id) else {
                continue;
            };
            let path = &manifest.rooms[id].path;
            if let Err(e) = world.check_map_objects(id, data) {
                errors.push(path, super::room::object_finding(world, id, &e));
            }
            let sprites = world.get_resource::<AssetRegistry>();
            for (i, sprite) in data.tileset.iter().enumerate() {
                if sprites.is_none_or(|sprites| sprites.get_sprite(sprite).is_none()) {
                    errors.push(
                        path,
                        format!(
                            "room '{id}': its tileset's tiles[{i}] references unknown sprite ID '{sprite}'"
                        ),
                    );
                }
            }
        }
    }

    // 10b. The level rules on every room (redo 7.12).
    super::room::check_room_rules(&manifest, world, |path, message| {
        errors.push(path, message);
    });

    // 11. Scenes: every JSON file under a root's folder that no manifest
    // names.
    check_scenes(roots, game_dir, world, &mut errors);

    errors.finish(game_dir)
}

/// Parses each `ui_screens` file and links them, then holds every name each
/// uses to the World's ([`screen_names`]), each image's literal `sprite` to the
/// manifest's sprites or a reserved one (`D-317`), each error naming its
/// field, and the file questions are asked on ([`QUESTION`]) to the parts
/// it needs; inserts the registry and paths when the manifests list
/// screens, as a load does.
fn check_screens(manifest: &ResolvedManifest, world: &mut World, errors: &mut Errors) {
    if manifest.ui_screens.is_empty() {
        return;
    }
    let mut registry = UiScreenRegistry::new();
    let mut paths = UiScreenPaths::default();
    for id in sorted(manifest.ui_screens.keys()) {
        let path = &manifest.ui_screens[id].path;
        match ScreenFile::load(path) {
            Ok(file) => {
                registry.insert(id.clone(), file);
                paths.register(id.clone(), path.clone());
            }
            Err(ScreenFileError::Parse { source, .. }) => {
                errors.push(path, format!("ui screen '{id}': {source}"));
            }
            Err(e) => errors.push(path, format!("Failed to load ui screen '{id}': {e}")),
        }
    }
    for (id, issue) in registry.link() {
        let path = &manifest.ui_screens[&id].path;
        errors.push(path, format!("ui screen '{id}': {issue}"));
    }
    let names = screen_names(world, &registry);
    for id in registry.ids() {
        let path = &manifest.ui_screens[id].path;
        let Some(file) = registry.get(id) else {
            continue;
        };
        for issue in file.check(&names) {
            errors.push(path, format!("ui screen '{id}': {issue}"));
        }
        if id == QUESTION
            && let Some(why) = file.question_refusal()
        {
            errors.push(path, format!("ui screen '{id}': {why}"));
        }
        for (field, sprite) in file.sprites() {
            if !lists_sprite(manifest, world, &sprite) {
                errors.push(
                    path,
                    format!("ui screen '{id}': {field}: no sprite '{sprite}' is in the manifest"),
                );
            }
        }
    }
    world.insert_resource(registry);
    world.insert_resource(paths);
}

/// Whether the manifest lists sprite `name`, or the engine reserves it.
fn lists_sprite(manifest: &ResolvedManifest, world: &World, name: &str) -> bool {
    let assets = world.get_resource::<AssetRegistry>();
    manifest.sprites.contains_key(name)
        || assets.is_some_and(|assets| assets.get_sprite(name).is_some())
}

/// The names a screen file may use in `world`: the bindings, providers,
/// mounts and actions its [`UiBindings`] holds; the text styles, looks and
/// sizes the built-in theme, the tree's and every loaded theme name, with the
/// widgets' size defaults; and the screens a `push` opens, the registered
/// ones and `registry`'s files, those a data screen refuses apart, with
/// the files a `popup` opens and a `tooltip` shows.
pub(crate) fn screen_names(world: &World, registry: &UiScreenRegistry) -> ScreenNames {
    let mut names = world
        .get_resource::<UiBindings>()
        .map(UiBindings::names)
        .unwrap_or_default();
    let built_in = Theme::default();
    let mut themes = vec![&built_in];
    themes.extend(world.get_resource::<UiTree>().map(UiTree::theme));
    if let Some(loaded) = world.get_resource::<UiThemeRegistry>() {
        themes.extend(loaded.ids().into_iter().filter_map(|id| loaded.get(id)));
    }
    for theme in themes {
        names.styles.extend(theme.names.text_styles.keys().cloned());
        names.looks.extend(theme.names.looks.keys().cloned());
        names.sizes.extend(theme.names.sizes.keys().cloned());
    }
    names
        .sizes
        .extend(widgets::SIZES.iter().map(|(name, _)| (*name).to_owned()));
    if let Some(screens) = world.get_resource::<ScreenRegistry>() {
        names
            .screens
            .extend(screens.ids().into_iter().map(str::to_owned));
    }
    for id in registry.ids() {
        names.screens.insert(id.to_owned());
        let Some(file) = registry.get(id) else {
            continue;
        };
        let sets = [
            (file.data_screen_refusal().is_some(), &mut names.refused),
            (file.popup_refusal().is_none(), &mut names.popups),
            (file.tooltip_refusal().is_none(), &mut names.tooltips),
        ];
        for (member, set) in sets {
            if member {
                set.insert(id.to_owned());
            }
        }
    }
    names
}

/// Decodes each sprite's file once and its siblings against its size, and
/// checks each sheet frame against the image (redo 7.9), then registers each
/// sprite that decodes with a placeholder handle, and the reserved
/// `engine_white` after them unless a manifest sprite took its name.
fn check_sprites(manifest: &ResolvedManifest, world: &mut World, errors: &mut Errors) {
    let mut sizes: HashMap<&Path, Option<(u32, u32)>> = HashMap::new();
    for id in sorted(manifest.sprites.keys()) {
        let sprite = &manifest.sprites[id];
        let size = *sizes.entry(sprite.path.as_path()).or_insert_with(|| {
            // Redo 8.3: an Aseprite file composes every frame, so a cel's
            // error is its file's.
            let decoded = if is_aseprite_path(&sprite.path) {
                aseprite_strip(&sprite.path).map(|(strip, _)| strip.dimensions())
            } else {
                image::open(&sprite.path)
                    .map(|image| (image.width(), image.height()))
                    .map_err(anyhow::Error::from)
            };
            let size = match decoded {
                Ok(size) => size,
                Err(e) => {
                    errors.push(
                        &sprite.path,
                        format!("Failed to decode '{}': {e}", sprite.path.display()),
                    );
                    return None;
                }
            };
            decode_sprite_siblings(
                sprite.normal_path.as_deref(),
                sprite.emissive_path.as_deref(),
                size,
                |field, why| {
                    let file = match field {
                        "normal_map" => sprite.normal_path.as_ref(),
                        _ => sprite.emissive_path.as_ref(),
                    };
                    errors.push(
                        file.unwrap_or(&sprite.path),
                        format!("sprite '{id}' {field} {why}"),
                    );
                },
            );
            Some(size)
        });
        let Some(size) = size else {
            continue;
        };
        if let Some([x, y, width, height]) = sprite.rect
            && (x + width > size.0 || y + height > size.1)
        {
            errors.push(
                &sprite.path,
                format!(
                    "sprite '{id}''s frame {width}x{height} at ({x}, {y}) leaves its {}x{} image",
                    size.0, size.1
                ),
            );
            continue;
        }
        register_metadata(asset_registry(world), id, sprite, size, NO_TEXTURE, false);
    }
    // The reserved white texel after the manifest's, as a load registers
    // it, so a prefab may name it.
    let registry = asset_registry(world);
    if registry.get_sprite(super::ENGINE_WHITE).is_none() {
        registry.register_sprite(
            super::ENGINE_WHITE.to_string(),
            FilterMode::Nearest,
            1,
            1,
            PathBuf::new(),
            NO_TEXTURE,
            UvRect::FULL,
            None,
            None,
            None,
        );
        registry.set_sprite_alpha(super::ENGINE_WHITE, SpriteAlpha::Opaque);
    }
}

/// A sprite's size in source pixels from its file's, `(width, height)`:
/// a sheet frame's rect's, else the whole file's.
pub(crate) fn frame_size(sprite: &ResolvedSprite, file: (u32, u32)) -> (u32, u32) {
    sprite
        .rect
        .map_or(file, |[_, _, width, height]| (width, height))
}

/// Registers sprite `id`'s metadata with no pixels behind it, as `tungsten
/// check` and the headless harness do (redo 7.9): its size (its frame's, or
/// `file`'s for a whole file), filter, siblings, nine-slice, frame, anchor,
/// named points, named boxes and place, on `atlas` with full UVs, and lit
/// on it when `lit`.
pub(crate) fn register_metadata(
    registry: &mut AssetRegistry,
    id: &str,
    sprite: &ResolvedSprite,
    file: (u32, u32),
    atlas: TextureHandle,
    lit: bool,
) {
    let (width, height) = frame_size(sprite, file);
    registry.register_sprite(
        id.to_string(),
        sprite.filter,
        width,
        height,
        sprite.path.clone(),
        atlas,
        UvRect::FULL,
        sprite.normal_path.clone(),
        sprite.emissive_path.clone(),
        lit.then_some(atlas),
    );
    if sprite.nine_slice.is_some() {
        registry.set_sprite_nine_slice(id, sprite.nine_slice);
    }
    if sprite.rect.is_some() || sprite.anchor.is_some() {
        registry.set_sprite_frame(id, sprite.rect, sprite.anchor);
    }
    if !sprite.points.is_empty() {
        registry.set_sprite_points(id, sprite.points.clone());
    }
    if !sprite.boxes.is_empty() {
        registry.set_sprite_boxes(id, sprite.boxes.clone());
    }
    registry.set_sprite_place(id, sprite.place);
}

/// One way a file misses its contract: the field's path from `expect`,
/// what the contract states and what the file holds.
struct Miss {
    field: String,
    expected: String,
    actual: String,
}

impl Miss {
    fn new(field: impl Into<String>, expected: String, actual: String) -> Self {
        Self {
            field: field.into(),
            expected,
            actual,
        }
    }
}

/// Holds each entry's file to its contract (redo 8.3), each miss one error
/// on the manifest that states it: `<section>.<id>.expect.<field>`, the
/// expected value, the actual one and the file. Every miss is reported. A
/// contract whose file did not load is not held: the file's own error
/// stands.
fn check_contracts(manifest: &ResolvedManifest, world: &World, errors: &mut Errors) {
    for contract in &manifest.contracts {
        let mut misses = Vec::new();
        let expect = &contract.expect;
        match contract.section {
            ContractSection::Sprites | ContractSection::Sheets | ContractSection::Aseprite => {
                image_misses(manifest, contract, world, &mut misses);
            }
            ContractSection::Animations => {
                if let Some(sprites) = world.get_resource::<AssetRegistry>()
                    && let Some(data) = world
                        .get_resource::<AnimationRegistry>()
                        .and_then(|animations| animations.get(&contract.id))
                {
                    clip_misses("", data, sprites, &expect.clip, &mut misses);
                }
            }
            ContractSection::Sounds => {
                if let Some([min, max]) = expect.length
                    && let Some(sounds) = world.get_resource::<SoundRegistry>()
                    && let Some(sound) =
                        (sounds.get_by_id(&contract.id)).and_then(|h| sounds.get(h))
                {
                    let frames = sound.samples.len() / usize::from(sound.channels.max(1));
                    let length = frames as f64 / f64::from(sound.sample_rate.max(1));
                    if !(min..=max).contains(&length) {
                        let expected = format!("[{min}, {max}] seconds");
                        misses.push(Miss::new("length", expected, seconds(length)));
                    }
                }
            }
            ContractSection::Particles => {
                if let Some(most) = expect.max_alive
                    && let Some(configs) = world.get_resource::<ParticleConfigRegistry>()
                    && let Some(config) =
                        (configs.id_for_name(&contract.id)).and_then(|id| configs.get(id))
                    && config.max_alive > most
                {
                    let expected = format!("at most {most}");
                    misses.push(Miss::new(
                        "max_alive",
                        expected,
                        config.max_alive.to_string(),
                    ));
                }
            }
            _ => {}
        }
        for miss in misses {
            errors.push(
                &contract.manifest,
                format!(
                    "{}.{}.expect.{}: expected {}, got {} in {}",
                    contract.section.name(),
                    contract.id,
                    miss.field,
                    miss.expected,
                    miss.actual,
                    contract.file.display()
                ),
            );
        }
    }
}

/// An image contract's misses: `size`, `feet`, `anchor`, `points` and
/// `boxes` on every frame, a sheet's or an Aseprite file's miss naming the
/// first frame that misses; then `count` and an Aseprite file's `clips`.
/// Nothing when a frame did not register. A clip is held only where the
/// entry's file gave it, not where another entry took its ID.
fn image_misses(
    manifest: &ResolvedManifest,
    contract: &Contract,
    world: &World,
    misses: &mut Vec<Miss>,
) {
    let Some(sprites) = world.get_resource::<AssetRegistry>() else {
        return;
    };
    let Some(frames) = (contract.frames.iter())
        .map(|id| sprites.get_sprite(id).map(|sprite| (id.as_str(), sprite)))
        .collect::<Option<Vec<_>>>()
    else {
        return;
    };
    let expect = &contract.expect;
    let on = |id: &str| match contract.section {
        ContractSection::Sprites => String::new(),
        _ => format!(" on {id}"),
    };
    let first = |wrong: &dyn Fn(&SpriteAsset) -> bool| {
        frames.iter().copied().find(|(_, sprite)| wrong(sprite))
    };
    if let Some([width, height]) = expect.size
        && let Some((id, sprite)) = first(&|s| [s.width, s.height] != [width, height])
    {
        let actual = format!("[{}, {}]{}", sprite.width, sprite.height, on(id));
        misses.push(Miss::new("size", format!("[{width}, {height}]"), actual));
    }
    if let Some(row) = expect.feet
        && let Some((id, feet)) = feet_miss(contract, &frames, row)
    {
        let feet = feet.map_or_else(
            || "no pixel of alpha above 0".to_owned(),
            |feet| feet.to_string(),
        );
        misses.push(Miss::new(
            "feet",
            row.to_string(),
            format!("{feet}{}", on(id)),
        ));
    }
    match expect.anchor {
        Some(AnchorExpect::Held(held)) => {
            if let Some((id, sprite)) = first(&|s| s.anchor.is_some() != held) {
                let actual = format!("{}{}", sprite.anchor.is_some(), on(id));
                misses.push(Miss::new("anchor", held.to_string(), actual));
            }
        }
        Some(AnchorExpect::At(at)) => {
            if let Some((id, sprite)) = first(&|s| s.anchor != Some(at)) {
                let actual = sprite.anchor.map_or_else(|| "none".to_owned(), point);
                misses.push(Miss::new(
                    "anchor",
                    point(at),
                    format!("{actual}{}", on(id)),
                ));
            }
        }
        _ => {}
    }
    if let Some((id, sprite)) = first(&|s| {
        expect
            .points
            .iter()
            .any(|name| !s.points.contains_key(name))
    }) {
        let actual = format!("{}{}", names(sprite.points.keys()), on(id));
        misses.push(Miss::new("points", names(&expect.points), actual));
    }
    if let Some((id, sprite)) =
        first(&|s| expect.boxes.iter().any(|name| !s.boxes.contains_key(name)))
    {
        let actual = format!("{}{}", names(sprite.boxes.keys()), on(id));
        misses.push(Miss::new("boxes", names(&expect.boxes), actual));
    }
    if let Some(count) = expect.count
        && contract.frames.len() != count as usize
    {
        let actual = contract.frames.len().to_string();
        misses.push(Miss::new("count", count.to_string(), actual));
    }
    let animations = world.get_resource::<AnimationRegistry>();
    for (tag, clip) in &expect.clips {
        let id = format!("{}_{tag}", contract.id);
        let field = format!("clips.{tag}");
        let given = (manifest.clips.get(&id)).is_some_and(|clip| clip.path == contract.file);
        match animations.and_then(|animations| animations.get(&id).filter(|_| given)) {
            Some(data) => clip_misses(&format!("{field}."), data, sprites, clip, misses),
            None => misses.push(Miss::new(field, format!("the clip `{id}`"), "none".into())),
        }
    }
}

/// The first frame whose lowest row holding a pixel of alpha above 0 is
/// not `row`, and that row, `None` for a clear frame. Nothing when the file
/// does not decode, which the sprite stage reports.
fn feet_miss<'a>(
    contract: &Contract,
    frames: &[(&'a str, &SpriteAsset)],
    row: u32,
) -> Option<(&'a str, Option<u32>)> {
    let image = if is_aseprite_path(&contract.file) {
        aseprite_strip(&contract.file).ok()?.0
    } else {
        image::open(&contract.file).ok()?.to_rgba8()
    };
    frames.iter().find_map(|&(id, sprite)| {
        let [x, y, width, height] = (sprite.rect).unwrap_or([0, 0, image.width(), image.height()]);
        let cut = image::imageops::crop_imm(&image, x, y, width, height).to_image();
        let [_, top, _, tall] = drawn_box(cut.as_raw(), width);
        let feet = (tall > 0).then(|| top + tall - 1);
        (feet != Some(row)).then_some((id, feet))
    })
}

/// A clip's misses against `clip`, each field's path after `prefix`;
/// `sprites` names what it plays.
fn clip_misses(
    prefix: &str,
    data: &AnimationData,
    sprites: &AssetRegistry,
    clip: &ClipExpect,
    misses: &mut Vec<Miss>,
) {
    if let Some(frames) = clip.frames
        && data.frames.len() != frames as usize
    {
        let actual = data.frames.len().to_string();
        misses.push(Miss::new(
            format!("{prefix}frames"),
            frames.to_string(),
            actual,
        ));
    }
    let played: Vec<&str> = (data.frames.iter())
        .map(|frame| sprites.sprite_name(frame.sprite).unwrap_or("?"))
        .collect();
    if !clip.sprites.is_empty() && clip.sprites != played {
        let field = format!("{prefix}sprites");
        misses.push(Miss::new(field, names(&clip.sprites), names(&played)));
    }
    let durations: Vec<u32> = data.frames.iter().map(|frame| frame.duration_ms).collect();
    match &clip.durations {
        Some(Durations::Each(each)) if *each != durations => {
            let field = format!("{prefix}durations");
            misses.push(Miss::new(field, numbers(each), numbers(&durations)));
        }
        Some(Durations::Every(every)) if durations.iter().any(|ms| ms != every) => {
            let field = format!("{prefix}duration");
            misses.push(Miss::new(field, every.to_string(), numbers(&durations)));
        }
        _ => {}
    }
    if let Some(looping) = clip.looping
        && data.looping != looping
    {
        let field = format!("{prefix}looping");
        misses.push(Miss::new(
            field,
            looping.to_string(),
            data.looping.to_string(),
        ));
    }
}

/// `["a", "b"]`: names as a manifest lists them.
fn names(names: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    let quoted: Vec<String> = names
        .into_iter()
        .map(|name| format!("\"{}\"", name.as_ref()))
        .collect();
    format!("[{}]", quoted.join(", "))
}

/// `[2, 3]`: a point as a manifest gives it.
fn point([x, y]: [f32; 2]) -> String {
    format!("[{x}, {y}]")
}

/// `[100, 120]`.
fn numbers(numbers: &[u32]) -> String {
    let listed: Vec<String> = numbers.iter().map(u32::to_string).collect();
    format!("[{}]", listed.join(", "))
}

/// `seconds` to the microsecond, without trailing zeros, and its unit.
fn seconds(seconds: f64) -> String {
    let fixed = format!("{seconds:.6}");
    format!(
        "{} seconds",
        fixed.trim_end_matches('0').trim_end_matches('.')
    )
}

/// Stages every data file by kind, then ID, and every prefab file by ID,
/// commits them for a check, then checks each prefab's sprite.
fn check_prefabs_and_data(manifest: &ResolvedManifest, world: &mut World, errors: &mut Errors) {
    let mut load = StagedLoad::new();
    for (kind, entries) in &manifest.data {
        for (id, entry) in entries {
            if let Err(e) = load.add_data(world, kind, id.clone(), entry.path.clone()) {
                errors.push(
                    &entry.path,
                    format!("Failed to load data `{kind}` entry `{id}`: {e}"),
                );
            }
        }
    }
    for id in sorted(manifest.prefabs.keys()) {
        let path = &manifest.prefabs[id].path;
        if let Err(e) = load.add_prefab(id.clone(), path.clone()) {
            errors.push(path, format!("Failed to load prefab '{id}': {e}"));
        }
    }
    for failure in load.commit_for_check(world) {
        let path = match &failure {
            StagedLoadError::Prefab { id, .. } => manifest.prefabs.get(id).map(|e| &e.path),
            StagedLoadError::Data { kind, id, .. } => manifest
                .data
                .get(kind)
                .and_then(|entries| entries.get(id))
                .map(|e| &e.path),
            _ => None,
        };
        let file = path.cloned().unwrap_or_default();
        errors.push(&file, prefab::failure(&failure));
    }
    let Some(prefabs) = world.get_resource::<PrefabRegistry>() else {
        return;
    };
    let sprites = world.get_resource::<AssetRegistry>();
    for id in sorted(manifest.prefabs.keys()) {
        let Some(sprite) = prefabs.get(id).and_then(|prefab| prefab.sprite.as_ref()) else {
            continue;
        };
        // A name nothing interned is the prefab check's own error; one an
        // animation or a tilemap interned passes it with no sprite behind it.
        if sprites.is_some_and(|sprites| {
            sprites.sprite_id(&sprite.asset_id).is_some()
                && sprites.get_sprite(&sprite.asset_id).is_none()
        }) {
            errors.push(
                &manifest.prefabs[id].path,
                format!(
                    "prefab '{id}' references unknown sprite ID '{}'",
                    sprite.asset_id
                ),
            );
        }
    }
}

/// Loads every `.json` file under each root's folder, hidden folders
/// skipped, that is neither a root nor named by a manifest entry, as a
/// scene (`D-046`), then checks each entry's sprite. Each root is resolved
/// alone for the files it names, so an entry the merge left out as a
/// repeated ID still counts as listed.
fn check_scenes(roots: &[PathBuf], game_dir: &Path, world: &World, errors: &mut Errors) {
    let mut listed: HashSet<PathBuf> = HashSet::new();
    let mut folders: Vec<PathBuf> = Vec::new();
    for root in roots {
        listed.insert(canonical(root));
        let (alone, _) = ResolvedManifest::load_for_check(std::slice::from_ref(root), game_dir);
        listed.extend(manifest_files(&alone).map(|path| canonical(path)));
        let folder = match root.parent() {
            Some(folder) if !folder.as_os_str().is_empty() => folder,
            _ => Path::new("."),
        };
        folders.push(canonical(folder));
    }
    let mut scenes: Vec<PathBuf> = Vec::new();
    for folder in &folders {
        json_files(folder, &mut scenes);
    }
    scenes.sort();
    scenes.dedup();
    let sprites = world.get_resource::<AssetRegistry>();
    for path in scenes.into_iter().filter(|path| !listed.contains(path)) {
        let scene = match SceneData::load(&path, world) {
            Ok(scene) => scene,
            Err(e) => {
                errors.push(
                    &path,
                    format!("listed in no manifest, so loaded as a scene: {e}"),
                );
                continue;
            }
        };
        for (i, entry) in scene.entities.iter().enumerate() {
            let Some(sprite) = &entry.sprite else {
                continue;
            };
            if sprites.is_none_or(|sprites| sprites.get_sprite(&sprite.asset_id).is_none()) {
                errors.push(
                    &path,
                    format!(
                        "scene entity {i} references unknown sprite ID '{}'",
                        sprite.asset_id
                    ),
                );
            }
        }
    }
}

/// Every file `manifest`'s entries name; a new file section joins here.
fn manifest_files(manifest: &ResolvedManifest) -> impl Iterator<Item = &PathBuf> {
    let sprites = manifest.sprites.values().flat_map(|sprite| {
        std::iter::once(&sprite.path)
            .chain(sprite.normal_path.as_ref())
            .chain(sprite.emissive_path.as_ref())
    });
    let data = manifest
        .data
        .values()
        .flat_map(|entries| entries.values().map(|entry| &entry.path));
    sprites
        .chain(manifest.animations.values().map(|e| &e.path))
        .chain(manifest.fonts.values().map(|e| &e.path))
        .chain(manifest.sounds.values().map(|e| &e.path))
        .chain(manifest.tilemaps.values().map(|e| &e.path))
        .chain(manifest.particles.values().map(|e| &e.path))
        .chain(manifest.shaders.values().map(|e| &e.path))
        .chain(manifest.ui_themes.values().map(|e| &e.path))
        .chain(manifest.ui_screens.values().map(|e| &e.path))
        .chain(manifest.prefabs.values().map(|e| &e.path))
        .chain(manifest.tilesets.values().map(|e| &e.path))
        .chain(manifest.rooms.values().map(|e| &e.path))
        .chain(data)
}

/// The `.json` files under `dir`, recursively, canonical, skipping folders
/// whose name starts with `.`.
fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() || (kind.is_symlink() && path.is_dir()) {
            if !hidden {
                json_files(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "json") {
            out.push(canonical(&path));
        }
    }
}

/// The World's `AssetRegistry`, inserted when it has none.
fn asset_registry(world: &mut World) -> &mut AssetRegistry {
    if !world.has_resource::<AssetRegistry>() {
        world.insert_resource(AssetRegistry::new());
    }
    world.resource_mut::<AssetRegistry>()
}

fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn sorted<'a>(ids: impl Iterator<Item = &'a String>) -> Vec<&'a String> {
    let mut ids: Vec<&String> = ids.collect();
    ids.sort();
    ids
}

/// The errors found so far, with their files as the loaders name them.
#[derive(Default)]
struct Errors(Vec<(PathBuf, String)>);

impl Errors {
    fn push(&mut self, file: &Path, message: String) {
        self.0.push((file.to_path_buf(), message));
    }

    /// Each error with its file and every path in its message relative to
    /// `game_dir`, `/`-separated, and the message on one line.
    fn finish(self, game_dir: &Path) -> Vec<CheckError> {
        let mut prefixes: Vec<String> = Vec::new();
        for dir in [canonical(game_dir), game_dir.to_path_buf()] {
            let prefix = format!("{}{}", dir.display(), std::path::MAIN_SEPARATOR);
            if !prefixes.contains(&prefix) {
                prefixes.push(prefix);
            }
        }
        let relative = |text: &str| {
            let mut text = text.to_owned();
            for prefix in &prefixes {
                text = text.replace(prefix.as_str(), "");
            }
            text
        };
        self.0
            .into_iter()
            .map(|(file, message)| {
                let file = relative(&file.display().to_string());
                let message = slashes(&relative(&message)).replace(['\n', '\t'], " ");
                CheckError {
                    file: PathBuf::from(slashes(&file)),
                    message,
                }
            })
            .collect()
    }
}

/// `text`'s paths with `\` as `/` and no `\\?\` verbatim prefix on
/// Windows; unchanged elsewhere.
fn slashes(text: &str) -> String {
    if std::path::MAIN_SEPARATOR == '\\' {
        text.replace(r"\\?\", "").replace('\\', "/")
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
#[path = "../tests/check.rs"]
mod tests;
