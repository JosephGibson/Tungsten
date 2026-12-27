//! The simulation domain (redo 8.9's first part): world time counted in
//! steps, a calendar, and one span engine that advances every simulated
//! value by a closed form between its holder's events, so live play, a
//! speed and a skip compute the same values. An opt-in [`SimPlugins::set`]
//! beside the kit's [`KitPlugins::set`](crate::KitPlugins::set); a World
//! without it runs nothing of it, and the set's code that calls into it
//! ([`settle`], [`add_delta`]) finds no holder. A skip and an area's
//! catch-up run minded holders in abstract mode (redo 8.9's second part,
//! §2.9): activities chosen on a five-minute grid, nothing moving until
//! they leave it.

use serde::Deserialize;
use tungsten_core::save::{RefCodec, RefReader, RefWriter};
use tungsten_core::{
    MissingAsset, Plugin, PluginSet, SaveOptions, Schedule, SpawnContext, World, system,
};

use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, RPG, SIM as SIM_GENRE, TOP_DOWN,
    describe,
};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::stats::STATS_APPLY;

pub(crate) mod activity;
pub(crate) mod body;
pub(crate) mod clock;
pub(crate) mod construction;
pub(crate) mod explain;
pub(crate) mod hauling;
pub(crate) mod outputs;
pub(crate) mod pass;
pub(crate) mod population;
pub(crate) mod residents;
mod run;
pub(crate) mod skip;
pub(crate) mod spaces;
pub(crate) mod storyteller;
pub(crate) mod tiers;
pub(crate) mod weather;

pub use crate::foundation::spans::SimState;
pub use body::{Body, BodyPlan, BodyPlugin, HitSite};
pub use clock::{Calendar, CalendarTime, PhaseBegan, SIM_CLOCK, SimClock};
pub use construction::{Blueprint, CONSTRUCTION, ConstructionPlugin};
pub use explain::{
    BandAhead, InputRecord, RateRecord, SkipEvent, SkipRecord, WatchedHolder, explain_rate,
    explain_skip,
};
pub use hauling::{HAULING, Hauling, HaulingPlugin, Priority, Stockpile, set_priority};
pub use pass::{
    BandCrossed, CrossedBand, CrossingLine, SIM_PASS, add_delta, changed, settle, settle_all,
};
pub use population::{Member, Population, PopulationEntry, PopulationPlugin};
pub use residents::{
    Belongs, DaySchedule, RESIDENTS_TICK, Resident, ResidentDecl, ResidentError, ResidentList,
    Residents, ResidentsPlugin, ScheduleBlock, belongs, block_at, catch_up, demote, promote,
};
pub use run::{begin_run, end_run};
pub use skip::{SkipError, SkipReason, Skipped, skip};
pub use spaces::{
    Contributes, SPACE_MEMBERSHIP, Space, SpaceEntered, SpaceExited, SpaceShape, SpacesPlugin,
    space_at, space_of,
};
pub use storyteller::{
    Firing, FiringRule, STORYTELLER, Storyteller, StorytellerEntry, StorytellerPlugin, on_firing,
    start_storyteller,
};
pub use tiers::{TIERS, Tier, TiersPlugin};
pub use weather::Weather;

/// The world's stat `name` at the sim clock's now (redo 8.9's world):
/// `temperature`, the season's mean and its swing on its day curve at the
/// whole hour; `light`, 1 inside the season's daylight and 0 outside;
/// `wind`, the weather period's; any other, 0; each then moved by the
/// lines the period's weather state holds on it. It steps at each world
/// hour and weather period, and is what a holder outdoors reads through
/// `from: { "space": .. }` and what the condition form `world` tests.
/// `None` without a [`SimClock`], before its first step and where the
/// calendar in use gives no world ([`Calendar::has_world`]).
///
/// ```
/// use tungsten_core::World;
/// use tungsten_kit::sim::{world_stat, world_tags};
///
/// let world = World::new();
/// assert_eq!(world_stat(&world, "temperature"), None, "no clock, no world");
/// assert_eq!(world_tags(&world), [None; 3]);
/// ```
#[must_use]
pub fn world_stat(world: &World, name: &str) -> Option<f64> {
    let now = world.get_resource::<SimClock>()?.now();
    weather::world_stat(world, name, now)
}

/// The world's tags at the sim clock's now (redo 8.9's world), which join
/// every sim read's context: the hour's part, `time.day` or `time.night`
/// by the season's daylight; the season, `season.<name>`; and the weather,
/// `weather.<state>`; each `None` where the world gives none, and all
/// three without a [`SimClock`] or where the calendar in use gives no
/// world.
#[must_use]
pub fn world_tags(world: &World) -> [Option<&str>; 3] {
    match world.get_resource::<SimClock>() {
        Some(clock) => weather::world_tags(world, clock.now()),
        None => [None; 3],
    }
}

