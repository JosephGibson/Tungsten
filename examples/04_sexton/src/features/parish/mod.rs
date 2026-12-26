//! The parish: the town's own data, the run's clock and the hour's light.
//! The game's `parish` kind holds one entry, [`ENTRY`], the numbers and
//! words a rename or a retune edits ([`Parish`]). The `calendar` entry
//! `parish` runs the sim at 288 world seconds a game second, a day in five
//! minutes, from the first day's 06:00, and gives no `ambient`:
//! [`light::follow`] writes the ambient, the lamps and the engine's fire by
//! its hour (SX49). The chapel's [`engine`] burns tallow, and its lamps burn
//! with it: while it is [`silent`] they are dark (SX16).
//!
//! [`begin_run`] starts every run's clock again. The kit's sim clock steps
//! on the title and between runs, and nothing in the kit resets it, so a
//! run would start at whatever world time the title or the last run
//! reached: a gap worked around here, in the roadmap's forced-change log.
//! [`end_run`] puts the ambient back as the run leaves.

pub mod components;
pub mod light;

use tungsten::Plugin;
use tungsten::core::{
    AmbientLight, DataRegistry, Entity, MissingAsset, Schedule, Stage, World, system,
};
use tungsten::kit::sim::{BandCrossed, SIM_CLOCK, SimClock, Space};
use tungsten::kit::{Ability, Effect, KitRng, NEIGHBOURS, Phase, Tags, Trigger, ensure_phases};

pub use components::{
    BlightRule, Faction, Grade, HourLight, HudWords, MarkRule, Names, Parish, Reckon, Render,
    Sleep, Slot, StageRule, Starve, Traits, TripCost,
};

use crate::features::{skills, spiral};

/// The game's data kind and its one entry's ID.
pub const KIND: &str = "parish";
pub const ENTRY: &str = "parish";

/// The script probe that reads the hour and its light.
pub const PROBE: &str = "parish";

/// [`light::follow`]'s names in the schedule: each frame's, for what is
/// drawn, and each step's, for what is seen by it.
pub const LIGHT: &str = "parish_light";
pub const LIGHT_STEP: &str = "parish_light_step";

/// The tag a lamp's prefab carries.
pub const LAMP: &str = "lamp";

/// The tag the chapel's engine carries.
pub const MACHINE: &str = "machine";

/// The tag the engine's empty tallow grants: it has stopped.
pub const SILENT: &str = "engine.silent";

/// Registers the `parish` kind with its load check, before the manifest
/// loads its entry, and adds [`light::follow`] to the frame's update and
/// to the start of each step, and the [`PROBE`] probe. A step's sights are
/// by the light as the last step or a skip left the hour and the engine,
/// not as the last frame did.
pub struct ParishPlugin;

impl Plugin for ParishPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        world.register_data_kind_with_assets(KIND, check);
        // The bands' crossings, for the tests now and the notebook later.
        world.register_event::<BandCrossed>();
        schedule.add(Stage::Update, system(LIGHT, light::follow));
        ensure_phases(schedule);
        // Ahead of the clock, and of the neighbours' index, which the kit
        // runs the acts' witnesses and every look after.
        let step = Phase::Tick.join(system(LIGHT_STEP, light::follow));
        let step = step.before(NEIGHBOURS).before(SIM_CLOCK);
        schedule.add(Phase::Tick.stage(), step);
        world.add_script_probe(
            PROBE,
            "The parish's hour, light and engine: `{hour, ambient: [r, g, b], lamps_lit, engine: {tallow, silent}}`, the hour of the day by the run's clock, the ambient written for it, the lamps with an intensity above 0, and the engine's tallow and whether it has stopped (`null` with no engine).",
            light::probe,
        );
    }
}

