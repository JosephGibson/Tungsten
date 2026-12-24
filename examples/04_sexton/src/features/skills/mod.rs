//! The Sexton's skills (SX12's share): the saw on his flesh, the gun on
//! his supply, the litany on his faith and the forbidden wrack, which
//! spends nothing and raises his corruption. Each is an ability in data
//! with a `manual` trigger, named with its slot and its fuel by the
//! parish's `skills`; [`systems::cast`] uses the pressed ones.
//!
//! The game fires them itself for the reason a press did nothing. A use
//! the kit's own trigger refuses tells only the `ability_refused` cue: no
//! event, no record and no `explain` says why, and nothing locks an
//! ability at a stat's cap. So the press goes to `use_ability`, whose
//! answer is the reason, and the forbidden skill's cap is the game's own
//! gate: a gap worked around here, in the roadmap's forced-change log.
//! [`Refusal`] keeps the last such press, which its window in the HUD wears
//! and a line over it says for [`SHOWN`] game seconds ([`shown`]).

pub mod components;
pub mod systems;

use tungsten::Plugin;
use tungsten::core::{Schedule, Time, World, system};
use tungsten::kit::{ACTION_INPUT, AIM, Phase, ensure_phases};

pub use components::{Refusal, Why};

use crate::features::parish::{self, capital};

/// The game seconds the HUD shows a refusal for.
pub const SHOWN: f64 = 2.0;

/// [`systems::cast`]'s name in the schedule.
pub const CAST: &str = "skills_cast";

/// Adds [`systems::cast`] to the intent phase, after `action_input` has
/// read the step's slots and the aim the cursor.
pub struct SkillsPlugin;

impl Plugin for SkillsPlugin {
    fn build(&self, schedule: &mut Schedule, _: &mut World) {
        ensure_phases(schedule);
        let mut down = Vec::new();
        let cast = system(CAST, move |world: &mut World| {
            systems::cast(world, &mut down);
        });
        schedule.add(
            Phase::Intent.stage(),
            Phase::Intent.join(cast).after(ACTION_INPUT).after(AIM),
        );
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
    let why = own("refused").map_or_else(|| words.word(refusal.why.word()), String::as_str);
    Some(format!("{}: {why}", capital(what)))
}
