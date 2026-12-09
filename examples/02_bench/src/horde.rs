//! `horde`: a crowd's skill sheets (redo 8.7's plan, the design's §13
//! `arpg.horde_sheets`). `monsters` monsters stand on a grid, each built
//! from the kinds a player's build uses: a passive tree of 12 nodes, all
//! allocated, giving 24 scoped stat lines, and a skill with a use time
//! linked to two supports. The bench's `horde_cast` uses each monster's
//! skill every 1.2 s, staggered, so 300 monsters resolve 250 sheets a
//! second; the skill's payload arms a hitbox the monster lacks, so the use
//! hits nothing and the row prices the sheet's resolution. `horde_status`
//! chills the next monster every 3 steps for 1 s, a status whose stat line
//! changes the lines its sheet reads: 20 applied and 20 ended a second from
//! 20 monsters up (fewer chill a monster again before its chill ends). The
//! counters sum the last 60 frames, a second at the pinned dt.
//! Judged on `horde_cast` and `ability_tick`. The kit's tags, stats,
//! effects and abilities plugins and the build's set run in the app's own
//! schedule with their phases; no `KitPlugins::set()`.

use std::fmt::Write as _;

use glam::Vec2;
use serde_json::{Value as Json, json};
use tungsten::App;
use tungsten::core::{
    CameraState, DataRef, DataRegistry, Entity, EventQueue, PluginSet, Position, Stage, World,
    system,
};
use tungsten::kit::build::{BuildPlugins, PassiveTree, Passives, Support};
use tungsten::kit::{
    Abilities, AbilitiesPlugin, Ability, Effect, EffectApplied, EffectExpired, EffectRequest,
    Effects, EffectsPlugin, KitRng, Modifier, Payload, Phase, Skill, SkillLine, Stats, StatsPlugin,
    Tags, TagsPlugin, Trigger, Used, use_ability,
};

use crate::counters::{BenchCounters, FrameCounters, bench_counters_system};
use crate::r#gen;
use crate::knobs::{self, Bench, BenchConfig, Knob, Preset, Value};
use crate::view::{self, VIEWPORT, ViewSprite, ViewTexture};

pub(crate) static BENCH: Bench = Bench {
    name: "horde",
    workload_version: 1,
    warmup: 120,
    gpu_timing: false,
    knobs: KNOBS,
    presets: PRESETS,
    row,
    validate: knobs::no_cross_checks,
    derived,
    engine_config: knobs::keep_engine_config,
    configure,
};

const KNOBS: &[Knob] = &[
    Knob::int("monsters", 300, 1, 20_000).scaled().note(
        "Monsters on a grid, each with 24 passive lines and two links, using its skill every 1.2 s",
    ),
    Knob::seed(),
];

const PRESETS: &[Preset] = &[
    Preset {
        name: "min",
        set: &[("monsters", Value::Int(60))],
    },
    Preset {
        name: "default",
        set: &[],
    },
];

/// The bench's systems: the casts and the chills in `Phase::Intent`, a
/// step's, and the tally in `PreUpdate`, a frame's.
const CAST: &str = "horde_cast";
const STATUS: &str = "horde_status";
const TALLY: &str = "horde_tally";
/// The monsters' tag, the skill's tags and the chill's.
const MONSTER: &str = "bench.monster";
const SPELL: &str = "skill.spell";
const AREA: &str = "skill.area";
const CHILLED: &str = "status.chilled";
const PHYSICAL: &str = "physical";
/// The tree's and the supports' data IDs, and the skill's name in a
/// monster's abilities.
const TREE: &str = "bench_horde_tree";
const SUPPORTS: [&str; 2] = ["bench_horde_echo", "bench_horde_focus"];
const SKILL: &str = "#0";
/// The tree's nodes, a chain from its start, each giving two lines.
const NODES: usize = 12;
/// The lines the skill itself carries.
const SKILL_LINES: u64 = 1;
/// Steps between a monster's uses (1.2 s at 60 steps a second), and
/// between two chills.
const CYCLE: u64 = 72;
const CHILL_EVERY: u64 = 3;
const CHILL_SECONDS: f32 = 1.0;
/// The frames a counter's second sums.
const SECOND: usize = 60;
/// The grid's widest spacing, narrowed to fit the field, and a monster's
/// half size.
const SPACING: f32 = 40.0;
const HALF: f32 = 10.0;

fn row(_cfg: &BenchConfig) -> &'static str {
    "horde"
}

