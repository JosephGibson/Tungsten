//! Waves (8.2's third plan, P8-13): a schedule of waves on an entity, each
//! wave's groups spawning a prefab a number of times, a wave clearing once
//! its members are gone and the next starting after a rest or at its own
//! time.

use std::collections::HashSet;

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::physics::Position;
use tungsten_core::save;
use tungsten_core::{
    CommandBuffer, Entity, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext, Time,
    Transform, World, system,
};

use crate::TIME_EPSILON;
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, SHOOTER, TOP_DOWN, describe,
    describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::order_of;
use crate::foundation::source::on_floor_of;
use crate::foundation::tags::{TagFilter, Tags};
use crate::foundation::trace::{TraceKind, trace};
use crate::foundation::{non_negative, positive};
use crate::lifecycle::cap::admit;
use crate::overlap::grid::takes_part;
use crate::react::cues::{
    ControllerCue, ControllerCues, WAVE_CLEARED, WAVE_STARTED, WAVES_CLEARED, cue_named,
};

/// [`WavesPlugin`]'s system, in the react phase after the spawner.
pub const WAVES: &str = "waves";

/// The scene component.
const SCENE: &str = "waves";
/// A wave's shape, `spawn_wave` since the oscillator's channel is `wave`.
const WAVE: &str = "spawn_wave";
/// A group's shape.
const WAVE_GROUP: &str = "wave_group";
/// The restore hook's name.
const RESTORE_HOOK: &str = "kit.waves";
/// The most members a group spawns.
const MOST_MEMBERS: u32 = 256;

/// A schedule of waves (8.2's third plan): each wave's groups spawn a
/// prefab `count` times, one each `interval` seconds of game time after
/// their `delay` from the wave's start, at the points whose tags pass `at`,
/// in entity order and in turn, or at the entity's own point when `at` is
/// left out or none passes. Each member is queued from the schedule's
/// entity ([`CommandBuffer::spawn_prefab_from`]), so it takes what the
/// World's spawn inheritance gives and, under a
/// [`Floors`](tungsten_core::Floors) table, the floor of the entity whose
/// point it spawns at (redo 8.13), under its prefab's [`Cap`](crate::Cap),
/// a refused member trying again each step, and it carries its wave.
///
/// A `spawn` schedule starts its first wave at its first step, a `cue` one
/// at the step after a `{ "waves": "start" }` cue action or [`start_waves`]
/// starts it; a started or finished schedule ignores a start. A wave clears
/// once each group has spawned all its members, each has landed (the frame
/// that queued it has flushed its commands) and none takes part any more:
/// gone, despawning or dead by its health. The next wave starts `rest`
/// seconds after the last one cleared, or `after` seconds from the last
/// one's start when that comes first, so waves may overlap; only the last
/// wave's clear starts the rest. `wave_started` and `wave_cleared` go to
/// the entity's cues with the wave's number from 1 as their amount, and
/// `waves_cleared` once, when every wave has started and cleared, whichever
/// clears last.
///
/// Unsaved: a restore starts every schedule over by its `start`, and the
/// members the save kept count toward no wave. A schedule on an entity with
/// neither a `Position` nor a `Transform` holds, as a spawner does.
///
/// Scene name `waves`: `{ "start": "cue", "at": { "all": ["spawn.pad"] },
/// "rest": 1.0, "waves": [{ "groups": [{ "prefab": "drone", "count": 3,
/// "interval": 0.5, "delay": 0 }] }, { "groups": [..], "after": 20 }] }`,
/// `start` `spawn`, `rest` 1 s, a group's `count` 1 and its `interval` and
/// `delay` 0 by default. The load checks each prefab ID and `at`'s tags,
/// and refuses an empty list, a count past 256 and an `after` on the first
/// wave.
///
/// # Examples
///
/// ```
/// use serde_json::json;
/// use tungsten_core::{
///     CommandBuffer, Entity, Plugin, PrefabData, PrefabRegistry, Schedule, Stage, Tag, Time,
///     Transform, World,
/// };
/// use tungsten_kit::{Waves, WavesPlugin};
///
/// let mut world = World::new();
/// world.insert_resource(Time::new());
/// world.insert_resource(CommandBuffer::new());
/// let slime: PrefabData = serde_json::from_value(json!({ "tag": "slime" })).unwrap();
/// let mut prefabs = PrefabRegistry::new();
/// prefabs.insert("slime".to_string(), slime);
/// world.insert_resource(prefabs);
/// let mut schedule = Schedule::new();
/// WavesPlugin.build(&mut schedule, &mut world);
/// schedule.resolve().unwrap();
/// let mut frame = |world: &mut World| {
///     world.resource_mut::<Time>().advance_frame(0.1);
///     schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
///     let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
///     world.flush_reusing(&mut commands);
///     world.insert_resource(commands);
/// };
///
/// // A nest that sends three slimes, then two more half a second after
/// // those are gone.
/// let waves: Waves = serde_json::from_value(json!({
///     "rest": 0.5,
///     "waves": [
///         { "groups": [{ "prefab": "slime", "count": 3 }] },
///         { "groups": [{ "prefab": "slime", "count": 2 }] }
///     ]
/// }))
/// .unwrap();
/// let nest = world.spawn_with((Transform::from_position([64.0, 32.0].into()), waves));
/// frame(&mut world);
/// let slimes: Vec<Entity> = world.query::<(Entity, &Tag)>().map(|(slime, _)| slime).collect();
/// assert_eq!(slimes.len(), 3, "the first wave at once");
/// for slime in slimes {
///     world.despawn(slime);
/// }
/// for _ in 0..6 {
///     frame(&mut world);
/// }
/// assert_eq!(world.query::<&Tag>().count(), 2, "its clear, its rest, the second");
/// assert_eq!(world.get::<Waves>(nest).unwrap().wave(), 2);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "WavesDef", into = "WavesDef")]
pub struct Waves {
    start: Start,
    at: Option<TagFilter>,
    rest: f32,
    list: Vec<Wave>,
    /// The run, unsaved.
    run: Run,
}

