//! The Sexton's skills (SX2, SX12): sixteen, four a fuel, the four on his
//! corruption forbidden, which spend nothing and raise it. Each is an
//! ability in data tagged `skill.<slot>` for the slot it stands in, one of
//! the parish's four: a [`family`] is a slot's, so a new skill is a file.
//! He has them all ([`learn`]) and one a slot is [`chosen`], the slot's
//! first until he sets another ([`choose`]), kept on him in [`Chosen`]; a
//! press of the slot's key goes to that one. Two tags on him block them,
//! which [`systems::given`] keeps: [`AWAY`], while a press is not the game's
//! to answer, and [`GIVEN`], the forbidden ones' alone, while his corruption
//! stands at its cap. A third, [`BUSY`], keeps him at his work.
//!
//! [`systems::told`] hears what each press did: [`Refusal`] keeps the last
//! that did nothing, which its window in the HUD wears and a line over it
//! says for [`SHOWN`] game seconds ([`shown`]).

pub mod components;
pub mod page;
pub mod systems;

use tungsten::Plugin;
use tungsten::core::{DataRef, DataRegistry, Entity, Schedule, Time, World, system};
use tungsten::kit::build::explain_stat;
use tungsten::kit::{
    ABILITY_TICK, Abilities, Ability, AbilityRefused, Payload, Phase, Stats, Tags, Weapon,
    ensure_phases,
};

pub use components::{Chosen, Refusal};

use crate::features::parish::{self, Slot, capital};
use crate::features::{foes, sexton};

/// The game seconds the HUD shows a refusal for.
pub const SHOWN: f64 = 2.0;

/// The tags on him that block a skill, as `tags.json` declares them and the
/// abilities' `blocked_by` name them.
pub const AWAY: &str = "state.away";
pub const GIVEN: &str = "state.given";

/// The tag on him at work or at a meal. The kit ends a use once something
/// else he could press stands nearer than it, so the people, who walk up to
/// him, are not to be pressed meanwhile: `person.json`'s `who`.
pub const BUSY: &str = "state.busy";

/// [`systems::given`] and [`systems::told`]'s names in the schedule.
pub const BEFORE: &str = "skills_given";
pub const AFTER: &str = "skills_told";

/// What a part's own tags start with while it does nothing: too hot, cut
/// open, gone.
const LOCKS: [&str; 3] = ["hot.", "open.", "gone."];

/// The name a save holds [`Chosen`] under.
pub const SAVED: &str = "skills";

/// The script action that sets one of his skills: `{ "set": "scythe" }`.
pub const SET: &str = "skill";

/// Adds [`systems::given`] and [`systems::told`] to the intent phase, before
/// and after the kit's `ability_tick`, registers [`Chosen`] as a saved
/// component and the refusals the kit sends, and adds the [`SET`] action.
pub struct SkillsPlugin;

impl Plugin for SkillsPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_event::<AbilityRefused>();
        world.register_saved::<Chosen>(SAVED);
        let doc = "Puts a skill in its slot, whatever he sees: `{ \"set\": \"scythe\" }`.";
        world.add_script_action_typed(SET, doc, |world, args: systems::Set| {
            systems::put(world, &args.set)
        });
        page::register(schedule, world);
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

/// The skills of the slot named `slot`, by their ability's IDs: every ability
/// the data tags `skill.<slot>`.
#[must_use]
pub fn family<'w>(world: &'w World, slot: &str) -> Vec<&'w str> {
    let tag = format!("{}{slot}", systems::SKILL);
    let data = world.get_resource::<DataRegistry>();
    let all = data.into_iter().flat_map(DataRegistry::entries::<Ability>);
    let of = all.filter(|(_, ability)| ability.tags().contains(&tag));
    of.map(|(id, _)| id).collect()
}

/// The parish's slot the skill `name` stands in, or would.
#[must_use]
pub fn slot_of<'w>(world: &'w World, name: &str) -> Option<&'w Slot> {
    let ability = world.get_resource::<DataRegistry>()?.get::<Ability>(name)?;
    let has = |slot: &str| {
        ability
            .tags()
            .iter()
            .any(|tag| tag.strip_prefix(systems::SKILL) == Some(slot))
    };
    parish::data(world)?
        .skills
        .iter()
        .find(|slot| has(&slot.slot))
}

