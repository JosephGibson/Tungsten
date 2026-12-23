//! Harm's systems: [`starve`], [`shorten`] and [`note`].

use tungsten::core::{Entity, EventCursor, EventQueue, Time, World};
use tungsten::kit::sim::{BandCrossed, CrossedBand, SimClock, SimState};
use tungsten::kit::{DamagePart, DamageRequest, Damaged, Health, Perception, Stats, Tags};

use super::{FLESH, FLESH_MAX, HUNGER, LastHarm, MOST, Starving};
use crate::features::{hud, parish, sexton};

/// `harm_starve`, each step after the sim's pass: a crossing of the
/// parish's `starve` band gives a living holder with `Health` its
/// [`Starving`] at the crossing's time, or takes it away, and a holder a
/// restore left without its crossing is set right from the band it holds,
/// charged from now; then each holder's whole periods since its charge
/// each queue the rule's damage as a [`HUNGER`] hit, [`MOST`] a step, and
/// its charge moves on by them.
pub fn starve(world: &mut World, crossings: &mut EventCursor<BandCrossed>) {
    let Some(rule) = parish::data(world).map(|parish| parish.starve.clone()) else {
        return;
    };
    let Some(queue) = world.get_resource::<EventQueue<BandCrossed>>() else {
        return;
    };
    let crossed: Vec<(Entity, u64, bool)> = crossings
        .read(queue)
        .filter(|crossed| {
            matches!(&crossed.band, CrossedBand::Stat { stat, index }
                if *stat == rule.stat && *index == rule.band)
        })
        .map(|crossed| (crossed.holder, crossed.at, crossed.entered))
        .collect();
    for (holder, at, entered) in crossed {
        if !world.is_alive(holder) || !world.has::<Health>(holder) {
            continue;
        }
        if entered {
            world.insert(holder, Starving { charged: at });
        } else {
            world.remove_component::<Starving>(holder);
        }
    }
    let Some(clock) = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
    else {
        return;
    };
    let calendar = clock.calendar_in_use();
    let hour_ms = calendar.day_ms() as f64 / f64::from(calendar.hours_per_day());
    let period = ((rule.hours * hour_ms).round() as u64).max(1);
    let now = clock.now();
    // A restore drops the crossings not yet sent, so the band he holds
    // has the last word.
    let amiss: Vec<(Entity, bool)> = world
        .query::<(Entity, &SimState, &Health)>()
        .map(|(holder, state, _)| (holder, state.holds_band(&rule.stat, rule.band)))
        .filter(|&(holder, holds)| holds != world.has::<Starving>(holder))
        .collect();
    for (holder, holds) in amiss {
        if holds {
            world.insert(holder, Starving { charged: now });
        } else {
            world.remove_component::<Starving>(holder);
        }
    }
    let due: Vec<(Entity, u64)> = world
        .query::<(Entity, &Starving, &Health)>()
        .filter(|(_, _, health)| !health.is_dead())
        .map(|(holder, starving, _)| (holder, now.saturating_sub(starving.charged) / period))
        .filter(|&(_, periods)| periods > 0)
        .collect();
    for (holder, periods) in due {
        let periods = periods.min(MOST);
        for _ in 0..periods {
            let part = DamagePart::new(rule.damage).with_tags(Tags::new([HUNGER]));
            DamageRequest::from_parts(holder, [part]).queue(world);
        }
        if let Some(starving) = world.get_mut::<Starving>(holder) {
            starving.charged += periods * period;
        }
    }
}

/// `harm_shorten`, each step after the sim's pass: a holder's [`FLESH`]
/// above its [`FLESH_MAX`], which a wounded arm lowers, falls to it, so a
/// wound shortens the flesh he has and not only what he regains.
pub fn shorten(world: &mut World) {
    let over: Vec<(Entity, f32)> = world
        .query::<(Entity, &Stats)>()
        .filter_map(|(holder, stats)| {
            let (flesh, most) = (stats.base(FLESH)?, stats.get(FLESH_MAX)?);
            (flesh > most).then_some((holder, most))
        })
        .collect();
    for (holder, most) in over {
        if let Some(stats) = world.get_mut::<Stats>(holder) {
            stats.set_base(FLESH, most);
        }
    }
}

/// `harm_note`, each step in the react phase: the last `Damaged` that
/// took something from the Sexton becomes the run's [`LastHarm`], by its
/// source's kind only where his last look held it, and the HUD reads its
/// lines again at once.
pub fn note(world: &mut World, hits: &mut EventCursor<Damaged>) {
    let Some(queue) = world.get_resource::<EventQueue<Damaged>>() else {
        return;
    };
    let sexton = sexton::entity(world);
    let hit = hits
        .read(queue)
        .filter(|hit| Some(hit.entity) == sexton && hit.amount > 0.0)
        .last()
        .map(|hit| (hit.amount, hit.kinds, hit.source));
    let Some((amount, kinds, source)) = hit else {
        return;
    };
    let kinds = kinds.names(world).into_iter().map(str::to_owned).collect();
    let sight = sexton.and_then(|sexton| world.get::<Perception>(sexton));
    let by = source
        .filter(|&source| sight.is_some_and(|sight| sight.sees(source)))
        .and_then(|source| world.get::<Tags>(source))
        .and_then(|tags| tags.iter().find(|tag| tag.starts_with("kind.")))
        .map(str::to_owned);
    let at = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
    world.insert_resource(LastHarm {
        amount,
        kinds,
        by,
        at,
    });
    hud::refresh(world);
}
