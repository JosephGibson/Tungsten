//! Prefab files (W16b, M51): an entity kind in a file of its own, listed in
//! the manifest's `prefabs` section and spawned by ID, at once
//! ([`World::spawn_prefab`]) or at the frame's flush
//! ([`CommandBuffer::spawn_prefab`]); and the spawn of a Tiled map's
//! objects, whose classes name prefabs ([`World::spawn_map_objects`]).
//!
//! A prefab file holds a scene entry's fields without `transform`, parsed as
//! strictly as a scene (`D-153`): unknown keys fail, and so do a component
//! named twice and a key repeated inside a value.
//!
//! ```json
//! {
//!   "sprite": { "asset_id": "slime", "z_order": 2 },
//!   "tag": "enemy",
//!   "components": {
//!     "enemy": null,
//!     "rigid_body": { "kind": "dynamic", "shape": { "kind": "circle", "radius": 6 } }
//!   }
//! }
//! ```
//!
//! A spawn places the prefab at the caller's position as
//! `Transform.position`, with rotation 0 and scale 1, and gives the entity,
//! in order: the `Transform`, the `Sprite`, `Visibility`, the `Tag`, the
//! `Tween`, the components in name order, then each [`PreparedPrefab::with`]
//! bundle, in one archetype move. As in a scene entry, a later value wins
//! over an earlier one of its type. Every component is prepared against the
//! World before anything changes, so a spawn that fails leaves the World as
//! it was.
//!
//! A spawn queued from a source ([`CommandBuffer::spawn_prefab_from`]), such
//! as a spawner's, then takes what the World's spawn inheritance gives from
//! that source as the flush finds it ([`World::inherit_from_source`]), a
//! state's marker say, each type the spawn lacks, in one more move; a source
//! an earlier command despawned drops the spawn. A spawn prepared saved
//! ([`PreparedPrefab::saved`]) takes the run's next save ID at once and
//! gives it in its own move, with or without a source.
//!
//! A prefab file may be a variant of another (S-140): `"extends": "<id>"`
//! names its base, and its resolved form is the base's resolved fields with
//! the file's top-level fields over them, `components` merging component by
//! component, member by member, as a map object's properties merge (objects
//! recursively, arrays and scalars replaced). The registry keeps each
//! variant's file JSON, and every load's commit resolves every variant
//! again, so a base's reload reaches its variants.
//!
//! ```json
//! { "extends": "slime", "sprite": { "asset_id": "slime_red" },
//!   "components": { "health": { "max": 30 } } }
//! ```

use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use glam::Vec2;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use thiserror::Error;

use crate::assets::data;
use crate::assets::registry::{AssetRegistry, BoxShape, SpriteAssetId};
use crate::assets::scene::{
    MAX_POSITION, SceneSprite, SceneTween, default_visible, strict_components,
    within_position_bound,
};
use crate::assets::tilemap::{MapObject, TilemapData, TilemapRegistry};
use crate::component_registry::{
    CheckContext, ComponentError, ComponentRegistry, PreparedComponent, SpawnContext,
};
use crate::components::{Sprite, SpriteVariants, Tag, Transform, Visibility};
use crate::ecs::{Bundle, CommandBuffer, Entity, PendingEntity, World};
use crate::save::{SaveId, Saved};
use crate::tween::Tween;

/// One prefab file: a scene entry's fields without `transform`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct PrefabData {
    /// The prefab this one is a variant of, by ID (S-140). A load resolves
    /// it at its commit, its file's fields over the base's; a prefab
    /// inserted in code is taken as given, `extends` naming nothing to
    /// resolve.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extends: Option<String>,
    /// The sprite, by its manifest ID. The spawn interns the name, so a
    /// sprite that a later manifest reload registers draws from then on.
    /// With `variants`, each spawn shows one of the pool (redo 7.12, S-58):
    /// by its save identity once it has one, else by its spawn position.
    #[serde(default)]
    pub sprite: Option<SceneSprite>,
    /// The spawn's `Transform.scale` (redo 7.12, S-129), each axis finite
    /// and above 0; `[1, 1]` by default.
    #[serde(default = "one_scale", skip_serializing_if = "is_one_scale")]
    pub scale: [f32; 2],
    /// `Visibility.visible`, `= true`.
    #[serde(default = "default_visible")]
    pub visible: bool,
    /// The entity's `Tag`.
    #[serde(default)]
    pub tag: Option<String>,
    /// At most one tween, which spawns as a `Tween`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tweens: Vec<SceneTween>,
    /// Registered components by name, as a scene entry's: each value
    /// deserializes as the type its name was registered with and spawns
    /// after the fields above, in name order.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "strict_components"
    )]
    pub components: BTreeMap<String, Value>,
    /// How a room judges the prefab's sprite supported (redo 7.12,
    /// `D-214` generalized): on the ground, hung under a ceiling or against
    /// a wall. Read only by the level rules.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support: Option<crate::assets::room::Support>,
}

impl PrefabData {
    /// Reads and parses `path`, then checks its tweens and each component
    /// with `ComponentRegistry::check_in` against `world` (an empty registry
    /// when the World has none, so any component is unknown). The first
    /// error stops the load.
    ///
    /// A file that does not read is [`PrefabError::Io`]. Text that is not
    /// JSON, an unknown key at the top level, in `sprite` or in a tween, a
    /// component named twice and a key repeated inside a value are
    /// [`PrefabError::Parse`]. More than one tween, a tween that fails its
    /// checks, an unknown component, a value that does not deserialize and
    /// an asset ID that `world` lacks are [`PrefabError::Validation`], whose
    /// message names `tweens`, `tweens[0]` or the [`ComponentError`]; a
    /// missing prefab, data entry or animation's ID ends with the nearest
    /// one, as "; did you mean `<id>`?", when one is near. A component
    /// checks with the prefab's sprite, so a `box` it names is one of that
    /// sprite's, a missing one named with the sprite and the nearest box.
    ///
    /// A prefab that names other prefabs or data entries loads with them in
    /// one [`StagedLoad`](crate::assets::data::StagedLoad), which checks
    /// after every file is in place; so does a variant, which its commit
    /// resolves over its base. This reads the file's own fields.
    pub fn load(path: &Path, world: &World) -> Result<Self, PrefabError> {
        let (data, _) = Self::parse(path)?;
        data.validate(world)
            .map_err(|message| PrefabError::Validation {
                path: path.display().to_string(),
                message,
            })?;
        Ok(data)
    }

