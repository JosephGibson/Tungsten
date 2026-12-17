//! `sim`: §12's living area (redo 8.9's second part, §2.12), a row each of
//! seven modes. `characters` simulated characters stand on an open area
//! sized so about 400 stand inside `AiDetail`'s near band of the 1920x1080
//! view (the view and 160 px round it), three bands' worth at the least:
//! each a `sim` holder with needs (`food` and `rest`, and `wet`, which its
//! space's `rain` moves), a mind choosing among the adverts within its
//! search (about 30) by `available`, `schedule`, `benefit` and `distance`,
//! a top-down mover with a flowing navigator (no grid, so it walks
//! straight), a `Tier` whose near prefab holds only a kinematic body that
//! meets nothing, tags and a lean-view disc; the physics plugin runs for
//! the near bodies. `objects` smart objects, larders, cots, workshops and
//! seats in turn, give 1.5 adverts each; `spaces` rect spaces on a
//! jittered grid cover a fifth of the area, so about a fifth of the
//! characters stand indoors. `rows` population rows of the character
//! prefab wait in 50 unloaded areas, each generated; the first `touched`
//! hold the state a template row took from a real demotion at the first
//! frame after the clock starts. The calendar runs 60 world seconds a game
//! second through four seasons of 15 days, with daylight and a weather of
//! six states and 6-hour periods. Modes: `live` at speed 1 or 3; `front`,
//! a weather of one-minute periods turning clear and rain, so rain starts
//! over the outdoor characters every two world minutes; `sweep`, the
//! camera crossing the area at the near band's width in 2 s, turning at
//! its edges; `skip`, each frame `sim_skip`'s 8-hour skip from 22:00, then
//! `sim_skip_day`'s on to 22:00; `catchup`, no town: each frame
//! `sim_catchup` loads the room `bench_village`, `area_rows` rows of
//! §10.5's villagers and a granary whose meals they draw, 72 world hours
//! after its unload, then `sim_catchup_reset` restores the meals, unloads
//! it and skips the clock 72 hours on; `save`, each frame `sim_save`
//! captures the World and serializes it; `work` (8.11), the town at speed
//! 1 with jobs: a tenth of `objects` build sites (8 at the least), a log
//! and a blueprint needing it, and a twentieth yards (8 at the least), two
//! stones and a stockpile of one cell, each by one of the first
//! characters, whose haul jobs it raises, and a storyteller checking every
//! 36 world seconds. `sim_work` keeps the jobs coming: a stored stone
//! moved out of its cell, which the hauling system clears, and a framed
//! blueprint set again with a new log; every 20 steps a carrier faints for
//! a step, so `hauling_lay` lays its cargo.
//! The kit's plugins run in the app's schedule; the data is staged at
//! startup, after manifest composition, from files in the OS's temp folder.

use std::fmt::Write as _;
use std::path::Path;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::core::physics::{PhysicsPlugin, RigidBody};
use tungsten::core::save::{self, capture_world, enter_area};
use tungsten::core::{
    CameraState, CommandBuffer, Entity, Pcg32, Position, PrefabData, PrefabRegistry, Room,
    RoomRegistry, Stage, StagedLoad, Time, Transform, World, splitmix64, system,
};
use tungsten::kit::sim::{
    Blueprint, Hauling, Member, Population, Priority, SimClock, SimPlugins, SimState, Space,
    SpaceShape, Stockpile, Storyteller, TIERS, Tier, set_priority, skip, start_storyteller,
};
use tungsten::kit::{
    AiDetail, CountersPlugin, CuesPlugin, EffectsPlugin, GroundItem, Health, InteractPlugin,
    ItemsPlugin, Mind, MindCounts, MindPlugin, NavPlugin, Phase, PickupPlugin, SmartObjectsPlugin,
    Stats, StatsPlugin, TagFilter, Tags, TagsPlugin, TopDownMoverPlugin, kill,
};
use tungsten::{App, WindowSize};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen::{self, TextureSink};
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "sim",
    workload_version: 1,
    warmup: WARMUP,
    gpu_timing: false,
    knobs: KNOBS,
    presets: PRESETS,
    row,
    validate,
    derived,
    engine_config: knobs::keep_engine_config,
    configure,
};

const MODES: &[&str] = &["live", "front", "sweep", "skip", "catchup", "save", "work"];

const KNOBS: &[Knob] = &[
    Knob::int("characters", 5_000, 1, 20_000)
        .scaled()
        .note("Simulated characters on the area, about 400 near on bodies and the rest far"),
    Knob::int("objects", 2_500, 4, 10_000)
        .scaled()
        .note("Smart objects, larders, cots, workshops and seats in turn: 1.5 adverts each"),
    Knob::int("spaces", 600, 0, 5_000)
        .scaled()
        .note("Rect spaces on a jittered grid, a fifth of the area indoors"),
    Knob::int("rows", 100_000, 0, 1_000_000)
        .scaled()
        .note("Unloaded population rows of the character prefab, in 50 areas"),
    Knob::int("touched", 0, 0, 100_000).note(
        "Rows holding a demoted character's state, the first of the table; at most `rows`",
    ),
    Knob::int("area_rows", 500, 1, 1_000)
        .note("Rows of the area `catchup` loads each frame, 72 world hours after its unload"),
    Knob::int("speed", 1, 1, 3).note("World speed: 1, or 3 with `live`"),
    Knob::choice("mode", "live", MODES).note(
        "live, front (rain every two world minutes), sweep (the view crossing), skip, catchup, save or work (hauls, build sites and a storyteller)",
    ),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[
            ("characters", Value::Int(120)),
            ("objects", Value::Int(60)),
            ("spaces", Value::Int(12)),
            ("rows", Value::Int(2_000)),
            ("touched", Value::Int(100)),
            ("area_rows", Value::Int(16)),
        ],
    },
    Preset {
        name: "default",
        set: &[],
    },
    Preset {
        name: "fast",
        set: &[("speed", Value::Int(3))],
    },
    Preset {
        name: "front",
        set: &[("mode", Value::Choice("front"))],
    },
    Preset {
        name: "sweep",
        set: &[("mode", Value::Choice("sweep"))],
    },
    Preset {
        name: "skip",
        set: &[("mode", Value::Choice("skip"))],
    },
    Preset {
        name: "catchup",
        set: &[("mode", Value::Choice("catchup"))],
    },
    Preset {
        name: "save",
        set: &[
            ("mode", Value::Choice("save")),
            ("rows", Value::Int(20_000)),
            ("touched", Value::Int(20_000)),
        ],
    },
    Preset {
        name: "work",
        set: &[("mode", Value::Choice("work"))],
    },
];

/// Frames before a run's window: the near bodies and the first choices
/// settled at `min`.
const WARMUP: u32 = 120;

/// The town's save area, its unloaded areas and the rooms the bench loads.
const AREA: &str = "bench_town";
const AREAS: usize = 50;
const VILLAGE: &str = "bench_village";
const TEMPLATE: &str = "bench_template";
/// Where the rooms spawn: far off the town, its spaces and the view.
const ROOMS_AT: Vec2 = Vec2::new(-40_000.0, -40_000.0);

/// The characters the near band holds, the least bands' worth of area and
/// the adverts a mind's search holds.
const NEAR_TARGET: f32 = 400.0;
const LEAST_BANDS: f32 = 3.0;
const CANDIDATES: f32 = 30.0;
/// A space's side as a share of its grid cell's: a fifth of its area.
const SPACE_SIDE: f32 = 0.447;
/// Seconds the sweep takes to cross the near band's width.
const SWEEP_S: f32 = 2.0;

/// World milliseconds an hour; the hour each mode starts at; the night's
/// skip, its start and its hours; the catch-up's hours away.
pub(crate) const HOUR_MS: u64 = 3_600_000;
const START_HOUR: f64 = 10.0;
pub(crate) const SKIP_FROM_HOUR: u64 = 22;
pub(crate) const SKIP_HOURS: u64 = 8;
const AWAY_HOURS: u64 = 72;

/// The weathers' periods in world hours: §12's six hours, the front's
/// minute.
const WEATHER_PERIOD_H: f64 = 6.0;
const FRONT_PERIOD_H: f64 = 1.0 / 60.0;

