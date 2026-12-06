//! Threat tables (redo 8.14's second plan, §2.7): `threat_table`, a
//! holder's threats by entity, built from the damage each hit's source
//! deals it, from closeness within a radius and from taunts, each entry
//! halving every half-life; the `threat` system that keeps them in Tick,
//! and [`taunt`], the cue action's write. The mind input `threat_level`
//! reads them. Nothing here is saved.

use serde::{Deserialize, Serialize};
use tungsten_core::{
    Entity, EventCursor, EventQueue, Floors, Inspectable, MissingAsset, Plugin, Schedule,
    SpawnContext, World, floor_of, system,
};

use super::neighbours::{NEIGHBOURS, Neighbours, ensure_crowd};
use super::perception::PERCEIVE;
use super::relations::{WHO_SHAPE, Who, describe_who};
use super::squad::SQUADS;
use crate::damage::health::Damaged;
use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, SHOOTER, describe, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::order_of;
use crate::motion::drive::centre_of;
use crate::motion::slide::step_dt;

/// The scene component.
const THREAT_TABLE: &str = "threat_table";
/// The `threat` system: each table's step in Tick.
pub const THREAT: &str = "threat";
/// The threat a point of damage adds when none is given.
const DAMAGE: f32 = 1.0;
/// Closeness's reach when none is given, px.
const RADIUS: f32 = 96.0;
/// An entry's half-life when none is given, game seconds.
const HALF_LIFE: f32 = 4.0;
/// The entries a table keeps when none is given.
const MOST: u8 = 8;
/// The most entries a table keeps.
const MOST_ENTRIES: u8 = 64;
/// An entry under this goes once a step adds it nothing.
const LEAST: f32 = 0.01;

/// A holder's threat table (redo 8.14's second plan, §2.7): each entity's
/// threat to it, from the damage it deals the holder (`damage` a point; a
/// source gone by the table's step adds nothing), from its closeness while
/// it is an index member (a holder of `top_down_mover`, `perception`,
/// `mind` or `pattern`) within `radius` passing `with` (`near` a second at
/// the holder's centre, falling to 0 at the radius), and from taunts, which
/// put a subject passing `with` on top: the other entries' top + 1, or its
/// own level when higher. Entries halve every `half_life` seconds, one
/// under 0.01 goes once a step adds it nothing, and a full table's new
/// entry replaces its lowest (ties the lowest key) when higher. `near` is
/// off unless given, so a table costs its decay alone between hits.
///
/// Scene name `threat_table`: `{ "damage": 1, "near": 1, "radius": 96,
/// "half_life": 4, "most": 8, "with": { "stance": "hostile" } }`. It is not
/// saved: a load gives it back from its prefab, empty.
///
/// ```
/// use tungsten_kit::ThreatTable;
///
/// let table = ThreatTable::new().with_near(1.0).with_radius(160.0);
/// assert_eq!((table.near(), table.radius(), table.most()), (1.0, 160.0, 8));
/// assert_eq!((table.top(), table.entries().count()), (None, 0));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "ThreatTableDef", into = "ThreatTableDef")]
pub struct ThreatTable {
    damage: f32,
    near: f32,
    radius: f32,
    half_life: f32,
    most: u8,
    with: Option<Who>,
    /// The entries, in the order held.
    entries: Vec<ThreatEntry>,
}

/// An entity's threat, and whether the table's step added to it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ThreatEntry {
    entity: Entity,
    level: f32,
    added: bool,
}

/// A [`ThreatTable`] as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ThreatTableDef {
    #[serde(default = "one")]
    damage: f32,
    #[serde(default)]
    near: f32,
    #[serde(default = "ninety_six")]
    radius: f32,
    #[serde(default = "four")]
    half_life: f32,
    #[serde(default = "eight")]
    most: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    with: Option<Who>,
}

fn one() -> f32 {
    DAMAGE
}

fn ninety_six() -> f32 {
    RADIUS
}

fn four() -> f32 {
    HALF_LIFE
}

fn eight() -> u32 {
    u32::from(MOST)
}

impl TryFrom<ThreatTableDef> for ThreatTable {
    type Error = String;

