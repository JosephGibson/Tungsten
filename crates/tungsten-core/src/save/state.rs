//! A World's registered values as lines of text, and their digest: what a
//! determinism test compares between two runs, a recipe pins and a save's
//! round trip is checked against (8.10).

use std::cell::RefCell;

use serde_json::{Map, Value, json};

use super::id::{SaveId, Saved};
use super::registry::{Entry, Holder, SaveRegistry};
use super::world::CaptureError;
use crate::ecs::{Entity, World};

/// One registered value of a World, as [`state_lines`] reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateLine {
    /// The entity holding the component; `None` for a resource.
    pub entity: Option<Entity>,
    /// The holder's save ID when it carries [`Saved`]: the identity two
    /// Worlds share, where a restore gives the same state other entities.
    pub id: Option<SaveId>,
    /// The name the value is registered under.
    pub name: String,
    /// The value's saved form as compact JSON. A value whose registration
    /// has a reference codec and that holds references is followed by
    /// ` refs ` and an object of the codec's keys, each with its targets in
    /// the value's order: `{"id":N}` for a target with a save ID,
    /// `{"entity":N}`, its index, for a live one without, and `{"gone":N}`
    /// for one no longer alive, so a reference a despawn left reads apart
    /// from one to the entity that took its slot.
    pub text: String,
}

/// Every live entity's registered components and every registered resource,
/// each as the form a capture writes for the value whole: its
/// [`capture_as`](super::SaveOptions::capture_as) value when it has one,
/// never a named entity's changes over its fresh spawn and never a table's
/// row. An entity needs no [`Saved`] to be read, where
/// [`capture_world`](super::capture_world) writes saved entities alone, so
/// two runs compare on everything their registered types hold.
///
/// Entities come by index, an entity's lines by name, and the resources
/// last by name. A finite float prints as `serde_json` prints it, its
/// shortest text that reads back the same, so values an ulp apart give
/// different lines; NaN and the infinities all print as `null`, as a
/// capture writes them. An object's keys print sorted, and a sequence in
/// the order its `Serialize` gives, so a form that walks a `HashSet` or a
/// `HashMap`'s values gives lines that differ between two processes.
///
/// Not read: state no registration covers (a kit mind's run, its tokens and
/// slots), tile layers, areas kept while unloaded and the references
/// waiting on one. The lines read the World as it stands: queued commands
/// and a room loading in slices, which a capture refuses, are not refused
/// here. It asks every registered component of every entity, which is a
/// test's and a debug view's cost, not a frame's.
///
/// # Errors
///
/// [`CaptureError::Serialize`] when a value's own `Serialize` fails.
pub fn state_lines(world: &World) -> Result<Vec<StateLine>, CaptureError> {
    let empty = SaveRegistry::new();
    let registry = world.get_resource::<SaveRegistry>().unwrap_or(&empty);
    let mut entities: Vec<Entity> = world.query::<Entity>().collect();
    entities.sort_unstable_by_key(|entity| entity.index);
    let mut lines = Vec::new();
    for entity in entities {
        let id = world.get::<Saved>(entity).map(|saved| saved.id);
        for (name, entry) in &registry.components.entries {
            let text = text(world, entry, Holder::Entity(entity)).map_err(|err| {
                CaptureError::Serialize {
                    what: format!("`entity {}`'s `{name}`", entity.index),
                    message: err.to_string(),
                }
            })?;
            if let Some(text) = text {
                lines.push(StateLine {
                    entity: Some(entity),
                    id,
                    name: name.clone(),
                    text,
                });
            }
        }
    }
    for (name, entry) in &registry.resources.entries {
        let text = text(world, entry, Holder::Resource).map_err(|err| CaptureError::Serialize {
            what: format!("resource `{name}`"),
            message: err.to_string(),
        })?;
        if let Some(text) = text {
            lines.push(StateLine {
                entity: None,
                id: None,
                name: name.clone(),
                text,
            });
        }
    }
    Ok(lines)
}

/// [`state_lines`] as one number: the 64-bit FNV-1a of each line's entity
/// (its index and generation; a resource has none), name and text, in the
/// lines' order. Equal for two Worlds built and run alike, and moved by one
/// registered value an ulp apart; a line's save ID is not hashed, so a
/// World and its restore, whose entities differ, compare by their lines.
///
/// # Errors
///
/// As [`state_lines`].
pub fn state_digest(world: &World) -> Result<u64, CaptureError> {
    let mut hash = FNV_OFFSET;
    for line in state_lines(world)? {
        match line.entity {
            Some(entity) => {
                hash = fnv1a(hash, &[1]);
                hash = fnv1a(hash, &entity.index.to_le_bytes());
                hash = fnv1a(hash, &entity.generation.to_le_bytes());
            }
            None => hash = fnv1a(hash, &[0]),
        }
        // 0xff ends each field: no UTF-8 text holds it.
        hash = fnv1a(hash, line.name.as_bytes());
        hash = fnv1a(hash, &[0xff]);
        hash = fnv1a(hash, line.text.as_bytes());
        hash = fnv1a(hash, &[0xff]);
    }
    Ok(hash)
}

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn fnv1a(mut hash: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// The value at `at` as a line's text; `None` when `at` has no such value.
fn text(world: &World, entry: &Entry, at: Holder) -> serde_json::Result<Option<String>> {
    let Some(form) = entry.saved.to_value(world, at).transpose()? else {
        return Ok(None);
    };
    let mut text = form.to_string();
    // The codec writes through save IDs alone, so each target is handed its
    // place in `targets` as one and read back from there.
    let targets = RefCell::new(Vec::new());
    let place = |entity: Entity| {
        let mut targets = targets.borrow_mut();
        let place = u64::try_from(targets.len()).ok()?;
        targets.push(entity);
        Some(SaveId(place))
    };
    if let Some((refs, _)) = entry.saved.save_refs(world, at, &place)
        && !refs.is_empty()
    {
        let targets = targets.borrow();
        let mut keys = Map::new();
        for (key, places) in refs {
            let written = places
                .into_iter()
                .filter_map(|place| targets.get(usize::try_from(place.0).ok()?))
                .map(
                    |&target| match world.get::<Saved>(target).map(|saved| saved.id) {
                        Some(id) => json!({ "id": id.0 }),
                        None if world.is_alive(target) => json!({ "entity": target.index }),
                        None => json!({ "gone": target.index }),
                    },
                )
                .collect();
            keys.insert(key, Value::Array(written));
        }
        text.push_str(" refs ");
        text.push_str(&Value::Object(keys).to_string());
    }
    Ok(Some(text))
}
