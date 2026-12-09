//! Weapons: an ability's `weapon` block (P8-11), a bloom that widens its
//! volleys' spread run by run and recovers between, a burst that runs its
//! payload list again at an interval (a skill's `repeats` adding runs), a
//! held trigger's spin-up and its charge levels; the per-entry state they
//! keep in [`Abilities`]' side box, never saved; and the burst's later
//! runs, which the ability tick makes. An ability's `charges` are its
//! magazine, which their `reload` slot empties and refills.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::{Entity, EventQueue, World};

use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, round_trip,
};
use crate::foundation::trace::{TraceKind, trace};
use crate::foundation::{non_negative, positive};
use crate::intent::ability::{
    ABILITY_PAYLOAD, Abilities, AbilityUsed, Payload, PayloadDef, RunOf, Scratch, assert_payload,
    definition, needs_direction, payload_def, payload_of, refuse_points, resolve_target,
    run_payloads, skip, spend_charge,
};
use crate::intent::sheet::Sheet;
use crate::lifecycle::ended::Despawning;
use crate::motion::drive::point_of;

/// The `weapon` shape's name.
pub(crate) const WEAPON: &str = "ability_weapon";
const BLOOM: &str = "weapon_bloom";
const BURST: &str = "weapon_burst";
const CHARGE_LEVEL: &str = "charge_level";

/// The most runs a burst's `count` asks for.
const MAX_BURST: u32 = 16;
/// The most levels a charge has.
const MAX_LEVELS: usize = 8;
/// Seconds between a burst's runs when its data leaves them out, and
/// between a skill's repeats without a burst.
pub(crate) const BURST_INTERVAL: f32 = 0.1;
/// The drift a hold summed from steps may carry against a spin-up or a
/// level's `after`.
pub(crate) const HOLD_SLACK: f32 = 1e-4;

/// Why a burst ended early, traced as a skipped `burst`.
const GONE: &str = "its target is gone";
const REFUSED: &str = "its point is out of range, has no room or is capped";
const EMPTY: &str = "no charge is left";

