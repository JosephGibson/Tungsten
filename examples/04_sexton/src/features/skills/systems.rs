//! The skills' system, [`cast`].

use tungsten::areas;
use tungsten::core::{Entity, Time, World};
use tungsten::kit::sim::{SimClock, SimState};
use tungsten::kit::{Health, Intent, Stats, Used, use_ability};

use super::{Refusal, Why};
use crate::features::parish::{self, Forbidden, Skill};
use crate::features::{annals, hud, sexton};
use crate::game::GAMEPLAY;
use crate::shell;

/// The word, among the parish's, for the delta the forbidden skill makes
/// on its fuel.
pub const RITE: &str = "taint";

/// The prefix of the word for what any other skill's use costs its fuel:
/// `skill.gun`.
pub const SKILL: &str = "skill.";

/// How near its cap a fuel counts as at it.
const EDGE: f64 = 1e-6;

/// Whether `holder`'s `fuel`, a stat the sim owns, stands at the stat
/// `forbidden` caps it by.
fn spent(world: &World, holder: Entity, fuel: &str, forbidden: &Forbidden) -> bool {
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let level = world
        .get::<SimState>(holder)
        .and_then(|state| state.value(fuel, now));
    let cap = world
        .get::<Stats>(holder)
        .and_then(|stats| stats.get(&forbidden.cap));
    matches!((level, cap), (Some(level), Some(cap)) if level >= f64::from(cap) - EDGE)
}

/// `skills_cast`, each step in the intent phase after `action_input` and
/// the aim, with gameplay on top and no change running: each of the
/// parish's skills whose slot went down this step is used by
/// `use_ability`, the forbidden one refused first as [`Why::Lost`] while
/// its fuel stands at its cap. A use that did nothing is kept as the
/// run's [`Refusal`]; one that ran clears its own. `down` holds each
/// skill's slot as the last step read it, pressed or held, so a press two
/// steps of one frame both read is one press, a tap let go inside the
/// frame too. A dead man casts nothing, in the rest of the frame that
/// killed him either.
pub fn cast(world: &mut World, down: &mut Vec<bool>) {
    let free = shell::top(world) == Some(GAMEPLAY) && shell::idle(world) && !areas::changing(world);
    let alive = |sexton: &Entity| {
        let health = world.get::<Health>(*sexton);
        !health.is_some_and(Health::is_dead)
    };
    let sexton = sexton::entity(world).filter(|_| free).filter(alive);
    let (Some(sexton), Some(parish)) = (sexton, parish::data(world)) else {
        down.clear();
        return;
    };
    let Some(intent) = world.get::<Intent>(sexton) else {
        return;
    };
    down.resize(parish.skills.len(), false);
    let mut pressed: Vec<Skill> = Vec::new();
    for (skill, down) in parish.skills.iter().zip(down.iter_mut()) {
        let now = intent.pressed(&skill.slot);
        if now && !*down {
            pressed.push(skill.clone());
        }
        *down = now || intent.held(&skill.slot);
    }
    if pressed.is_empty() {
        return;
    }
    let forbidden = parish.forbidden.clone();
    for skill in pressed {
        let lost =
            skill.ability == forbidden.ability && spent(world, sexton, &skill.fuel, &forbidden);
        let why = if lost {
            Some(Why::Lost)
        } else {
            match use_ability(world, sexton, &skill.ability) {
                Used::Used => {
                    // The kit makes the use's delta on its fuel, its cost
                    // or the rite's effect: the annals word it.
                    let rite = skill.ability == forbidden.ability;
                    let word = if rite {
                        RITE.to_owned()
                    } else {
                        format!("{SKILL}{}", skill.ability)
                    };
                    annals::note(world, sexton, &skill.fuel, &word);
                    hud::used(world, &skill.slot);
                    None
                }
                refused => Some(Why::Refused(refused)),
            }
        };
        match why {
            Some(why) => {
                let at = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
                let (what, fuel) = (skill.ability, skill.fuel);
                world.insert_resource(Refusal {
                    what,
                    fuel,
                    why,
                    at,
                });
            }
            None => {
                let own = world.get_resource::<Refusal>();
                if own.is_some_and(|refusal| refusal.what == skill.ability) {
                    world.remove_resource::<Refusal>();
                }
            }
        }
        hud::refresh(world);
    }
}
