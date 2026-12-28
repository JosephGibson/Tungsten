//! His grafts (SX3, SX7–SX9, SX26): items he wears at six parts of his
//! body, each rolled from a donor's traits or a salvaged part's past, or a
//! relic with lines no other has. A worn graft gives its lines at its
//! [`State`]'s share, which [`keep`] writes as the item's condition; its use
//! left is a clock reading in the item's data, so a skip needs no step to
//! wear it. One taken off with nothing in its place leaves what is [`gone`]
//! there, an item too, whose lines are what that costs him. [`slab`] renders
//! the dead into grafts and puts them on him.

pub mod components;
pub mod marks;
pub mod slab;
pub mod systems;

use tungsten::Plugin;
use tungsten::core::save::Value;
use tungsten::core::{Entity, EventCursor, Schedule, Stage, World, system};
use tungsten::kit::build::{ItemRoll, roll_item};
use tungsten::kit::sim::{SIM_PASS, SimClock, SimState, explain_rate};
use tungsten::kit::{
    AbilityUsed, Counters, Damaged, Interacted, Inventory, Item, ItemPlace, KitRng, Modifier,
    Phase, Tags, built, ensure_phases, set_item_data,
};

pub use components::{Deed, Donor, Operation};
pub use systems::{cool, keep, shine};

use crate::features::trip::{Trip, room};
use crate::features::{parish, sexton};

/// The script probe of his body.
pub const PROBE: &str = "body";

/// His six slots, in the page's order, with the site of each.
pub const SLOTS: [(&str, &str); 6] = [
    ("head", "head"),
    ("torso", "torso"),
    ("arm_right", "arm.right"),
    ("arm_left", "arm.left"),
    ("leg_right", "leg.right"),
    ("leg_left", "leg.left"),
];

/// Each slot's tag while an [`Operation`] has it open: its part's skill
/// does nothing.
pub const OPEN: [(&str, &str); 6] = [
    ("head", "open.head"),
    ("torso", "open.torso"),
    ("arm_right", "open.arm_right"),
    ("arm_left", "open.arm_left"),
    ("leg_right", "open.leg_right"),
    ("leg_left", "open.leg_left"),
];

/// Each slot's tag while its part is [`gone`]: its skill does nothing.
pub const GONE: [(&str, &str); 6] = [
    ("head", "gone.head"),
    ("torso", "gone.torso"),
    ("arm_right", "gone.arm_right"),
    ("arm_left", "gone.arm_left"),
    ("leg_right", "gone.leg_right"),
    ("leg_left", "gone.leg_left"),
];

/// What the bases of what is [`gone`] begin with, their part's name after it.
const LEAVES: &str = "gone_";

/// The fuel the grafts burn, and how near its [`reserve`] they go dark: past
/// what a step burns, so the road's price is whole when they do.
pub const SUPPLY: &str = "supply";
pub const EDGE: f64 = 0.01;
/// The stats the grafts' own lines are on: an eye's light and what it heats
/// by, what a kill of his gives of health and of his grafts' use.
pub const GLOW: &str = "glow";
pub const GLOW_HEAT: &str = "glow_heat";
pub const KILL_HEALTH: &str = "kill_health";
pub const KILL_USE: &str = "kill_use";
pub const HEAT_GAIN: &str = "heat_gain";
pub const DRAW: &str = "draw";
/// The names of an item's data: its donor's name, post and traits, the day
/// it was rendered, the share of its use left at `since`, and that world
/// time, none while it does not run.
pub const DONOR: &str = "donor";
pub const POST: &str = "post";
pub const TRAITS: &str = "traits";
pub const DAY: &str = "day";
pub const LEFT: &str = "left";
pub const SINCE: &str = "since";

/// His counter of the parts of his six that are machine, for what reads him
/// as data does: an edict's `state`.
pub const MACHINE: &str = "machine";

/// Registers the saved components and adds the grafts' systems.
pub struct GraftPlugin;