/// An ability's weapon: a bloom, a burst, a spin-up and charge levels,
/// each optional.
///
/// - **Bloom:** each run widens the ability's volleys' spread by `add`
///   degrees, up to `max`; it falls `recover` degrees a second on the
///   entry's steps with no run. The load needs a `volley` payload.
/// - **Burst:** a use runs its payload list `count` times, `interval`
///   seconds apart: the first at the use, each later one at the ability
///   tick, its target and direction resolved again and a charge spent
///   when the ability has charges (a target gone, a point a use would
///   refuse or no charge left ends it, traced), carrying a skill's snapshot of the use, marked
///   `delivery.repeated`, on its hits (a use without a skill has no
///   snapshot to mark) and sending an [`AbilityUsed`]. A burst makes at
///   most one run a step, so an interval shorter than a step gives one a
///   step. The
///   cost and the cooldown are the use's alone, and the entry refuses a use
///   (`not_ready`) until the burst ends. A skill's
///   [`Stats::REPEATS`](crate::Stats::REPEATS)
///   starts from `count − 1`, so a skill without a burst repeats at
///   0.1 s.
/// - **Spin-up:** seconds a `held` trigger's slot stays down before its
///   first use; a release starts it over.
/// - **Charge:** levels by the seconds a `held` trigger's slot was down,
///   `after` strictly ascending: the release uses the ability with the
///   payload of the highest level the hold reached, and a release before
///   the first does nothing. The ability's own payload stays empty; a use
///   by name fires the level the hold has reached so far, else is refused
///   `not_ready`. [`Abilities::held_for`] reads the hold, for a charge bar.
///
/// Its state, the bloom, the spin's count, the hold and a burst in flight,
/// is the entry's and is never saved: a load starts each over.
///
/// Data form, every part optional:
///
/// ```json
/// {
///   "bloom": { "add": 1.5, "max": 9, "recover": 12 },
///   "burst": { "count": 3, "interval": 0.08 },
///   "spin_up": 0.6,
///   "charge": [{ "after": 0.25, "payload": [{ "spawn": { "prefab": "arrow", "speed": 300 } }] }]
/// }
/// ```
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Ability, Payload, Trigger, Volley, Weapon};
///
/// let carbine = Ability::new()
///     .with_trigger(Trigger::Held("fire".to_string()))
///     .with_payload(Payload::Volley(Box::new(Volley::new("round").with_speed(600.0))))
///     .with_weapon(Weapon::new().with_bloom(1.5, 9.0, 12.0).with_burst(3, 0.125));
/// assert_eq!(carbine.weapon().unwrap().burst(), Some((3, 0.125)));
/// let data = serde_json::to_value(&carbine).unwrap();
/// assert_eq!(data["weapon"]["burst"], serde_json::json!({ "count": 3, "interval": 0.125 }));
/// assert_eq!(serde_json::from_value::<Ability>(data).unwrap(), carbine);
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Weapon {
    bloom: Option<Bloom>,
    burst: Option<Burst>,
    spin_up: f32,
    charge: Vec<ChargeLevel>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Bloom {
    add: f32,
    max: f32,
    recover: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Burst {
    count: u32,
    interval: f32,
}

#[derive(Debug, Clone, PartialEq)]
struct ChargeLevel {
    after: f32,
    payload: Vec<Payload>,
}

impl Weapon {
    /// A weapon with no part yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The weapon, its volleys' spread widened `add` degrees a run up to
    /// `max`, falling `recover` degrees a second on steps with no run.
    ///
    /// # Panics
    ///
    /// When a value is not finite or is below 0.
    #[must_use]
    #[track_caller]
    pub fn with_bloom(mut self, add: f32, max: f32, recover: f32) -> Self {
        assert!(
            [add, max, recover]
                .iter()
                .all(|value| value.is_finite() && *value >= 0.0),
            "Weapon::with_bloom: each value must be finite and >= 0 (got {add}, {max}, {recover})"
        );
        self.bloom = Some(Bloom { add, max, recover });
        self
    }

    /// The weapon, a use running its payload list `count` times, `interval`
    /// seconds apart, at most one run a step.
    ///
    /// # Panics
    ///
    /// When `count` is outside `1..=16` or `interval` is not finite and
    /// above 0.
    #[must_use]
    #[track_caller]
    pub fn with_burst(mut self, count: u32, interval: f32) -> Self {
        assert!(
            (1..=MAX_BURST).contains(&count),
            "Weapon::with_burst: count must be in 1..=16 (got {count})"
        );
        assert!(
            interval.is_finite() && interval > 0.0,
            "Weapon::with_burst: interval must be finite and > 0 (got {interval})"
        );
        self.burst = Some(Burst { count, interval });
        self
    }

    /// The weapon, a `held` trigger's first use waiting until its slot has
    /// been down `seconds`.
    ///
    /// # Panics
    ///
    /// When `seconds` is not finite or is below 0.
    #[must_use]
    #[track_caller]
    pub fn with_spin_up(mut self, seconds: f32) -> Self {
        assert!(
            seconds.is_finite() && seconds >= 0.0,
            "Weapon::with_spin_up: seconds must be finite and >= 0 (got {seconds})"
        );
        self.spin_up = seconds;
        self
    }

    /// The weapon with one more charge level: a release held `after`
    /// seconds or more, short of the next level's, uses `payload`.
    ///
    /// # Panics
    ///
    /// When `after` is not finite, is below 0 or is not above the last
    /// level's, the weapon has 8 levels, `payload` is empty, or a payload's
    /// value is out of range as [`Ability::with_payload`](crate::Ability::with_payload)
    /// says.
    #[must_use]
    #[track_caller]
    pub fn with_charge_level(
        mut self,
        after: f32,
        payload: impl IntoIterator<Item = Payload>,
    ) -> Self {
        assert!(
            after.is_finite() && after >= 0.0,
            "Weapon::with_charge_level: after must be finite and >= 0 (got {after})"
        );
        if let Some(last) = self.charge.last() {
            assert!(
                after > last.after,
                "Weapon::with_charge_level: after must be above the last level's {} (got {after})",
                last.after
            );
        }
        assert!(
            self.charge.len() < MAX_LEVELS,
            "Weapon::with_charge_level: at most 8 levels"
        );
        let payload: Vec<Payload> = payload.into_iter().collect();
        assert!(
            !payload.is_empty(),
            "Weapon::with_charge_level: a level's payload needs at least one"
        );
        for payload in &payload {
            assert_payload(payload, "Weapon::with_charge_level");
        }
        self.charge.push(ChargeLevel { after, payload });
        self
    }

    /// Its bloom's `add`, `max` and `recover`, when it blooms.
    #[must_use]
    pub fn bloom(&self) -> Option<(f32, f32, f32)> {
        self.bloom
            .map(|bloom| (bloom.add, bloom.max, bloom.recover))
    }

    /// Its burst's `count` and `interval`, when it bursts.
    #[must_use]
    pub fn burst(&self) -> Option<(u32, f32)> {
        self.burst.map(|burst| (burst.count, burst.interval))
    }

    /// Seconds of its spin-up; 0 without one.
    #[must_use]
    pub fn spin_up(&self) -> f32 {
        self.spin_up
    }

    /// Its charge levels, each `after` and payload, ascending.
    pub fn charge_levels(&self) -> impl Iterator<Item = (f32, &[Payload])> {
        self.charge
            .iter()
            .map(|level| (level.after, level.payload.as_slice()))
    }

    /// Whether a release picks its payload from charge levels.
    pub(crate) fn charged(&self) -> bool {
        !self.charge.is_empty()
    }

    /// The highest level whose `after` a hold of `hold` seconds reached.
    pub(crate) fn reached(&self, hold: f32) -> Option<u8> {
        self.charge
            .iter()
            .rposition(|level| hold + HOLD_SLACK >= level.after)
            .and_then(|level| u8::try_from(level).ok())
    }

    /// Level `level`'s payload; empty past the last.
    pub(crate) fn level(&self, level: u8) -> &[Payload] {
        self.charge
            .get(usize::from(level))
            .map_or(&[], |level| level.payload.as_slice())
    }

    /// Every level's payloads, in order.
    pub(crate) fn level_payloads(&self) -> impl Iterator<Item = (usize, &[Payload])> {
        self.charge
            .iter()
            .enumerate()
            .map(|(i, level)| (i, level.payload.as_slice()))
    }

    /// Its burst's runs a use asks for, and the seconds between them: with
    /// a sheet `1 + repeats`, from `count − 1`.
    pub(crate) fn runs_of(weapon: Option<&Self>, sheet: Option<&Sheet>) -> (u32, f32) {
        let burst = weapon.and_then(|weapon| weapon.burst);
        let count = burst.map_or(1, |burst| burst.count);
        let interval = burst.map_or(BURST_INTERVAL, |burst| burst.interval);
        let runs = match sheet {
            Some(sheet) => 1 + sheet.count(crate::Stats::REPEATS, count - 1),
            None => count,
        };
        (runs, interval)
    }
}

/// An entry's weapon state, kept in the side box by entry name and never
/// saved (Q9): a load drops a burst in flight, the bloom, the spin's count
/// and a hold.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct WeaponState {
    /// The runs of its payload list so far, while a volley spins.
    pub(crate) runs: u32,
    /// Degrees its volleys' spread is widened by.
    pub(crate) bloom: f32,
    /// Whether a run came since its last tick, which holds the bloom.
    pub(crate) ran: bool,
    /// Seconds its `held` slot has been down; 0 while up.
    pub(crate) hold: f32,
    /// The charge level its last release reached, for the use it asked.
    pub(crate) release: Option<u8>,
    /// A reload asked for, made at its next tick.
    pub(crate) reload: bool,
    /// A burst's later runs, while any are left.
    pub(crate) burst: Option<Box<Pending>>,
}

impl WeaponState {
    /// Whether it holds nothing, so the side box can drop it.
    pub(crate) fn is_idle(&self) -> bool {
        *self == Self::default()
    }
}

/// A burst in flight: its runs left, the seconds to the next, and what
/// each carries.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Pending {
    pub(crate) left: u32,
    pub(crate) next: f32,
    pub(crate) interval: f32,
    /// The charge level whose payload it runs, for a charged use.
    pub(crate) level: Option<u8>,
    /// Whether its next run is a timed use's own, at its wind-up's end: not
    /// repeated, no charge spent and no second [`AbilityUsed`] (redo 8.7).
    pub(crate) own: bool,
    /// Whether it holds its user busy, a timed use's: through its wind-up,
    /// its runs and its recovery, `left` 0 and `next` the recovery's
    /// seconds after the last run.
    pub(crate) holds: bool,
    /// The use's snapshot, marked `delivery.repeated` after its own run.
    pub(crate) sheet: Option<Sheet>,
}

