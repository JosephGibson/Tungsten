//! The skills' systems, on either side of the kit's `ability_tick`:
//! [`given`] and [`told`].

use serde::Deserialize;
use tungsten::areas;
use tungsten::core::{DataRef, DataRegistry, Entity, EventCursor, EventQueue, Time, World};
use tungsten::kit::{
    Ability, AbilityRefused, AbilityUsed, Advert, Effects, Health, Intent, SmartObject, Tags, Used,
    Weapon, reservation_of,
};

use super::{AWAY, BUSY, Chosen, GIVEN, Refusal, chosen, family, slot_of};
use crate::features::graft::{self, GONE, OPEN, Operation};
use crate::features::hud::{self, windows};
use crate::features::parish::{self, Slot};
use crate::features::{annals, law, sexton};
use crate::game::GAMEPLAY;
use crate::shell;

/// The word, among the parish's, for the delta a forbidden skill makes on
/// its fuel.
pub const RITE: &str = "taint";

/// The prefix of a skill's word, `skill.gun`, which any other's use costs its
/// fuel by, and of its slot's tag and action, `skill.saw` and `skill_saw`.
pub const SKILL: &str = "skill.";

/// The [`SET`](super::SET) action's argument.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Set {
    pub set: String,
}

/// Puts the skill `name` in its slot.
///
/// # Errors
///
/// With no run, or for an ability of no slot of his.
pub fn put(world: &mut World, name: &str) -> Result<(), String> {
    let sexton = sexton::entity(world).ok_or("no run")?;
    let slot = slot_of(world, name).map(|slot| slot.slot.clone());
    let slot = slot.ok_or_else(|| format!("no skill `{name}`"))?;
    let mut set = world.get::<Chosen>(sexton).cloned().unwrap_or_default();
    set.0.insert(slot, name.to_owned());
    world.insert(sexton, set);
    hud::refresh(world);
    Ok(())
}

/// Hands each slot's press to the skill that stands in it, and none to the
/// rest of its family.
fn hand(world: &mut World, sexton: Entity) {
    let Some(parish) = parish::data(world) else {
        return;
    };
    let slots = parish.skills.iter().map(|slot| {
        let family = family(world, &slot.slot).into_iter().map(str::to_owned);
        let action = format!("skill_{}", slot.slot);
        (action, chosen(world, slot), family.collect::<Vec<_>>())
    });
    let slots: Vec<(String, String, Vec<String>)> = slots.collect();
    let Some(intent) = world.get_mut::<Intent>(sexton) else {
        return;
    };
    for (action, stands, family) in slots {
        let (held, pressed) = (intent.held(&action), intent.pressed(&action));
        for skill in family {
            let own = skill == stands;
            intent.set_slot(skill, own && held, own && pressed);
        }
    }
}

/// `skills_given`, each step before the kit's `ability_tick`: hands on what
/// he presses, and keeps [`AWAY`] on him unless gameplay is on top with no
/// change running and he lives, [`GIVEN`] while his forbidden slot's fuel
/// stands at its cap, [`BUSY`] while the place he holds gives something, and
/// the tag of each part that is cut open or gone.
pub fn given(world: &mut World) {
    let Some(sexton) = sexton::entity(world) else {
        return;
    };
    hand(world, sexton);
    let Some(parish) = parish::data(world) else {
        return;
    };
    let free = shell::top(world) == Some(GAMEPLAY) && shell::idle(world) && !areas::changing(world);
    let dead = world.get::<Health>(sexton).is_some_and(Health::is_dead);
    let mut forbidden = parish.skills.iter().filter(|slot| slot.cap.is_some());
    let spent = forbidden.any(|slot| {
        let fuel = windows::fuel(world, sexton, slot, &chosen(world, slot));
        fuel.is_some_and(|fuel| fuel.spent)
    });
    let cut = world
        .get::<Operation>(sexton)
        .and_then(Operation::slot)
        .map(str::to_owned);
    let open = OPEN.map(|(slot, tag)| (tag, cut.as_deref() == Some(slot)));
    let gone = GONE.map(|(slot, tag)| (tag, graft::gone(world, sexton, slot).is_some()));
    let busy = reservation_of(world, sexton).is_some_and(|held| {
        let thing = world.get::<SmartObject>(held.object());
        let advert = thing.and_then(|thing| thing.advert(held.advert()));
        // A meal's status ends with its hours, though he keeps his place.
        let status = advert.and_then(Advert::using).and_then(DataRef::id);
        let effects = world.get::<Effects>(sexton);
        advert.is_some_and(|advert| advert.work().is_some())
            || status.is_some_and(|status| effects.is_some_and(|on| on.has(status)))
    });
    let own = [(AWAY, !free || dead), (GIVEN, spent), (BUSY, busy)];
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
    /// The skill he struck with last, and when.
    struck: Option<(String, f64)>,
}

