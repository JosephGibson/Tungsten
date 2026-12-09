//! Schedules and residents (8.1's third plan, PS-19, PS-20): a resident's
//! day as blocks of places and activities, resolved by world time, so a
//! resident is placed while its room is unloaded and stands at its spot
//! when the room loads. A resident is live in a loaded room, a saved run's
//! spawn of it carrying [`Resident`]; out of one it is a row of
//! [`Residents`], its whole entity taken out
//! ([`take_entity`](tungsten_core::save::take_entity)), or none for one
//! never promoted. Nothing of a row moves while it is out: its place is a
//! function of world time, and a simulated resident keeps its departure
//! time, from which [`catch_up`] runs it in abstract mode once promoted
//! (redo 8.9's second part, §2.9).
//!
//! The order of an area's change (the design's §9.3): its unload hook
//! demotes the residents in it before its record is captured; its load
//! hook promotes those whose place is in it, then catches the area up.

use std::collections::{BTreeMap, BTreeSet};

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::assets::room::{PlaceShape, RoomRegistry};
use tungsten_core::physics::teleport;
use tungsten_core::save::{
    SaveState, Saved, TakenEntity, on_area_load, on_area_unload, on_restore, put_entity,
    take_entity,
};
use tungsten_core::{
    CommandBuffer, DataRegistry, Entity, Floors, MissingAsset, Plugin, PrefabRegistry, Schedule,
    Stage, TilemapInstance, World, set_floor, system,
};

use crate::ai::mind::Mind;
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, describe_kind, describe_shape,
};
use crate::foundation::spans::{MS_PER_HOUR, SimState};
use crate::foundation::stats::valid_stat;
use crate::nav::navigator::{NavGoal, Navigator, navigate};
use crate::sim::clock::SimClock;
use crate::story::travel::destination;

/// The data kinds: a resident's day, and the residents.
pub(crate) const SCHEDULES: &str = "schedules";
pub(crate) const RESIDENTS: &str = "residents";
/// The shapes.
const SCHEDULE: &str = "schedule";
const SCHEDULE_BLOCK: &str = "schedule_block";
const RESIDENT: &str = "resident";
/// The saved names: the live resident's component and the rows.
const RESIDENT_SAVE: &str = "resident";
const RESIDENTS_SAVE: &str = "residents";
/// The hooks' name on the area and restore hooks.
const HOOK: &str = "kit.residents";
/// The most blocks a day holds.
const MOST_BLOCKS: usize = 24;
/// The components that make an entity a place's holder, which a
/// resident's prefab may not name: a resident is a character (redo 8.9's
/// second part, §2.9), whose `sim` its catch-up runs.
const SIMULATING: [&str; 2] = ["space", "contributes"];

/// [`ResidentsPlugin`]'s system, in `PreUpdate` after the systems already
/// there: it works only in a frame whose command buffer is empty, and
/// waits for one.
pub const RESIDENTS_TICK: &str = "residents_tick";

/// A block of a resident's day (8.1's third plan): from `from` to `to`
/// world hours, wrapping past midnight when `to` is below `from`, at
/// `<room>.<place>`, doing an activity (`sleep`, `work`, `leisure` or
/// `any`), which 8.2's choices and 8.9's abstract mode read; a mind's
/// `schedule` input reads `factor`, `[0, 1]`, for an advert outside the
/// activity (redo 8.2's second plan).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduleBlock {
    from: f32,
    to: f32,
    at: String,
    #[serde(default = "any")]
    activity: String,
    #[serde(default = "quarter")]
    factor: f32,
}

fn any() -> String {
    "any".to_owned()
}

fn quarter() -> f32 {
    0.25
}

impl ScheduleBlock {
    /// The hour it begins.
    #[must_use]
    pub fn from(&self) -> f32 {
        self.from
    }

    /// The hour it ends, below `from` for a block past midnight.
    #[must_use]
    pub fn to(&self) -> f32 {
        self.to
    }

    /// Its place, `<room>.<place>`.
    #[must_use]
    pub fn at(&self) -> &str {
        &self.at
    }

    /// Its activity.
    #[must_use]
    pub fn activity(&self) -> &str {
        &self.activity
    }

    /// What a mind's `schedule` input reads for an advert outside its
    /// activity, `[0, 1]`.
    #[must_use]
    pub fn factor(&self) -> f32 {
        self.factor
    }

    /// Whether it holds hour `hour` of the day.
    fn holds(&self, hour: f64) -> bool {
        let (from, to) = (f64::from(self.from), f64::from(self.to));
        if from <= to {
            from <= hour && hour < to
        } else {
            hour >= from || hour < to
        }
    }
}