    fn try_from(def: ThreatTableDef) -> Result<Self, Self::Error> {
        for (field, value) in [("damage", def.damage), ("near", def.near)] {
            if !(value.is_finite() && value >= 0.0) {
                return Err(format!(
                    "{field}: must be finite and at least 0 (got {value})"
                ));
            }
        }
        for (field, value) in [("radius", def.radius), ("half_life", def.half_life)] {
            if !(value.is_finite() && value > 0.0) {
                return Err(format!("{field}: must be finite and above 0 (got {value})"));
            }
        }
        let Some(most) = u8::try_from(def.most)
            .ok()
            .filter(|most| (1..=MOST_ENTRIES).contains(most))
        else {
            return Err(format!(
                "most: must be 1 to {MOST_ENTRIES} (got {})",
                def.most
            ));
        };
        Ok(Self {
            damage: def.damage,
            near: def.near,
            radius: def.radius,
            half_life: def.half_life,
            most,
            with: def.with,
            entries: Vec::new(),
        })
    }
}

impl From<ThreatTable> for ThreatTableDef {
    fn from(table: ThreatTable) -> Self {
        Self {
            damage: table.damage,
            near: table.near,
            radius: table.radius,
            half_life: table.half_life,
            most: u32::from(table.most),
            with: table.with,
        }
    }
}

impl Default for ThreatTable {
    fn default() -> Self {
        Self::new()
    }
}

impl ThreatTable {
    /// A table of `damage` 1, `near` off, `radius` 96 px, `half_life` 4
    /// seconds and at most 8 entries, closeness counting every member.
    #[must_use]
    pub fn new() -> Self {
        Self {
            damage: DAMAGE,
            near: 0.0,
            radius: RADIUS,
            half_life: HALF_LIFE,
            most: MOST,
            with: None,
            entries: Vec::new(),
        }
    }

    /// The table with `damage` threat a point of damage taken.
    ///
    /// # Panics
    ///
    /// When `damage` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_damage(mut self, damage: f32) -> Self {
        assert!(
            damage.is_finite() && damage >= 0.0,
            "ThreatTable::with_damage: damage must be finite and >= 0 (got {damage})"
        );
        self.damage = damage;
        self
    }

    /// The table with `near` threat a second at its holder's centre; 0
    /// turns closeness off.
    ///
    /// # Panics
    ///
    /// When `near` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_near(mut self, near: f32) -> Self {
        assert!(
            near.is_finite() && near >= 0.0,
            "ThreatTable::with_near: near must be finite and >= 0 (got {near})"
        );
        self.near = near;
        self
    }

    /// The table with closeness reaching `radius` px.
    ///
    /// # Panics
    ///
    /// When `radius` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_radius(mut self, radius: f32) -> Self {
        assert!(
            radius.is_finite() && radius > 0.0,
            "ThreatTable::with_radius: radius must be finite and > 0 (got {radius})"
        );
        self.radius = radius;
        self
    }

    /// The table with entries halving every `half_life` game seconds.
    ///
    /// # Panics
    ///
    /// When `half_life` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_half_life(mut self, half_life: f32) -> Self {
        assert!(
            half_life.is_finite() && half_life > 0.0,
            "ThreatTable::with_half_life: half_life must be finite and > 0 (got {half_life})"
        );
        self.half_life = half_life;
        self
    }

    /// The table keeping at most `most` entries.
    ///
    /// # Panics
    ///
    /// When `most` is not 1 to 64.
    #[must_use]
    #[track_caller]
    pub fn with_most(mut self, most: u8) -> Self {
        assert!(
            (1..=MOST_ENTRIES).contains(&most),
            "ThreatTable::with_most: most must be 1 to {MOST_ENTRIES} (got {most})"
        );
        self.most = most;
        self
    }

    /// The table counting the closeness of those `with` passes alone.
    #[must_use]
    pub fn with_who(mut self, with: Who) -> Self {
        self.with = Some(with);
        self
    }

    /// The threat a point of damage taken adds for its source.
    #[must_use]
    pub fn damage(&self) -> f32 {
        self.damage
    }

    /// The threat a second at the holder's centre; 0 when closeness is
    /// off.
    #[must_use]
    pub fn near(&self) -> f32 {
        self.near
    }

    /// The pixels closeness reaches.
    #[must_use]
    pub fn radius(&self) -> f32 {
        self.radius
    }

    /// The game seconds in which an entry halves.
    #[must_use]
    pub fn half_life(&self) -> f32 {
        self.half_life
    }

    /// The entries it keeps at most.
    #[must_use]
    pub fn most(&self) -> u8 {
        self.most
    }

    /// Whom closeness counts; `None`, every member.
    #[must_use]
    pub fn who(&self) -> Option<&Who> {
        self.with.as_ref()
    }

    /// `entity`'s threat; 0 when it holds none.
    #[must_use]
    pub fn level(&self, entity: Entity) -> f32 {
        self.entries
            .iter()
            .find(|entry| entry.entity == entity)
            .map_or(0.0, |entry| entry.level)
    }

    /// The highest threat and its entity, the first held of equals; `None`
    /// when empty.
    #[must_use]
    pub fn top(&self) -> Option<(Entity, f32)> {
        let mut top: Option<(Entity, f32)> = None;
        for entry in &self.entries {
            if top.is_none_or(|(_, level)| entry.level > level) {
                top = Some((entry.entity, entry.level));
            }
        }
        top
    }

    /// `entity`'s threat over the top's, 0 to 1: what `threat_level`
    /// reads; 0 when it holds none.
    #[must_use]
    pub fn share(&self, entity: Entity) -> f32 {
        let level = self.level(entity);
        match self.top() {
            Some((_, top)) if level > 0.0 && top > 0.0 => (level / top).min(1.0),
            _ => 0.0,
        }
    }

    /// The entries, each entity and its threat, in the order held.
    pub fn entries(&self) -> impl Iterator<Item = (Entity, f32)> + '_ {
        self.entries.iter().map(|entry| (entry.entity, entry.level))
    }
}

