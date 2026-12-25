//! Effects: timed, infinite or instant changes an entity carries, with a
//! periodic payload, stacking, modifiers on its stats and resistances,
//! granted, blocking and suppressing tags, and a transition at the end; the
//! `effects` data kind, the `effects` scene component and the requests that
//! apply them. An effect with an `intensity` is a status (redo 7.10b): an
//! application builds its intensity, which decays, reaches bands and scales
//! its curve; a `fuel` burns one of its holder's stats.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use tungsten_core::assets::data::DataStamp;
use tungsten_core::ecs::lease::LeaseRows;
use tungsten_core::physics::Position;
use tungsten_core::save::{RefCodec, RefReader, RefWriter, SaveOptions};
use tungsten_core::workers;
use tungsten_core::{
    DataRef, DataRegistry, Entity, EventQueue, Inspectable, MissingAsset, Plugin, Schedule,
    SpawnContext, Time, World, system,
};
use tungsten_core::{Light, Transform};

use crate::chemistry::outputs::check_outputs;
use crate::chemistry::queue::{Receiver, StatusList};
use crate::chemistry::rules::check_stimulus;
use crate::chemistry::stimuli::{Named, emit_from};
use crate::chemistry::{CHEMISTRY, Chemistry, Output, queue_status_list_at};
use crate::damage::defense::{Resist, ResistPlaces};
use crate::damage::health::Health;
use crate::damage::pipeline::{DAMAGE_RESOLVE, DamagePart, DamageRequest, HealRequest};
use crate::foundation::curve::{CURVES, Curve, register_curves};
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, PLATFORMER, RPG, TOP_DOWN, describe,
    describe_kind, describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows_with;
use crate::foundation::lines::{Line, Read, TagSet};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::{OrderKeys, order_of};
use crate::foundation::stats::{
    Modifier, STATS_APPLY, StatId, StatPlaces, Stats, check_at_use, value_f64,
};
use crate::foundation::tags::{TagFilter, Tags, check_declared, valid_tag};
use crate::foundation::trace::{TraceKind, trace};
use crate::foundation::{non_negative, optional_non_negative, optional_positive};
use crate::lifecycle::cooldown::Cooldown;
use crate::lifecycle::ended::Despawning;
use crate::lifecycle::hit_stop::Stopped;
use crate::overlap::hit::DamageDef;
use crate::present::looks::{
    EFFECT_LOOK, EFFECT_LOOK_LATE, Look, LookEntry, LookHolders, LookState, describe_looks,
};
use crate::react::cues::{CueLoops, LOOP_FADE, LoopWant, Wanter};
use crate::sim::body::SavedSites;
use crate::sim::pass::SimRuntime;
use crate::sim::{SimClock, SimState};
use crate::{TIME_EPSILON, count_down};

/// [`EffectsPlugin`]'s system that counts effects down and lands their
/// periodic payloads, in the tick phase after
/// [`STATS_APPLY`](crate::STATS_APPLY) when it is registered.
pub const EFFECT_TICK: &str = "effect_tick";

/// [`EffectsPlugin`]'s system that applies the queued requests, in the
/// resolve phase after [`DAMAGE_RESOLVE`](crate::DAMAGE_RESOLVE) when it is
/// registered.
pub const EFFECT_RESOLVE: &str = "effect_resolve";

/// The data kind of effects, and the scene component.
pub(crate) const EFFECTS: &str = "effects";
/// The shapes an effect's fields refer to.
const EFFECT: &str = "effect";
const EFFECT_STACK: &str = "effect_stack";
const EFFECT_SCALE: &str = "effect_scale";
const EFFECT_RESTORE: &str = "effect_restore";
const EFFECT_INTENSITY: &str = "effect_intensity";
const EFFECT_BAND: &str = "effect_band";
/// A drawn band level's shape (redo 8.9).
const DRAWN_AT: &str = "drawn_at";
const EFFECT_FUEL: &str = "effect_fuel";
const EFFECT_EMIT: &str = "effect_emit";
const STAT_MODIFIER: &str = "stat_modifier";
const RESIST_MODIFIER: &str = "resist_modifier";
pub(crate) const MODIFIER: &str = "modifier";

/// The most period elapses one instance lands in a step, as a cooldown
/// bounds its.
const MAX_ELAPSES_PER_STEP: u32 = Cooldown::MAX_ELAPSES_PER_STEP;

/// The names of what a scale reaches, as data writes them.
const INTO_NAMES: &[&str] = &["duration", "periodic", "modifiers"];

/// Whether `name` is a stat name, as `Stats` reads one: `[a-z][a-z0-9_]*`.
fn valid_stat(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|first| first.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// `amount × factor` in `f64`, clamped to `±f32::MAX`.
fn scaled(amount: f32, factor: f64) -> f32 {
    let limit = f64::from(f32::MAX);
    (f64::from(amount) * factor).clamp(-limit, limit) as f32
}

/// How a request on an entity that already carries the effect changes its
/// time left. A match outside this crate needs a wildcard arm, since later
/// policies are additions.
///
/// Data form, snake case: `"refresh"`, `"keep"`, `"extend"`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Refresh {
    /// The time left starts over at the duration.
    #[default]
    Refresh,
    /// The time left stays as it is.
    Keep,
    /// The duration is added to the time left.
    Extend,
}

/// What a timed effect does at its end. A match outside this crate needs
/// a wildcard arm, since later policies are additions.
///
/// Data form, snake case: `"clear"`, `"remove_one"`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Expire {
    /// Every stack ends: the instance leaves with its modifiers and tags.
    #[default]
    Clear,
    /// One stack ends and the time left starts over; the last stack ends
    /// as `clear`.
    RemoveOne,
}

/// What an effect's scale factor reaches: its duration, its damage and heal
/// payload, and its `add` and `pct` modifiers, each when named.
///
/// Data form: `["duration", "periodic", "modifiers"]`, all three by
/// default.
///
/// # Examples
///
/// ```
/// use tungsten_kit::Scaled;
///
/// let payload_only = Scaled::NONE.periodic();
/// assert!(payload_only.scales_periodic() && !payload_only.scales_duration());
/// assert_eq!(Scaled::default(), Scaled::ALL);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Scaled {
    duration: bool,
    periodic: bool,
    modifiers: bool,
}

impl Default for Scaled {
    /// [`ALL`](Self::ALL).
    fn default() -> Self {
        Self::ALL
    }
}

impl Scaled {
    /// Every target: the duration, the payload and the modifiers.
    pub const ALL: Self = Self {
        duration: true,
        periodic: true,
        modifiers: true,
    };
    /// No target: the factor changes nothing.
    pub const NONE: Self = Self {
        duration: false,
        periodic: false,
        modifiers: false,
    };

    /// Also the duration.
    #[must_use]
    pub fn duration(mut self) -> Self {
        self.duration = true;
        self
    }

    /// Also the damage and heal payload, periodic or once.
    #[must_use]
    pub fn periodic(mut self) -> Self {
        self.periodic = true;
        self
    }

    /// Also the `add` and `pct` modifiers.
    #[must_use]
    pub fn modifiers(mut self) -> Self {
        self.modifiers = true;
        self
    }

    /// Whether the duration is scaled.
    #[must_use]
    pub fn scales_duration(self) -> bool {
        self.duration
    }

    /// Whether the payload is scaled.
    #[must_use]
    pub fn scales_periodic(self) -> bool {
        self.periodic
    }

    /// Whether the modifiers are scaled.
    #[must_use]
    pub fn scales_modifiers(self) -> bool {
        self.modifiers
    }

    /// The names it holds, as data writes them.
    fn names(self) -> Vec<IntoName> {
        let mut names = Vec::new();
        if self.duration {
            names.push(IntoName::Duration);
        }
        if self.periodic {
            names.push(IntoName::Periodic);
        }
        if self.modifiers {
            names.push(IntoName::Modifiers);
        }
        names
    }
}

/// One target of a scale, as data names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum IntoName {
    Duration,
    Periodic,
    Modifiers,
}

impl FromIterator<IntoName> for Scaled {
    fn from_iter<I: IntoIterator<Item = IntoName>>(names: I) -> Self {
        names.into_iter().fold(Self::NONE, |into, name| match name {
            IntoName::Duration => into.duration(),
            IntoName::Periodic => into.periodic(),
            IntoName::Modifiers => into.modifiers(),
        })
    }
}

/// An effect's definition: what it does to the entity it is applied to,
/// for how long. Timed (`duration` above 0), infinite (none) or instant
/// (0, or a scaled duration of 0): an instant effect lands its payload and
/// queues its `on_expire`, and keeps no instance, so its modifiers and tags
/// do nothing. Its
/// `damage`, periodic ([`with_periodic`](crate::DamageRequest::with_periodic),
/// so it passes the target's invulnerability window and starts none) and
/// its `heal` land at the end of each `period`, or once at the application
/// without one, from the instance's source. Its modifiers go on the
/// target's [`Stats`] and [`Resist`] per stack, under the source
/// `effect#<serial>`, and leave with it; its `grant` tags go into the
/// target's [`Tags`] and leave when no instance grants them and the entity
/// did not carry them before; a target carrying a `blocked_by` tag refuses
/// it. A `restore` raises the base of one of the target's stats with each
/// payload, by its amount times the payload's factor as `heal` takes it, up
/// to the value of the stat its `max` names, at once in the tick, since an
/// ability's cost reads the base; a base at or above that cap is left
/// alone. While the target carries a `suppressed_by` tag, a running instance
/// holds: its time left and its period wait, no payload lands and it cannot
/// end, while its modifiers and tags stay. A `scale` turns the request's scale into a factor through a curve
/// whose every `y` is at least 0, which multiplies what
/// [`Scaled`] names; a timed end applies `on_expire` to the target from
/// the same source.
///
/// An `intensity` makes it a status, the ARPG design's §5.2 model: an
/// instance holds an intensity in `(0, max]`, which an application builds
/// by its request's amount times its status effect
/// ([`EffectRequest::with_amount`]), capped at `max`, refreshing its time
/// by `stack.refresh` and keeping one stack; each step takes `decay` a
/// second off, inside its lifetime, and at 0 it has run out, an expiry. Its
/// `bands` grant their tags while the intensity is at least their `at`, by
/// the same ownership as `grant`; its `scale` curve reads the intensity, not
/// the request's scale, so its modifiers follow it from the step it changes
/// and its payload at each tick. A `fuel` drains one of its holder's stat
/// bases by `rate` a second while an instance runs: at 0, or on a holder
/// without that stat, it has run out.
///
/// Data form, an entry of the `effects` kind or an effect in place; every
/// field optional:
///
/// ```json
/// {
///   "duration": 3, "period": 0.5,
///   "damage": { "elemental.fire": 1 }, "heal": 0,
///   "stack": { "limit": 3, "refresh": "extend", "expire": "remove_one" },
///   "modifiers": [{ "stat": "move_speed", "modifier": { "pct": -0.2 } }],
///   "resist": [{ "tag": "digital", "modifier": { "mul": 2 } }],
///   "grant": ["status.burning"], "blocked_by": ["status.wet"],
///   "restore": { "stat": "mana", "amount": 1.5, "max": "max_mana" },
///   "suppressed_by": ["casting"],
///   "scale": { "curve": "burn_scale", "into": ["duration", "periodic"] },
///   "on_expire": "thawed",
///   "intensity": { "max": 4, "decay": 0.5 },
///   "bands": [{ "at": 1, "grant": ["status.smoking"] }, { "at": 3, "grant": ["status.ablaze"] }],
///   "fuel": { "stat": "oil", "rate": 1 }
/// }
/// ```
///
/// `damage` a number or declared damage types to amounts; a `restore` names
/// its three fields, its amount above 0; `bands` need an `intensity`, their
/// `at` strictly ascending in `(0, max]`; a `fuel`'s rate is above 0; the
/// load checks the damage types, the tags, the curve (every `y` at least 0)
/// and the `on_expire` effect.
///
/// # Examples
///
/// ```
/// use tungsten_core::DataRef;
/// use tungsten_kit::{Effect, Expire, Modifier, Refresh, Scaled};
///
/// let burning = Effect::new()
///     .with_duration(3.0)
///     .with_period(0.5)
///     .with_typed_damage("elemental.fire", 1.0)
///     .with_grant(["status.burning"])
///     .with_stack(3, Refresh::Extend, Expire::RemoveOne)
///     .with_modifier("move_speed", Modifier::Pct(-0.2))
///     .with_scale(DataRef::by_id("burn_scale"), Scaled::NONE.periodic());
/// assert_eq!((burning.duration(), burning.period()), (Some(3.0), Some(0.5)));
/// assert_eq!(burning.damage(), 1.0);
/// assert_eq!(burning.stack_limit(), 3);
/// assert!(!burning.is_instant() && Effect::new().with_duration(0.0).is_instant());
/// let data = serde_json::to_value(&burning).unwrap();
/// assert_eq!(data["grant"], serde_json::json!(["status.burning"]));
/// assert_eq!(data["scale"]["into"], serde_json::json!(["periodic"]));
/// assert_eq!(serde_json::from_value::<Effect>(data).unwrap(), burning);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "EffectDef", into = "EffectDef")]
pub struct Effect {
    duration: Option<f32>,
    period: Option<f32>,
    damage: DamageDef,
    heal: f32,
    limit: u32,
    refresh: Refresh,
    expire: Expire,
    /// In order.
    modifiers: Vec<(String, Line)>,
    resist: Vec<ResistChange>,
    /// Sorted and deduplicated.
    grant: Vec<String>,
    blocked_by: Vec<String>,
    /// Its restore, or a sim status's parts, which takes none (redo 8.9):
    /// one slot, so an effect is no larger for them.
    restore: RestoreSlot,
    /// Sorted and deduplicated.
    suppressed_by: Vec<String>,
    scale: Option<(DataRef<Curve>, Scaled)>,
    on_expire: Option<DataRef<Effect>>,
    intensity: Option<Intensity>,
    /// Strictly ascending by `at`, inside `(0, max]`.
    bands: Vec<Band>,
    fuel: Option<Fuel>,
    /// Run on the holder when an instance ends.
    on_end: Vec<Output>,
    emit: Option<Emit>,
    /// What an instance shows on its holder; a band's replaces it.
    look: Option<Look>,
}

/// A status's intensity: the most an instance holds, and what a second
/// takes off.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Intensity {
    max: f32,
    /// What a second takes off; a sim status's signed rate a world hour
    /// when `sim` (redo 8.9).
    decay: f32,
    /// Whether it is a sim status's: an intensity the sim moves by its
    /// rate in world time, its `duration` slot its hours.
    sim: bool,
}

/// An effect's restore, or a sim status's parts, which takes no payload:
/// one slot, the size of the restore alone (redo 8.9).
#[derive(Debug, Clone, PartialEq)]
enum RestoreSlot {
    None,
    Restore(Restore),
    Sim(Box<SimParts>),
}

/// A sim status's parts beyond a status's (redo 8.9): each band's, by
/// band, and its impairment of its site.
#[derive(Debug, Clone, PartialEq, Default)]
struct SimParts {
    bands: Vec<SimBand>,
    /// What it takes off its site's capacities, in `[0, 1]`, times its
    /// factor when its scale names the modifiers and its holder's strength.
    impair: f32,
}

/// A sim status band's parts: its drawn level's greatest, its exit and
/// its lines.
#[derive(Debug, Clone, PartialEq, Default)]
struct SimBand {
    drawn: Option<f32>,
    exit: Vec<Output>,
    lines: Vec<(String, Line)>,
}

impl RestoreSlot {
    fn restore(&self) -> Option<&Restore> {
        match self {
            RestoreSlot::Restore(restore) => Some(restore),
            _ => None,
        }
    }
}

/// One band of a status: the tags it grants while the intensity is at least
/// `at`.
#[derive(Debug, Clone, PartialEq)]
struct Band {
    /// Its level; a sim status's drawn band's least.
    at: f32,
    /// Sorted and deduplicated.
    grant: Vec<String>,
    /// Run on the holder each time the intensity reaches it from below.
    enter: Vec<Output>,
    /// The look that replaces the effect's while this band is the highest
    /// its intensity holds.
    look: Option<Look>,
}

/// A fuel: the holder's stat an instance burns, and how much a second.
#[derive(Debug, Clone, PartialEq)]
struct Fuel {
    stat: String,
    rate: f32,
}

/// An emission: every `period` of an instance's life its holder sends
/// `stimulus` of `amount` (times the instance's factor) to every chemistry
/// receiver within `radius` of it but itself.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Emit {
    pub(crate) stimulus: String,
    pub(crate) amount: f32,
    pub(crate) radius: f32,
    pub(crate) period: f32,
}

/// One change an effect makes to the target's resistance to a tag: a line
/// on its factor, scoped or not, a modifier on its floor, or both.
#[derive(Debug, Clone, PartialEq)]
struct ResistChange {
    tag: String,
    line: Option<Line>,
    floor: Option<Modifier>,
}

/// A restore payload: the stat it raises, by how much a payload, and the
/// stat whose value caps it.
#[derive(Debug, Clone, PartialEq)]
struct Restore {
    stat: String,
    amount: f32,
    max: String,
}

impl Default for Effect {
    /// [`new`](Self::new).
    fn default() -> Self {
        Self::new()
    }
}

/// `names` checked as tag names, sorted and deduplicated.
fn tag_list(method: &str, names: impl IntoIterator<Item = impl Into<String>>) -> Vec<String> {
    let mut names: Vec<String> = names.into_iter().map(Into::into).collect();
    for name in &names {
        assert!(
            valid_tag(name),
            "{method}: `{name}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
        );
    }
    names.sort();
    names.dedup();
    names
}

impl Effect {
    /// An infinite effect that does nothing: no payload, no modifier, no
    /// tag, one stack.
    #[must_use]
    pub fn new() -> Self {
        Self {
            duration: None,
            period: None,
            damage: DamageDef::Number(0.0),
            heal: 0.0,
            limit: 1,
            refresh: Refresh::Refresh,
            expire: Expire::Clear,
            modifiers: Vec::new(),
            resist: Vec::new(),
            grant: Vec::new(),
            blocked_by: Vec::new(),
            restore: RestoreSlot::None,
            suppressed_by: Vec::new(),
            scale: None,
            on_expire: None,
            intensity: None,
            bands: Vec::new(),
            fuel: None,
            on_end: Vec::new(),
            emit: None,
            look: None,
        }
    }