/// A block's own checks, whatever the calendar: its hours finite and at
/// least 0 and apart, its place `<room>.<place>`, its activity a name.
fn check_block(block: &ScheduleBlock) -> Result<(), String> {
    for (field, hour) in [("from", block.from), ("to", block.to)] {
        if !(hour.is_finite() && hour >= 0.0) {
            return Err(format!("{field}: must be finite and >= 0 (got {hour})"));
        }
    }
    if block.from == block.to {
        return Err(format!(
            "to: {} is its `from`; a block spans some of the day",
            block.to
        ));
    }
    if destination(&block.at).is_none() {
        return Err(format!(
            "at: `{}` is not `<room>.<place>`, each `[a-z][a-z0-9_]*`",
            block.at
        ));
    }
    if !valid_stat(&block.activity) {
        return Err(format!(
            "activity: `{}` is not a name (`[a-z][a-z0-9_]*`)",
            block.activity
        ));
    }
    if !(0.0..=1.0).contains(&block.factor) {
        return Err(format!("factor: must be 0 to 1 (got {})", block.factor));
    }
    Ok(())
}

/// A `schedules` entry (8.1's third plan): a resident's day, 1 to 24
/// blocks, none overlapping another.
///
/// Data form: `{ "blocks": [{ "from": 6, "to": 18, "at": "quay.nets",
/// "activity": "work" }, { "from": 18, "to": 6, "at": "inn.bed",
/// "activity": "sleep" }] }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "ScheduleDef", into = "ScheduleDef")]
pub struct DaySchedule {
    blocks: Vec<ScheduleBlock>,
}

/// A schedule as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScheduleDef {
    blocks: Vec<ScheduleBlock>,
}

impl TryFrom<ScheduleDef> for DaySchedule {
    type Error = String;

    fn try_from(def: ScheduleDef) -> Result<Self, String> {
        if !(1..=MOST_BLOCKS).contains(&def.blocks.len()) {
            return Err(format!(
                "blocks: 1 to {MOST_BLOCKS} blocks (got {})",
                def.blocks.len()
            ));
        }
        for (i, block) in def.blocks.iter().enumerate() {
            check_block(block).map_err(|e| format!("blocks.{i}.{e}"))?;
            if let Some(j) = def.blocks[..i]
                .iter()
                .position(|other| overlap(block, other))
            {
                return Err(format!("blocks.{i}: it overlaps block {j}"));
            }
        }
        Ok(Self { blocks: def.blocks })
    }
}

impl From<DaySchedule> for ScheduleDef {
    fn from(schedule: DaySchedule) -> Self {
        Self {
            blocks: schedule.blocks,
        }
    }
}

/// Whether two blocks share some of the day, each split at midnight.
fn overlap(a: &ScheduleBlock, b: &ScheduleBlock) -> bool {
    let spans = |block: &ScheduleBlock| -> Vec<(f32, f32)> {
        if block.from < block.to {
            vec![(block.from, block.to)]
        } else {
            vec![(block.from, f32::INFINITY), (0.0, block.to)]
        }
    };
    spans(a)
        .iter()
        .any(|&(a0, a1)| spans(b).iter().any(|&(b0, b1)| a0 < b1 && b0 < a1))
}

impl DaySchedule {
    /// Its blocks, in order.
    #[must_use]
    pub fn blocks(&self) -> &[ScheduleBlock] {
        &self.blocks
    }

    /// The block at world time `t` on days of `day_ms`: the one holding its
    /// hour; in a gap, the last to end before it, the day before's when
    /// none has ended that day, so a resident keeps its last place; none
    /// on the first day before any block has ended, where `home` serves.
    #[must_use]
    pub fn block_at(&self, t: u64, day_ms: u64) -> Option<&ScheduleBlock> {
        let day_ms = day_ms.max(1);
        let hour = (t % day_ms) as f64 / MS_PER_HOUR;
        if let Some(block) = self.blocks.iter().find(|block| block.holds(hour)) {
            return Some(block);
        }
        let ended = |block: &&ScheduleBlock| f64::from(block.to) <= hour;
        let by_end = |a: &&ScheduleBlock, b: &&ScheduleBlock| a.to.total_cmp(&b.to);
        match self.blocks.iter().filter(ended).max_by(by_end) {
            Some(block) => Some(block),
            None if t < day_ms => None,
            None => self.blocks.iter().max_by(by_end),
        }
    }

    /// The world time after `t` at which a block next begins or ends.
    pub(crate) fn next_change(&self, t: u64, day_ms: u64) -> u64 {
        let day_ms = day_ms.max(1);
        let day = t - t % day_ms;
        self.blocks
            .iter()
            .flat_map(|block| [block.from, block.to])
            .map(|hour| (f64::from(hour) * MS_PER_HOUR).round() as u64 % day_ms)
            .map(|at| {
                if day + at > t {
                    day + at
                } else {
                    day + day_ms + at
                }
            })
            .min()
            .unwrap_or(t + day_ms)
    }
}