impl Waves {
    /// Whether it has started: at its first step for `spawn`, by a start
    /// for `cue`.
    #[must_use]
    pub fn is_started(&self) -> bool {
        self.run.started
    }

    /// The number of the last wave started, from 1; 0 before the first.
    #[must_use]
    pub fn wave(&self) -> usize {
        self.run.waves.len()
    }

    /// How many waves it holds.
    #[must_use]
    pub fn wave_count(&self) -> usize {
        self.list.len()
    }

    /// Whether every wave has started and cleared, `waves_cleared` sent.
    #[must_use]
    pub fn is_cleared(&self) -> bool {
        self.run.finished
    }

    /// Its members taking part at its last step, over its started waves.
    #[must_use]
    pub fn alive(&self) -> u32 {
        self.run.waves.iter().map(|wave| wave.alive).sum()
    }

    /// One step of `entity`'s run at `frame`: its waves' members counted
    /// from `tally`, its started waves' due members pushed to `due`, each
    /// checked for its clear, then the next wave started when it is due;
    /// its events pushed to `events`.
    fn step(&mut self, entity: Entity, dt: f32, frame: u64, runner: &mut Step<'_>) {
        let run = &mut self.run;
        if run.finished {
            return;
        }
        if !run.started {
            if self.start == Start::Cue {
                return;
            }
            run.started = true;
        }
        let last = run.waves.len().saturating_sub(1);
        let mut last_cleared = false;
        for (index, wave_run) in run.waves.iter_mut().enumerate() {
            wave_run.alive = runner
                .tally
                .iter()
                .find(|&&(by, wave, _)| by == entity && wave as usize == index)
                .map_or(0, |&(.., alive)| alive);
            if wave_run.cleared {
                continue;
            }
            wave_run.elapsed += dt;
            let wave = &self.list[index];
            push_due(entity, index, wave, wave_run, frame, runner.due);
            if wave_run.spawned_all(wave)
                && wave_run.queued_in != Some(frame)
                && wave_run.alive == 0
            {
                wave_run.cleared = true;
                runner
                    .events
                    .push((entity, WAVE_CLEARED, Some(number(index))));
                last_cleared |= index == last;
            }
        }
        if !run.waves.is_empty() {
            run.since_start += dt;
            if let Some(since) = &mut run.since_clear {
                *since += dt;
            }
            if last_cleared {
                run.since_clear = Some(0.0);
            }
        }
        let next = run.waves.len();
        if let Some(wave) = self.list.get(next) {
            let due = next == 0
                || run
                    .since_clear
                    .is_some_and(|since| since >= self.rest - TIME_EPSILON)
                || wave
                    .after
                    .is_some_and(|after| run.since_start >= after - TIME_EPSILON);
            if due {
                run.since_start = 0.0;
                run.since_clear = None;
                runner
                    .events
                    .push((entity, WAVE_STARTED, Some(number(next))));
                let mut wave_run = WaveRun {
                    spawned: vec![0; wave.groups.len()],
                    ..WaveRun::default()
                };
                push_due(entity, next, wave, &mut wave_run, frame, runner.due);
                run.waves.push(wave_run);
            }
        } else if run.waves.iter().all(|wave| wave.cleared) {
            run.finished = true;
            runner.events.push((entity, WAVES_CLEARED, None));
        }
    }
}

