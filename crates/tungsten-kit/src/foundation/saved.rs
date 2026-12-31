//! The kit's saves (redo 7.9): each kit plugin registers, in its `build`,
//! the components and resources that hold state play changes, under their
//! scene names; [`UNSAVED_COMPONENTS`] names the described components it
//! does not save, each with its reason.
//!
//! A step's work over several entities goes in one order, [`order_of`]'s:
//! by save ID while the World saves, so a loaded run's step runs as the
//! uninterrupted run's whatever indices its entities took, and by entity
//! index otherwise, as it always has.

use tungsten_core::save;
use tungsten_core::{Entity, World};

/// A component a prefab gives and play does not change.
const RULE: &str = "rule data a prefab gives";
/// Presentation, which a load restarts.
const PRESENTATION: &str = "presentation, which a load restarts";
/// An interactor's: its settings a prefab gives, its focus found again.
const FOCUS: &str = "rule data a prefab gives; its focus is found again each step";
/// A door's: its condition a prefab gives, its state read each step.
const DOOR: &str = "rule data a prefab gives; its state is its condition's, read each step";
/// A perception's: its senses a prefab gives, its memory found again.
const PERCEPTION: &str = "rule data a prefab gives; its memory is found again by its senses";
/// A smart object's: its adverts a prefab gives, its places held by the
/// unsaved reservations, which a restore drops.
const SMART_OBJECT: &str =
    "rule data a prefab gives; its places are reservations, which a restore drops";
/// A mind's: its entry a prefab gives, its choice made again.
const MIND: &str = "rule data a prefab gives; a restore ends its behaviour and it chooses again";
/// A target's attack tokens: its kinds a prefab gives, its tokens held by
/// attackers' behaviours, which a restore ends.
const TOKENS: &str =
    "rule data a prefab gives; its tokens are held by attackers' behaviours, which a restore ends";
/// A holder's threat table: its rule a prefab gives, its entries a
/// fight's, which a restore starts anew.
const THREAT: &str =
    "rule data a prefab gives; its entries are a fight's, which a restore starts anew";
/// A squad member's: its id a prefab gives, its board found again.
const SQUAD: &str = "rule data a prefab gives; a restore drops its board, found again";
/// A pattern's: its entry a prefab gives or a behaviour sets again, its
/// heading chosen again.
const PATTERN: &str =
    "rule data a prefab gives; a behaviour sets its entry again and its heading is chosen again";
/// A surround's or a formation's: its slots a prefab gives, held in the
/// unsaved slots, which a restore drops.
const SLOTS: &str = "rule data a prefab gives; its slots are held in slots, which a restore drops";
/// A schedule of waves': its waves a prefab gives, its run started over.
const WAVES: &str =
    "rule data a prefab gives; a restore starts its run over, its kept members in no wave";
/// The hierarchy's: its children come back from their parent's fresh spawn.
const HIERARCHY: &str = "the hierarchy: children come back from their parent's fresh spawn";

/// The described components the kit does not save, by scene name, each
/// with its reason; every other described component is saved, so a game
/// that changes one of these in play registers it itself.
pub const UNSAVED_COMPONENTS: &[(&str, &str)] = &[
    ("action_input", RULE),
    ("animation", PRESENTATION),
    ("at_point", HIERARCHY),
    ("attack_tokens", TOKENS),
    ("camera_rig", PRESENTATION),
    ("camera_target", RULE),
    ("camera_zone", PRESENTATION),
    ("cap", RULE),
    ("character_animator", PRESENTATION),
    ("conversion", RULE),
    ("cues", RULE),
    ("depth_sort", PRESENTATION),
    ("despawn_outside", RULE),
    ("door", DOOR),
    ("formation", SLOTS),
    ("health_bar", PRESENTATION),
    ("hit_flash", PRESENTATION),
    ("hurtbox", RULE),
    ("interactable", RULE),
    ("interactor", FOCUS),
    ("looks", PRESENTATION),
    ("mind", MIND),
    ("pattern", PATTERN),
    ("penetration", RULE),
    ("perception", PERCEPTION),
    ("pieces", PRESENTATION),
    ("points", RULE),
    ("smart_object", SMART_OBJECT),
    ("spawn_children", HIERARCHY),
    ("speed_limit", RULE),
    ("squad", SQUAD),
    ("stay_in_view", RULE),
    ("surround", SLOTS),
    ("threat_table", THREAT),
    ("waves", WAVES),
    ("wrap", RULE),
    ("zone", RULE),
];

/// The order a step's work sorts its entities in, read once a sort:
/// [`save::order_key`] while the World saves, the entity's index
/// otherwise, which keeps a World that never named in today's order.
#[derive(Clone, Copy)]
pub(crate) struct Order<'w> {
    /// The World, while it saves.
    saving: Option<&'w World>,
}