    /// Phase one of a load: reads and parses `path`, with no World check;
    /// for a variant (its file names `extends`), the file's JSON too, which
    /// the commit resolves over the base.
    pub(crate) fn parse(path: &Path) -> Result<(Self, Option<Value>), PrefabError> {
        let file = || path.display().to_string();
        let contents = std::fs::read_to_string(path).map_err(|source| PrefabError::Io {
            path: file(),
            source,
        })?;
        let parse = |source| PrefabError::Parse {
            path: file(),
            source,
        };
        let data: Self = serde_json::from_str(&contents).map_err(parse)?;
        if data.extends.is_none() {
            return Ok((data, None));
        }
        let json: Value = serde_json::from_str(&contents).map_err(parse)?;
        Ok((data, Some(json)))
    }

    /// Phase two of a load: the fields' checks, the sprite's `asset_id` and
    /// then each variant against the names the World's `AssetRegistry` holds
    /// (as a load-time sprite check reads one, an ability's `icon`), then
    /// each component's check against `world` and the sprite, a missing
    /// prefab, data, animation or sprite ID with the nearest one appended.
    pub(crate) fn validate(&self, world: &World) -> Result<(), String> {
        self.validate_fields()?;
        if let Some(sprite) = &self.sprite {
            let sprites = world.get_resource::<AssetRegistry>();
            let unknown = |name: &str| {
                sprites
                    .is_none_or(|sprites| sprites.sprite_id(name).is_none())
                    .then(|| {
                        let hint = sprites.and_then(|sprites| {
                            // Every interned name, as `sprite_id` accepts:
                            // a headless load interns and registers none.
                            let mut names: Vec<&str> = (0..)
                                .map_while(|index| sprites.sprite_name(SpriteAssetId::new(index)))
                                .collect();
                            names.sort_unstable();
                            data::nearest(name, names.into_iter())
                        });
                        format!("unknown sprite ID `{name}`{}", data::did_you_mean(hint))
                    })
            };
            if let Some(message) = unknown(&sprite.asset_id) {
                return Err(format!("sprite.asset_id: {message}"));
            }
            for (i, variant) in sprite.variants.iter().enumerate() {
                if let Some(message) = unknown(variant) {
                    return Err(format!("sprite.variants[{i}]: {message}"));
                }
            }
        }
        let empty = ComponentRegistry::new();
        let registry = world.get_resource::<ComponentRegistry>().unwrap_or(&empty);
        // A component may name one of the sprite's boxes: the base's, which
        // its variants are drawn on.
        let mut at = CheckContext::new(world);
        if let Some(sprite) = &self.sprite {
            at = at.with_sprite(&sprite.asset_id);
        }
        for (name, value) in &self.components {
            registry.check_in_context(name, value, &at).map_err(|err| {
                // A note carries its own nearest name.
                let hint = match &err {
                    ComponentError::MissingAsset { kind, id, note, .. } if note.is_empty() => {
                        data::suggestion(world, kind, id)
                    }
                    _ => None,
                };
                format!("{err}{}", data::did_you_mean(hint.as_deref()))
            })?;
        }
        Ok(())
    }

    /// Box `name` of the prefab's sprite at the prefab's scale, as its spawn
    /// sizes a `box` (redo 8.3): read from `world`'s [`AssetRegistry`];
    /// `None` without a sprite, its shape or the box. What reads a prefab's
    /// body or hit shapes from its data reads a `box` through it.
    #[must_use]
    pub fn sprite_box(&self, world: &World, name: &str) -> Option<BoxShape> {
        let sprite = self.sprite.as_ref()?;
        world
            .get_resource::<AssetRegistry>()?
            .sprite_shape(&sprite.asset_id)?
            .box_shape(name, Vec2::from(self.scale))
    }

    /// The checks of the prefab's own fields: a scale finite and above 0, a
    /// variant list naming no sprite twice, at most one tween, and each
    /// tween's own. [`load`](Self::load) runs them, and every spawn runs them
    /// again, since data deserialized in code and inserted into the
    /// [`PrefabRegistry`] skips the load.
    fn validate_fields(&self) -> Result<(), String> {
        let [x, y] = self.scale;
        if !(x.is_finite() && y.is_finite() && x > 0.0 && y > 0.0) {
            return Err(format!(
                "scale: each axis is finite and above 0 (got [{x}, {y}])"
            ));
        }
        if let Some(sprite) = &self.sprite {
            for (i, variant) in sprite.variants.iter().enumerate() {
                let earlier = std::iter::once(&sprite.asset_id).chain(&sprite.variants[..i]);
                if variant.is_empty() || earlier.into_iter().any(|seen| seen == variant) {
                    return Err(format!(
                        "sprite.variants[{i}]: `{variant}` is empty or already in the pool"
                    ));
                }
            }
        }
        if self.tweens.len() > 1 {
            return Err(format!(
                "tweens: a prefab holds at most one tween (got {})",
                self.tweens.len()
            ));
        }
        for (i, tween) in self.tweens.iter().enumerate() {
            tween
                .validate()
                .map_err(|msg| format!("tweens[{i}]: {msg}"))?;
        }
        Ok(())
    }
}