    /// The effect, lasting `seconds` of game time; 0 is instant.
    ///
    /// # Panics
    ///
    /// When `seconds` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_duration(mut self, seconds: f32) -> Self {
        assert!(
            seconds.is_finite() && seconds >= 0.0,
            "Effect::with_duration: seconds must be finite and >= 0 (got {seconds})"
        );
        self.duration = Some(seconds);
        self
    }

    /// The effect, landing its payload at the end of each `seconds` of game
    /// time.
    ///
    /// # Panics
    ///
    /// When `seconds` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_period(mut self, seconds: f32) -> Self {
        assert!(
            seconds.is_finite() && seconds > 0.0,
            "Effect::with_period: seconds must be finite and > 0 (got {seconds})"
        );
        self.period = Some(seconds);
        self
    }

    /// The effect, with an untyped payload of `amount`, in place of any
    /// typed one.
    ///
    /// # Panics
    ///
    /// When `amount` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_damage(mut self, amount: f32) -> Self {
        assert!(
            amount.is_finite() && amount >= 0.0,
            "Effect::with_damage: amount must be finite and >= 0 (got {amount})"
        );
        self.damage = DamageDef::Number(amount);
        self
    }

    /// The effect, with `amount` of the damage type `kind` in its payload,
    /// added or replaced; an untyped payload gives way to the typed one. An
    /// amount of 0 is no part: it removes the type, and a payload left with
    /// no type is untyped 0, as the data form has it.
    ///
    /// # Panics
    ///
    /// When `kind` is not a tag name, or `amount` is not finite and at
    /// least 0.
    #[must_use]
    #[track_caller]
    pub fn with_typed_damage(mut self, kind: &str, amount: f32) -> Self {
        assert!(
            valid_tag(kind),
            "Effect::with_typed_damage: `{kind}` is not a damage type (`[a-z][a-z0-9_]*` segments joined by dots)"
        );
        assert!(
            amount.is_finite() && amount >= 0.0,
            "Effect::with_typed_damage: amount must be finite and >= 0 (got {amount})"
        );
        let mut parts = match std::mem::replace(&mut self.damage, DamageDef::Number(0.0)) {
            DamageDef::Typed(parts) => parts,
            DamageDef::Number(_) => BTreeMap::new(),
        };
        if amount > 0.0 {
            parts.insert(kind.to_owned(), amount);
        } else {
            parts.remove(kind);
        }
        self.damage = if parts.is_empty() {
            DamageDef::Number(0.0)
        } else {
            DamageDef::Typed(parts)
        };
        self
    }

    /// The effect, healing `amount` with each payload.
    ///
    /// # Panics
    ///
    /// When `amount` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_heal(mut self, amount: f32) -> Self {
        assert!(
            amount.is_finite() && amount >= 0.0,
            "Effect::with_heal: amount must be finite and >= 0 (got {amount})"
        );
        self.heal = amount;
        self
    }

    /// The effect, stacking up to `limit` times, a request on an entity
    /// that carries it changing its time left by `refresh`, and a timed end
    /// doing `expire`.
    ///
    /// # Panics
    ///
    /// When `limit` is 0.
    #[must_use]
    #[track_caller]
    pub fn with_stack(mut self, limit: u32, refresh: Refresh, expire: Expire) -> Self {
        assert!(limit >= 1, "Effect::with_stack: limit must be at least 1");
        self.limit = limit;
        self.refresh = refresh;
        self.expire = expire;
        self
    }

    /// The effect, putting `modifier` on the target's stat `stat` per
    /// stack, after its earlier modifiers.
    ///
    /// # Panics
    ///
    /// When `stat` is not `[a-z][a-z0-9_]*` or the modifier's value is not
    /// finite.
    #[must_use]
    #[track_caller]
    pub fn with_modifier(mut self, stat: &str, modifier: Modifier) -> Self {
        assert!(
            valid_stat(stat),
            "Effect::with_modifier: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
        );
        assert!(
            modifier.is_finite(),
            "Effect::with_modifier: {stat}: the modifier must be finite (got {modifier:?})"
        );
        self.modifiers.push((stat.to_owned(), Line::new(modifier)));
        self
    }

    /// The effect, putting `line` on the target's stat `stat` per stack,
    /// after its earlier modifiers: an unscoped line as
    /// [`with_modifier`](Self::with_modifier) puts it, a scoped one kept
    /// for the target's reads in context
    /// ([`Stats::add_line`](crate::Stats::add_line)).
    ///
    /// # Panics
    ///
    /// When `stat` is not `[a-z][a-z0-9_]*`, or a line on a stat spent at
    /// a use waits for the hit.
    #[must_use]
    #[track_caller]
    pub fn with_line(mut self, stat: &str, line: Line) -> Self {
        assert!(
            valid_stat(stat),
            "Effect::with_line: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
        );
        if let Err(error) = check_at_use(stat, line.scope()) {
            panic!("Effect::with_line: {error}");
        }
        self.modifiers.push((stat.to_owned(), line));
        self
    }

    /// The effect, putting `modifier` on the target's resistance to the
    /// damage tag `tag` per stack, after its earlier ones.
    ///
    /// # Panics
    ///
    /// When `tag` is not a tag name or the modifier's value is not finite.
    #[must_use]
    #[track_caller]
    pub fn with_resist(mut self, tag: &str, modifier: Modifier) -> Self {
        assert!(
            valid_tag(tag),
            "Effect::with_resist: `{tag}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
        );
        assert!(
            modifier.is_finite(),
            "Effect::with_resist: {tag}: the modifier must be finite (got {modifier:?})"
        );
        self.resist.push(ResistChange {
            tag: tag.to_owned(),
            line: Some(Line::new(modifier)),
            floor: None,
        });
        self
    }

    /// The effect, putting `line` on the target's resistance to `tag` per
    /// stack, after its earlier ones: an unscoped line as
    /// [`with_resist`](Self::with_resist) puts it, a scoped one read only in
    /// a hit whose context passes it ([`Resist::add_line`]).
    ///
    /// # Panics
    ///
    /// When `tag` is not a tag name.
    #[must_use]
    #[track_caller]
    pub fn with_resist_line(mut self, tag: &str, line: Line) -> Self {
        assert!(
            valid_tag(tag),
            "Effect::with_resist_line: `{tag}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
        );
        self.resist.push(ResistChange {
            tag: tag.to_owned(),
            line: Some(line),
            floor: None,
        });
        self
    }

    /// The effect, putting `modifier` on the floor of the target's
    /// resistance to `tag` per stack ([`Resist::add_floor_modifier`]).
    ///
    /// # Panics
    ///
    /// When `tag` is not a tag name or the modifier's value is not finite.
    #[must_use]
    #[track_caller]
    pub fn with_resist_floor(mut self, tag: &str, modifier: Modifier) -> Self {
        assert!(
            valid_tag(tag),
            "Effect::with_resist_floor: `{tag}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
        );
        assert!(
            modifier.is_finite(),
            "Effect::with_resist_floor: {tag}: the modifier must be finite (got {modifier:?})"
        );
        self.resist.push(ResistChange {
            tag: tag.to_owned(),
            line: None,
            floor: Some(modifier),
        });
        self
    }

    /// The effect, also granting `tags` to the target while an instance
    /// runs.
    ///
    /// # Panics
    ///
    /// When a name is not a tag name.
    #[must_use]
    #[track_caller]
    pub fn with_grant(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut names = std::mem::take(&mut self.grant);
        names.extend(tags.into_iter().map(Into::into));
        self.grant = tag_list("Effect::with_grant", names);
        self
    }

    /// The effect, also refused by a target that carries any of `tags`.
    ///
    /// # Panics
    ///
    /// When a name is not a tag name.
    #[must_use]
    #[track_caller]
    pub fn with_blocked_by(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut names = std::mem::take(&mut self.blocked_by);
        names.extend(tags.into_iter().map(Into::into));
        self.blocked_by = tag_list("Effect::with_blocked_by", names);
        self
    }

    /// The effect, raising the target's base of `stat` by `amount` with each
    /// payload, times the payload's factor, up to the value of the stat
    /// `max`: mana that regenerates to `max_mana`.
    ///
    /// # Panics
    ///
    /// When `stat` or `max` is not `[a-z][a-z0-9_]*`, or `amount` is not
    /// finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_restore(mut self, stat: &str, amount: f32, max: &str) -> Self {
        for name in [stat, max] {
            assert!(
                valid_stat(name),
                "Effect::with_restore: `{name}` is not a stat name (`[a-z][a-z0-9_]*`)"
            );
        }
        assert!(
            amount.is_finite() && amount > 0.0,
            "Effect::with_restore: amount must be finite and > 0 (got {amount})"
        );
        self.restore = RestoreSlot::Restore(Restore {
            stat: stat.to_owned(),
            amount,
            max: max.to_owned(),
        });
        self
    }

    /// The effect, holding a running instance while its target carries any
    /// of `tags`: time and period wait, no payload lands, nothing ends.
    ///
    /// # Panics
    ///
    /// When a name is not a tag name.
    #[must_use]
    #[track_caller]
    pub fn with_suppressed_by(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut names = std::mem::take(&mut self.suppressed_by);
        names.extend(tags.into_iter().map(Into::into));
        self.suppressed_by = tag_list("Effect::with_suppressed_by", names);
        self
    }

    /// The effect, scaled: `curve` at the request's scale is the factor,
    /// which multiplies what `into` names. The load refuses a curve with a
    /// `y` below 0.
    #[must_use]
    pub fn with_scale(mut self, curve: DataRef<Curve>, into: Scaled) -> Self {
        self.scale = Some((curve, into));
        self
    }

    /// The effect, applying `effect` to the target from the same source
    /// when a timed instance ends.
    #[must_use]
    pub fn with_on_expire(mut self, effect: DataRef<Effect>) -> Self {
        self.on_expire = Some(effect);
        self
    }

    /// The effect as a status: an intensity of at most `max`, which an
    /// application builds and which `decay` a second wears down, the
    /// instance running out at 0.
    ///
    /// # Panics
    ///
    /// When `max` is not finite and above 0, `decay` is not finite and at
    /// least 0, or a band already added lies above `max`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tungsten_core::{DataRef, Plugin, Schedule, World};
    /// use tungsten_kit::{Effect, EffectRequest, Effects, EffectsPlugin};
    ///
    /// let mut world = World::new();
    /// let mut schedule = Schedule::new();
    /// EffectsPlugin.build(&mut schedule, &mut world);
    /// let crate_ = world.spawn();
    /// let burning = DataRef::inline(Effect::new().with_intensity(4.0, 0.5));
    /// for _ in 0..3 {
    ///     EffectRequest::new(crate_, burning.clone()).with_amount(1.5).apply(&mut world);
    /// }
    /// let instance = world.get::<Effects>(crate_).unwrap().instances().next().unwrap();
    /// assert_eq!((instance.intensity(), instance.stacks()), (Some(4.0), 1), "capped, one stack");
    /// ```
    #[must_use]
    #[track_caller]
    pub fn with_intensity(mut self, max: f32, decay: f32) -> Self {
        assert!(
            max.is_finite() && max > 0.0,
            "Effect::with_intensity: max must be finite and > 0 (got {max})"
        );
        assert!(
            decay.is_finite() && decay >= 0.0,
            "Effect::with_intensity: decay must be finite and >= 0 (got {decay})"
        );
        if let Some(band) = self.bands.last() {
            assert!(
                band.at <= max,
                "Effect::with_intensity: a band at {} lies above max {max}",
                band.at
            );
        }
        self.intensity = Some(Intensity {
            max,
            decay,
            sim: false,
        });
        if let RestoreSlot::Sim(_) = self.restore {
            self.restore = RestoreSlot::None;
        }
        self
    }

    /// The effect as a sim status (redo 8.9): an intensity up to `max`
    /// moving by `rate` a world hour, signed, which the sim's span engine
    /// advances in world time, ending at 0 and held at its max. A sim status
    /// takes no `decay`, duration, period, fuel, emission or payload, which
    /// count game seconds a skip never passes; [`with_hours`](Self::with_hours)
    /// gives it a world-time duration. Only a holder the sim runs takes one:
    /// a request on a target with no `sim` component, or in a World with no
    /// sim clock, is [`Applied::Ignored`], since nothing would move or end it.
    ///
    /// # Panics
    ///
    /// When `max` is not finite and above 0, `rate` is not finite, or a band
    /// lies above `max`.
    #[must_use]
    #[track_caller]
    pub fn with_sim_intensity(mut self, max: f32, rate: f32) -> Self {
        assert!(
            rate.is_finite(),
            "Effect::with_sim_intensity: rate must be finite (got {rate})"
        );
        assert!(
            self.restore.restore().is_none(),
            "Effect::with_sim_intensity: a sim status carries no restore"
        );
        self = self.with_intensity(max, 0.0);
        if let Some(intensity) = &mut self.intensity {
            intensity.decay = rate;
            intensity.sim = true;
        }
        self.restore = RestoreSlot::Sim(Box::new(SimParts {
            bands: vec![SimBand::default(); self.bands.len()],
            impair: 0.0,
        }));
        self
    }

    /// The sim status, impairing its site by `impair` (redo 8.9): a sited
    /// instance takes `impair`, times its factor when its scale names the
    /// modifiers and its holder's `status_strength`, off each capacity its
    /// site shares in, at most the site's whole share.
    ///
    /// # Panics
    ///
    /// When `impair` is not in `[0, 1]`, or the effect is no sim status.
    #[must_use]
    #[track_caller]
    pub fn with_impair(mut self, impair: f32) -> Self {
        assert!(
            (0.0..=1.0).contains(&impair),
            "Effect::with_impair: impair must be in [0, 1] (got {impair})"
        );
        let RestoreSlot::Sim(parts) = &mut self.restore else {
            panic!(
                "Effect::with_impair: impairment is a sim status's; call with_sim_intensity first"
            );
        };
        parts.impair = impair;
        self
    }

    /// What a sim status takes off its site's capacities, before its factor
    /// and strength; 0 for any other effect.
    #[must_use]
    pub fn impair(&self) -> f32 {
        match &self.restore {
            RestoreSlot::Sim(parts) => parts.impair,
            _ => 0.0,
        }
    }

    /// The sim status, ending `hours` world hours after its application,
    /// times its holder's [`Stats::STATUS_DURATION`] (redo 8.9).
    ///
    /// # Panics
    ///
    /// When `hours` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_hours(mut self, hours: f32) -> Self {
        assert!(
            hours.is_finite() && hours > 0.0,
            "Effect::with_hours: hours must be finite and > 0 (got {hours})"
        );
        assert!(
            self.is_sim_status(),
            "Effect::with_hours: hours are a sim status's; call with_sim_intensity first"
        );
        self.duration = Some(hours);
        self
    }

    /// Whether it is a sim status: an intensity with a `rate` (redo 8.9).
    #[must_use]
    pub fn is_sim_status(&self) -> bool {
        self.intensity.is_some_and(|intensity| intensity.sim)
    }

    /// Whether an instance of it leaves its holder's tick nothing to do
    /// (redo 8.11, KP10): a sim status, which the sim moves, that no tag
    /// holds and that shows no look, its own or a band's.
    pub(crate) fn passes_quietly(&self) -> bool {
        self.is_sim_status()
            && self.suppressed_by.is_empty()
            && self.look.is_none()
            && self.bands.iter().all(|band| band.look.is_none())
    }

    /// A sim status's rate a world hour; `None` for any other effect.
    #[must_use]
    pub fn sim_rate(&self) -> Option<f32> {
        self.intensity
            .and_then(|intensity| intensity.sim.then_some(intensity.decay))
    }

    /// A sim status's world-time duration in world hours, when it has one.
    #[must_use]
    pub fn hours(&self) -> Option<f32> {
        if self.is_sim_status() {
            self.duration
        } else {
            None
        }
    }

    /// A sim status's parts of band `band`.
    fn sim_band(&self, band: usize) -> Option<&SimBand> {
        match &self.restore {
            RestoreSlot::Sim(parts) => parts.bands.get(band),
            _ => None,
        }
    }

    /// The number of its bands.
    pub(crate) fn band_count(&self) -> usize {
        self.bands.len()
    }

    /// Band `band`'s fixed level, a drawn band's least, and a drawn band's
    /// greatest.
    pub(crate) fn band_level(&self, band: usize) -> (f32, Option<f32>) {
        (
            self.bands[band].at,
            self.sim_band(band).and_then(|parts| parts.drawn),
        )
    }

    /// What band `band` runs on its holder when a sim status's intensity
    /// falls below it.
    pub(crate) fn band_exit(&self, band: usize) -> Option<&[Output]> {
        self.sim_band(band).map(|parts| parts.exit.as_slice())
    }

    /// A sim status's band `band`'s lines.
    pub(crate) fn band_lines(&self, band: usize) -> &[(String, Line)] {
        self.sim_band(band)
            .map_or(&[], |parts| parts.lines.as_slice())
    }

    /// Whether its factor reaches its modifiers, which then follow its
    /// intensity.
    pub(crate) fn scales_modifiers(&self) -> bool {
        self.scales(Scaled::scales_modifiers)
    }

    /// Whether it puts any line on its holder's stats or resistances.
    pub(crate) fn has_lines(&self) -> bool {
        !(self.modifiers.is_empty() && self.resist.is_empty())
    }

    /// The effect, granting `tags` while its intensity is at least `at`.
    ///
    /// # Panics
    ///
    /// When the effect has no intensity yet, `at` is not finite, above 0,
    /// at most its max and above the last band's, or a name is not a tag
    /// name.
    #[must_use]
    #[track_caller]
    pub fn with_band(mut self, at: f32, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let Some(intensity) = self.intensity else {
            panic!("Effect::with_band: the effect has no intensity; call with_intensity first");
        };
        assert!(
            at.is_finite() && at > 0.0 && at <= intensity.max,
            "Effect::with_band: at must be finite and in (0, {}] (got {at})",
            intensity.max
        );
        if let Some(last) = self.bands.last() {
            assert!(
                at > last.at,
                "Effect::with_band: at must be above the last band's {} (got {at})",
                last.at
            );
        }
        self.bands.push(Band {
            at,
            grant: tag_list("Effect::with_band", tags),
            enter: Vec::new(),
            look: None,
        });
        if let RestoreSlot::Sim(parts) = &mut self.restore {
            parts.bands.push(SimBand::default());
        }
        self
    }

    /// The effect, showing `look` on its holder while an instance runs
    /// (redo 7.10p): a tint, an overlay and a glow by the instance's share,
    /// a status's intensity over its max or another effect's stacks over
    /// its limit. Data form `"look"`.
    #[must_use]
    pub fn with_look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    /// The effect, its band at `at` showing `look` in place of the
    /// effect's while that band is the highest its intensity holds. Data
    /// form, a band's `"look"`.
    ///
    /// # Panics
    ///
    /// When the effect has no band at `at`.
    #[must_use]
    #[track_caller]
    pub fn with_band_look(mut self, at: f32, look: Look) -> Self {
        let Some(band) = self.bands.iter_mut().find(|band| band.at == at) else {
            panic!("Effect::with_band_look: no band at {at}");
        };
        band.look = Some(look);
        self
    }

    /// Its look, if any.
    #[must_use]
    pub fn look(&self) -> Option<&Look> {
        self.look.as_ref()
    }

    /// The look `instance` shows, the band it is from (`None` for the
    /// effect's own) and its share.
    pub(crate) fn look_of(&self, instance: &EffectInstance) -> Option<(&Look, Option<usize>, f32)> {
        let share = match (self.intensity, instance.intensity) {
            (Some(intensity), Some(at)) => at / intensity.max,
            _ => instance.stacks as f32 / self.limit.max(1) as f32,
        }
        .clamp(0.0, 1.0);
        let reached = self.bands_reached(instance.intensity);
        if let Some(look) = reached
            .checked_sub(1)
            .and_then(|band| self.bands[band].look.as_ref())
        {
            return Some((look, Some(reached - 1), share));
        }
        self.look.as_ref().map(|look| (look, None, share))
    }

    /// The effect, burning its holder's stat `stat` by `rate` a second
    /// while an instance runs; at 0, or on a holder without the stat, it
    /// has run out.
    ///
    /// # Panics
    ///
    /// When `stat` is not `[a-z][a-z0-9_]*` or `rate` is not finite and
    /// above 0.
    #[must_use]
    #[track_caller]
    pub fn with_fuel(mut self, stat: &str, rate: f32) -> Self {
        assert!(
            valid_stat(stat),
            "Effect::with_fuel: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
        );
        assert!(
            rate.is_finite() && rate > 0.0,
            "Effect::with_fuel: rate must be finite and > 0 (got {rate})"
        );
        self.fuel = Some(Fuel {
            stat: stat.to_owned(),
            rate,
        });
        self
    }

    /// The effect, its holder emitting the chemistry stimulus `stimulus` of
    /// `amount` (times the instance's factor) to every receiver within
    /// `radius` of it but itself, every `period` of an instance's life, on
    /// a clock counted as the payload's period is and saved with it,
    /// credited to the instance's source.
    ///
    /// # Panics
    ///
    /// When `stimulus` is not a tag name or `amount`, `radius` or `period`
    /// is not finite and above 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use tungsten_kit::Effect;
    ///
    /// let burning = Effect::new().with_intensity(4.0, 0.5).with_emit("heat", 1.0, 50.0, 0.25);
    /// let data = serde_json::to_value(&burning).unwrap();
    /// assert_eq!(data["emit"]["radius"], 50.0);
    /// ```
    #[must_use]
    #[track_caller]
    pub fn with_emit(mut self, stimulus: &str, amount: f32, radius: f32, period: f32) -> Self {
        assert!(
            valid_tag(stimulus),
            "Effect::with_emit: `{stimulus}` is not a stimulus name (`[a-z][a-z0-9_]*` segments joined by dots)"
        );
        for (field, value) in [("amount", amount), ("radius", radius), ("period", period)] {
            assert!(
                value.is_finite() && value > 0.0,
                "Effect::with_emit: {field} must be finite and > 0 (got {value})"
            );
        }
        self.emit = Some(Emit {
            stimulus: stimulus.to_owned(),
            amount,
            radius,
            period,
        });
        self
    }

    /// Whether a step does nothing to an instance but count its time left:
    /// no period, emission, fuel or intensity runs, no tag holds it and it
    /// shows no look, so [`EFFECT_TICK`] counts it in place.
    fn only_counts(&self) -> bool {
        self.period.is_none()
            && self.emit.is_none()
            && self.fuel.is_none()
            && self.intensity.is_none()
            && self.suppressed_by.is_empty()
            && self.look.is_none()
            && self.bands.iter().all(|band| band.look.is_none())
    }

    /// Its emission, when it has one.
    pub(crate) fn emission(&self) -> Option<&Emit> {
        self.emit.as_ref()
    }

    /// How long it lasts: `None` for an infinite effect, 0 for an instant
    /// one.
    #[must_use]
    pub fn duration(&self) -> Option<f32> {
        if self.is_sim_status() {
            None
        } else {
            self.duration
        }
    }

    /// Whether it lands and ends at the application, at a factor of 1; a
    /// scale that makes the duration 0 does the same.
    #[must_use]
    pub fn is_instant(&self) -> bool {
        self.duration() == Some(0.0)
    }

    /// The seconds between its payloads, when it has a period.
    #[must_use]
    pub fn period(&self) -> Option<f32> {
        self.period
    }

    /// Its payload's damage, a typed payload's parts summed.
    #[must_use]
    pub fn damage(&self) -> f32 {
        self.damage.total()
    }

    /// Its payload's heal.
    #[must_use]
    pub fn heal(&self) -> f32 {
        self.heal
    }

    /// The most stacks an instance holds.
    #[must_use]
    pub fn stack_limit(&self) -> u32 {
        self.limit
    }

    /// How a request on an entity that carries it changes its time left.
    #[must_use]
    pub fn refresh(&self) -> Refresh {
        self.refresh
    }

    /// What a timed end does.
    #[must_use]
    pub fn expire(&self) -> Expire {
        self.expire
    }

    /// Its stat modifiers, in order, each line's modifier.
    pub fn modifiers(&self) -> impl Iterator<Item = (&str, Modifier)> {
        self.modifiers
            .iter()
            .map(|(stat, line)| (stat.as_str(), line.modifier()))
    }

    /// Its stat lines with their filters, in order.
    pub fn lines(&self) -> impl Iterator<Item = (&str, &Line)> {
        self.modifiers
            .iter()
            .map(|(stat, line)| (stat.as_str(), line))
    }

    /// Its resistance modifiers, in order, each line's modifier.
    pub fn resist(&self) -> impl Iterator<Item = (&str, Modifier)> {
        self.resist.iter().filter_map(|change| {
            change
                .line
                .as_ref()
                .map(|line| (change.tag.as_str(), line.modifier()))
        })
    }

    /// Its resistance lines with their filters, in order.
    pub fn resist_lines(&self) -> impl Iterator<Item = (&str, &Line)> {
        self.resist
            .iter()
            .filter_map(|change| change.line.as_ref().map(|line| (change.tag.as_str(), line)))
    }

    /// Its modifiers on resistance floors, in order.
    pub fn resist_floors(&self) -> impl Iterator<Item = (&str, Modifier)> {
        self.resist
            .iter()
            .filter_map(|change| change.floor.map(|floor| (change.tag.as_str(), floor)))
    }

    /// The tags it grants, sorted.
    #[must_use]
    pub fn grant(&self) -> &[String] {
        &self.grant
    }

    /// The tags that refuse it, sorted.
    #[must_use]
    pub fn blocked_by(&self) -> &[String] {
        &self.blocked_by
    }

    /// Its restore, when it has one: the stat it raises, the amount a
    /// payload and the stat whose value caps it.
    #[must_use]
    pub fn restore(&self) -> Option<(&str, f32, &str)> {
        self.restore
            .restore()
            .map(|restore| (restore.stat.as_str(), restore.amount, restore.max.as_str()))
    }

    /// The tags that hold a running instance, sorted.
    #[must_use]
    pub fn suppressed_by(&self) -> &[String] {
        &self.suppressed_by
    }

    /// Its scale curve and what the factor reaches, when it has one.
    #[must_use]
    pub fn scale(&self) -> Option<(&DataRef<Curve>, Scaled)> {
        self.scale.as_ref().map(|(curve, into)| (curve, *into))
    }

    /// The effect a timed end applies, when it has one.
    #[must_use]
    pub fn on_expire(&self) -> Option<&DataRef<Effect>> {
        self.on_expire.as_ref()
    }

    /// A status's intensity: its max and its decay a second; `None` for an
    /// effect that is no status.
    #[must_use]
    pub fn intensity(&self) -> Option<(f32, f32)> {
        self.intensity.map(|intensity| {
            let decay = if intensity.sim { 0.0 } else { intensity.decay };
            (intensity.max, decay)
        })
    }

    /// Its bands, lowest first: each one's `at` and the tags it grants.
    pub fn bands(&self) -> impl Iterator<Item = (f32, &[String])> {
        self.bands
            .iter()
            .map(|band| (band.at, band.grant.as_slice()))
    }

    /// Its fuel, when it has one: the stat it burns and the rate a second.
    #[must_use]
    pub fn fuel(&self) -> Option<(&str, f32)> {
        self.fuel
            .as_ref()
            .map(|fuel| (fuel.stat.as_str(), fuel.rate))
    }

    /// What it runs on its holder when an instance ends: run out, worn
    /// out, its fuel spent, removed or ended; an instant effect's when it
    /// lands, which expires it at once.
    #[must_use]
    pub fn on_end(&self) -> &[Output] {
        &self.on_end
    }

    /// What band `band` runs on its holder each time the intensity reaches
    /// it from below.
    pub(crate) fn band_enter(&self, band: usize) -> Option<&[Output]> {
        self.bands.get(band).map(|band| band.enter.as_slice())
    }

    /// How many of its bands an intensity of `intensity` reaches; none
    /// without one.
    pub(crate) fn bands_reached(&self, intensity: Option<f32>) -> usize {
        intensity.map_or(0, |intensity| {
            self.bands
                .iter()
                .take_while(|band| intensity >= band.at)
                .count()
        })
    }

    /// Whether the factor reaches `pick`'s target.
    fn scales(&self, pick: fn(Scaled) -> bool) -> bool {
        self.scale.as_ref().is_some_and(|(_, into)| pick(*into))
    }

    /// The duration an instance applied at `factor` takes.
    pub(crate) fn scaled_duration(&self, factor: f32) -> Option<f32> {
        self.duration().map(|duration| {
            if self.scales(Scaled::scales_duration) {
                scaled(duration, f64::from(factor)).max(0.0)
            } else {
                duration
            }
        })
    }

    /// The payload's factor at `factor`.
    fn payload_factor(&self, factor: f32) -> f64 {
        if self.scales(Scaled::scales_periodic) {
            f64::from(factor)
        } else {
            1.0
        }
    }

    /// The damage request of one payload on `target` from `source`, at
    /// `factor`: periodic, with no position, knockback or crit; `None`
    /// when the payload holds no damage.
    fn damage_request(
        &self,
        target: Entity,
        source: Option<Entity>,
        factor: f64,
    ) -> Option<DamageRequest> {
        let mut request = match &self.damage {
            DamageDef::Number(amount) if *amount > 0.0 => {
                DamageRequest::new(target, scaled(*amount, factor))
            }
            DamageDef::Number(_) => return None,
            DamageDef::Typed(parts) => DamageRequest::from_parts(
                target,
                parts.iter().map(|(name, &amount)| {
                    DamagePart::new(scaled(amount, factor)).with_tags(Tags::new([name.as_str()]))
                }),
            ),
        };
        request = request.with_periodic(true);
        if let Some(source) = source {
            request = request.with_source(source);
        }
        Some(request)
    }

    /// The damage request of one period of a fixed rate, `amount`: shared
    /// over the payload's types in their proportions (an untyped payload's
    /// one part), periodic and typed, so the source's conversion leaves it
    /// as it is; the rate is fixed, so the payload factor (the scale curve
    /// on the periodic payload, the intensity) leaves it too. `None` when
    /// it comes to nothing.
    fn rated_request(
        &self,
        target: Entity,
        source: Option<Entity>,
        amount: f32,
    ) -> Option<DamageRequest> {
        if amount <= 0.0 {
            return None;
        }
        let total: f64 = match &self.damage {
            DamageDef::Typed(parts) => parts.values().map(|&share| f64::from(share)).sum(),
            DamageDef::Number(_) => 0.0,
        };
        let mut request = match &self.damage {
            DamageDef::Typed(parts) if total > 0.0 => DamageRequest::from_parts(
                target,
                parts.iter().map(|(name, &share)| {
                    let part = (f64::from(amount) * f64::from(share) / total) as f32;
                    DamagePart::new(part).with_tags(Tags::new([name.as_str()]))
                }),
            ),
            _ => DamageRequest::new(target, amount),
        };
        request = request.with_periodic(true).typed();
        if let Some(source) = source {
            request = request.with_source(source);
        }
        Some(request)
    }

    /// The heal request of one payload; `None` when it heals nothing.
    fn heal_request(
        &self,
        target: Entity,
        source: Option<Entity>,
        factor: f64,
    ) -> Option<HealRequest> {
        if self.heal <= 0.0 {
            return None;
        }
        let mut request = HealRequest::new(target, scaled(self.heal, factor));
        if let Some(source) = source {
            request = request.with_source(source);
        }
        Some(request)
    }

    /// The load's check: the payload's types, the tags, the curve and the
    /// `on_expire` effect. A restore's stats are checked as names when it
    /// is read, as the `stats` kind's are; a target that lacks one takes
    /// nothing, as a modifier's stat.
    pub(crate) fn check(&self, world: &World) -> Result<(), MissingAsset> {
        // A sim status's lists run as sim outputs, held to the sim's
        // contract through every status they reach (redo 8.9).
        if self.is_sim_status() {
            let mut seen = Vec::new();
            crate::sim::outputs::check_status_lists(world, "", self, &mut seen)?;
            for i in 0..self.bands.len() {
                for (j, (_, line)) in self.band_lines(i).iter().enumerate() {
                    line.check(world, &format!("bands.{i}.lines.{j}"))?;
                }
            }
        }
        self.damage.check(world)?;
        for (i, tag) in self.grant.iter().enumerate() {
            check_declared(world, &format!("grant.{i}"), tag)?;
        }
        for (i, tag) in self.blocked_by.iter().enumerate() {
            check_declared(world, &format!("blocked_by.{i}"), tag)?;
        }
        for (i, tag) in self.suppressed_by.iter().enumerate() {
            check_declared(world, &format!("suppressed_by.{i}"), tag)?;
        }
        for (i, (_, line)) in self.modifiers.iter().enumerate() {
            line.check(world, &format!("modifiers.{i}"))?;
        }
        for (i, change) in self.resist.iter().enumerate() {
            check_declared(world, &format!("resist.{i}.tag"), &change.tag)?;
            if let Some(line) = &change.line {
                line.check(world, &format!("resist.{i}"))?;
            }
        }
        if let Some((curve, _)) = &self.scale {
            curve.check(world, "scale.curve")?;
            if let Some(found) = curve_of(world, curve)
                && found.min_y() < 0.0
            {
                let low = found
                    .points()
                    .iter()
                    .find(|point| point.1 < 0.0)
                    .map_or_else(String::new, |(x, y)| format!("[{x}, {y}]"));
                return Err(MissingAsset::new(
                    "scale.curve",
                    "curve with every y at least 0",
                    low,
                ));
            }
        }
        if let Some(on_expire) = &self.on_expire {
            on_expire.check(world, "on_expire")?;
        }
        for (i, band) in self.bands.iter().enumerate() {
            for (j, tag) in band.grant.iter().enumerate() {
                check_declared(world, &format!("bands.{i}.grant.{j}"), tag)?;
            }
            check_outputs(world, &format!("bands.{i}.enter"), &band.enter)?;
            if let Some(look) = &band.look {
                look.check(world, &format!("bands.{i}.look"))?;
            }
        }
        if let Some(look) = &self.look {
            look.check(world, "look")?;
        }
        check_outputs(world, "on_end", &self.on_end)?;
        if let Some(emit) = &self.emit {
            check_stimulus(world, "emit.stimulus", &emit.stimulus)?;
        }
        // A fuel burns its stat's base each game second, which a dynamic
        // stat's span owns (redo 8.9).
        if let Some(fuel) = &self.fuel
            && crate::foundation::stats::is_dynamic(world, &fuel.stat)
        {
            return Err(MissingAsset::new(
                "fuel.stat",
                "stat that is not dynamic",
                fuel.stat.clone(),
            ));
        }
        Ok(())
    }
}

/// An effect as data writes it, every field optional.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EffectDef {
    #[serde(default, deserialize_with = "optional_non_negative")]
    duration: Option<f32>,
    #[serde(default, deserialize_with = "optional_positive")]
    period: Option<f32>,
    #[serde(default = "no_damage")]
    damage: DamageDef,
    #[serde(default, deserialize_with = "non_negative")]
    heal: f32,
    #[serde(default)]
    stack: StackDef,
    #[serde(default)]
    modifiers: Vec<StatModifierDef>,
    #[serde(default)]
    resist: Vec<ResistModifierDef>,
    #[serde(default)]
    grant: TagList,
    #[serde(default)]
    blocked_by: TagList,
    #[serde(default)]
    restore: Option<RestoreDef>,
    #[serde(default)]
    suppressed_by: TagList,
    #[serde(default)]
    scale: Option<ScaleDef>,
    #[serde(default)]
    on_expire: Option<DataRef<Effect>>,
    // A status's fields, left out at their defaults so an effect without
    // them writes today's bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    intensity: Option<IntensityDef>,
    #[serde(
        default,
        deserialize_with = "optional_positive",
        skip_serializing_if = "Option::is_none"
    )]
    hours: Option<f32>,
    #[serde(
        default,
        deserialize_with = "optional_unit",
        skip_serializing_if = "Option::is_none"
    )]
    impair: Option<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    bands: Vec<BandDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fuel: Option<FuelDef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    on_end: Vec<Output>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    emit: Option<EmitDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    look: Option<Look>,
}

/// An optional number in `[0, 1]`, for `deserialize_with`: a sim status's
/// `impair`.
fn optional_unit<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<f32>, D::Error> {
    use serde::de::Error as _;
    match Option::<f32>::deserialize(deserializer)? {
        Some(value) if !(0.0..=1.0).contains(&value) => {
            Err(D::Error::custom(format!("must be in [0, 1] (got {value})")))
        }
        value => Ok(value),
    }
}

/// An emission as data writes it, every field required.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "EmitFields")]
struct EmitDef {
    stimulus: String,
    amount: f32,
    radius: f32,
    period: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EmitFields {
    stimulus: String,
    amount: f32,
    radius: f32,
    period: f32,
}

impl TryFrom<EmitFields> for EmitDef {
    type Error = String;

    fn try_from(fields: EmitFields) -> Result<Self, Self::Error> {
        if !valid_tag(&fields.stimulus) {
            return Err(format!(
                "stimulus: `{}` is not a stimulus name (`[a-z][a-z0-9_]*` segments joined by dots)",
                fields.stimulus
            ));
        }
        for (field, value) in [
            ("amount", fields.amount),
            ("radius", fields.radius),
            ("period", fields.period),
        ] {
            if !(value.is_finite() && value > 0.0) {
                return Err(format!("{field}: must be finite and > 0 (got {value})"));
            }
        }
        Ok(Self {
            stimulus: fields.stimulus,
            amount: fields.amount,
            radius: fields.radius,
            period: fields.period,
        })
    }
}

/// A status's intensity as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "IntensityFields")]
struct IntensityDef {
    max: f32,
    decay: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rate: Option<f32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IntensityFields {
    max: f32,
    #[serde(default)]
    decay: f32,
    #[serde(default)]
    rate: Option<f32>,
}

impl TryFrom<IntensityFields> for IntensityDef {
    type Error = String;

    fn try_from(fields: IntensityFields) -> Result<Self, Self::Error> {
        if !(fields.max.is_finite() && fields.max > 0.0) {
            return Err(format!("max: must be finite and > 0 (got {})", fields.max));
        }
        if !(fields.decay.is_finite() && fields.decay >= 0.0) {
            return Err(format!(
                "decay: must be finite and >= 0 (got {})",
                fields.decay
            ));
        }
        if let Some(rate) = fields.rate {
            if !rate.is_finite() {
                return Err(format!("rate: must be finite (got {rate})"));
            }
            if fields.decay != 0.0 {
                return Err(
                    "decay: a status with a `rate` is a sim status, moved by its rate a world hour; its `decay` a game second is refused"
                        .to_string(),
                );
            }
        }
        Ok(Self {
            max: fields.max,
            decay: fields.decay,
            rate: fields.rate,
        })
    }
}

/// A band as data writes it; its place among the others is the effect's
/// check.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "BandFields")]
struct BandDef {
    at: BandAt,
    grant: TagList,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    enter: Vec<Output>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    exit: Vec<Output>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lines: Vec<StatModifierDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    look: Option<Look>,
}

/// A band's level as data writes it: a number, or a range each sim status
/// instance draws its own level in once, `{ "min": 0.5, "max": 1 }` (redo
/// 8.9).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
enum BandAt {
    Fixed(f32),
    Drawn(DrawnAt),
}

/// A drawn band level's range.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "DrawnAtFields")]
struct DrawnAt {
    min: f32,
    max: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DrawnAtFields {
    min: f32,
    max: f32,
}

impl TryFrom<DrawnAtFields> for DrawnAt {
    type Error = String;

