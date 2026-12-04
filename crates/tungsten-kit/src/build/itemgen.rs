//! Item generation (redo 8.7's second plan, PA-19): the plugin that
//! registers the `rarities` kind, from §7 of the ARPG design.

use tungsten_core::{Plugin, Schedule, World};

use crate::build::rarities::register_rarities;

/// Item generation's plugin, in [`BuildPlugins::set`](crate::build::BuildPlugins::set):
/// it registers the `rarities` kind, whose entries an item's `rarity`
/// names.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRegistry, Plugin, Schedule, World};
/// use tungsten_kit::build::{ItemGenPlugin, RARITIES};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// ItemGenPlugin.build(&mut schedule, &mut world);
/// assert!(world.resource::<DataRegistry>().contains_kind(RARITIES));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct ItemGenPlugin;

impl Plugin for ItemGenPlugin {
    fn build(&self, _schedule: &mut Schedule, world: &mut World) {
        register_rarities(world);
    }
}