/// Wave `index`'s number, from 1, as a cue's amount.
fn number(index: usize) -> f32 {
    (index + 1) as f32
}

/// Pushes `wave`'s members due by its run's time to `due`, each counted
/// spawned, and notes `frame` as the run's queue frame when any is.
fn push_due(
    entity: Entity,
    index: usize,
    wave: &Wave,
    run: &mut WaveRun,
    frame: u64,
    due: &mut Vec<Due>,
) {
    for (group_index, group) in wave.groups.iter().enumerate() {
        let spawned = &mut run.spawned[group_index];
        while *spawned < group.count
            && group.delay + *spawned as f32 * group.interval <= run.elapsed + TIME_EPSILON
        {
            *spawned += 1;
            run.queued_in = Some(frame);
            due.push(Due {
                by: entity,
                wave: index,
                group: group_index,
                prefab: group.prefab.clone(),
            });
        }
    }
}

/// How a schedule starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Start {
    /// At its first step.
    #[default]
    Spawn,
    /// At the step after a start.
    Cue,
}

impl Start {
    fn name(self) -> &'static str {
        match self {
            Self::Spawn => "spawn",
            Self::Cue => "cue",
        }
    }
}

/// A wave: its groups, and when it starts by its own time.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Wave {
    groups: Vec<WaveGroup>,
    /// Seconds from the last wave's start at which it starts, when the
    /// last's clear and rest have not started it first.
    #[serde(default, deserialize_with = "optional_positive")]
    after: Option<f32>,
}

/// A wave's group: `prefab` spawned `count` times, one each `interval`
/// seconds after `delay` from the wave's start.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WaveGroup {
    prefab: String,
    #[serde(default = "one", deserialize_with = "member_count")]
    count: u32,
    #[serde(default, deserialize_with = "non_negative")]
    interval: f32,
    #[serde(default, deserialize_with = "non_negative")]
    delay: f32,
}

fn one() -> u32 {
    1
}

fn one_second() -> f32 {
    1.0
}

/// A group's count: 1 to [`MOST_MEMBERS`].
fn member_count<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    let count = u32::deserialize(deserializer)?;
    if (1..=MOST_MEMBERS).contains(&count) {
        Ok(count)
    } else {
        Err(serde::de::Error::custom(format!(
            "must be 1 to {MOST_MEMBERS} (got {count})"
        )))
    }
}