    fn try_from(fields: DrawnAtFields) -> Result<Self, Self::Error> {
        if !(fields.min.is_finite() && fields.min > 0.0) {
            return Err(format!("min: must be finite and > 0 (got {})", fields.min));
        }
        // Its order against `min` is the band's check.
        if !(fields.max.is_finite() && fields.max > 0.0) {
            return Err(format!("max: must be finite and > 0 (got {})", fields.max));
        }
        Ok(Self {
            min: fields.min,
            max: fields.max,
        })
    }
}

impl BandAt {
    /// Its least level, and its greatest when drawn.
    fn range(self) -> (f32, Option<f32>) {
        match self {
            BandAt::Fixed(at) => (at, None),
            BandAt::Drawn(range) => (range.min, Some(range.max)),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BandFields {
    at: BandAt,
    #[serde(default)]
    grant: TagList,
    #[serde(default)]
    enter: Vec<Output>,
    #[serde(default)]
    exit: Vec<Output>,
    #[serde(default)]
    lines: Vec<StatModifierDef>,
    #[serde(default)]
    look: Option<Look>,
}

impl TryFrom<BandFields> for BandDef {
    type Error = String;

    fn try_from(fields: BandFields) -> Result<Self, Self::Error> {
        let (low, high) = fields.at.range();
        if !(low.is_finite() && low > 0.0) {
            return Err(format!("at: must be finite and > 0 (got {low})"));
        }
        if let Some(high) = high
            && !(high.is_finite() && high >= low)
        {
            return Err(format!(
                "at.max: must be finite and at least its min {low} (got {high})"
            ));
        }
        Ok(Self {
            at: fields.at,
            grant: fields.grant,
            enter: fields.enter,
            exit: fields.exit,
            lines: fields.lines,
            look: fields.look,
        })
    }
}

/// A fuel as data writes it, both fields required.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "FuelFields")]
struct FuelDef {
    stat: String,
    rate: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FuelFields {
    stat: String,
    rate: f32,
}

impl TryFrom<FuelFields> for FuelDef {
    type Error = String;

    fn try_from(fields: FuelFields) -> Result<Self, Self::Error> {
        if !valid_stat(&fields.stat) {
            return Err(format!(
                "stat: `{}` is not a stat name (`[a-z][a-z0-9_]*`)",
                fields.stat
            ));
        }
        if !(fields.rate.is_finite() && fields.rate > 0.0) {
            return Err(format!(
                "rate: must be finite and > 0 (got {})",
                fields.rate
            ));
        }
        Ok(Self {
            stat: fields.stat,
            rate: fields.rate,
        })
    }
}

fn no_damage() -> DamageDef {
    DamageDef::Number(0.0)
}

/// A stack policy as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StackDef {
    #[serde(default = "one", deserialize_with = "at_least_one")]
    limit: u32,
    #[serde(default)]
    refresh: Refresh,
    #[serde(default)]
    expire: Expire,
}

impl Default for StackDef {
    fn default() -> Self {
        Self {
            limit: 1,
            refresh: Refresh::Refresh,
            expire: Expire::Clear,
        }
    }
}

fn one() -> u32 {
    1
}

/// A whole number of at least 1, for `deserialize_with`.
fn at_least_one<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
    use serde::de::Error as _;
    let value = u32::deserialize(deserializer)?;
    if value >= 1 {
        Ok(value)
    } else {
        Err(D::Error::custom(format!(
            "must be at least 1 (got {value})"
        )))
    }
}

/// A stat modifier as data writes it: a line with its stat, each filter
/// left out when it passes everything.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "StatModifierFields")]
pub(crate) struct StatModifierDef {
    stat: String,
    modifier: Modifier,
    #[serde(default, skip_serializing_if = "TagFilter::is_everything")]
    with: TagFilter,
    #[serde(
        default,
        rename = "while",
        skip_serializing_if = "TagFilter::is_everything"
    )]
    holder: TagFilter,
    #[serde(default, skip_serializing_if = "TagFilter::is_everything")]
    against: TagFilter,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StatModifierFields {
    stat: String,
    modifier: Modifier,
    #[serde(default)]
    with: TagFilter,
    #[serde(default, rename = "while")]
    holder: TagFilter,
    #[serde(default)]
    against: TagFilter,
}

impl TryFrom<StatModifierFields> for StatModifierDef {
    type Error = String;

    fn try_from(fields: StatModifierFields) -> Result<Self, Self::Error> {
        if !valid_stat(&fields.stat) {
            return Err(format!(
                "stat: `{}` is not a stat name (`[a-z][a-z0-9_]*`)",
                fields.stat
            ));
        }
        let line = Line::from_parts(fields.modifier, fields.with, fields.holder, fields.against)?;
        // What `Stats::add_line` would panic on at the hit.
        check_at_use(&fields.stat, line.scope())?;
        Ok(Self::of(fields.stat, &line))
    }
}

impl StatModifierDef {
    pub(crate) fn of(stat: String, line: &Line) -> Self {
        Self {
            stat,
            modifier: line.modifier(),
            with: line.context_filter().clone(),
            holder: line.holder_filter().clone(),
            against: line.against_filter().clone(),
        }
    }

    pub(crate) fn into_line(self) -> (String, Line) {
        let line = Line::from_parts(self.modifier, self.with, self.holder, self.against)
            .expect("a stat modifier's line was checked at its load");
        (self.stat, line)
    }

    /// The load's check of its line's tags, at `field`.
    pub(crate) fn check(&self, world: &World, field: &str) -> Result<(), MissingAsset> {
        self.clone().into_line().1.check(world, field)
    }
}

/// A resistance modifier as data writes it: a change to a tag's factor,
/// with its filters, a change to its floor, or both.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "ResistModifierFields")]
struct ResistModifierDef {
    tag: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    modifier: Option<Modifier>,
    #[serde(default, skip_serializing_if = "TagFilter::is_everything")]
    with: TagFilter,
    #[serde(default, skip_serializing_if = "TagFilter::is_everything")]
    against: TagFilter,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    floor: Option<Modifier>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResistModifierFields {
    tag: String,
    #[serde(default)]
    modifier: Option<Modifier>,
    #[serde(default)]
    with: TagFilter,
    #[serde(default)]
    against: TagFilter,
    #[serde(default)]
    floor: Option<Modifier>,
}

impl TryFrom<ResistModifierFields> for ResistModifierDef {
    type Error = String;

    fn try_from(fields: ResistModifierFields) -> Result<Self, Self::Error> {
        if !valid_tag(&fields.tag) {
            return Err(format!(
                "tag: `{}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)",
                fields.tag
            ));
        }
        let line = match fields.modifier {
            Some(modifier) => Some(Line::from_parts(
                modifier,
                fields.with,
                TagFilter::new(),
                fields.against,
            )?),
            None if !(fields.with.is_everything() && fields.against.is_everything()) => {
                return Err("`with` and `against` scope a `modifier`, which is missing".into());
            }
            None => None,
        };
        if let Some(floor) = fields.floor
            && !floor.is_finite()
        {
            return Err(format!("floor: must be finite (got {floor:?})"));
        }
        if line.is_none() && fields.floor.is_none() {
            return Err("a resistance modifier names its `modifier`, its `floor` or both".into());
        }
        Ok(Self::of(ResistChange {
            tag: fields.tag,
            line,
            floor: fields.floor,
        }))
    }
}

impl ResistModifierDef {
    fn of(change: ResistChange) -> Self {
        let (modifier, with, against) = match &change.line {
            Some(line) => (
                Some(line.modifier()),
                line.context_filter().clone(),
                line.against_filter().clone(),
            ),
            None => (None, TagFilter::new(), TagFilter::new()),
        };
        Self {
            tag: change.tag,
            modifier,
            with,
            against,
            floor: change.floor,
        }
    }

    fn into_change(self) -> ResistChange {
        let line = self.modifier.map(|modifier| {
            Line::from_parts(modifier, self.with, TagFilter::new(), self.against)
                .expect("a resistance modifier's line was checked at its load")
        });
        ResistChange {
            tag: self.tag,
            line,
            floor: self.floor,
        }
    }
}

/// A restore as data writes it, its three fields required.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "RestoreFields")]
struct RestoreDef {
    stat: String,
    amount: f32,
    max: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RestoreFields {
    stat: String,
    amount: f32,
    max: String,
}

impl TryFrom<RestoreFields> for RestoreDef {
    type Error = String;

    fn try_from(fields: RestoreFields) -> Result<Self, Self::Error> {
        for (field, name) in [("stat", &fields.stat), ("max", &fields.max)] {
            if !valid_stat(name) {
                return Err(format!(
                    "{field}: `{name}` is not a stat name (`[a-z][a-z0-9_]*`)"
                ));
            }
        }
        if !(fields.amount.is_finite() && fields.amount > 0.0) {
            return Err(format!(
                "amount: must be finite and > 0 (got {})",
                fields.amount
            ));
        }
        Ok(Self {
            stat: fields.stat,
            amount: fields.amount,
            max: fields.max,
        })
    }
}

/// Tag names as data writes them, each checked, sorted and deduplicated.
#[derive(Default, Serialize, Deserialize)]
#[serde(try_from = "Vec<String>")]
struct TagList(Vec<String>);

impl TryFrom<Vec<String>> for TagList {
    type Error = String;

    fn try_from(mut names: Vec<String>) -> Result<Self, Self::Error> {
        if let Some(name) = names.iter().find(|name| !valid_tag(name)) {
            return Err(format!(
                "`{name}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
            ));
        }
        names.sort();
        names.dedup();
        Ok(Self(names))
    }
}

/// A scale as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScaleDef {
    curve: DataRef<Curve>,
    #[serde(default = "every_target")]
    into: Vec<IntoName>,
}

fn every_target() -> Vec<IntoName> {
    Scaled::ALL.names()
}

impl TryFrom<EffectDef> for Effect {
    type Error = String;

    fn try_from(def: EffectDef) -> Result<Self, Self::Error> {
        if !def.bands.is_empty() {
            let Some(intensity) = &def.intensity else {
                return Err("bands: a status's bands need its `intensity`".into());
            };
            let mut below = 0.0;
            for (i, band) in def.bands.iter().enumerate() {
                let (low, high) = band.at.range();
                let top = high.unwrap_or(low);
                if low <= below || top > intensity.max {
                    return Err(format!(
                        "bands.{i}.at: must lie above the band before and at most max {} (got {low})",
                        intensity.max
                    ));
                }
                below = top;
            }
        }
        // A sim status counts world time, which a skip passes and game
        // seconds do not (redo 8.9).
        let sim = def
            .intensity
            .as_ref()
            .is_some_and(|intensity| intensity.rate.is_some());
        if sim {
            let game_time = [
                ("duration", def.duration.is_some()),
                ("period", def.period.is_some()),
                ("fuel", def.fuel.is_some()),
                ("emit", def.emit.is_some()),
                (
                    "damage",
                    !matches!(def.damage, DamageDef::Number(amount) if amount == 0.0),
                ),
                ("heal", def.heal != 0.0),
                ("restore", def.restore.is_some()),
            ];
            if let Some((field, _)) = game_time.iter().find(|(_, set)| *set) {
                return Err(format!(
                    "{field}: a sim status (an intensity with a `rate`) counts world time and carries no payload; its `{field}` is refused"
                ));
            }
        }
        if let Some(hours) = def.hours {
            if !sim {
                return Err(
                    "hours: a world-time duration is a sim status's, an intensity with a `rate`"
                        .to_string(),
                );
            }
            if !(hours.is_finite() && hours > 0.0) {
                return Err(format!("hours: must be finite and > 0 (got {hours})"));
            }
        }
        if let Some(impair) = def.impair {
            if !sim {
                return Err(
                    "impair: a site's impairment is a sim status's, an intensity with a `rate`"
                        .to_string(),
                );
            }
            if !(0.0..=1.0).contains(&impair) {
                return Err(format!("impair: must be in [0, 1] (got {impair})"));
            }
        }
        if !sim
            && let Some((i, field)) = def.bands.iter().enumerate().find_map(|(i, band)| {
                if !band.exit.is_empty() {
                    Some((i, "exit"))
                } else if !band.lines.is_empty() {
                    Some((i, "lines"))
                } else if matches!(band.at, BandAt::Drawn(_)) {
                    Some((i, "at"))
                } else {
                    None
                }
            })
        {
            return Err(format!(
                "bands.{i}.{field}: a band's exit, lines and drawn level are a sim status's, an intensity with a `rate`"
            ));
        }
        // A sim status's hours sit in its duration slot, its rate in its
        // decay's, its bands' parts in its restore's.
        let duration = if sim { def.hours } else { def.duration };
        let restore = if sim {
            RestoreSlot::Sim(Box::new(SimParts {
                bands: def
                    .bands
                    .iter()
                    .map(|band| SimBand {
                        drawn: band.at.range().1,
                        exit: band.exit.clone(),
                        lines: band
                            .lines
                            .iter()
                            .map(|line| line.clone().into_line())
                            .collect(),
                    })
                    .collect(),
                impair: def.impair.unwrap_or(0.0),
            }))
        } else {
            def.restore.map_or(RestoreSlot::None, |restore| {
                RestoreSlot::Restore(Restore {
                    stat: restore.stat,
                    amount: restore.amount,
                    max: restore.max,
                })
            })
        };
        Ok(Self {
            duration,
            period: def.period,
            damage: def.damage,
            heal: def.heal,
            limit: def.stack.limit,
            refresh: def.stack.refresh,
            expire: def.stack.expire,
            modifiers: def
                .modifiers
                .into_iter()
                .map(StatModifierDef::into_line)
                .collect(),
            resist: def
                .resist
                .into_iter()
                .map(ResistModifierDef::into_change)
                .collect(),
            grant: def.grant.0,
            blocked_by: def.blocked_by.0,
            restore,
            suppressed_by: def.suppressed_by.0,
            scale: def
                .scale
                .map(|scale| (scale.curve, scale.into.into_iter().collect())),
            on_expire: def.on_expire,
            intensity: def.intensity.map(|intensity| Intensity {
                max: intensity.max,
                decay: intensity.rate.unwrap_or(intensity.decay),
                sim: intensity.rate.is_some(),
            }),
            bands: def
                .bands
                .into_iter()
                .map(|band| Band {
                    at: band.at.range().0,
                    grant: band.grant.0,
                    enter: band.enter,
                    look: band.look,
                })
                .collect(),
            fuel: def.fuel.map(|fuel| Fuel {
                stat: fuel.stat,
                rate: fuel.rate,
            }),
            on_end: def.on_end,
            emit: def.emit.map(|emit| Emit {
                stimulus: emit.stimulus,
                amount: emit.amount,
                radius: emit.radius,
                period: emit.period,
            }),
            look: def.look,
        })
    }
}

impl From<Effect> for EffectDef {
    fn from(effect: Effect) -> Self {
        let sim = effect.is_sim_status();
        let parts = match &effect.restore {
            RestoreSlot::Sim(parts) => Some(parts.as_ref().clone()),
            _ => None,
        };
        let part = |band: usize| {
            parts
                .as_ref()
                .and_then(|parts| parts.bands.get(band).cloned())
        };
        Self {
            duration: if sim { None } else { effect.duration },
            period: effect.period,
            damage: effect.damage,
            heal: effect.heal,
            stack: StackDef {
                limit: effect.limit,
                refresh: effect.refresh,
                expire: effect.expire,
            },
            modifiers: effect
                .modifiers
                .into_iter()
                .map(|(stat, line)| StatModifierDef::of(stat, &line))
                .collect(),
            resist: effect
                .resist
                .into_iter()
                .map(ResistModifierDef::of)
                .collect(),
            grant: TagList(effect.grant),
            blocked_by: TagList(effect.blocked_by),
            restore: match effect.restore {
                RestoreSlot::Restore(restore) => Some(RestoreDef {
                    stat: restore.stat,
                    amount: restore.amount,
                    max: restore.max,
                }),
                _ => None,
            },
            suppressed_by: TagList(effect.suppressed_by),
            scale: effect.scale.map(|(curve, into)| ScaleDef {
                curve,
                into: into.names(),
            }),
            on_expire: effect.on_expire,
            intensity: effect.intensity.map(|intensity| IntensityDef {
                max: intensity.max,
                decay: if intensity.sim { 0.0 } else { intensity.decay },
                rate: intensity.sim.then_some(intensity.decay),
            }),
            hours: if sim { effect.duration } else { None },
            impair: parts
                .as_ref()
                .map(|parts| parts.impair)
                .filter(|&impair| impair > 0.0),
            bands: effect
                .bands
                .into_iter()
                .enumerate()
                .map(|(i, band)| {
                    let parts = part(i).unwrap_or_default();
                    BandDef {
                        at: match parts.drawn {
                            Some(max) => BandAt::Drawn(DrawnAt { min: band.at, max }),
                            None => BandAt::Fixed(band.at),
                        },
                        grant: TagList(band.grant),
                        enter: band.enter,
                        exit: parts.exit,
                        lines: parts
                            .lines
                            .iter()
                            .map(|(stat, line)| StatModifierDef::of(stat.clone(), line))
                            .collect(),
                        look: band.look,
                    }
                })
                .collect(),
            fuel: effect.fuel.map(|fuel| FuelDef {
                stat: fuel.stat,
                rate: fuel.rate,
            }),
            on_end: effect.on_end,
            emit: effect.emit.map(|emit| EmitDef {
                stimulus: emit.stimulus,
                amount: emit.amount,
                radius: emit.radius,
                period: emit.period,
            }),
            look: effect.look,
        }
    }
}

/// One effect an entity carries: which, from whom, how many stacks, the
/// time left and the factor it was applied at. Built by the kit only.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRef, Plugin, Schedule, World};
/// use tungsten_kit::{Effect, EffectRequest, Effects, EffectsPlugin, Applied};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// EffectsPlugin.build(&mut schedule, &mut world);
/// let slime = world.spawn();
/// let slow = DataRef::inline(Effect::new().with_duration(2.0));
/// assert_eq!(EffectRequest::new(slime, slow.clone()).apply(&mut world), Applied::Applied);
/// let instance = world.get::<Effects>(slime).unwrap().instances().next().unwrap();
/// assert_eq!((instance.effect(), instance.stacks(), instance.left()), (&slow, 1, Some(2.0)));
/// assert_eq!((instance.source(), instance.serial()), (None, 0));
/// ```
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "InstanceFields", into = "InstanceFields")]
pub struct EffectInstance {
    effect: DataRef<Effect>,
    /// Not saved: an entity is not data.
    source: Option<Entity>,
    stacks: u32,
    /// `None` for an infinite effect.
    left: Option<f32>,
    /// Game seconds to the next payload, when the effect has a period.
    period_left: Option<f32>,
    factor: f32,
    serial: u64,
    /// The tags it granted, in the definition's order: `grant`'s, then each
    /// reached band's.
    granted: Vec<String>,
    /// A status's intensity, in `(0, max]`; `None` for an effect that is no
    /// status.
    intensity: Option<f32>,
    /// How many tags each band its intensity reaches granted, lowest
    /// first: their tags close `granted`, in band order.
    bands: Vec<u32>,
    /// Its request's lines, beside the effect's own.
    lines: Vec<(String, Line)>,
    /// Its damage over time a second, fixed at the application from the
    /// hit; its ticks deal it in place of the effect's damage.
    rate: Option<f32>,
    /// Game seconds to its next emission, when the effect emits.
    emit_left: Option<f32>,
    /// Where the counting pass its holder belongs to ([`CountToken`])
    /// keeps its effect's entry, so the pass's next read needs no look at
    /// the effect's ID. A cache of that lookup: never saved, compared or
    /// printed, and a byte in the struct's padding, so an instance is no
    /// larger for it.
    slot: CountSlot,
}

/// The counting pass a holder's instances' [`CountSlot`]s belong to: that
/// pass's token, held strongly, so its address names no other pass while a
/// holder carries it. Equal to every other, since it is no part of what a
/// holder's effects are.
#[derive(Clone, Default)]
struct CountToken(Option<std::sync::Arc<()>>);

impl PartialEq for CountToken {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// An instance's entry among its holder's counting pass's known ones, plus
/// one; 0 for an instance the pass has not read. Equal to every other, as
/// [`CountToken`] is.
#[derive(Clone, Copy, Default)]
struct CountSlot(u8);

impl PartialEq for CountSlot {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// The IDs of a holder's instances' entries as a 64-bit mask, a bit an ID
/// by its hash ([`IdMask::bit`]; an effect in place has no ID and sets
/// none), so a read by ID that misses the mask returns without a look at
/// the instances or their IDs (the deep perf pass's P6). A cache of the
/// instances: set at an instance's insert, rebuilt at a removal, never
/// saved, compared or printed, so equal to every other, as [`CountToken`]
/// is.
#[derive(Clone, Copy, Default)]
struct IdMask(u64);

impl PartialEq for IdMask {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl IdMask {
    /// The bit of the entry `id`: the top six bits of the `Fx` mix (a
    /// rotate, an xor and a multiply a word) over its bytes.
    #[inline]
    fn bit(id: &str) -> u64 {
        let mut hash = 0_u64;
        for chunk in id.as_bytes().chunks(8) {
            let mut word = [0; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            hash = (hash.rotate_left(5) ^ u64::from_le_bytes(word))
                .wrapping_mul(0x517c_c1b7_2722_0a95);
        }
        1 << (hash >> 58)
    }

    /// The mask of `instances`.
    fn of(instances: &[EffectInstance]) -> Self {
        let mut mask = Self::default();
        for instance in instances {
            mask.add(&instance.effect);
        }
        mask
    }

    /// Adds the bit of `effect`'s ID, when it names an entry.
    fn add(&mut self, effect: &DataRef<Effect>) {
        if let Some(id) = effect.id() {
            self.0 |= Self::bit(id);
        }
    }

    /// Whether an instance of the entry `id` may be among those the mask
    /// was made of: false is sure, true asks the instances.
    #[inline]
    fn may_hold(self, id: &str) -> bool {
        self.0 != 0 && self.0 & Self::bit(id) != 0
    }
}

/// As the derive printed it before the counting pass's mark joined the
/// fields: the mark is left out, and no `..` stands in for it, so what a
/// trace or a failed comparison prints is what it printed.
#[allow(clippy::missing_fields_in_debug)]
impl std::fmt::Debug for EffectInstance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EffectInstance")
            .field("effect", &self.effect)
            .field("source", &self.source)
            .field("stacks", &self.stacks)
            .field("left", &self.left)
            .field("period_left", &self.period_left)
            .field("factor", &self.factor)
            .field("serial", &self.serial)
            .field("granted", &self.granted)
            .field("intensity", &self.intensity)
            .field("bands", &self.bands)
            .field("lines", &self.lines)
            .field("rate", &self.rate)
            .field("emit_left", &self.emit_left)
            .finish()
    }
}

impl EffectInstance {
    /// The effect: its entry's ID, or the definition in place.
    #[must_use]
    pub fn effect(&self) -> &DataRef<Effect> {
        &self.effect
    }

    /// The entity it came from, when the request named one. A save holds
    /// no entity, so it is `None` after a load until the game names it again
    /// with [`Effects::set_source`].
    #[must_use]
    pub fn source(&self) -> Option<Entity> {
        self.source
    }

    /// Its stacks, at least 1.
    #[must_use]
    pub fn stacks(&self) -> u32 {
        self.stacks
    }

    /// The game seconds left; `None` for an infinite effect.
    #[must_use]
    pub fn left(&self) -> Option<f32> {
        self.left
    }

    /// The factor it was applied at: its scale curve at the request's
    /// scale, 1 without one.
    #[must_use]
    pub fn factor(&self) -> f32 {
        self.factor
    }

    /// Its number among the entity's instances, from 0: the source its
    /// modifiers are under, `effect#<serial>`.
    #[must_use]
    pub fn serial(&self) -> u64 {
        self.serial
    }

    /// A status's intensity, in `(0, max]`; `None` for an effect that is
    /// no status.
    #[must_use]
    pub fn intensity(&self) -> Option<f32> {
        self.intensity
    }

    /// The lines its request carried ([`EffectRequest::with_lines`]),
    /// placed beside the effect's own and saved with it.
    pub fn lines(&self) -> impl Iterator<Item = (&str, &Line)> {
        self.lines.iter().map(|(stat, line)| (stat.as_str(), line))
    }

    /// Its damage over time a second, when an application fixed one
    /// ([`EffectRequest::with_rate`]): each period deals `rate × period`,
    /// shared over the effect's damage types in their proportions.
    #[must_use]
    pub fn rate(&self) -> Option<f32> {
        self.rate
    }

    /// How many of its status's bands its intensity holds.
    pub(crate) fn bands_held(&self) -> usize {
        self.bands.len()
    }

    /// The tags it granted, its bands' among them.
    pub(crate) fn granted(&self) -> &[String] {
        &self.granted
    }

    /// Game seconds to its next emission, when the effect emits.
    #[cfg(test)]
    pub(crate) fn emit_left(&self) -> Option<f32> {
        self.emit_left
    }

    /// The modifier source of the instance numbered `serial`.
    fn source_of(serial: u64) -> String {
        format!("effect#{serial}")
    }
}

/// An instance as a save writes it, before its values are checked.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct InstanceFields {
    effect: DataRef<Effect>,
    #[serde(default = "one")]
    stacks: u32,
    #[serde(default)]
    left: Option<f32>,
    #[serde(default)]
    period_left: Option<f32>,
    #[serde(default = "one_f32")]
    factor: f32,
    #[serde(default)]
    serial: u64,
    #[serde(default)]
    granted: Vec<String>,
    // A status's state, left out at its defaults so an instance without it
    // writes today's bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    intensity: Option<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    bands: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lines: Vec<StatModifierDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rate: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    emit_left: Option<f32>,
}

fn one_f32() -> f32 {
    1.0
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_one(value: &f32) -> bool {
    *value == 1.0
}

impl TryFrom<InstanceFields> for EffectInstance {
    type Error = String;

    fn try_from(fields: InstanceFields) -> Result<Self, Self::Error> {
        if fields.stacks < 1 {
            return Err("stacks: must be at least 1".to_string());
        }
        for (field, value) in [
            ("left", fields.left),
            ("period_left", fields.period_left),
            ("factor", Some(fields.factor)),
            ("emit_left", fields.emit_left),
        ] {
            if let Some(value) = value
                && !(value.is_finite() && value >= 0.0)
            {
                return Err(format!("{field}: must be finite and >= 0 (got {value})"));
            }
        }
        if let Some(tag) = fields.granted.iter().find(|tag| !valid_tag(tag)) {
            return Err(format!(
                "granted: `{tag}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
            ));
        }
        if let Some(intensity) = fields.intensity
            && !(intensity.is_finite() && intensity > 0.0)
        {
            return Err(format!(
                "intensity: must be finite and > 0 (got {intensity})"
            ));
        }
        if let Some(rate) = fields.rate
            && !(rate.is_finite() && rate >= 0.0)
        {
            return Err(format!("rate: must be finite and >= 0 (got {rate})"));
        }
        let banded: u64 = fields.bands.iter().map(|&count| u64::from(count)).sum();
        if banded > fields.granted.len() as u64 {
            return Err(format!(
                "bands: {banded} band tags, but {} granted",
                fields.granted.len()
            ));
        }
        Ok(Self {
            effect: fields.effect,
            source: None,
            stacks: fields.stacks,
            left: fields.left,
            period_left: fields.period_left,
            factor: fields.factor,
            serial: fields.serial,
            granted: fields.granted,
            intensity: fields.intensity,
            bands: fields.bands,
            lines: fields
                .lines
                .into_iter()
                .map(StatModifierDef::into_line)
                .collect(),
            rate: fields.rate,
            emit_left: fields.emit_left,
            slot: CountSlot::default(),
        })
    }
}

impl From<EffectInstance> for InstanceFields {
    fn from(instance: EffectInstance) -> Self {
        Self {
            effect: instance.effect,
            stacks: instance.stacks,
            left: instance.left,
            period_left: instance.period_left,
            factor: instance.factor,
            serial: instance.serial,
            granted: instance.granted,
            intensity: instance.intensity,
            bands: instance.bands,
            lines: instance
                .lines
                .into_iter()
                .map(|(stat, line)| StatModifierDef::of(stat, &line))
                .collect(),
            rate: instance.rate,
            emit_left: instance.emit_left,
        }
    }
}

/// One granted tag's ownership: how many live instances grant it, and
/// whether the entity carried it before the first did, so the last
/// instance leaves it on. A stat band of the sim's that granted it first
/// and lets go while an instance holds it clears `prior`: the instances
/// then take it off.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Granted {
    tag: String,
    owners: u32,
    prior: bool,
}

/// The effects an entity carries: the entries to apply at its first
/// [`EFFECT_TICK`] with no source, and the active instances with the tags
/// they granted. [`EFFECT_RESOLVE`] inserts one on a target that lacks it.
/// It is data: a save holds the pending list, the instances and the
/// granted-tag table; an instance's source is not saved, since an entity is
/// not data, and a game's load names it again with
/// [`set_source`](Self::set_source).
///
/// Scene name `effects`: `["regen", { "duration": 2, "grant": ["status.blessed"] }]`,
/// each an `effects` entry's ID or an effect in place; the load checks
/// each.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRef, Plugin, Schedule, Stage, Time, World};
/// use tungsten_kit::{Effect, Effects, EffectsPlugin, Modifier, Stats, StatsPlugin};
///
/// let mut world = World::new();
/// world.insert_resource(Time::new());
/// let mut schedule = Schedule::new();
/// StatsPlugin::new().build(&mut schedule, &mut world);
/// EffectsPlugin.build(&mut schedule, &mut world);
/// schedule.resolve().unwrap();
///
/// // A slow listed on the prefab: applied at the first step's resolve, so the
/// // stat shows it from that step and a mover follows it for the next two,
/// // and gone at the third step's tick.
/// let slow = Effect::new().with_duration(2.0 / 60.0).with_modifier("move_speed", Modifier::Pct(-0.5));
/// let slime = world.spawn_with((
///     Stats::new().with(Stats::MOVE_SPEED, 100.0),
///     Effects::new().with(DataRef::inline(slow)),
/// ));
/// let mut speeds = Vec::new();
/// for _ in 0..4 {
///     world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
///     schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
///     speeds.push(world.get::<Stats>(slime).unwrap().get("move_speed").unwrap());
/// }
/// assert_eq!(speeds, [50.0, 50.0, 100.0, 100.0]);
/// assert_eq!(world.get::<Effects>(slime).unwrap().instances().count(), 0);
/// ```
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "EffectsSave", into = "EffectsSave")]
pub struct Effects {
    pending: Vec<DataRef<Effect>>,
    instances: Vec<EffectInstance>,
    next_serial: u64,
    /// Sorted by tag.
    granted: Vec<Granted>,
    /// The counting pass its instances' slots belong to. An instance joins
    /// a holder new, from a save, or with its whole holder cloned, so every
    /// slot here was set under this token or is unread; a pass that finds
    /// another's token, or none, starts the holder's slots over.
    counted: CountToken,
    /// The instances' IDs ([`IdMask`]): every instance joins through
    /// [`resolve_with`] or a save and leaves through
    /// [`remove_instance`](Self::remove_instance).
    ids: IdMask,
}

/// As the derive printed it before the counting pass's token joined the
/// fields: the token and the ID mask are left out.
#[allow(clippy::missing_fields_in_debug)]
impl std::fmt::Debug for Effects {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Effects")
            .field("pending", &self.pending)
            .field("instances", &self.instances)
            .field("next_serial", &self.next_serial)
            .field("granted", &self.granted)
            .finish()
    }
}

/// The component as a save writes it.
#[derive(Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct EffectsSave {
    pending: Vec<DataRef<Effect>>,
    instances: Vec<EffectInstance>,
    next_serial: u64,
    granted: Vec<Granted>,
}

impl TryFrom<EffectsSave> for Effects {
    type Error = String;

