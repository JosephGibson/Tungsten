//! The span engine's math and state (redo 8.9): a simulated value moves by
//! a closed form between its holder's events, so a live step, a speed and
//! a skip are one arithmetic, bit-identical where their inputs are.
//! [`SimState`] holds a holder's spans; the pass that advances them, and
//! the calls the set's code makes before and after it changes a holder's
//! inputs, are the sim's ([`crate::sim`]).

use serde::{Deserialize, Serialize};
use tungsten_core::Entity;

use crate::foundation::stats::StatId;

/// World milliseconds in a world hour.
pub(crate) const MS_PER_HOUR: f64 = 3_600_000.0;

/// A world time no event reaches: a span that never stops, a holder with
/// nothing ahead.
pub(crate) const NEVER: u64 = u64::MAX;

/// How a span's value moves, per world hour, its inputs held.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Motion {
    /// By the rate an hour.
    Rate(f64),
    /// Linearly toward `target`, at `up` an hour below it and `down` an
    /// hour above it, then held there.
    Toward { target: f64, up: f64, down: f64 },
    /// Exponentially toward `target` at `k` an hour:
    /// `x(h) = T + (x₀ − T)·e^(−k·h)`.
    Approach { target: f64, k: f64 },
}

/// One value's closed form between two events: its value `x0` at world
/// time `t0`, its motion and its clamp, every number in `f64` (§5.2 of the
/// simulation design). A value at or past the time its motion stops (a
/// bound in its direction, a `toward`'s target) is exactly the value it
/// stops at, so a residue never shows: a rate reaching 0 reads 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Span {
    pub(crate) x0: f64,
    pub(crate) t0: u64,
    pub(crate) motion: Motion,
    pub(crate) min: f64,
    pub(crate) max: f64,
}

/// The world milliseconds `hours` after an anchor, rounded up to the next
/// millisecond and at least 1, saturating at [`NEVER`].
fn ms_after(hours: f64) -> u64 {
    let ms = (hours * MS_PER_HOUR).ceil();
    if !ms.is_finite() || ms >= NEVER as f64 {
        NEVER
    } else if ms < 1.0 {
        1
    } else {
        ms as u64
    }
}

impl Span {
    /// A span anchored at `x0` at `t0`, clamped to `[min, max]`.
    pub(crate) fn new(x0: f64, t0: u64, motion: Motion, min: f64, max: f64) -> Self {
        Self {
            x0: x0.clamp(min, max),
            t0,
            motion,
            min,
            max,
        }
    }

    /// Which way it moves from its anchor: 1 up, -1 down, 0 held.
    fn direction(&self) -> f64 {
        let towards = |target: f64| {
            if target > self.x0 {
                1.0
            } else if target < self.x0 {
                -1.0
            } else {
                0.0
            }
        };
        match self.motion {
            Motion::Rate(rate) if rate > 0.0 => 1.0,
            Motion::Rate(rate) if rate < 0.0 => -1.0,
            Motion::Toward { target, up, down } => match towards(target) {
                d if d > 0.0 && up > 0.0 => 1.0,
                d if d < 0.0 && down > 0.0 => -1.0,
                _ => 0.0,
            },
            Motion::Approach { target, k } if k > 0.0 => towards(target),
            Motion::Rate(_) | Motion::Approach { .. } => 0.0,
        }
    }

    /// Whether its value still moves from its anchor: a motion its way, and
    /// room left before the bound that way.
    pub(crate) fn moving(&self) -> bool {
        let direction = self.direction();
        (direction > 0.0 && self.x0 < self.max) || (direction < 0.0 && self.x0 > self.min)
    }

    /// The value `hours` after its anchor, unclamped: §5.2's table.
    fn raw(&self, hours: f64) -> f64 {
        match self.motion {
            Motion::Rate(rate) => self.x0 + rate * hours,
            Motion::Toward { target, up, down } => {
                if target > self.x0 {
                    (self.x0 + up * hours).min(target)
                } else if target < self.x0 {
                    (self.x0 - down * hours).max(target)
                } else {
                    self.x0
                }
            }
            Motion::Approach { target, k } => target + (self.x0 - target) * (-k * hours).exp(),
        }
    }