impl Inspectable for ThreatTable {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let mut entries: Vec<(Entity, f32)> = self.entries().collect();
        entries.sort_by(|a, b| b.1.total_cmp(&a.1));
        let top = if entries.is_empty() {
            "none".to_string()
        } else {
            entries
                .iter()
                .take(3)
                .map(|(entity, level)| format!("{entity} {level:.2}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let with = self
            .with
            .as_ref()
            .map_or_else(String::new, |with| format!(", with {}", with.summary()));
        let rule = format!(
            "damage {}, near {}, radius {}, half-life {}{with}",
            self.damage, self.near, self.radius, self.half_life
        );
        vec![
            ("top", top),
            ("held", format!("{} of {}", self.entries.len(), self.most)),
            ("rule", rule),
        ]
    }
}

/// A hit the step reads: its holder, its source and its amount.
#[derive(Debug, Clone, Copy)]
struct Hit {
    holder: Entity,
    source: Entity,
    amount: f32,
}

/// The `threat` system's state: its cursor on [`Damaged`], the step's hits
/// and the holders, gathered again only after a structural change, as the
/// index gathers its members.
#[derive(Default)]
struct Runner {
    cursor: EventCursor<Damaged>,
    hits: Vec<Hit>,
    holders: Vec<Entity>,
    /// The World's archetype moves, spawns and despawns at the last
    /// gather.
    gathered_at: Option<(u64, u64, u64)>,
}

impl Runner {
    /// One step: the hits since the last read, then each table's step; the
    /// index told whether a `near` table needs it.
    fn run(&mut self, world: &mut World) {
        let any = world.has_any::<ThreatTable>();
        self.hits.clear();
        if let Some(queue) = world.get_resource::<EventQueue<Damaged>>() {
            // Drained when idle too, so a first table reads no old hits.
            let read = self.cursor.read(queue);
            if any {
                self.hits.extend(read.filter_map(|hit| {
                    let source = hit.source?;
                    (hit.amount > 0.0 && source != hit.entity).then_some(Hit {
                        holder: hit.entity,
                        source,
                        amount: hit.amount,
                    })
                }));
            }
        }
        let mut near = false;
        if any {
            self.gather(world);
            let dt = step_dt(world);
            for &holder in &self.holders {
                near |= tick(world, holder, dt, &self.hits);
            }
        }
        if let Some(index) = world.get_resource_mut::<Neighbours>() {
            index.threats = near;
        }
    }

    /// The holders, gathered again when the World's structure changed.
    fn gather(&mut self, world: &World) {
        let counters = world.counters();
        let at = (
            counters.archetype_moves,
            counters.spawned,
            counters.despawned,
        );
        if self.gathered_at != Some(at) {
            self.holders.clear();
            self.holders.extend(
                world
                    .query::<(Entity, &ThreatTable)>()
                    .map(|(holder, _)| holder),
            );
            self.gathered_at = Some(at);
        }
    }
}

/// One step of `holder`'s table: its entries decayed and the gone dropped,
/// then its hits' damage and its closeness added, then the faint ones a
/// step added nothing dropped. Whether its `near` is on.
fn tick(world: &mut World, holder: Entity, dt: f32, hits: &[Hit]) -> bool {
    let Some(table) = world.get_mut::<ThreatTable>(holder) else {
        return false;
    };
    // Taken out while the World is read: no copy.
    let mut entries = std::mem::take(&mut table.entries);
    let table = world.get::<ThreatTable>(holder).expect("held");
    let decay = 0.5_f32.powf(dt / table.half_life);
    entries.retain(|entry| world.is_alive(entry.entity));
    for entry in &mut entries {
        entry.level *= decay;
        entry.added = false;
    }
    if table.damage > 0.0 {
        for hit in hits
            .iter()
            .filter(|hit| hit.holder == holder && world.is_alive(hit.source))
        {
            let by = hit.amount * table.damage;
            write(world, &mut entries, table.most, hit.source, |level| {
                level + by
            });
        }
    }
    let near = table.near > 0.0;
    if near
        && let Some(centre) = centre_of(world, holder)
        && let Some(index) = world.get_resource::<Neighbours>()
        && index.built()
    {
        // Under a `Floors` table, its floor's neighbours alone (redo 8.13).
        let floor = world
            .has_resource::<Floors>()
            .then(|| floor_of(world, holder));
        index.within(centre, table.radius, floor, |member| {
            let closeness = 1.0 - member.centre.distance(centre) / table.radius;
            if member.entity != holder
                && closeness > 0.0
                && table
                    .with
                    .as_ref()
                    .is_none_or(|with| with.matches(world, holder, member.entity))
            {
                let by = table.near * closeness * dt;
                write(world, &mut entries, table.most, member.entity, |level| {
                    level + by
                });
            }
        });
    }
    entries.retain(|entry| entry.added || entry.level >= LEAST);
    world.get_mut::<ThreatTable>(holder).expect("held").entries = entries;
    near
}

/// Writes `of`'s entry by `to` (its level so far, 0 when new), marking it
/// added; a new one, when `most` are held, replaces the lowest (ties the
/// lowest key) when it is higher, else it is dropped.
fn write(
    world: &World,
    entries: &mut Vec<ThreatEntry>,
    most: u8,
    of: Entity,
    to: impl FnOnce(f32) -> f32,
) {
    if let Some(entry) = entries.iter_mut().find(|entry| entry.entity == of) {
        entry.level = to(entry.level);
        entry.added = true;
        return;
    }
    let new = ThreatEntry {
        entity: of,
        level: to(0.0),
        added: true,
    };
    if entries.len() < usize::from(most) {
        entries.push(new);
        return;
    }
    let order = order_of(world);
    let lowest = entries
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            a.level
                .total_cmp(&b.level)
                .then_with(|| order.key(a.entity).cmp(&order.key(b.entity)))
        })
        .map(|(at, entry)| (at, entry.level));
    if let Some((at, level)) = lowest
        && new.level > level
    {
        entries[at] = new;
    }
}