    fn try_from(mut save: EffectsSave) -> Result<Self, Self::Error> {
        if let Some(row) = save.granted.iter().find(|row| !valid_tag(&row.tag)) {
            return Err(format!(
                "granted: `{}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)",
                row.tag
            ));
        }
        save.granted.sort_by(|a, b| a.tag.cmp(&b.tag));
        Ok(Self {
            pending: save.pending,
            ids: IdMask::of(&save.instances),
            instances: save.instances,
            next_serial: save.next_serial,
            granted: save.granted,
            counted: CountToken::default(),
        })
    }
}

impl From<Effects> for EffectsSave {
    fn from(effects: Effects) -> Self {
        Self {
            pending: effects.pending,
            instances: effects.instances,
            next_serial: effects.next_serial,
            granted: effects.granted,
        }
    }
}

impl Effects {
    /// No effects.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The effects, with `effect` applied at the entity's first
    /// [`EFFECT_TICK`] with no source.
    #[must_use]
    pub fn with(mut self, effect: DataRef<Effect>) -> Self {
        self.pending.push(effect);
        self
    }

    /// The entries still to apply.
    #[must_use]
    pub fn pending(&self) -> &[DataRef<Effect>] {
        &self.pending
    }

    /// The active instances, oldest first.
    pub fn instances(&self) -> impl Iterator<Item = &EffectInstance> {
        #[cfg(test)]
        self.check_ids();
        self.instances.iter()
    }

    /// Whether an instance of the entry `id` is active.
    #[must_use]
    pub fn has(&self, id: &str) -> bool {
        self.of_id(id).is_some()
    }

    /// The stacks of the entry `id`'s instance; 0 without one.
    #[must_use]
    pub fn stacks(&self, id: &str) -> u32 {
        self.of_id(id).map_or(0, |instance| instance.stacks)
    }

    /// The intensity of the entry `id`'s instance, when it is a status's;
    /// `None` without one.
    #[must_use]
    pub fn intensity(&self, id: &str) -> Option<f32> {
        self.of_id(id).and_then(|instance| instance.intensity)
    }

    /// The first instance of the entry `id`: none, with no look at the
    /// instances, when the ID misses the mask ([`IdMask`]).
    #[inline]
    fn of_id(&self, id: &str) -> Option<&EffectInstance> {
        let found = if self.ids.may_hold(id) {
            self.instances
                .iter()
                .find(|instance| instance.effect.id() == Some(id))
        } else {
            None
        };
        #[cfg(test)]
        self.check_of_id(id, found);
        found
    }

    /// Takes the instance at `at` off, the ID mask rebuilt from the
    /// instances left.
    fn remove_instance(&mut self, at: usize) -> EffectInstance {
        let instance = self.instances.remove(at);
        self.ids = IdMask::of(&self.instances);
        instance
    }

    /// The reference for [`IdMask`] (`D-342`): the mask is the one the
    /// instances make now, bit for bit.
    #[cfg(test)]
    fn check_ids(&self) {
        assert_eq!(
            self.ids.0,
            IdMask::of(&self.instances).0,
            "a stale effect-ID mask on {self:?}"
        );
    }

    /// The reference for a read by ID: the mask is right, and the read
    /// found the instance the walk without the mask finds.
    #[cfg(test)]
    fn check_of_id(&self, id: &str, found: Option<&EffectInstance>) {
        self.check_ids();
        let walked = self
            .instances
            .iter()
            .find(|instance| instance.effect.id() == Some(id));
        assert!(
            match (found, walked) {
                (Some(found), Some(walked)) => std::ptr::eq(found, walked),
                (found, walked) => found.is_none() && walked.is_none(),
            },
            "the ID mask's read of `{id}` differs from the walk's on {self:?}"
        );
    }

    /// The tags the instances grant, with their live granters.
    pub fn granted(&self) -> impl Iterator<Item = (&str, u32)> {
        self.granted
            .iter()
            .map(|row| (row.tag.as_str(), row.owners))
    }

    /// Names `source` as the source of the active instance numbered
    /// `serial` ([`EffectInstance::serial`]); `None` clears it. A save holds
    /// no entity, so a game's load names each source again this way, from
    /// the game's own ID for it, before the next step: the instance's later
    /// payloads and its `on_expire` then come from `source`. Nothing else
    /// changes: stacks, time, factor, modifiers and granted tags stay.
    /// False, changing nothing, when no active instance has that serial.
    ///
    /// # Examples
    ///
    /// ```
    /// use tungsten_core::{DataRef, Plugin, Schedule, World};
    /// use tungsten_kit::{Effect, EffectRequest, Effects, EffectsPlugin};
    ///
    /// let mut world = World::new();
    /// let mut schedule = Schedule::new();
    /// EffectsPlugin.build(&mut schedule, &mut world);
    /// let (mage, golem) = (world.spawn(), world.spawn());
    /// let burn = DataRef::inline(Effect::new().with_duration(4.0).with_period(0.5).with_damage(1.0));
    /// EffectRequest::new(golem, burn).with_source(mage).apply(&mut world);
    ///
    /// // A save writes no source; the game keeps its own ID for the mage.
    /// let saved = serde_json::to_value(world.get::<Effects>(golem).unwrap()).unwrap();
    /// let mut loaded: Effects = serde_json::from_value(saved).unwrap();
    /// let serial = loaded.instances().next().unwrap().serial();
    /// assert_eq!(loaded.instances().next().unwrap().source(), None);
    /// assert!(loaded.set_source(serial, Some(mage)));
    /// assert_eq!(loaded.instances().next().unwrap().source(), Some(mage));
    /// assert!(!loaded.set_source(serial + 1, Some(mage)), "no such instance");
    /// ```
    pub fn set_source(&mut self, serial: u64, source: Option<Entity>) -> bool {
        match self
            .instances
            .iter_mut()
            .find(|instance| instance.serial == serial)
        {
            Some(instance) => {
                instance.source = source;
                true
            }
            None => false,
        }
    }

    /// The effects as a population row keeps them (redo 8.9's second
    /// part, §2.8): every instance with its serial, the next serial and the
    /// granted tags as they stand, and only the pending entries `keep`
    /// holds to, so a promotion applies its prefab's own others again.
    pub(crate) fn row_form(&self, keep: impl Fn(&DataRef<Effect>) -> bool) -> Effects {
        let mut row = self.clone();
        row.pending.retain(|effect| keep(effect));
        row
    }

    fn find(&self, effect: &DataRef<Effect>) -> Option<usize> {
        self.instances
            .iter()
            .position(|instance| instance.effect == *effect)
    }
}

/// `components.effects` as a scene writes it: the entries to apply.
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
struct EffectsDef(Vec<DataRef<Effect>>);

impl EffectsDef {
    fn check(&self, world: &World) -> Result<(), MissingAsset> {
        for (i, effect) in self.0.iter().enumerate() {
            effect.check(world, &i.to_string())?;
        }
        Ok(())
    }
}

/// What applying an effect did. A match outside this crate needs a
/// wildcard arm, since later outcomes are additions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Applied {
    /// A new instance, or an instant effect's payload.
    Applied,
    /// An instance already there took the request: one more stack when
    /// below the limit, its time left by the effect's `refresh`.
    Stacked,
    /// The target carries a `blocked_by` tag.
    Blocked,
    /// The target is gone, despawning or dead, the effect's entry is
    /// missing, a status's first build is 0, or a sim status meets a target
    /// the sim does not run.
    Ignored,
}

/// An effect to apply: its target, the effect, the entity it comes from and
/// the scale its curve reads. The kit's cues, chemistry, abilities and offers
/// queue one for the step's [`EFFECT_RESOLVE`]; a game's Rust builds its
/// own and either [`apply`](Self::apply)s it now or
/// [`queue`](Self::queue)s it.
///
/// Resolving one, now or queued: a target that is gone, despawning or dead
/// is [`Applied::Ignored`]; one carrying a `blocked_by` tag is
/// [`Applied::Blocked`], and the trace says so. The factor is the scale
/// curve at the request's scale, 1 without one. An instant effect lands its
/// payload at once, sends [`EffectApplied`] and [`EffectExpired`], and
/// queues its `on_expire` for the next resolve. Otherwise the target takes
/// an [`Effects`] if it lacks one; with no instance of the effect, one is
/// made with the next serial, one stack, its scaled duration, its modifiers
/// on the target's [`Stats`] and [`Resist`] under `effect#<serial>` and its
/// tags granted, and the payload lands once when the effect has no period
/// ([`Applied::Applied`]); with one, it gains a stack below the limit, its
/// time left follows `refresh`, its factor becomes the request's and its
/// modifiers are rebuilt per stack ([`Applied::Stacked`]). [`EffectApplied`]
/// goes out with the stacks.
///
/// The request's status effect is the one it names
/// ([`with_status_effect`](Self::with_status_effect)), else its source's
/// [`Stats::STATUS_EFFECT`] at the resolve, else 1; it multiplies the
/// request's amount and its scale. A status's application builds its
/// intensity by the amount times the status effect, capped at its max, and
/// keeps one stack; its first build of 0 is [`Applied::Ignored`]. The
/// request's lines ([`with_lines`](Self::with_lines)) go on the instance
/// beside the effect's own, under its source, and a later application's
/// replace them.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRef, EventQueue, Plugin, Schedule, World};
/// use tungsten_kit::{
///     Applied, Effect, EffectApplied, EffectRequest, Effects, EffectsPlugin, Modifier, Stats,
///     Tags, TagsPlugin, end_effect,
/// };
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// TagsPlugin::new().with_tags(["status.chilled", "status.warm"]).build(&mut schedule, &mut world);
/// EffectsPlugin.build(&mut schedule, &mut world);
/// let mage = world.spawn();
/// let golem = world.spawn_with((Stats::new().with(Stats::MOVE_SPEED, 80.0),));
/// let chilled = DataRef::inline(
///     Effect::new()
///         .with_duration(4.0)
///         .with_modifier("move_speed", Modifier::Pct(-0.5))
///         .with_grant(["status.chilled"])
///         .with_blocked_by(["status.warm"]),
/// );
/// let request = EffectRequest::new(golem, chilled.clone()).with_source(mage);
/// assert_eq!(request.clone().apply(&mut world), Applied::Applied);
/// assert_eq!(world.get::<Stats>(golem).unwrap().get("move_speed"), Some(40.0));
/// assert!(world.get::<Tags>(golem).unwrap().has("status.chilled"));
/// assert_eq!(request.clone().apply(&mut world), Applied::Stacked, "one stack, refreshed");
/// let sent = world.resource::<EventQueue<EffectApplied>>().iter().count();
/// assert_eq!(sent, 2);
///
/// assert!(end_effect(&mut world, golem, &chilled));
/// assert_eq!(world.get::<Stats>(golem).unwrap().get("move_speed"), Some(80.0));
/// assert!(!world.get::<Tags>(golem).unwrap().has("status.chilled"));
///
/// world.get_mut::<Tags>(golem).unwrap().insert("status.warm");
/// assert_eq!(request.apply(&mut world), Applied::Blocked);
/// assert!(world.get::<Effects>(golem).unwrap().instances().next().is_none());
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct EffectRequest {
    target: Entity,
    effect: DataRef<Effect>,
    source: Option<Entity>,
    scale: f32,
    amount: f32,
    status_effect: Option<f32>,
    lines: Vec<(String, Line)>,
    rate: Option<f32>,
    /// How deep the outputs it sets off queue: a band's `enter`.
    depth: u8,
    /// The site of its target's body plan it lands at, by index, 0 for
    /// none (redo 8.9): it rides in the request's padding.
    site: u8,
}

impl EffectRequest {
    /// A request of `effect` on `target`, from no source, at scale 1 and
    /// amount 1, with no lines.
    #[must_use]
    pub fn new(target: Entity, effect: DataRef<Effect>) -> Self {
        Self {
            target,
            effect,
            source: None,
            scale: 1.0,
            amount: 1.0,
            status_effect: None,
            lines: Vec::new(),
            rate: None,
            depth: 0,
            site: 0,
        }
    }

    /// The request, landing at the site numbered `site` on its target's
    /// body plan, 0 for none (redo 8.9).
    pub(crate) fn at_site_index(mut self, site: u8) -> Self {
        self.site = site;
        self
    }

    /// The request, fixing its instance's damage over time at `per_second`:
    /// each of its periods deals `per_second × period`, shared over the
    /// effect's damage types in their proportions, typed at the
    /// application, so the source's conversion and the user's later lines
    /// change nothing; a later application's rate replaces it.
    ///
    /// # Panics
    ///
    /// When `per_second` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_rate(mut self, per_second: f32) -> Self {
        assert!(
            per_second.is_finite() && per_second >= 0.0,
            "EffectRequest::with_rate: per_second must be finite and >= 0 (got {per_second})"
        );
        self.rate = Some(per_second);
        self
    }

    /// The request, its band entries' outputs queued `depth` reactions
    /// deep.
    pub(crate) fn at_depth(mut self, depth: u8) -> Self {
        self.depth = depth;
        self
    }

    /// The request, building a status's intensity by `amount` (times its
    /// status effect); an effect that is no status ignores it.
    ///
    /// # Panics
    ///
    /// When `amount` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_amount(mut self, amount: f32) -> Self {
        assert!(
            amount.is_finite() && amount >= 0.0,
            "EffectRequest::with_amount: amount must be finite and >= 0 (got {amount})"
        );
        self.amount = amount;
        self
    }

    /// The request, at the status effect `status_effect` in place of its
    /// source's [`Stats::STATUS_EFFECT`].
    ///
    /// # Panics
    ///
    /// When `status_effect` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_status_effect(mut self, status_effect: f32) -> Self {
        assert!(
            status_effect.is_finite() && status_effect >= 0.0,
            "EffectRequest::with_status_effect: must be finite and >= 0 (got {status_effect})"
        );
        self.status_effect = Some(status_effect);
        self
    }

    /// The request, carrying `lines` onto its instance: placed under the
    /// instance's source beside the effect's own, per stack and scaled as
    /// they are, saved with the instance and replaced by a later
    /// application's.
    ///
    /// # Panics
    ///
    /// When a stat is not `[a-z][a-z0-9_]*`.
    #[must_use]
    #[track_caller]
    pub fn with_lines(
        mut self,
        lines: impl IntoIterator<Item = (impl Into<String>, Line)>,
    ) -> Self {
        for (stat, line) in lines {
            let stat = stat.into();
            assert!(
                valid_stat(&stat),
                "EffectRequest::with_lines: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
            );
            self.lines.push((stat, line));
        }
        self
    }

    /// The request, from `source`: the instance's source, which its
    /// payloads and its `on_expire` come from, and the `effect_applied` cue
    /// event's other entity.
    #[must_use]
    pub fn with_source(mut self, source: Entity) -> Self {
        self.source = Some(source);
        self
    }

    /// The request, at `scale`: what the effect's curve reads for its
    /// factor.
    ///
    /// # Panics
    ///
    /// When `scale` is not finite.
    #[must_use]
    #[track_caller]
    pub fn with_scale(mut self, scale: f32) -> Self {
        assert!(
            scale.is_finite(),
            "EffectRequest::with_scale: scale must be finite (got {scale})"
        );
        self.scale = scale;
        self
    }

    /// The entity the effect goes on.
    #[must_use]
    pub fn target(&self) -> Entity {
        self.target
    }

    /// The effect.
    #[must_use]
    pub fn effect(&self) -> &DataRef<Effect> {
        &self.effect
    }

    /// The entity it comes from, when it has one.
    #[must_use]
    pub fn source(&self) -> Option<Entity> {
        self.source
    }

    /// The scale its curve reads.
    #[must_use]
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// The amount a status's application builds by, before its status
    /// effect.
    #[must_use]
    pub fn amount(&self) -> f32 {
        self.amount
    }

    /// The status effect it names, when it names one.
    #[must_use]
    pub fn status_effect(&self) -> Option<f32> {
        self.status_effect
    }

    /// The lines it carries onto its instance.
    pub fn lines(&self) -> impl Iterator<Item = (&str, &Line)> {
        self.lines.iter().map(|(stat, line)| (stat.as_str(), line))
    }

    /// The damage over time a second it fixes, when it fixes one.
    #[must_use]
    pub fn rate(&self) -> Option<f32> {
        self.rate
    }

    /// Applies the effect now, so the caller knows the outcome in the same
    /// step: the game's immediate form, since every kit path queues.
    pub fn apply(self, world: &mut World) -> Applied {
        resolve_effect(world, &self)
    }

    /// Applies the effect now as an instance of its own: it never stacks
    /// on an instance of an equal effect, so two equal inline effects keep
    /// two instances, each ended by its serial ([`end_effect_serial`]),
    /// as worn items' statuses are. The outcome and the new instance's
    /// serial; none when it was blocked, ignored or instant.
    pub fn apply_apart(self, world: &mut World) -> (Applied, Option<u64>) {
        resolve_with(world, &self, Resolve::APART)
    }

    /// Queues the request for [`EFFECT_RESOLVE`], this step's when it has
    /// not run yet, else the next step's. False, queueing nothing, when the
    /// World has no [`EffectsPlugin`] queue.
    pub fn queue(self, world: &mut World) -> bool {
        queue_request(world, self, false)
    }
}

/// Ends `effect`'s instance on `entity` early: its modifiers and tags
/// leave, [`EffectExpired`] goes out with `ended` set, its `on_expire`
/// does not apply and its `on_end` outputs queue for chemistry. Whether
/// there was one.
pub fn end_effect(world: &mut World, entity: Entity, effect: &DataRef<Effect>) -> bool {
    end_effect_at(world, entity, effect, 0, 0)
}

/// Ends the instance numbered `serial` on `entity` early, as
/// [`end_effect`] ends one by its effect: what an
/// [`apply_apart`](EffectRequest::apply_apart) instance is ended by.
/// Whether there was one.
pub fn end_effect_serial(world: &mut World, entity: Entity, serial: u64) -> bool {
    end_by_serial(world, entity, serial, false)
}

/// [`end_effect_serial`] with no [`EffectExpired`], no `on_end` outputs and
/// no trace: a restore's rebuild of a worn item's status, which no cue may
/// hear.
pub(crate) fn end_effect_serial_quietly(world: &mut World, entity: Entity, serial: u64) -> bool {
    end_by_serial(world, entity, serial, true)
}

/// [`EffectRequest::apply_apart`] with no [`EffectApplied`] and no trace;
/// the new instance's serial.
pub(crate) fn apply_apart_quietly(world: &mut World, request: &EffectRequest) -> Option<u64> {
    resolve_with(
        world,
        request,
        Resolve {
            apart: true,
            quiet: true,
            place: None,
        },
    )
    .1
}

/// Where an instance stands on its holder: its serial, its index among the
/// holder's and its lines' places on their stats and resistances. What
/// [`apply_apart_quietly_at`] puts one back by.
pub(crate) struct InstancePlace {
    serial: u64,
    at: usize,
    stats: StatPlaces,
    resist: ResistPlaces,
}

/// Where the instance numbered `serial` stands on `entity`.
pub(crate) fn instance_place(world: &World, entity: Entity, serial: u64) -> Option<InstancePlace> {
    let at = world
        .get::<Effects>(entity)?
        .instances
        .iter()
        .position(|instance| instance.serial == serial)?;
    let source = source_at(world, entity, serial);
    let stats = world.get::<Stats>(entity);
    let resist = world.get::<Resist>(entity);
    Some(InstancePlace {
        serial,
        at,
        stats: stats.map_or_else(StatPlaces::default, |stats| stats.places_of(&source)),
        resist: resist.map_or_else(ResistPlaces::default, |resist| resist.places_of(&source)),
    })
}

/// [`apply_apart_quietly`] in the place of an instance a worn item's
/// re-wear just ended, its holder settled before the end: the new one
/// takes `place`'s serial and stands where that one stood, each line where
/// its earlier ones did, and the holder's next serial stays, so a status
/// gained after a load is numbered, and draws, as in the run that saved.
/// The status was there already, so a holder that is dead or despawning
/// takes it back (Sexton's step 8).
pub(crate) fn apply_apart_quietly_at(
    world: &mut World,
    request: &EffectRequest,
    place: &InstancePlace,
) -> Option<u64> {
    let mode = Resolve {
        apart: true,
        quiet: true,
        place: Some((place.serial, place.at)),
    };
    let serial = resolve_with(world, request, mode).1?;
    let source = source_at(world, request.target, serial);
    if let Some(stats) = world.get_mut::<Stats>(request.target) {
        stats.put_back(&source, &place.stats);
    }
    if let Some(resist) = world.get_mut::<Resist>(request.target) {
        resist.put_back(&source, &place.resist);
    }
    Some(serial)
}

/// Ends the instance numbered `serial` on `entity`, quietly or not.
fn end_by_serial(world: &mut World, entity: Entity, serial: u64, quiet: bool) -> bool {
    // A holder's inputs settle before they change (redo 8.9).
    crate::sim::settle(world, entity);
    let Some(effects) = world.get::<Effects>(entity) else {
        return false;
    };
    let Some(at) = effects
        .instances
        .iter()
        .position(|instance| instance.serial == serial)
    else {
        return false;
    };
    // Read in place: a check that cloned the effect's reference would
    // allocate on every end.
    if is_sim_instance(world, entity, &effects.instances[at].effect) {
        return end_sim_status(world, entity, serial, false, quiet);
    }
    let slot = world.get_mut::<Effects>(entity).unwrap();
    let mut effects = std::mem::take(slot);
    let instance = effects.remove_instance(at);
    release(world, entity, &mut effects, &instance);
    put_back(world, entity, effects);
    if !quiet {
        send_expired(world, entity, instance.effect.id().map(str::to_owned), true);
        queue_on_end(world, entity, &instance, 0);
    }
    true
}

/// [`end_effect`], its `on_end` outputs queued `depth` reactions deep: a
/// chemistry `remove` output's; at the site numbered `site` on a holder
/// with a body, the instance sited there, else (0) the first (redo 8.9).
pub(crate) fn end_effect_at(
    world: &mut World,
    entity: Entity,
    effect: &DataRef<Effect>,
    site: u8,
    depth: u8,
) -> bool {
    crate::sim::settle(world, entity);
    let Some(at) = find_keyed(world, entity, effect, site, site == 0) else {
        return false;
    };
    let serial = world.get::<Effects>(entity).unwrap().instances[at].serial;
    if is_sim_instance(world, entity, effect) {
        return end_sim_status(world, entity, serial, false, false);
    }
    let slot = world.get_mut::<Effects>(entity).unwrap();
    let mut effects = std::mem::take(slot);
    let instance = effects.remove_instance(at);
    release(world, entity, &mut effects, &instance);
    put_back(world, entity, effects);
    send_expired(world, entity, instance.effect.id().map(str::to_owned), true);
    queue_on_end(world, entity, &instance, depth);
    true
}

/// Whether an instance of `effect` on `entity` is the sim's: a sim status
/// on a holder (redo 8.9).
fn is_sim_instance(world: &World, entity: Entity, effect: &DataRef<Effect>) -> bool {
    definition(world, effect).is_some_and(Effect::is_sim_status)
        && crate::sim::pass::holds(world, entity)
}

/// The source a sim status's band lines go under, sited as its instance
/// is (redo 8.9).
fn band_source(world: &World, entity: Entity, serial: u64) -> String {
    match crate::sim::body::instance_site(world, entity, serial) {
        Some(site) => format!("effect#{serial}.band@{site}"),
        None => format!("effect#{serial}.band"),
    }
}

/// The modifier source of `entity`'s instance numbered `serial`:
/// `effect#{serial}`, or `effect#{serial}@{site}` while sited, which reads
/// at another site skip (redo 8.9).
fn source_at(world: &World, entity: Entity, serial: u64) -> String {
    match crate::sim::body::instance_site(world, entity, serial) {
        Some(site) => format!("effect#{serial}@{site}"),
        None => EffectInstance::source_of(serial),
    }
}

/// The position of `entity`'s instance of `effect` keyed by the site
/// numbered `site` (redo 8.9): on a holder with a body, the one sited
/// there, or unsited for 0 or a site its plan lacks; without a body, or
/// for `any`, the first.
fn find_keyed(
    world: &World,
    entity: Entity,
    effect: &DataRef<Effect>,
    site: u8,
    any: bool,
) -> Option<usize> {
    let effects = world.get::<Effects>(entity)?;
    let body = if any {
        None
    } else {
        world.get::<crate::sim::body::Body>(entity)
    };
    let Some(body) = body else {
        return effects.find(effect);
    };
    let name = crate::sim::body::site_name(world, entity, site);
    effects
        .instances
        .iter()
        .position(|instance| instance.effect == *effect && body.site_of(instance.serial) == name)
}

/// Takes the sim status instance numbered `serial` off `entity` (redo
/// 8.9): its lines, tags and band lines leave. The instance, when there
/// was one.
pub(crate) fn sim_take(world: &mut World, entity: Entity, serial: u64) -> Option<EffectInstance> {
    let slot = world.get_mut::<Effects>(entity)?;
    let at = slot
        .instances
        .iter()
        .position(|instance| instance.serial == serial)?;
    let mut effects = std::mem::take(slot);
    let instance = effects.remove_instance(at);
    release(world, entity, &mut effects, &instance);
    let source = band_source(world, entity, serial);
    if let Some(stats) = world.get_mut::<Stats>(entity) {
        stats.remove_modifiers(&source);
    }
    put_back(world, entity, effects);
    Some(instance)
}

/// Ends the sim status instance numbered `serial` on `entity` (redo 8.9):
/// its lines, tags and band lines leave, its span with them,
/// [`EffectExpired`] goes out (`ended` unless it `expired`), and its
/// `on_expire` (when it expired: ran out or its hours passed) and its
/// `on_end` run as sim outputs at once, not queued for chemistry; a
/// `quiet` end sends and runs nothing. Each band it held is left with it,
/// a crossing for the next pass to send while a game hears them, but for
/// a quiet end. Whether there was one.
pub(crate) fn end_sim_status(
    world: &mut World,
    entity: Entity,
    serial: u64,
    expired: bool,
    quiet: bool,
) -> bool {
    // Its outputs land at its site, which outlives it (redo 8.9).
    let site = crate::sim::body::instance_site_index(world, entity, serial);
    // Each band it holds is left with it: the crossings' cause, read while
    // it stands.
    let cause = if quiet {
        None
    } else {
        crossing_cause(world, entity, serial)
    };
    let Some(instance) = sim_take(world, entity, serial) else {
        return false;
    };
    crate::sim::pass::status_gone(world, entity, serial);
    if quiet {
        return true;
    }
    if let Some(cause) = cause
        && !instance.bands.is_empty()
    {
        let left: Vec<usize> = (0..instance.bands.len()).rev().collect();
        crate::sim::pass::status_crossed(world, entity, serial, None, &cause, &left, &[]);
    }
    send_expired(
        world,
        entity,
        instance.effect.id().map(str::to_owned),
        !expired,
    );
    let (on_expire, on_end) = definition(world, &instance.effect)
        .map(|effect| (effect.on_expire.clone(), effect.on_end.clone()))
        .unwrap_or_default();
    if expired && let Some(on_expire) = on_expire {
        let mut next = EffectRequest::new(entity, on_expire).at_site_index(site);
        if let Some(source) = instance.source {
            next = next.with_source(source);
        }
        next.apply(world);
    }
    crate::sim::outputs::run(world, entity, site, &on_end);
    true
}

/// `entity`'s sim status instance numbered `serial` at intensity `x`
/// (redo 8.9): its mirror written, its factor following its curve, and its
/// lines placed again when the factor moved or its holder's strength reads
/// any line.
pub(crate) fn sim_mirror(world: &mut World, entity: Entity, serial: u64, x: f64) {
    let Some(effects) = world.get::<Effects>(entity) else {
        return;
    };
    let Some(i) = effects
        .instances
        .iter()
        .position(|instance| instance.serial == serial)
    else {
        return;
    };
    let mirror = x as f32;
    if mirror.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return;
    }
    let instance = &effects.instances[i];
    let Some(effect) = definition(world, &instance.effect) else {
        return;
    };
    let factor = factor_of(world, effect, mirror);
    let strength = holder_factor_at(
        world,
        entity,
        StatId::STATUS_STRENGTH,
        instance.effect.id(),
        &instance.granted,
        FactorAt::Instance(serial),
    );
    let lined = effect.has_lines() || !instance.lines.is_empty();
    let place = lined
        && ((factor != instance.factor && effect.scales(Scaled::scales_modifiers))
            || strength.is_some());
    let effect = if place { Some(effect.clone()) } else { None };
    let slot = world.get_mut::<Effects>(entity).unwrap();
    let mut effects = std::mem::take(slot);
    let instance = &mut effects.instances[i];
    instance.intensity = Some(mirror);
    instance.factor = factor;
    if let Some(effect) = effect {
        remove_modifiers(world, entity, serial);
        place_modifiers(world, entity, &effect, &effects.instances[i], false);
    }
    put_back(world, entity, effects);
}

/// What [`sim_mirror`] writes on a holder without a body whose rows are
/// out of the World (the sim pass's systems fork), its definitions found
/// by `definition` and `curve_of`: `Ok(Some((i, mirror, factor)))` for
/// instance `i`, `Ok(None)` when it writes nothing, `Err(())` when it would
/// place the instance's lines again, which the serial pass runs.
pub(crate) fn mirror_own<'a>(
    effects: &'a Effects,
    stats: &Stats,
    tags: Option<&Tags>,
    definition: impl FnOnce(&'a DataRef<Effect>) -> Option<&'a Effect>,
    curve_of: impl FnOnce(&'a DataRef<Curve>) -> Option<&'a Curve>,
    serial: u64,
    x: f64,
) -> Result<Option<(usize, f32, f32)>, ()> {
    let Some(i) = effects
        .instances
        .iter()
        .position(|instance| instance.serial == serial)
    else {
        return Ok(None);
    };
    let mirror = x as f32;
    if mirror.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return Ok(None);
    }
    let instance = &effects.instances[i];
    let Some(effect) = definition(&instance.effect) else {
        return Ok(None);
    };
    let factor = factor_with(effect, mirror, curve_of);
    let strength = holder_factor_own(
        stats,
        tags,
        StatId::STATUS_STRENGTH,
        instance.effect.id(),
        &instance.granted,
    );
    let lined = effect.has_lines() || !instance.lines.is_empty();
    let place = lined
        && ((factor != instance.factor && effect.scales(Scaled::scales_modifiers))
            || strength.is_some());
    if place {
        return Err(());
    }
    Ok(Some((i, mirror, factor)))
}

