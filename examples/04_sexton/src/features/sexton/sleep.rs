//! His sleep (SX18): a cot's `sleep` held in the parish's night hours is a
//! skip to the morning, the town's night run in one call with him watched,
//! so a `wake` band of his own that the night enters (starving) ends it
//! early. One he holds already wakes him no more: a second press sleeps
//! on. A cot by day is a nap, ticked like any use.

use tungsten::core::World;
use tungsten::kit::sim::{SimClock, Skipped};
use tungsten::kit::{SmartObject, release_place, reservation_of, use_advert};

use super::entity;
use crate::features::{parish, spiral};
use crate::game::GAMEPLAY;
use crate::shell;

/// The advert a cot's sleep is.
pub const SLEEP: &str = "sleep";

/// The last night he slept through: the skip it was, the time it reached
/// and why it ended, for the HUD and the tests. Gone with the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LastSleep(pub Skipped);

/// The world time `hours` after the clock's now, and that of the next
/// `wake` hour after it.
fn ahead(clock: &SimClock, hours: f64, wake: f64) -> (u64, u64) {
    let calendar = clock.calendar_in_use();
    let day = f64::from(calendar.hours_per_day());
    let hour_ms = calendar.day_ms() as f64 / day;
    let mut to_wake = (wake - clock.calendar().hour).rem_euclid(day);
    if to_wake * hour_ms < 1.0 {
        to_wake += day;
    }
    let after = |hours: f64| clock.now() + (hours * hour_ms).round() as u64;
    (after(hours), after(to_wake))
}

/// The world time of the next waking hour of the parish's night, a
/// morning's `06:00`: where a night slept from now ends. `None` before the
/// clock's first step or with no parish.
#[must_use]
pub fn next_wake(world: &World) -> Option<u64> {
    let night = parish::data(world)?.sleep;
    let clock = world.get_resource::<SimClock>()?;
    clock.started().then(|| ahead(clock, 0.0, night.wake).1)
}

/// `sexton_sleep`, each frame after the kit's press: while he holds a
/// cot's [`SLEEP`], the hour is in the parish's night and gameplay is on
/// top with no change running, the night's sleep begins: the use begun
/// again, so its status runs its hours from now whenever the place was
/// taken, then a skip watching him to the next waking hour, or to the
/// use's end if that is sooner, his place let go and the skip kept as
/// [`LastSleep`]. Under a menu or a screen change it waits, as it does for
/// who saw his last act ([`spiral::ready`]).
pub fn sleep(world: &mut World) {
    let Some(sexton) = entity(world) else {
        return;
    };
    let Some(cot) = reservation_of(world, sexton)
        .filter(|place| place.advert() == SLEEP)
        .map(|place| place.object())
    else {
        return;
    };
    let free = shell::top(world) == Some(GAMEPLAY)
        && shell::idle(world)
        && tungsten::screens::idle(world)
        && !tungsten::areas::changing(world);
    let Some(night) = parish::data(world).map(|parish| parish.sleep) else {
        return;
    };
    let hours = world
        .get::<SmartObject>(cot)
        .and_then(|smart| smart.advert(SLEEP))
        .map_or(0.0, |advert| f64::from(advert.hours()));
    let Some(clock) = world
        .get_resource::<SimClock>()
        .filter(|clock| free && clock.started())
    else {
        return;
    };
    if !night.holds(clock.calendar().hour) || !spiral::ready(world) {
        return;
    }
    let (end, wake) = ahead(clock, hours, night.wake);
    release_place(world, sexton);
    if let Err(refused) = use_advert(world, cot, SLEEP, sexton) {
        log::warn!("his cot refused the night's sleep: {refused:?}");
        return;
    }
    let slept = spiral::pass(world, wake.min(end), &[sexton]);
    release_place(world, sexton);
    match slept {
        Ok(skipped) => {
            world.insert_resource(LastSleep(skipped));
        }
        Err(err) => log::warn!("his sleep skipped nothing: {err:?}"),
    }
}