/// Puts `subject` on top of each threat table within `radius` px of its
/// centre but its own whose `with` it passes (§2.7, Q21): its level the
/// other entries' top + 1, or its own when higher, so a taunt repeated on
/// top adds nothing, as the cue action `taunt` does. How many tables it
/// topped; none without a centre.
pub(crate) fn taunt(world: &mut World, subject: Entity, radius: f32) -> usize {
    let Some(at) = centre_of(world, subject) else {
        return 0;
    };
    if !world.has_any::<ThreatTable>() {
        return 0;
    }
    let holders: Vec<Entity> = world
        .query::<(Entity, &ThreatTable)>()
        .filter(|&(holder, table)| {
            holder != subject
                && table
                    .with
                    .as_ref()
                    .is_none_or(|with| with.matches(world, holder, subject))
                && centre_of(world, holder).is_some_and(|centre| centre.distance(at) <= radius)
        })
        .map(|(holder, _)| holder)
        .collect();
    for &holder in &holders {
        let table = world.get_mut::<ThreatTable>(holder).expect("held");
        let mut entries = std::mem::take(&mut table.entries);
        let most = table.most;
        let top = entries
            .iter()
            .filter(|entry| entry.entity != subject)
            .map(|entry| entry.level)
            .fold(0.0, f32::max);
        write(world, &mut entries, most, subject, |level| {
            level.max(top + 1.0)
        });
        world.get_mut::<ThreatTable>(holder).expect("held").entries = entries;
    }
    holders.len()
}

