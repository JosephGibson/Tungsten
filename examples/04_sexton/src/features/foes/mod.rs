//! The outside's foes (SX42, SX49): the one thing their kit parts leave
//! out. A foe fights while it senses him and hunts while it remembers him,
//! its mind's choice of his two kinds of advert; but a mind that finds
//! nothing to do turns its holder's navigator off, and no step that walks
//! to a memory turns it on again. [`hunt`] does, and off for the fight: a
//! foe's one goal is where it last sensed him.

use tungsten::Plugin;
use tungsten::core::{Schedule, World, system};
use tungsten::kit::{BEHAVE, Mind, NAVIGATE, Navigator, Phase, Tags, ensure_phases};

/// The tag every foe of the town's bears.
pub const TEAM: &str = "team.foe";

/// The `behaviours` entry a foe that remembers him runs.
pub const HUNT: &str = "hunt";

/// [`hunt`]'s name in the schedule.
pub const FOLLOW: &str = "foes_hunt";

/// Adds [`hunt`] to the intent phase, between the minds' behaviours and
/// the navigators' step.
pub struct FoesPlugin;

impl Plugin for FoesPlugin {
    fn build(&self, schedule: &mut Schedule, _: &mut World) {
        ensure_phases(schedule);
        let hunt = system(FOLLOW, hunt).after(BEHAVE).before(NAVIGATE);
        schedule.add(Phase::Intent.stage(), Phase::Intent.join(hunt));
    }
}

/// `foes_hunt`, each fixed step: a foe's navigator is on while its mind
/// runs [`HUNT`] and off while it runs anything else.
fn hunt(world: &mut World) {
    for (tags, mind, navigator) in world.query_mut::<(&Tags, &Mind, &mut Navigator)>() {
        if let Some(behaviour) = mind.behaviour()
            && tags.has(TEAM)
        {
            navigator.set_on(behaviour == HUNT);
        }
    }
}