/// An optional number, finite and above 0.
fn optional_positive<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<f32>, D::Error> {
    #[derive(Deserialize)]
    #[serde(transparent)]
    struct Checked(#[serde(deserialize_with = "positive")] f32);
    Ok(Option::<Checked>::deserialize(deserializer)?.map(|checked| checked.0))
}

/// `components.waves` as a scene writes it.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WavesDef {
    #[serde(default)]
    start: Start,
    #[serde(default)]
    at: Option<TagFilter>,
    #[serde(default = "one_second", deserialize_with = "non_negative")]
    rest: f32,
    waves: Vec<Wave>,
}

impl TryFrom<WavesDef> for Waves {
    type Error = String;

    fn try_from(def: WavesDef) -> Result<Self, Self::Error> {
        let Some(first) = def.waves.first() else {
            return Err("waves: at least one wave".to_owned());
        };
        if first.after.is_some() {
            return Err("waves.0.after: the first wave starts with its schedule".to_owned());
        }
        if let Some(index) = def.waves.iter().position(|wave| wave.groups.is_empty()) {
            return Err(format!("waves.{index}.groups: at least one group"));
        }
        Ok(Self {
            start: def.start,
            at: def.at,
            rest: def.rest,
            list: def.waves,
            run: Run::default(),
        })
    }
}

impl From<Waves> for WavesDef {
    fn from(waves: Waves) -> Self {
        Self {
            start: waves.start,
            at: waves.at,
            rest: waves.rest,
            waves: waves.list,
        }
    }
}

/// The load's checks: `at`'s tags declared and each group's prefab known.
fn check_waves(waves: &Waves, world: &World) -> Result<(), MissingAsset> {
    if let Some(at) = &waves.at {
        at.check(world, "at")?;
    }
    for (index, wave) in waves.list.iter().enumerate() {
        for (group_index, group) in wave.groups.iter().enumerate() {
            world.check_prefab_id(
                &format!("waves.{index}.groups.{group_index}.prefab"),
                &group.prefab,
            )?;
        }
    }
    Ok(())
}

/// A schedule's run: nothing until it starts.
#[derive(Debug, Clone, Default)]
struct Run {
    started: bool,
    /// `waves_cleared` sent: it does nothing more.
    finished: bool,
    /// The started waves, in order.
    waves: Vec<WaveRun>,
    /// Seconds since the last wave started.
    since_start: f32,
    /// Seconds since the last wave cleared, once it has.
    since_clear: Option<f32>,
    /// The turn of the point the next member takes.
    turn: usize,
}

/// A started wave.
#[derive(Debug, Clone, Default)]
struct WaveRun {
    /// Seconds since it started.
    elapsed: f32,
    /// Each group's members queued or given up, in group order.
    spawned: Vec<u32>,
    /// The frame it last queued a member in, whose flush lands it.
    queued_in: Option<u64>,
    /// Its members taking part at the step's count.
    alive: u32,
    /// `wave_cleared` sent.
    cleared: bool,
}

impl WaveRun {
    /// Whether each of `wave`'s groups has spawned all its members.
    fn spawned_all(&self, wave: &Wave) -> bool {
        self.spawned
            .iter()
            .zip(&wave.groups)
            .all(|(&spawned, group)| spawned >= group.count)
    }
}

/// A wave's member: the schedule it came from and its wave's index.
/// Unsaved, so a restored member counts toward no wave.
#[derive(Debug, Clone, Copy)]
struct WaveMember {
    by: Entity,
    wave: u32,
}

/// Starts `entity`'s [`Waves`] at the waves' next run, its first wave at
/// once: what a schedule whose `start` is `cue` waits for, and what the
/// `{ "waves": "start" }` cue action does. Whether it started: a schedule
/// that started or finished ignores it, as does an entity without one.
pub fn start_waves(world: &mut World, entity: Entity) -> bool {
    let Some(waves) = world.get_mut::<Waves>(entity) else {
        return false;
    };
    if waves.run.started || waves.run.finished {
        return false;
    }
    waves.run.started = true;
    true
}