/// One later run of `name`'s burst on `entity`, due this step: its target
/// and direction resolved again, a charge spent when the ability has
/// charges, its payloads carrying the use's snapshot, and an
/// [`AbilityUsed`]; a target gone or no charge left ends the burst,
/// traced as a skipped `burst`, a timed use's recovery still to come.
pub(crate) fn run_burst(world: &mut World, entity: Entity, name: &str, scratch: &mut Scratch) {
    let Some(mut pending) = world
        .get_mut::<Abilities>(entity)
        .and_then(|abilities| abilities.weapon_state_mut(name))
        .and_then(|state| state.burst.take())
    else {
        return;
    };
    // A timed use's recovery is over: its user is free.
    if pending.left == 0 {
        return;
    }
    if !world.is_alive(entity) || world.has::<Despawning>(entity) {
        return;
    }
    let Some((ability_ref, charges)) = world
        .get::<Abilities>(entity)
        .and_then(|abilities| abilities.entry_of(name))
        .map(|(ability, charges)| (ability.clone(), charges))
    else {
        return;
    };
    let Some(ability) = definition(world, &ability_ref).cloned() else {
        return;
    };
    let payload = match (pending.level, ability.weapon()) {
        (Some(level), Some(weapon)) => weapon.level(level),
        _ => ability.payload(),
    };
    let at = point_of(world, entity).unwrap_or(Vec2::ZERO);
    let resolved = resolve_target(world, entity, at, &ability, scratch).filter(|(_, direction)| {
        direction.is_some() || !needs_direction(ability.target(), payload)
    });
    let Some((target, direction)) = resolved else {
        skip(world, entity, "burst", GONE);
        recover(world, entity, name, pending);
        return;
    };
    let run = RunOf {
        entity,
        name,
        ability: &ability,
        payload,
        target,
        direction,
        at,
        sheet: pending.sheet.as_ref(),
    };
    // A point a use would refuse ends it, as a target gone does.
    if refuse_points(world, &run).is_some() {
        skip(world, entity, "burst", REFUSED);
        recover(world, entity, name, pending);
        return;
    }
    // A timed use's own run spent its charge at the use.
    let own = pending.own;
    if !own && let Some(max) = ability.charges().map(|(max, ..)| max) {
        let left = charges.unwrap_or(max);
        if left == 0 {
            skip(world, entity, "burst", EMPTY);
            recover(world, entity, name, pending);
            return;
        }
        spend_charge(world, entity, name, &ability, left);
    }
    run_payloads(world, &run);
    pending.left -= 1;
    if own {
        pending.own = false;
        pending.sheet = pending.sheet.take().map(Sheet::repeated);
    }
    // Its next run at its interval; after the last, a timed use's recovery.
    if pending.left > 0 {
        pending.next += pending.interval;
        if let Some(state) = world
            .get_mut::<Abilities>(entity)
            .and_then(|abilities| abilities.weapon_state_mut(name))
        {
            state.burst = Some(pending);
        }
    } else {
        recover(world, entity, name, pending);
    }
    // The use sent its own run's event.
    if own {
        return;
    }
    let other = (target != entity).then_some(target);
    if let Some(queue) = world.get_resource_mut::<EventQueue<AbilityUsed>>() {
        queue.send(AbilityUsed {
            entity,
            name: name.to_owned(),
            target: other,
            position: at,
        });
    }
    trace(world, entity, || TraceKind::Event {
        name: "ability_used",
        other,
        amount: None,
    });
}