/// Writes [`mirror_own`]'s answer on instance `i`.
pub(crate) fn mirror_write(effects: &mut Effects, i: usize, mirror: f32, factor: f32) {
    let instance = &mut effects.instances[i];
    instance.intensity = Some(mirror);
    instance.factor = factor;
    #[cfg(test)]
    effects.check_ids();
}

/// Brings `entity`'s sim status instance numbered `serial` to `reached`
/// bands at its event's world time `t` (redo 8.9): a band left gives back
/// its tags, the highest first; a band entered grants its own, the lowest
/// first; the highest band held puts its lines on the holder under its own
/// source. The bands left and the bands entered, in that order each, and
/// each a crossing for the next pass to send while a game hears them.
pub(crate) fn sim_reach(
    world: &mut World,
    entity: Entity,
    serial: u64,
    reached: usize,
    t: u64,
) -> (Vec<usize>, Vec<usize>) {
    let Some(effects) = world.get::<Effects>(entity) else {
        return (Vec::new(), Vec::new());
    };
    let Some(i) = effects
        .instances
        .iter()
        .position(|instance| instance.serial == serial)
    else {
        return (Vec::new(), Vec::new());
    };
    if effects.instances[i].bands.len() == reached {
        return (Vec::new(), Vec::new());
    }
    let Some(effect) = definition(world, &effects.instances[i].effect).cloned() else {
        return (Vec::new(), Vec::new());
    };
    // The crossings' cause, read before the bands' own tags and lines move.
    let cause = crossing_cause(world, entity, serial);
    let slot = world.get_mut::<Effects>(entity).unwrap();
    let mut effects = std::mem::take(slot);
    let Effects {
        instances, granted, ..
    } = &mut effects;
    let instance = &mut instances[i];
    let (mut left, mut entered) = (Vec::new(), Vec::new());
    while instance.bands.len() > reached {
        let band = instance.bands.len() - 1;
        let count = instance.bands.pop().map_or(0, |count| count as usize);
        let from = instance.granted.len().saturating_sub(count);
        release_tags(world, entity, granted, &instance.granted[from..]);
        instance.granted.truncate(from);
        left.push(band);
    }
    while instance.bands.len() < reached.min(effect.bands.len()) {
        let band = instance.bands.len();
        let before = instance.granted.len();
        grant(world, entity, granted, instance, &effect.bands[band].grant);
        instance
            .bands
            .push((instance.granted.len() - before) as u32);
        entered.push(band);
    }
    let held = instance.bands.len();
    let source = band_source(world, entity, serial);
    if let Some(stats) = world.get_mut::<Stats>(entity) {
        stats.remove_modifiers(&source);
        if let Some(band) = held.checked_sub(1) {
            for (stat, line) in effect.band_lines(band) {
                stats.add_line(stat, &source, line.clone());
            }
        }
    }
    put_back(world, entity, effects);
    if let Some(cause) = cause {
        crate::sim::pass::status_crossed(world, entity, serial, Some(t), &cause, &left, &entered);
    }
    (left, entered)
}

/// What moves `entity`'s sim status numbered `serial`, for its bands'
/// crossings: its entry's ID, its source while it lives, and each line in
/// force on the holder's `status_rate` as the instance's rate reads it.
/// `None` while no game hears the crossings, or without the instance.
fn crossing_cause(
    world: &World,
    entity: Entity,
    serial: u64,
) -> Option<crate::sim::pass::StatusCause> {
    if !crate::sim::pass::hears_crossings(world) {
        return None;
    }
    let instance = world
        .get::<Effects>(entity)?
        .instances
        .iter()
        .find(|instance| instance.serial == serial)?;
    let mut lines = Vec::new();
    if let Some(stats) = world.get::<Stats>(entity) {
        let site = crate::sim::body::instance_site(world, entity, serial);
        let site_tags = site.map_or(&[][..], |site| {
            crate::sim::body::site_tags(world, entity, site)
        });
        with_factor_read(
            world.get::<Tags>(entity),
            instance.effect.id(),
            &instance.granted,
            site,
            site_tags,
            |read| crate::sim::pass::lines_in_force(stats, read, Stats::STATUS_RATE, &mut lines),
        );
    }
    Some(crate::sim::pass::StatusCause {
        effect: instance.effect.id().map(str::to_owned),
        source: instance.source.filter(|&source| world.is_alive(source)),
        lines,
    })
}

/// Tests' [`consume_at`] at no site.
#[cfg(test)]
pub(crate) fn consume(
    world: &mut World,
    entity: Entity,
    effect: &DataRef<Effect>,
    amount: f32,
    depth: u8,
) -> bool {
    consume_at(world, entity, effect, amount, 0, depth)
}

/// Takes `amount` off the intensity of `effect`'s instance on `entity`, a
/// status's: its bands, factor and modifiers follow, and at 0 it has run
/// out, as a decay does, its `on_end` outputs queued `depth` reactions
/// deep. At the site numbered `site` of the holder's body plan, the
/// instance sited there; for 0, the first (redo 8.9). False, changing
/// nothing, without such a status.
pub(crate) fn consume_at(
    world: &mut World,
    entity: Entity,
    effect: &DataRef<Effect>,
    amount: f32,
    site: u8,
    depth: u8,
) -> bool {
    crate::sim::settle(world, entity);
    // At a site, the instance sited there (redo 8.9).
    let Some(at) = find_keyed(world, entity, effect, site, site == 0) else {
        return false;
    };
    let slot = world.get_mut::<Effects>(entity).unwrap();
    let Some(was) = slot.instances[at].intensity else {
        return false;
    };
    let serial = slot.instances[at].serial;
    // A sim status takes the amount off its span, in `f64` (redo 8.9).
    if definition(world, effect).is_some_and(Effect::is_sim_status)
        && crate::sim::pass::holds(world, entity)
    {
        let value =
            crate::sim::pass::status_value(world, entity, serial).unwrap_or_else(|| f64::from(was));
        let rest = value - f64::from(amount);
        if rest > 0.0 {
            crate::sim::pass::status_set(world, entity, serial, rest, None, Refresh::Keep, false);
            sim_mirror(world, entity, serial, rest);
        } else {
            end_sim_status(world, entity, serial, true, false);
        }
        return true;
    }
    let slot = world.get_mut::<Effects>(entity).unwrap();
    let mut effects = std::mem::take(slot);
    let rest = count_down(was, amount);
    if rest > 0.0 {
        effects.instances[at].intensity = Some(rest);
        follow_intensity(world, entity, &mut effects, at);
        put_back(world, entity, effects);
        return true;
    }
    let instance = effects.remove_instance(at);
    release(world, entity, &mut effects, &instance);
    put_back(world, entity, effects);
    expire(world, entity, &instance, depth);
    true
}

/// An instance's end in its time: [`EffectExpired`], its `on_expire`
/// queued as the step's transition and its `on_end` outputs, both `depth`
/// reactions deep (0 from a tick).
fn expire(world: &mut World, entity: Entity, instance: &EffectInstance, depth: u8) {
    send_expired(
        world,
        entity,
        instance.effect.id().map(str::to_owned),
        false,
    );
    let on_expire = definition(world, &instance.effect).and_then(|effect| effect.on_expire.clone());
    if let Some(on_expire) = on_expire {
        let site = crate::sim::body::instance_site_index(world, entity, instance.serial);
        let mut next = EffectRequest::new(entity, on_expire)
            .at_depth(depth)
            .at_site_index(site);
        if let Some(source) = instance.source {
            next = next.with_source(source);
        }
        queue_request(world, next, true);
    }
    queue_on_end(world, entity, instance, depth);
}

/// Queues `instance`'s `on_end` outputs on `entity` for chemistry, `depth`
/// reactions deep, credited to its source, when its effect has any.
fn queue_on_end(world: &mut World, entity: Entity, instance: &EffectInstance, depth: u8) {
    let ends = definition(world, &instance.effect).is_some_and(|effect| !effect.on_end.is_empty());
    if ends {
        let list = StatusList {
            effect: instance.effect.clone(),
            band: None,
        };
        let site = crate::sim::body::instance_site_index(world, entity, instance.serial);
        queue_status_list_at(
            world,
            Receiver::Entity(entity),
            site,
            list,
            depth,
            instance.source,
        );
    }
}

/// An effect applied or stacked, sent once [`EffectsPlugin`] has registered
/// its queue: the cue event `effect_applied`, whose other entity is the
/// source and whose amount is the stacks. Build one with
/// [`EffectApplied::new`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct EffectApplied {
    /// The entity the effect went on.
    pub entity: Entity,
    /// The entity it came from, when the request named one.
    pub source: Option<Entity>,
    /// The instance's stacks after the request; 1 for an instant effect.
    pub stacks: u32,
    /// The effect's entry ID; `None` for an effect written in place.
    pub id: Option<String>,
    /// A new instance or an instant effect's landing; `false` for a stack
    /// or a refresh of one the entity holds. A cue rule's `fresh` reads it.
    pub fresh: bool,
}

impl EffectApplied {
    /// An event with these fields, no source, no ID and not fresh.
    #[must_use]
    pub fn new(entity: Entity, stacks: u32) -> Self {
        Self {
            entity,
            source: None,
            stacks,
            id: None,
            fresh: false,
        }
    }

    /// The event, of a new instance or an instant effect's landing.
    #[must_use]
    pub fn with_fresh(mut self) -> Self {
        self.fresh = true;
        self
    }

    /// The event, from `source`.
    #[must_use]
    pub fn with_source(mut self, source: Entity) -> Self {
        self.source = Some(source);
        self
    }

    /// The event, of the entry `id`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// An effect's instance ended, sent once [`EffectsPlugin`] has registered
/// its queue: the cue event `effect_expired`. Build one with
/// [`EffectExpired::new`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct EffectExpired {
    /// The entity the effect was on.
    pub entity: Entity,
    /// The effect's entry ID; `None` for an effect written in place.
    pub id: Option<String>,
    /// [`end_effect`] ended it, before its time.
    pub ended: bool,
}

impl EffectExpired {
    /// An event with these fields and no ID.
    #[must_use]
    pub fn new(entity: Entity, ended: bool) -> Self {
        Self {
            entity,
            id: None,
            ended,
        }
    }

    /// The event, of the entry `id`.
    #[must_use]
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// The queued requests, a World resource the plugin inserts: the step's
/// `on_expire` transitions, which resolve first, and the rest.
#[derive(Debug, Default, Clone)]
pub(crate) struct EffectRequests {
    expiries: Vec<EffectRequest>,
    requests: Vec<EffectRequest>,
    /// The sited requests' site names, the expiries first: a capture's
    /// copy's, or a load's until its restore maps them back (redo 8.9).
    sites: SavedSites,
}

impl EffectRequests {
    /// Each request's target and site, the expiries first.
    fn carriers(&self) -> impl Iterator<Item = (Entity, u8)> + '_ {
        self.expiries
            .iter()
            .chain(&self.requests)
            .map(|request| (request.target, request.site))
    }
}

/// The name a save holds [`EffectRequests`] under.
const EFFECT_REQUESTS: &str = "effect_requests";

/// `Effects` saved with each instance's source by save ID, under the
/// instance's serial.
fn effects_saved() -> SaveOptions<Effects> {
    SaveOptions::<Effects>::new().refs(RefCodec {
        save: |effects, out: &mut RefWriter<'_>| {
            for instance in &effects.instances {
                if let Some(source) = instance.source {
                    out.put(&instance.serial.to_string(), source);
                }
            }
        },
        load: |effects, refs: &RefReader<'_>| {
            for instance in &mut effects.instances {
                if let Some(source) = refs.first(&instance.serial.to_string()) {
                    instance.source = Some(source);
                }
            }
        },
        keys: |effects| {
            effects
                .instances
                .iter()
                .map(|instance| instance.serial.to_string())
                .collect()
        },
    })
}

/// An [`EffectRequest`] in a save, its target and source by reference.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EffectRequestSave {
    effect: DataRef<Effect>,
    #[serde(default = "one_f32")]
    scale: f32,
    #[serde(
        default = "one_f32",
        skip_serializing_if = "is_one",
        deserialize_with = "non_negative"
    )]
    amount: f32,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "optional_non_negative"
    )]
    status_effect: Option<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    lines: Vec<StatModifierDef>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "optional_non_negative"
    )]
    rate: Option<f32>,
    #[serde(default, skip_serializing_if = "is_zero")]
    depth: u8,
    /// Its site's name: the queue's saved sites hold it (redo 8.9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    site: Option<String>,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(value: &u8) -> bool {
    *value == 0
}

impl From<&EffectRequest> for EffectRequestSave {
    fn from(request: &EffectRequest) -> Self {
        Self {
            effect: request.effect.clone(),
            scale: request.scale,
            amount: request.amount,
            status_effect: request.status_effect,
            lines: request
                .lines
                .iter()
                .map(|(stat, line)| StatModifierDef::of(stat.clone(), line))
                .collect(),
            rate: request.rate,
            depth: request.depth,
            site: None,
        }
    }
}

impl From<EffectRequestSave> for EffectRequest {
    fn from(saved: EffectRequestSave) -> Self {
        Self {
            target: Entity::PLACEHOLDER,
            effect: saved.effect,
            source: None,
            scale: saved.scale,
            amount: saved.amount,
            status_effect: saved.status_effect,
            lines: saved
                .lines
                .into_iter()
                .map(StatModifierDef::into_line)
                .collect(),
            rate: saved.rate,
            depth: saved.depth,
            site: 0,
        }
    }
}

/// [`EffectRequests`] in a save: the step's expiries and the rest.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EffectRequestsSave {
    #[serde(default)]
    expiries: Vec<EffectRequestSave>,
    #[serde(default)]
    requests: Vec<EffectRequestSave>,
}

impl From<&EffectRequests> for EffectRequestsSave {
    fn from(requests: &EffectRequests) -> Self {
        let named = |offset: usize| {
            move |(index, request): (usize, &EffectRequest)| {
                let mut saved = EffectRequestSave::from(request);
                saved.site = requests.sites.name(offset + index).map(str::to_owned);
                saved
            }
        };
        Self {
            expiries: requests.expiries.iter().enumerate().map(named(0)).collect(),
            requests: requests
                .requests
                .iter()
                .enumerate()
                .map(named(requests.expiries.len()))
                .collect(),
        }
    }
}

impl From<EffectRequestsSave> for EffectRequests {
    fn from(saved: EffectRequestsSave) -> Self {
        let mut sites = SavedSites::default();
        let mut load = |list: Vec<EffectRequestSave>, offset: usize| -> Vec<EffectRequest> {
            list.into_iter()
                .enumerate()
                .map(|(index, mut request)| {
                    if let Some(site) = request.site.take() {
                        sites.push(offset + index, site);
                    }
                    request.into()
                })
                .collect()
        };
        let expiries = load(saved.expiries, 0);
        let requests = load(saved.requests, expiries.len());
        Self {
            expiries,
            requests,
            sites,
        }
    }
}

/// The queued effect requests a save holds: a copy naming each sited
/// request's site, or the queue itself while none is (redo 8.9).
fn effect_requests_capture(
    world: &World,
    _: Option<Entity>,
    requests: &EffectRequests,
) -> Option<EffectRequests> {
    if requests.sites.is_empty() && requests.carriers().all(|(_, site)| site == 0) {
        return None;
    }
    let mut copy = requests.clone();
    copy.sites = SavedSites::of(world, requests.carriers());
    Some(copy)
}

/// Maps the loaded queue's saved site names back to each target's plan
/// (redo 8.9).
pub(crate) fn restore_sites(world: &mut World, warned: &mut bool) {
    let Some(names) = world
        .get_resource_mut::<EffectRequests>()
        .map(|requests| requests.sites.take())
    else {
        return;
    };
    if names.is_empty() {
        return;
    }
    let indices: Vec<(usize, u8)> = {
        let requests = world.resource::<EffectRequests>();
        names
            .iter()
            .filter_map(|(position, name)| {
                let position = *position as usize;
                let target = requests.carriers().nth(position)?.0;
                Some((
                    position,
                    crate::sim::body::loaded_site(world, target, name, warned),
                ))
            })
            .collect()
    };
    let requests = world.resource_mut::<EffectRequests>();
    let expiries = requests.expiries.len();
    for (position, index) in indices {
        let request = if position < expiries {
            requests.expiries.get_mut(position)
        } else {
            requests.requests.get_mut(position - expiries)
        };
        if let Some(request) = request {
            request.site = index;
        }
    }
}

/// The queued effect requests' lists by name, for their references' keys.
fn effect_lists(requests: &EffectRequests) -> [(&'static str, &Vec<EffectRequest>); 2] {
    [
        ("expiry", &requests.expiries),
        ("request", &requests.requests),
    ]
}

/// The queued effect requests, saved so a request queued after a step's
/// resolve resolves once after a load; each target and source by save ID.
fn effect_requests_saved() -> SaveOptions<EffectRequests> {
    SaveOptions::<EffectRequests>::form::<EffectRequestsSave>()
        .capture_as(effect_requests_capture)
        .refs(RefCodec {
            save: |requests, out: &mut RefWriter<'_>| {
                for (list, queued) in effect_lists(requests) {
                    for (index, request) in queued.iter().enumerate() {
                        out.put(&format!("{list}.{index}.target"), request.target);
                        if let Some(source) = request.source {
                            out.put(&format!("{list}.{index}.source"), source);
                        }
                    }
                }
            },
            load: |requests, refs: &RefReader<'_>| {
                for (list, queued) in [
                    ("expiry", &mut requests.expiries),
                    ("request", &mut requests.requests),
                ] {
                    for (index, request) in queued.iter_mut().enumerate() {
                        if let Some(target) = refs.first(&format!("{list}.{index}.target")) {
                            request.target = target;
                        }
                        if let Some(source) = refs.first(&format!("{list}.{index}.source")) {
                            request.source = Some(source);
                        }
                    }
                }
            },
            keys: |requests| {
                effect_lists(requests)
                    .into_iter()
                    .flat_map(|(list, queued)| {
                        (0..queued.len()).flat_map(move |index| {
                            [
                                format!("{list}.{index}.target"),
                                format!("{list}.{index}.source"),
                            ]
                        })
                    })
                    .collect()
            },
        })
}

/// Queues `request`, in the expiries list when `expiry`; whether the World
/// has the queue.
fn queue_request(world: &mut World, request: EffectRequest, expiry: bool) -> bool {
    match world.get_resource_mut::<EffectRequests>() {
        Some(requests) => {
            if expiry {
                requests.expiries.push(request);
            } else {
                requests.requests.push(request);
            }
            true
        }
        None => false,
    }
}

/// Why a request or an instance's work did not run, for the trace.
const GONE: &str = "the target is gone, despawning or dead";
const NO_EFFECT: &str = "the World's data has no such effect";
const BLOCKED: &str = "the target carries a blocking tag";
const NO_STATS: &str = "the target has no Stats for the modifiers";
const NO_RESIST: &str = "the target has no Resist for the modifiers";
const NO_RESTORE: &str = "the target has no Stats with the restore's stat and its max";
const SUPPRESSED: &str = "the target carries a suppressing tag";
const NO_BUILD: &str = "the status builds no intensity";
const NO_FUEL: &str = "the holder has no Stats with the fuel's stat";
const NO_SIM: &str = "the effect is a sim status and the sim does not run the target";
const NO_DELTA: &str = "the sim takes no amount on the restore's stat, a derived one";

/// Traces why `request`'s work on `target` did not run.
fn skip(world: &mut World, target: Entity, action: &'static str, why: &'static str) {
    trace(world, target, || TraceKind::Skipped {
        event: "effect",
        action,
        why,
    });
}

/// `effect`'s definition: the one in place, or the entry the World's data
/// holds now.
pub(crate) fn definition<'a>(world: &'a World, effect: &'a DataRef<Effect>) -> Option<&'a Effect> {
    match world.get_resource::<DataRegistry>() {
        Some(data) => effect.resolve(data),
        None => effect.as_inline(),
    }
}

/// `curve`'s definition, as [`definition`] finds an effect's.
fn curve_of<'a>(world: &'a World, curve: &'a DataRef<Curve>) -> Option<&'a Curve> {
    match world.get_resource::<DataRegistry>() {
        Some(data) => curve.resolve(data),
        None => curve.as_inline(),
    }
}

/// The factor `effect` takes at `scale`: its curve there, 1 without a
/// curve, never below 0.
pub(crate) fn factor_of(world: &World, effect: &Effect, scale: f32) -> f32 {
    factor_with(effect, scale, |curve| curve_of(world, curve))
}

/// [`factor_of`], its curve found by `curve_of` (the sim pass's systems
/// fork reads the round's definitions, not the World's).
pub(crate) fn factor_with<'a>(
    effect: &'a Effect,
    scale: f32,
    curve_of: impl FnOnce(&'a DataRef<Curve>) -> Option<&'a Curve>,
) -> f32 {
    effect.scale.as_ref().map_or(1.0, |(curve, _)| {
        curve_of(curve).map_or(1.0, |curve| curve.at(scale).max(0.0))
    })
}

/// Calls `read` with the name `status.<id>` for the effect `id`, built in
/// a buffer on the stack, so a read allocates nothing; `None` for an
/// effect written in place.
fn with_status_name<R>(id: Option<&str>, read: impl FnOnce(Option<&str>) -> R) -> R {
    const PREFIX: &[u8] = b"status.";
    let Some(id) = id else {
        return read(None);
    };
    let mut buffer = [0_u8; 96];
    let len = PREFIX.len() + id.len();
    if len <= buffer.len() {
        buffer[..PREFIX.len()].copy_from_slice(PREFIX);
        buffer[PREFIX.len()..len].copy_from_slice(id.as_bytes());
        read(std::str::from_utf8(&buffer[..len]).ok())
    } else {
        let name = format!("status.{id}");
        read(Some(&name))
    }
}

/// `holder`'s factor stat `factor` for an instance of the effect `id`
/// whose granted tags are `granted` (redo 8.9): its value read in the
/// instance's context (`status.<id>` and those tags) with the holder's
/// tags, over a base of 1 where the holder lacks the stat. `None` when
/// the holder lacks both the stat and any line on it, so a holder without
/// factors takes a branch and no allocation.
pub(crate) fn holder_factor(
    world: &World,
    holder: Entity,
    factor: StatId,
    id: Option<&str>,
    granted: &[String],
) -> Option<f64> {
    holder_factor_at(world, holder, factor, id, granted, FactorAt::Holder)
}

/// [`holder_factor`] read `at` a site of the holder's body (redo 8.9): a
/// sited instance's reads take the lines sited there and the unsited
/// ones, with the site's tags in their context.
pub(crate) fn holder_factor_at(
    world: &World,
    holder: Entity,
    factor: StatId,
    id: Option<&str>,
    granted: &[String],
    at: FactorAt<'_>,
) -> Option<f64> {
    let stats = world.get::<Stats>(holder)?;
    if stats.get_id(factor).is_none() && !stats.has_lines_id(factor) {
        return None;
    }
    let tags = world.get::<Tags>(holder);
    // A sited instance reads at its site, with the site's tags (redo 8.9).
    let site = match at {
        FactorAt::Holder => None,
        FactorAt::Site(site) => Some(site),
        FactorAt::Instance(serial) => crate::sim::body::instance_site(world, holder, serial),
    };
    let site_tags = site.map_or(&[][..], |site| {
        crate::sim::body::site_tags(world, holder, site)
    });
    Some(holder_factor_rows(
        stats, tags, factor, id, granted, site, site_tags,
    ))
}

/// [`holder_factor_at`] for a holder without a body, whose rows are out of
/// the World (the sim pass's systems fork): its instances sit at no site.
pub(crate) fn holder_factor_own(
    stats: &Stats,
    tags: Option<&Tags>,
    factor: StatId,
    id: Option<&str>,
    granted: &[String],
) -> Option<f64> {
    if stats.get_id(factor).is_none() && !stats.has_lines_id(factor) {
        return None;
    }
    Some(holder_factor_rows(
        stats,
        tags,
        factor,
        id,
        granted,
        None,
        &[],
    ))
}

/// [`holder_factor_at`]'s read once the holder has the stat or a line on
/// it: over the holder's `stats` and `tags`, at `site` with its tags.
fn holder_factor_rows(
    stats: &Stats,
    tags: Option<&Tags>,
    factor: StatId,
    id: Option<&str>,
    granted: &[String],
    site: Option<&str>,
    site_tags: &[String],
) -> f64 {
    let (min, max) = stats
        .bounds_id(factor)
        .map_or((0.0, f64::INFINITY), |(lo, hi)| {
            (f64::from(lo), f64::from(hi))
        });
    with_factor_read(tags, id, granted, site, site_tags, |read| {
        value_f64(&stats.sums_id_or(factor, read, 1.0), min, max)
    })
}