impl Plugin for GraftPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_saved::<Donor>("donor");
        world.register_saved::<Operation>("operation");
        for (name, run) in [
            ("graft_claim", systems::claim as fn(&mut World)),
            ("graft_keep", systems::keep),
            ("graft_count", count),
        ] {
            let join = Phase::Tick.join(system(name, run)).after(SIM_PASS);
            schedule.add(Phase::Tick.stage(), join);
        }
        // Ahead of the next pass, which reads the eye's heat in its own step:
        // left for the one after, it has the HUD's marks wait at every frame.
        let glow = Phase::Tick.join(system("graft_glow", systems::glow));
        schedule.add(Phase::Tick.stage(), glow.before(SIM_PASS));
        let mut uses = EventCursor::<AbilityUsed>::new();
        let heat = system("graft_heat", move |world: &mut World| {
            systems::heat(world, &mut uses);
        });
        schedule.add(Phase::React.stage(), Phase::React.join(heat));
        let mut hits = EventCursor::<Damaged>::new();
        let feed = system("graft_feed", move |world: &mut World| {
            systems::feed(world, &mut hits);
        });
        schedule.add(Phase::React.stage(), Phase::React.join(feed));
        let mut presses = EventCursor::<Interacted>::new();
        let press = system("slab_press", move |world: &mut World| {
            slab::press(world, &mut presses);
        });
        schedule.add(Phase::React.stage(), Phase::React.join(press));
        schedule.add(Stage::Update, system("slab_operate", slab::operate));
        world.add_script_probe(
            PROBE,
            "His body: `{parts: {head, torso, arm_right, arm_left, leg_right, leg_left}, bench, waiting, open}`, each part null for flesh, `{base, state}` for one that is `gone`, or `{base, relic, state, left, donor, traits}` (the relic it is, null for none; `sound`, `failing`, `hot`, `dark` or `seized`; the share of its use left; whose it was, null for no one known), how many grafts lie on the bench and bodies by the slab, and the hours left of the deed that is not done, null with none.",
            probe,
        );
        world.add_script_action_typed(
            "graft",
            "Gives him a graft: `{base, slot, donor, post, traits, left, heat}`, all but the base, which may name a relic, with a default; worn at `slot`, or without one laid on the bench.",
            systems::give,
        );
    }
}

/// `roll` from `seed`, the run's own random stream left where it was: the
/// loot after it falls as it would have.
pub fn rolled(world: &mut World, seed: u64, roll: &ItemRoll) -> Option<Item> {
    let own = world.remove_resource::<KitRng>().unwrap_or_default();
    world.insert_resource(KitRng::seeded(seed));
    let item = roll_item(world, roll);
    world.insert_resource(own);
    item
}

/// The graft he wears at `slot`; `None` for flesh and for what is [`gone`].
#[must_use]
pub fn worn<'a>(world: &'a World, sexton: Entity, slot: &str) -> Option<&'a Item> {
    let item = world.get::<Inventory>(sexton)?.worn(slot)?;
    (!leaves(item)).then_some(item)
}

/// What stands at `slot` where a graft was taken off and nothing put in its
/// place: an item he wears, its lines what that costs him.
#[must_use]
pub fn gone<'a>(world: &'a World, sexton: Entity, slot: &str) -> Option<&'a Item> {
    let item = world.get::<Inventory>(sexton)?.worn(slot)?;
    leaves(item).then_some(item)
}

/// Whether `item` is what is left where a graft came off.
#[must_use]
pub fn leaves(item: &Item) -> bool {
    item.base().starts_with(LEAVES)
}

/// What a graft taken off `slot` leaves there.
#[must_use]
pub fn left_at(slot: &str) -> Item {
    let part = slot.split('_').next().unwrap_or(slot);
    Item::new(format!("{LEAVES}{part}"))
}

/// How a worn graft stands, the worst first to be said.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Sound,
    /// Its use nearly gone: it gives half.
    Failing,
    /// Too hot, for some seconds: it gives nothing.
    Hot,
    /// No supply for it: it gives nothing and wears no further.
    Dark,
    /// Worn out: it gives nothing until it is mended.
    Seized,
}

impl State {
    /// Its name, as the parish's words and the probe have it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            State::Sound => "sound",
            State::Failing => "failing",
            State::Hot => "hot",
            State::Dark => "dark",
            State::Seized => "seized",
        }
    }

    /// The share of its lines a graft so gives: `half`, one that fails.
    #[must_use]
    pub fn gives(self, half: f32) -> f32 {
        match self {
            State::Sound => 1.0,
            State::Failing => half,
            State::Hot | State::Dark | State::Seized => 0.0,
        }
    }
}