/// A timed use's recovery, after its last run or a run that ended it
/// early (redo 8.7): `pending` kept with `left` 0 and `next` its recovery's
/// seconds on, its user busy until they pass; dropped when none are left,
/// and for a burst that holds no one.
fn recover(world: &mut World, entity: Entity, name: &str, mut pending: Box<Pending>) {
    if !pending.holds {
        return;
    }
    let recovery = pending
        .sheet
        .as_ref()
        .and_then(Sheet::timing)
        .map_or(0.0, |(_, recovery)| recovery);
    pending.left = 0;
    pending.next += recovery;
    if pending.next > 0.0
        && let Some(state) = world
            .get_mut::<Abilities>(entity)
            .and_then(|abilities| abilities.weapon_state_mut(name))
    {
        state.burst = Some(pending);
    }
}

/// The `weapon` block as data writes it, every part optional.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "WeaponFields")]
pub(crate) struct WeaponDef {
    #[serde(skip_serializing_if = "Option::is_none")]
    bloom: Option<BloomDef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    burst: Option<BurstDef>,
    spin_up: f32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    charge: Vec<ChargeLevelDef>,
}

/// The `weapon` block as read, before its levels' checks.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WeaponFields {
    #[serde(default)]
    bloom: Option<BloomDef>,
    #[serde(default)]
    burst: Option<BurstDef>,
    #[serde(default, deserialize_with = "non_negative")]
    spin_up: f32,
    #[serde(default)]
    charge: Vec<ChargeLevelDef>,
}

