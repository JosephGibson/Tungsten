//! The grafts' systems: [`claim`], [`keep`] and [`heat`].

use serde::Deserialize;
use tungsten::core::assets::room::RoomRegistry;
use tungsten::core::save::{Saved, Value};
use tungsten::core::{DataRef, Entity, EventCursor, EventQueue, World};
use tungsten::kit::build::ItemRoll;
use tungsten::kit::sim::SimClock;
use tungsten::kit::{
    AbilityUsed, EffectRequest, Effects, Inventory, Item, ItemPlace, Source, Stats, TagFilter,
    Tags, give_item, keyed_draw, set_item_condition,
};

use super::{
    DAY, DONOR, Donor, HEAT_GAIN, LEFT, POST, SINCE, SLOTS, State, TRAITS, leaves, left, rolled,
    slab, state, wind, worn,
};
use crate::features::people::Townsperson;
use crate::features::trip::YARD;
use crate::features::{dead, parish, sexton};

/// What a body's graft and a stranger's trait are drawn by, beside its save
/// ID and the parish's seed or its site's.
const GRAFT: u64 = 0x4752_4146;
const TRAIT: u64 = 0x5452_4149;

/// `graft_claim`, each step after the sim's pass: a body with no [`Donor`]
/// gets who it was, by the one that left it, and in a bag of its own the
/// graft it would give, rolled at once from a seed of its own. A stranger's
/// is keyed by its site's seed too, since a site's bodies have the same save
/// IDs every day.
pub fn claim(world: &mut World) {
    let bodies: Vec<Entity> = world
        .query::<(Entity, &Tags)>()
        .filter(|(_, tags)| tags.has(dead::REMAINS))
        .map(|(body, _)| body)
        .filter(|&body| !world.has::<Donor>(body))
        .collect();
    for body in bodies {
        let from = world.get::<Source>(body).map(|source| source.entity());
        let town = from
            .and_then(|from| world.get::<Townsperson>(from))
            .cloned();
        let of = from
            .filter(|&from| world.has::<Saved>(from))
            .unwrap_or(body);
        let id = world.get::<Saved>(of).map_or(0, |saved| saved.id().0);
        let rooms = world.get_resource::<RoomRegistry>();
        let site = rooms
            .and_then(|rooms| rooms.generation(YARD))
            .map_or(0, |made| made.seed);
        let Some(parish) = parish::data(world) else {
            return;
        };
        let (donor, key) = match town {
            Some(town) => (
                Donor {
                    name: Some(town.name()),
                    post: town.post,
                    traits: town.traits,
                },
                parish.seed,
            ),
            None => {
                let pool = &parish.traits.pool;
                let at = keyed_draw(site, id, TRAIT) % pool.len().max(1) as u64;
                let traits = pool.get(at as usize).cloned().into_iter().collect();
                (
                    Donor {
                        name: None,
                        post: None,
                        traits,
                    },
                    site,
                )
            }
        };
        let roll = ItemRoll::new(1)
            .with_tags(TagFilter::new().all(["graft"]))
            .with_carried(donor.traits.iter().map(|name| format!("trait.{name}")));
        let item = rolled(world, keyed_draw(key, id, GRAFT), &roll).map(|item| {
            let item = item.with_data(TRAITS, Value::from(donor.traits.clone()));
            let known = [(DONOR, &donor.name), (POST, &donor.post)].into_iter();
            let known = known.filter_map(|(name, is)| Some((name, is.as_deref()?)));
            known.fold(item, |item, (name, is)| item.with_data(name, is))
        });
        let bag = item
            .into_iter()
            .fold(Inventory::new(1), Inventory::with_item);
        world.insert(body, donor);
        world.insert(body, bag);
    }
}

/// `graft_keep`, each step after the sim's pass and at each stop of a skip:
/// each worn graft whose [`State`] changed gives that state's share of its
/// lines from now, and wears only while it runs.
pub fn keep(world: &mut World) {
    let clock = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started());
    let (Some(sexton), Some(now)) = (sexton::entity(world), clock.map(SimClock::now)) else {
        return;
    };
    let half = parish::data(world).map_or(1.0, |parish| parish.grafts.half);
    for (slot, _) in SLOTS {
        let Some(state) = state(world, sexton, slot) else {
            continue;
        };
        let gives = state.gives(half);
        let runs = !matches!(state, State::Dark | State::Seized);
        let Some(item) = worn(world, sexton, slot) else {
            continue;
        };
        if (item.condition() - gives).abs() < 1e-6 && item.data(SINCE).is_some() == runs {
            continue;
        }
        let had = left(world, item, now);
        let place = ItemPlace::worn(slot);
        wind(world, sexton, &place, had, runs.then_some(now));
        set_item_condition(world, sexton, &place, gives);
    }
}