/// The `schedules` kind's check: each block's hours within the day of the
/// World's calendar, and its room and place in the World's rooms when it
/// holds any.
fn check_schedule(schedule: &DaySchedule, world: &World) -> Result<(), MissingAsset> {
    let hours =
        crate::sim::clock::calendar_ahead(world).map_or(24, |calendar| calendar.hours_per_day());
    for (i, block) in schedule.blocks.iter().enumerate() {
        for (field, hour) in [("from", block.from), ("to", block.to)] {
            if f64::from(hour) >= f64::from(hours) {
                return Err(MissingAsset::new(
                    format!("blocks.{i}.{field}"),
                    "hour of the calendar's day",
                    hour.to_string(),
                ));
            }
        }
        check_place(world, &format!("blocks.{i}.at"), &block.at)?;
    }
    Ok(())
}

/// A place's room and ID against the World's rooms, when it holds any.
pub(crate) fn check_place(world: &World, field: &str, at: &str) -> Result<(), MissingAsset> {
    let Some(rooms) = world
        .get_resource::<RoomRegistry>()
        .filter(|rooms| rooms.ids().next().is_some())
    else {
        return Ok(());
    };
    let Some((room, place)) = destination(at) else {
        return Err(MissingAsset::new(field, "`<room>.<place>`", at));
    };
    if rooms.place(room, place).is_none() {
        return Err(MissingAsset::new(field, "room's place", at));
    }
    Ok(())
}

/// A resident as a `residents` entry declares it: its prefab, its
/// schedule and its home, the place it stands before any block has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResidentDecl {
    prefab: String,
    schedule: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    home: Option<String>,
}

/// A `residents` entry (8.1's third plan): residents by key, each key
/// `[a-z][a-z0-9_]*` and declared once in a World.
///
/// Data form: `{ "maren": { "prefab": "maren", "schedule": "maren",
/// "home": "home.bed" } }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    try_from = "BTreeMap<String, ResidentDecl>",
    into = "BTreeMap<String, ResidentDecl>"
)]
pub struct ResidentList(BTreeMap<String, ResidentDecl>);

impl TryFrom<BTreeMap<String, ResidentDecl>> for ResidentList {
    type Error = String;

    fn try_from(map: BTreeMap<String, ResidentDecl>) -> Result<Self, String> {
        for (key, decl) in &map {
            if !valid_stat(key) {
                return Err(format!(
                    "`{key}` is not a resident's key (`[a-z][a-z0-9_]*`)"
                ));
            }
            if let Some(home) = &decl.home
                && destination(home).is_none()
            {
                return Err(format!("{key}.home: `{home}` is not `<room>.<place>`"));
            }
        }
        Ok(Self(map))
    }
}

impl From<ResidentList> for BTreeMap<String, ResidentDecl> {
    fn from(list: ResidentList) -> Self {
        list.0
    }
}

/// The `residents` kind's check: each prefab and schedule there, no prefab
/// naming `space` or `contributes` (its base's included; a `sim` is
/// allowed, which its catch-up runs), and each home in the World's rooms.
fn check_residents(list: &ResidentList, world: &World) -> Result<(), MissingAsset> {
    for (key, decl) in &list.0 {
        world.check_prefab_id(&format!("{key}.prefab"), &decl.prefab)?;
        let scheduled = world
            .get_resource::<DataRegistry>()
            .and_then(|data| data.get::<DaySchedule>(&decl.schedule))
            .is_some();
        if !scheduled {
            return Err(MissingAsset::new(
                format!("{key}.schedule"),
                SCHEDULES,
                decl.schedule.as_str(),
            ));
        }
        if let Some(component) = simulating(world, &decl.prefab) {
            return Err(MissingAsset::new(
                format!("{key}.prefab"),
                "resident's prefab with no `space` or `contributes`: a resident is a character",
                format!("{} (names `{component}`)", decl.prefab),
            ));
        }
        if let Some(home) = &decl.home {
            check_place(world, &format!("{key}.home"), home)?;
        }
    }
    Ok(())
}

/// The first of `space` and `contributes` that `prefab`, or a base it
/// extends, names.
fn simulating(world: &World, prefab: &str) -> Option<&'static str> {
    let prefabs = world.get_resource::<PrefabRegistry>()?;
    let mut at = prefabs.get(prefab);
    for _ in 0..16 {
        let data = at?;
        if let Some(name) = SIMULATING
            .into_iter()
            .find(|name| data.components.contains_key(*name))
        {
            return Some(name);
        }
        at = data.extends.as_deref().and_then(|base| prefabs.get(base));
    }
    None
}

/// A live resident (8.1's third plan): its key. Saved as `resident`, so a
/// row's taken entity, and a room's capture, keep it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resident {
    key: String,
}

impl Resident {
    /// Its key in the World's `residents` entries.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }
}

/// The residents not live (8.1's third plan), a World resource saved as
/// `residents`: per declared key, its taken entity, or none for one never
/// promoted; and the world time each simulated one left at, which its
/// catch-up starts from (redo 8.9's second part, §2.9; none in an older
/// save).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Residents {
    rows: BTreeMap<String, Option<TakenEntity>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    departed: BTreeMap<String, u64>,
    /// The world time the next block changes at; recomputed at each tick
    /// that runs, after a restore and after an area's change; not saved.
    #[serde(skip)]
    next_change: Option<u64>,
    /// The keys warned of, each once; not saved.
    #[serde(skip)]
    warned: BTreeSet<String>,
}