/// The [`PROBE`] probe's value, null with no Sexton.
///
/// # Errors
///
/// None.
pub fn probe(world: &World, _: &Value) -> Result<Value, String> {
    let Some(sexton) = sexton::entity(world) else {
        return Ok(Value::Null);
    };
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let bag = world.get::<Inventory>(sexton);
    let part = |(slot, _): (&'static str, &str)| {
        if let Some(gone) = gone(world, sexton, slot) {
            let base = ("base", Value::from(gone.base()));
            return (slot, Value::from_iter([base, ("state", "gone".into())]));
        }
        let worn = worn(world, sexton, slot).zip(state(world, sexton, slot));
        let told = worn.map(|(item, state)| {
            let relic = item.unique().map(|(relic, _)| Value::from(relic));
            Value::from_iter([
                ("base", Value::from(item.base())),
                ("relic", relic.unwrap_or(Value::Null)),
                ("state", Value::from(state.name())),
                ("left", Value::from(left(world, item, now))),
                ("donor", item.data(DONOR).cloned().unwrap_or(Value::Null)),
                ("traits", item.data(TRAITS).cloned().unwrap_or(Value::Null)),
            ])
        });
        (slot, told.unwrap_or(Value::Null))
    };
    let bench = bag.map_or(0, |bag| bag.cells().flatten().count());
    let open = slab::open(world).map_or(Value::Null, |open| Value::from(open.left));
    Ok(Value::from_iter([
        ("parts", SLOTS.map(part).into_iter().collect()),
        ("bench", Value::from(bench)),
        ("waiting", Value::from(slab::waiting(world).len())),
        ("open", open),
    ]))
}

/// The world milliseconds of an hour.
#[must_use]
pub fn hour_ms(world: &World) -> f64 {
    world.get_resource::<SimClock>().map_or(1.0, |clock| {
        let calendar = clock.calendar_in_use();
        calendar.day_ms() as f64 / f64::from(calendar.hours_per_day())
    })
}

fn number(item: &Item, name: &str) -> Option<f64> {
    item.data(name).and_then(Value::as_f64)
}

/// The share of its use `item` has left at the world time `now`: what it
/// had when it last began to run, less the hours since over the parish's.
#[must_use]
pub fn left(world: &World, item: &Item, now: u64) -> f64 {
    let had = number(item, LEFT).unwrap_or(1.0);
    let hours = parish::data(world).map_or(1.0, |parish| parish.grafts.hours);
    match number(item, SINCE) {
        Some(since) => (had - (now as f64 - since) / hour_ms(world) / hours).max(0.0),
        None => had,
    }
}

/// Writes the share of its use the graft at `place` has `left`, and that it
/// runs from the world time `since` on, or not at all.
pub fn wind(world: &mut World, sexton: Entity, place: &ItemPlace, left: f64, since: Option<u64>) {
    set_item_data(world, sexton, place, LEFT, Some(Value::from(left)));
    set_item_data(world, sexton, place, SINCE, since.map(Value::from));
}

/// The supply his grafts leave him: in town the road's price, since nothing
/// there refills it; none once the road is paid, on it and at the site.
#[must_use]
pub fn reserve(world: &World) -> f64 {
    let trip = world.get_resource::<Trip>();
    let paid = room(world).is_some() || trip.is_some_and(|trip| trip.leaving && trip.asked);
    let town = parish::data(world).filter(|_| !paid);
    town.map_or(0.0, |parish| parish.trip.supply)
}

/// `holder`'s supply now, as the sim holds it.
#[must_use]
pub fn supply(world: &World, holder: Entity) -> f64 {
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let state = world.get::<SimState>(holder);
    state
        .and_then(|state| state.value(SUPPLY, now))
        .unwrap_or(0.0)
}

/// Whether his grafts have no power: his supply is down to the [`reserve`].
#[must_use]
pub fn dark(world: &World, sexton: Entity) -> bool {
    supply(world, sexton) <= reserve(world) + EDGE
}

/// What `item` draws of his supply an hour while it is sound.
fn draws(world: &World, item: &Item) -> f64 {
    let made = built(world, &item.clone().with_condition(1.0));
    let lines = made.iter().flat_map(|made| made.lines());
    let draw = lines.filter_map(|line| match line.as_stat()? {
        (DRAW, term) => Some(term.modifier()),
        _ => None,
    });
    draw.map(|by| match by {
        Modifier::Add(by) => f64::from(by),
        _ => 0.0,
    })
    .sum()
}