/// The restore hook: every schedule's run starts over by its `start`, and
/// a member the restore left in place, as a restore into a running World
/// does, loses its mark, as one the save brought back has none.
fn start_over(world: &mut World) {
    for waves in world.query_mut::<&mut Waves>() {
        waves.run = Run::default();
    }
    if world.has_any::<WaveMember>() {
        let marked: Vec<Entity> = world
            .query::<(Entity, &WaveMember)>()
            .map(|(member, _)| member)
            .collect();
        for member in marked {
            world.remove_component::<WaveMember>(member);
        }
    }
}

/// Registers the `waves` scene component and [`WAVES`] in the react phase,
/// after the spawner: each step it counts each schedule's members, runs
/// each schedule in the World's order, sends the waves' cue events and
/// queues the members due on the `CommandBuffer`. It does nothing in a
/// World with no schedule, nor without a `CommandBuffer` or a `Time`, whose
/// frames land its members. A restore starts every schedule over.
#[derive(Debug, Default, Clone, Copy)]
pub struct WavesPlugin;

impl Plugin for WavesPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<Waves>(world, "Waves");
        describe_waves(world);
        world.register_component_with_assets(
            SCENE,
            check_waves,
            |waves: Waves, _: &SpawnContext<'_>| (waves,),
        );
        save::on_restore(world, RESTORE_HOOK, start_over);
        let mut runner = Runner::default();
        schedule.add(
            Phase::React.stage(),
            Phase::React.join(system(WAVES, move |world: &mut World| runner.run(world))),
        );
    }
}

/// A member due this step.
struct Due {
    /// Its schedule.
    by: Entity,
    wave: usize,
    group: usize,
    prefab: String,
}

/// What a schedule's step reads and fills.
struct Step<'a> {
    /// The step's members taking part, by schedule and wave.
    tally: &'a [(Entity, u32, u32)],
    due: &'a mut Vec<Due>,
    events: &'a mut Vec<(Entity, &'static str, Option<f32>)>,
}

/// The system's state between steps, kept so a warm step allocates no list.
#[derive(Default)]
struct Runner {
    /// The prefab IDs whose failure was logged.
    warned: HashSet<String>,
    /// The step's members taking part, by schedule and wave.
    tally: Vec<(Entity, u32, u32)>,
    /// The schedules with a point, in the World's order.
    schedules: Vec<((bool, u64), Entity)>,
    due: Vec<Due>,
    events: Vec<(Entity, &'static str, Option<f32>)>,
    /// The entities whose points the queuing schedule's members spawn
    /// at, in order.
    points: Vec<((bool, u64), Entity)>,
}

impl Runner {
    fn run(&mut self, world: &mut World) {
        if !world.has_any::<Waves>() || !world.has_resource::<CommandBuffer>() {
            return;
        }
        let Some((dt, frame)) = world
            .get_resource::<Time>()
            .map(|time| (time.delta(), time.frame()))
        else {
            return;
        };
        self.count_members(world);
        let order = order_of(world);
        self.schedules.clear();
        self.schedules.extend(
            world
                .query::<(Entity, &Waves, Option<&Position>, Option<&Transform>)>()
                .filter(|(.., position, transform)| position.is_some() || transform.is_some())
                .map(|(entity, ..)| (order.key(entity), entity)),
        );
        self.schedules.sort_unstable_by_key(|&(key, _)| key);
        let Self {
            tally,
            schedules,
            due,
            events,
            ..
        } = self;
        for &(_, entity) in schedules.iter() {
            let mut step = Step { tally, due, events };
            world
                .get_mut::<Waves>(entity)
                .unwrap()
                .step(entity, dt, frame, &mut step);
        }
        self.send(world);
        self.queue(world);
    }

