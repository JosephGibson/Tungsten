//! The build domain (redo 8.7): what a character's build adds to its
//! skills, as data. An opt-in [`BuildPlugins::set`] beside the kit's
//! [`KitPlugins::set`](crate::KitPlugins::set) and the sim's
//! [`SimPlugins::set`](crate::sim::SimPlugins::set); a World without it
//! links no support and holds no passive tree, and an entry or a
//! component that names one fails its load.

use tungsten_core::PluginSet;

pub(crate) mod explain;
pub(crate) mod handlers;
pub(crate) mod itemgen;
pub(crate) mod monsters;
pub(crate) mod passives;
pub(crate) mod rarities;
pub(crate) mod supports;
pub(crate) mod uniques;

pub use explain::{
    AffixExplain, ItemExplain, ItemFound, PerRecord, StatExplain, UniqueExplain, explain_hit,
    explain_item, explain_stat,
};
pub use handlers::{HANDLERS, Handler, HandlerCall, HandlerRef, Hook, add_handler};
pub use itemgen::{AffixChance, ItemGenPlugin, ItemRoll, affix_pool, roll_item};
pub use monsters::{
    MONSTER_RARITIES, MONSTER_RARITY, MONSTER_RARITY_APPLY, MonsterRarity, MonsterRarityEntry,
    MonsterRarityPlugin,
};
pub use passives::{
    PASSIVE_TREES, PASSIVES, PASSIVES_APPLY, PassiveNode, PassiveRefusal, PassiveTree, Passives,
    PassivesPlugin, allocatable, allocate, refund, unspent,
};
pub use rarities::{RARITIES, Rarity};
pub use supports::{SUPPORTS, Support, SupportsPlugin};
pub use uniques::{UNIQUES, Unique};

/// The build's plugin set, added after the kit's set.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Plugin, Schedule, World};
/// use tungsten_kit::KitPlugins;
/// use tungsten_kit::build::{BuildPlugins, SUPPORTS};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// KitPlugins::set().build(&mut schedule, &mut world);
/// BuildPlugins::set().build(&mut schedule, &mut world);
/// let data = world.resource::<tungsten_core::DataRegistry>();
/// assert!(data.contains_kind(SUPPORTS));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct BuildPlugins;

impl BuildPlugins {
    /// The build's plugins, in order: [`SupportsPlugin`],
    /// [`PassivesPlugin`], [`ItemGenPlugin`] and [`MonsterRarityPlugin`].
    #[must_use]
    pub fn set() -> PluginSet {
        PluginSet::new()
            .with(SupportsPlugin)
            .with(PassivesPlugin)
            .with(ItemGenPlugin)
            .with(MonsterRarityPlugin)
    }
}
