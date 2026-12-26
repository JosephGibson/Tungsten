//! Harm (SX9's share): what wears the Sexton's health beside a hit, and
//! what last did. `Health` alone kills him, one pool; a wound costs him
//! flesh and speed by its site and never his life: a wounded arm lowers
//! [`FLESH_MAX`], and his [`FLESH`] falls with it.
//!
//! A starving body pays. A sim band damages nothing, so the game charges
//! it: a holder with `Health` that enters the parish's `starve` band
//! takes a saved [`Starving`] at the crossing's world time, and each
//! whole `hours` since then deal its `damage` as a hit of the
//! [`HUNGER`] type, until the band is left. It counts world time, so a
//! slept night charges at waking what a ticked one charges through it.
//!
//! [`LastHarm`] keeps the last hit that hurt him, from the kit's
//! `Damaged`: its amount, its damage types and the kind of what dealt it,
//! which the HUD's health row shows for [`SHOWN`] game seconds
//! ([`shown`]) and the game-over screen freezes.

pub mod components;
pub mod systems;

use tungsten::Plugin;
use tungsten::core::{DataRegistry, Entity, EventCursor, Schedule, Time, World, system};
use tungsten::kit::sim::{BandCrossed, Body, SIM_PASS, SimClock, SimState};
use tungsten::kit::{Damaged, Effect, Effects, Phase, ensure_phases};

pub use components::{LastHarm, Starving};

use crate::features::parish::{self, capital};

/// The status a wound is.
pub const WOUND: &str = "wound";

/// The damage type the starving charge deals.
pub const HUNGER: &str = "hunger";

/// The name a save holds [`Starving`] under.
pub const SAVED: &str = "starving";

/// His flesh and the stat it is full at, which a wounded arm lowers.
pub const FLESH: &str = "stamina";
pub const FLESH_MAX: &str = "max_stamina";

/// The game seconds the HUD shows a harm for.
pub const SHOWN: f64 = 4.0;

/// The most periods one step charges; the rest wait for the next.
pub const MOST: u64 = 8;

/// [`systems::starve`], [`systems::shorten`] and [`systems::note`]'s
/// names in the schedule.
pub const STARVE: &str = "harm_starve";
pub const SHORTEN: &str = "harm_shorten";
pub const NOTE: &str = "harm_note";

/// `holder`'s wounds, each its site and the world time it closes: what is left
/// of it over what the effect mends an hour.
#[must_use]
pub fn wounds(world: &World, holder: Entity) -> Vec<(String, u64)> {
    let read = || {
        let (body, state) = (world.get::<Body>(holder)?, world.get::<SimState>(holder)?);
        let effects = world.get::<Effects>(holder)?;
        let now = world.get_resource::<SimClock>()?.now();
        let wound = world.get_resource::<DataRegistry>()?.get::<Effect>(WOUND)?;
        let mends = -f64::from(wound.sim_rate()?) / 3.6e6;
        let wounds = effects
            .instances()
            .filter(|held| held.effect().id() == Some(WOUND));
        let closes = wounds.filter_map(|held| {
            let site = body.site_of(held.serial())?.to_owned();
            let left = state.status_value(held.serial(), now)? / mends;
            Some((site, now.saturating_add(left.ceil() as u64)))
        });
        Some(closes.collect())
    };
    read().unwrap_or_default()
}

/// Registers [`Starving`] as a saved component and adds
/// [`systems::starve`] and [`systems::shorten`] to the tick phase, after
/// the sim's pass, whose crossings the first reads in the step that sends
/// them and whose capacities the second, and [`systems::note`] to the
/// react phase, after the step's hits have landed.
pub struct HarmPlugin;

impl Plugin for HarmPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_saved::<Starving>(SAVED);
        world.register_event::<BandCrossed>();
        let mut crossings = EventCursor::<BandCrossed>::new();
        let starve = system(STARVE, move |world: &mut World| {
            systems::starve(world, &mut crossings);
        });
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick.join(starve).after(SIM_PASS),
        );
        let shorten = system(SHORTEN, systems::shorten);
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick.join(shorten).after(SIM_PASS),
        );
        let mut hits = EventCursor::<Damaged>::new();
        let note = system(NOTE, move |world: &mut World| {
            systems::note(world, &mut hits);
        });
        schedule.add(Phase::React.stage(), Phase::React.join(note));
    }
}

/// Ends a run's harm, in gameplay's exit: the last one goes with the run.
pub fn end_run(world: &mut World) {
    world.remove_resource::<LastHarm>();
}

/// The last harm in the parish's words, while it is fresh: the kind of what
/// dealt it, if he saw it, and its damage types, as `A demon: claws`. `None`
/// with none, or once [`SHOWN`] game seconds have passed.
#[must_use]
pub fn shown(world: &World) -> Option<String> {
    let harm = world.get_resource::<LastHarm>()?;
    let now = world.get_resource::<Time>()?.elapsed();
    if now - harm.at >= SHOWN {
        return None;
    }
    let words = &parish::data(world)?.hud;
    let word = |kind: &String| {
        let own = words.words.get(&format!("harm.{kind}"));
        own.unwrap_or(kind).clone()
    };
    let what = harm.kinds.iter().map(word).collect::<Vec<_>>().join(", ");
    Some(match &harm.by {
        Some(by) => format!("{}: {what}", capital(words.word(by))),
        None => capital(&what),
    })
}