/// A prefab's default scale.
fn one_scale() -> [f32; 2] {
    [1.0, 1.0]
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
fn is_one_scale(scale: &[f32; 2]) -> bool {
    *scale == [1.0, 1.0]
}

/// The loaded prefabs by ID, a `World` resource: what
/// [`World::prepare_prefab`] reads. The umbrella's loader fills it from the
/// manifest's `prefabs` section. Each file backs one prefab.
#[derive(Debug, Default)]
pub struct PrefabRegistry {
    prefabs: BTreeMap<String, PrefabData>,
    /// Each prefab loaded from a file: the file, by ID.
    paths: BTreeMap<String, PathBuf>,
    /// The reverse of `paths`: the prefab each file routes to.
    path_to_id: HashMap<PathBuf, String>,
    /// The file JSON of each prefab whose file extends another, by ID, which
    /// every load's commit resolves again over its base (S-140); none for a
    /// prefab that extends nothing.
    variants: BTreeMap<String, Value>,
}

/// A prefab's registry entry as a staged load takes and puts it back: its
/// data, its file and, for a variant, the file's JSON.
pub(crate) struct StoredPrefab {
    pub(crate) data: PrefabData,
    pub(crate) path: Option<PathBuf>,
    pub(crate) variant: Option<Value>,
}

impl PrefabRegistry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `data` as prefab `id`, replacing a prefab of the same ID and
    /// dropping the file it was loaded from. The data is taken as given:
    /// each spawn checks it, no load's commit does, and hot reload routes no
    /// file to it.
    pub fn insert(&mut self, id: String, data: PrefabData) {
        self.drop_path(&id);
        self.variants.remove(&id);
        self.prefabs.insert(id, data);
    }

    /// [`insert`](Self::insert), keeping `path` for
    /// [`id_for_path`](Self::id_for_path), which hot reload reads. The ID's
    /// old file no longer routes to it, and a prefab that held `path` loses
    /// it.
    pub fn insert_with_path(&mut self, id: String, data: PrefabData, path: PathBuf) {
        self.drop_path(&id);
        self.release_path(&path);
        self.put_entry(
            id,
            StoredPrefab {
                data,
                path: Some(path),
                variant: None,
            },
        );
    }

    /// The prefab `id`.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&PrefabData> {
        self.prefabs.get(id)
    }

    /// The prefab IDs, sorted.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.prefabs.keys().map(String::as_str)
    }

    /// The ID of the prefab loaded from `path`.
    #[must_use]
    pub fn id_for_path(&self, path: &Path) -> Option<&str> {
        self.path_to_id.get(path).map(String::as_str)
    }

    /// The file prefab `id` was loaded from.
    pub(crate) fn path_of(&self, id: &str) -> Option<&Path> {
        self.paths.get(id).map(PathBuf::as_path)
    }

    /// How many prefabs are loaded.
    #[must_use]
    pub fn len(&self) -> usize {
        self.prefabs.len()
    }

    /// Whether no prefab is loaded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.prefabs.is_empty()
    }

    /// Drops the route of the file prefab `id` was loaded from.
    fn drop_path(&mut self, id: &str) {
        if let Some(path) = self.paths.remove(id) {
            self.path_to_id.remove(&path);
        }
    }

    /// The prefab `path` routes to loses the file, keeping its data.
    pub(crate) fn release_path(&mut self, path: &Path) -> Option<String> {
        let id = self.path_to_id.remove(path)?;
        self.paths.remove(&id);
        Some(id)
    }

    /// Gives prefab `id` the file `path` back.
    pub(crate) fn give_path(&mut self, id: &str, path: PathBuf) {
        if self.prefabs.contains_key(id) {
            self.path_to_id.insert(path.clone(), id.to_owned());
            self.paths.insert(id.to_owned(), path);
        }
    }

    /// Removes prefab `id` with its file's route and its variant's JSON.
    pub(crate) fn take_entry(&mut self, id: &str) -> Option<StoredPrefab> {
        let data = self.prefabs.remove(id)?;
        let path = self.paths.remove(id);
        if let Some(path) = &path {
            self.path_to_id.remove(path);
        }
        let variant = self.variants.remove(id);
        Some(StoredPrefab {
            data,
            path,
            variant,
        })
    }

    /// Puts `entry` as prefab `id`, routing its path to it; the caller has
    /// freed the path and the ID's old one.
    pub(crate) fn put_entry(&mut self, id: String, entry: StoredPrefab) {
        let StoredPrefab {
            data,
            path,
            variant,
        } = entry;
        if let Some(path) = path {
            self.path_to_id.insert(path.clone(), id.clone());
            self.paths.insert(id.clone(), path);
        }
        match variant {
            Some(json) => self.variants.insert(id.clone(), json),
            None => self.variants.remove(&id),
        };
        self.prefabs.insert(id, data);
    }

    /// Each file-backed variant resolved again over its base, in ID order:
    /// its data, or why it does not resolve (a base no prefab holds, with
    /// the nearest ID; a cycle, the chain named). A variant without its
    /// file, left by a lost file, is taken as given.
    pub(crate) fn resolve_variants(&self) -> Vec<(String, Result<PrefabData, String>)> {
        let mut resolved = BTreeMap::new();
        self.variants
            .keys()
            .filter(|id| self.paths.contains_key(*id))
            .map(|id| {
                let result = self
                    .resolved_json(id, &mut Vec::new(), &mut resolved)
                    .and_then(|json| {
                        serde_json::from_value(json)
                            .map_err(|e| format!("extends: the resolved prefab does not read: {e}"))
                    });
                (id.clone(), result)
            })
            .collect()
    }

    /// Prefab `id`'s resolved JSON: a variant's file over its base's
    /// resolved JSON, anything else its data as it serializes. `chain` holds
    /// the variants being resolved, outermost first; `resolved` caches each
    /// variant's.
    fn resolved_json<'a>(
        &'a self,
        id: &'a str,
        chain: &mut Vec<&'a str>,
        resolved: &mut BTreeMap<&'a str, Value>,
    ) -> Result<Value, String> {
        if let Some(json) = resolved.get(id) {
            return Ok(json.clone());
        }
        let file = (self.paths.contains_key(id))
            .then(|| self.variants.get(id))
            .flatten();
        let Some(file) = file else {
            let data = self.prefabs.get(id).expect("a resolved base is registered");
            return serde_json::to_value(data)
                .map_err(|e| format!("extends: prefab `{id}` does not serialize: {e}"));
        };
        if chain.contains(&id) {
            chain.push(id);
            let names: Vec<String> = chain.iter().map(|id| format!("`{id}`")).collect();
            return Err(format!("extends: a cycle: {}", names.join(" \u{2192} ")));
        }
        chain.push(id);
        let base = file
            .get("extends")
            .and_then(Value::as_str)
            .expect("a variant's file names its base");
        if !self.prefabs.contains_key(base) {
            let hint = data::nearest(base, self.prefabs.keys().map(String::as_str));
            let whose = match chain.as_slice() {
                [_] => String::new(),
                [.., last] => format!("`{last}` extends "),
                [] => unreachable!("the chain holds `id`"),
            };
            return Err(format!(
                "extends: {whose}unknown prefab `{base}`{}",
                data::did_you_mean(hint)
            ));
        }
        let json = overlay(self.resolved_json(base, chain, resolved)?, file);
        chain.pop();
        resolved.insert(id, json.clone());
        Ok(json)
    }

    /// Puts `data` in place of variant `id`'s, returning the old data.
    pub(crate) fn replace_resolved(&mut self, id: &str, data: PrefabData) -> Option<PrefabData> {
        self.prefabs
            .get_mut(id)
            .map(|slot| std::mem::replace(slot, data))
    }

    /// Every prefab loaded from a file, by ID, with its file.
    pub(crate) fn file_backed(&self) -> impl Iterator<Item = (&str, &PrefabData, &Path)> {
        self.paths.iter().filter_map(|(id, path)| {
            self.prefabs
                .get(id)
                .map(|data| (id.as_str(), data, path.as_path()))
        })
    }
}

/// A bundle a [`PreparedPrefab::with`] call added, waiting for its entity.
type Extra = Box<dyn FnOnce(&mut CommandBuffer, At)>;

/// Where a prepared prefab's run goes: a buffer's pending spawn, or a
/// fresh live entity.
#[derive(Clone, Copy)]
enum At {
    Pending(PendingEntity),
    Live(Entity),
}

impl At {
    fn insert<T: 'static>(self, buffer: &mut CommandBuffer, value: T) {
        match self {
            At::Pending(pending) => buffer.insert_pending(pending, value),
            At::Live(entity) => buffer.insert(entity, value),
        }
    }
}