/// Prefabs.
const CHARACTER: &str = "bench_character";
const CHARACTER_NEAR: &str = "bench_character_near";
const LARDER: &str = "bench_larder";
const COT: &str = "bench_cot";
const WORKSHOP: &str = "bench_workshop";
const SEAT: &str = "bench_seat";
const VILLAGER: &str = "bench_villager";
const GRANARY: &str = "bench_granary";
const COTS: &str = "bench_cots";
const MILL: &str = "bench_mill";
/// The object kinds in turn, their colours and their adverts.
const KINDS: [(&str, [u8; 4], usize); 4] = [
    (LARDER, [200, 150, 80, 255], 2),
    (COT, [120, 140, 210, 255], 1),
    (WORKSHOP, [160, 110, 90, 255], 2),
    (SEAT, [110, 180, 120, 255], 1),
];
/// Data entries.
const NEEDS: &str = "bench_needs";
const CALENDAR: &str = "bench_calendar";
const WEATHER: &str = "bench_weather";
const RAIN: &str = "rain";
const MIND: &str = "bench_mind";
const VILLAGE_MIND: &str = "bench_village_mind";
const TOWN_DAY: &str = "bench_day";
const VILLAGE_DAY: &str = "bench_village_day";
const USE: &str = "bench_use";
const STAY: &str = "bench_stay";
const EATING: &str = "bench_eating";
const SLEEPING: &str = "bench_sleeping";
const WORKING: &str = "bench_working";
const SITTING: &str = "bench_sitting";
/// The granary's stock and the meals it holds a row (§10.5's 300 for 40).
const MEALS: &str = "meals";
const MEALS_PER_ROW: f32 = 7.5;
/// Places an advert holds at most.
const PLACES: usize = 64;
/// Food lost a world hour (§10.5's 1.6 a day).
const FALL: f64 = 1.6 / 24.0;

/// Tags the bench declares.
const CHARACTER_TAG: &str = "bench.character";
const VILLAGER_TAG: &str = "bench.villager";
const INDOOR: &str = "space.indoor";
const FOOD: &str = "advert.food";
const REST: &str = "advert.rest";
const HUNGRY: &str = "need.food.hungry";
const TIRED: &str = "need.rest.tired";
const SOAKED: &str = "status.soaked";
const TAGS: [&str; 16] = [
    CHARACTER_TAG,
    VILLAGER_TAG,
    INDOOR,
    FOOD,
    REST,
    HUNGRY,
    TIRED,
    SOAKED,
    "activity.sleep",
    "activity.work",
    "activity.leisure",
    "activity.eat",
    "status.eating",
    "status.sleeping",
    "status.working",
    "status.sitting",
];

/// The seed's salt for the town's draws.
const TOWN_SALT: u64 = 0x7369_6d5f_746f_776e;

/// `work`'s items, each its base's ID and its ground prefab's, its
/// blueprint, the haul's behaviour, the storyteller and its cue's counter.
const LOG: &str = "bench_log";
const STONE: &str = "bench_stone";
const BLUEPRINT: &str = "bench_blueprint";
const HAUL: &str = "bench_haul";
const STORY: &str = "bench_story";
const STORIES: &str = "bench_stories";
/// `work`'s tags: its items', its jobs', and the two the kit grants.
const ITEM_LOG: &str = "item.log";
const ITEM_STONE: &str = "item.stone";
const JOB_HAUL: &str = "job.haul";
const STORED: &str = "hauling.stored";
const FRAMED: &str = "construction.frame";
/// The blueprint's tile, on a layer no map holds: a framed blueprint is
/// set again before any build.
const BUILT_LAYER: &str = "built";
/// The kit's react system that lays the cargo of a holder leaving play.
const HAULING_LAY: &str = "hauling_lay";
/// `work`'s systems: the jobs kept coming, a frame's, and a carrier's
/// faint and rise around `hauling_lay`, a step's.
const SIM_WORK: &str = "sim_work";
const SIM_WORK_FAINT: &str = "sim_work_faint";
const SIM_WORK_RISE: &str = "sim_work_rise";
/// Steps between two faints.
const FAINT_EVERY: u64 = 20;
/// A yard's cell east of its stones, and a stored stone's way back west.
const YARD_GAP: f32 = 16.0;
const CELL: f32 = 32.0;
/// The seed's salt for the storyteller's draws.
const STORY_SALT: u64 = 0x7369_6d5f_7374_6f72;

/// The bench's systems: the frame's start, the sweep, the operations and
/// the swaps' tally, a step after the tiers'.
const SIM_FRAME: &str = "sim_frame";
const SIM_SWEEP: &str = "sim_sweep";
pub(crate) const SIM_SKIP: &str = "sim_skip";
const SIM_SKIP_DAY: &str = "sim_skip_day";
pub(crate) const SIM_CATCHUP: &str = "sim_catchup";
const SIM_CATCHUP_RESET: &str = "sim_catchup_reset";
pub(crate) const SIM_SAVE: &str = "sim_save";
const SIM_SWAPS: &str = "sim_swaps";

/// What a run measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Live,
    Front,
    Sweep,
    Skip,
    Catchup,
    Save,
    Work,
}

impl Mode {
    fn of(cfg: &BenchConfig) -> Self {
        match cfg.choice("mode") {
            "front" => Self::Front,
            "sweep" => Self::Sweep,
            "skip" => Self::Skip,
            "catchup" => Self::Catchup,
            "save" => Self::Save,
            "work" => Self::Work,
            _ => Self::Live,
        }
    }
}

fn row(cfg: &BenchConfig) -> &'static str {
    match Mode::of(cfg) {
        Mode::Live if cfg.int("speed") == 3 => "sim-fast",
        Mode::Live => "sim",
        Mode::Front => "sim-front",
        Mode::Sweep => "sim-sweep",
        Mode::Skip => "sim-skip",
        Mode::Catchup => "sim-catchup",
        Mode::Save => "sim-save",
        Mode::Work => "sim-work",
    }
}

/// Refuses a combination no row measures: a speed other than 1 or 3, or
/// 3 outside `live`.
fn validate(cfg: &BenchConfig) -> anyhow::Result<()> {
    let speed = cfg.int("speed");
    if speed != 1 && speed != 3 {
        anyhow::bail!("sim: knob 'speed' must be 1 or 3, got {speed}; no row measures it");
    }
    if speed == 3 && Mode::of(cfg) != Mode::Live {
        anyhow::bail!(
            "sim: speed 3 runs with mode 'live' alone (row sim-fast), not '{}'",
            cfg.choice("mode")
        );
    }
    Ok(())
}

/// A run's knobs, as the startup hook and the systems read them.
#[derive(Debug, Clone, Copy)]
struct Params {
    mode: Mode,
    characters: usize,
    objects: usize,
    spaces: usize,
    rows: usize,
    touched: usize,
    area_rows: usize,
    seed: u64,
}

impl Params {
    fn of(cfg: &BenchConfig) -> Self {
        let count = |name: &str| usize::try_from(cfg.int(name)).unwrap_or(0);
        let rows = count("rows");
        Self {
            mode: Mode::of(cfg),
            characters: count("characters"),
            objects: count("objects"),
            spaces: count("spaces"),
            rows,
            touched: count("touched").min(rows),
            area_rows: count("area_rows"),
            seed: cfg.seed(),
        }
    }

    /// Whether the town stands: every mode but `catchup`.
    fn town(self) -> bool {
        self.mode != Mode::Catchup
    }

    /// The area's size in px: the near band scaled so [`NEAR_TARGET`]
    /// characters stand in it, [`LEAST_BANDS`] bands at the least.
    fn area(self) -> Vec2 {
        let bands = (self.characters as f32 / NEAR_TARGET).max(LEAST_BANDS);
        near_band() * bands.sqrt()
    }

    fn adverts(self) -> usize {
        (0..self.objects).map(|i| KINDS[i % KINDS.len()].2).sum()
    }

    /// A mind's search in px: the radius that holds [`CANDIDATES`] adverts
    /// at the area's density.
    fn search(self) -> f32 {
        let size = self.area();
        let density = self.adverts().max(1) as f32 / (size.x * size.y);
        (CANDIDATES / (std::f32::consts::PI * density))
            .sqrt()
            .clamp(64.0, 4_000.0)
    }

    fn start_hour(self) -> f64 {
        match self.mode {
            Mode::Skip => SKIP_FROM_HOUR as f64,
            Mode::Front => front_start_s() / 3_600.0,
            _ => START_HOUR,
        }
    }

    /// The village granary's meals, restored at each unload.
    fn meals(self) -> f32 {
        MEALS_PER_ROW * self.area_rows as f32
    }

    /// The village's adverts of each kind: [`PLACES`] places each.
    fn sets(self) -> usize {
        self.area_rows.div_ceil(PLACES).max(1)
    }

    /// `work`'s build sites and yards: a tenth and a twentieth of the
    /// objects, eight each at the least, a character each at the most;
    /// none in another mode.
    fn work_sites(self) -> (usize, usize) {
        if self.mode != Mode::Work {
            return (0, 0);
        }
        let sites = (self.objects / 10).max(8).min(self.characters);
        let yards = (self.objects / 20).max(8).min(self.characters - sites);
        (sites, yards)
    }
}