impl PartialEq for Residents {
    /// What a save holds: the rows and their departures.
    fn eq(&self, other: &Self) -> bool {
        self.rows == other.rows && self.departed == other.departed
    }
}

impl Residents {
    /// Each key out of a loaded room, with whether it was ever promoted.
    pub fn rows(&self) -> impl Iterator<Item = (&str, bool)> {
        self.rows
            .iter()
            .map(|(key, taken)| (key.as_str(), taken.is_some()))
    }

    /// Whether `key` is out of a loaded room.
    #[must_use]
    pub fn is_row(&self, key: &str) -> bool {
        self.rows.contains_key(key)
    }
}

/// What [`ResidentsPlugin`] was built with, a World resource.
#[derive(Debug, Clone, Copy, Default)]
struct ResidentSettings {
    on_promote: Option<fn(&mut World, Entity)>,
}

/// Where a resident belongs at a world time.
#[derive(Debug, Clone, PartialEq)]
pub struct Belongs {
    /// The room.
    pub room: String,
    /// The place in it.
    pub place: String,
    /// The activity: its block's, `any` at home.
    pub activity: String,
    /// The place's spot in world pixels, while the room is loaded: a
    /// point, a rect's centre, a route's first stop.
    pub spot: Option<Vec2>,
}

/// Each declared resident, by key, across the World's `residents` entries.
fn declared(world: &World) -> BTreeMap<String, ResidentDecl> {
    let mut all = BTreeMap::new();
    if let Some(data) = world.get_resource::<DataRegistry>() {
        for id in data.ids(RESIDENTS) {
            if let Some(list) = data.get::<ResidentList>(id) {
                for (key, decl) in &list.0 {
                    all.entry(key.clone()).or_insert_with(|| decl.clone());
                }
            }
        }
    }
    all
}

/// World milliseconds in a day of the World's calendar.
pub(crate) fn day_ms(world: &World) -> u64 {
    crate::sim::clock::calendar_ahead(world).map_or(24 * 3_600_000, |calendar| calendar.day_ms())
}

/// The block of `schedule`, a `schedules` entry, at world time `t`: the one
/// holding its hour, else the last before it (8.1's third plan).
#[must_use]
pub fn block_at<'w>(world: &'w World, schedule: &str, t: u64) -> Option<&'w ScheduleBlock> {
    world
        .get_resource::<DataRegistry>()?
        .get::<DaySchedule>(schedule)?
        .block_at(t, day_ms(world))
}

/// Whether `room` is loaded and done loading, its instance live.
fn room_loaded(world: &World, room: &str) -> bool {
    world
        .get_resource::<SaveState>()
        .is_some_and(|state| state.is_loaded(room) && !state.is_loading(room))
        && world
            .get_resource::<RoomRegistry>()
            .and_then(|rooms| rooms.live(room))
            .is_some_and(|instance| world.is_alive(instance))
}

/// Under a [`Floors`] table, `entity` put on the floor of `room`'s place
/// `place`, at whose spot it stands (redo 8.13); nothing without one, or
/// for a place the rooms lack.
fn on_place_floor(world: &mut World, entity: Entity, room: &str, place: &str) {
    if !world.has_resource::<Floors>() {
        return;
    }
    let Some(floor) = world
        .get_resource::<RoomRegistry>()
        .and_then(|rooms| rooms.place(room, place))
        .map(|place| place.floor)
    else {
        return;
    };
    set_floor(world, entity, floor);
}

/// The spot of `room`'s place `place` in world pixels, while it is loaded.
pub(crate) fn spot(world: &World, room: &str, place: &str) -> Option<Vec2> {
    if !room_loaded(world, room) {
        return None;
    }
    let rooms = world.get_resource::<RoomRegistry>()?;
    let origin = world.get::<TilemapInstance>(rooms.live(room)?)?.origin;
    let at = match &rooms.place(room, place)?.shape {
        PlaceShape::Point(point) => *point,
        PlaceShape::Rect { min, size } => *min + *size * 0.5,
        PlaceShape::Route(stops) => *stops.first()?,
        _ => return None,
    };
    Some(origin + at)
}

/// Where resident `key` belongs at world time `t`: its block's place, else
/// its home; `None` for a key no entry declares, or one with neither.
#[must_use]
pub fn belongs(world: &World, key: &str, t: u64) -> Option<Belongs> {
    let decl = declared(world).remove(key)?;
    let block = block_at(world, &decl.schedule, t);
    let (at, activity) = match block {
        Some(block) => (block.at.clone(), block.activity.clone()),
        None => (decl.home.clone()?, any()),
    };
    let (room, place) = destination(&at)?;
    Some(Belongs {
        spot: spot(world, room, place),
        room: room.to_owned(),
        place: place.to_owned(),
        activity,
    })
}