/// One prefab spawn, built: its fields and every component prepared against
/// the World, nothing spawned yet. Spawn it now with
/// [`spawn`](Self::spawn), or queue it with [`CommandBuffer::spawn_prefab`].
/// `Debug` prints the ID.
pub struct PreparedPrefab {
    id: String,
    /// Whether a spawn from a saved source takes a save ID: prepared in a
    /// World with save state, and not [`unsaved`](Self::unsaved).
    saved: bool,
    /// The save ID [`saved`](Self::saved) took, plus one: a run's IDs stay
    /// below bit 31, and 32 bits fit the struct's padding, so a room's
    /// prepared objects cost what they did.
    taken: Option<NonZeroU32>,
    transform: Transform,
    sprite: Option<Sprite>,
    visibility: Visibility,
    tag: Option<Tag>,
    tween: Option<Tween>,
    components: Vec<PreparedComponent>,
    extras: Vec<Extra>,
}

impl PreparedPrefab {
    /// The prefab's ID.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Adds `bundle` after the prefab's own components, in the same
    /// archetype move: a state's `SceneEntity`, a game's own additions. A
    /// type the prefab already gives takes the bundle's value.
    #[must_use]
    pub fn with<B: Bundle>(mut self, bundle: B) -> Self {
        self.extras.push(Box::new(move |buffer, at| match at {
            At::Pending(pending) => buffer.insert_bundle_pending(pending, bundle),
            At::Live(entity) => buffer.insert_bundle(entity, bundle),
        }));
        self
    }

    /// Leaves it out of saves: a spawn from a saved source takes no save
    /// ID, as a hierarchy's children or presentation a load restarts.
    #[must_use]
    pub fn unsaved(mut self) -> Self {
        self.saved = false;
        self
    }

    /// Takes the run's next save ID now ([`take_id`](crate::save::take_id)),
    /// while the World saves: the spawn is one of its prefab in `area`
    /// (`None` for a global one), a [`Saved`] with the prefab's ID, given in
    /// the spawn's one archetype move by [`spawn`](Self::spawn) or
    /// [`CommandBuffer::spawn_prefab`], and a spawn from a source keeps it.
    /// A capture writes it whole, as a spawn from a saved source, which a
    /// restore spawns from its prefab in a World that has loaded `area`.
    /// It shows the sprite variant its ID picks. Without save state, or with
    /// an ID already taken, it does nothing.
    #[must_use]
    pub fn saved(mut self, world: &mut World, area: Option<&str>) -> Self {
        if self.taken.is_some() {
            return self;
        }
        let Some(id) = crate::save::take_id(world) else {
            return self;
        };
        let taken = u32::try_from(id.0 + 1).ok().and_then(NonZeroU32::new);
        debug_assert!(taken.is_some(), "a run's save IDs stay below bit 31");
        self.taken = taken;
        if let Some(sprite) = &mut self.sprite
            && let Some(variant) = variant_of(world, &self.id, id)
        {
            sprite.asset_id = variant;
        }
        let saved = Saved {
            id,
            area: area.map(str::to_owned),
            prefab: Some(self.id.clone()),
        };
        self.extras
            .push(Box::new(move |buffer, at| at.insert(buffer, saved)));
        self
    }

    /// The save ID [`saved`](Self::saved) took; `None` before, or without
    /// save state.
    #[must_use]
    pub fn save_id(&self) -> Option<SaveId> {
        self.taken.map(|taken| SaveId(u64::from(taken.get()) - 1))
    }

    /// Spawns it now, in one archetype move, and returns the entity.
    pub fn spawn(self, world: &mut World) -> Entity {
        let entity = world.spawn();
        let mut buffer = CommandBuffer::new();
        self.record(&mut buffer, At::Live(entity));
        world.flush(buffer);
        entity
    }

    /// Records the run: every value on one target, back to back, so the
    /// flush moves the entity once (`D-084`).
    fn record(self, buffer: &mut CommandBuffer, at: At) {
        let Self {
            transform,
            sprite,
            visibility,
            tag,
            tween,
            components,
            extras,
            ..
        } = self;
        at.insert(buffer, transform);
        if let Some(sprite) = sprite {
            at.insert(buffer, sprite);
        }
        at.insert(buffer, visibility);
        if let Some(tag) = tag {
            at.insert(buffer, tag);
        }
        if let Some(tween) = tween {
            at.insert(buffer, tween);
        }
        for component in components {
            match at {
                At::Pending(pending) => component.insert_pending(buffer, pending),
                At::Live(entity) => component.insert_live(buffer, entity),
            }
        }
        for extra in extras {
            extra(buffer, at);
        }
    }
}

/// The variant prefab `prefab`'s spawn shows under save identity `id`,
/// when its sprite names variants, which the preparing interned.
fn variant_of(world: &World, prefab: &str, id: SaveId) -> Option<SpriteAssetId> {
    let sprite = world
        .get_resource::<PrefabRegistry>()?
        .get(prefab)?
        .sprite
        .as_ref()?;
    if sprite.variants.is_empty() {
        return None;
    }
    let index = crate::components::variant_by_save_id(id, sprite.variants.len() + 1);
    let name = match index {
        0 => &sprite.asset_id,
        _ => &sprite.variants[index - 1],
    };
    world.get_resource::<AssetRegistry>()?.sprite_id(name)
}

impl fmt::Debug for PreparedPrefab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreparedPrefab")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// A prefab spawn built against the World, its sprite name not yet
/// interned: everything that can fail has passed.
struct Built {
    id: String,
    transform: Transform,
    sprite: Option<BuiltSprite>,
    visible: bool,
    tag: Option<String>,
    tween: Option<Tween>,
    components: Vec<PreparedComponent>,
}

/// A built spawn's sprite: its `SceneSprite` but the variants, which the
/// interning reads from the prefab, so a built spawn costs what it did
/// before them (02's `rooms` row holds a room's built objects).
struct BuiltSprite {
    asset_id: String,
    color: [u8; 4],
    z_order: i32,
}