/// Calls `with` on the read a holder-side factor of a status takes: the
/// status's name, its `granted` tags and its site's tags in the context,
/// the holder's `tags` for its `while` lines, at `site`.
fn with_factor_read<R>(
    tags: Option<&Tags>,
    id: Option<&str>,
    granted: &[String],
    site: Option<&str>,
    site_tags: &[String],
    with: impl FnOnce(&Read<'_>) -> R,
) -> R {
    with_status_name(id, |name| {
        let none: &[String] = &[];
        let context = [
            name.map_or(TagSet::Names(none), TagSet::Name),
            TagSet::Names(granted),
            TagSet::Names(site_tags),
        ];
        let read = Read::new(&context).holder(tags);
        let read = match site {
            Some(site) => read.at_site(site),
            None => read,
        };
        with(&read)
    })
}

/// Where a holder-side factor is read (redo 8.9): at the holder, at a site
/// of its body, or at the site an instance sits at.
#[derive(Debug, Clone, Copy)]
pub(crate) enum FactorAt<'a> {
    Holder,
    Site(&'a str),
    Instance(u64),
}

/// The impairment `entity`'s instance numbered `serial` puts on its site
/// (redo 8.9): its effect's `impair`, times its factor at its intensity
/// now when its scale names the modifiers and the holder's
/// `status_strength` read at the site; 0 for an instance gone or one that
/// impairs nothing.
pub(crate) fn impairment(world: &World, entity: Entity, serial: u64) -> f64 {
    let Some(instance) = world
        .get::<Effects>(entity)
        .and_then(|effects| effects.instances.iter().find(|i| i.serial == serial))
    else {
        return 0.0;
    };
    let Some(effect) = definition(world, &instance.effect) else {
        return 0.0;
    };
    let impair = effect.impair();
    if impair <= 0.0 {
        return 0.0;
    }
    let factor = if effect.scales(Scaled::scales_modifiers) {
        let x = crate::sim::pass::status_value(world, entity, serial)
            .map_or(instance.intensity.unwrap_or(0.0), |x| x as f32);
        f64::from(factor_of(world, effect, x))
    } else {
        1.0
    };
    let strength = holder_factor_at(
        world,
        entity,
        StatId::STATUS_STRENGTH,
        instance.effect.id(),
        &instance.granted,
        FactorAt::Instance(serial),
    )
    .unwrap_or(1.0);
    f64::from(impair) * factor * strength
}

/// `value` times `factor`, kept in `f32` range; `value` itself without one.
fn times(value: f32, factor: Option<f64>) -> f32 {
    match factor {
        Some(factor) => {
            (f64::from(value) * factor).clamp(-f64::from(f32::MAX), f64::from(f32::MAX)) as f32
        }
        None => value,
    }
}

/// Puts `effects` back on `entity`.
fn put_back(world: &mut World, entity: Entity, effects: Effects) {
    // Each change to a holder's instances ends here: its ID mask is right.
    #[cfg(test)]
    effects.check_ids();
    match world.get_mut::<Effects>(entity) {
        Some(slot) => *slot = effects,
        None => world.insert(entity, effects),
    }
}

/// Sends [`EffectApplied`] and traces it.
fn send_applied(
    world: &mut World,
    entity: Entity,
    source: Option<Entity>,
    stacks: u32,
    id: Option<String>,
    fresh: bool,
) {
    if let Some(queue) = world.get_resource_mut::<EventQueue<EffectApplied>>() {
        queue.send(EffectApplied {
            entity,
            source,
            stacks,
            id,
            fresh,
        });
    }
    trace(world, entity, || TraceKind::Event {
        name: "effect_applied",
        other: source,
        amount: Some(stacks as f32),
    });
}

/// Sends [`EffectExpired`] and traces it.
fn send_expired(world: &mut World, entity: Entity, id: Option<String>, ended: bool) {
    if let Some(queue) = world.get_resource_mut::<EventQueue<EffectExpired>>() {
        queue.send(EffectExpired { entity, id, ended });
    }
    trace(world, entity, || TraceKind::Event {
        name: "effect_expired",
        other: None,
        amount: None,
    });
}

/// Lands one payload of `effect` on `target` from `source` at once, at
/// `factor`.
fn land_payload(
    world: &mut World,
    effect: &Effect,
    target: Entity,
    source: Option<Entity>,
    factor: f32,
    id: Option<&str>,
) {
    let factor = effect.payload_factor(factor);
    let factor = match holder_factor(world, target, StatId::STATUS_STRENGTH, id, &[]) {
        Some(strength) => factor * strength,
        None => factor,
    };
    if let Some(request) = effect.damage_request(target, source, factor) {
        request.apply(world);
    }
    if let Some(request) = effect.heal_request(target, source, factor) {
        request.apply(world);
    }
    if let Some(restore) = effect.restore.restore() {
        restore_stat(world, target, restore, factor);
    }
}

/// Raises `target`'s base of the restore's stat by its amount times
/// `factor`, up to the value of its `max` stat; a base at or above that is
/// left alone, and a target without [`Stats`] or either stat takes nothing,
/// traced.
fn restore_stat(world: &mut World, target: Entity, restore: &Restore, factor: f64) {
    // A base the sim owns takes the raise as a delta now, capped from its
    // settled value (redo 8.9).
    if let Some(settled) = crate::sim::pass::settled_value(world, target, &restore.stat) {
        let Some(cap) = world
            .get::<Stats>(target)
            .and_then(|stats| stats.get(&restore.max))
        else {
            skip(world, target, "restore", NO_RESTORE);
            return;
        };
        raise_settled(world, target, restore, factor, settled, cap);
        return;
    }
    if raise_plain(world, target, restore, factor) {
        crate::sim::pass::mark(world, target);
    }
}

/// [`restore_stat`]'s raise of a stat the sim does not own, at once; whether
/// it moved one `target`'s sim events read, which its caller marks once the
/// entity's `Effects` are in place.
fn raise_plain(world: &mut World, target: Entity, restore: &Restore, factor: f64) -> bool {
    let Some(stats) = world.get_mut::<Stats>(target) else {
        skip(world, target, "restore", NO_RESTORE);
        return false;
    };
    let (Some(base), Some(cap)) = (stats.base(&restore.stat), stats.get(&restore.max)) else {
        skip(world, target, "restore", NO_RESTORE);
        return false;
    };
    if base >= cap {
        return false;
    }
    let raised = (f64::from(base) + f64::from(restore.amount) * factor)
        .min(f64::from(cap))
        .min(f64::from(f32::MAX));
    stats.set_base(&restore.stat, raised as f32);
    crate::sim::pass::reads(world, target, &restore.stat)
}

/// [`restore_stat`]'s raise of a stat the sim owns, from its `settled`
/// value up to `cap`: a delta now, which is a sim event of `target`'s.
fn raise_settled(
    world: &mut World,
    target: Entity,
    restore: &Restore,
    factor: f64,
    settled: f64,
    cap: f32,
) {
    let cap = f64::from(cap);
    if settled >= cap {
        return;
    }
    let raised = (settled + f64::from(restore.amount) * factor)
        .min(cap)
        .min(f64::from(f32::MAX));
    if !crate::sim::add_delta(world, target, &restore.stat, raised - settled) {
        skip(world, target, "restore", NO_DELTA);
    }
}

/// Lands `count` of `instance`'s restore payloads on `target` at once, when
/// its effect has a restore.
fn restore_instance(
    world: &mut World,
    target: Entity,
    instance: &EffectInstance,
    count: u32,
) -> bool {
    let Some((restore, factor)) = definition(world, &instance.effect).and_then(|effect| {
        Some((
            effect.restore.restore().cloned()?,
            effect.payload_factor(instance.factor),
        ))
    }) else {
        return false;
    };
    raise_plain(world, target, &restore, factor * f64::from(count))
}

/// `count` of `instance`'s restore payloads as one landing on a stat the sim
/// owns, for [`raise_settled`]: the restore, its factor and the cap as it
/// reads now. `None` for any other restore, which lands at once.
fn sim_restore(
    world: &World,
    target: Entity,
    instance: &EffectInstance,
    count: u32,
) -> Option<(Restore, f64, f32)> {
    let effect = definition(world, &instance.effect)?;
    let restore = effect.restore.restore()?;
    if !crate::sim::pass::simulated(world, target, &restore.stat) {
        return None;
    }
    let cap = world.get::<Stats>(target)?.get(&restore.max)?;
    let factor = effect.payload_factor(instance.factor) * f64::from(count);
    Some((restore.clone(), factor, cap))
}

/// Whether `entity` carries a tag that holds `instance`'s effect.
fn suppressed(world: &World, entity: Entity, instance: &EffectInstance) -> bool {
    definition(world, &instance.effect).is_some_and(|effect| held(world, entity, effect))
}

/// Whether `entity` carries a tag that holds `effect`.
fn held(world: &World, entity: Entity, effect: &Effect) -> bool {
    !effect.suppressed_by.is_empty()
        && world
            .get::<Tags>(entity)
            .is_some_and(|tags| effect.suppressed_by.iter().any(|tag| tags.has(tag)))
}

/// Puts `effect`'s modifiers and the instance's lines on `target` under the
/// instance's source, `stacks` copies each, `add` and `pct` values times
/// the factor when the scale names the modifiers; a target without
/// [`Stats`] or [`Resist`] takes none, traced when `fresh`.
fn place_modifiers(
    world: &mut World,
    target: Entity,
    effect: &Effect,
    instance: &EffectInstance,
    fresh: bool,
) {
    let source = source_at(world, target, instance.serial);
    let factor = if effect.scales(Scaled::scales_modifiers) {
        f64::from(instance.factor)
    } else {
        1.0
    };
    // The holder's strength on its statuses, beside the factor (redo 8.9).
    let factor = match holder_factor_at(
        world,
        target,
        StatId::STATUS_STRENGTH,
        instance.effect.id(),
        &instance.granted,
        FactorAt::Instance(instance.serial),
    ) {
        Some(strength) => factor * strength,
        None => factor,
    };
    let scale = |modifier: Modifier| match modifier {
        Modifier::Add(v) => Modifier::Add(scaled(v, factor)),
        Modifier::Pct(v) => Modifier::Pct(scaled(v, factor)),
        other => other,
    };
    if !(effect.modifiers.is_empty() && instance.lines.is_empty()) {
        match world.get_mut::<Stats>(target) {
            Some(stats) => {
                for _ in 0..instance.stacks {
                    for (stat, line) in effect.modifiers.iter().chain(&instance.lines) {
                        let modifier = scale(line.modifier());
                        if line.is_scoped() {
                            stats.add_line(stat, &source, line.clone().with_modifier(modifier));
                        } else {
                            stats.add_modifier(stat, &source, modifier);
                        }
                    }
                }
            }
            None if fresh => skip(world, target, "modifiers", NO_STATS),
            None => {}
        }
    }
    if !effect.resist.is_empty() {
        match world.get_mut::<Resist>(target) {
            Some(resist) => {
                for _ in 0..instance.stacks {
                    for change in &effect.resist {
                        if let Some(line) = &change.line {
                            let modifier = scale(line.modifier());
                            if line.is_scoped() {
                                resist.add_line(
                                    &change.tag,
                                    &source,
                                    line.clone().with_modifier(modifier),
                                );
                            } else {
                                resist.add_modifier(&change.tag, &source, modifier);
                            }
                        }
                        if let Some(floor) = change.floor {
                            resist.add_floor_modifier(&change.tag, &source, scale(floor));
                        }
                    }
                }
            }
            None if fresh => skip(world, target, "resist", NO_RESIST),
            None => {}
        }
    }
    // Its lines are the holder's inputs from now (redo 8.9).
    crate::sim::pass::mark(world, target);
}

/// Takes the instance numbered `serial`'s modifiers off `target`.
fn remove_modifiers(world: &mut World, target: Entity, serial: u64) {
    let source = source_at(world, target, serial);
    if let Some(stats) = world.get_mut::<Stats>(target) {
        stats.remove_modifiers(&source);
    }
    if let Some(resist) = world.get_mut::<Resist>(target) {
        resist.remove_modifiers(&source);
    }
    crate::sim::pass::mark(world, target);
}

/// Grants `tags` to `target` for `instance`: each into the entity's
/// [`Tags`], inserted if absent, onto the instance's list and into the
/// component's ownership table `granted`.
fn grant(
    world: &mut World,
    target: Entity,
    granted: &mut Vec<Granted>,
    instance: &mut EffectInstance,
    tags: &[String],
) {
    if tags.is_empty() {
        return;
    }
    if !world.has::<Tags>(target) {
        world.insert(target, Tags::default());
    }
    let carried = world.get_mut::<Tags>(target).unwrap();
    for tag in tags {
        match granted.binary_search_by(|row| row.tag.as_str().cmp(tag)) {
            Ok(at) => granted[at].owners += 1,
            Err(at) => {
                let prior = carried.iter().any(|name| name == tag);
                granted.insert(
                    at,
                    Granted {
                        tag: tag.clone(),
                        owners: 1,
                        prior,
                    },
                );
            }
        }
        carried.insert(tag.clone());
        instance.granted.push(tag.clone());
    }
    crate::sim::pass::mark(world, target);
}

/// Gives back `tags`, one grant each: a tag leaves the entity when no
/// instance and no stat band of the sim's grants it any more and the entity
/// did not carry it before.
fn release_tags(world: &mut World, target: Entity, granted: &mut Vec<Granted>, tags: &[String]) {
    for tag in tags {
        let Ok(at) = granted.binary_search_by(|row| row.tag.as_str().cmp(tag)) else {
            continue;
        };
        let row = &mut granted[at];
        row.owners = row.owners.saturating_sub(1);
        if row.owners > 0 {
            continue;
        }
        let prior = row.prior;
        granted.remove(at);
        // A tag a stat band of the sim's still grants stays, the band's to
        // take off.
        if !prior
            && !crate::sim::pass::takes_over_grant(world, target, tag)
            && let Some(carried) = world.get_mut::<Tags>(target)
        {
            carried.remove(tag);
        }
    }
    if !tags.is_empty() {
        crate::sim::pass::mark(world, target);
    }
}

/// Whether an instance on `entity` still grants `tag`, asked by the sim
/// giving back a stat band's grant of a tag the entity did not carry
/// before: the tag then stays, and the effects' row is the one that takes
/// it off.
pub(crate) fn takes_over_grant(world: &mut World, entity: Entity, tag: &str) -> bool {
    let Some(effects) = world.get_mut::<Effects>(entity) else {
        return false;
    };
    let Ok(at) = effects
        .granted
        .binary_search_by(|row| row.tag.as_str().cmp(tag))
    else {
        return false;
    };
    effects.granted[at].prior = false;
    true
}

/// Takes `instance` off `target`: its modifiers by source, and each tag on
/// its granted list, its bands' included.
fn release(world: &mut World, target: Entity, effects: &mut Effects, instance: &EffectInstance) {
    remove_modifiers(world, target, instance.serial);
    release_tags(world, target, &mut effects.granted, &instance.granted);
}

/// Brings `instance`'s bands to the ones its intensity reaches: a band
/// fallen below gives back its tags, the highest first; a band reached
/// grants its own, the lowest first, and queues its `enter` outputs
/// `depth` reactions deep. Whether any changed.
fn reach_bands(
    world: &mut World,
    target: Entity,
    granted: &mut Vec<Granted>,
    instance: &mut EffectInstance,
    effect: &Effect,
    depth: u8,
) -> bool {
    let reached = effect.bands_reached(instance.intensity);
    let changed = reached != instance.bands.len();
    while instance.bands.len() > reached {
        let count = instance.bands.pop().map_or(0, |count| count as usize);
        let from = instance.granted.len().saturating_sub(count);
        release_tags(world, target, granted, &instance.granted[from..]);
        instance.granted.truncate(from);
    }
    while instance.bands.len() < reached {
        let at = instance.bands.len();
        let band = &effect.bands[at];
        let before = instance.granted.len();
        grant(world, target, granted, instance, &band.grant);
        instance
            .bands
            .push((instance.granted.len() - before) as u32);
        if !band.enter.is_empty() {
            let list = StatusList {
                effect: instance.effect.clone(),
                band: Some(at as u32),
            };
            let site = crate::sim::body::instance_site_index(world, target, instance.serial);
            queue_status_list_at(
                world,
                Receiver::Entity(target),
                site,
                list,
                depth,
                instance.source,
            );
        }
    }
    changed
}

/// The status effect `request` resolves at: the one it names, else its
/// source's [`Stats::STATUS_EFFECT`], else 1.
fn status_effect_of(world: &World, request: &EffectRequest) -> f32 {
    request.status_effect.unwrap_or_else(|| {
        request
            .source
            .and_then(|source| world.get::<Stats>(source))
            .and_then(|stats| stats.get(Stats::STATUS_EFFECT))
            .unwrap_or(1.0)
    })
}

/// A status's intensity after a build of `amount` on `prior`, capped at
/// `max`, in `f64`.
pub(crate) fn built(prior: f32, amount: f32, status_effect: f32, max: f32) -> f32 {
    (f64::from(prior) + f64::from(amount) * f64::from(status_effect)).min(f64::from(max)) as f32
}

/// How a request resolves: `apart` never finds an instance already there,
/// so each makes its own; `quiet` sends no [`EffectApplied`] and traces
/// nothing; `place` gives a new instance a serial and an index an ended
/// one left, where it otherwise takes the holder's next and goes last, and
/// puts it back on a dead or despawning holder too, one its caller has
/// settled. The queued path sets none, so an [`EffectInstance`] needs no
/// field for them.
#[derive(Debug, Clone, Copy, Default)]
struct Resolve {
    apart: bool,
    quiet: bool,
    place: Option<(u64, usize)>,
}

impl Resolve {
    const APART: Self = Self {
        apart: true,
        quiet: false,
        place: None,
    };
}

/// [`EffectRequest`]'s resolution.
fn resolve_effect(world: &mut World, request: &EffectRequest) -> Applied {
    resolve_with(world, request, Resolve::default()).0
}

/// [`EffectRequest`]'s resolution in `mode`: the outcome and, for a new
/// instance, its serial.
fn resolve_with(
    world: &mut World,
    request: &EffectRequest,
    mode: Resolve,
) -> (Applied, Option<u64>) {
    let target = request.target;
    let skipped = |world: &mut World, why: &'static str| {
        if !mode.quiet {
            skip(world, target, "apply", why);
        }
    };
    let back = mode.place.is_some();
    let gone = !world.is_alive(target)
        || !back
            && (world.has::<Despawning>(target)
                || world.get::<Health>(target).is_some_and(Health::is_dead));
    if gone {
        skipped(world, GONE);
        return (Applied::Ignored, None);
    }
    if !back {
        crate::sim::settle(world, target);
    }
    let Some(effect) = definition(world, &request.effect).cloned() else {
        skipped(world, NO_EFFECT);
        return (Applied::Ignored, None);
    };
    if !effect.blocked_by.is_empty()
        && let Some(carried) = world.get::<Tags>(target)
        && effect.blocked_by.iter().any(|tag| carried.has(tag))
    {
        skipped(world, BLOCKED);
        return (Applied::Blocked, None);
    }
    // A sim status moves and ends by its holder's span: a target the sim
    // does not run would carry it unmoved for good.
    if effect.is_sim_status() && !crate::sim::pass::holds(world, target) {
        skipped(world, NO_SIM);
        return (Applied::Ignored, None);
    }
    let status_effect = status_effect_of(world, request);
    // A sited request on a holder with a body keeps an instance of its own
    // at its site; on one without, it lands unsited (redo 8.9).
    let site: Option<String> = if request.site == 0 {
        None
    } else {
        crate::sim::body::site_name(world, target, request.site).map(str::to_owned)
    };
    let existing = if mode.apart {
        None
    } else {
        find_keyed(world, target, &request.effect, request.site, false)
    };
    // A sim status lives in its holder's span, built in `f64` from the
    // span's value, never from its mirror (redo 8.9); no other target
    // came this far.
    let sim = effect.is_sim_status();
    let (prior_serial, prior_granted) = existing.map_or((None, &[][..]), |at| {
        let instance = &world.get::<Effects>(target).unwrap().instances[at];
        (Some(instance.serial), instance.granted.as_slice())
    });
    let effect_id = request.effect.id();
    let at = site.as_deref().map_or(FactorAt::Holder, FactorAt::Site);
    let build = holder_factor_at(
        world,
        target,
        StatId::STATUS_BUILD,
        effect_id,
        prior_granted,
        at,
    );
    let duration_factor = holder_factor_at(
        world,
        target,
        StatId::STATUS_DURATION,
        effect_id,
        prior_granted,
        at,
    );
    let mut sim_intensity = None;
    // A status's curve reads its intensity after the build; any other
    // effect's, the request's scale.
    let intensity = effect.intensity.map(|spec| {
        let amount = build.map_or(f64::from(request.amount), |build| {
            f64::from(request.amount) * build
        });
        if sim {
            let prior = prior_serial
                .and_then(|serial| crate::sim::pass::status_value(world, target, serial))
                .unwrap_or(0.0);
            let x = (prior + amount * f64::from(status_effect)).min(f64::from(spec.max));
            sim_intensity = Some(x);
            x as f32
        } else {
            let prior = existing
                .and_then(|at| world.get::<Effects>(target).unwrap().instances[at].intensity)
                .unwrap_or(0.0);
            (f64::from(prior) + amount * f64::from(status_effect)).min(f64::from(spec.max)) as f32
        }
    });
    if existing.is_none() && intensity.is_some_and(|intensity| intensity <= 0.0) {
        skipped(world, NO_BUILD);
        return (Applied::Ignored, None);
    }
    let factor = match intensity {
        Some(intensity) => factor_of(world, &effect, intensity),
        None => factor_of(
            world,
            &effect,
            scaled(request.scale, f64::from(status_effect)),
        ),
    };
    let id = request.effect.id().map(str::to_owned);
    if effect.scaled_duration(factor) == Some(0.0) {
        // An instant effect lands and expires at once: its `on_expire` and
        // its `on_end` outputs at the request's depth, so a cycle through
        // them deepens and ends at chemistry's depth limit.
        if mode.quiet {
            land_payload(
                world,
                &effect,
                target,
                request.source,
                factor,
                request.effect.id(),
            );
            return (Applied::Applied, None);
        }
        send_applied(world, target, request.source, 1, id.clone(), true);
        land_payload(
            world,
            &effect,
            target,
            request.source,
            factor,
            request.effect.id(),
        );
        send_expired(world, target, id, false);
        if let Some(on_expire) = &effect.on_expire {
            let mut next = EffectRequest::new(target, on_expire.clone()).at_depth(request.depth);
            if let Some(source) = request.source {
                next = next.with_source(source);
            }
            queue_request(world, next, false);
        }
        if !effect.on_end.is_empty() {
            let list = StatusList {
                effect: request.effect.clone(),
                band: None,
            };
            let site = if site.is_some() { request.site } else { 0 };
            queue_status_list_at(
                world,
                Receiver::Entity(target),
                site,
                list,
                request.depth,
                request.source,
            );
        }
        return (Applied::Applied, None);
    }
    if !world.has::<Effects>(target) {
        world.insert(target, Effects::new());
    }
    let mut effects = std::mem::take(world.get_mut::<Effects>(target).unwrap());
    let Effects {
        instances,
        next_serial,
        granted,
        ids,
        ..
    } = &mut effects;
    let (outcome, stacks, made) = match existing {
        None => {
            let serial = if let Some((serial, _)) = mode.place {
                debug_assert!(
                    instances.iter().all(|held| held.serial != serial),
                    "a placed instance takes a serial an ended one left"
                );
                serial
            } else {
                let serial = *next_serial;
                *next_serial += 1;
                serial
            };
            let mut instance = EffectInstance {
                effect: request.effect.clone(),
                source: request.source,
                stacks: 1,
                left: effect
                    .scaled_duration(factor)
                    .map(|left| times(left, duration_factor)),
                period_left: effect.period,
                factor,
                serial,
                granted: Vec::new(),
                intensity,
                bands: Vec::new(),
                lines: request.lines.clone(),
                rate: request.rate,
                emit_left: effect.emit.as_ref().map(|emit| emit.period),
                slot: CountSlot::default(),
            };
            if let Some(site) = &site {
                crate::sim::body::place_site(world, target, serial, site, |held| {
                    instances.iter().any(|instance| instance.serial == held)
                });
            }
            place_modifiers(world, target, &effect, &instance, !mode.quiet);
            grant(world, target, granted, &mut instance, &effect.grant);
            // A sim status's bands are the sim's, reached at its event.
            if !sim {
                reach_bands(
                    world,
                    target,
                    granted,
                    &mut instance,
                    &effect,
                    request.depth,
                );
            }
            ids.add(&instance.effect);
            match mode.place {
                Some((_, at)) => instances.insert(at.min(instances.len()), instance),
                None => instances.push(instance),
            }
            (Applied::Applied, 1, Some(serial))
        }
        Some(at) => {
            let instance = &mut instances[at];
            if intensity.is_none() && instance.stacks < effect.limit {
                instance.stacks += 1;
            }
            let duration = effect
                .scaled_duration(factor)
                .map(|duration| times(duration, duration_factor));
            instance.left = match effect.refresh {
                Refresh::Refresh => duration,
                Refresh::Keep => instance.left,
                Refresh::Extend => match (instance.left, duration) {
                    (Some(left), Some(duration)) => Some(
                        (f64::from(left) + f64::from(duration)).min(f64::from(f32::MAX)) as f32,
                    ),
                    _ => None,
                },
            };
            instance.factor = factor;
            instance.intensity = intensity;
            if request.source.is_some() {
                instance.source = request.source;
            }
            instance.lines.clone_from(&request.lines);
            instance.rate = request.rate;
            remove_modifiers(world, target, instance.serial);
            place_modifiers(world, target, &effect, instance, false);
            if !sim {
                reach_bands(world, target, granted, instance, &effect, request.depth);
            }
            (Applied::Stacked, instance.stacks, None)
        }
    };
    let serial = made.or(prior_serial);
    put_back(world, target, effects);
    if let (Some(x), Some(serial)) = (sim_intensity, serial) {
        let hours = effect.hours().map(|hours| {
            f64::from(hours)
                * duration_factor.unwrap_or(1.0)
                * crate::foundation::spans::MS_PER_HOUR
        });
        crate::sim::pass::status_set(
            world,
            target,
            serial,
            x,
            hours,
            effect.refresh,
            made.is_some(),
        );
    }
    if !mode.quiet {
        send_applied(
            world,
            target,
            request.source,
            stacks,
            id,
            outcome == Applied::Applied,
        );
    }
    if outcome == Applied::Applied && effect.period.is_none() {
        land_payload(
            world,
            &effect,
            target,
            request.source,
            factor,
            request.effect.id(),
        );
    }
    (outcome, made)
}

/// [`EFFECT_RESOLVE`]'s state between steps: the drained lists, kept so a
/// step allocates nothing once warm.
#[derive(Default)]
struct EffectResolver {
    expiries: Vec<EffectRequest>,
    requests: Vec<EffectRequest>,
}

impl EffectResolver {
    /// Resolves the step's `on_expire` transitions in the order the tick
    /// queued them, then the other requests stable-sorted by target index
    /// and then source index with none first.
    fn run(&mut self, world: &mut World) {
        let Some(requests) = world.get_resource_mut::<EffectRequests>() else {
            return;
        };
        if requests.expiries.is_empty() && requests.requests.is_empty() {
            return;
        }
        std::mem::swap(&mut self.expiries, &mut requests.expiries);
        std::mem::swap(&mut self.requests, &mut requests.requests);
        for request in self.expiries.drain(..) {
            resolve_effect(world, &request);
        }
        let order = order_of(world);
        self.requests.sort_by_key(|request| {
            (
                order.key(request.target),
                request.source.map(|source| order.key(source)),
            )
        });
        for request in self.requests.drain(..) {
            resolve_effect(world, &request);
        }
    }
}

/// One payload an instance's period landed, to queue for the step's
/// damage resolve.
enum Payload {
    Damage(DamageRequest),
    Heal(HealRequest),
    /// An emission from the holder, for chemistry's next run.
    Emit {
        stimulus: Named,
        amount: f32,
        radius: f32,
        credit: Option<Entity>,
    },
}

/// Which components a World holds that a step reads only for a holder with
/// one, found once a run: the tick inserts neither, so a World with no sim
/// holder or no stats pays no lookup a holder or an instance (02's
/// `spread`).
#[derive(Clone, Copy)]
struct Present {
    sim: bool,
    stats: bool,
}

impl Present {
    fn of(world: &World) -> Self {
        Self {
            sim: world.has_any::<SimState>(),
            stats: world.has_any::<Stats>(),
        }
    }
}

/// What the tick does with an instance after its step.
enum Tick {
    Keep,
    RemoveOne,
    Clear,
}

/// One instance's step, as [`tick_instance`] counts it.
struct Ticked {
    end: Tick,
    /// The period elapses it landed.
    landed: u32,
    /// What its fuel burns this step, the stat's name copied into the
    /// ticker's buffer.
    burn: Option<f32>,
    /// A status's intensity wore to 0.
    ran_out: bool,
    /// A status's intensity moved.
    worn: bool,
}

/// The most entries [`Counting`] keeps, and the longest ID it keeps; an
/// ID past either takes the full step.
const COUNTING_CAP: usize = 64;
const COUNTING_ID: usize = 48;
/// The steps the counting pass sits out after a run that found few
/// holders to count: under a twentieth of the steps, so a World of ticking
/// effects pays its read of them in none of its slower frames.
const COUNTING_REST: u8 = 31;

/// One `effects` entry [`Counting`] knows: its ID's bytes, in place,
/// whether it only counts and whether it passes quietly
/// ([`Effect::passes_quietly`]).
#[derive(Clone, Copy)]
struct Known {
    id: [u8; COUNTING_ID],
    len: usize,
    counts: bool,
    quiet: bool,
}

/// Which `effects` entries only count their time down
/// ([`Effect::only_counts`]), by ID: read from the World's data at each
/// step's start for the IDs the steps before met, so a reload shows in the
/// next step and a crowd holding one entry costs no lookup a holder. An ID
/// met for the first time takes the full step and is read from the next.
/// Its room is taken once, at the plugin's build, so no step allocates.
///
/// A holder it has read carries this pass's token ([`CountToken`]) and each
/// of its instances its entry's place ([`CountSlot`]), so later steps read
/// the entry by index: the ID's bytes sit in an allocation of their own,
/// and comparing them missed the cache once an instance in a World whose
/// rows have moved about. The known entries are only ever added to, and an
/// instance's effect never changes, so a place found once holds while the
/// holder stays this pass's.
struct Counting {
    known: Vec<Known>,
    token: std::sync::Arc<()>,
    /// The registry's stamp at the last refresh, and whether an ID joined
    /// since: either reads the entries again at the next step's start, for
    /// [`Ticker::quiet`], which reads them every step (redo 8.11, KP10).
    stamp: Option<DataStamp>,
    unread: bool,
}

impl Default for Counting {
    fn default() -> Self {
        Self {
            known: Vec::with_capacity(COUNTING_CAP),
            token: std::sync::Arc::new(()),
            stamp: None,
            unread: false,
        }
    }
}

impl Counting {
    /// Reads each known ID's entry again.
    fn refresh(&mut self, world: &World) {
        let data = world.get_resource::<DataRegistry>();
        for known in &mut self.known {
            let effect = std::str::from_utf8(&known.id[..known.len])
                .ok()
                .and_then(|id| data?.get::<Effect>(id));
            known.counts = effect.is_some_and(Effect::only_counts);
            known.quiet = effect.is_some_and(Effect::passes_quietly);
        }
        self.stamp = data.map(|data| data.stamp().clone());
        self.unread = false;
    }

    /// Whether the registry changed or an ID joined since the last refresh.
    fn stale(&self, world: &World) -> bool {
        self.unread
            || world
                .get_resource::<DataRegistry>()
                .map(DataRegistry::stamp)
                != self.stamp.as_ref()
    }

    /// Whether `instance`'s effect only counts down; false for an ID not
    /// read yet, which joins the known ones. An instance of a holder of this
    /// pass that it has read answers from the place it carries; any other
    /// is found by its ID's bytes, as every one was, and takes its place
    /// with it. [`Self::count_down`] makes the holder this pass's first.
    fn counts(&mut self, instance: &mut EffectInstance) -> bool {
        if let Some(place) = usize::from(instance.slot.0).checked_sub(1) {
            return self.known[place].counts;
        }
        let Some(id) = instance.effect.id() else {
            return instance.effect.as_inline().is_some_and(Effect::only_counts);
        };
        let id = id.as_bytes();
        let found = self
            .known
            .iter()
            .position(|known| &known.id[..known.len] == id);
        let (place, counts) = match found {
            Some(place) => (place, self.known[place].counts),
            None if self.known.len() < COUNTING_CAP && id.len() <= COUNTING_ID => {
                let mut known = Known {
                    id: [0; COUNTING_ID],
                    len: id.len(),
                    counts: false,
                    quiet: false,
                };
                known.id[..id.len()].copy_from_slice(id);
                self.known.push(known);
                self.unread = true;
                (self.known.len() - 1, false)
            }
            None => return false,
        };
        // `COUNTING_CAP` places, each plus one, fit a byte.
        instance.slot = CountSlot(place as u8 + 1);
        counts
    }

    /// Whether `effects` needs no more of a step of `dt` than its
    /// instances' time counted down, which this does in place: nothing
    /// pending, and each instance one that only counts, with no period or
    /// emission clock to drop and not ending in this step. The full step
    /// would change such a holder the same way and touch nothing else.
    /// Kept out of line: inlined, it grew [`Ticker::run`] until the
    /// compiler inlined [`definition`] through the full step's code, which
    /// cost the steps of effects that do tick (02's `spread`, its
    /// `effect_tick` p95 1.36 to 1.45 ms).
    ///
    /// A holder of this pass whose IDs the known entries hold counts through
    /// [`count_known`], the body a forked chunk runs ([`count_rows`]); a
    /// holder to claim or an ID to add takes the rest, which writes them.
    #[inline(never)]
    fn count_down(&mut self, effects: &mut Effects, dt: f32) -> bool {
        if let Some(plain) = count_known(&self.known, &self.token, effects, dt) {
            return plain;
        }
        self.claim(effects);
        let plain = effects.pending.is_empty()
            && effects.instances.iter_mut().all(|instance| {
                instance.period_left.is_none()
                    && instance.emit_left.is_none()
                    && instance
                        .left
                        .is_none_or(|left| dt <= 0.0 || count_down(left, dt) > 0.0)
                    && self.counts(instance)
            });
        if plain && dt > 0.0 {
            for instance in &mut effects.instances {
                if let Some(left) = &mut instance.left {
                    *left = count_down(*left, dt);
                }
            }
        }
        plain
    }