/// The grid's columns and rows for `monsters`: sixteen columns to nine
/// rows.
fn grid(monsters: i64) -> (i64, i64) {
    let columns = ((monsters as f64 * 16.0 / 9.0).sqrt().ceil() as i64).max(1);
    (columns, (monsters + columns - 1) / columns)
}

/// The grid's spacing: [`SPACING`], or less to keep it on the field.
fn spacing(columns: i64, rows: i64) -> f32 {
    SPACING
        .min(VIEWPORT.x / columns as f32)
        .min(VIEWPORT.y / rows as f32)
}

/// Whether each chill ends before its monster's next: from 20 monsters up.
fn chills_hold(monsters: i64) -> bool {
    monsters as u64 * CHILL_EVERY >= (CHILL_SECONDS * SECOND as f32) as u64
}

fn derived(cfg: &BenchConfig) -> Json {
    let monsters = cfg.int("monsters");
    let (columns, rows) = grid(monsters);
    json!({
        "world": [VIEWPORT.x, VIEWPORT.y],
        "columns": columns,
        "rows": rows,
        "passive_lines": NODES * 2,
        "sheets_a_second": monsters as f64 * SECOND as f64 / CYCLE as f64,
        "spacing": spacing(columns, rows),
        "statuses_a_second": chills_hold(monsters).then_some(2 * SECOND as u64 / CHILL_EVERY),
    })
}

/// The last 60 frames' sheets, the lines they read, the turns the kit
/// refused and the statuses applied or ended, a frame a slot: the uses as
/// [`CAST`] made them, the statuses from the kit's events.
#[derive(Debug)]
pub(crate) struct HordeTally {
    sheets: [u64; SECOND],
    lines: [u64; SECOND],
    refused: [u64; SECOND],
    statuses: [u64; SECOND],
    slot: usize,
    /// The frame's uses so far, its steps', moved to its slot by [`TALLY`].
    step_sheets: u64,
    step_lines: u64,
    step_refused: u64,
}

impl Default for HordeTally {
    fn default() -> Self {
        Self {
            sheets: [0; SECOND],
            lines: [0; SECOND],
            refused: [0; SECOND],
            statuses: [0; SECOND],
            slot: 0,
            step_sheets: 0,
            step_lines: 0,
            step_refused: 0,
        }
    }
}

impl HordeTally {
    /// The sheets resolved over the last 60 frames.
    pub(crate) fn sheets(&self) -> u64 {
        self.sheets.iter().sum()
    }

    /// The lines a sheet read over the last 60 frames, on average.
    pub(crate) fn lines(&self) -> u64 {
        self.lines.iter().sum::<u64>() / self.sheets().max(1)
    }

    /// The turns the kit refused over the last 60 frames.
    pub(crate) fn refused(&self) -> u64 {
        self.refused.iter().sum()
    }

    /// The statuses applied or ended over the last 60 frames.
    pub(crate) fn statuses(&self) -> u64 {
        self.statuses.iter().sum()
    }
}

/// The `bench:` counters, read from the frame's final state: the monsters,
/// and over the last 60 frames the sheets, the lines a sheet read, the
/// turns refused and the statuses applied or ended.
#[derive(Debug, Default)]
pub(crate) struct HordeCounts;

impl FrameCounters for HordeCounts {
    fn write(&self, world: &World, line: &mut String) {
        let monsters = world.query::<&Passives>().count();
        let Some(tally) = world.get_resource::<HordeTally>() else {
            return;
        };
        let _ = write!(
            line,
            " monsters={monsters} sheets={} lines={} refused={} statuses={}",
            tally.sheets(),
            tally.lines(),
            tally.refused(),
            tally.statuses()
        );
    }

    fn reset(&mut self) {}
}

/// The lines `entity`'s sheet reads, at its use: its stat lines, every one
/// on a stat the sheet resolves, its skill's and its linked supports'.
pub(crate) fn sheet_lines(world: &World, entity: Entity) -> u64 {
    let stats = world
        .get::<Stats>(entity)
        .map_or(0, |stats| stats.lines().count() as u64);
    let links = match (
        world.get::<Abilities>(entity),
        world.get_resource::<DataRegistry>(),
    ) {
        (Some(abilities), Some(data)) => abilities
            .links(SKILL)
            .filter_map(|id| data.get::<Support>(id))
            .map(|support| support.lines().len() as u64)
            .sum(),
        _ => 0,
    };
    stats + SKILL_LINES + links
}