impl Built {
    /// Prepares `components`, the prefab's or a map object's overrides of
    /// them, at `position`, reading `world` only.
    fn new(
        world: &World,
        id: &str,
        data: &PrefabData,
        components: &BTreeMap<String, Value>,
        position: Vec2,
    ) -> Result<Self, ComponentError> {
        let empty = ComponentRegistry::new();
        let registry = world.get_resource::<ComponentRegistry>().unwrap_or(&empty);
        let mut transform = Transform::from_position(position);
        transform.scale = Vec2::from(data.scale);
        // The base sprite, borrowed: its variants are picked after, on the
        // same body.
        let mut at = SpawnContext::new(world, transform);
        if let Some(sprite) = &data.sprite {
            at = at.with_sprite(&sprite.asset_id);
        }
        let components = components
            .iter()
            .map(|(name, value)| registry.prepare(name, value, &at))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            id: id.to_owned(),
            transform,
            sprite: data.sprite.as_ref().map(|sprite| BuiltSprite {
                asset_id: sprite.asset_id.clone(),
                color: sprite.color,
                z_order: sprite.z_order,
            }),
            visible: data.visible,
            tag: data.tag.clone(),
            tween: data.tweens.first().map(SceneTween::into_tween),
            components,
        })
    }

    /// Interns the sprite's name, and its variants' with it: the one step
    /// that changes the World. With variants, the sprite is the one its
    /// spawn position picks until a save identity picks again.
    fn intern(self, world: &mut World) -> PreparedPrefab {
        let names: Vec<String> = world
            .get_resource::<PrefabRegistry>()
            .and_then(|prefabs| prefabs.get(&self.id))
            .and_then(|data| data.sprite.as_ref())
            .filter(|sprite| !sprite.variants.is_empty())
            .map(|sprite| sprite.variants.clone())
            .unwrap_or_default();
        let mut variants = None;
        let sprite = self.sprite.map(|sprite| {
            let registry = world
                .get_resource_mut::<AssetRegistry>()
                .unwrap_or_else(|| {
                    panic!(
                        "prefab `{}` names sprite `{}` and the World has no AssetRegistry",
                        self.id, sprite.asset_id
                    )
                });
            let mut asset_id = registry.intern_sprite(&sprite.asset_id);
            if !names.is_empty() {
                let pool: Vec<_> = std::iter::once(asset_id)
                    .chain(names.iter().map(|name| registry.intern_sprite(name)))
                    .collect();
                let pool = SpriteVariants::new(pool);
                asset_id = pool.by_position(self.transform.position);
                variants = Some(pool);
            }
            Sprite {
                asset_id,
                color: sprite.color,
                z_order: sprite.z_order,
                material_id: None,
            }
        });
        // The pool rides the run as an extra, so a prefab without variants
        // prepares as it did.
        let mut extras: Vec<Extra> = Vec::new();
        if let Some(variants) = variants {
            extras.push(Box::new(move |buffer, at| at.insert(buffer, variants)));
        }
        PreparedPrefab {
            id: self.id,
            saved: crate::save::saving(world),
            taken: None,
            transform: self.transform,
            sprite,
            visibility: Visibility {
                visible: self.visible,
            },
            tag: self.tag.map(Tag::new),
            tween: self.tween,
            components: self.components,
            extras,
        }
    }
}

impl World {
    /// Builds a spawn of prefab `id` at `position`, its top-left as
    /// `Transform.position`: its fields, and each component prepared against
    /// this World with a `SpawnContext` at that transform. Nothing spawns
    /// until [`PreparedPrefab::spawn`] or [`CommandBuffer::spawn_prefab`].
    /// The sprite's name is interned only after every component has
    /// prepared, so an error leaves the World as it was.
    ///
    /// # Errors
    ///
    /// [`PrefabError::Unknown`] when the World has no [`PrefabRegistry`] or
    /// no prefab `id`; [`PrefabError::Position`] when `position` is not
    /// finite or lies past ±2^24 on either axis, a scene transform's bound;
    /// [`PrefabError::Invalid`] when the prefab's own fields fail the checks
    /// a load runs (data inserted in code); [`PrefabError::Component`] for
    /// the first component that does not prepare, such as one naming an
    /// asset the World no longer holds.
    ///
    /// # Panics
    ///
    /// When the prefab names a sprite and the World has no `AssetRegistry`
    /// (`D-022`).
    pub fn prepare_prefab(
        &mut self,
        id: &str,
        position: impl Into<Vec2>,
    ) -> Result<PreparedPrefab, PrefabError> {
        let position = position.into();
        let built = {
            let data = self
                .get_resource::<PrefabRegistry>()
                .and_then(|prefabs| prefabs.get(id))
                .ok_or_else(|| PrefabError::Unknown { id: id.to_owned() })?;
            if !within_position_bound(position.x, position.y) {
                return Err(PrefabError::Position {
                    id: id.to_owned(),
                    position,
                });
            }
            data.validate_fields()
                .map_err(|message| PrefabError::Invalid {
                    id: id.to_owned(),
                    message,
                })?;
            Built::new(self, id, data, &data.components, position).map_err(|source| {
                PrefabError::Component {
                    id: id.to_owned(),
                    source: Box::new(source),
                }
            })?
        };
        Ok(built.intern(self))
    }

    /// Spawns prefab `id` at `position` now, in one archetype move:
    /// [`prepare_prefab`](Self::prepare_prefab), then
    /// [`PreparedPrefab::spawn`]. A system spawns through its
    /// `CommandBuffer` instead ([`CommandBuffer::spawn_prefab`]).
    ///
    /// ```
    /// use serde::Deserialize;
    /// use serde_json::json;
    /// use tungsten_core::{PrefabData, PrefabRegistry, Transform, World};
    ///
    /// #[derive(Debug, Deserialize, PartialEq)]
    /// struct Gem {
    ///     value: u32,
    /// }
    ///
    /// let mut world = World::new();
    /// world.register_component::<Gem>("gem");
    /// // A prefab file's contents; a game's loader reads them from the
    /// // manifest's `prefabs` section.
    /// let gem: PrefabData =
    ///     serde_json::from_value(json!({ "components": { "gem": { "value": 5 } } })).unwrap();
    /// let mut prefabs = PrefabRegistry::new();
    /// prefabs.insert("gem".to_string(), gem);
    /// world.insert_resource(prefabs);
    ///
    /// let entity = world.spawn_prefab("gem", [40.0, 16.0]).unwrap();
    /// assert_eq!(world.get::<Gem>(entity), Some(&Gem { value: 5 }));
    /// assert_eq!(world.get::<Transform>(entity).unwrap().position.x, 40.0);
    /// let err = world.spawn_prefab("ruby", [0.0, 0.0]).unwrap_err();
    /// assert_eq!(err.to_string(), "unknown prefab `ruby`");
    /// ```
    ///
    /// # Errors
    ///
    /// As [`prepare_prefab`](Self::prepare_prefab).
    ///
    /// # Panics
    ///
    /// As [`prepare_prefab`](Self::prepare_prefab).
    pub fn spawn_prefab(
        &mut self,
        id: &str,
        position: impl Into<Vec2>,
    ) -> Result<Entity, PrefabError> {
        Ok(self.prepare_prefab(id, position)?.spawn(self))
    }