impl Heard {
    /// Whether a use of `skill` told now is a use of its own, and no later
    /// round of the burst he strikes with: one strike does for them all.
    fn strikes(&mut self, world: &World, skill: &str) -> bool {
        let now = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
        let data = world.get_resource::<DataRegistry>();
        let ability = data.and_then(|data| data.get::<Ability>(skill));
        let burst = ability.and_then(Ability::weapon).and_then(Weapon::burst);
        let lasts = burst.map_or(0.0, |(count, apart)| {
            (f64::from(count) - 0.5) * f64::from(apart)
        });
        let last = self.struck.as_ref().filter(|(what, _)| what == skill);
        let anew = last.is_none_or(|(_, at)| now - at >= lasts);
        if anew {
            self.struck = Some((skill.to_owned(), now));
        }
        anew
    }
}

/// `skills_told`, each step after the kit's `ability_tick`: what the presses
/// of his slots did, in the parish's order, whatever his abilities' is. A use
/// takes its word in the annals, lights its window, plays his strike and
/// clears its own [`Refusal`]; a refused one is kept as the run's, but for
/// one while he was [`AWAY`].
pub fn told(world: &mut World, heard: &mut Heard) {
    let used = heard.used.read(world.resource::<EventQueue<AbilityUsed>>());
    let used: Vec<&AbilityUsed> = used.collect();
    let refused = world.resource::<EventQueue<AbilityRefused>>();
    let refused: Vec<&AbilityRefused> = heard.refused.read(refused).collect();
    let (Some(sexton), Some(parish)) = (sexton::entity(world), parish::data(world)) else {
        return;
    };
    let mut answers: Vec<(Slot, String, Used, Option<String>)> = Vec::new();
    for slot in &parish.skills {
        let stands = chosen(world, slot);
        let his = |by, name: &str| by == sexton && name == stands;
        if used.iter().any(|used| his(used.entity, &used.name)) {
            answers.push((slot.clone(), stands.clone(), Used::Used, None));
        }
        let mut refused = refused.iter().rev();
        let last = refused.find(|refused| his(refused.entity, &refused.name));
        if let Some(last) = last.filter(|last| last.tag.as_deref() != Some(AWAY)) {
            let tag = last.tag.as_deref().map(str::to_owned);
            answers.push((slot.clone(), stands.clone(), last.reason, tag));
        }
    }
    for (slot, what, why, tag) in answers {
        if why == Used::Used {
            // The kit makes the use's delta on its fuel, its cost or a
            // rite's effect: the annals word it.
            let word = if slot.cap.is_some() {
                RITE.to_owned()
            } else {
                format!("{SKILL}{what}")
            };
            annals::note(world, sexton, &slot.fuel, &word);
            // Its act is its cue rule's; that he did it, he knows himself.
            if slot.cap.is_some() {
                law::note(world, law::POWERS, None);
            }
            hud::used(world, &slot.slot);
            if heard.strikes(world, &what) {
                sexton::systems::strike(world);
            }
            let own = world.get_resource::<Refusal>();
            if own.is_some_and(|refusal| refusal.what == what) {
                world.remove_resource::<Refusal>();
            }
        } else {
            let at = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
            let fuel = slot.fuel;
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