    /// When its motion stops and the value it stops at: the bound in its
    /// direction, or a `toward`'s target inside its bounds; `None` while it
    /// holds or when it never stops (an approach to a target inside its
    /// bounds, a rate toward an open bound).
    pub(crate) fn limit(&self) -> Option<(u64, f64)> {
        let direction = self.direction();
        let (stop, hours) = match self.motion {
            _ if direction == 0.0 => return None,
            Motion::Rate(rate) => {
                let stop = if direction > 0.0 { self.max } else { self.min };
                (stop, (stop - self.x0) / rate)
            }
            Motion::Toward { target, up, down } => {
                if direction > 0.0 {
                    let stop = target.min(self.max);
                    (stop, (stop - self.x0) / up)
                } else {
                    let stop = target.max(self.min);
                    (stop, (self.x0 - stop) / down)
                }
            }
            Motion::Approach { target, k } => {
                let stop = if direction > 0.0 { self.max } else { self.min };
                // Only a target past the bound reaches it.
                if (direction > 0.0 && target <= stop) || (direction < 0.0 && target >= stop) {
                    return None;
                }
                (stop, -((stop - target) / (self.x0 - target)).ln() / k)
            }
        };
        if !(hours.is_finite() && hours > 0.0 && stop.is_finite()) {
            return None;
        }
        Some((self.t0.saturating_add(ms_after(hours)), stop))
    }

    /// Its value at world time `t`, at or after its anchor: its closed
    /// form clamped to its bounds, exactly the value it stops at once its
    /// motion has stopped.
    pub(crate) fn value_at(&self, t: u64) -> f64 {
        if let Some((at, stop)) = self.limit()
            && t >= at
        {
            return stop;
        }
        let hours = t.saturating_sub(self.t0) as f64 / MS_PER_HOUR;
        self.raw(hours).clamp(self.min, self.max)
    }

    /// The first world millisecond after its anchor at which its value is
    /// past `level`: at or above it rising (`rising`), at or below it
    /// falling, strictly so when `strict`. `None` when it never gets there;
    /// its anchor's millisecond plus one when it is past already.
    pub(crate) fn crossing(&self, level: f64, rising: bool, strict: bool) -> Option<u64> {
        let sign = if rising { 1.0 } else { -1.0 };
        let past = |x: f64| {
            let d = sign * (x - level);
            if strict { d > 0.0 } else { d >= 0.0 }
        };
        if past(self.x0) {
            return Some(self.t0.saturating_add(1));
        }
        if self.direction() != sign {
            return None;
        }
        // The furthest value it reaches: where its motion stops, or an
        // approach's target, which it never reaches.
        let (reach, reached) = match self.limit() {
            Some((_, stop)) => (stop, true),
            None => match self.motion {
                Motion::Approach { target, .. } => (target, false),
                _ => (if rising { self.max } else { self.min }, false),
            },
        };
        let beyond = sign * (reach - level);
        if beyond < 0.0 || (beyond == 0.0 && (strict || !reached)) {
            return None;
        }
        let hours = match self.motion {
            Motion::Rate(rate) => (level - self.x0) / rate,
            Motion::Toward { up, down, .. } => {
                (level - self.x0).abs() / if rising { up } else { down }
            }
            Motion::Approach { target, k } => -((level - target) / (self.x0 - target)).ln() / k,
        };
        if !hours.is_finite() {
            return None;
        }
        let ms = (hours.max(0.0) * MS_PER_HOUR).max(0.0);
        let after = if strict { ms.floor() + 1.0 } else { ms.ceil() };
        if after >= NEVER as f64 {
            return None;
        }
        Some(self.t0.saturating_add((after as u64).max(1)))
    }
}

/// One simulated stat of a holder: its ID, its name (which a save writes)
/// and its span.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HeldSpan {
    pub(crate) id: StatId,
    pub(crate) name: Box<str>,
    pub(crate) span: Span,
}

/// One sim status instance's span (redo 8.9): its intensity's closed form,
/// rising or falling at its rate between 0 and its max, the world time its
/// `hours` end it, and the levels its drawn bands drew, by band.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StatusSpan {
    pub(crate) serial: u64,
    pub(crate) span: Span,
    /// [`NEVER`] without `hours`.
    pub(crate) end: u64,
    /// By band index.
    pub(crate) drawn: Vec<(u32, f64)>,
}