    /// Checks every object of `data` that has a class against this World,
    /// as [`prepare_map_objects`](Self::prepare_map_objects) would build
    /// it: its prefab exists, its properties apply, and each resulting
    /// component passes `ComponentRegistry::check_in`. `map` names the map
    /// in errors. A load runs it once the prefabs have loaded.
    ///
    /// The prefab's own fields are checked as a spawn checks them.
    ///
    /// # Errors
    ///
    /// [`PrefabError::Object`] for the first object that fails.
    pub fn check_map_objects(&self, map: &str, data: &TilemapData) -> Result<(), PrefabError> {
        let empty = ComponentRegistry::new();
        let registry = self.get_resource::<ComponentRegistry>().unwrap_or(&empty);
        for_each_classed_object(self, map, data, |object, prefab, components| {
            prefab
                .validate_fields()
                .map_err(|message| format!("prefab `{}`: {message}", object.class))?;
            // Against the prefab's sprite, as its spawn checks (redo 8.3).
            let mut at = CheckContext::new(self);
            if let Some(sprite) = &prefab.sprite {
                at = at.with_sprite(&sprite.asset_id);
            }
            for (name, value) in components {
                registry
                    .check_in_context(name, value, &at)
                    .map_err(|err| format!("prefab `{}`: {err}", object.class))?;
            }
            Ok(())
        })
    }

    /// Prepares every object that has a class in the `TilemapRegistry`'s map
    /// `map`, in layer and file order: its prefab at `origin + position`,
    /// with its properties over the prefab's components. An object without
    /// a class is a marker the game reads from
    /// [`TilemapData::object_layers`]. The sprites' names are interned only
    /// after every object has prepared, so an error leaves the World as it
    /// was. Each `PreparedPrefab` may go to [`CommandBuffer::spawn_prefab`].
    ///
    /// Properties reach `components` only, applied in name order. A name is
    /// a dotted path: its first segment names a component, added as `{}`
    /// when the prefab lacks it, and each later segment steps into an
    /// object's member (created as `{}` while segments remain) or, when all
    /// digits, an existing array element. The value replaces what the path
    /// names, except an object (a Tiled class property), which merges member
    /// by member; no property removes a member, so a class property that
    /// switches a tagged value's variant fails the check at the leftover
    /// field. A one-segment name needs a class value. The prefab's sprite,
    /// visibility, tag and tween stay as its file gives them.
    ///
    /// # Errors
    ///
    /// [`PrefabError::UnknownMap`] when the map is not registered;
    /// [`PrefabError::Object`] for the first object whose prefab is
    /// unknown or fails the checks of its own fields, whose property does
    /// not apply, whose position lies past ±2^24, or whose component fails.
    ///
    /// # Panics
    ///
    /// As [`prepare_prefab`](Self::prepare_prefab).
    pub fn prepare_map_objects(
        &mut self,
        map: &str,
        origin: impl Into<Vec2>,
    ) -> Result<Vec<PreparedPrefab>, PrefabError> {
        let prepared = self.prepare_map_objects_named(map, origin)?;
        Ok(prepared.into_iter().map(|(prefab, _)| prefab).collect())
    }

    /// [`prepare_map_objects`](Self::prepare_map_objects), each with its
    /// object's name, the empty string when Tiled gave none: the form a
    /// game takes to spawn each object itself, with
    /// [`PreparedPrefab::with`] adding what its run needs in the spawn's
    /// own archetype move, and to name the ones it saves.
    ///
    /// # Errors
    ///
    /// As [`prepare_map_objects`](Self::prepare_map_objects).
    ///
    /// # Panics
    ///
    /// As [`prepare_prefab`](Self::prepare_prefab).
    pub fn prepare_map_objects_named(
        &mut self,
        map: &str,
        origin: impl Into<Vec2>,
    ) -> Result<Vec<(PreparedPrefab, String)>, PrefabError> {
        let origin = origin.into();
        let built = {
            let data = self
                .get_resource::<TilemapRegistry>()
                .and_then(|maps| maps.get(map))
                .ok_or_else(|| PrefabError::UnknownMap {
                    map: map.to_owned(),
                })?;
            build_objects(self, map, data, origin, |_| true)?
        };
        Ok(built
            .into_iter()
            .map(|(next, name)| (next.intern(self), name))
            .collect())
    }

    /// [`prepare_map_objects_named`](Self::prepare_map_objects_named) for
    /// `data`, map `map` as it will be once registered (a room's patch,
    /// redo 7.12): the objects `keep` admits, in layer and file order.
    pub(crate) fn prepare_objects_of(
        &mut self,
        map: &str,
        data: &TilemapData,
        origin: Vec2,
        keep: impl Fn(&MapObject) -> bool,
    ) -> Result<Vec<(PreparedPrefab, String)>, PrefabError> {
        let built = build_objects(self, map, data, origin, keep)?;
        Ok(built
            .into_iter()
            .map(|(next, name)| (next.intern(self), name))
            .collect())
    }

    /// [`prepare_map_objects`](Self::prepare_map_objects), then spawns each
    /// now; the entities in the same order.
    ///
    /// # Errors
    ///
    /// As [`prepare_map_objects`](Self::prepare_map_objects), with nothing
    /// spawned.
    ///
    /// # Panics
    ///
    /// As [`prepare_prefab`](Self::prepare_prefab).
    pub fn spawn_map_objects(
        &mut self,
        map: &str,
        origin: impl Into<Vec2>,
    ) -> Result<Vec<Entity>, PrefabError> {
        let prepared = self.prepare_map_objects(map, origin)?;
        Ok(prepared
            .into_iter()
            .map(|prefab| prefab.spawn(self))
            .collect())
    }
}

impl CommandBuffer {
    /// Queues `prefab`: one spawn and its inserts, back to back, which the
    /// flush applies as one archetype move (`D-084`). The form a system
    /// takes: [`World::prepare_prefab`], then this on the World's buffer.
    ///
    /// ```
    /// use serde_json::json;
    /// use tungsten_core::{CommandBuffer, PrefabData, PrefabRegistry, Tag, World};
    ///
    /// let mut world = World::new();
    /// let bolt: PrefabData = serde_json::from_value(json!({ "tag": "bolt" })).unwrap();
    /// let mut prefabs = PrefabRegistry::new();
    /// prefabs.insert("bolt".to_string(), bolt);
    /// world.insert_resource(prefabs);
    ///
    /// let prepared = world.prepare_prefab("bolt", [8.0, 8.0]).unwrap();
    /// let mut commands = CommandBuffer::new();
    /// commands.spawn_prefab(prepared);
    /// world.flush(commands);
    /// let tags: Vec<_> = world.query::<&Tag>().map(|tag| tag.name.as_str()).collect();
    /// assert_eq!(tags, ["bolt"]);
    /// ```
    pub fn spawn_prefab(&mut self, prefab: PreparedPrefab) -> PendingEntity {
        let pending = self.spawn();
        prefab.record(self, At::Pending(pending));
        pending
    }