/// The live entity of resident `key`, with its room.
fn live(world: &World, key: &str) -> Option<(Entity, Option<String>)> {
    world
        .query::<(Entity, &Resident)>()
        .find(|(_, resident)| resident.key == key)
        .map(|(entity, _)| {
            let room = world
                .get::<Saved>(entity)
                .and_then(Saved::area)
                .map(str::to_owned);
            (entity, room)
        })
}

/// Why a resident did not move (8.1's third plan).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ResidentError {
    /// The entity is no live resident.
    NotResident,
    /// No `residents` entry declares the key.
    Undeclared(String),
    /// The room is not loaded.
    NotLoaded(String),
    /// The key is live already.
    Live(String),
    /// The take or the put failed.
    Save(String),
}

impl std::fmt::Display for ResidentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResidentError::NotResident => f.write_str("the entity is no live resident"),
            ResidentError::Undeclared(key) => write!(f, "no `residents` entry declares `{key}`"),
            ResidentError::NotLoaded(room) => write!(f, "room `{room}` is not loaded"),
            ResidentError::Live(key) => write!(f, "resident `{key}` is live already"),
            ResidentError::Save(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for ResidentError {}

/// Demotes the live resident `entity` (8.1's third plan): its whole entity
/// taken out into its row, and a simulated one's departure time kept for
/// its catch-up (redo 8.9's second part, §2.9).
///
/// # Errors
///
/// [`ResidentError::NotResident`] for an entity without [`Resident`];
/// [`ResidentError::Save`] as the take refuses.
pub fn demote(world: &mut World, entity: Entity) -> Result<(), ResidentError> {
    let key = world
        .get::<Resident>(entity)
        .map(|resident| resident.key.clone())
        .ok_or(ResidentError::NotResident)?;
    let left = world
        .has::<SimState>(entity)
        .then(|| {
            world
                .get_resource::<SimClock>()
                .filter(|clock| clock.started())
                .map(SimClock::now)
        })
        .flatten();
    // Its run goes with it, unsaved: the status its use applied ends here,
    // quietly as a restore ends one, or the row would hold it with no run
    // to end it; the work it did and the work done on it end too.
    let using = world.get::<Mind>(entity).and_then(|mind| mind.run.using);
    if let Some(serial) = using {
        crate::sim::settle(world, entity);
        crate::damage::effects::end_effect_serial_quietly(world, entity, serial);
    }
    crate::ai::smart::end_work_with(world, entity);
    let taken = match take_entity(world, entity) {
        Ok(taken) => taken,
        Err(err) => {
            // It stays, its use over: its mind chooses again.
            if using.is_some() {
                let _ = crate::ai::mind::rethink(world, entity);
            }
            return Err(ResidentError::Save(err.to_string()));
        }
    };
    let residents = residents_mut(world);
    if let Some(now) = left {
        residents.departed.insert(key.clone(), now);
    }
    residents.rows.insert(key, Some(taken));
    residents.next_change = None;
    Ok(())
}

/// Promotes resident `key` into loaded room `room` (8.1's third plan): its
/// row's entity put there, or, for one never promoted, its prefab spawned
/// saved in the room; then [`Resident`], its spot by its schedule, on the
/// spot's floor under a [`Floors`] table (redo 8.13), and the game's
/// `on_promote` hook. A simulated one is caught up from its
/// departure, at its room's load or after the tick that promoted it (redo
/// 8.9's second part, §2.9).
///
/// # Errors
///
/// [`ResidentError::Undeclared`], [`ResidentError::NotLoaded`],
/// [`ResidentError::Live`], or [`ResidentError::Save`] as the put or the
/// prefab refuses; the row stays on an error.
pub fn promote(world: &mut World, key: &str, room: &str) -> Result<Entity, ResidentError> {
    let decl = declared(world)
        .remove(key)
        .ok_or_else(|| ResidentError::Undeclared(key.to_owned()))?;
    if !room_loaded(world, room) {
        return Err(ResidentError::NotLoaded(room.to_owned()));
    }
    if live(world, key).is_some() {
        return Err(ResidentError::Live(key.to_owned()));
    }
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let here = belongs(world, key, now).filter(|belongs| belongs.room == room);
    let at = here.as_ref().and_then(|belongs| belongs.spot);
    let marker = (Resident {
        key: key.to_owned(),
    },);
    let row = residents_mut(world).rows.get(key).cloned().flatten();
    let entity = if let Some(taken) = &row {
        put_entity(world, Some(room), taken, &marker)
            .map_err(|err| ResidentError::Save(err.to_string()))?
    } else {
        let prepared = world
            .prepare_prefab(&decl.prefab, at.unwrap_or(Vec2::ZERO))
            .map_err(|err| ResidentError::Save(err.to_string()))?;
        prepared.saved(world, Some(room)).with(marker).spawn(world)
    };
    residents_mut(world).rows.remove(key);
    if let Some(here) = &here
        && let Some(at) = here.spot
    {
        teleport(world, entity, at);
        on_place_floor(world, entity, &here.room, &here.place);
    }
    // Its navigator goes after its place, where it stands; one without a
    // navigator reads no schedule here.
    if world.has::<Navigator>(entity)
        && let Some(belongs) = belongs(world, key, now).filter(|belongs| belongs.room == room)
    {
        walk_to(world, entity, &belongs);
    }
    if let Some(hook) = world
        .get_resource::<ResidentSettings>()
        .and_then(|settings| settings.on_promote)
    {
        hook(world, entity);
    }
    if let Some(left) = residents_mut(world).departed.remove(key)
        && world.has::<SimState>(entity)
    {
        crate::sim::activity::arrived(world, entity, left);
    }
    Ok(entity)
}

/// The rows' resource, inserted when the World has none.
fn residents_mut(world: &mut World) -> &mut Residents {
    if !world.has_resource::<Residents>() {
        world.insert_resource(Residents::default());
    }
    world.resource_mut::<Residents>()
}

/// Logs `why` for `key` once a World.
fn warn_once(world: &mut World, key: &str, why: &str) {
    if residents_mut(world).warned.insert(key.to_owned()) {
        log::warn!("residents: `{key}`: {why}");
    }
}

/// The catch-up of `room` at its entry (the design's §9.3 step 2, redo
/// 8.9's second part, §2.9): every sim holder of the room run in abstract
/// mode from its departure to now, a promoted population row from its
/// own, a resident from its row's, the room's restored holders from the
/// room's, which [`PopulationPlugin`](crate::sim::PopulationPlugin)
/// records (without it they stay the live pass's); then each stands at
/// its activity's spot. A holder that never left is the live pass's, and
/// so are the room's own at a second catch-up before it unloads again,
/// the entry after a load among them.
pub fn catch_up(world: &mut World, room: &str) {
    crate::sim::activity::catch_up_area(world, room);
}

/// Every declared resident brought to world time `now`: a live one moved
/// to its block's spot in its room, demoted when its block names another,
/// then promoted there when that room is loaded; a row promoted into a
/// loaded room its block names. `only` limits it to the residents of one
/// room's entry.
fn settle(world: &mut World, now: u64, only: Option<&str>) {
    let keys: Vec<String> = declared(world).into_keys().collect();
    for key in &keys {
        let Some(belongs) = belongs(world, key, now) else {
            continue;
        };
        if let Some((entity, room)) = live(world, key) {
            if only.is_some_and(|only| room.as_deref() != Some(only)) {
                continue;
            }
            // One with a navigator walks: to its place in its room, or to
            // the door toward its block's room, where the tick demotes it;
            // one with a mind is its mind's to walk, its schedule a
            // consideration (redo 8.2's second plan).
            if world.has::<Navigator>(entity) {
                if !world.has::<Mind>(entity) {
                    walk_to(world, entity, &belongs);
                }
                continue;
            }
            if room.as_deref() == Some(belongs.room.as_str()) {
                if let Some(at) = belongs.spot {
                    teleport(world, entity, at);
                    on_place_floor(world, entity, &belongs.room, &belongs.place);
                }
                continue;
            }
            if let Err(err) = demote(world, entity) {
                log::warn!("residents: `{key}`: {err}");
                continue;
            }
        } else {
            residents_mut(world).rows.entry(key.clone()).or_insert(None);
            if only.is_some_and(|only| belongs.room != only) {
                continue;
            }
        }
        if room_loaded(world, &belongs.room)
            && let Err(err) = promote(world, key, &belongs.room)
        {
            log::warn!("residents: `{key}`: {err}");
        }
    }
    // A row the data no longer declares stays, warned once.
    let stale: Vec<String> = residents_mut(world)
        .rows
        .keys()
        .filter(|key| !keys.contains(key))
        .cloned()
        .collect();
    for key in stale {
        warn_once(
            world,
            &key,
            "no `residents` entry declares it now; its row stays",
        );
    }
}

/// `entity`'s navigator sent after `belongs`'s place, unless it already
/// goes there alone.
fn walk_to(world: &mut World, entity: Entity, belongs: &Belongs) {
    let goal = NavGoal::place(format!("{}.{}", belongs.room, belongs.place));
    if world
        .get::<Navigator>(entity)
        .is_some_and(|navigator| navigator.goals() != [goal.clone()])
    {
        navigate(world, entity, goal);
    }
}

/// Each live resident with a navigator that has arrived at a door while its
/// block names another room, in key order, demoted there and promoted into
/// that room when it is loaded: a walk out by the door. Only an arrival at
/// a door gives one, which a complete path alone gives, so a resident short
/// of a door it cannot reach stays live. Runs only while a resident and a
/// navigator are present.
fn leave_by_doors(world: &mut World, now: u64) {
    if !(world.has_any::<Resident>() && world.has_any::<Navigator>()) {
        return;
    }
    let mut leaving: Vec<(String, Entity)> = world
        .query::<(Entity, &Resident, &Navigator)>()
        .filter(|(_, _, navigator)| navigator.door().is_some())
        .map(|(entity, resident, _)| (resident.key.clone(), entity))
        .collect();
    leaving.sort_by(|a, b| a.0.cmp(&b.0));
    for (key, entity) in leaving {
        let Some(belongs) = belongs(world, &key, now) else {
            continue;
        };
        let room = world.get::<Saved>(entity).and_then(Saved::area);
        if room == Some(belongs.room.as_str()) {
            continue;
        }
        if let Err(err) = demote(world, entity) {
            log::warn!("residents: `{key}` at its door: {err}");
            continue;
        }
        if room_loaded(world, &belongs.room)
            && let Err(err) = promote(world, &key, &belongs.room)
        {
            log::warn!("residents: `{key}`: {err}");
        }
    }
}

/// The world time the next block of any resident changes at, after `now`.
fn next_change(world: &World, now: u64) -> u64 {
    let day = day_ms(world);
    let data = world.get_resource::<DataRegistry>();
    declared(world)
        .values()
        .filter_map(|decl| data?.get::<DaySchedule>(&decl.schedule))
        .map(|schedule| schedule.next_change(now, day))
        .min()
        .unwrap_or(u64::MAX)
}

/// [`RESIDENTS_TICK`]: at the first frame whose world time passed the next
/// block change, every resident settled to its block, with the command
/// buffer empty.
fn residents_tick(world: &mut World) {
    let Some(now) = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .map(SimClock::now)
    else {
        return;
    };
    let quiet = world
        .get_resource::<CommandBuffer>()
        .is_none_or(CommandBuffer::is_empty);
    if quiet {
        leave_by_doors(world, now);
        // One a door or a game promoted since, caught up now.
        crate::sim::activity::catch_up_arrivals(world);
    }
    let due = world
        .get_resource::<Residents>()
        .is_none_or(|residents| residents.next_change.is_none_or(|next| now >= next));
    if !due || !quiet {
        return;
    }
    settle(world, now, None);
    crate::sim::activity::catch_up_arrivals(world);
    let next = next_change(world, now);
    residents_mut(world).next_change = Some(next);
}

/// The unload hook: the area's population members taken out into their
/// rows, then every live resident of the area demoted, before its record
/// is captured (the design's §9.3 step 1).
fn on_unload(world: &mut World, area: &str) {
    crate::sim::population::demote_area(world, area);
    let leaving: Vec<Entity> = world
        .query::<(Entity, &Resident, &Saved)>()
        .filter(|(_, _, saved)| saved.area() == Some(area))
        .map(|(entity, ..)| entity)
        .collect();
    for entity in leaving {
        if let Err(err) = demote(world, entity) {
            log::warn!("residents: leaving `{area}`: {err}");
        }
    }
    residents_mut(world).next_change = None;
}

/// The load hook (§9.3 step 2, redo 8.9's second part, §2.9): the area's
/// population rows promoted and its residents settled to their blocks,
/// those whose place is in it promoted; then the area caught up, each
/// holder standing at its activity's spot.
fn on_load(world: &mut World, area: &str) {
    crate::sim::population::promote_area(world, area);
    if let Some(now) = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .map(SimClock::now)
    {
        settle(world, now, Some(area));
    }
    catch_up(world, area);
    residents_mut(world).next_change = None;
}

/// The restore hook: a key both live and a row keeps the live one.
fn on_restored(world: &mut World) {
    let live_keys: Vec<String> = world
        .query::<&Resident>()
        .map(|resident| resident.key.clone())
        .collect();
    let residents = residents_mut(world);
    for key in live_keys {
        if residents.rows.remove(&key).is_some() {
            log::info!("residents: `{key}` was live and a row; the live one stays");
        }
    }
    residents.next_change = None;
}

/// Schedules and residents (8.1's third plan): registers the `schedules`
/// and `residents` kinds, [`Resident`] (saved as `resident`) and
/// [`Residents`] (saved as `residents`), the hooks `kit.residents` on an
/// area's unload and load and on a restore, the `residents` probe and
/// [`RESIDENTS_TICK`]. In [`SimPlugins::set()`](crate::sim::SimPlugins::set)
/// after the spaces.
#[derive(Debug, Clone, Copy, Default)]
pub struct ResidentsPlugin {
    on_promote: Option<fn(&mut World, Entity)>,
}

impl ResidentsPlugin {
    /// The plugin with no promotion hook.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Runs `hook` on each resident as it is promoted, after its place: a
    /// game's own components on a resident's entity.
    #[must_use]
    pub fn on_promote(mut self, hook: fn(&mut World, Entity)) -> Self {
        self.on_promote = Some(hook);
        self
    }
}

impl Plugin for ResidentsPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        world.register_data_kind_with_assets::<DaySchedule>(SCHEDULES, check_schedule);
        world.register_data_kind_with_assets::<ResidentList>(RESIDENTS, check_residents);
        world.register_saved::<Resident>(RESIDENT_SAVE);
        world.register_saved_resource::<Residents>(RESIDENTS_SAVE);
        if !world.has_resource::<Residents>() {
            world.insert_resource(Residents::default());
        }
        world.insert_resource(ResidentSettings {
            on_promote: self.on_promote,
        });
        on_area_unload(world, HOOK, on_unload);
        on_area_load(world, HOOK, on_load);
        on_restore(world, HOOK, on_restored);
        register_probe(world);
        describe_residents(world);
        schedule.add(Stage::PreUpdate, system(RESIDENTS_TICK, residents_tick));
    }
}