impl StatusSpan {
    /// The level band `band` sits at: its drawn level, else `fixed`.
    pub(crate) fn level(&self, band: usize, fixed: f32) -> f64 {
        self.drawn
            .iter()
            .find(|(at, _)| *at as usize == band)
            .map_or(f64::from(fixed), |&(_, level)| level)
    }
}

/// A tag a holder's stat bands granted (redo 8.9): how many held bands
/// grant it, and whether the holder carried it before the first did, so
/// the last band leaves it on. An effect that granted it first and ends
/// while a band holds it clears `prior`: the bands then take it off.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GrantRow {
    pub(crate) tag: String,
    pub(crate) owners: u32,
    pub(crate) prior: bool,
}

/// A simulated holder's state (redo 8.9): each dynamic stat's span, keyed
/// by [`StatId`]; the world time of its next event and of its pending
/// change, the input change the set's code marked and the pass has not
/// processed; its seed and draw counter, which its keyed draws read; its
/// phase on the resample grid. [`Stats`](crate::Stats) holds a mirror of
/// each simulated base, written at the holder's events and never read back.
///
/// The [`SimPlugin`](crate::sim::SimPlugin)'s pass starts a holder at its
/// first step: a span for each dynamic stat its [`Stats`](crate::Stats)
/// has, from the stat's base. Its seed is its save ID when it is saved, or
/// else the clock's seed and a counter the clock saves; its phase is the
/// component's, or else its seed modulo the grid.
///
/// Scene name `sim`: `{ "phase": 7 }`, the world minutes into the resample
/// grid its events fall at, or `{}`. It is data: a save holds every span as
/// it stands, its next event, its pending change, its seed and counter, so
/// a load reads no input and the next event is the one the unbroken run
/// would have reached.
///
/// # Examples
///
/// ```
/// use tungsten_kit::sim::SimState;
///
/// let state = SimState::new().with_phase(7.0);
/// assert_eq!(state.phase_minutes(), Some(7.0));
/// assert!(!state.started());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "SimStateSave", into = "SimStateSave")]
pub struct SimState {
    /// The grid phase in world milliseconds, when the component gave one.
    pub(crate) phase: Option<u64>,
    /// Whether the pass has started it.
    pub(crate) started: bool,
    /// Its simulated stats' spans, by ID.
    pub(crate) spans: Vec<HeldSpan>,
    /// Its sim statuses' spans, by serial.
    pub(crate) statuses: Vec<StatusSpan>,
    /// Each banded stat's held bands, a bit by band, by ID: a value inside
    /// a gap does not tell them.
    pub(crate) bands: Vec<(StatId, u8)>,
    /// The tags its stat bands granted, by tag.
    pub(crate) granted: Vec<GrantRow>,
    /// The world time of its next event; [`NEVER`] for none.
    pub(crate) next: u64,
    /// The world time of its earliest input change not yet processed.
    pub(crate) pending: Option<u64>,
    /// The seed its keyed draws read.
    pub(crate) seed: u64,
    /// Its keyed draws so far.
    pub(crate) draws: u64,
    /// The space it is in, by membership; the outdoors' for none (redo
    /// 8.9). A save holds it by reference.
    pub(crate) space: Option<Entity>,
    /// Whether its space is the kit's outdoors, which no save holds: a
    /// save writes this where it has no reference to write, and the
    /// membership finds the outdoors again by it.
    pub(crate) outdoors: bool,
    /// A space's spans before its last events, by stat and start, which an
    /// occupant deferred within the horizon still reads.
    pub(crate) kept: Vec<HeldSpan>,
}

impl SimState {
    /// A holder the pass starts at its first step.
    #[must_use]
    pub fn new() -> Self {
        Self {
            next: NEVER,
            ..Self::default()
        }
    }

    /// The holder at `minutes` world minutes into the resample grid.
    ///
    /// # Panics
    ///
    /// When `minutes` is negative or not finite.
    #[must_use]
    #[track_caller]
    pub fn with_phase(mut self, minutes: f32) -> Self {
        assert!(
            minutes.is_finite() && minutes >= 0.0,
            "SimState::with_phase: a phase is finite and at least 0 (got {minutes})"
        );
        self.phase = Some((f64::from(minutes) * 60_000.0).round() as u64);
        self
    }

