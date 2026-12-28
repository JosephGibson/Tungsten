//! The stocks (SX56): where the law holds one with too much against them,
//! in the place of a confrontation and its penance.
//!
//! What it takes and what it gives are the terms on the stocks themselves
//! ([`Stocks`]), and its hours those of the status [`HELD`], which keeps
//! hunger and tiredness still and takes from a neighbour every wish but to
//! stand there. The Sexton is stood there and the hours pass as his sleep's
//! do ([`stand`]). When they are over the town thinks the better of whoever
//! it was ([`release`]).

use serde::Deserialize;
use tungsten::core::physics::teleport;
use tungsten::core::{DataRef, DataRegistry, Entity, MissingAsset, Transform, World};
use tungsten::kit::sim::{SimClock, SimState};
use tungsten::kit::{
    Counters, Effect, EffectRequest, Effects, Health, SmartObject, Witnessed, add_opinion, opinion,
    release_place, reservation_of, rethink, use_advert,
};

use super::{
    ActRef, HERESY, Held, Offence, Offences, Stay, brought, done_to, hours, keep, made_at, now,
};
use crate::features::annals::{self, Cause, Draft, Kind};
use crate::features::graft::Operation;
use crate::features::trip::Trip;
use crate::features::{dead, hud, people, sexton, spiral};
use crate::game::GAMEPLAY;
use crate::shell;

/// The scene component of the parish's stocks, and the advert who they hold
/// stands by.
pub const STOCKS: &str = "stocks";

/// The act of an arrest, its actor the law's and its victim the offender; and
/// the advert an offender carries for it.
pub const ARRESTED: &str = "arrested";
pub const ARREST: &str = "arrest";

/// The status of one the stocks hold.
pub const HELD: &str = "held";

/// The stat the law feeds, and the parish's words for that and for what
/// stood against one, as causes.
pub const FOOD: &str = "food";
pub const FED: &str = "cause.fed";
pub const AGAINST: &str = "cause.heresy";

/// The law's terms: `heresy` standing against one is an arrest, which takes
/// as much off it and leaves `leaves` at most, less than the next takes. Who
/// has less `food` is fed up to it, `better` is what each who thinks ill of
/// them thinks the better of them after, and `home` the hours one let out has
/// before what they are, abroad or marked, is judged again.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stocks {
    pub heresy: i64,
    pub leaves: i64,
    pub food: f64,
    pub better: i64,
    pub home: f64,
}

/// The component's load check: an arrest leaves less than the next takes, and
/// nothing it gives is below 0.
pub fn check(stocks: &Stocks, _: &World) -> Result<(), MissingAsset> {
    if !(0..stocks.heresy).contains(&stocks.leaves) {
        return Err(MissingAsset::new("leaves", "heresy under", STOCKS));
    }
    let gives = |gives: f64| gives.is_finite() && gives >= 0.0;
    if !gives(stocks.food) || !gives(stocks.home) || stocks.better < 0 {
        return Err(MissingAsset::new("food", "amount of 0 or more for", STOCKS));
    }
    Ok(())
}

/// The parish's stocks and their terms; `None` where it has none, and then
/// nobody is arrested.
#[must_use]
pub fn terms(world: &World) -> Option<(Entity, Stocks)> {
    let mut stocks = world.query::<(Entity, &Stocks)>();
    stocks.next().map(|(stocks, terms)| (stocks, *terms))
}

/// Whether at world time `at` the stocks held `who`, or had let them out no
/// longer ago than the hours they have to get home.
#[must_use]
pub fn lately(world: &World, who: Entity, at: u64) -> bool {
    let offences = world.get::<Offences>(who);
    let home = terms(world).map_or(0.0, |(_, terms)| terms.home);
    offences
        .and_then(|offences| offences.stay)
        .is_some_and(|stay| (stay.from..stay.until + hours(world, home)).contains(&at))
}

