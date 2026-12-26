//! The body's page (SX52's share, `tools/ui.md`): his six parts as slips of
//! paper, a [`cords`] from each to where it is on him, and on the glass the
//! [`card`] of the one he stands on. The state [`BODY`], a [`page`] pushed over
//! gameplay by [`ACTION`] or the HUD's heart; the clock stands under it.
//!
//! A press on the slab opens it too, on the bodies that wait there. What a
//! deed does is the slab's ([`slab`](crate::features::graft::slab)).

pub mod card;
pub mod cords;
pub mod page;

use tungsten::core::ui::UiBindings;
use tungsten::core::{Schedule, Stage, World, system};
use tungsten::{Plugin, StateId, screens};

pub use page::BodyState;

use crate::features::graft::slab;
use crate::features::rail;
use crate::shell;

/// The screen's state, and its file by its manifest ID.
pub const BODY: StateId = "body";

/// The action that opens the screen over gameplay and closes it, and the one
/// for the card's second deed.
pub const ACTION: &str = "body";
pub const SECOND: &str = "page_deed";

/// [`open`]'s name in the schedule.
pub const OPEN: &str = "body_open";

/// Registers the screen by its name with what its file reads and adds [`open`]
/// to the frame's update.
pub struct BodyPlugin;

impl Plugin for BodyPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        page::bind(UiBindings::of(world));
        screens::register(world, BODY, || Box::new(BodyState::default()));
        schedule.add(Stage::Update, system(OPEN, open));
    }
}

/// `body_open`, each frame: opens the page when it is asked for, by its key,
/// its sign, or a press on the slab.
pub fn open(world: &mut World) {
    let slab = world.remove_resource::<slab::Asked>().is_some() && rail::free(world);
    if slab && !slab::waiting(world).is_empty() {
        shell::push(world, BodyState::dead());
    } else if slab || rail::asked(world, BODY, ACTION) {
        shell::push(world, BodyState::default());
    }
}