    /// Its grid phase in world minutes, when the component gave one.
    #[must_use]
    pub fn phase_minutes(&self) -> Option<f64> {
        self.phase.map(|ms| ms as f64 / 60_000.0)
    }

    /// Whether the pass has started it.
    #[must_use]
    pub fn started(&self) -> bool {
        self.started
    }

    /// The state as a population row keeps it (redo 8.9's second part,
    /// §2.8): as a save holds it, its space left to the membership that
    /// finds it again at its promotion, and no kept spans, which a space
    /// alone holds.
    pub(crate) fn row_form(&self) -> SimState {
        SimState {
            space: None,
            outdoors: false,
            kept: Vec::new(),
            ..self.clone()
        }
    }

    /// The world time of its next event, in world milliseconds; `None` for
    /// none ahead.
    #[must_use]
    pub fn next_event(&self) -> Option<u64> {
        (self.next != NEVER).then_some(self.next)
    }

    /// The world time of its pending change, when the set's code marked one
    /// the pass has not processed.
    #[must_use]
    pub fn pending(&self) -> Option<u64> {
        self.pending
    }

    /// The earliest world time it is due at: its pending change or its next
    /// event, its start for a holder not started; `None` for nothing ahead.
    #[must_use]
    pub fn due(&self) -> Option<u64> {
        if !self.started {
            return Some(0);
        }
        let due = self
            .pending
            .map_or(self.next, |pending| pending.min(self.next));
        (due != NEVER).then_some(due)
    }

    /// The seed its keyed draws read.
    #[must_use]
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Its keyed draws so far.
    #[must_use]
    pub fn draws(&self) -> u64 {
        self.draws
    }

    /// The names of the stats it simulates, by ID.
    pub fn stats(&self) -> impl Iterator<Item = &str> {
        self.spans.iter().map(|held| &*held.name)
    }

    /// `stat`'s value at world time `at`, by its closed form, when it
    /// simulates the stat: exact between its events, and what a probe reads
    /// of a holder the pass has not processed to `at`.
    #[must_use]
    pub fn value(&self, stat: &str, at: u64) -> Option<f64> {
        self.span_of(StatId::of(stat))
            .map(|span| span.value_at(at.max(span.t0)))
    }

    /// The intensity of its sim status instance numbered `serial` at world
    /// time `at`, by its closed form.
    #[must_use]
    pub fn status_value(&self, serial: u64, at: u64) -> Option<f64> {
        self.status_of(serial)
            .map(|status| status.span.value_at(at.max(status.span.t0)))
    }

    /// The levels its sim status instance numbered `serial` drew for its
    /// bands, as (band, level).
    pub fn drawn(&self, serial: u64) -> impl Iterator<Item = (u32, f64)> + '_ {
        self.status_of(serial)
            .into_iter()
            .flat_map(|status| status.drawn.iter().copied())
    }

    /// Each sim status span's serial, value bits and anchor, for a
    /// comparison that must hold bit for bit.
    pub fn status_bits(&self) -> impl Iterator<Item = (u64, u64, u64)> + '_ {
        self.statuses
            .iter()
            .map(|status| (status.serial, status.span.x0.to_bits(), status.span.t0))
    }

    /// The span of the sim status instance numbered `serial`.
    pub(crate) fn status_of(&self, serial: u64) -> Option<&StatusSpan> {
        self.statuses
            .binary_search_by_key(&serial, |status| status.serial)
            .ok()
            .map(|at| &self.statuses[at])
    }

    /// The span of the sim status instance numbered `serial`, to change.
    pub(crate) fn status_mut(&mut self, serial: u64) -> Option<&mut StatusSpan> {
        self.statuses
            .binary_search_by_key(&serial, |status| status.serial)
            .ok()
            .map(|at| &mut self.statuses[at])
    }

    /// Whether it holds band `band` of `stat`.
    #[must_use]
    pub fn holds_band(&self, stat: &str, band: usize) -> bool {
        band < 8 && self.band_mask(StatId::of(stat)) & (1 << band) != 0
    }

    /// The held bands of the stat whose ID is `id`, a bit by band.
    pub(crate) fn band_mask(&self, id: StatId) -> u8 {
        self.bands
            .binary_search_by_key(&id, |&(held, _)| held)
            .map_or(0, |at| self.bands[at].1)
    }

    /// Sets the held bands of the stat whose ID is `id`.
    pub(crate) fn set_band_mask(&mut self, id: StatId, mask: u8) {
        match self.bands.binary_search_by_key(&id, |&(held, _)| held) {
            Ok(at) if mask == 0 => {
                self.bands.remove(at);
            }
            Ok(at) => self.bands[at].1 = mask,
            Err(_) if mask == 0 => {}
            Err(at) => self.bands.insert(at, (id, mask)),
        }
    }

    /// The span of the stat whose ID is `id`.
    pub(crate) fn span_of(&self, id: StatId) -> Option<&Span> {
        self.spans
            .iter()
            .find(|held| held.id == id)
            .map(|held| &held.span)
    }

    /// Each span's value and anchor bits, for a comparison that must hold
    /// bit for bit.
    pub fn span_bits(&self) -> impl Iterator<Item = (&str, u64, u64)> {
        self.spans
            .iter()
            .map(|held| (&*held.name, held.span.x0.to_bits(), held.span.t0))
    }
}