/// The skill that stands in `slot`: the one he set, while the data has it,
/// else the slot's first.
#[must_use]
pub fn chosen(world: &World, slot: &Slot) -> String {
    let set = sexton::entity(world).and_then(|sexton| world.get::<Chosen>(sexton));
    let set = set.and_then(|chosen| chosen.0.get(&slot.slot));
    let known = |name: &&String| family(world, &slot.slot).contains(&name.as_str());
    set.filter(known).unwrap_or(&slot.first).clone()
}

/// What one use of `ability`, of `slot`, takes of its fuel, or for a
/// forbidden one adds to it.
#[must_use]
pub fn burns(world: &World, holder: Entity, slot: &Slot, ability: &str) -> f64 {
    let Some(data) = world.get_resource::<DataRegistry>() else {
        return 0.0;
    };
    let Some(ability) = data.get::<Ability>(ability) else {
        return 0.0;
    };
    if slot.cap.is_none() {
        let cost = ability.cost_for(world.get::<Stats>(holder));
        return cost.map_or(0.0, |(_, takes)| f64::from(takes));
    }
    let adds = ability
        .payload()
        .iter()
        .filter_map(|payload| match payload {
            Payload::Effect(effect) => effect.resolve(data)?.restore(),
            _ => None,
        });
    let own = adds.filter(|(stat, ..)| *stat == slot.fuel);
    own.map(|(_, adds, _)| f64::from(adds)).sum()
}

/// Whether the part `ability` is done with is too hot, cut open or gone, so
/// that a tag of its own blocks it, whatever he does.
#[must_use]
pub fn locked(world: &World, holder: Entity, ability: &str) -> bool {
    let data = world.get_resource::<DataRegistry>();
    let ability = data.and_then(|data| data.get::<Ability>(ability));
    let (Some(ability), Some(tags)) = (ability, world.get::<Tags>(holder)) else {
        return false;
    };
    let part = |tag: &&String| LOCKS.iter().any(|lock| tag.starts_with(lock));
    ability
        .blocked_by()
        .iter()
        .filter(part)
        .any(|tag| tags.has(tag))
}

/// The part `ability` is done with, by its name in his body's plan: the one
/// whose heat blocks it.
#[must_use]
pub fn part<'w>(world: &'w World, ability: &str) -> Option<&'w str> {
    let ability = world
        .get_resource::<DataRegistry>()?
        .get::<Ability>(ability)?;
    let mut tags = ability.blocked_by().iter();
    tags.find_map(|tag| tag.strip_prefix(LOCKS[0]))
}

/// The seconds `ability` waits after a use of `holder`'s, at a rate of 1: its
/// sheet's in their hands, or its own with none.
#[must_use]
pub fn cooldown(world: &World, holder: Entity, ability: &str) -> f32 {
    let sheet = explain_stat(world, holder, "cooldown", Some(ability), None);
    let data = world.get_resource::<DataRegistry>();
    let own = data.and_then(|data| data.get::<Ability>(ability));
    sheet.map_or(own.map_or(0.0, Ability::cooldown), |sheet| sheet.stat.value)
}

/// How often one use of `ability` is told as a use: once a round of its
/// burst, else once.
#[must_use]
pub fn rounds(world: &World, ability: &str) -> u32 {
    let data = world.get_resource::<DataRegistry>();
    let ability = data.and_then(|data| data.get::<Ability>(ability));
    let burst = ability.and_then(Ability::weapon).and_then(Weapon::burst);
    burst.map_or(1, |(count, _)| count)
}

/// Gives him every skill of his slots he has not: as a run starts, whether
/// new or from a save made before the data had one.
pub fn learn(world: &mut World) {
    let (Some(sexton), Some(parish)) = (sexton::entity(world), parish::data(world)) else {
        return;
    };
    let slots = parish.skills.iter();
    let all = slots.flat_map(|slot| family(world, &slot.slot));
    let all: Vec<String> = all.map(str::to_owned).collect();
    if let Some(his) = world.get_mut::<Abilities>(sexton) {
        for name in all {
            if !his.names().any(|had| had == name) {
                his.add(DataRef::by_id(name));
            }
        }
    }
}

/// Puts the skill `name` in its slot. False, with nothing changed, for one of
/// no slot of his, and with a foe in his sight: his hands are full.
pub fn choose(world: &mut World, name: &str) -> bool {
    let sees = sexton::entity(world).is_some_and(|sexton| foes::in_sight(world, sexton));
    !sees && systems::put(world, name).is_ok()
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