/// The world time his grafts are dark by, as his supply falls now and as each
/// graft's draw goes with its use, half once it fails and none once it
/// seizes; a millisecond past it, so that no rounding leaves them lit. `None`
/// when what he has outlasts them, and once they are dark.
#[must_use]
pub fn darkens(world: &World, sexton: Entity) -> Option<u64> {
    let record = explain_rate(world, sexton, SUPPLY)?;
    let rate = record.inputs.iter().find(|input| input.role == "rate")?;
    let rule = &parish::data(world)?.grafts;
    let half = f64::from(rule.half);
    let (mut at, mut falls) = (record.at as f64, -rate.value);
    let mut over = record.value - reserve(world) - EDGE;
    let mut turns: Vec<(f64, f64)> = Vec::new();
    let worn = world.get::<Inventory>(sexton)?.slots();
    let runs = |item: &&Item| item.data(SINCE).is_some();
    for item in worn.filter_map(|(_, slot)| slot.item()).filter(runs) {
        let draws = draws(world, item);
        let used = by_use(world, item, record.at);
        // One locked by its heat draws again in five seconds.
        falls += draws * f64::from(used.gives(rule.half) - item.condition());
        let ahead = [(rule.failing, 1.0 - half), (0.0, half)];
        for &(to, less) in match used {
            State::Sound => &ahead[..],
            State::Failing => &ahead[1..],
            _ => &[],
        } {
            turns.extend(reaches(world, item, to).map(|turn| (turn as f64, draws * less)));
        }
    }
    turns.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (turn, less) in turns {
        let drawn = falls * (turn - at).max(0.0) / hour_ms(world);
        if drawn >= over {
            break;
        }
        (at, over, falls) = (turn, over - drawn, falls - less);
    }
    let ends = |falls: f64| (at + over / falls * hour_ms(world)).ceil() as u64 + 1;
    (over > 0.0 && falls > 1e-6).then(|| ends(falls))
}

/// How `item` stands at the world time `now` by its use alone: sound,
/// failing or seized.
#[must_use]
pub fn by_use(world: &World, item: &Item, now: u64) -> State {
    let left = left(world, item, now);
    let failing = parish::data(world).map_or(0.0, |parish| parish.grafts.failing);
    match () {
        () if left <= 0.0 => State::Seized,
        () if left <= failing => State::Failing,
        () => State::Sound,
    }
}

/// How the graft at `slot` stands, `None` for flesh and for what is gone.
#[must_use]
pub fn state(world: &World, sexton: Entity, slot: &str) -> Option<State> {
    let item = worn(world, sexton, slot)?;
    let tags = world.get::<Tags>(sexton)?;
    let now = world.get_resource::<SimClock>()?.now();
    Some(match by_use(world, item, now) {
        State::Seized => State::Seized,
        _ if dark(world, sexton) => State::Dark,
        _ if tags.has(&format!("hot.{slot}")) => State::Hot,
        used => used,
    })
}

/// How many of his six parts are machine.
#[must_use]
pub fn machine(world: &World, sexton: Entity) -> usize {
    let worn = |(slot, _): &&(&str, &str)| worn(world, sexton, slot).is_some();
    SLOTS.iter().filter(worn).count()
}

/// `graft_count`, each step: his [`MACHINE`] counter follows what he wears.
fn count(world: &mut World) {
    let Some(sexton) = sexton::entity(world) else {
        return;
    };
    let parts = machine(world, sexton) as i64;
    if let Some(counters) = world.get_mut::<Counters>(sexton)
        && counters.get(MACHINE) != parts
    {
        counters.set(MACHINE, parts);
    }
}

/// The world time a running `item` is at the share `to` of its use, a
/// millisecond past it so that no rounding leaves it over.
#[must_use]
pub fn reaches(world: &World, item: &Item, to: f64) -> Option<u64> {
    let had = number(item, LEFT).unwrap_or(1.0);
    let hours = parish::data(world)?.grafts.hours;
    let at = number(item, SINCE)? + (had - to) * hours * hour_ms(world);
    (had > to).then_some(at.ceil() as u64 + 1)
}

/// The world time a running `item` of his seizes; `None` where they all go
/// dark before it, and none wears any further.
#[must_use]
pub fn seizes(world: &World, sexton: Entity, item: &Item) -> Option<u64> {
    let at = reaches(world, item, 0.0)?;
    let first = darkens(world, sexton).is_none_or(|dark| at <= dark);
    first.then_some(at)
}

/// The next world time after the clock's now at which a worn graft starts to
/// fail or seizes, or they all go dark: where a skip stops for [`keep`].
/// `None` with none ahead.
#[must_use]
pub fn next(world: &World, sexton: Entity) -> Option<u64> {
    let now = world.get_resource::<SimClock>()?.now();
    let rule = &parish::data(world)?.grafts;
    let bag = world.get::<Inventory>(sexton)?;
    let worn: Vec<&Item> = bag.slots().filter_map(|(_, slot)| slot.item()).collect();
    if worn.is_empty() {
        return None;
    }
    let wears = worn
        .iter()
        .flat_map(|item| [rule.failing, 0.0].map(|to| reaches(world, item, to)));
    wears
        .flatten()
        .chain(darkens(world, sexton))
        .filter(|&at| at > now)
        .min()
}