    /// Queues `prefab` as [`spawn_prefab`](Self::spawn_prefab) does, spawned
    /// from `source`: at the flush, after its own fields and `with` bundles,
    /// the entity takes what the World's spawn inheritance
    /// ([`World::inherit_from_source`], [`World::derive_from_source`]) gives
    /// from `source` as the flush finds it, in one more archetype move when
    /// anything is given. A source an earlier command despawned drops the
    /// spawn: nothing of it remains. A source with a save identity
    /// ([`Saved`](crate::save::Saved)) gives the spawn the run's next save
    /// ID, its area and the prefab's ID in the same move, unless the prefab
    /// was prepared [`unsaved`](PreparedPrefab::unsaved) or its own run gave
    /// it an identity, as [`saved`](PreparedPrefab::saved) does, which it
    /// keeps.
    ///
    /// ```
    /// use serde_json::json;
    /// use tungsten_core::{CommandBuffer, PrefabData, PrefabRegistry, World};
    ///
    /// #[derive(Clone, Debug, PartialEq)]
    /// struct Team(u8);
    ///
    /// let mut world = World::new();
    /// let bolt: PrefabData = serde_json::from_value(json!({ "tag": "bolt" })).unwrap();
    /// let mut prefabs = PrefabRegistry::new();
    /// prefabs.insert("bolt".to_string(), bolt);
    /// world.insert_resource(prefabs);
    /// world.inherit_from_source::<Team>();
    /// let turret = world.spawn_with((Team(2),));
    ///
    /// let prepared = world.prepare_prefab("bolt", [8.0, 8.0]).unwrap();
    /// let mut commands = CommandBuffer::new();
    /// commands.spawn_prefab_from(turret, prepared);
    /// world.flush(commands);
    /// let teams: Vec<_> = world.query::<&Team>().collect();
    /// assert_eq!(teams, [&Team(2), &Team(2)], "the turret's and the bolt's");
    /// ```
    pub fn spawn_prefab_from(&mut self, source: Entity, prefab: PreparedPrefab) -> PendingEntity {
        // Only a World with save state names a run's spawns, so a World
        // that never named records exactly what it did before.
        let saved = prefab.saved.then(|| prefab.id.clone());
        let pending = self.spawn_prefab(prefab);
        match saved {
            Some(prefab) => self.derive_pending_saved(source, pending, prefab),
            None => self.derive_pending(source, pending),
        }
        pending
    }

    /// Queues `prefab` to take `entity`'s place: at the flush, with `entity`
    /// alive, the spawn takes the spawn inheritance from it as
    /// [`spawn_prefab_from`](Self::spawn_prefab_from)'s does (where its own
    /// fields and `with` bundles leave a type), then `entity`'s save
    /// identity in place of a new one: its [`Saved`](crate::save::Saved) ID
    /// and area, the prefab's ID as its prefab, unless the prefab was
    /// prepared [`unsaved`](PreparedPrefab::unsaved); then `entity`
    /// despawns. A capture writes a named entity replaced as gone by its
    /// name and the replacement as a spawn of the new prefab under the
    /// entity's ID, which a save's references to that ID resolve to after a
    /// load; a reference by `Entity` ends, as one to any despawned entity.
    /// A dead `entity` drops the spawn whole.
    ///
    /// ```
    /// use serde_json::json;
    /// use tungsten_core::{CommandBuffer, PrefabData, PrefabRegistry, Tag, World};
    ///
    /// let mut world = World::new();
    /// let mut prefabs = PrefabRegistry::new();
    /// for tag in ["lamp", "lamp_doused"] {
    ///     let data: PrefabData = serde_json::from_value(json!({ "tag": tag })).unwrap();
    ///     prefabs.insert(tag.to_string(), data);
    /// }
    /// world.insert_resource(prefabs);
    /// let lamp = world.spawn_prefab("lamp", [8.0, 8.0]).unwrap();
    /// let id = tungsten_core::save::name(&mut world, lamp, None, "hall_lamp").unwrap();
    ///
    /// let prepared = world.prepare_prefab("lamp_doused", [8.0, 8.0]).unwrap();
    /// let mut commands = CommandBuffer::new();
    /// commands.replace_prefab(lamp, prepared);
    /// world.flush(commands);
    /// assert!(!world.is_alive(lamp));
    /// let (tag, saved) = world
    ///     .query::<(&Tag, &tungsten_core::save::Saved)>()
    ///     .next()
    ///     .unwrap();
    /// assert_eq!((tag.name.as_str(), saved.id(), saved.prefab()), ("lamp_doused", id, Some("lamp_doused")));
    /// ```
    pub fn replace_prefab(&mut self, entity: Entity, prefab: PreparedPrefab) -> PendingEntity {
        let saved = prefab.saved.then(|| prefab.id.clone());
        let pending = self.spawn_prefab(prefab);
        self.replace_pending(entity, pending, saved);
        pending
    }
}

/// Visits every object of `data` with a class, in layer and file order:
/// the object, its prefab, and the prefab's components with the object's
/// properties applied. The first error, the visitor's included, returns as
/// an [`PrefabError::Object`].
fn for_each_classed_object(
    world: &World,
    map: &str,
    data: &TilemapData,
    mut visit: impl FnMut(&MapObject, &PrefabData, &BTreeMap<String, Value>) -> Result<(), String>,
) -> Result<(), PrefabError> {
    let prefabs = world.get_resource::<PrefabRegistry>();
    for layer in &data.object_layers {
        for object in layer
            .objects
            .iter()
            .filter(|object| !object.class.is_empty())
        {
            let resolve = || {
                let prefab = prefabs
                    .and_then(|prefabs| prefabs.get(&object.class))
                    .ok_or_else(|| format!("unknown prefab `{}`", object.class))?;
                let components = apply_properties(&prefab.components, &object.properties)?;
                Ok((prefab, components))
            };
            resolve()
                .and_then(|(prefab, components)| visit(object, prefab, &components))
                .map_err(|message| PrefabError::Object {
                    map: map.to_owned(),
                    layer: layer.name.clone(),
                    object: object.id,
                    message,
                })?;
        }
    }
    Ok(())
}

/// Each classed object of `data` that `keep` admits, built at `origin` plus
/// its position, with its name; its sprite name not yet interned.
fn build_objects(
    world: &World,
    map: &str,
    data: &TilemapData,
    origin: Vec2,
    keep: impl Fn(&MapObject) -> bool,
) -> Result<Vec<(Built, String)>, PrefabError> {
    let mut built = Vec::new();
    for_each_classed_object(world, map, data, |object, prefab, components| {
        if !keep(object) {
            return Ok(());
        }
        prefab
            .validate_fields()
            .map_err(|message| format!("prefab `{}`: {message}", object.class))?;
        let position = origin + object.position;
        if !within_position_bound(position.x, position.y) {
            return Err(format!(
                "prefab `{}`: position {position} must be finite and within ±{MAX_POSITION}",
                object.class
            ));
        }
        let next = Built::new(world, &object.class, prefab, components, position)
            .map_err(|err| format!("prefab `{}`: {err}", object.class))?;
        built.push((next, object.name.clone()));
        Ok(())
    })?;
    Ok(built)
}