    /// Makes `effects`' holder this pass's: the instances' places are this
    /// pass's only under its token, so a holder from another pass, or one
    /// no pass has read, starts over.
    fn claim(&self, effects: &mut Effects) {
        let ours = effects
            .counted
            .0
            .as_ref()
            .is_some_and(|token| std::sync::Arc::ptr_eq(token, &self.token));
        if !ours {
            for instance in &mut effects.instances {
                instance.slot = CountSlot(0);
            }
            effects.counted = CountToken(Some(std::sync::Arc::clone(&self.token)));
        }
    }

    /// Whether each of `effects`' instances passes quietly
    /// ([`Effect::passes_quietly`]) by its known entry (redo 8.11, KP10),
    /// its place found as [`Self::counts`] finds it: an ID that joins the
    /// known ones does not until the next step's refresh reads it, and an
    /// effect in place is read itself.
    fn all_quiet(&mut self, effects: &mut Effects) -> bool {
        if let Some(quiet) = known_quiet(&self.known, &self.token, effects) {
            return quiet;
        }
        self.claim(effects);
        effects.instances.iter_mut().all(|instance| {
            if instance.slot.0 == 0 {
                self.counts(instance);
            }
            match usize::from(instance.slot.0).checked_sub(1) {
                Some(place) => self.known[place].quiet,
                None => instance
                    .effect
                    .as_inline()
                    .is_some_and(Effect::passes_quietly),
            }
        })
    }
}

/// Whether `effects`' holder is the pass's of `token`: its instances'
/// places hold only under that token ([`Counting::claim`]).
#[inline]
fn ours(effects: &Effects, token: &std::sync::Arc<()>) -> bool {
    effects
        .counted
        .0
        .as_ref()
        .is_some_and(|held| std::sync::Arc::ptr_eq(held, token))
}

/// [`Counting::counts`] against `known` as it stands: `None` where `counts`
/// would add `instance`'s ID to the known entries; the place set where the
/// ID is found, as `counts` sets it.
#[inline]
fn known_counts(known: &[Known], instance: &mut EffectInstance) -> Option<bool> {
    if let Some(place) = usize::from(instance.slot.0).checked_sub(1) {
        return Some(known[place].counts);
    }
    let Some(id) = instance.effect.id() else {
        return Some(instance.effect.as_inline().is_some_and(Effect::only_counts));
    };
    let id = id.as_bytes();
    match known.iter().position(|known| &known.id[..known.len] == id) {
        Some(place) => {
            // `COUNTING_CAP` places, each plus one, fit a byte.
            instance.slot = CountSlot(place as u8 + 1);
            Some(known[place].counts)
        }
        None if known.len() < COUNTING_CAP && id.len() <= COUNTING_ID => None,
        None => Some(false),
    }
}

/// [`Counting::count_down`] for a holder of the pass of `token` against
/// `known` as it stands: `None`, with the holder's time untouched, where the
/// pass would claim the holder or add an ID. A deferred holder has set only
/// places the pass sets too, so the pass's redo reads them back unchanged.
/// One body for the pass and its forked chunks, so a holder counts alike on
/// every thread.
#[inline]
fn count_known(
    known: &[Known],
    token: &std::sync::Arc<()>,
    effects: &mut Effects,
    dt: f32,
) -> Option<bool> {
    if !ours(effects, token) {
        return None;
    }
    let mut unread = false;
    let plain = effects.pending.is_empty()
        && effects.instances.iter_mut().all(|instance| {
            instance.period_left.is_none()
                && instance.emit_left.is_none()
                && instance
                    .left
                    .is_none_or(|left| dt <= 0.0 || count_down(left, dt) > 0.0)
                && known_counts(known, instance).unwrap_or_else(|| {
                    unread = true;
                    false
                })
        });
    if unread {
        return None;
    }
    if plain && dt > 0.0 {
        for instance in &mut effects.instances {
            if let Some(left) = &mut instance.left {
                *left = count_down(*left, dt);
            }
        }
    }
    Some(plain)
}

/// [`Counting::all_quiet`] for a holder of the pass of `token` against
/// `known` as it stands, writing nothing: `None` where the pass would claim
/// the holder or read an instance's ID. One body for the walk and the
/// forked verdicts ([`verdict_of`]).
#[inline]
fn known_quiet(known: &[Known], token: &std::sync::Arc<()>, effects: &Effects) -> Option<bool> {
    if !ours(effects, token) {
        return None;
    }
    for instance in &effects.instances {
        let quiet = match usize::from(instance.slot.0).checked_sub(1) {
            Some(place) => known[place].quiet,
            None if instance.effect.id().is_some() => return None,
            None => instance
                .effect
                .as_inline()
                .is_some_and(Effect::passes_quietly),
        };
        if !quiet {
            return Some(false);
        }
    }
    Some(true)
}

/// Holders a forked count-down chunk takes (about 70 ns a holder: some 18 µs
/// a chunk) and the fewest that fork (`D-311`'s map workers, through a
/// column lease).
const COUNT_CHUNK: usize = 256;
const COUNT_MIN: usize = 1_024;

/// The count-down's lease: each holder's own `Effects`, written in place.
type Holders = (Entity, &'static mut Effects);

/// What a forked count-down reads besides its rows: the known entries,
/// moved in and given back, the pass's token, the step's time and the
/// stopped holders.
struct CountShare {
    known: Vec<Known>,
    token: std::sync::Arc<()>,
    dt: f32,
    stopped: Stopped,
}

/// A holder a forked count-down did not count, in row order: one that takes
/// the full step, or one the pass counts again in place, as it claims it or
/// adds an ID.
#[derive(Clone, Copy)]
enum NotCounted {
    Full(Entity),
    Redo(Entity),
}

/// A chunk of the count-down: each row as the pass's own loop counts it,
/// against the known entries as the step began.
fn count_rows(share: &CountShare, rows: LeaseRows<'_, Holders>, out: &mut Vec<NotCounted>) {
    for (entity, effects) in rows {
        if share.stopped.has(entity) {
            out.push(NotCounted::Full(entity));
            continue;
        }
        match count_known(&share.known, &share.token, effects, share.dt) {
            Some(true) => {}
            Some(false) => out.push(NotCounted::Full(entity)),
            None => out.push(NotCounted::Redo(entity)),
        }
    }
}

/// Holders a chunk of quiet verdicts takes and the fewest that fork.
const VERDICT_CHUNK: usize = 256;
const VERDICT_MIN: usize = 1_024;

/// The quiet verdicts' lease: each holder's own `Effects` and sim state,
/// read.
type Verdicted = (Entity, &'static Effects, Option<&'static SimState>);

/// What a chunk of verdicts reads besides its rows: the known entries,
/// moved in and given back, the pass's token and the step's sim time.
struct VerdictShare {
    known: Vec<Known>,
    token: std::sync::Arc<()>,
    sim: SimNow,
}

/// What [`Ticker::quiet`] answers for a holder, found from its own rows
/// before the walk: `Live` where it would write (a claim, an ID's place) and
/// must run itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Live,
    /// `None`: the full step.
    Full,
    /// `Some(false)`.
    Quiet,
    /// `Some(true)`: quiet, its settle would check the sim's table.
    Settles,
}

/// [`Ticker::quiet`]'s answer for one holder from its own rows, writing
/// nothing.
fn verdict_of(
    share: &VerdictShare,
    entity: Entity,
    effects: &Effects,
    state: Option<&SimState>,
) -> Verdict {
    if !effects.pending.is_empty() {
        return Verdict::Full;
    }
    match known_quiet(&share.known, &share.token, effects) {
        None => Verdict::Live,
        Some(false) => Verdict::Full,
        Some(true) => match (share.sim.now, state) {
            (Some(now), Some(state)) if share.sim.in_process != Some(entity) => {
                if state.due().is_some_and(|due| due <= now) {
                    Verdict::Full
                } else {
                    Verdict::Settles
                }
            }
            _ => Verdict::Quiet,
        },
    }
}

/// A chunk of verdicts, each with its holder's slot index.
fn verdict_rows(
    share: &VerdictShare,
    rows: LeaseRows<'_, Verdicted>,
    out: &mut Vec<(u32, Verdict)>,
) {
    for (entity, effects, state) in rows {
        out.push((entity.id(), verdict_of(share, entity, effects, state)));
    }
}

/// The sim's time and the holder it processes, read once a step for
/// [`Ticker::quiet`] (redo 8.11, KP10) as the sim's settle reads them:
/// abstract mode's stamp, else the clock's now. The tick runs outside the
/// pass's events and its stamped writes, which put both back as they
/// leave, so neither moves while it runs; the kit's tests check each read.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SimNow {
    now: Option<u64>,
    in_process: Option<Entity>,
}

impl SimNow {
    fn of(world: &World) -> Self {
        let runtime = world.get_resource::<SimRuntime>();
        Self {
            now: world.get_resource::<SimClock>().map(|clock| {
                runtime
                    .and_then(|runtime| runtime.stamp)
                    .unwrap_or_else(|| clock.now())
            }),
            in_process: runtime.and_then(|runtime| runtime.in_process),
        }
    }
}

/// A test's switch (redo 8.11, KP10): every holder takes the full step, the
/// reference [`Ticker::quiet`] is compared with on a second World.
#[cfg(test)]
pub(crate) struct NoQuiet;

/// A test's control (redo 8.11, KP10): [`Ticker::quiet`] passes over a
/// holder that is due, as if its sim state were not.
#[cfg(test)]
pub(crate) struct QuietWhenDue;

/// A test's count of the holders [`Ticker::quiet`] passed over.
#[cfg(test)]
#[derive(Default)]
pub(crate) struct QuietSeen(pub(crate) usize);

/// A test's counts of the walk's verdicts: those it trusted, and the walks
/// whose verdicts forked.
#[cfg(test)]
#[derive(Default)]
pub(crate) struct VerdictsTrusted {
    pub(crate) trusted: usize,
    pub(crate) forked: usize,
}

/// [`EFFECT_TICK`]'s state between steps, kept so a step allocates nothing
/// once warm.
#[derive(Default)]
struct Ticker {
    counting: Counting,
    /// The steps the counting pass still sits out, and the holders its
    /// last run met.
    rest: u8,
    met: usize,
    entities: Vec<Entity>,
    /// The step's sort keys beside their entities, kept ([`Order::sort`]).
    keys: OrderKeys,
    payloads: Vec<Payload>,
    expired: Vec<EffectInstance>,
    /// The instances held last step and this step, as (entity, serial)
    /// sorted by index and serial: the trace notes each suppression once.
    suppressed: Vec<(Entity, u64)>,
    suppressed_now: Vec<(Entity, u64)>,
    /// The stat a fuel burns, copied out of its definition.
    fuel: String,
    /// An entity's running looks, before they join the World's list.
    looks: Vec<LookEntry>,
    /// Each running look's light: its holder, its instance's serial, the
    /// light's entity and whether this step kept it.
    lights: Vec<(Entity, u64, Entity, bool)>,
    /// Each running look's sound want: its holder, serial, sound ID and
    /// whether this step kept it.
    sounds: Vec<(Entity, u64, String, bool)>,
    /// A forked count-down's holders it did not count, in row order.
    not_counted: Vec<NotCounted>,
    /// The quiet walk's forked verdicts, by entity slot, and the fork's
    /// outputs before they are placed.
    verdicts: Vec<Verdict>,
    found: Vec<(u32, Verdict)>,
}

impl Ticker {
    /// A holder whose instances only count down is counted in place, in
    /// the query's pass ([`Counting::count_down`]): its step reads and
    /// writes nothing else, so its place in the order shows nowhere. The
    /// rest per entity in index order: the pending entries queued, then
    /// each instance's period and time left counted. The pass reads every
    /// holder's instances, which pays where enough of them only count:
    /// after a run that found under an eighth it sits out
    /// [`COUNTING_REST`] steps, or until the holders grow by an eighth,
    /// and every holder takes the full step meanwhile, to the same end.
    /// The known entries are also read again at a step's start when the
    /// registry changed or an ID joined them. In a World with sim holders,
    /// a holder whose step would change nothing is passed over
    /// ([`Self::quiet`], redo 8.11, KP10): the sim's table is checked once
    /// for the step when any such holder's settle would have checked it.
    fn run(&mut self, world: &mut World) {
        let dt = world
            .get_resource::<Time>()
            .map_or(0.0, Time::delta)
            .max(0.0);
        if let Some(holders) = world.get_resource_mut::<LookHolders>() {
            holders.0.clear();
        }
        let asking = self.rest == 0;
        if asking || self.counting.stale(world) {
            self.counting.refresh(world);
        }
        self.entities.clear();
        let (mut holders, mut counted) = (0_usize, 0_usize);
        // A stopped holder's instances wait: it takes the full tick with no
        // time, which still queues its pending effects and lists its looks.
        let stopped = Stopped::of(world);
        if asking && workers::lease_forks::<Holders, ()>(world, COUNT_CHUNK, COUNT_MIN) {
            (holders, counted) = self.count_forked(world, dt, &stopped);
        } else {
            for (entity, effects) in world.query_mut::<(Entity, &mut Effects)>() {
                holders += 1;
                if asking && !stopped.has(entity) && self.counting.count_down(effects, dt) {
                    counted += 1;
                } else {
                    self.entities.push(entity);
                }
            }
        }
        if asking {
            self.met = holders;
            if counted * 8 < holders {
                self.rest = COUNTING_REST;
            }
        } else if holders > self.met + self.met / 8 {
            self.rest = 0;
        } else {
            self.rest -= 1;
        }
        // Room for every holder, in 64s, so one that turns busy mid-play
        // grows no list.
        let room = holders.next_multiple_of(64);
        if self.entities.capacity() < room {
            self.entities.reserve_exact(room - self.entities.len());
        }
        let order = order_of(world);
        order.sort(&mut self.entities, &mut self.keys);
        let entities = std::mem::take(&mut self.entities);
        let present = Present::of(world);
        // A quiet holder's step would change nothing: its settle's check of
        // the sim's table alone runs, once a step (redo 8.11, KP10). Only a
        // World with sim holders asks, where they are the many: elsewhere
        // the check would only add to each holder's step (02's `spread`).
        let sim = present.sim.then(|| SimNow::of(world));
        // Forked verdicts hold until the walk's first full step: before it
        // the walk writes only a live holder's own `Effects`, the known
        // entries' tail and the sim's table, which no verdict reads.
        let mut trusted = sim.is_some_and(|sim| self.fork_verdicts(world, sim, entities.len()));
        let judged = trusted;
        let mut first_full = None;
        let mut table = false;
        for (at, &entity) in entities.iter().enumerate() {
            let dt = if stopped.has(entity) { 0.0 } else { dt };
            let answer = match sim {
                Some(sim) if trusted => self.trusted_quiet(world, entity, sim),
                Some(sim) => self.quiet(world, entity, sim),
                None => None,
            };
            if let Some(settles) = answer {
                if settles && !table {
                    crate::sim::pass::ensure_table(world);
                    table = true;
                }
            } else {
                // The walk's first full step: no verdict holds past it.
                if trusted {
                    trusted = false;
                    first_full = Some(at);
                }
                self.tick_entity(world, entity, dt, present);
            }
        }
        if judged {
            log::debug!(
                target: "effect_verdicts",
                "{} holders walked, verdicts trusted for {}",
                entities.len(),
                first_full.unwrap_or(entities.len())
            );
        }
        self.entities = entities;
        if !(self.lights.is_empty() && self.sounds.is_empty()) {
            self.end_looks(world);
        }
        if dt > 0.0 {
            self.suppressed_now
                .sort_by_key(|&(entity, serial)| (entity.id(), serial));
            std::mem::swap(&mut self.suppressed, &mut self.suppressed_now);
            self.suppressed_now.clear();
        }
    }

    /// The count-down pass forked over the holders' own `Effects` on the
    /// World's map workers, in the pass's order (the query's): a holder
    /// counts in place on any thread, against the known entries as the step
    /// began; one the pass would claim or whose ID it would add is counted
    /// again here, in row order, as are the pass's writes of the known
    /// entries; the rest join the walk in row order. The holders and the
    /// counted ones. Out of line, as [`Counting::count_down`] is: it runs once
    /// a step, and [`Self::run`] stays the size it was.
    #[inline(never)]
    fn count_forked(&mut self, world: &mut World, dt: f32, stopped: &Stopped) -> (usize, usize) {
        let holders = workers::lease_len::<Holders, ()>(world);
        let share = CountShare {
            known: std::mem::take(&mut self.counting.known),
            token: std::sync::Arc::clone(&self.counting.token),
            dt,
            stopped: stopped.clone(),
        };
        let mut not_counted = std::mem::take(&mut self.not_counted);
        let share = workers::lease_map::<Holders, (), _, _>(
            world,
            share,
            COUNT_CHUNK,
            COUNT_MIN,
            &mut not_counted,
            count_rows,
        );
        self.counting.known = share.known;
        let mut redone = 0_usize;
        for row in not_counted.drain(..) {
            match row {
                NotCounted::Full(entity) => self.entities.push(entity),
                NotCounted::Redo(entity) => {
                    redone += 1;
                    let effects = world
                        .get_mut::<Effects>(entity)
                        .expect("a holder the lease lent");
                    if !self.counting.count_down(effects, dt) {
                        self.entities.push(entity);
                    }
                }
            }
        }
        self.not_counted = not_counted;
        let counted = holders - self.entities.len();
        log::debug!(
            target: "effect_countdown",
            "{holders} holders forked, {counted} counted, {redone} counted again in place"
        );
        (holders, counted)
    }

    /// Every holder's [`Verdict`] for the walk, forked over its own rows on
    /// the World's map workers and placed by entity slot; whether the walk
    /// trusts them. A walk of `walked` holders under the minimum, or no
    /// workers, and the walk checks each holder itself, as before. The test
    /// build takes the verdicts at every walk, in place where they do not
    /// fork, so each kit test's walk checks every verdict it trusts
    /// ([`Self::trusted_quiet`]). Out of line, as [`Self::count_forked`] is.
    #[inline(never)]
    fn fork_verdicts(&mut self, world: &mut World, sim: SimNow, walked: usize) -> bool {
        #[cfg(test)]
        if world.has_resource::<NoQuiet>() || world.has_resource::<QuietWhenDue>() {
            return false;
        }
        let forks = workers::forks(world, walked, VERDICT_CHUNK, VERDICT_MIN)
            && workers::lease_forks::<Verdicted, ()>(world, VERDICT_CHUNK, VERDICT_MIN);
        if !forks && !cfg!(test) {
            return false;
        }
        #[cfg(test)]
        if forks && let Some(counts) = world.get_resource_mut::<VerdictsTrusted>() {
            counts.forked += 1;
        }
        let share = VerdictShare {
            known: std::mem::take(&mut self.counting.known),
            token: std::sync::Arc::clone(&self.counting.token),
            sim,
        };
        let mut found = std::mem::take(&mut self.found);
        found.clear();
        let share = workers::lease_map::<Verdicted, (), _, _>(
            world,
            share,
            VERDICT_CHUNK,
            VERDICT_MIN,
            &mut found,
            verdict_rows,
        );
        self.counting.known = share.known;
        let slots = found
            .iter()
            .map(|&(slot, _)| slot as usize + 1)
            .max()
            .unwrap_or(0);
        if self.verdicts.len() < slots {
            self.verdicts.resize(slots, Verdict::Live);
        }
        for &(slot, verdict) in &found {
            self.verdicts[slot as usize] = verdict;
        }
        self.found = found;
        true
    }

    /// [`Self::quiet`] from `entity`'s forked verdict, which holds while no
    /// full step has run in the walk; a `Live` one runs it. The test build
    /// checks each verdict it trusts against the holder's live check.
    fn trusted_quiet(&mut self, world: &mut World, entity: Entity, sim: SimNow) -> Option<bool> {
        let answer = match self.verdicts[entity.id() as usize] {
            Verdict::Live => return self.quiet(world, entity, sim),
            Verdict::Full => None,
            Verdict::Quiet => Some(false),
            Verdict::Settles => Some(true),
        };
        #[cfg(test)]
        {
            assert_eq!(
                answer,
                self.quiet(world, entity, sim),
                "a forked verdict differs from {entity:?}'s live check"
            );
            if let Some(counts) = world.get_resource_mut::<VerdictsTrusted>() {
                counts.trusted += 1;
            }
        }
        answer
    }

    /// Whether `entity`'s step would change nothing (redo 8.11, KP10), and
    /// then whether its settle would have checked the sim's table: nothing
    /// pending, each instance one that passes quietly by the counting
    /// pass's known entries ([`Counting::all_quiet`]), and no sim state,
    /// no sim clock, the holder in process or its state started and not
    /// due by now. The full step of such a holder settles nothing, puts
    /// back what it took, finds each instance kept, lists no look and lands
    /// nothing. `None` takes the full step. Kept out of line, as
    /// [`Counting::count_down`] is.
    #[inline(never)]
    fn quiet(&mut self, world: &mut World, entity: Entity, sim: SimNow) -> Option<bool> {
        #[cfg(test)]
        if world.has_resource::<NoQuiet>() {
            return None;
        }
        let effects = world.get_mut::<Effects>(entity)?;
        if !effects.pending.is_empty() || !self.counting.all_quiet(effects) {
            return None;
        }
        #[cfg(test)]
        {
            let effects = world.get::<Effects>(entity).unwrap();
            assert!(
                effects.instances.iter().all(|instance| {
                    definition(world, &instance.effect).is_some_and(Effect::passes_quietly)
                }),
                "a known entry passes quietly where its definition does not"
            );
            assert_eq!(sim, SimNow::of(world), "the sim's time moved in the tick");
        }
        let quiet = match (sim.now, world.get::<SimState>(entity)) {
            // Its settle checks the table and runs what is due by now.
            (Some(now), Some(state)) if sim.in_process != Some(entity) => {
                let due = state.due().is_some_and(|due| due <= now);
                #[cfg(test)]
                let due = due && !world.has_resource::<QuietWhenDue>();
                (!due).then_some(true)
            }
            // No settle, or one that returns before the table.
            _ => Some(false),
        };
        #[cfg(test)]
        if quiet.is_some()
            && let Some(seen) = world.get_resource_mut::<QuietSeen>()
        {
            seen.0 += 1;
        }
        quiet
    }

    /// Lists `entity`'s instances whose look runs on the World's
    /// [`LookHolders`], in instance order, for the look passes.
    fn list_looks(&mut self, world: &mut World, entity: Entity) {
        if !world.has_resource::<LookHolders>() {
            return;
        }
        if let Some(effects) = world.get::<Effects>(entity) {
            for instance in &effects.instances {
                if let Some((_, band, share)) =
                    definition(world, &instance.effect).and_then(|effect| effect.look_of(instance))
                {
                    self.looks.push(LookEntry {
                        holder: entity,
                        serial: instance.serial,
                        band,
                        share,
                    });
                }
            }
        }
        for i in 0..self.looks.len() {
            let entry = self.looks[i];
            self.keep_look(world, entry);
        }
        if !self.looks.is_empty() {
            world
                .resource_mut::<LookHolders>()
                .0
                .append(&mut self.looks);
        }
    }

    /// Keeps `entry`'s light and sound on the fixed step: its light at the
    /// holder's point, its intensity by the share, spawned at once; its
    /// sound wanted at its volume by the share.
    fn keep_look(&mut self, world: &mut World, entry: LookEntry) {
        let Some((look, _, share)) = running_look(world, entry.holder, entry.serial) else {
            return;
        };
        let light = look.light;
        let sound = look.sound.as_ref().map(|sound| sound.volume);
        if let Some(light) = light {
            let at = world.get::<Position>(entry.holder).map_or_else(
                || {
                    world
                        .get::<Transform>(entry.holder)
                        .map_or(Vec2::ZERO, |transform| transform.position)
                },
                |position| position.0,
            );
            let intensity = light.intensity * light.color[3] * share;
            let color = Vec3::new(light.color[0], light.color[1], light.color[2]);
            if let Some((_, _, part, seen)) = self
                .lights
                .iter_mut()
                .find(|(holder, serial, ..)| (*holder, *serial) == (entry.holder, entry.serial))
            {
                *seen = true;
                let part = *part;
                if let Some(transform) = world.get_mut::<Transform>(part) {
                    transform.position = at;
                }
                if let Some(lamp) = world.get_mut::<Light>(part) {
                    lamp.intensity = intensity;
                }
            } else {
                let mut lamp = Light::point(color, light.radius);
                lamp.intensity = intensity;
                let part = world.spawn_with((Transform::from_position(at), lamp));
                self.lights.push((entry.holder, entry.serial, part, true));
            }
        }
        if let Some(volume) = sound {
            let held = self.sounds.iter().position(|(holder, serial, ..)| {
                (*holder, *serial) == (entry.holder, entry.serial)
            });
            let at = held.unwrap_or_else(|| {
                // The ID's one copy, at the want's start.
                let id = running_look(world, entry.holder, entry.serial)
                    .and_then(|(look, _, _)| look.sound.as_ref())
                    .map(|sound| sound.id.clone())
                    .unwrap_or_default();
                self.sounds.push((entry.holder, entry.serial, id, false));
                self.sounds.len() - 1
            });
            self.sounds[at].3 = true;
            if !world.has_resource::<CueLoops>() {
                world.insert_resource(CueLoops::default());
            }
            let want = LoopWant {
                place: entry.holder,
                volume: volume * share,
            };
            world.resource_mut::<CueLoops>().want(
                &self.sounds[at].2,
                Wanter::Look(entry.holder, entry.serial),
                want,
                LOOP_FADE,
            );
        }
    }

    /// Ends the lights and sound wants no running look kept this step.
    fn end_looks(&mut self, world: &mut World) {
        self.lights.retain_mut(|(_, _, part, seen)| {
            if std::mem::take(seen) {
                return true;
            }
            if world.is_alive(*part) {
                world.despawn(*part);
            }
            false
        });
        self.sounds.retain_mut(|(holder, serial, id, seen)| {
            if std::mem::take(seen) {
                return true;
            }
            if let Some(loops) = world.get_resource_mut::<CueLoops>() {
                loops.let_go(id, Wanter::Look(*holder, *serial), LOOP_FADE);
            }
            false
        });
    }

    /// Notes `entity`'s instance `serial` as held this step, tracing it
    /// when it was not held the step before.
    fn note_suppressed(&mut self, world: &mut World, entity: Entity, serial: u64) {
        let held = self
            .suppressed
            .binary_search_by_key(&(entity.id(), serial), |&(e, s)| (e.id(), s))
            .is_ok_and(|at| self.suppressed[at].0 == entity);
        if !held {
            skip(world, entity, "tick", SUPPRESSED);
        }
        self.suppressed_now.push((entity, serial));
    }

    fn tick_entity(&mut self, world: &mut World, entity: Entity, dt: f32, present: Present) {
        if present.sim {
            crate::sim::settle(world, entity);
        }
        let Some(slot) = world.get_mut::<Effects>(entity) else {
            return;
        };
        let mut effects = std::mem::take(slot);
        for effect in effects.pending.drain(..) {
            queue_request(world, EffectRequest::new(entity, effect), false);
        }
        let mut restores = Vec::new();
        // Whether a plain stat the entity's sim events read has moved.
        let mut moved = false;
        if dt > 0.0 {
            let mut i = 0;
            while i < effects.instances.len() {
                // One resolve of the instance's definition serves the tag
                // that may hold it and its step.
                let Some(ticked) = tick_instance(
                    world,
                    entity,
                    &mut effects.instances[i],
                    dt,
                    &mut self.payloads,
                    &mut self.fuel,
                    present,
                ) else {
                    let serial = effects.instances[i].serial;
                    self.note_suppressed(world, entity, serial);
                    i += 1;
                    continue;
                };
                // A restore on a stat the sim owns is a sim event, which
                // reads the entity's `Effects`: it lands once they are back,
                // under the cap of its place here. Any other lands at once.
                if ticked.landed > 0 {
                    let instance = &effects.instances[i];
                    match sim_restore(world, entity, instance, ticked.landed) {
                        Some(landing) => restores.push(landing),
                        None => {
                            moved |= restore_instance(world, entity, instance, ticked.landed);
                        }
                    }
                }
                let mut step = ticked.end;
                if let Some(amount) = ticked.burn {
                    moved |= crate::sim::pass::reads(world, entity, &self.fuel);
                    if burn_fuel(world, entity, &self.fuel, amount) {
                        step = Tick::Clear;
                    }
                }
                if ticked.ran_out {
                    step = Tick::Clear;
                }
                if ticked.worn && matches!(step, Tick::Keep) {
                    follow_intensity(world, entity, &mut effects, i);
                }
                match step {
                    Tick::Keep => i += 1,
                    Tick::RemoveOne => {
                        let effect = definition(world, &effects.instances[i].effect).cloned();
                        let instance = &mut effects.instances[i];
                        instance.stacks -= 1;
                        if let Some(effect) = effect {
                            instance.left = effect.scaled_duration(instance.factor);
                            remove_modifiers(world, entity, instance.serial);
                            place_modifiers(world, entity, &effect, instance, false);
                        }
                        i += 1;
                    }
                    Tick::Clear => {
                        let instance = effects.remove_instance(i);
                        release(world, entity, &mut effects, &instance);
                        self.expired.push(instance);
                    }
                }
            }
        }
        put_back(world, entity, effects);
        if moved {
            crate::sim::pass::mark(world, entity);
        }
        for (restore, factor, cap) in restores {
            if let Some(settled) = crate::sim::pass::settled_value(world, entity, &restore.stat) {
                raise_settled(world, entity, &restore, factor, settled, cap);
            }
        }
        self.list_looks(world, entity);
        for payload in self.payloads.drain(..) {
            match payload {
                Payload::Damage(request) => {
                    request.queue(world);
                }
                Payload::Heal(request) => {
                    request.queue(world);
                }
                Payload::Emit {
                    stimulus,
                    amount,
                    radius,
                    credit,
                } => emit_from(world, entity, stimulus, amount, radius, credit, 0),
            }
        }
        let expired = std::mem::take(&mut self.expired);
        for instance in &expired {
            expire(world, entity, instance, 0);
        }
        self.expired = expired;
        self.expired.clear();
    }
}