/// The load's check: each tag `with` names declared.
fn check_table(table: &ThreatTable, world: &World) -> Result<(), MissingAsset> {
    match &table.with {
        Some(with) => with.check(world, "with"),
        None => Ok(()),
    }
}

/// Registers `threat_table` and the `threat` system (redo 8.14's second
/// plan, §2.7): in Tick, after the index's build, perception and squads,
/// each table's entries decay, its hits since the last step add their
/// damage and, with `near` on, its members within reach their closeness;
/// a `near` table has the index build from the next step. Idle without a
/// table, its cursor kept current.
#[derive(Debug, Default, Clone, Copy)]
pub struct ThreatPlugin;

impl Plugin for ThreatPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        ensure_crowd(schedule, world);
        register_rows::<ThreatTable>(world, "ThreatTable");
        describe_threat(world);
        world.register_component_with_assets(
            THREAT_TABLE,
            check_table,
            |table: ThreatTable, _: &SpawnContext<'_>| (table,),
        );
        let mut runner = Runner::default();
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(THREAT, move |world: &mut World| runner.run(world)))
                .after(NEIGHBOURS)
                .after_if_present(PERCEIVE)
                .after_if_present(SQUADS),
        );
    }
}

/// The component's description.
fn describe_threat(world: &mut World) {
    describe(
        world,
        ComponentDescription::new(
            THREAT_TABLE,
            "A holder's threats by entity: the damage each deals it, its closeness within `radius` while `near` is on, and taunts, which put a subject passing `with` on top; entries halve every `half_life` seconds, and a full table's new entry replaces its lowest when higher. The mind input `threat_level` reads it. Not saved: a load gives it back empty.",
        )
        .genre(SHOOTER)
        .genre(ARPG)
        .field(
            FieldDescription::new(
                "damage",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "the threat a point of damage taken adds for its source",
            )
            .default("1.0"),
        )
        .field(
            FieldDescription::new(
                "near",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "the threat a second an index member (a holder of `top_down_mover`, `perception`, `mind` or `pattern`) passing `with` adds at the holder's centre, falling to 0 at `radius`; 0 turns closeness off",
            )
            .default("0.0"),
        )
        .field(
            FieldDescription::new(
                "radius",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "the world pixels closeness reaches",
            )
            .default("96.0"),
        )
        .field(
            FieldDescription::new(
                "half_life",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "the game seconds in which an entry halves",
            )
            .default("4.0"),
        )
        .field(
            FieldDescription::new(
                "most",
                FieldType::U32 {
                    min: Some(1),
                    max: Some(u32::from(MOST_ENTRIES)),
                },
                "the entries it keeps at most",
            )
            .default("8"),
        )
        .field(
            FieldDescription::new(
                "with",
                FieldType::Shape(WHO_SHAPE),
                "whom closeness and taunts count, by tags and the holder's stance; none set, anyone",
            )
            .default("null"),
        )
        .sample(r#"{ "near": 1, "radius": 160, "with": { "stance": "hostile" } }"#)
        .roundtrip(round_trip::<ThreatTable>),
    );
    describe_who(world);
}

#[cfg(test)]
#[path = "../tests/threat.rs"]
mod tests;