impl TryFrom<WeaponFields> for WeaponDef {
    type Error = String;

    fn try_from(fields: WeaponFields) -> Result<Self, Self::Error> {
        if fields.charge.len() > MAX_LEVELS {
            return Err(format!(
                "charge: at most 8 levels (got {})",
                fields.charge.len()
            ));
        }
        for (i, level) in fields.charge.iter().enumerate() {
            if level.payload.is_empty() {
                return Err(format!("charge.{i}.payload: at least one"));
            }
            if i > 0 && level.after <= fields.charge[i - 1].after {
                return Err(format!(
                    "charge.{i}.after: {} is not above the last level's {}",
                    level.after,
                    fields.charge[i - 1].after
                ));
            }
        }
        Ok(Self {
            bloom: fields.bloom,
            burst: fields.burst,
            spin_up: fields.spin_up,
            charge: fields.charge,
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BloomDef {
    #[serde(deserialize_with = "non_negative")]
    add: f32,
    #[serde(deserialize_with = "non_negative")]
    max: f32,
    #[serde(deserialize_with = "non_negative")]
    recover: f32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BurstDef {
    #[serde(deserialize_with = "burst_count")]
    count: u32,
    #[serde(default = "burst_interval", deserialize_with = "positive")]
    interval: f32,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChargeLevelDef {
    #[serde(deserialize_with = "non_negative")]
    after: f32,
    payload: Vec<PayloadDef>,
}

fn burst_interval() -> f32 {
    BURST_INTERVAL
}

/// A burst's count, 1 to 16, for `deserialize_with`.
fn burst_count<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    use serde::de::Error as _;
    let count = u32::deserialize(deserializer)?;
    if (1..=MAX_BURST).contains(&count) {
        Ok(count)
    } else {
        Err(D::Error::custom(format!("must be in 1..=16 (got {count})")))
    }
}

impl From<WeaponDef> for Weapon {
    fn from(def: WeaponDef) -> Self {
        Self {
            bloom: def.bloom.map(|bloom| Bloom {
                add: bloom.add,
                max: bloom.max,
                recover: bloom.recover,
            }),
            burst: def.burst.map(|burst| Burst {
                count: burst.count,
                interval: burst.interval,
            }),
            spin_up: def.spin_up,
            charge: def
                .charge
                .into_iter()
                .map(|level| ChargeLevel {
                    after: level.after,
                    payload: level.payload.into_iter().map(payload_of).collect(),
                })
                .collect(),
        }
    }
}

impl From<Weapon> for WeaponDef {
    fn from(weapon: Weapon) -> Self {
        Self {
            bloom: weapon.bloom.map(|bloom| BloomDef {
                add: bloom.add,
                max: bloom.max,
                recover: bloom.recover,
            }),
            burst: weapon.burst.map(|burst| BurstDef {
                count: burst.count,
                interval: burst.interval,
            }),
            spin_up: weapon.spin_up,
            charge: weapon
                .charge
                .into_iter()
                .map(|level| ChargeLevelDef {
                    after: level.after,
                    payload: level.payload.into_iter().map(payload_def).collect(),
                })
                .collect(),
        }
    }
}

/// The weapon's shapes: the block, its bloom, its burst and a charge
/// level.
pub(crate) fn describe_weapon() -> [ComponentDescription; 4] {
    let at_least = |min: f32| FieldType::F32 {
        min: Bound::Inclusive(min),
        max: Bound::Open,
    };
    [
        ComponentDescription::new(
            WEAPON,
            "An ability's weapon: a bloom, a burst, a spin-up and charge levels, each optional. Its state, the bloom, the spin's count, the hold and a burst in flight, is the entry's, never saved.",
        )
        .field(
            FieldDescription::new(
                "bloom",
                FieldType::Shape(BLOOM),
                "each run widens the ability's volleys' spread, recovering between; the load needs a `volley` payload",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "burst",
                FieldType::Shape(BURST),
                "a use runs its payload list again at an interval; a skill's `repeats` starts from its count less 1",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "spin_up",
                at_least(0.0),
                "seconds a `held` trigger's slot stays down before its first use; a release starts it over; the load needs a `held` trigger",
            )
            .default("0.0"),
        )
        .field(
            FieldDescription::new(
                "charge",
                FieldType::List(Box::new(FieldType::Shape(CHARGE_LEVEL))),
                "1 to 8 levels by the seconds a `held` trigger's slot was down, `after` strictly ascending: the release uses the highest level's payload the hold reached, a release before the first nothing; the ability's own `payload` stays empty and the load needs a `held` trigger",
            )
            .default("null"),
        )
        .sample(r#"{ "bloom": { "add": 1.5, "max": 9, "recover": 12 }, "burst": { "count": 3, "interval": 0.125 } }"#)
        .roundtrip(round_trip::<WeaponDef>),
        ComponentDescription::new(BLOOM, "A weapon's bloom: its volleys' spread widened run by run, falling back between.")
            .field(FieldDescription::new(
                "add",
                at_least(0.0),
                "degrees each run widens the spread by",
            ))
            .field(FieldDescription::new(
                "max",
                at_least(0.0),
                "degrees the widening stops at",
            ))
            .field(FieldDescription::new(
                "recover",
                at_least(0.0),
                "degrees a second the widening falls on the entry's steps with no run",
            ))
            .sample(r#"{ "add": 1.5, "max": 9, "recover": 12 }"#)
            .roundtrip(round_trip::<BloomDef>),
        ComponentDescription::new(BURST, "A weapon's burst: a use's payload list run again, its later runs at the ability tick.")
            .field(FieldDescription::new(
                "count",
                FieldType::U32 {
                    min: Some(1),
                    max: Some(MAX_BURST),
                },
                "the runs a use makes, the first at the use; each later one resolves its target and direction again, checks its point as a use does, spends a charge when the ability has charges and carries a skill's snapshot of the use, marked `delivery.repeated`; the entry refuses a use until they end",
            ))
            .field(
                FieldDescription::new(
                    "interval",
                    FieldType::F32 {
                        min: Bound::Exclusive(0.0),
                        max: Bound::Open,
                    },
                    "seconds of game time between runs, at most one a step",
                )
                .default("0.1"),
            )
            .sample(r#"{ "count": 3, "interval": 0.125 }"#)
            .roundtrip(round_trip::<BurstDef>),
        ComponentDescription::new(CHARGE_LEVEL, "A charge level: the payload a release held long enough uses.")
            .field(FieldDescription::new(
                "after",
                at_least(0.0),
                "seconds the slot was down from which the level fires, above the last level's",
            ))
            .field(FieldDescription::new(
                "payload",
                FieldType::List(Box::new(FieldType::Shape(ABILITY_PAYLOAD))),
                "what the release does, in order; at least one",
            ))
            .sample(r#"{ "after": 0.5, "payload": [{ "impulse": 120 }] }"#)
            .roundtrip(round_trip::<ChargeLevelDef>),
    ]
}

#[cfg(test)]
#[path = "../tests/weapon.rs"]
mod tests;