/// An `f64` as a save writes it: the shortest text that reads back to the
/// same bits, as a string, since a JSON number's parse may round in its
/// last bit; a number reads too.
pub(crate) mod exact {
    use serde::{Deserialize, Deserializer, Serializer};

    /// A number or its text.
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Written {
        Text(String),
        Number(f64),
    }

    #[allow(clippy::trivially_copy_pass_by_ref)] // serde's `with` passes a reference.
    pub(crate) fn serialize<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&value.to_string())
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
        match Written::deserialize(deserializer)? {
            Written::Text(text) => text.parse::<f64>().map_err(serde::de::Error::custom),
            Written::Number(value) => Ok(value),
        }
    }

    /// An optional `f64`, `null` for none.
    pub(super) mod option {
        use serde::{Deserialize, Deserializer, Serializer};

        #[allow(clippy::ref_option)]
        pub(in super::super) fn serialize<S: Serializer>(
            value: &Option<f64>,
            serializer: S,
        ) -> Result<S::Ok, S::Error> {
            match value {
                Some(value) => serializer.serialize_some(&value.to_string()),
                None => serializer.serialize_none(),
            }
        }

        pub(in super::super) fn deserialize<'de, D: Deserializer<'de>>(
            deserializer: D,
        ) -> Result<Option<f64>, D::Error> {
            #[derive(Deserialize)]
            struct Wrapped(#[serde(with = "super")] f64);
            Ok(Option::<Wrapped>::deserialize(deserializer)?.map(|Wrapped(value)| value))
        }
    }
}

/// A span as a save writes it: its anchor in full precision, its held
/// motion and its clamp, an open bound as `null`.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpanSave {
    stat: String,
    #[serde(with = "exact")]
    x0: f64,
    t0: u64,
    motion: MotionSave,
    #[serde(default, with = "exact::option")]
    min: Option<f64>,
    #[serde(default, with = "exact::option")]
    max: Option<f64>,
}

/// A held motion as a save writes it.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum MotionSave {
    Rate(#[serde(with = "exact")] f64),
    Toward {
        #[serde(with = "exact")]
        target: f64,
        #[serde(with = "exact")]
        up: f64,
        #[serde(with = "exact")]
        down: f64,
    },
    Approach {
        #[serde(with = "exact")]
        target: f64,
        #[serde(with = "exact")]
        k: f64,
    },
}

/// A drawn band level as a save writes it: the band and its level.
#[derive(Serialize, Deserialize)]
struct DrawnSave(u32, #[serde(with = "exact")] f64);

/// A sim status's span as a save writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StatusSave {
    serial: u64,
    #[serde(with = "exact")]
    x0: f64,
    t0: u64,
    #[serde(with = "exact")]
    rate: f64,
    #[serde(with = "exact")]
    max: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    end: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    drawn: Vec<DrawnSave>,
}