/// The `parish` kind's load check: each trait of the pool an `effects`
/// entry, each slot's first skill an ability of its family, every ability of
/// a family fired by the action of its own name, and a faction's traits and
/// posts the parish's own, so `tungsten check` names one the data lacks.
fn check(parish: &Parish, world: &World) -> Result<(), MissingAsset> {
    let data = world.get_resource::<DataRegistry>();
    for id in &parish.traits.pool {
        if data.is_none_or(|data| data.get::<Effect>(id).is_none()) {
            return Err(MissingAsset::new(
                "traits.pool",
                "effects entry",
                id.as_str(),
            ));
        }
    }
    for slot in &parish.skills {
        let family = skills::family(world, &slot.slot);
        if !family.contains(&slot.first.as_str()) {
            let kind = "abilities entry tagged for its slot";
            return Err(MissingAsset::new("skills.first", kind, slot.first.as_str()));
        }
        let ability = |id: &str| data.and_then(|data| data.get::<Ability>(id));
        let own = |id: &&&str| {
            let fired = ability(id).map(Ability::trigger);
            matches!(fired, Some(Trigger::Action(action)) if action.as_str() == **id)
        };
        if let Some(id) = family.iter().find(|id| !own(id)) {
            let kind = "ability fired by the action of its own name";
            return Err(MissingAsset::new("skills.slot", kind, *id));
        }
    }
    for faction in &parish.factions {
        let trait_of = |id: &&String| !parish.traits.pool.contains(id);
        if let Some(id) = faction.traits.iter().find(trait_of) {
            let id = id.as_str();
            return Err(MissingAsset::new(
                "factions.traits",
                "trait of the pool",
                id,
            ));
        }
        let post_of = |id: &&String| !parish.posts.contains_key(*id);
        if let Some(id) = faction.posts.iter().find(post_of) {
            return Err(MissingAsset::new("factions.posts", "post", id.as_str()));
        }
    }
    Ok(())
}

/// The parish's entry, once the manifest has loaded.
#[must_use]
pub fn data(world: &World) -> Option<&Parish> {
    world
        .get_resource::<DataRegistry>()
        .and_then(|data| data.get::<Parish>(ENTRY))
}

/// The town's engine, alive: the first holder of [`MACHINE`].
#[must_use]
pub fn engine(world: &World) -> Option<Entity> {
    world
        .query::<(Entity, &Tags)>()
        .find(|(_, tags)| tags.has(MACHINE))
        .map(|(engine, _)| engine)
}

/// Whether the engine has stopped: it holds [`SILENT`]. A town with no
/// engine has none to stop.
#[must_use]
pub fn silent(world: &World) -> bool {
    engine(world)
        .and_then(|engine| world.get::<Tags>(engine))
        .is_some_and(|tags| tags.has(SILENT))
}

/// Whether it is night by the parish's reckoning, the hours its lamps burn.
#[must_use]
pub fn night(world: &World) -> bool {
    let rule = data(world).map(|parish| parish.spiral);
    let clock = world.get_resource::<SimClock>();
    let (Some(rule), Some(clock)) = (rule, clock) else {
        return false;
    };
    let hour = clock.calendar().hour;
    hour >= rule.dusk || hour < rule.dawn
}

/// `text` with its first letter a capital, as words that stand alone begin.
#[must_use]
pub fn capital(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
}

/// Starts a run's clock, first in gameplay's entry: a sim clock not yet
/// started, which its first step sets to the calendar's start, and the
/// kit's random stream, both on the parish's seed. A continue's restore
/// then puts the save's clock and stream over them; a save that does not
/// load leaves these. The kit's outdoors holder, which no run owns, goes
/// too: its events are stamped at the world time the title or the last run
/// reached, and the sim's next pass makes a fresh one on this clock. The
/// sim's saved world-time resources the game uses start again too
/// ([`spiral::begin_run`]): no tile status and no reckoning of the last
/// run's. Nothing may settle a sim holder between this and the clock's first
/// step: an unstarted clock reads world time 0, and the holder would age
/// by the hours to the calendar's start.
pub fn begin_run(world: &mut World) {
    let seed = data(world).map_or(0, |parish| parish.seed);
    let mut clock = SimClock::new();
    clock.reseed(seed);
    world.insert_resource(clock);
    if let Some(rng) = world.get_resource_mut::<KitRng>() {
        rng.reseed(seed);
    }
    let outdoors: Vec<Entity> = world
        .query::<(Entity, &Space)>()
        .filter(|(_, space)| space.is_outdoors())
        .map(|(entity, _)| entity)
        .collect();
    for entity in outdoors {
        world.despawn(entity);
    }
    spiral::begin_run(world);
}

/// Ends a run's light, in gameplay's exit: the ambient back at the
/// engine's default, since [`light::follow`] writes it only while a run is
/// live.
pub fn end_run(world: &mut World) {
    world.insert_resource(AmbientLight::default());
}