/// `work`'s build sites and yards at `cfg`: none in another mode.
#[cfg(test)]
pub(crate) fn work_sites(cfg: &BenchConfig) -> (u64, u64) {
    let (sites, yards) = Params::of(cfg).work_sites();
    (sites as u64, yards as u64)
}

/// `AiDetail`'s near band round the 1920x1080 view.
fn near_band() -> Vec2 {
    VIEWPORT + Vec2::splat(2.0 * AiDetail::new().near())
}

/// The front's start in world seconds: 10:00 moved on so a rain period
/// begins 30 frames into the window after [`WARMUP`] frames at 1x, a step
/// a world second; rain holds the odd minutes.
fn front_start_s() -> f64 {
    let lead = f64::from(WARMUP) + 30.0;
    let mut minute = ((START_HOUR * 3_600.0 + lead) / 60.0).ceil() as u64;
    if minute.is_multiple_of(2) {
        minute += 1;
    }
    minute as f64 * 60.0 - lead
}

fn derived(cfg: &BenchConfig) -> Json {
    let params = Params::of(cfg);
    let size = params.area();
    let band = near_band();
    let period = if params.mode == Mode::Front {
        FRONT_PERIOD_H
    } else {
        WEATHER_PERIOD_H
    };
    let mut derived = json!({
        "area": [size.x.round(), size.y.round()],
        "near_band": [band.x, band.y],
        "adverts": params.adverts(),
        "search": params.search().round(),
        "areas": AREAS,
        "touched_rows": params.touched,
        "start_hour": params.start_hour(),
        "weather_period_hours": period,
        "town": params.town(),
    });
    if params.mode == Mode::Work {
        let (sites, yards) = params.work_sites();
        derived["build_sites"] = json!(sites);
        derived["yards"] = json!(yards);
    }
    derived
}

/// The `bench:` counters: the characters live, the rows, the near on
/// bodies, the frame's swaps, the holders the pass left due, the frame's
/// choices, the rows the frame's catch-up promoted and the frame's save
/// bytes; with `work`, the carriers and the frame's stones stored and
/// cleared, blueprints framed, cargoes laid and the storyteller's checks.
/// The swaps each way and their most in a step serve the guard.
#[derive(Debug, Default)]
pub(crate) struct SimCounts {
    pub(crate) promotions: u64,
    pub(crate) demotions: u64,
    pub(crate) most_promoted: u64,
    pub(crate) most_demoted: u64,
    pub(crate) promoted: u64,
    pub(crate) bytes: u64,
    /// `work`'s: stones a haul stored, stones moved out of their cell that
    /// the hauling system cleared since, blueprints framed, and the
    /// fainted carriers whose cargo `hauling_lay` laid.
    pub(crate) stored: u64,
    pub(crate) cleared: u64,
    pub(crate) framed: u64,
    pub(crate) laid: u64,
    /// `MindCounts::choices` at the frame's start.
    choices_from: u64,
    /// The storyteller's checks at the frame's start.
    checks_from: u64,
}

impl FrameCounters for SimCounts {
    fn write(&self, world: &World, line: &mut String) {
        let choices = choices(world).saturating_sub(self.choices_from);
        let _ = write!(
            line,
            " characters={} rows={} near={} swaps={} deferred={} choices={choices} promoted={} bytes={}",
            characters(world),
            rows(world),
            near(world),
            self.promotions + self.demotions,
            deferred(world),
            self.promoted,
            self.bytes
        );
        if world.has_resource::<SimWork>() {
            let _ = write!(
                line,
                " carrying={} stored={} cleared={} framed={} laid={} checks={}",
                carrying(world),
                self.stored,
                self.cleared,
                self.framed,
                self.laid,
                checks(world).saturating_sub(self.checks_from)
            );
        }
    }

    fn reset(&mut self) {
        *self = Self::default();
    }
}

/// The characters live: the holders of a sim state and a mind.
pub(crate) fn characters(world: &World) -> u64 {
    world.query::<(&SimState, &Mind)>().count() as u64
}

/// The population table's rows.
pub(crate) fn rows(world: &World) -> u64 {
    world
        .get_resource::<Population>()
        .map_or(0, |table| table.len() as u64)
}

/// The characters near: a tier's holders on bodies.
pub(crate) fn near(world: &World) -> u64 {
    world.query::<(&Tier, &RigidBody)>().count() as u64
}

/// World time now, once the clock has started.
pub(crate) fn world_now(world: &World) -> Option<u64> {
    world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .map(SimClock::now)
}

/// The holders due by now at the frame's end: the pass's budget leftovers
/// and the holders the step's later phases marked after it.
fn deferred(world: &World) -> u64 {
    let Some(now) = world_now(world) else {
        return 0;
    };
    world
        .query::<&SimState>()
        .filter(|state| state.due().is_some_and(|due| due <= now))
        .count() as u64
}

fn choices(world: &World) -> u64 {
    world
        .get_resource::<MindCounts>()
        .map_or(0, MindCounts::choices)
}

/// The holders carrying a haul's cargo.
pub(crate) fn carrying(world: &World) -> u64 {
    world.query::<&Hauling>().count() as u64
}

/// The storyteller's checks so far; 0 with none.
pub(crate) fn checks(world: &World) -> u64 {
    world
        .get_resource::<Storyteller>()
        .map_or(0, Storyteller::checks)
}

/// Whether the front's weather holds rain now, by the periods the clock's
/// saved form keeps and the weather's states; `None` before the clock
/// starts.
#[cfg(test)]
pub(crate) fn raining(world: &World) -> Option<bool> {
    let now = world_now(world)?;
    let weather = world
        .get_resource::<tungsten::core::DataRegistry>()?
        .get::<tungsten::kit::sim::Weather>(WEATHER)?;
    let rain = weather.states().position(|state| state == RAIN)?;
    let period = (f64::from(weather.period()) * HOUR_MS as f64).round() as u64;
    let form = serde_json::to_value(world.get_resource::<SimClock>()?).ok()?;
    let drawn = form
        .get("weather")?
        .get(usize::try_from(now / period).ok()?)?
        .as_u64()?;
    Some(drawn == rain as u64)
}

/// The run's state: its knobs, whether the touched rows wait for the
/// clock, the sweep's heading, the last night's skip (its start and the
/// time it reached), the meals the last catch-up drew and whether the
/// village stands loaded.
#[derive(Debug)]
pub(crate) struct SimRun {
    params: Params,
    touch: bool,
    heading: f32,
    pub(crate) night: Option<(u64, u64)>,
    pub(crate) drawn: f32,
    loaded: bool,
}

impl SimRun {
    fn new(params: Params) -> Self {
        Self {
            params,
            touch: params.touched > 0,
            heading: 1.0,
            night: None,
            drawn: 0.0,
            loaded: false,
        }
    }
}

/// A town character's body at the last swap tally.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Bodied(bool);

/// An object a bench room spawned.
#[derive(Debug, Default, Clone, Copy)]
struct RoomPart;

/// `count` adverts made by `advert` from their IDs, `<stem>_<n>`.
fn adverts(count: usize, stem: &str, advert: impl Fn(String) -> Json) -> Json {
    Json::Array((0..count).map(|n| advert(format!("{stem}_{n}"))).collect())
}

/// The weight lines: food tripled while hungry, rest while tired, and an
/// indoor advert doubled while soaked.
fn weight() -> Json {
    json!({ "base": 1, "lines": [
        { "modifier": { "mul": 3 }, "with": { "all": [FOOD] }, "while": { "all": [HUNGRY] } },
        { "modifier": { "mul": 3 }, "with": { "all": [REST] }, "while": { "all": [TIRED] } },
        { "modifier": { "mul": 2 }, "with": { "all": [INDOOR] }, "while": { "all": [SOAKED] } }
    ] })
}