/// `graft_heat`, each step in the react phase: each use of an ability of the
/// parish's `heat` builds the heat of the graft it is done with.
pub fn heat(world: &mut World, uses: &mut EventCursor<AbilityUsed>) {
    let Some(queue) = world.get_resource::<EventQueue<AbilityUsed>>() else {
        return;
    };
    let used: Vec<(Entity, String)> = uses
        .read(queue)
        .map(|used| (used.entity, used.name.to_string()))
        .collect();
    let (Some(sexton), Some(parish)) = (sexton::entity(world), parish::data(world)) else {
        return;
    };
    let rules = parish.grafts.heat.clone();
    for (_, name) in used.iter().filter(|(by, _)| *by == sexton) {
        let Some(rule) = rules.get(name) else {
            continue;
        };
        for slot in &rule.slots {
            warm(world, sexton, slot, rule.by);
        }
    }
}

/// Builds the heat at `slot` by `amount` times his `heat_gain`, with a graft
/// running there; flesh and a dead graft take none.
pub fn warm(world: &mut World, sexton: Entity, slot: &str, amount: f32) {
    if !matches!(
        state(world, sexton, slot),
        Some(State::Sound | State::Failing)
    ) {
        return;
    }
    let gain = world
        .get::<Stats>(sexton)
        .and_then(|stats| stats.get(HEAT_GAIN));
    EffectRequest::new(sexton, DataRef::by_id(format!("heat_{slot}")))
        .with_amount(amount * gain.unwrap_or(1.0))
        .apply(world);
}

/// Ends his heat and his locks: what a skip of an hour or more leaves of
/// them, since the game's seconds stand still through it.
pub fn cool(world: &mut World) {
    let Some(sexton) = sexton::entity(world) else {
        return;
    };
    let hot: Vec<u64> = world
        .get::<Effects>(sexton)
        .map_or_else(Vec::new, |effects| {
            let of = |id: &str| id.starts_with("heat_") || id.starts_with("hot_");
            let heats = effects
                .instances()
                .filter(|held| held.effect().id().is_some_and(of));
            heats.map(|held| held.serial()).collect()
        });
    for serial in hot {
        tungsten::kit::end_effect_serial(world, sexton, serial);
    }
}

/// The script action `graft`'s: whose it was, what it is drawn for, the share
/// of its use left and how hot it is.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Given {
    base: String,
    slot: Option<String>,
    donor: Option<String>,
    post: Option<String>,
    traits: Vec<String>,
    left: Option<f64>,
    heat: f32,
}

/// Puts a script's graft on him, or on his bench, with no hours and no price.
pub fn give(world: &mut World, args: Given) -> Result<(), String> {
    let sexton = sexton::entity(world).ok_or("no run")?;
    let left = args.left.unwrap_or(1.0);
    if !(0.0..=1.0).contains(&left) || !(0.0..=1.0).contains(&args.heat) {
        return Err("`left` and `heat` are shares, 0 to 1".into());
    }
    let traits = args.traits.iter().map(|name| format!("trait.{name}"));
    let traits = Tags::try_from(traits.collect::<Vec<_>>()).map_err(|error| error.to_string())?;
    let roll = ItemRoll::new(1)
        .with_base(&*args.base)
        .with_rarity("common");
    let roll = roll.with_carried(traits.iter());
    let item = rolled(world, 1, &roll).ok_or_else(|| format!("no graft {}", args.base))?;
    if leaves(&item) && args.slot.is_none() {
        return Err(format!("{} is no graft for a bench", args.base));
    }
    let mut item = item.with_data(LEFT, left);
    if !args.traits.is_empty() {
        item = item.with_data(TRAITS, args.traits);
    }
    for (name, says) in [(DONOR, args.donor), (POST, args.post)] {
        if let Some(says) = says {
            item = item.with_data(name, says).with_data(DAY, 1_i64);
        }
    }
    let had: Vec<u32> = bench(world, sexton).map(Item::uid).collect();
    give_item(world, sexton, item).map_err(|full| format!("{full:?}"))?;
    let Some(slot) = args.slot else {
        return Ok(());
    };
    let new = bench(world, sexton).find(|item| !had.contains(&item.uid()));
    let uid = new.map(Item::uid).ok_or("it is lost")?;
    let bag = world.get::<Inventory>(sexton).ok_or("no bag")?;
    let cell = bag
        .cells()
        .position(|cell| cell.is_some_and(|item| item.uid() == uid));
    if !cell.is_some_and(|cell| slab::put_on(world, sexton, cell, &slot)) {
        return Err(format!("{} does not fit {slot}", args.base));
    }
    warm(world, sexton, &slot, args.heat);
    Ok(())
}

/// The grafts on his bench.
fn bench(world: &World, sexton: Entity) -> impl Iterator<Item = &Item> {
    let bag = world.get::<Inventory>(sexton);
    bag.into_iter().flat_map(|bag| bag.cells().flatten())
}