/// [`TALLY`]: the frame that just ended's uses, each a sheet resolved, and
/// its statuses applied or ended, into the frame's slot.
fn tally(world: &mut World) {
    let applied = world
        .get_resource::<EventQueue<EffectApplied>>()
        .map_or(0, |queue| queue.iter().count() as u64);
    let ended = world
        .get_resource::<EventQueue<EffectExpired>>()
        .map_or(0, |queue| queue.iter().count() as u64);
    let tally = world.resource_mut::<HordeTally>();
    let slot = tally.slot;
    tally.sheets[slot] = std::mem::take(&mut tally.step_sheets);
    tally.lines[slot] = std::mem::take(&mut tally.step_lines);
    tally.refused[slot] = std::mem::take(&mut tally.step_refused);
    tally.statuses[slot] = applied + ended;
    tally.slot = (slot + 1) % SECOND;
}

/// The tree: a chain of [`NODES`] nodes from its start, each giving two
/// stat lines scoped to the skill's tags, on the stats its sheet reads.
fn tree() -> PassiveTree {
    const FIRST: [(&str, &str, f64); 4] = [
        ("damage", "pct", 0.04),
        ("crit_chance", "pct", 0.05),
        ("area", "pct", 0.03),
        ("use_speed", "pct", 0.02),
    ];
    const SECOND_LINE: [(&str, &str, f64); 3] = [
        ("damage", "mul", 1.02),
        ("crit_multiplier", "add", 0.05),
        ("cooldown", "pct", -0.02),
    ];
    let mut nodes = serde_json::Map::new();
    for index in 0..NODES {
        let (stat, kind, value) = FIRST[index % FIRST.len()];
        let (other, other_kind, other_value) = SECOND_LINE[index % SECOND_LINE.len()];
        let mut node = json!({ "lines": [
            { "stat": stat, "modifier": { kind: value }, "with": { "all": [SPELL] } },
            { "stat": other, "modifier": { other_kind: other_value }, "with": { "all": [AREA] } },
        ] });
        if index > 0 {
            node["links"] = json!([format!("n{}", index - 1)]);
        }
        nodes.insert(format!("n{index}"), node);
    }
    serde_json::from_value(json!({ "start": ["n0"], "nodes": nodes })).expect("the horde's tree")
}

/// The two supports, both on spells, two lines each.
fn supports() -> [Support; 2] {
    let support = |lines: Json| -> Support {
        serde_json::from_value(json!({ "supports": { "all": [SPELL] }, "lines": lines }))
            .expect("a horde support")
    };
    [
        support(json!([
            { "stat": "damage", "modifier": { "mul": 1.1 } },
            { "stat": "crit_chance", "modifier": { "add": 0.02 } },
        ])),
        support(json!([
            { "stat": "area", "modifier": { "pct": 0.1 } },
            { "stat": "cooldown", "modifier": { "pct": -0.05 } },
        ])),
    ]
}

/// The tree and the supports, as data.
fn insert_data(world: &mut World) {
    let data = world.resource_mut::<DataRegistry>();
    data.insert(TREE, tree());
    for (id, support) in SUPPORTS.into_iter().zip(supports()) {
        data.insert(id, support);
    }
}

/// The monsters' skill: a spell over an area with a use time of 0.6 s,
/// half of it a wind-up, its payload a hitbox window the monster lacks.
fn skill() -> Ability {
    let line: SkillLine = serde_json::from_value(json!({
        "stat": "damage", "modifier": { "pct": 0.1 }, "with": { "all": [AREA] }
    }))
    .expect("the skill's line");
    Ability::new()
        .with_trigger(Trigger::Manual)
        .with_tags([SPELL, AREA])
        .with_skill(
            Skill::new()
                .with_damage(PHYSICAL, 4.0, 6.0)
                .with_cooldown(0.5)
                .with_use_time(0.6, 0.5)
                .with_line(line),
        )
        .with_payload(Payload::Hitbox(0.1))
}

/// The chill: a second's status, its stat line on the monster's damage.
fn chill() -> DataRef<Effect> {
    DataRef::inline(
        Effect::new()
            .with_duration(CHILL_SECONDS)
            .with_modifier("damage", Modifier::Pct(-0.1))
            .with_grant([CHILLED]),
    )
}