/// [`SimState`] as a save writes it: every field, so a load reads no input.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SimStateSave {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    phase: Option<u64>,
    #[serde(default)]
    started: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    spans: Vec<SpanSave>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    statuses: Vec<StatusSave>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    bands: Vec<(String, u8)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    granted: Vec<GrantRow>,
    #[serde(default)]
    next: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pending: Option<u64>,
    #[serde(default)]
    seed: u64,
    #[serde(default)]
    draws: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    kept: Vec<SpanSave>,
    /// In the kit's outdoors, which a reference cannot name.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    outdoors: bool,
}

/// A kept span as a save writes it.
fn kept_save(held: HeldSpan) -> SpanSave {
    let bound = |value: f64| value.is_finite().then_some(value);
    SpanSave {
        stat: held.name.into_string(),
        x0: held.span.x0,
        t0: held.span.t0,
        motion: match held.span.motion {
            Motion::Rate(rate) => MotionSave::Rate(rate),
            Motion::Toward { target, up, down } => MotionSave::Toward { target, up, down },
            Motion::Approach { target, k } => MotionSave::Approach { target, k },
        },
        min: bound(held.span.min),
        max: bound(held.span.max),
    }
}

/// A kept span a save holds, its numbers finite and its bounds ordered.
fn kept_load(span: SpanSave) -> Result<HeldSpan, String> {
    if !crate::foundation::stats::valid_stat(&span.stat) {
        return Err(format!("kept: `{}` is not a stat name", span.stat));
    }
    let motion = match span.motion {
        MotionSave::Rate(rate) => Motion::Rate(rate),
        MotionSave::Toward { target, up, down } => Motion::Toward { target, up, down },
        MotionSave::Approach { target, k } => Motion::Approach { target, k },
    };
    let numbers = match motion {
        Motion::Rate(rate) => [rate, 0.0, 0.0],
        Motion::Toward { target, up, down } => [target, up, down],
        Motion::Approach { target, k } => [target, k, 0.0],
    };
    let (min, max) = (
        span.min.unwrap_or(f64::NEG_INFINITY),
        span.max.unwrap_or(f64::INFINITY),
    );
    if !span.x0.is_finite() || numbers.iter().any(|n| !n.is_finite()) || min > max {
        return Err(format!("kept: `{}` holds a number out of order", span.stat));
    }
    Ok(HeldSpan {
        id: StatId::of(&span.stat),
        name: span.stat.into_boxed_str(),
        span: Span {
            x0: span.x0,
            t0: span.t0,
            motion,
            min,
            max,
        },
    })
}

impl From<SimState> for SimStateSave {
    fn from(state: SimState) -> Self {
        let bound = |value: f64| value.is_finite().then_some(value);
        let bands = state
            .bands
            .iter()
            .filter_map(|&(id, mask)| {
                state
                    .spans
                    .iter()
                    .find(|held| held.id == id)
                    .map(|held| (held.name.to_string(), mask))
            })
            .collect();
        Self {
            bands,
            granted: state.granted,
            phase: state.phase,
            started: state.started,
            spans: state
                .spans
                .into_iter()
                .map(|held| SpanSave {
                    stat: held.name.into_string(),
                    x0: held.span.x0,
                    t0: held.span.t0,
                    motion: match held.span.motion {
                        Motion::Rate(rate) => MotionSave::Rate(rate),
                        Motion::Toward { target, up, down } => {
                            MotionSave::Toward { target, up, down }
                        }
                        Motion::Approach { target, k } => MotionSave::Approach { target, k },
                    },
                    min: bound(held.span.min),
                    max: bound(held.span.max),
                })
                .collect(),
            statuses: state
                .statuses
                .into_iter()
                .map(|status| StatusSave {
                    serial: status.serial,
                    x0: status.span.x0,
                    t0: status.span.t0,
                    rate: match status.span.motion {
                        Motion::Rate(rate) => rate,
                        _ => 0.0,
                    },
                    max: status.span.max,
                    end: (status.end != NEVER).then_some(status.end),
                    drawn: status
                        .drawn
                        .into_iter()
                        .map(|(band, level)| DrawnSave(band, level))
                        .collect(),
                })
                .collect(),
            next: (state.next != NEVER).then_some(state.next),
            pending: state.pending,
            seed: state.seed,
            draws: state.draws,
            kept: state.kept.into_iter().map(kept_save).collect(),
            outdoors: state.outdoors,
        }
    }
}