impl Order<'_> {
    /// `entity`'s sort key.
    pub(crate) fn key(self, entity: Entity) -> (bool, u64) {
        match self.saving {
            Some(world) => save::order_key(world, entity),
            None => (false, u64::from(entity.id())),
        }
    }

    /// Sorts `entities` as `entities.sort_by_key(|&entity| self.key(entity))`
    /// does, reading each key once (redo 8.11, `D-342`'s KP4). While the World saves a
    /// key is a [`save::Saved`] read, which each comparison made twice, so a
    /// list longer than [`SHORT_ORDER`] puts its keys into `keys` beside its
    /// entities and their places, and the triples sort by key and then
    /// place: `sort_by_key`'s stable order. A shorter list, or one whose keys
    /// are entity indices, sorts in place as before: its comparisons are
    /// few, and a caller whose list stays short never fills a scratch.
    /// `keys` is the caller's, kept: it grows only when the list outgrows
    /// it, to twice the list's capacity, so a list that doubles once more
    /// still fits.
    ///
    /// A long list the last keyed sort saw again, entity for entity, keeps
    /// that sort's order while its keys, read once each in that order,
    /// still ascend strictly ([`Self::kept`], the deep perf pass's S4):
    /// live entities' keys are unique, so an ascending permutation of the
    /// list is its sorted order. Any tie or fall sorts as above.
    pub(crate) fn sort(self, entities: &mut Vec<Entity>, keys: &mut OrderKeys) {
        #[cfg(test)]
        let reference = {
            let mut reference = entities.clone();
            reference.sort_by_key(|&entity| self.key(entity));
            reference
        };
        if self.saving.is_some() && entities.len() > SHORT_ORDER {
            if !self.kept(entities, keys) {
                let triples = &mut keys.triples;
                triples.clear();
                if triples.capacity() < entities.len() {
                    triples.reserve_exact(2 * entities.capacity());
                }
                triples.extend(
                    entities
                        .iter()
                        .enumerate()
                        .map(|(at, &entity)| (self.key(entity), at, entity)),
                );
                triples.sort_unstable_by_key(|&(key, at, _)| (key, at));
                for (slot, &(_, _, entity)) in entities.iter_mut().zip(triples.iter()) {
                    *slot = entity;
                }
            }
        } else {
            entities.sort_by_key(|&entity| self.key(entity));
        }
        #[cfg(test)]
        assert_eq!(
            *entities, reference,
            "Order::sort's order differs from sort_by_key's"
        );
    }

    /// Whether `entities` is the list `keys` last sorted, each entity in
    /// its place, with its keys ascending strictly in that sort's order;
    /// if so, that order goes into `entities`. Only a keyed sort fills
    /// `keys`, from its list's places `0..len` once each, so a triple's
    /// place names the entity the list held there. The keys are read
    /// again, once each: a key that moved since may leave them in another
    /// order, and an equal pair's stable order depends on the list.
    fn kept(self, entities: &mut [Entity], keys: &mut OrderKeys) -> bool {
        let triples = &keys.triples;
        if triples.len() != entities.len()
            || !triples
                .iter()
                .all(|&(_, at, entity)| entities.get(at) == Some(&entity))
        {
            return false;
        }
        let mut last = None;
        for &(_, _, entity) in triples {
            let key = self.key(entity);
            if last.is_some_and(|last| key <= last) {
                return false;
            }
            last = Some(key);
        }
        for (slot, &(_, _, entity)) in entities.iter_mut().zip(triples.iter()) {
            *slot = entity;
        }
        #[cfg(test)]
        {
            keys.kept += 1;
        }
        true
    }
}

/// [`Order::sort`]'s scratch: its last keyed sort's triples, each entity's
/// key and place in the list in the sorted order, which a list seen again
/// keeps ([`Order::kept`]).
#[derive(Default)]
pub(crate) struct OrderKeys {
    triples: Vec<((bool, u64), usize, Entity)>,
    /// The sorts that kept the last order.
    #[cfg(test)]
    kept: usize,
}

/// The longest list [`Order::sort`] sorts in place while the World saves.
pub(crate) const SHORT_ORDER: usize = 32;

/// The World's [`Order`].
pub(crate) fn order_of(world: &World) -> Order<'_> {
    Order {
        saving: save::saving(world).then_some(world),
    }
}

/// Whether the World saves: a step's work that today follows its query's
/// order sorts by [`order_of`] only then.
pub(crate) fn saving(world: &World) -> bool {
    save::saving(world)
}

#[cfg(test)]
#[path = "../tests/saved.rs"]
mod tests;