    /// Counts the members taking part by schedule and wave.
    fn count_members(&mut self, world: &World) {
        self.tally.clear();
        if !world.has_any::<WaveMember>() {
            return;
        }
        for (member, mark) in world.query::<(Entity, &WaveMember)>() {
            if !takes_part(world, member) {
                continue;
            }
            match self
                .tally
                .iter_mut()
                .find(|(by, wave, _)| *by == mark.by && *wave == mark.wave)
            {
                Some((.., alive)) => *alive += 1,
                None => self.tally.push((mark.by, mark.wave, 1)),
            }
        }
    }

    /// Traces the step's events and pushes each its schedule's cues name.
    fn send(&mut self, world: &mut World) {
        for (entity, event, amount) in self.events.drain(..) {
            trace(world, entity, || TraceKind::Event {
                name: event,
                other: None,
                amount,
            });
            if world.has_resource::<ControllerCues>() && cue_named(world, entity, event) {
                let at = own_point(world, entity).unwrap_or_default();
                world
                    .resource_mut::<ControllerCues>()
                    .0
                    .push(ControllerCue {
                        event,
                        entity,
                        at,
                        amount,
                    });
            }
        }
    }

    /// Queues the step's due members from their schedules, each at its
    /// schedule's next point.
    fn queue(&mut self, world: &mut World) {
        let mut gathered = None;
        for Due {
            by,
            wave,
            group,
            prefab,
        } in self.due.drain(..)
        {
            if gathered != Some(by) {
                gathered = Some(by);
                gather_points(world, by, &mut self.points);
            }
            let Some(waves) = world.get::<Waves>(by) else {
                continue;
            };
            // The member spawns at a point's entity, else its schedule's,
            // and takes its floor under a `Floors` table.
            let place = if self.points.is_empty() {
                by
            } else {
                self.points[waves.run.turn % self.points.len()].1
            };
            let at = own_point(world, place).unwrap_or_default();
            let mark = WaveMember {
                by,
                wave: wave as u32,
            };
            match world
                .prepare_prefab(&prefab, at)
                .map(|prepared| prepared.with((mark,)))
                .map(|prepared| admit(world, &prefab, Some(by), prepared))
            {
                Ok(Ok(prepared)) => {
                    let prepared = on_floor_of(world, place, prepared);
                    world
                        .resource_mut::<CommandBuffer>()
                        .spawn_prefab_from(by, prepared);
                    world.get_mut::<Waves>(by).unwrap().run.turn += 1;
                    trace(world, by, || TraceKind::Spawn { prefab, by: SCENE });
                }
                // Refused at its cap: its group gets it back, to try again
                // at the next step.
                Ok(Err(why)) => {
                    world.get_mut::<Waves>(by).unwrap().run.waves[wave].spawned[group] -= 1;
                    trace(world, by, || TraceKind::Skipped {
                        event: SCENE,
                        action: "spawn",
                        why,
                    });
                }
                Err(err) => {
                    if self.warned.insert(prefab.clone()) {
                        log::error!("Waves: prefab `{prefab}` spawns nothing: {err}");
                    }
                    trace(world, by, || TraceKind::SpawnFailed {
                        prefab,
                        by: SCENE,
                        error: err.to_string(),
                    });
                }
            }
        }
    }
}

/// `entity`'s point: its `Position`, else its `Transform.position`.
fn own_point(world: &World, entity: Entity) -> Option<Vec2> {
    world
        .get::<Position>(entity)
        .map(|position| position.0)
        .or_else(|| {
            world
                .get::<Transform>(entity)
                .map(|transform| transform.position)
        })
}

/// Fills `points` with the entities with a point whose tags pass `by`'s
/// `at`, in the World's order; none without one.
fn gather_points(world: &World, by: Entity, points: &mut Vec<((bool, u64), Entity)>) {
    points.clear();
    let Some(at) = world.get::<Waves>(by).and_then(|waves| waves.at.as_ref()) else {
        return;
    };
    let order = order_of(world);
    points.extend(
        world
            .query::<(Entity, &Tags, Option<&Position>, Option<&Transform>)>()
            .filter(|(_, tags, position, transform)| {
                (position.is_some() || transform.is_some()) && at.matches(Some(tags))
            })
            .map(|(entity, ..)| (order.key(entity), entity)),
    );
    points.sort_unstable_by_key(|&(key, _)| key);
}

impl Inspectable for Waves {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let state = if self.run.finished {
            "cleared".to_owned()
        } else if self.run.started {
            format!("wave {} of {}", self.run.waves.len(), self.list.len())
        } else {
            format!("waiting ({})", self.start.name())
        };
        vec![("state", state), ("alive", self.alive().to_string())]
    }
}

