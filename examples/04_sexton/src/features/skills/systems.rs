//! The skills' systems, on either side of the kit's `ability_tick`:
//! [`given`] and [`told`].

use tungsten::areas;
use tungsten::core::{EventCursor, EventQueue, Time, World};
use tungsten::kit::{AbilityRefused, AbilityUsed, Health, Tags, Used};

use super::{AWAY, GIVEN, Refusal};
use crate::features::graft::{self, GONE, OPEN, Operation};
use crate::features::hud::{self, windows};
use crate::features::parish::{self, Skill};
use crate::features::{annals, sexton};
use crate::game::GAMEPLAY;
use crate::shell;

/// The word, among the parish's, for the delta the forbidden skill makes
/// on its fuel.
pub const RITE: &str = "taint";

/// The prefix of the word for what any other skill's use costs its fuel:
/// `skill.gun`.
pub const SKILL: &str = "skill.";

/// `skills_given`, each step before the kit's `ability_tick`: keeps [`AWAY`]
/// on him unless gameplay is on top with no change running and he lives,
/// [`GIVEN`] while his forbidden skill's fuel stands at its cap, and the tag
/// of each part that is cut open or gone.
pub fn given(world: &mut World) {
    let (Some(sexton), Some(parish)) = (sexton::entity(world), parish::data(world)) else {
        return;
    };
    let free = shell::top(world) == Some(GAMEPLAY) && shell::idle(world) && !areas::changing(world);
    let dead = world.get::<Health>(sexton).is_some_and(Health::is_dead);
    let mut skills = parish.skills.iter();
    let forbidden = skills.find(|skill| skill.ability == parish.forbidden.ability);
    let fuel = forbidden.and_then(|skill| windows::fuel(world, sexton, skill));
    let spent = fuel.is_some_and(|fuel| fuel.spent);
    let cut = world
        .get::<Operation>(sexton)
        .and_then(Operation::slot)
        .map(str::to_owned);
    let open = OPEN.map(|(slot, tag)| (tag, cut.as_deref() == Some(slot)));
    let gone = GONE.map(|(slot, tag)| (tag, graft::gone(world, sexton, slot).is_some()));
    let own = [(AWAY, !free || dead), (GIVEN, spent)];
    let Some(tags) = world.get_mut::<Tags>(sexton) else {
        return;
    };
    for (tag, on) in own.into_iter().chain(open).chain(gone) {
        if on != tags.has(tag) {
            _ = if on {
                tags.insert(tag)
            } else {
                tags.remove(tag)
            };
        }
    }
}

/// What [`told`] has heard of the kit's abilities.
#[derive(Default)]
pub struct Heard {
    used: EventCursor<AbilityUsed>,
    refused: EventCursor<AbilityRefused>,
}

/// `skills_told`, each step after the kit's `ability_tick`: what the presses
/// of the parish's skills did, in its order, whatever his prefab's is. A use
/// takes its word in the annals, lights its window and clears its own
/// [`Refusal`]; a refused one is kept as the run's, but for one while he
/// was [`AWAY`].
pub fn told(world: &mut World, heard: &mut Heard) {
    let used = heard.used.read(world.resource::<EventQueue<AbilityUsed>>());
    let used: Vec<&AbilityUsed> = used.collect();
    let refused = world.resource::<EventQueue<AbilityRefused>>();
    let refused: Vec<&AbilityRefused> = heard.refused.read(refused).collect();
    let (Some(sexton), Some(parish)) = (sexton::entity(world), parish::data(world)) else {
        return;
    };
    let mut answers: Vec<(Skill, Used, Option<String>)> = Vec::new();
    for skill in &parish.skills {
        let his = |by, name: &str| by == sexton && name == skill.ability;
        if used.iter().any(|used| his(used.entity, &used.name)) {
            answers.push((skill.clone(), Used::Used, None));
        }
        let mut refused = refused.iter().rev();
        let last = refused.find(|refused| his(refused.entity, &refused.name));
        if let Some(last) = last.filter(|last| last.tag.as_deref() != Some(AWAY)) {
            answers.push((
                skill.clone(),
                last.reason,
                last.tag.as_deref().map(str::to_owned),
            ));
        }
    }
    let rite = parish.forbidden.ability.clone();
    for (skill, why, tag) in answers {
        let what = skill.ability;
        if why == Used::Used {
            // The kit makes the use's delta on its fuel, its cost or the
            // rite's effect: the annals word it.
            let word = if what == rite {
                RITE.to_owned()
            } else {
                format!("{SKILL}{what}")
            };
            annals::note(world, sexton, &skill.fuel, &word);
            hud::used(world, &skill.slot);
            let own = world.get_resource::<Refusal>();
            if own.is_some_and(|refusal| refusal.what == what) {
                world.remove_resource::<Refusal>();
            }
        } else {
            let at = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
            let fuel = skill.fuel;
            world.insert_resource(Refusal {
                what,
                fuel,
                why,
                tag,
                at,
            });
        }
        hud::refresh(world);
    }
}