/// The scene component a holder carries, and its save's name.
const SIM: &str = "sim";

/// The restore hook that gives a loaded clock its calendar again and drops
/// the band crossings not yet sent.
const RESTORE_HOOK: &str = "kit.sim_clock";

/// After a restore: the loaded clock's calendar, and no crossing of the
/// World it replaced left to send.
fn on_restored(world: &mut World) {
    clock::reattach_calendar(world);
    pass::drop_crossings(world);
}

/// The reference key a saved holder's space goes under.
const SPACE_REF: &str = "space";

/// The pass's settings, a World resource [`SimPlugin`] inserts.
#[derive(Debug, Clone)]
pub(crate) struct SimSettings {
    /// The `calendar` entry the plugin names, if any.
    pub(crate) calendar: Option<String>,
    /// The most holders the pass takes a step.
    pub(crate) budget: usize,
    /// The steps a holder waits at most.
    pub(crate) horizon: u64,
    /// The resample grid's length, in world milliseconds.
    pub(crate) grid: u64,
}

/// Every sim plugin, as one set a game builds after the kit's
/// (`app.add_plugins(SimPlugins::set())`); `PluginSet::without` drops one.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Schedule, World};
/// use tungsten_kit::KitPlugins;
/// use tungsten_kit::sim::{SIM_CLOCK, SIM_PASS, SimPlugins};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// KitPlugins::set().build(&mut schedule, &mut world);
/// SimPlugins::set().build(&mut schedule, &mut world);
/// schedule.resolve().unwrap();
/// assert!(schedule.contains(SIM_CLOCK) && schedule.contains(SIM_PASS));
/// ```
#[derive(Debug, Clone, Copy)]
pub struct SimPlugins;

impl SimPlugins {
    /// The sim's plugins, in order: [`SimPlugin`], [`BodyPlugin`],
    /// [`SpacesPlugin`], [`ResidentsPlugin`], [`HaulingPlugin`],
    /// [`ConstructionPlugin`], [`StorytellerPlugin`], [`PopulationPlugin`]
    /// and [`TiersPlugin`].
    #[must_use]
    pub fn set() -> PluginSet {
        PluginSet::new()
            .with(SimPlugin::new())
            .with(BodyPlugin)
            .with(SpacesPlugin)
            .with(ResidentsPlugin::new())
            .with(HaulingPlugin)
            .with(ConstructionPlugin)
            .with(StorytellerPlugin)
            .with(PopulationPlugin)
            .with(TiersPlugin)
    }
}

/// The sim clock and the span pass (redo 8.9): registers [`SimClock`]
/// (saved as `sim_clock`), the `calendar` kind, the `sim` component
/// ([`SimState`], saved), and two systems leading the tick phase before
/// [`STATS_APPLY`]: [`SIM_CLOCK`], which advances world time by the step's
/// world milliseconds, and [`SIM_PASS`], which processes the holders due by
/// then, at most a budget of them a step (512 by default), the oldest due
/// first, and every holder due for longer than a horizon (64 steps) whatever
/// the budget. Deferral is exact: an event is processed at its own world
/// time from inputs that settled before they changed.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Plugin, Schedule, World};
/// use tungsten_kit::sim::{SimClock, SimPlugin};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// SimPlugin::new().with_budget(64).build(&mut schedule, &mut world);
/// assert_eq!(world.resource::<SimClock>().now(), 0);
/// ```
#[derive(Debug, Clone)]
pub struct SimPlugin {
    calendar: Option<String>,
    budget: usize,
    horizon: u64,
    grid: u64,
}

impl Default for SimPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl SimPlugin {
    /// The plugin on the `calendar` kind's only entry, a budget of 512
    /// holders a step and a horizon of 64 steps.
    #[must_use]
    pub fn new() -> Self {
        Self {
            calendar: None,
            budget: 512,
            horizon: 64,
            grid: 15 * 60_000,
        }
    }

    /// The plugin on the `calendar` entry `id`, when the kind has more than
    /// one.
    #[must_use]
    pub fn with_calendar(mut self, id: impl Into<String>) -> Self {
        self.calendar = Some(id.into());
        self
    }

    /// The plugin taking at most `holders` due holders a step, beside the
    /// ones due past the horizon.
    ///
    /// # Panics
    ///
    /// When `holders` is 0.
    #[must_use]
    #[track_caller]
    pub fn with_budget(mut self, holders: usize) -> Self {
        assert!(
            holders > 0,
            "SimPlugin::with_budget: at least one holder a step"
        );
        self.budget = holders;
        self
    }