/// The prefabs, after manifest composition, which replaces the registry:
/// the character and its near parts, the town's four objects, and the
/// village's villager, granary, cots and mill, an advert of 64 places a
/// set of rows.
fn insert_prefabs(world: &mut World, params: Params) {
    let prefab = |value: Json| -> PrefabData {
        serde_json::from_value(value).expect("the sim bench's prefab")
    };
    let sets = params.sets();
    let entries = [
        (
            CHARACTER,
            json!({ "tag": CHARACTER, "components": {
                "top_down_mover": { "speed": 64 },
                "navigator": { "goals": [{ "point": [0, 0] }], "on": false, "mode": "flow" },
                "tier": { "near": CHARACTER_NEAR },
                "stats": { "food": 0.7, "food_rate": -FALL, "malnutrition": 0, "malnutrition_rate": 0,
                           "rest": 0.8, "rest_rate": -0.04, "wet": 0, "wet_rate": 0, "weight": weight() },
                "tags": [CHARACTER_TAG],
                "mind": { "mind": MIND, "schedule": TOWN_DAY },
                "sim": {}
            } }),
        ),
        (
            CHARACTER_NEAR,
            json!({ "components": { "rigid_body": {
                "kind": "kinematic", "shape": { "kind": "circle", "radius": 5 },
                "layers": [1], "mask": []
            } } }),
        ),
        (
            LARDER,
            json!({ "tag": LARDER, "components": {
                "stats": { MEALS: 100_000 },
                "smart_object": { "adverts": [
                    { "id": "eat", "tags": [FOOD], "satisfies": { "food": 0.45 }, "behaviour": USE,
                      "capacity": 4, "hours": 0.5, "using": EATING, "stock": { "stat": MEALS }, "spot": [0, 10] },
                    { "id": "snack", "tags": [FOOD, "activity.leisure"], "satisfies": { "food": 0.15 },
                      "behaviour": USE, "capacity": 2, "hours": 0.2, "using": EATING,
                      "stock": { "stat": MEALS, "per": 0.25 }, "spot": [0, -10] }
                ] }
            } }),
        ),
        (
            COT,
            json!({ "tag": COT, "components": { "smart_object": { "adverts": [
                { "id": "sleep", "tags": ["activity.sleep", REST], "satisfies": { "rest": 0.9 },
                  "behaviour": USE, "capacity": 2, "hours": 8, "using": SLEEPING, "spot": [0, 6] }
            ] } } }),
        ),
        (
            WORKSHOP,
            json!({ "tag": WORKSHOP, "components": { "smart_object": { "adverts": [
                { "id": "work", "tags": ["activity.work"], "behaviour": USE, "capacity": 4,
                  "hours": 2, "using": WORKING, "spot": [0, 8] },
                { "id": "tidy", "tags": ["activity.work"], "behaviour": USE, "capacity": 1,
                  "hours": 0.5, "using": WORKING, "spot": [8, 0] }
            ] } } }),
        ),
        (
            SEAT,
            json!({ "tag": SEAT, "components": { "smart_object": { "adverts": [
                { "id": "sit", "tags": ["activity.leisure", REST], "satisfies": { "rest": 0.2 },
                  "behaviour": USE, "capacity": 2, "hours": 0.5, "using": SITTING, "spot": [0, 4] }
            ] } } }),
        ),
        (
            VILLAGER,
            json!({ "tag": VILLAGER, "components": {
                "stats": { "food": 0.7, "food_rate": -FALL, "malnutrition": 0, "malnutrition_rate": 0,
                           "rest": 0.8, "rest_rate": -0.04, "weight": weight() },
                "tags": [VILLAGER_TAG],
                "mind": { "mind": VILLAGE_MIND, "schedule": VILLAGE_DAY },
                "sim": {}
            } }),
        ),
        (
            GRANARY,
            json!({ "tag": GRANARY, "components": {
                "stats": { MEALS: params.meals() },
                "smart_object": { "adverts": adverts(sets, "eat", |id| json!({
                    "id": id, "tags": ["activity.eat", FOOD], "satisfies": { "food": 0.45 },
                    "behaviour": STAY, "capacity": PLACES, "hours": 0.5, "using": EATING,
                    "stock": { "stat": MEALS }, "spot": [0, 16]
                })) }
            } }),
        ),
        (
            COTS,
            json!({ "tag": COTS, "components": { "smart_object": { "adverts": adverts(sets, "sleep", |id| json!({
                "id": id, "tags": ["activity.sleep", REST], "behaviour": STAY, "capacity": PLACES,
                "hours": 8, "using": SLEEPING, "spot": [0, 12]
            })) } } }),
        ),
        (
            MILL,
            json!({ "tag": MILL, "components": { "smart_object": { "adverts": adverts(sets, "work", |id| json!({
                "id": id, "tags": ["activity.work"], "behaviour": STAY, "capacity": PLACES,
                "hours": 8, "spot": [0, 8]
            })) } } }),
        ),
    ];
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let prefabs = world.resource_mut::<PrefabRegistry>();
    for (id, value) in entries {
        prefabs.insert(id.to_owned(), prefab(value));
    }
    if params.mode == Mode::Work {
        for (id, value) in work_prefabs() {
            prefabs.insert(id.to_owned(), prefab(value));
        }
    }
}