/// The descriptions of `waves`, a wave and a group.
fn describe_waves(world: &mut World) {
    let at_least_zero = || FieldType::F32 {
        min: Bound::Inclusive(0.0),
        max: Bound::Open,
    };
    describe(
        world,
        ComponentDescription::new(
            SCENE,
            "A schedule of waves: each wave's groups spawn their prefabs at the points `at` passes, in turn; a wave clears once its members are gone, and the next starts `rest` after the last clears or at its own `after`; unsaved, a restore starts it over.",
        )
        .field(
            FieldDescription::new(
                "start",
                FieldType::Enum(&["spawn", "cue"]),
                "`spawn` starts the first wave at once; `cue` at the step after a `{ \"waves\": \"start\" }` cue action",
            )
            .default(r#""spawn""#),
        )
        .field(
            FieldDescription::new(
                "at",
                FieldType::Filter,
                "the points members spawn at, by their tags, in entity order and in turn; the entity's own point when left out or when none passes",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "rest",
                at_least_zero(),
                "seconds from the last wave's clear to the next wave's start",
            )
            .default("1.0"),
        )
        .field(FieldDescription::new(
            "waves",
            FieldType::List(Box::new(FieldType::Shape(WAVE))),
            "the waves in order, at least one; `wave_started` and `wave_cleared` carry a wave's number from 1, and `waves_cleared` comes once every wave has cleared",
        ))
        .genre(TOP_DOWN)
        .genre(SHOOTER)
        .sample(r#"{ "waves": [{ "groups": [{ "prefab": "slime", "count": 3, "interval": 0.5 }] }] }"#)
        .roundtrip(round_trip::<Waves>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            WAVE,
            "A wave: its groups, which count from its start.",
        )
        .field(FieldDescription::new(
            "groups",
            FieldType::List(Box::new(FieldType::Shape(WAVE_GROUP))),
            "at least one",
        ))
        .field(
            FieldDescription::new(
                "after",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "seconds from the last wave's start at which it starts if the last's clear and rest have not started it first, so it may overlap the last; never on the first wave",
            )
            .default("null"),
        )
        .sample(r#"{ "groups": [{ "prefab": "slime" }], "after": 20 }"#)
        .roundtrip(round_trip::<Wave>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            WAVE_GROUP,
            "A wave's group: a prefab spawned `count` times, one each `interval` after its `delay`.",
        )
        .field(FieldDescription::new(
            "prefab",
            FieldType::Prefab,
            "what it spawns; the load checks the ID",
        ))
        .field(
            FieldDescription::new(
                "count",
                FieldType::U32 {
                    min: Some(1),
                    max: Some(MOST_MEMBERS),
                },
                "how many members it spawns",
            )
            .default("1"),
        )
        .field(
            FieldDescription::new(
                "interval",
                at_least_zero(),
                "seconds between its members; 0 spawns them together",
            )
            .default("0.0"),
        )
        .field(
            FieldDescription::new(
                "delay",
                at_least_zero(),
                "seconds from the wave's start to its first member",
            )
            .default("0.0"),
        )
        .sample(r#"{ "prefab": "slime", "count": 3, "interval": 0.5 }"#)
        .roundtrip(round_trip::<WaveGroup>),
    );
}

#[cfg(test)]
#[path = "../tests/waves.rs"]
mod tests;