/// Burns `amount` of `entity`'s stat `stat` off its base, never below 0;
/// whether it has run out: the base at 0, or no such stat, traced.
fn burn_fuel(world: &mut World, entity: Entity, stat: &str, amount: f32) -> bool {
    let Some(base) = world
        .get::<Stats>(entity)
        .and_then(|stats| stats.base(stat))
    else {
        skip(world, entity, "fuel", NO_FUEL);
        return true;
    };
    let rest = count_down(base, amount);
    if rest != base
        && let Some(stats) = world.get_mut::<Stats>(entity)
    {
        stats.set_base(stat, rest);
    }
    rest <= 0.0
}

/// A status's instance `i` on `entity` after its intensity moved: its
/// factor follows its curve, its modifiers are placed again when the factor
/// reaches them and changed, and its bands follow the intensity. The
/// definition is cloned only when something is placed or granted.
fn follow_intensity(world: &mut World, entity: Entity, effects: &mut Effects, i: usize) {
    let instance = &effects.instances[i];
    let Some(effect) = definition(world, &instance.effect) else {
        return;
    };
    let factor = instance.intensity.map_or(instance.factor, |intensity| {
        factor_of(world, effect, intensity)
    });
    let placed = factor != instance.factor
        && effect.scales(Scaled::scales_modifiers)
        && !(effect.modifiers.is_empty() && effect.resist.is_empty() && instance.lines.is_empty());
    // A sim status's bands are the sim's (redo 8.9).
    let banded = !(effect.is_sim_status() && crate::sim::pass::holds(world, entity))
        && effect.bands_reached(instance.intensity) != instance.bands.len();
    if !(placed || banded) {
        effects.instances[i].factor = factor;
        return;
    }
    let effect = effect.clone();
    let Effects {
        instances, granted, ..
    } = effects;
    let instance = &mut instances[i];
    instance.factor = factor;
    if placed {
        remove_modifiers(world, entity, instance.serial);
        place_modifiers(world, entity, &effect, instance, false);
    }
    if banded {
        reach_bands(world, entity, granted, instance, &effect, 0);
    }
}

/// One instance's step: its period counted down by the step's time inside
/// its lifetime, each elapse a payload into `payloads`, at most 16; its
/// emission's clock by the same time, its elapses one emission while the
/// World holds chemistry; then its fuel's burn and its intensity's decay
/// over the same time; then its time left, and what its end does, with the
/// elapses, which a restore lands at once, or once the entity's instances
/// have ticked on a stat the sim owns. `None`, with the instance as it was,
/// while `entity` carries a tag that holds its effect.
fn tick_instance(
    world: &World,
    entity: Entity,
    instance: &mut EffectInstance,
    dt: f32,
    payloads: &mut Vec<Payload>,
    fuel: &mut String,
    present: Present,
) -> Option<Ticked> {
    let EffectInstance {
        effect: effect_ref,
        source,
        stacks,
        left,
        period_left,
        factor,
        intensity,
        rate,
        emit_left,
        granted,
        serial,
        ..
    } = instance;
    let at = FactorAt::Instance(*serial);
    let effect = definition(world, effect_ref);
    if effect.is_some_and(|effect| held(world, entity, effect)) {
        return None;
    }
    // A sim status moves in world time, by the sim (redo 8.9).
    if effect.is_some_and(Effect::is_sim_status) {
        return Some(Ticked {
            end: Tick::Keep,
            landed: 0,
            burn: None,
            ran_out: false,
            worn: false,
        });
    }
    let elapsed = left.map_or(dt, |left| dt.min(left));
    let mut landed = 0;
    match (effect.and_then(|effect| effect.period), *period_left) {
        (Some(period), Some(period_was)) => {
            let effect = effect.unwrap_or_else(|| unreachable!("the period came from it"));
            let mut next = period_was - elapsed;
            let mut elapses = 0;
            while next <= TIME_EPSILON && elapses < MAX_ELAPSES_PER_STEP {
                elapses += 1;
                next += period;
            }
            if next <= TIME_EPSILON {
                // Capped: the rest of the step's time is dropped and the next
                // cycle starts whole, as a cooldown's does.
                next = period;
            }
            *period_left = Some(next);
            landed = elapses;
            let payload_factor = effect.payload_factor(*factor);
            let strength = present.stats.then(|| {
                holder_factor_at(
                    world,
                    entity,
                    StatId::STATUS_STRENGTH,
                    effect_ref.id(),
                    granted,
                    at,
                )
            });
            let payload_factor = match strength.flatten() {
                Some(strength) => payload_factor * strength,
                None => payload_factor,
            };
            for _ in 0..elapses {
                let damage = match *rate {
                    Some(rate) => {
                        effect.rated_request(entity, *source, scaled(rate, f64::from(period)))
                    }
                    None => effect.damage_request(entity, *source, payload_factor),
                };
                if let Some(request) = damage {
                    payloads.push(Payload::Damage(request));
                }
                if let Some(request) = effect.heal_request(entity, *source, payload_factor) {
                    payloads.push(Payload::Heal(request));
                }
            }
        }
        // A reload gave the effect a period: it counts from now.
        (Some(period), None) => *period_left = Some(period),
        (None, Some(_)) => *period_left = None,
        (None, None) => {}
    }
    match (effect.and_then(Effect::emission), *emit_left) {
        (Some(emit), Some(was)) => {
            let mut next = was - elapsed;
            let mut elapses = 0;
            while next <= TIME_EPSILON && elapses < MAX_ELAPSES_PER_STEP {
                elapses += 1;
                next += emit.period;
            }
            if next <= TIME_EPSILON {
                next = emit.period;
            }
            *emit_left = Some(next);
            // The step's elapses as one emission of their sum, which a
            // merge reads as it reads them apart.
            if elapses > 0
                && let Some(chemistry) = world.get_resource::<Chemistry>()
            {
                let stimulus = match chemistry.find(&emit.stimulus) {
                    Some(id) => Named::Known(id),
                    None => Named::New(emit.stimulus.clone()),
                };
                let times = f64::from(elapses) * f64::from(*factor);
                payloads.push(Payload::Emit {
                    stimulus,
                    amount: scaled(emit.amount, times),
                    radius: emit.radius,
                    credit: *source,
                });
            }
        }
        // A reload gave the effect an emission: it counts from now.
        (Some(emit), None) => *emit_left = Some(emit.period),
        (None, Some(_)) => *emit_left = None,
        (None, None) => {}
    }
    let burn = effect.and_then(|effect| effect.fuel.as_ref()).map(|spec| {
        fuel.clear();
        fuel.push_str(&spec.stat);
        spec.rate * elapsed
    });
    let (mut ran_out, mut worn) = (false, false);
    if let (Some(spec), Some(was)) = (effect.and_then(|effect| effect.intensity), *intensity) {
        let factor = present.stats.then(|| {
            holder_factor_at(
                world,
                entity,
                StatId::STATUS_RATE,
                effect_ref.id(),
                granted,
                at,
            )
        });
        let decay = times(spec.decay, factor.flatten());
        let rest = count_down(was, decay * elapsed);
        worn = rest != was;
        if rest > 0.0 {
            *intensity = Some(rest);
        } else {
            ran_out = true;
        }
    }
    let ticked = |end| {
        Some(Ticked {
            end,
            landed,
            burn,
            ran_out,
            worn,
        })
    };
    let Some(was) = *left else {
        return ticked(Tick::Keep);
    };
    let rest = count_down(was, dt);
    *left = Some(rest);
    if rest > 0.0 {
        return ticked(Tick::Keep);
    }
    let end = match effect.map_or(Expire::Clear, |effect| effect.expire) {
        Expire::RemoveOne if *stacks > 1 => Tick::RemoveOne,
        _ => Tick::Clear,
    };
    ticked(end)
}

/// Registers the `effects` data kind and scene component, the `curves`
/// kind, `EventQueue<EffectApplied>` and `EventQueue<EffectExpired>`, the
/// request queue, [`EFFECT_TICK`] in the tick phase after
/// [`STATS_APPLY`](crate::STATS_APPLY) when it is registered,
/// [`EFFECT_RESOLVE`] in the resolve phase after
/// [`DAMAGE_RESOLVE`](crate::DAMAGE_RESOLVE) when it is registered.
///
/// A modifier placed in one step's resolve reaches the movers, health and
/// cooldowns through the next step's `stats_apply`, and an expiry comes
/// after its step's, so an effect of `k` steps moves its consumer for `k`
/// steps. Each step, [`EFFECT_TICK`] queues a fresh component's pending
/// list, counts each instance's period down by the step's time inside its
/// lifetime (so no payload falls past the end), each elapse queueing a
/// periodic [`DamageRequest`](crate::DamageRequest) or
/// [`HealRequest`](crate::HealRequest) for this step's damage resolve, at
/// most 16 a step, a restore's raising its stat's base at once (a stat the
/// sim owns once the entity's instances have ticked), and counts
/// its time left, unless the entity carries a `suppressed_by` tag, which
/// holds the instance whole for the step: at 0, `clear` removes the
/// instance with its modifiers and tags, sends [`EffectExpired`] and queues
/// its `on_expire`; `remove_one` drops a stack and restarts the time, the
/// last stack ending as `clear`. [`EFFECT_RESOLVE`] applies the step's
/// `on_expire` transitions first, in the order the tick queued them, then
/// the other requests sorted by target and source, so a transition's tag
/// precedes the step's new applications; every kit path queues, and
/// [`EffectRequest::apply`] is the game's immediate form. A status's
/// intensity wears by its decay over the same time as its period, and a
/// fuel burns its stat's base; either at 0 ends the instance as `clear`
/// does, and a status's bands, factor and modifiers follow its intensity in
/// the step it moves.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Plugin, Schedule, Stage, World};
/// use tungsten_kit::{EFFECT_RESOLVE, EFFECT_TICK, EffectsPlugin};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// EffectsPlugin.build(&mut schedule, &mut world);
/// schedule.resolve().unwrap();
/// assert_eq!(schedule.stage_of(EFFECT_TICK), Some(Stage::FixedUpdate));
/// assert_eq!(schedule.stage_of(EFFECT_RESOLVE), Some(Stage::FixedUpdate));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows_with(world, "Effects", |world, entity| {
            world
                .get::<Effects>(entity)
                .map_or_else(Vec::new, |effects| effects.rows(Some((world, entity))))
        });
        register_curves(world);
        describe_effects(world);
        world.register_event::<EffectApplied>();
        world.register_event::<EffectExpired>();
        if !world.has_resource::<EffectRequests>() {
            world.insert_resource(EffectRequests::default());
        }
        world.register_saved_with(EFFECTS, effects_saved());
        world.register_saved_resource_with(EFFECT_REQUESTS, effect_requests_saved());
        world.register_data_kind_with_assets(EFFECTS, |effect: &Effect, world: &World| {
            effect.check(world)
        });
        world.register_component_with_assets(
            EFFECTS,
            |def: &EffectsDef, world: &World| def.check(world),
            |def: EffectsDef, _: &SpawnContext<'_>| {
                let mut effects = Effects::new();
                effects.pending = def.0;
                (effects,)
            },
        );
        let mut ticker = Ticker::default();
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(EFFECT_TICK, move |world: &mut World| {
                    ticker.run(world);
                }))
                .after_if_present(STATS_APPLY),
        );
        let mut resolver = EffectResolver::default();
        schedule.add(
            Phase::Resolve.stage(),
            Phase::Resolve
                .join(system(EFFECT_RESOLVE, move |world: &mut World| {
                    resolver.run(world);
                }))
                .after_if_present(DAMAGE_RESOLVE)
                .after_if_present(CHEMISTRY),
        );
        ensure_looks(schedule, world);
    }
}

/// Registers the look passes and the step's [`LookHolders`], once:
/// [`EFFECT_LOOK`] in `post_update` after the transform propagation and
/// before the particle count, [`EFFECT_LOOK_LATE`] in the present phase
/// after the facing, the character animator and the depth sort. The status
/// looks, the tag looks and the health bars share the passes, so each of
/// their plugins calls it, and a schedule that has them already gains
/// nothing.
pub(crate) fn ensure_looks(schedule: &mut Schedule, world: &mut World) {
    use std::cell::RefCell;
    use std::rc::Rc;
    use tungsten_core::Stage;
    use tungsten_core::schedule::names::PARTICLE_COUNT_REFRESH;

    use crate::present::character::CHARACTER_ANIMATOR;
    use crate::present::depth::DEPTH_SORT;
    use crate::present::facing::FACING;
    use crate::transform::hierarchy::TRANSFORM_PROPAGATE;

    if schedule.contains(EFFECT_LOOK) {
        return;
    }
    if !world.has_resource::<LookHolders>() {
        world.insert_resource(LookHolders::default());
    }
    let state = Rc::new(RefCell::new(LookState::default()));
    let early = Rc::clone(&state);
    schedule.add(
        Stage::PostUpdate,
        system(EFFECT_LOOK, move |world: &mut World| {
            early.borrow_mut().early(world);
        })
        .after_if_present(TRANSFORM_PROPAGATE)
        .before_if_present(PARTICLE_COUNT_REFRESH),
    );
    schedule.add(
        Phase::Present.stage(),
        Phase::Present
            .join(system(EFFECT_LOOK_LATE, move |world: &mut World| {
                state.borrow_mut().late(world);
            }))
            .after_if_present(FACING)
            .after_if_present(CHARACTER_ANIMATOR)
            .after_if_present(DEPTH_SORT),
    );
}

/// The look `holder`'s instance `serial` shows, the band it is from and its
/// share, for the look passes.
pub(crate) fn running_look(
    world: &World,
    holder: Entity,
    serial: u64,
) -> Option<(&Look, Option<usize>, f32)> {
    let instance = world
        .get::<Effects>(holder)?
        .instances
        .iter()
        .find(|instance| instance.serial == serial)?;
    definition(world, &instance.effect)?.look_of(instance)
}

/// The descriptions of `effects`, its shapes and the `effects` kind.
fn describe_effects(world: &mut World) {
    describe_looks(world);
    describe(
        world,
        ComponentDescription::new(
            EFFECTS,
            "The effects the entity carries: entries applied at its first step, and the active instances.",
        )
        .field(FieldDescription::new(
            "list",
            FieldType::List(Box::new(FieldType::Data(EFFECTS))),
            "the value itself: each an `effects` entry's ID or an effect in place, applied with no source; the load checks each",
        ))
        .event("EffectApplied")
        .event("EffectExpired")
        .genre(PLATFORMER)
        .genre(TOP_DOWN)
        .genre(RPG)
        .sample(r#"["regen"]"#)
        .roundtrip(round_trip::<EffectsDef>),
    );
    let open = FieldType::F32 {
        min: Bound::Open,
        max: Bound::Open,
    };
    let shapes = [
        ComponentDescription::new(
            EFFECT,
            "A change an entity carries: timed, infinite or instant, with a payload, modifiers and tags.",
        )
        .field(
            FieldDescription::new(
                "duration",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "seconds of game time it lasts; infinite when left out, instant at 0",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "period",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "seconds between its payloads; once at the application when left out",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "damage",
                FieldType::Damage,
                "the payload's hit, periodic: it passes the window and starts none; a map's keys are declared damage types",
            )
            .default("0.0"),
        )
        .field(
            FieldDescription::new(
                "heal",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "the payload's heal",
            )
            .default("0.0"),
        )
        .field(
            FieldDescription::new(
                "stack",
                FieldType::Shape(EFFECT_STACK),
                "how many stacks, what a repeat does to the time left, and what an end does",
            )
            .default(r#"{ "limit": 1, "refresh": "refresh", "expire": "clear" }"#),
        )
        .field(
            FieldDescription::new(
                "modifiers",
                FieldType::List(Box::new(FieldType::Shape(STAT_MODIFIER))),
                "on the target's stats, per stack, under the source `effect#<serial>`",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "resist",
                FieldType::List(Box::new(FieldType::Shape(RESIST_MODIFIER))),
                "on the target's resistances, per stack",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "grant",
                FieldType::List(Box::new(FieldType::Tag)),
                "tags the target carries while an instance runs; the load checks each",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "blocked_by",
                FieldType::List(Box::new(FieldType::Tag)),
                "tags that refuse the effect; the load checks each",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "restore",
                FieldType::Shape(EFFECT_RESTORE),
                "raises one of the target's stat bases with each payload, at once in the tick, up to another stat's value",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "suppressed_by",
                FieldType::List(Box::new(FieldType::Tag)),
                "tags that hold a running instance: its time and period wait, no payload lands; the load checks each",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "scale",
                FieldType::Shape(EFFECT_SCALE),
                "a curve at the request's scale, multiplying what `into` names; the load refuses a `y` below 0",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "on_expire",
                FieldType::Data(EFFECTS),
                "applied to the target from the same source at a timed end; the load checks it",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "look",
                FieldType::Shape("look"),
                "what an instance shows on its holder by its share: a tint, an overlay clip and a glow",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "intensity",
                FieldType::Shape(EFFECT_INTENSITY),
                "makes it a status: an intensity each application builds by its amount times its status effect, up to `max`, one stack, worn by `decay` a second until it runs out at 0; its `scale` curve reads the intensity",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "hours",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "a sim status's world-time duration, times its holder's `status_duration`: it ends that many world hours after its application (redo 8.9)",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "impair",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Inclusive(1.0),
                },
                "a sim status's impairment of its site, times its factor when its scale names the modifiers and its holder's `status_strength`: the site's capacities lose their share times `min(1, impairment there)` (redo 8.9)",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "bands",
                FieldType::List(Box::new(FieldType::Shape(EFFECT_BAND))),
                "a status's thresholds, `at` strictly ascending up to its `max`: each band's tags granted while the intensity is at least its `at`",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "fuel",
                FieldType::Shape(EFFECT_FUEL),
                "a stat of its holder's an instance burns while it runs; at 0, or on a holder without it, it has run out",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "on_end",
                FieldType::List(Box::new(FieldType::Shape("interaction_output"))),
                "chemistry outputs run on the holder when an instance ends: run out, worn out, its fuel spent, removed or ended; an instant one's queued as it lands, for the next step's chemistry",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "emit",
                FieldType::Shape(EFFECT_EMIT),
                "a chemistry stimulus its holder sends to the receivers around it on a period",
            )
            .default("null"),
        )
        .sample("{}")
        .roundtrip(round_trip::<EffectDef>),
        ComponentDescription::new(
            EFFECT_INTENSITY,
            "A status's intensity: how high an application builds it and how fast it wears.",
        )
        .field(FieldDescription::new(
            "max",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "the most an instance holds; a build past it is capped",
        ))
        .field(
            FieldDescription::new(
                "decay",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "taken off a second, over the step's time inside the lifetime, times the holder's `status_rate`; refused beside `rate`",
            )
            .default("0.0"),
        )
        .field(
            FieldDescription::new(
                "rate",
                FieldType::F32 {
                    min: Bound::Open,
                    max: Bound::Open,
                },
                "makes it a sim status (redo 8.9): signed, a world hour, times the holder's `status_rate`, which the sim advances in world time, ending it at 0 and holding it at `max`; its bands' `exit`, `lines` and drawn `at` and its `hours` are a sim status's, and it takes no `duration`, `period`, `fuel`, `emit` or payload",
            )
            .default("null"),
        )
        .sample(r#"{ "max": 4 }"#)
        .roundtrip(round_trip::<IntensityDef>),
        ComponentDescription::new(EFFECT_BAND, "A status's band: tags granted while its intensity reaches it.")
            .field(FieldDescription::new(
                "at",
                FieldType::Object("a number above 0, or a sim status's `drawn_at`"),
                "the intensity it starts at, above the band before and at most the status's `max`; a sim status's may be a range each instance draws its own level in once",
            ))
            .field(
                FieldDescription::new(
                    "grant",
                    FieldType::List(Box::new(FieldType::Tag)),
                    "tags the holder carries while the intensity is at least `at`; the load checks each",
                )
                .default("[]"),
            )
            .field(
                FieldDescription::new(
                    "enter",
                    FieldType::List(Box::new(FieldType::Shape("interaction_output"))),
                    "chemistry outputs run on the holder each time the intensity reaches `at` from below",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "exit",
                    FieldType::List(Box::new(FieldType::Shape("interaction_output"))),
                    "a sim status's sim outputs, run on the holder at the world time its intensity falls below `at` (redo 8.9)",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "lines",
                    FieldType::List(Box::new(FieldType::Shape(STAT_MODIFIER))),
                    "a sim status's lines on the holder's stats while this band is the highest its intensity holds (redo 8.9)",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "look",
                    FieldType::Shape("look"),
                    "what the holder shows in place of the status's look while this band is the highest its intensity holds",
                )
                .default("null"),
            )
            .sample(r#"{ "at": 1 }"#)
            .roundtrip(round_trip::<BandDef>),
        ComponentDescription::new(
            DRAWN_AT,
            "A sim status band's drawn level: each instance draws its own once, by its holder's keyed stream, and keeps it (redo 8.9).",
        )
        .field(FieldDescription::new(
            "min",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "the least level, above the band before",
        ))
        .field(FieldDescription::new(
            "max",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "the greatest level, at least `min` and at most the status's `max`",
        ))
        .sample(r#"{ "min": 0.5, "max": 1 }"#)
        .roundtrip(round_trip::<DrawnAt>),
        ComponentDescription::new(EFFECT_FUEL, "A stat of its holder's that a running instance burns.")
            .field(FieldDescription::new(
                "stat",
                FieldType::Text,
                "the stat whose base it drains, `[a-z][a-z0-9_]*`",
            ))
            .field(FieldDescription::new(
                "rate",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "taken off the base a second; the instance runs out at 0",
            ))
            .sample(r#"{ "stat": "oil", "rate": 1 }"#)
            .roundtrip(round_trip::<FuelDef>),
        ComponentDescription::new(
            EFFECT_EMIT,
            "A chemistry stimulus an instance's holder sends every period of its life to each receiver within the radius but itself.",
        )
        .field(FieldDescription::new(
            "stimulus",
            FieldType::Text,
            "a damage type or a declared tag; the load checks it",
        ))
        .field(FieldDescription::new(
            "amount",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "the stimulus's amount, times the instance's factor",
        ))
        .field(FieldDescription::new(
            "radius",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "px from the holder's point to a receiver's surface, or to its point without a body",
        ))
        .field(FieldDescription::new(
            "period",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "game seconds between emissions, counted as the payload's period is and saved",
        ))
        .sample(r#"{ "stimulus": "heat", "amount": 1, "radius": 50, "period": 0.25 }"#)
        .roundtrip(round_trip::<EmitDef>),
        ComponentDescription::new(EFFECT_STACK, "An effect's stacking.")
            .field(
                FieldDescription::new(
                    "limit",
                    FieldType::U32 {
                        min: Some(1),
                        max: None,
                    },
                    "the most stacks an instance holds",
                )
                .default("1"),
            )
            .field(
                FieldDescription::new(
                    "refresh",
                    FieldType::Enum(&["refresh", "keep", "extend"]),
                    "what a request on an entity that carries it does to the time left",
                )
                .default(r#""refresh""#),
            )
            .field(
                FieldDescription::new(
                    "expire",
                    FieldType::Enum(&["clear", "remove_one"]),
                    "what a timed end does: every stack, or one at a time",
                )
                .default(r#""clear""#),
            )
            .sample("{}")
            .roundtrip(round_trip::<StackDef>),
        ComponentDescription::new(
            EFFECT_RESTORE,
            "A payload that raises one of the target's stat bases, capped by another stat.",
        )
        .field(FieldDescription::new(
            "stat",
            FieldType::Text,
            "the stat whose base it raises, `[a-z][a-z0-9_]*`; a target without it takes nothing",
        ))
        .field(FieldDescription::new(
            "amount",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "added to the base with each payload, times the payload's factor",
        ))
        .field(FieldDescription::new(
            "max",
            FieldType::Text,
            "the stat whose value caps the base; a base already there is left alone",
        ))
        .sample(r#"{ "stat": "mana", "amount": 1.5, "max": "max_mana" }"#)
        .roundtrip(round_trip::<RestoreDef>),
        ComponentDescription::new(STAT_MODIFIER, "A modifier on one of the target's stats.")
            .field(FieldDescription::new(
                "stat",
                FieldType::Text,
                "the stat, `[a-z][a-z0-9_]*`; a target without it takes nothing, unless the line is scoped",
            ))
            .field(FieldDescription::new(
                "modifier",
                FieldType::Shape(MODIFIER),
                "the change; `add` and `pct` scale with the effect's factor; a scoped line may not override",
            ))
            .field(
                FieldDescription::new(
                    "with",
                    FieldType::Filter,
                    "read only where it passes the read's context (a skill's tags, a hit's track, a part's type); the load checks its tags",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "while",
                    FieldType::Filter,
                    "read only while it passes the target's own tags, in a read that takes a context; the load checks its tags",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "against",
                    FieldType::Filter,
                    "read only at a hit whose other party's tags pass it; the load checks its tags",
                )
                .default("null"),
            )
            .sample(r#"{ "stat": "move_speed", "modifier": { "pct": -0.2 } }"#)
            .roundtrip(round_trip::<StatModifierDef>),
        ComponentDescription::new(
            RESIST_MODIFIER,
            "A modifier on the target's resistance to one damage tag, and on its floor.",
        )
        .field(FieldDescription::new(
            "tag",
            FieldType::Tag,
            "the damage tag; the load checks it",
        ))
        .field(
            FieldDescription::new(
                "modifier",
                FieldType::Shape(MODIFIER),
                "the change, over a base of 1 for a tag the target lists no factor for; a scoped one may not override; one of it and `floor` at least",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "with",
                FieldType::Filter,
                "the modifier reaches only a hit whose context passes it (the part's types, the hit's track, state tags and side); the load checks its tags",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "against",
                FieldType::Filter,
                "the modifier reaches only a hit whose attacker's tags pass it; the load checks its tags",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "floor",
                FieldType::Shape(MODIFIER),
                "a change to the tag's floor, over a base of 0 without one: the lowest a factor above 0 goes in a hit",
            )
            .default("null"),
        )
        .sample(r#"{ "tag": "arcane", "modifier": { "mul": 2 } }"#)
        .roundtrip(round_trip::<ResistModifierDef>),
        ComponentDescription::new(
            MODIFIER,
            "A change to a value: added to the base, added to the percentage factor, multiplied, or replaced.",
        )
        .one_of()
        .field(FieldDescription::new("add", open.clone(), "added to the base"))
        .field(FieldDescription::new(
            "pct",
            open.clone(),
            "added to the percentage factor, which starts at 1",
        ))
        .field(FieldDescription::new("mul", open.clone(), "multiplies the result"))
        .field(FieldDescription::new(
            "override",
            open,
            "replaces the result; the last-added override wins",
        ))
        .sample(r#"{ "add": 1 }"#)
        .roundtrip(round_trip::<Modifier>),
        ComponentDescription::new(
            EFFECT_SCALE,
            "A curve at the request's scale, as a factor on what `into` names.",
        )
        .field(FieldDescription::new(
            "curve",
            FieldType::Data(CURVES),
            "every `y` at least 0; the load checks it",
        ))
        .field(
            FieldDescription::new(
                "into",
                FieldType::List(Box::new(FieldType::Enum(INTO_NAMES))),
                "what the factor multiplies: the duration, the damage and heal payload, the `add` and `pct` modifiers",
            )
            .default(r#"["duration", "periodic", "modifiers"]"#),
        )
        .sample(r#"{ "curve": "burn_scale" }"#)
        .roundtrip(round_trip::<ScaleDef>),
    ];
    for shape in shapes {
        describe_shape(world, shape);
    }
    describe_kind(
        world,
        EFFECTS,
        "An `effect`: what a cue's `effect` action, a chemistry rule, an ability or an offer applies.",
    );
}

impl Inspectable for Effects {
    /// Each instance in a line, the pending entries and the granted tags.
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        self.rows(None)
    }
}

impl Effects {
    /// [`inspect_rows`](Inspectable::inspect_rows); with the World and the
    /// entity, an instance's line also names its restore and whether a tag
    /// holds it.
    fn rows(&self, at: Option<(&World, Entity)>) -> Vec<(&'static str, String)> {
        let name = |effect: &DataRef<Effect>| effect.id().unwrap_or("inline").to_owned();
        let mut rows: Vec<(&'static str, String)> = self
            .instances
            .iter()
            .map(|instance| {
                let mut line = format!("{} ×{}", name(&instance.effect), instance.stacks);
                if let Some(intensity) = instance.intensity {
                    let _ = write!(line, ", intensity {intensity:.2}");
                }
                match instance.left {
                    Some(left) => {
                        let _ = write!(line, ", {left:.2} s");
                    }
                    None => line.push_str(", infinite"),
                }
                if let Some(period_left) = instance.period_left {
                    let _ = write!(line, ", next payload {period_left:.2} s");
                }
                if instance.factor != 1.0 {
                    let _ = write!(line, ", ×{}", instance.factor);
                }
                if let Some(source) = instance.source {
                    let _ = write!(line, ", from {source}");
                }
                if let Some((world, entity)) = at {
                    if let Some((stat, ..)) =
                        definition(world, &instance.effect).and_then(Effect::restore)
                    {
                        let _ = write!(line, ", restores {stat}");
                    }
                    if suppressed(world, entity, instance) {
                        line.push_str(", suppressed");
                    }
                }
                ("effect", line)
            })
            .collect();
        if !self.pending.is_empty() {
            let pending: Vec<String> = self.pending.iter().map(name).collect();
            rows.push(("pending", pending.join(", ")));
        }
        if !self.granted.is_empty() {
            let granted: Vec<String> = self
                .granted
                .iter()
                .map(|row| format!("{} ({})", row.tag, row.owners))
                .collect();
            rows.push(("granted", granted.join(", ")));
        }
        rows
    }
}

#[cfg(test)]
#[path = "../tests/effects.rs"]
mod tests;