/// `work`'s prefabs: the log and the stone, ground items whose haul job
/// waits while they lie stored, and the blueprint needing a log.
fn work_prefabs() -> [(&'static str, Json); 3] {
    let item = |id: &str| {
        json!({ "tag": id, "components": {
            "pickup": { "shape": { "circle": 6 } },
            "ground_item": { "item": id, "label": false },
            "smart_object": { "adverts": [{
                "id": "haul", "tags": [JOB_HAUL], "behaviour": HAUL,
                "when": { "tags": { "none": [STORED] } }
            }] }
        } })
    };
    [
        (LOG, item(LOG)),
        (STONE, item(STONE)),
        (
            BLUEPRINT,
            json!({ "tag": BLUEPRINT, "components": { "blueprint": {
                "tile": { "layer": BUILT_LAYER, "tile": r#gen::RECT },
                "needs": [{ "tags": { "all": [ITEM_LOG] }, "count": 1 }]
            } } }),
        ),
    ]
}

/// The rooms, after manifest composition, which replaces them: the
/// village (its granary, cots and mill, and the places the schedules name)
/// and the template's room of one place.
fn insert_rooms(world: &mut World) {
    let village = json!({ "version": 1, "cell": [16, 16], "size": [64, 16],
        "objects": [
            { "id": "the_granary", "prefab": GRANARY, "at": [4, 4] },
            { "id": "the_cots", "prefab": COTS, "at": [20, 4] },
            { "id": "the_mill", "prefab": MILL, "at": [36, 4] }
        ],
        "places": [
            { "id": "granary", "point": [4, 6] },
            { "id": "cots", "point": [20, 6] },
            { "id": "mill", "point": [36, 6] },
            { "id": "square", "point": [52, 8] }
        ] });
    let template = json!({ "version": 1, "cell": [16, 16], "size": [8, 8], "objects": [],
        "places": [{ "id": "home", "point": [4, 4] }] });
    world.insert_resource(RoomRegistry::new());
    for (id, value) in [(VILLAGE, village), (TEMPLATE, template)] {
        let room = Room::from_json(&value.to_string()).expect("the sim bench's room");
        world
            .insert_room(id, room)
            .expect("the sim bench's room compiles");
    }
}

/// The weather: §12's six states of 6-hour periods, or the front's clear
/// and rain in turn, a minute each.
fn weather(mode: Mode) -> Json {
    let rain = |amount: f64| json!([{ "stat": RAIN, "modifier": { "add": amount } }]);
    if mode == Mode::Front {
        return json!({ "period": FRONT_PERIOD_H, "start": "clear", "states": {
            "clear": { "next": { RAIN: 1 } },
            RAIN: { "lines": rain(1.0), "next": { "clear": 1 } }
        } });
    }
    json!({ "period": WEATHER_PERIOD_H, "start": "clear", "states": {
        "clear": { "next": { "clear": 3, "cloudy": 2, "fog": 1 } },
        "cloudy": { "next": { "clear": 2, "cloudy": 1, "drizzle": 2 } },
        "drizzle": { "lines": rain(0.3), "next": { "cloudy": 2, RAIN: 2, "clear": 1 } },
        RAIN: { "lines": rain(0.7), "wind": [2, 6], "next": { "drizzle": 2, "storm": 1, "cloudy": 1 } },
        "storm": { "lines": rain(1.0), "wind": [8, 16], "next": { RAIN: 2, "cloudy": 1 } },
        "fog": { "next": { "clear": 2, "cloudy": 1 } }
    } })
}

/// The data, in load-check order: the needs, the statuses, the
/// behaviours, the minds, the weather and the calendar, the two days and
/// the two populations.
fn data(params: Params) -> Vec<(&'static str, &'static str, Json)> {
    let status = |tag: &str, modifiers: Json| json!({ "intensity": { "max": 1, "rate": 0 }, "grant": [tag], "modifiers": modifiers });
    let season = |name: &str, mean: f64, daylight: [f64; 2]| json!({ "name": name, "days": 15, "mean": mean, "daylight": daylight, "weather": WEATHER });
    let search = params.search();
    // The calendar's seed is a JSON integer up to `i64::MAX`.
    let seed = params.seed & (i64::MAX as u64);
    let mut data = vec![
        (
            "stats",
            NEEDS,
            json!({
                "food": { "min": 0, "max": 1, "rate": "food_rate",
                          "urgency": [[0, 1], [0.3, 0.9], [0.6, 0.2], [1, 0]], "bands": [
                    { "below": 0.3, "gap": 0.05, "grant": [HUNGRY], "interrupt": "choose" },
                    { "below": 0.000_001, "gap": 0.01,
                      "lines": [{ "stat": "malnutrition_rate", "modifier": { "add": 0.02 } }] }
                ] },
                "food_rate": { "min": -5, "max": 5 },
                "malnutrition": { "min": 0, "max": 1, "rate": "malnutrition_rate" },
                "malnutrition_rate": { "min": -1, "max": 1 },
                "rest": { "min": 0, "max": 1, "rate": "rest_rate",
                          "urgency": [[0, 1], [0.3, 0.8], [0.7, 0.1], [1, 0]], "bands": [
                    { "below": 0.2, "gap": 0.05, "grant": [TIRED], "interrupt": "choose" }
                ] },
                "rest_rate": { "min": -5, "max": 5 },
                "wet": { "min": 0, "max": 1, "rate": "wet_rate", "bands": [
                    { "above": 0.6, "gap": 0.2, "grant": [SOAKED] }
                ] },
                "wet_rate": { "min": -100, "max": 100,
                              "from": { "space": RAIN, "curve": [[0, -40], [1, 90]] } },
                MEALS: { "min": 0, "max": 1_000_000 },
                "weight": { "min": 0, "max": 100 }
            }),
        ),
        (
            "effects",
            EATING,
            status(
                "status.eating",
                json!([{ "stat": "food_rate", "modifier": { "add": 0.9 } }]),
            ),
        ),
        (
            "effects",
            SLEEPING,
            status(
                "status.sleeping",
                json!([
                    { "stat": "rest_rate", "modifier": { "add": 0.15 } },
                    { "stat": "food_rate", "modifier": { "pct": -0.5 } }
                ]),
            ),
        ),
        (
            "effects",
            WORKING,
            status(
                "status.working",
                json!([{ "stat": "rest_rate", "modifier": { "add": -0.03 } }]),
            ),
        ),
        (
            "effects",
            SITTING,
            status(
                "status.sitting",
                json!([{ "stat": "rest_rate", "modifier": { "add": 0.1 } }]),
            ),
        ),
        (
            "behaviours",
            USE,
            json!({ "steps": [{ "go": "spot" }, { "use": {} }, { "wait": "hours" }] }),
        ),
        (
            "behaviours",
            STAY,
            json!({ "steps": [{ "use": {} }, { "wait": "hours" }] }),
        ),
        (
            "minds",
            MIND,
            json!({ "considerations": [
                { "input": "available" },
                { "input": "schedule" },
                { "input": "benefit", "curve": [[0, 0.2], [1, 1]] },
                { "input": "distance", "curve": [[0, 1], [search, 0.25]] }
            ], "search": search }),
        ),
        (
            "minds",
            VILLAGE_MIND,
            json!({ "considerations": [{ "input": "available" }, { "input": "schedule" }],
                    "search": 4_000 }),
        ),
        ("weather", WEATHER, weather(params.mode)),
        (
            "calendar",
            CALENDAR,
            json!({ "ratio": 60, "seed": seed,
                "start": { "season": 0, "day": 1, "hour": params.start_hour() },
                "seasons": [
                    season("thaw", 6.0, [7.0, 19.0]),
                    season("bloom", 15.0, [5.0, 21.0]),
                    season("harvest", 11.0, [6.0, 20.0]),
                    season("frost", -3.0, [8.0, 17.0])
                ] }),
        ),
        (
            "schedules",
            TOWN_DAY,
            json!({ "blocks": [
                { "from": 22, "to": 6, "at": "bench_village.cots", "activity": "sleep", "factor": 0.2 },
                { "from": 6, "to": 8, "at": "bench_village.granary", "activity": "any" },
                { "from": 8, "to": 12, "at": "bench_village.mill", "activity": "work", "factor": 0.4 },
                { "from": 12, "to": 13.5, "at": "bench_village.granary", "activity": "any" },
                { "from": 13.5, "to": 18, "at": "bench_village.mill", "activity": "work", "factor": 0.4 },
                { "from": 18, "to": 22, "at": "bench_village.square", "activity": "leisure", "factor": 0.5 }
            ] }),
        ),
        (
            "schedules",
            VILLAGE_DAY,
            json!({ "blocks": [
                { "from": 22, "to": 6, "at": "bench_village.cots", "activity": "sleep", "factor": 0.5 },
                { "from": 6, "to": 7, "at": "bench_village.mill", "activity": "work", "factor": 0.5 },
                { "from": 7, "to": 7.5, "at": "bench_village.granary", "activity": "eat", "factor": 0 },
                { "from": 7.5, "to": 12, "at": "bench_village.mill", "activity": "work", "factor": 0.5 },
                { "from": 12, "to": 12.5, "at": "bench_village.granary", "activity": "eat", "factor": 0 },
                { "from": 12.5, "to": 19, "at": "bench_village.mill", "activity": "work", "factor": 0.5 },
                { "from": 19, "to": 19.5, "at": "bench_village.granary", "activity": "eat", "factor": 0 },
                { "from": 19.5, "to": 22, "at": "bench_village.mill", "activity": "work", "factor": 0.5 }
            ] }),
        ),
        (
            "populations",
            VILLAGE,
            json!({ "area": VILLAGE, "groups": [{ "prefab": VILLAGER, "count": params.area_rows,
                    "home": "bench_village.cots", "schedule": VILLAGE_DAY }] }),
        ),
        (
            "populations",
            TEMPLATE,
            json!({ "area": TEMPLATE, "groups": [{ "prefab": CHARACTER, "count": 1,
                    "home": "bench_template.home", "schedule": TOWN_DAY }] }),
        ),
    ];
    if params.mode == Mode::Work {
        data.extend(work_data());
    }
    data
}

/// `work`'s data: its tags, the haul's behaviour, the two items' bases,
/// and a storyteller checking every 0.01 world hours, the least, whose
/// one event, free, counts a story.
fn work_data() -> [(&'static str, &'static str, Json); 6] {
    let base = |name: &str, tag: &str, ground: &str| json!({ "name": name, "icon": r#gen::RECT, "tags": [tag], "ground": ground });
    [
        (
            "tags",
            "bench_work",
            json!([ITEM_LOG, ITEM_STONE, JOB_HAUL]),
        ),
        (
            "behaviours",
            HAUL,
            json!({ "steps": [{ "go": "spot" }, { "pick_up": {} }, { "go": "drop" }, { "drop": {} }] }),
        ),
        ("item_bases", LOG, base("Log", ITEM_LOG, LOG)),
        ("item_bases", STONE, base("Stone", ITEM_STONE, STONE)),
        (
            "world_cues",
            STORY,
            json!([{ "counter": { "name": STORIES, "add": 1, "target": "game" } }]),
        ),
        (
            "storytellers",
            STORY,
            json!({ "every": 0.01, "points": { "per_day": 24 },
                    "events": [{ "id": "visit", "cost": 0, "cue": STORY }] }),
        ),
    ]
}

/// The data, written and staged.
fn load_data(world: &mut World, params: Params) -> anyhow::Result<()> {
    let dir = std::env::temp_dir().join(format!(
        "tungsten-bench-sim-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&dir)?;
    let staged = stage(world, &dir, data(params));
    let _ = std::fs::remove_dir_all(&dir);
    staged?
        .commit(world)
        .map_err(|error| anyhow::anyhow!("{error}"))
}

/// `files` written to `dir` and staged, each through its kind's load check.
fn stage<I>(world: &World, dir: &Path, files: I) -> anyhow::Result<StagedLoad>
where
    I: IntoIterator<Item = (&'static str, &'static str, Json)>,
{
    let mut staged = StagedLoad::new();
    for (kind, id, value) in files {
        let path = dir.join(format!("{kind}.{id}.json"));
        std::fs::write(&path, serde_json::to_string_pretty(&value)?)?;
        staged.add_data(world, kind, id, &path)?;
    }
    Ok(staged)
}

/// The startup hook's World part at `cfg`, for the counter guard, which
/// runs no renderer.
#[cfg(test)]
pub(crate) fn startup(world: &mut World, textures: &mut dyn TextureSink, cfg: &BenchConfig) {
    build(world, textures, Params::of(cfg));
}

/// The World at `params`: the view's textures, the prefabs, the rooms and
/// the data; the town's marker, named so the World saves; the town's
/// spaces, objects and characters (none with `catchup`); and the table.
fn build(world: &mut World, textures: &mut dyn TextureSink, params: Params) {
    r#gen::register_view_textures(world, textures);
    insert_prefabs(world, params);
    insert_rooms(world);
    load_data(world, params).expect("the sim bench's data loads");
    let centre = params.area() * 0.5;
    let marker = world.spawn_with((
        Position(centre),
        ViewSprite {
            half: Vec2::splat(10.0),
            color: [240, 208, 96, 255],
            texture: ViewTexture::Rect,
        },
    ));
    save::name(world, marker, Some(AREA), "town").expect("the town's name is free");
    if params.town() {
        let mut rng = Pcg32::seeded(splitmix64(params.seed ^ TOWN_SALT));
        spawn_spaces(world, params, &mut rng);
        spawn_objects(world, params, &mut rng);
        spawn_characters(world, params, &mut rng);
    }
    if params.mode == Mode::Work {
        spawn_work(world, params);
    }
    world.insert_resource(table(params, None));
}

/// `work`'s sites and yards, each by one of the first characters, which
/// rates haul jobs high: a site a log and, 24 px east, a blueprint needing
/// it; a yard two stones and, [`YARD_GAP`] px east, a stockpile of one
/// [`CELL`] for them. The log and the stones lie 16 to 60 px east of their
/// character, the blueprint to 84 px and the cell to 108 px, so the first
/// hauls end over 40 frames. Then the storyteller starts, from the
/// seed. Draws nothing from the town's generator.
fn spawn_work(world: &mut World, params: Params) {
    let (sites, yards) = params.work_sites();
    let mut haulers: Vec<(Entity, Vec2)> = world
        .query::<(Entity, &Mind, &Position)>()
        .map(|(entity, _, position)| (entity, position.0))
        .collect();
    haulers.sort_unstable_by_key(|(entity, _)| entity.id());
    for (k, &(hauler, at)) in haulers.iter().take(sites + yards).enumerate() {
        assert!(
            set_priority(world, hauler, "haul", Priority::High),
            "a hauler's priority"
        );
        let east = 16.0 + (k % 12) as f32 * 4.0;
        if k < sites {
            spawn_ground(world, LOG, at + Vec2::new(east, 0.0));
            spawn_ground(world, BLUEPRINT, at + Vec2::new(east + 24.0, 0.0));
        } else {
            spawn_ground(world, STONE, at + Vec2::new(east, -6.0));
            spawn_ground(world, STONE, at + Vec2::new(east, 6.0));
            let corner = at + Vec2::new(east + YARD_GAP, -CELL * 0.5);
            world.spawn_with((
                Space::new(SpaceShape::Rect([corner.x, corner.y, CELL, CELL])),
                Stockpile::new(TagFilter::new().all([ITEM_STONE])).with_cell(CELL),
            ));
        }
    }
    let seed = splitmix64(params.seed ^ STORY_SALT);
    assert!(
        start_storyteller(world, STORY, seed),
        "the work's storyteller starts"
    );
}

/// `prefab` at `at`, saved in the town and drawn small.
fn spawn_ground(world: &mut World, prefab: &str, at: Vec2) -> Entity {
    world
        .prepare_prefab(prefab, at)
        .expect("a work prefab prepares")
        .saved(world, Some(AREA))
        .with((
            Position(at),
            ViewSprite {
                half: Vec2::splat(3.0),
                color: [170, 130, 90, 255],
                texture: ViewTexture::Rect,
            },
        ))
        .spawn(world)
}

/// `work`'s state: the stones [`SIM_WORK`] moved out of their cells, read
/// at the next frame for the hauling system's clear; the steps run, for
/// the faints' cadence; and the carrier fainted this step.
#[derive(Debug, Default)]
pub(crate) struct SimWork {
    moved: Vec<Entity>,
    steps: u64,
    fainted: Option<Entity>,
}

/// [`SIM_WORK`], after [`SIM_FRAME`]: the jobs kept coming. The stones
/// moved out earlier that the hauling system has cleared since are
/// counted; one it has not swept yet (a frame with no fixed step) waits,
/// neither stored nor moved again; each other stone a haul stored is
/// counted and moved back west out of its cell, for the hauling system to
/// clear; each framed blueprint is counted and set again, needing a log,
/// with a new log at its site.
fn work(world: &mut World) {
    let Some(mut state) = world.remove_resource::<SimWork>() else {
        return;
    };
    let mut waiting = Vec::new();
    let mut cleared = 0_u64;
    for stone in state.moved.drain(..) {
        if world.get::<GroundItem>(stone).is_none() {
            continue;
        }
        if world
            .get::<Tags>(stone)
            .is_some_and(|tags| tags.has(STORED))
        {
            waiting.push(stone);
        } else {
            cleared += 1;
        }
    }
    let stored: Vec<Entity> = world
        .query::<(Entity, &GroundItem, &Tags)>()
        .filter(|(entity, _, tags)| tags.has(STORED) && !waiting.contains(entity))
        .map(|(entity, _, _)| entity)
        .collect();
    let back = Vec2::new(-(YARD_GAP + CELL * 0.5), 0.0);
    for &stone in &stored {
        if let Some(position) = world.get_mut::<Position>(stone) {
            position.0 += back;
        }
        if let Some(transform) = world.get_mut::<Transform>(stone) {
            transform.position += back;
        }
    }
    let framed: Vec<(Entity, Vec2)> = world
        .query::<(Entity, &Blueprint, &Tags, &Transform)>()
        .filter(|(_, _, tags, _)| tags.has(FRAMED))
        .map(|(entity, _, _, transform)| (entity, transform.position))
        .collect();
    for &(blueprint, at) in &framed {
        world.insert(
            blueprint,
            Blueprint::new(BUILT_LAYER, r#gen::RECT).with_need(TagFilter::new().all([ITEM_LOG]), 1),
        );
        if let Some(tags) = world.get_mut::<Tags>(blueprint) {
            tags.remove(FRAMED);
        }
        spawn_ground(world, LOG, at - Vec2::new(24.0, 0.0));
    }
    if let Some(counters) = world.get_resource_mut::<BenchCounters<SimCounts>>() {
        counters.counts.cleared += cleared;
        counters.counts.stored += stored.len() as u64;
        counters.counts.framed += framed.len() as u64;
    }
    state.moved = stored;
    state.moved.append(&mut waiting);
    world.insert_resource(state);
}

/// [`SIM_WORK_FAINT`], in the react phase before `hauling_lay`: every
/// [`FAINT_EVERY`] steps the first carrier by entity with no `Health` of
/// its own faints, a dead `Health` taking it out of play for the step, so
/// `hauling_lay` lays its cargo where it stands.
fn faint(world: &mut World) {
    let Some(state) = world.get_resource_mut::<SimWork>() else {
        return;
    };
    state.steps += 1;
    if !state.steps.is_multiple_of(FAINT_EVERY) {
        return;
    }
    let Some(carrier) = world
        .query::<(Entity, &Hauling)>()
        .map(|(entity, _)| entity)
        .filter(|&entity| !world.has::<Health>(entity))
        .min_by_key(|entity| entity.id())
    else {
        return;
    };
    world.insert(carrier, Health::new(1.0));
    kill(world, carrier);
    world.resource_mut::<SimWork>().fainted = Some(carrier);
}

/// [`SIM_WORK_RISE`], after `hauling_lay`: the fainted carrier up again,
/// its `Health` gone, counted when its cargo was laid.
fn rise(world: &mut World) {
    let Some(carrier) = world
        .get_resource_mut::<SimWork>()
        .and_then(|state| state.fainted.take())
    else {
        return;
    };
    world.remove_component::<Health>(carrier);
    if !world.has::<Hauling>(carrier)
        && let Some(counters) = world.get_resource_mut::<BenchCounters<SimCounts>>()
    {
        counters.counts.laid += 1;
    }
}

/// The spaces: a grid of the area's shape, a rect a cell at a seeded
/// place inside it, [`SPACE_SIDE`] of its sides.
fn spawn_spaces(world: &mut World, params: Params, rng: &mut Pcg32) {
    if params.spaces == 0 {
        return;
    }
    let size = params.area();
    let cols = ((params.spaces as f32 * size.x / size.y).sqrt().round() as usize).max(1);
    let rows = params.spaces.div_ceil(cols);
    let cell = Vec2::new(size.x / cols as f32, size.y / rows as f32);
    let side = cell * SPACE_SIDE;
    for i in 0..params.spaces {
        let corner = Vec2::new((i % cols) as f32 * cell.x, (i / cols) as f32 * cell.y)
            + Vec2::new(
                rng.next_range(0.0, cell.x - side.x),
                rng.next_range(0.0, cell.y - side.y),
            );
        world.spawn_with((
            Space::new(SpaceShape::Rect([corner.x, corner.y, side.x, side.y])),
            Tags::new([INDOOR]),
        ));
    }
}

/// The objects at seeded points, the kinds in turn, saved in the town.
fn spawn_objects(world: &mut World, params: Params, rng: &mut Pcg32) {
    let size = params.area();
    for i in 0..params.objects {
        let (prefab, color, _) = KINDS[i % KINDS.len()];
        let at = Vec2::new(rng.next_range(0.0, size.x), rng.next_range(0.0, size.y));
        world
            .prepare_prefab(prefab, at)
            .expect("the object prefab prepares")
            .saved(world, Some(AREA))
            .with((
                Position(at),
                ViewSprite {
                    half: Vec2::splat(6.0),
                    color,
                    texture: ViewTexture::Rect,
                },
            ))
            .spawn(world);
    }
}

/// The characters at seeded points, saved in the town, bodiless until
/// the tiers bring the near ones their bodies, their food and rest seeded.
fn spawn_characters(world: &mut World, params: Params, rng: &mut Pcg32) {
    let size = params.area();
    for _ in 0..params.characters {
        let at = Vec2::new(rng.next_range(0.0, size.x), rng.next_range(0.0, size.y));
        let entity = world
            .prepare_prefab(CHARACTER, at)
            .expect("the character prefab prepares")
            .saved(world, Some(AREA))
            .with((
                ViewSprite {
                    half: Vec2::splat(4.0),
                    color: [220, 190, 120, 255],
                    texture: ViewTexture::Disc,
                },
                Bodied::default(),
            ))
            .spawn(world);
        let (food, rest) = (rng.next_range(0.35, 1.0), rng.next_range(0.3, 1.0));
        if let Some(stats) = world.get_mut::<Stats>(entity) {
            stats.set_base("food", food);
            stats.set_base("rest", rest);
        }
    }
}

/// `rows` row values written to `text` as the column `name`.
fn column(text: &mut String, name: &str, rows: usize, mut value: impl FnMut(&mut String, usize)) {
    let _ = write!(text, ",\"{name}\":[");
    for i in 0..rows {
        if i > 0 {
            text.push(',');
        }
        value(text, i);
    }
    text.push(']');
}

/// The table at `params`, built in its save's column form: `rows` rows of
/// the character prefab in [`AREAS`] areas, `area_<k>.0.<n>`, each with
/// its area's home and the town's day, every area generated so no load
/// makes its rows again; the first `touched` hold `touched`'s kept state
/// and departure, their areas left then.
fn table(params: Params, touched: Option<(&str, u64)>) -> Population {
    let rows = params.rows;
    let area_of: Vec<usize> = (0..AREAS)
        .flat_map(|k| std::iter::repeat_n(k, rows / AREAS + usize::from(k < rows % AREAS)))
        .collect();
    let touched = touched.filter(|_| params.touched > 0);
    let kept_rows = touched.map_or(0, |_| params.touched);
    let mut text = String::with_capacity(rows * 64 + kept_rows * 2_048 + 4_096);
    let _ = write!(text, "{{\"strings\":[\"{CHARACTER}\",\"{TOWN_DAY}\"");
    for k in 0..AREAS {
        let _ = write!(text, ",\"area_{k}\",\"area_{k}.home\"");
    }
    text.push(']');
    let mut n = 0;
    column(&mut text, "keys", rows, |text, i| {
        if i > 0 && area_of[i] != area_of[i - 1] {
            n = 0;
        }
        let _ = write!(text, "\"area_{}.0.{n}\"", area_of[i]);
        n += 1;
    });
    column(&mut text, "area", rows, |text, i| {
        let _ = write!(text, "{}", 2 + 2 * area_of[i]);
    });
    column(&mut text, "prefab", rows, |text, _| text.push('0'));
    column(&mut text, "home", rows, |text, i| {
        let _ = write!(text, "{}", 3 + 2 * area_of[i]);
    });
    column(&mut text, "schedule", rows, |text, _| text.push('1'));
    for name in ["activity", "until", "tags"] {
        column(&mut text, name, rows, |text, _| text.push_str("null"));
    }
    column(&mut text, "departed", rows, |text, i| match touched {
        Some((_, departed)) if i < kept_rows => {
            let _ = write!(text, "{departed}");
        }
        _ => text.push_str("null"),
    });
    column(&mut text, "kept", rows, |text, i| match touched {
        Some((kept, _)) if i < kept_rows => text.push_str(kept),
        _ => text.push_str("null"),
    });
    text.push_str(",\"generated\":[");
    for k in 0..AREAS {
        let _ = write!(text, "{}\"area_{k}\"", if k > 0 { "," } else { "" });
    }
    text.push_str("],\"left\":{");
    if let Some((_, departed)) = touched {
        let mut left: Vec<usize> = area_of[..kept_rows].to_vec();
        left.dedup();
        for (at, k) in left.into_iter().enumerate() {
            let _ = write!(
                text,
                "{}\"area_{k}\":{departed}",
                if at > 0 { "," } else { "" }
            );
        }
    }
    text.push_str("}}");
    serde_json::from_str(&text).expect("the sim bench's rows")
}

/// The World's command buffer flushed: an unload waits for an empty one.
fn flush_commands(world: &mut World) {
    if let Some(mut commands) = world.remove_resource::<CommandBuffer>() {
        world.flush_reusing(&mut commands);
        world.insert_resource(commands);
    }
}

/// The touched rows, once the clock has started: the table swapped for an
/// empty one while the template's one member is promoted and at once
/// demoted, for its kept state and its departure; then the table made
/// again, its first `touched` rows holding them.
fn touch_rows(world: &mut World, params: Params) {
    let untouched = world.remove_resource::<Population>();
    world.insert_resource(Population::default());
    let rows = if let Some((kept, departed)) = template_row(world) {
        table(params, Some((&kept, departed)))
    } else {
        log::warn!(target: "bench", "sim: no template row; the rows stay untouched");
        untouched.unwrap_or_else(|| table(params, None))
    };
    world.insert_resource(rows);
}

/// The template's row: its room spawned and entered, its member promoted,
/// then unloaded, the member demoted into the table's one row.
fn template_row(world: &mut World) -> Option<(String, u64)> {
    // A failure leaves the template's member live beside the town's, so
    // the row would count it: fatal, as the data's load is.
    let part = (RoomPart,);
    world
        .spawn_room(TEMPLATE, ROOMS_AT, &part)
        .unwrap_or_else(|err| panic!("sim: the template's room: {err}"));
    enter_area(world, TEMPLATE, &part)
        .unwrap_or_else(|err| panic!("sim: the template's entry: {err}"));
    flush_commands(world);
    world
        .unload_room(TEMPLATE)
        .unwrap_or_else(|err| panic!("sim: the template's unload: {err}"));
    let form = serde_json::to_value(world.get_resource::<Population>()?).ok()?;
    let kept = form.get("kept")?.get(0)?;
    let departed = form.get("departed")?.get(0)?.as_u64()?;
    (!kept.is_null()).then(|| (kept.to_string(), departed))
}

/// [`SIM_FRAME`], first after the counters: the minds' choices so far,
/// and the touched rows once the clock has started.
fn frame(world: &mut World) {
    let (choices, checks) = (choices(world), checks(world));
    if let Some(state) = world.get_resource_mut::<BenchCounters<SimCounts>>() {
        state.counts.choices_from = choices;
        state.counts.checks_from = checks;
    }
    let Some(run) = world.get_resource::<SimRun>() else {
        return;
    };
    if run.touch && world_now(world).is_some() {
        let params = run.params;
        world.resource_mut::<SimRun>().touch = false;
        touch_rows(world, params);
    }
}

/// The window's size in px.
fn window(world: &World) -> Vec2 {
    world.get_resource::<WindowSize>().map_or(VIEWPORT, |size| {
        Vec2::new(size.width as f32, size.height as f32)
    })
}

/// [`SIM_SWEEP`]: the camera across the area at the near band's width in
/// [`SWEEP_S`], turning at its edges.
fn sweep(world: &mut World) {
    let dt = world.get_resource::<Time>().map_or(0.0, Time::delta);
    let window = window(world);
    let Some(run) = world.get_resource::<SimRun>() else {
        return;
    };
    let (size, mut heading) = (run.params.area(), run.heading);
    let speed = near_band().x / SWEEP_S;
    let Some(camera) = world.get_resource_mut::<CameraState>() else {
        return;
    };
    let span = (size.x - window.x / camera.zoom).max(0.0);
    let mut x = camera.position.x + heading * speed * dt;
    if x >= span {
        x = span;
        heading = -1.0;
    } else if x <= 0.0 {
        x = 0.0;
        heading = 1.0;
    }
    camera.position.x = x;
    world.resource_mut::<SimRun>().heading = heading;
}

/// [`SIM_SKIP`]: the night's 8-hour skip, its start and the time it
/// reached kept.
fn skip_night(world: &mut World) {
    let Some(now) = world_now(world) else {
        return;
    };
    match skip(world, now + SKIP_HOURS * HOUR_MS, &[]) {
        Ok(skipped) => world.resource_mut::<SimRun>().night = Some((now, skipped.reached)),
        Err(err) => log::warn!(target: "bench", "{SIM_SKIP}: {err}"),
    }
}

/// [`SIM_SKIP_DAY`]: the day skipped on to the next 22:00.
fn skip_day(world: &mut World) {
    let Some(clock) = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
    else {
        return;
    };
    let now = clock.now();
    let day = clock.calendar_in_use().day_ms();
    let mut until = now - now % day + SKIP_FROM_HOUR * HOUR_MS;
    if until <= now {
        until += day;
    }
    if let Err(err) = skip(world, until, &[]) {
        log::warn!(target: "bench", "{SIM_SKIP_DAY}: {err}");
    }
}

/// The village granary's meals, while it stands.
fn granary_meals(world: &World) -> Option<f32> {
    world
        .query::<(&RoomPart, &Stats)>()
        .find_map(|(_, stats)| stats.base(MEALS))
}

/// [`SIM_CATCHUP`]: the village spawned and entered, its rows promoted and
/// caught up from their unload; the members and the meals drawn kept.
fn catchup(world: &mut World) {
    if world_now(world).is_none() {
        return;
    }
    // A failed load or unload would leave the row timing early returns.
    let part = (RoomPart,);
    world
        .spawn_room(VILLAGE, ROOMS_AT, &part)
        .unwrap_or_else(|err| panic!("{SIM_CATCHUP}: {err}"));
    enter_area(world, VILLAGE, &part).unwrap_or_else(|err| panic!("{SIM_CATCHUP}: {err}"));
    let promoted = world.query::<&Member>().count() as u64;
    let left = granary_meals(world);
    let run = world.resource_mut::<SimRun>();
    let full = run.params.meals();
    run.loaded = true;
    run.drawn = left.map_or(0.0, |left| full - left);
    if let Some(state) = world.get_resource_mut::<BenchCounters<SimCounts>>() {
        state.counts.promoted = promoted;
    }
}

/// [`SIM_CATCHUP_RESET`]: the granary's meals restored, the village
/// unloaded, its members back to rows, and the clock skipped 72 hours on.
fn catchup_reset(world: &mut World) {
    let Some(now) = world_now(world) else {
        return;
    };
    let run = world.resource_mut::<SimRun>();
    if !std::mem::take(&mut run.loaded) {
        return;
    }
    let full = run.params.meals();
    flush_commands(world);
    for (_, stats) in world.query_mut::<(&RoomPart, &mut Stats)>() {
        if stats.base(MEALS).is_some() {
            stats.set_base(MEALS, full);
        }
    }
    world
        .unload_room(VILLAGE)
        .unwrap_or_else(|err| panic!("{SIM_CATCHUP_RESET}: {err}"));
    if let Err(err) = skip(world, now + AWAY_HOURS * HOUR_MS, &[]) {
        log::warn!(target: "bench", "{SIM_CATCHUP_RESET}: {err}");
    }
}

/// [`SIM_SAVE`], in `pre_update`, where the last frame's flush left the
/// command buffer empty: the World captured and serialized, its bytes
/// kept. A command queued before it makes the capture refuse, `bytes` 0,
/// which fails the row's guard.
fn save_world(world: &mut World) {
    let bytes = match capture_world(world) {
        Ok(saved) => serde_json::to_vec(&saved).map_or(0, |json| json.len()),
        Err(err) => {
            log::warn!(target: "bench", "{SIM_SAVE}: {err}");
            0
        }
    };
    if let Some(state) = world.get_resource_mut::<BenchCounters<SimCounts>>() {
        state.counts.bytes = bytes as u64;
    }
}

/// [`SIM_SWAPS`], a step after the tiers': each town character that
/// gained or lost its body since the last tally, and the most each way in
/// a step.
fn swaps(world: &mut World) {
    let (mut gained, mut lost) = (0, 0);
    for (bodied, body) in world.query_mut::<(&mut Bodied, Option<&RigidBody>)>() {
        let held = body.is_some();
        if held != bodied.0 {
            bodied.0 = held;
            if held {
                gained += 1;
            } else {
                lost += 1;
            }
        }
    }
    if gained + lost == 0 {
        return;
    }
    if let Some(state) = world.get_resource_mut::<BenchCounters<SimCounts>>() {
        let counts = &mut state.counts;
        counts.promotions += gained;
        counts.demotions += lost;
        counts.most_promoted = counts.most_promoted.max(gained);
        counts.most_demoted = counts.most_demoted.max(lost);
    }
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    let params = Params::of(cfg);
    app.add_plugin(PhysicsPlugin);
    app.add_plugin(TagsPlugin::new().with_tags(TAGS));
    app.add_plugin(StatsPlugin::default());
    app.add_plugin(EffectsPlugin);
    app.add_plugin(CountersPlugin);
    app.add_plugin(CuesPlugin);
    app.add_plugin(TopDownMoverPlugin);
    app.add_plugin(NavPlugin);
    app.add_plugin(SmartObjectsPlugin);
    // `think` and `behave` run before `interact`, which must be there.
    app.add_plugin(InteractPlugin);
    app.add_plugin(MindPlugin);
    if params.mode == Mode::Work {
        app.add_plugin(ItemsPlugin);
        app.add_plugin(PickupPlugin);
    }
    app.add_plugins(SimPlugins::set());
    {
        let world = app.world_mut();
        world.insert_resource(AiDetail::new());
        if cfg.int("speed") == 3 {
            SimClock::set_speed(world, 3.0);
        }
        let window = window(world);
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            *camera = CameraState::new();
            camera.position = params.area() * 0.5 - window * 0.5;
        }
        world.insert_resource(SimRun::new(params));
        world.insert_resource(BenchCounters::new(SimCounts::default()));
        if params.mode == Mode::Work {
            world.insert_resource(SimWork::default());
        }
    }
    app.on_startup(move |world, renderer| build(world, renderer, params));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<SimCounts>),
    );
    app.add_system_to(
        Stage::PreUpdate,
        system(SIM_FRAME, frame).after("bench_counters"),
    );
    match params.mode {
        Mode::Sweep => {
            app.add_system_to(Stage::PreUpdate, system(SIM_SWEEP, sweep).after(SIM_FRAME));
        }
        Mode::Skip => {
            app.add_system_to(
                Stage::PreUpdate,
                system(SIM_SKIP, skip_night).after(SIM_FRAME),
            );
            app.add_system_to(
                Stage::PreUpdate,
                system(SIM_SKIP_DAY, skip_day).after(SIM_SKIP),
            );
        }
        Mode::Catchup => {
            app.add_system_to(
                Stage::PreUpdate,
                system(SIM_CATCHUP, catchup).after(SIM_FRAME),
            );
            app.add_system_to(
                Stage::PreUpdate,
                system(SIM_CATCHUP_RESET, catchup_reset).after(SIM_CATCHUP),
            );
        }
        Mode::Save => {
            app.add_system_to(
                Stage::PreUpdate,
                system(SIM_SAVE, save_world).after(SIM_FRAME),
            );
        }
        Mode::Work => {
            app.add_system_to(Stage::PreUpdate, system(SIM_WORK, work).after(SIM_FRAME));
            app.add_system_to(
                Phase::React.stage(),
                Phase::React
                    .join(system(SIM_WORK_FAINT, faint))
                    .before(HAULING_LAY),
            );
            app.add_system_to(
                Phase::React.stage(),
                Phase::React
                    .join(system(SIM_WORK_RISE, rise))
                    .after(HAULING_LAY),
            );
        }
        Mode::Live | Mode::Front => {}
    }
    app.add_system_to(
        Phase::Tick.stage(),
        Phase::Tick.join(system(SIM_SWAPS, swaps)).after(TIERS),
    );
    app.set_extract_sprites(view::extract_view);
}
