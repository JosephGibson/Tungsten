//! The Sexton's skills (SX12's share): the saw on his flesh, the gun on
//! his supply, the litany on his faith and the forbidden wrack, which
//! spends nothing and raises his corruption. Each is an ability in data
//! that a press of its slot uses, named with its slot and its fuel by the
//! parish's `skills`. Two tags on him block them, which [`systems::given`]
//! keeps: [`AWAY`], while a press is not the game's to answer, and
//! [`GIVEN`], the wrack's alone, while his corruption stands at its cap.
//!
//! [`systems::told`] hears what each press did: [`Refusal`] keeps the last
//! that did nothing, which its window in the HUD wears and a line over it
//! says for [`SHOWN`] game seconds ([`shown`]).

pub mod components;
pub mod systems;

use tungsten::Plugin;
use tungsten::core::{Schedule, Time, World, system};
use tungsten::kit::{ABILITY_TICK, AbilityRefused, Phase, ensure_phases};

pub use components::Refusal;

use crate::features::parish::{self, capital};

/// The game seconds the HUD shows a refusal for.
pub const SHOWN: f64 = 2.0;

/// The tags on him that block a skill, as `tags.json` declares them and the
/// abilities' `blocked_by` name them.
pub const AWAY: &str = "state.away";
pub const GIVEN: &str = "state.given";

/// [`systems::given`] and [`systems::told`]'s names in the schedule.
pub const BEFORE: &str = "skills_given";
pub const AFTER: &str = "skills_told";

/// Adds [`systems::given`] and [`systems::told`] to the intent phase, before
/// and after the kit's `ability_tick`, and registers the refusals it sends.
pub struct SkillsPlugin;

impl Plugin for SkillsPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_event::<AbilityRefused>();
        let mut heard = systems::Heard::default();
        let told = system(AFTER, move |world: &mut World| {
            systems::told(world, &mut heard);
        });
        let given = Phase::Intent.join(system(BEFORE, systems::given));
        schedule.add(Phase::Intent.stage(), given.before(ABILITY_TICK));
        let told = Phase::Intent.join(told);
        schedule.add(Phase::Intent.stage(), told.after(ABILITY_TICK));
    }
}

/// Ends a run's skills, in gameplay's exit: the last refusal goes with
/// the run.
pub fn end_run(world: &mut World) {
    world.remove_resource::<Refusal>();
}

/// The last refusal in the parish's words while it is fresh, what was asked
/// and why it did nothing: `The gun: empty`, `The road: too little supply`.
/// `None` with none, or once [`SHOWN`] game seconds have passed.
#[must_use]
pub fn shown(world: &World) -> Option<String> {
    let refusal = world.get_resource::<Refusal>()?;
    let now = world.get_resource::<Time>()?.elapsed();
    if now - refusal.at >= SHOWN {
        return None;
    }
    let words = &parish::data(world)?.hud;
    let own = |name: &str| words.words.get(&format!("{name}.{}", refusal.what));
    let what = own("skill").or(own("cause")).unwrap_or(&refusal.what);
    let why = own("refused").map_or_else(|| words.word(refusal.word()), String::as_str);
    Some(format!("{}: {why}", capital(what)))
}