/// The prefab's `components` with the object's `properties` applied, in
/// property-name order, so a field property applies after its
/// component's class property.
pub(crate) fn apply_properties(
    components: &BTreeMap<String, Value>,
    properties: &BTreeMap<String, Value>,
) -> Result<BTreeMap<String, Value>, String> {
    let mut components = components.clone();
    for (name, value) in properties {
        apply_property(&mut components, name, value)
            .map_err(|why| format!("property `{name}`: {why}"))?;
    }
    Ok(components)
}

fn apply_property(
    components: &mut BTreeMap<String, Value>,
    name: &str,
    value: &Value,
) -> Result<(), String> {
    let segments: Vec<&str> = name.split('.').collect();
    if segments.iter().any(|segment| segment.is_empty()) {
        return Err("a path segment is empty".to_owned());
    }
    let (component, fields) = segments
        .split_first()
        .expect("split yields at least one segment");
    if fields.is_empty() && !value.is_object() {
        return Err(format!(
            "a value that is not a class must name a field: `{component}.<field>`"
        ));
    }
    let mut current = components
        .entry((*component).to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    let mut path = (*component).to_owned();
    for (i, segment) in fields.iter().enumerate() {
        let last = i + 1 == fields.len();
        current = match current {
            Value::Object(members) => {
                if last {
                    match members.get_mut(*segment) {
                        Some(target) => merge(target, value),
                        None => {
                            members.insert((*segment).to_owned(), value.clone());
                        }
                    }
                    return Ok(());
                }
                members
                    .entry((*segment).to_owned())
                    .or_insert_with(|| Value::Object(Map::new()))
            }
            Value::Array(items) => {
                if !segment.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(format!(
                        "`{path}` is an array, which `{segment}` cannot step into"
                    ));
                }
                let len = items.len();
                let item = segment
                    .parse::<usize>()
                    .ok()
                    .and_then(|index| items.get_mut(index))
                    .ok_or_else(|| format!("`{path}` has no element {segment} (it has {len})"))?;
                if last {
                    merge(item, value);
                    return Ok(());
                }
                item
            }
            other => {
                return Err(format!(
                    "`{path}` is {}, which `{segment}` cannot step into",
                    describe(other)
                ));
            }
        };
        path.push('.');
        path.push_str(segment);
    }
    // One segment: a class value over the whole component.
    merge(current, value);
    Ok(())
}

/// A variant's `file` over its base's resolved JSON: each top-level field
/// replaces the base's, but `components`, which merge component by
/// component, each [`merge`]d member by member.
fn overlay(mut base: Value, file: &Value) -> Value {
    let (Value::Object(target), Value::Object(fields)) = (&mut base, file) else {
        return file.clone();
    };
    for (key, value) in fields {
        match (target.get_mut(key), value) {
            (Some(Value::Object(components)), Value::Object(members)) if key == "components" => {
                for (name, member) in members {
                    match components.get_mut(name) {
                        Some(existing) => merge(existing, member),
                        None => {
                            components.insert(name.clone(), member.clone());
                        }
                    }
                }
            }
            _ => {
                target.insert(key.clone(), value.clone());
            }
        }
    }
    base
}

/// `value` over `target`: an object merges member by member, recursively,
/// so no member goes; anything else replaces what is there.
fn merge(target: &mut Value, value: &Value) {
    match (target, value) {
        (Value::Object(target), Value::Object(members)) => {
            for (key, member) in members {
                match target.get_mut(key) {
                    Some(existing) => merge(existing, member),
                    None => {
                        target.insert(key.clone(), member.clone());
                    }
                }
            }
        }
        (target, value) => *target = value.clone(),
    }
}

/// A JSON value's kind, as an error names what a path could not step into.
fn describe(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "a bool",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    }
}

/// A prefab that does not load, resolve or spawn.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum PrefabError {
    /// The file does not read.
    #[error("failed to read prefab '{path}': {source}")]
    Io {
        /// The prefab file.
        path: String,
        /// The read's error.
        source: std::io::Error,
    },
    /// The file is not a prefab's JSON: a syntax error, an unknown key, a
    /// component named twice or a key repeated inside a value.
    #[error("invalid prefab '{path}': {source}")]
    Parse {
        /// The prefab file.
        path: String,
        /// Serde's error, with its line and column.
        source: serde_json::Error,
    },
    /// The file parses and fails a check: its tweens, or a component
    /// against the World.
    #[error("invalid prefab '{path}': {message}")]
    Validation {
        /// The prefab file.
        path: String,
        /// What failed: `tweens`, `tweens[0]` or the component's error.
        message: String,
    },
    /// No prefab of this ID is loaded.
    #[error("unknown prefab `{id}`")]
    Unknown {
        /// The ID asked for.
        id: String,
    },
    /// A component of the prefab does not prepare against the World.
    #[error("prefab `{id}`: {source}")]
    Component {
        /// The prefab's ID.
        id: String,
        /// The component's error, boxed so the error stays small.
        source: Box<ComponentError>,
    },
    /// The prefab's own fields fail the checks a load runs: more than one
    /// tween, or a tween that fails its own; data deserialized in code and
    /// inserted into the registry skips the load.
    #[error("prefab `{id}`: {message}")]
    Invalid {
        /// The prefab's ID.
        id: String,
        /// What failed: `tweens` or `tweens[0]`.
        message: String,
    },
    /// The spawn position is not finite or lies past ±2^24 on an axis.
    #[error(
        "prefab `{id}`: position {position} must be finite and within ±{}",
        MAX_POSITION
    )]
    Position {
        /// The prefab's ID.
        id: String,
        /// The position asked for.
        position: Vec2,
    },
    /// No tilemap of this ID is registered.
    #[error("unknown tilemap `{map}`")]
    UnknownMap {
        /// The map's ID.
        map: String,
    },
    /// An object of a map does not resolve: its prefab, a property, its
    /// position or a component.
    #[error("tilemap `{map}`, layer `{layer}`, object {object}: {message}")]
    Object {
        /// The map's ID.
        map: String,
        /// The object layer's name.
        layer: String,
        /// The object's Tiled ID.
        object: u32,
        /// What failed, naming the prefab, the property, or the component
        /// and its field.
        message: String,
    },
}

#[cfg(test)]
#[path = "../tests/assets/prefab.rs"]
mod tests;