    /// The plugin letting a due holder wait at most `steps` steps.
    #[must_use]
    pub fn with_horizon(mut self, steps: u64) -> Self {
        self.horizon = steps;
        self
    }

    /// The plugin resampling a holder whose inputs move every `minutes`
    /// world minutes, 15 by default, at the holder's phase.
    ///
    /// # Panics
    ///
    /// When `minutes` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_grid(mut self, minutes: f32) -> Self {
        assert!(
            minutes.is_finite() && minutes > 0.0,
            "SimPlugin::with_grid: the grid is finite and above 0 minutes (got {minutes})"
        );
        self.grid = (f64::from(minutes) * 60_000.0).round().max(1.0) as u64;
        self
    }
}

/// The `sim` component as a scene writes it.
#[derive(serde::Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SimDef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    phase: Option<f32>,
}

/// The `sim` component's check: a phase finite and at least 0.
fn check_sim(def: &SimDef) -> Result<(), MissingAsset> {
    match def.phase {
        Some(phase) if !(phase.is_finite() && phase >= 0.0) => Err(MissingAsset::new(
            "phase",
            "phase finite and at least 0",
            phase.to_string(),
        )),
        _ => Ok(()),
    }
}

/// The `sim` description's round trip, refusing what its load refuses.
fn round_trip_sim(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let def: SimDef = serde_json::from_value(value).map_err(|e| e.to_string())?;
    check_sim(&def).map_err(|e| format!("{}: {} (got {})", e.field, e.kind, e.id))?;
    serde_json::to_value(def).map_err(|e| e.to_string())
}

impl Plugin for SimPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.insert_resource(SimSettings {
            calendar: self.calendar.clone(),
            budget: self.budget,
            horizon: self.horizon,
            grid: self.grid,
        });
        if !world.has_resource::<SimClock>() {
            world.insert_resource(SimClock::new());
        }
        world.insert_resource(pass::SimRuntime::default());
        world.insert_resource(pass::SimTable::default());
        world.register_saved_resource::<SimClock>(clock::SIM_CLOCK_SAVE);
        // A holder's space by reference (redo 8.9).
        world.register_saved_with(
            SIM,
            SaveOptions::<SimState>::new().refs(RefCodec {
                save: |state, out: &mut RefWriter<'_>| {
                    if let Some(space) = state.space {
                        out.put(SPACE_REF, space);
                    }
                },
                load: |state, refs: &RefReader<'_>| {
                    state.space = refs.first(SPACE_REF);
                },
                keys: |state| {
                    state
                        .space
                        .map(|_| SPACE_REF.to_owned())
                        .into_iter()
                        .collect()
                },
            }),
        );
        crate::foundation::curve::register_curves(world);
        weather::register_weather(world);
        clock::register_calendar(world);
        tungsten_core::save::on_restore(world, RESTORE_HOOK, on_restored);
        world.register_event::<Skipped>();
        world.register_event::<PhaseBegan>();
        clock::register_hooks(world);
        world.register_component_with_assets(
            SIM,
            |def: &SimDef, _: &World| check_sim(def),
            |def: SimDef, _: &SpawnContext<'_>| {
                let state = SimState::new();
                let state = match def.phase {
                    Some(phase) if phase.is_finite() && phase >= 0.0 => state.with_phase(phase),
                    _ => state,
                };
                (state,)
            },
        );
        describe(
            world,
            ComponentDescription::new(
                SIM,
                "A simulated holder: its dynamic stats' spans, advanced by the sim's pass in world time.",
            )
            .field(
                FieldDescription::new(
                    "phase",
                    FieldType::F32 {
                        min: Bound::Inclusive(0.0),
                        max: Bound::Open,
                    },
                    "the world minutes into the resample grid its grid events fall at; its seed's when left out",
                )
                .default("null"),
            )
            .genre(TOP_DOWN)
            .genre(RPG)
            .genre(SIM_GENRE)
            .sample("{}")
            .roundtrip(round_trip_sim),
        );
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(SIM_CLOCK, clock::sim_clock))
                .before_if_present(STATS_APPLY),
        );
        let mut pass = pass::Pass::default();
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(SIM_PASS, move |world: &mut World| pass.run(world)))
                .after(SIM_CLOCK)
                .before_if_present(STATS_APPLY),
        );
    }
}

#[cfg(test)]
#[path = "../tests/sim_differential.rs"]
mod differential;

#[cfg(test)]
#[path = "../tests/sim_examples.rs"]
mod examples;
