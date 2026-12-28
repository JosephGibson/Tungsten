//! What is owned (SX60): the game's `owned` component on a prefab says whose
//! a thing of the town's is ([`Owned`]). Whoever takes from one does a
//! [`THEFT`] and whoever strikes one [`DAMAGE`], acts as any other are:
//! judged where one of the law's saw them, or was told.
//!
//! A thing to take from has one advert, [`TAKE`], whose stock is what the
//! taker gets, open to the Sexton alone until a neighbour has a want of it.

use serde::Deserialize;
use tungsten::core::{Entity, EventCursor, EventQueue, MissingAsset, World};
use tungsten::kit::{Damaged, Health, SmartObject, release_place, reservation_of, reserved};

use crate::features::graft::Donor;
use crate::features::{annals, dead, parish};

/// The scene component's name, and its owner where that is no faction.
pub const OWNED: &str = "owned";
pub const PARISH: &str = "parish";

/// The advert a use of which takes from an owned thing.
pub const TAKE: &str = "take";

/// The acts of taking from an owned thing and of striking one.
pub const THEFT: &str = "theft";
pub const DAMAGE: &str = "damage";

/// The stat a blow on an owned thing costs it.
pub const CONDITION: &str = "condition";

/// The parish's words for what each of the two costs, as a cause.
pub const TAKEN: &str = "cause.taken";
pub const STRUCK: &str = "cause.struck";

/// Whose a thing is: `by`, a faction of the parish's or [`PARISH`]. A point
/// of a blow on it takes `blow` of its [`CONDITION`], and what is taken from
/// it, `tallow` of the engine's.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Owned {
    pub by: String,
    #[serde(default)]
    pub blow: f64,
    #[serde(default)]
    pub tallow: f64,
}

/// The component's load check: its owner one the parish has, and neither
/// cost below 0.
pub fn check(owned: &Owned, world: &World) -> Result<(), MissingAsset> {
    let by = owned.by.as_str();
    let faction = |parish: &parish::Parish| parish.factions.iter().any(|it| it.name == by);
    if by != PARISH && !parish::data(world).is_some_and(faction) {
        return Err(MissingAsset::new("by", "faction, nor the parish", by));
    }
    let cost = |cost: f64| cost.is_finite() && cost >= 0.0;
    if !cost(owned.blow) || !cost(owned.tallow) {
        return Err(MissingAsset::new("blow", "cost of 0 or more for", by));
    }
    Ok(())
}

/// Whose `thing` is, in the parish's words: an owned one's owner's, or the
/// name of the neighbour a body was. `None` for anything else.
#[must_use]
pub fn whose(world: &World, thing: Entity) -> Option<String> {
    if let Some(owned) = world.get::<Owned>(thing) {
        return Some(annals::word(world, &format!("owner.{}", owned.by)));
    }
    world.get::<Donor>(thing)?.name.clone()
}

/// `law_owned`, each step in the react phase, after the step's presses and
/// its hits: what was [`take`]n of what is owned, and what was [`struck`].
pub fn owned(world: &mut World, hits: &mut EventCursor<Damaged>) {
    take(world);
    struck(world, hits);
}

/// Each use of an owned thing's [`TAKE`], whoever holds its place: a theft.
/// Its stock, drawn as the use began, is the taker's, and the engine is the
/// poorer for it. It takes no time, so the place is let go, and the next
/// press takes again.
fn take(world: &mut World) {
    let things = world.query::<(Entity, &Owned)>();
    let things: Vec<(Entity, f64)> = things
        .map(|(thing, owned)| (thing, owned.tallow))
        .filter(|&(thing, _)| reserved(world, thing, TAKE) > 0)
        .collect();
    if things.is_empty() {
        return;
    }
    for taker in super::bodies(world) {
        let held = reservation_of(world, taker).filter(|held| held.advert() == TAKE);
        let from = held.and_then(|held| things.iter().find(|(thing, _)| *thing == held.object()));
        let Some(&(thing, tallow)) = from else {
            continue;
        };
        super::act(world, THEFT, taker, Some(thing));
        let smart = world.get::<SmartObject>(thing);
        let stock = smart.and_then(|smart| smart.advert(TAKE)?.stock());
        if let Some((stat, per)) = stock.map(|stock| (stock.stat().to_owned(), stock.per())) {
            annals::delta(world, taker, &stat, f64::from(per), TAKEN);
        }
        if let Some(engine) = parish::engine(world).filter(|_| tallow > 0.0) {
            annals::delta(world, engine, dead::TALLOW, -tallow, TAKEN);
        }
        release_place(world, taker);
    }
}

/// Each blow on an owned thing with [`Health`]: damage, by whoever the hit
/// came from, one act a step. It costs the thing its [`CONDITION`] and
/// never its end: its health is whole again at once, whatever they took.
fn struck(world: &mut World, hits: &mut EventCursor<Damaged>) {
    let Some(queue) = world.get_resource::<EventQueue<Damaged>>() else {
        return;
    };
    let mut blows: Vec<(Entity, Option<Entity>, f64)> = Vec::new();
    for hit in hits.read(queue).filter(|hit| hit.amount > 0.0) {
        let Some(owned) = world.get::<Owned>(hit.entity) else {
            continue;
        };
        let costs = f64::from(hit.amount) * owned.blow;
        let same = |(thing, by, _): &&mut (Entity, Option<Entity>, f64)| {
            (*thing, *by) == (hit.entity, hit.source)
        };
        match blows.iter_mut().find(same) {
            Some((.., sum)) => *sum += costs,
            None => blows.push((hit.entity, hit.source, costs)),
        }
    }
    for (thing, by, costs) in blows {
        if let Some(by) = by {
            super::act(world, DAMAGE, by, Some(thing));
        }
        if costs > 0.0 {
            annals::delta(world, thing, CONDITION, -costs, STRUCK);
        }
        // Anew, not a heal: the dead take none, and one step can end it.
        if let Some(max) = world.get::<Health>(thing).map(Health::max) {
            world.insert(thing, Health::new(max));
        }
    }
}