/// The `residents` probe: each declared key's room, place, spot, activity
/// and whether it is live.
fn register_probe(world: &mut World) {
    use serde_json::{Value, json};
    if world
        .get_resource::<tungsten_core::script::ScriptHooks>()
        .is_some_and(|hooks| hooks.has_probe(RESIDENTS))
    {
        return;
    }
    world.add_script_probe(
        RESIDENTS,
        "Each resident by key: `{room, place, spot, activity, live}`, `spot` `[x, y]` while its room is loaded.",
        |world, _| {
            let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
            let mut out = serde_json::Map::new();
            for key in declared(world).into_keys() {
                let Some(at) = belongs(world, &key, now) else {
                    continue;
                };
                out.insert(
                    key.clone(),
                    json!({
                        "room": at.room,
                        "place": at.place,
                        "spot": at.spot.map(|spot| [spot.x, spot.y]),
                        "activity": at.activity,
                        "live": live(world, &key).is_some(),
                    }),
                );
            }
            Ok(Value::Object(out))
        },
    );
}

/// The two kinds' descriptions.
fn describe_residents(world: &mut World) {
    describe_kind(
        world,
        SCHEDULES,
        "A `schedule` by ID: a resident's day as blocks of places and activities (8.1's third plan).",
    );
    describe_kind(
        world,
        RESIDENTS,
        "Residents by key, each a `resident`: placed by their schedules while their rooms are unloaded (8.1's third plan).",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            SCHEDULE,
            "A resident's day: 1 to 24 blocks, none overlapping.",
        )
        .field(FieldDescription::new(
            "blocks",
            FieldType::List(Box::new(FieldType::Shape(SCHEDULE_BLOCK))),
            "the blocks; in a gap the last one stands",
        ))
        .sample(r#"{ "blocks": [{ "from": 6, "to": 18, "at": "quay.nets" }] }"#)
        .roundtrip(crate::foundation::describe::round_trip::<DaySchedule>),
    );
    let hour = |name: &'static str, what: &'static str| {
        FieldDescription::new(
            name,
            FieldType::F32 {
                min: Bound::Inclusive(0.0),
                max: Bound::Open,
            },
            what,
        )
    };
    describe_shape(
        world,
        ComponentDescription::new(
            SCHEDULE_BLOCK,
            "A block of a resident's day: its hours, its place and its activity.",
        )
        .field(hour(
            "from",
            "the hour it begins, under the calendar's day; fractional allowed",
        ))
        .field(hour(
            "to",
            "the hour it ends; below `from` for a block past midnight",
        ))
        .field(FieldDescription::new(
            "at",
            FieldType::Text,
            "`<room>.<place>`; the load checks it against the World's rooms when it holds any",
        ))
        .field(
            FieldDescription::new(
                "activity",
                FieldType::Text,
                "`sleep`, `work`, `leisure` or `any`, which choices and abstract catch-up read",
            )
            .default(r#""any""#),
        )
        .field(
            FieldDescription::new(
                "factor",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Inclusive(1.0),
                },
                "what a mind's `schedule` input reads for an advert outside the activity (redo 8.2)",
            )
            .default("0.25"),
        )
        .sample(r#"{ "from": 6, "to": 18, "at": "quay.nets", "activity": "work" }"#)
        .roundtrip(round_trip_block),
    );
    describe_shape(
        world,
        ComponentDescription::new(RESIDENT, "A resident: its prefab, its schedule and its home.")
            .field(FieldDescription::new(
                "prefab",
                FieldType::Prefab,
                "its prefab; one that names `space` or `contributes` is refused (a resident is a character)",
            ))
            .field(FieldDescription::new(
                "schedule",
                FieldType::Data(SCHEDULES),
                "its day; the load checks it",
            ))
            .field(
                FieldDescription::new(
                    "home",
                    FieldType::Text,
                    "`<room>.<place>` it stands at before any block has",
                )
                .default("null"),
            )
            .sample(r#"{ "prefab": "maren", "schedule": "maren" }"#)
            .roundtrip(crate::foundation::describe::round_trip::<ResidentDecl>),
    );
}

/// The `schedule_block` round trip: a block alone, refusing what its
/// schedule's load refuses of it.
fn round_trip_block(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let block: ScheduleBlock = serde_json::from_value(value).map_err(|e| e.to_string())?;
    check_block(&block)?;
    serde_json::to_value(block).map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "../tests/sim_residents.rs"]
mod tests;