/// The monsters on their grid, centred on the field, each with every node
/// of the tree allocated and its skill linked to both supports.
fn spawn_monsters(world: &mut World, cfg: &BenchConfig) -> Vec<Entity> {
    let monsters = cfg.int("monsters");
    let (columns, rows) = grid(monsters);
    let spacing = spacing(columns, rows);
    let left = VIEWPORT.x * 0.5 - (columns - 1) as f32 * spacing * 0.5;
    let top = VIEWPORT.y * 0.5 - (rows - 1) as f32 * spacing * 0.5;
    let ability = DataRef::inline(skill());
    let allocated: Vec<String> = (0..NODES).map(|index| format!("n{index}")).collect();
    (0..monsters)
        .map(|index| {
            let at = Vec2::new(
                left + (index % columns) as f32 * spacing,
                top + (index / columns) as f32 * spacing,
            );
            let mut abilities = Abilities::new().with(ability.clone());
            for support in SUPPORTS {
                abilities.link(SKILL, support);
            }
            world.spawn_with((
                Position(at),
                Tags::new([MONSTER]),
                Stats::new(),
                Effects::new(),
                abilities,
                Passives::new(TREE).with_allocated(allocated.iter().cloned()),
                ViewSprite {
                    half: Vec2::splat(HALF),
                    color: [190, 120, 220, 255],
                    texture: ViewTexture::Rect,
                },
            ))
        })
        .collect()
}

/// [`CAST`]'s and [`STATUS`]'s state: the monsters and the steps run.
struct Horde {
    monsters: Vec<Entity>,
    step: u64,
}

impl Horde {
    /// [`CAST`]: the monsters whose turn this step is, each using its
    /// skill, monster `i` on the steps `s` with `(s + i) % CYCLE == 0`;
    /// each use counted with the lines its sheet read, each refusal as
    /// one.
    fn cast(&mut self, world: &mut World) {
        let first = (CYCLE - self.step % CYCLE) % CYCLE;
        let (mut sheets, mut lines, mut refused) = (0, 0, 0);
        for &monster in self
            .monsters
            .iter()
            .skip(first as usize)
            .step_by(CYCLE as usize)
        {
            if use_ability(world, monster, SKILL) == Used::Used {
                sheets += 1;
                lines += sheet_lines(world, monster);
            } else {
                refused += 1;
            }
        }
        let tally = world.resource_mut::<HordeTally>();
        tally.step_sheets += sheets;
        tally.step_lines += lines;
        tally.step_refused += refused;
        self.step += 1;
    }
}

/// [`STATUS`]'s state: the monsters and the steps run.
struct Chills {
    monsters: Vec<Entity>,
    step: u64,
}

impl Chills {
    /// [`STATUS`]: every [`CHILL_EVERY`] steps the next monster in turn
    /// chilled.
    fn run(&mut self, world: &mut World, chill: &DataRef<Effect>) {
        if self.step.is_multiple_of(CHILL_EVERY) && !self.monsters.is_empty() {
            let turn = (self.step / CHILL_EVERY) as usize % self.monsters.len();
            EffectRequest::new(self.monsters[turn], chill.clone()).apply(world);
        }
        self.step += 1;
    }
}

fn configure(app: &mut App, cfg: &BenchConfig) {
    app.add_plugins(
        PluginSet::new()
            .with(TagsPlugin::new().with_tags([MONSTER, SPELL, AREA, CHILLED, PHYSICAL]))
            .with(StatsPlugin::new())
            .with(EffectsPlugin)
            .with(AbilitiesPlugin),
    );
    app.add_plugins(BuildPlugins::set());
    let monsters = {
        let world = app.world_mut();
        world.insert_resource(KitRng::seeded(cfg.seed()));
        insert_data(world);
        let monsters = spawn_monsters(world, cfg);
        if let Some(camera) = world.get_resource_mut::<CameraState>() {
            *camera = CameraState::new();
        }
        world.insert_resource(HordeTally::default());
        world.insert_resource(BenchCounters::new(HordeCounts));
        monsters
    };
    let mut horde = Horde {
        monsters: monsters.clone(),
        step: 0,
    };
    let mut chills = Chills { monsters, step: 0 };
    let chill = chill();
    app.on_startup(|world, renderer| r#gen::register_view_textures(world, renderer));
    app.add_system_to(
        Stage::PreUpdate,
        system("bench_counters", bench_counters_system::<HordeCounts>),
    );
    app.add_system_to(
        Stage::PreUpdate,
        system(TALLY, tally).after("bench_counters"),
    );
    app.add_system_to(
        Phase::Intent.stage(),
        Phase::Intent.join(system(CAST, move |world: &mut World| horde.cast(world))),
    );
    app.add_system_to(
        Phase::Intent.stage(),
        Phase::Intent.join(system(STATUS, move |world: &mut World| {
            chills.run(world, &chill);
        })),
    );
    app.set_extract_sprites(view::extract_view);
}
