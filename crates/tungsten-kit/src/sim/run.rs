//! A run's world time: none on a title and between runs, and each run's from
//! its calendar's start.

use tungsten_core::{Entity, World};

use crate::ai::acts::end_acts;
use crate::ai::mind::Mind;
use crate::foundation::spans::SimState;
use crate::sim::SimClock;
use crate::sim::pass::{SimRuntime, changed, settle};
use crate::sim::population::Population;
use crate::sim::residents::Residents;
use crate::sim::spaces::Space;
use crate::sim::storyteller::Storyteller;

/// Begins a run's world time: a clock that reads its calendar's start, where
/// its first step runs, on `seed`, or on the calendar's own for `None`. What
/// the last run left goes first, as at [`end_run`], so a game calls it before
/// the run's first step and before it gives the run its areas' rows, its
/// storyteller or its outdoors' stats, which would go too. An entity spawned
/// since the last run ended is the new one's: with no clock its space took it
/// in without the statuses that move in world time, so it enters again at the
/// first step.
pub fn begin_run(world: &mut World, seed: Option<u64>) {
    clear(world);
    let clock = crate::sim::clock::run_clock(world, seed);
    world.insert_resource(clock);
}

/// Ends a run's world time: the World has no clock, and so no world time,
/// until the next [`begin_run`] or a restore's. On a title nothing the sim
/// moves goes on, and [`skip`](super::skip) answers
/// [`NoClock`](super::SkipError::NoClock). What the run left goes with it:
/// the outdoors, each holder's place in world time, the storyteller, the
/// population's and the residents' rows, the acts' count, and what its pass
/// had waiting. A game with no title calls neither: the clock a World starts
/// with runs from its first step.
///
/// A holder that outlives its run loses its [`SimState`], the tags its
/// stats' bands granted, the statuses that move in world time (an
/// `intensity` with a `rate`), its space with that space's occupant
/// statuses, and its records of the run's acts, with no event for any. It
/// keeps its values and its other statuses as they stand, and lives on from
/// them in the next run once the game gives it a new [`SimState`]. What its
/// mind waits world hours for begins again with that run's clock. An area
/// the World keeps unloaded is its
/// [`SaveState`](tungsten_core::save::SaveState)'s, which a game drops with
/// the run.
///
/// Food keeps the minute it was made ([`Item::made`](crate::Item::made)):
/// what outlives its run is fresh until the next one's clock passes that
/// minute, and what a scene lays with no clock was never stamped, so it does
/// not spoil until a bag takes it. A game that keeps food begins the run
/// before it lays any, and makes a survivor's anew.
pub fn end_run(world: &mut World) {
    clear(world);
    world.remove_resource::<SimClock>();
}

/// Takes out what the last run's world time left.
fn clear(world: &mut World) {
    let (mut lived, mut staged) = (Vec::new(), Vec::new());
    for (entity, state) in world.query::<(Entity, &SimState)>() {
        if state.started {
            lived.push(entity);
        } else {
            staged.push(entity);
        }
    }
    // An event at the run's last moment writes what each stands at.
    for &entity in &lived {
        changed(world, entity);
        settle(world, entity);
    }
    for entity in lived {
        crate::sim::spaces::leave(world, entity);
        crate::sim::pass::leave_run(world, entity);
    }
    // One no world time has met keeps its state and enters its space again.
    for entity in staged {
        crate::sim::spaces::leave(world, entity);
    }
    crate::sim::spaces::check_again(world);
    // The hour a wait ends at was the last clock's: it begins again.
    if world.has_any::<Mind>() {
        for mind in world.query_mut::<&mut Mind>() {
            mind.run.stepped.until = None;
        }
    }
    let outdoors: Vec<Entity> = world
        .query::<(Entity, &Space)>()
        .filter(|(_, space)| space.is_outdoors())
        .map(|(entity, _)| entity)
        .collect();
    for entity in outdoors {
        world.despawn(entity);
    }
    end_acts(world);
    if world.has_resource::<SimRuntime>() {
        world.insert_resource(SimRuntime::default());
    }
    world.remove_resource::<Storyteller>();
    if world.has_resource::<Population>() {
        world.insert_resource(Population::default());
    }
    if world.has_resource::<Residents>() {
        world.insert_resource(Residents::default());
    }
}