/// Holds one the law arrests, by the act they witnessed as its victim: every
/// open offence answered with no penance but this, what stands against them
/// down by what the stocks take, fed out of a hunger that would cost them
/// while they stand there, and [`HELD`] for its hours. In the annals it is a
/// `confrontation`, its causes the offence it came of and all that stood.
pub fn arrest(world: &mut World, seen: &Witnessed) {
    let who = done_to(world, seen, ARREST).filter(|&who| !world.has::<Held>(who));
    let (Some(who), Some((_, terms))) = (who, terms(world)) else {
        return;
    };
    let status = DataRef::<Effect>::by_id(HELD);
    let lasts = world
        .get_resource::<DataRegistry>()
        .and_then(|data| status.resolve(data)?.hours());
    let applied = EffectRequest::new(who, status).apply(world);
    let holds = world
        .get::<Effects>(who)
        .is_some_and(|effects| effects.has(HELD));
    let (Some(lasts), true) = (lasts, holds) else {
        log::warn!("The stocks hold no one: `{HELD}` lasts {lasts:?} hours, {applied:?}");
        return;
    };
    let (at, now) = (made_at(world, seen), now(world));
    let until = now + hours(world, f64::from(lasts));
    let mut offences = world.get::<Offences>(who).cloned().unwrap_or_default();
    let open = |kept: &Offence| kept.answered.is_none();
    let last = offences.kept.iter().rev().find(|kept| open(kept)).cloned();
    for offence in offences.kept.iter_mut().filter(|kept| open(kept)) {
        offence.answered = Some(at);
    }
    offences.stay = Some(Stay { from: at, until });
    keep(world, who, offences);
    let mut stood = 0;
    if let Some(counters) = world.get_mut::<Counters>(who) {
        stood = counters.get(HERESY);
        counters.set(HERESY, (stood - terms.heresy).clamp(0, terms.leaves));
    }
    let food = world
        .get::<SimState>(who)
        .and_then(|state| state.value(FOOD, now));
    if let Some(food) = food.filter(|&food| food < terms.food) {
        annals::delta(world, who, FOOD, terms.food - food, FED);
    }
    world.insert(who, Held { until });
    rethink(world, who);
    let subject = annals::subject(world, who);
    let last = last.and_then(|last| brought(world, &subject, &last));
    let mut causes = last.unwrap_or_default();
    causes.push(Cause::amount(annals::word(world, AGAINST), stood as f64));
    let draft = Draft {
        at,
        kind: Kind::Confrontation,
        subject,
        detail: ARRESTED.to_owned(),
        causes,
        public: true,
        act: Some(ActRef {
            id: ARRESTED.to_owned(),
            at,
        }),
    };
    annals::record(world, draft);
}

/// `law_release`, each step after the sim's pass: whoever's hours are over is
/// held no more, and each neighbour who thinks ill of them thinks the better
/// of them for it.
pub fn release(world: &mut World) {
    let now = now(world);
    let over: Vec<Entity> = world
        .query::<(Entity, &Held)>()
        .filter(|(_, held)| held.until <= now)
        .map(|(who, _)| who)
        .collect();
    for who in over {
        world.remove_component::<Held>(who);
        rethink(world, who);
        let better = terms(world).map_or(0, |(_, terms)| terms.better);
        for (_, neighbour) in people::people(world) {
            if opinion(world, neighbour, who) < 0 {
                add_opinion(world, neighbour, who, better);
            }
        }
    }
}

/// `law_stand`, each frame's update ahead of whatever else passes hours:
/// where the law holds the Sexton he is stood at the stocks, with gameplay on
/// top, no change running and who saw his last act found ([`spiral::ready`]),
/// and his hours there pass as a night's sleep does, with nothing to wake
/// him. What he was about is broken off: the place he held and where he was
/// walking, a leg the gate had taken him for, a deed on the slab, which keeps
/// its hours, and the body he carried is laid where he was taken.
pub fn stand(world: &mut World) {
    let Some(him) = sexton::entity(world) else {
        return;
    };
    let held = world.get::<Held>(him).map(|held| held.until);
    let clock = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started());
    let now = clock.map(SimClock::now);
    let left = held.zip(now).filter(|(until, now)| now < until);
    let free = shell::top(world) == Some(GAMEPLAY)
        && shell::idle(world)
        && tungsten::screens::idle(world)
        && !tungsten::areas::changing(world)
        && !world.get::<Health>(him).is_some_and(Health::is_dead)
        && spiral::ready(world);
    let (Some((until, now)), Some((stocks, _)), true) = (left, terms(world), free) else {
        return;
    };
    release_place(world, him);
    sexton::stop(world);
    dead::set_down(world, him);
    world.insert_resource(Trip::default());
    if let Some(open) = world.get_mut::<Operation>(him) {
        open.on = false;
    }
    _ = use_advert(world, stocks, STOCKS, him);
    let place = reservation_of(world, him).map(|place| place.spot());
    let beside = || {
        let stocks = (
            world.get::<Transform>(stocks)?,
            world.get::<SmartObject>(stocks)?,
        );
        Some(stocks.0.position + stocks.1.advert(STOCKS)?.spot(0))
    };
    if let Some(at) = place.or_else(beside) {
        teleport(world, him, at);
    }
    if let Err(err) = spiral::pass(world, until, &[]) {
        log::warn!("The stocks let him go: {err:?}");
        world.insert(him, Held { until: now });
    }
    release_place(world, him);
    hud::refresh(world);
}