impl TryFrom<SimStateSave> for SimState {
    type Error = String;

    fn try_from(save: SimStateSave) -> Result<Self, Self::Error> {
        let mut spans: Vec<HeldSpan> = Vec::with_capacity(save.spans.len());
        for span in save.spans {
            if !crate::foundation::stats::valid_stat(&span.stat) {
                return Err(format!(
                    "spans: `{}` is not a stat name (`[a-z][a-z0-9_]*`)",
                    span.stat
                ));
            }
            let motion = match span.motion {
                MotionSave::Rate(rate) => Motion::Rate(rate),
                MotionSave::Toward { target, up, down } => Motion::Toward { target, up, down },
                MotionSave::Approach { target, k } => Motion::Approach { target, k },
            };
            let numbers = match motion {
                Motion::Rate(rate) => [rate, 0.0, 0.0],
                Motion::Toward { target, up, down } => [target, up, down],
                Motion::Approach { target, k } => [target, k, 0.0],
            };
            if !span.x0.is_finite() || numbers.iter().any(|n| !n.is_finite()) {
                return Err(format!(
                    "spans: `{}` holds a number that is not finite",
                    span.stat
                ));
            }
            let (min, max) = (
                span.min.unwrap_or(f64::NEG_INFINITY),
                span.max.unwrap_or(f64::INFINITY),
            );
            if min > max {
                return Err(format!("spans: `{}`'s bounds are not ordered", span.stat));
            }
            let id = StatId::of(&span.stat);
            if spans.iter().any(|held| held.id == id) {
                return Err(format!("spans: `{}` comes twice", span.stat));
            }
            spans.push(HeldSpan {
                id,
                name: span.stat.into_boxed_str(),
                span: Span {
                    x0: span.x0,
                    t0: span.t0,
                    motion,
                    min,
                    max,
                },
            });
        }
        spans.sort_by_key(|held| held.id);
        let mut statuses: Vec<StatusSpan> = Vec::with_capacity(save.statuses.len());
        for status in save.statuses {
            let numbers = [status.x0, status.rate, status.max];
            if numbers.iter().any(|n| !n.is_finite()) || status.max <= 0.0 {
                return Err(format!(
                    "statuses: instance {} holds a number that is not finite, or no max",
                    status.serial
                ));
            }
            if status
                .drawn
                .iter()
                .any(|DrawnSave(_, level)| !level.is_finite())
            {
                return Err(format!(
                    "statuses: instance {} drew a level that is not finite",
                    status.serial
                ));
            }
            statuses.push(StatusSpan {
                serial: status.serial,
                span: Span {
                    x0: status.x0,
                    t0: status.t0,
                    motion: Motion::Rate(status.rate),
                    min: 0.0,
                    max: status.max,
                },
                end: status.end.unwrap_or(NEVER),
                drawn: status
                    .drawn
                    .into_iter()
                    .map(|DrawnSave(band, level)| (band, level))
                    .collect(),
            });
        }
        statuses.sort_by_key(|status| status.serial);
        if statuses
            .windows(2)
            .any(|pair| pair[0].serial == pair[1].serial)
        {
            return Err("statuses: an instance comes twice".to_string());
        }
        let mut bands: Vec<(StatId, u8)> = Vec::with_capacity(save.bands.len());
        for (stat, mask) in save.bands {
            let id = StatId::of(&stat);
            if !spans.iter().any(|held| held.id == id) {
                return Err(format!("bands: `{stat}` has no span"));
            }
            bands.push((id, mask));
        }
        bands.sort_by_key(|&(id, _)| id);
        let mut granted = save.granted;
        granted.sort_by(|a, b| a.tag.cmp(&b.tag));
        Ok(Self {
            phase: save.phase,
            started: save.started,
            spans,
            statuses,
            bands,
            granted,
            next: save.next.unwrap_or(NEVER),
            pending: save.pending,
            seed: save.seed,
            draws: save.draws,
            space: None,
            outdoors: save.outdoors,
            kept: save
                .kept
                .into_iter()
                .map(kept_load)
                .collect::<Result<_, _>>()?,
        })
    }
}

#[cfg(test)]
#[path = "../tests/spans.rs"]
mod tests;
