//! Attack tokens (redo 8.14's second plan, §2.6): `attack_tokens`, a
//! target's pool of strikes by kind, and the behaviour step `attack`. An
//! attacker without a token of its kind presses on one pattern entry and
//! tries a take each step; holding one, it closes on another, and within
//! reach it faces its target, binds its use to it and strikes; struck, it
//! keeps the token through its recovery and its use's burst, then gives it
//! back. A waiter nearer the target than the farthest unstruck holder of
//! its kind by more than the pool's `steal` takes that holder's token.
//! Takes run serially in `behave`'s order, before `steer` maps on the
//! workers; nothing here is saved.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::save;
use tungsten_core::{
    DataRegistry, Entity, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext, World,
};

use super::behaviour::{Behaviour, Progress, Step};
use super::mind::{Choice, Mind, refused};
use super::pattern::{Pattern, PatternEntry, set_pattern};
use crate::TIME_EPSILON;
use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, TOP_DOWN, describe,
    describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::intent::ability::{Abilities, Ability, AbilityTarget, Direction, Used, use_ability};
use crate::intent::action_input::Intent;
use crate::intent::aim::Aim;
use crate::motion::drive::centre_of;
use crate::motion::target::Target;
use crate::present::facing::face_toward;

/// The scene component.
const ATTACK_TOKENS: &str = "attack_tokens";
/// The `attack` step's shape.
pub(crate) const ATTACK_SHAPE: &str = "attack";
/// The restore hook's name.
const RESTORE_HOOK: &str = "kit.attacks";
/// A steal's margin when none is given, px (Q17).
const STEAL: f32 = 48.0;
/// The most kinds a pool names.
const MOST_KINDS: usize = 16;
/// An `attack` step's reach when none is given, px.
const REACH: f32 = 20.0;
/// An `attack` step's recovery when none is given, game seconds.
const RECOVER: f32 = 0.6;
/// How long an `attack` step keeps a token without striking when no hold
/// is given, game seconds (Q18).
const HOLD: f32 = 3.0;
/// The pool's `kinds` form (the describe test's probe value).
const KINDS_FORM: &str = "`{ \"<kind>\": <tokens> }`, each 0 to 255";

/// A target's attack tokens (redo 8.14's second plan, §2.6): how many
/// attackers of each kind may hold one at once, and the margin by which a
/// nearer waiter takes an unstruck holder's. A kind it does not name, or a
/// target without one, limits nothing.
///
/// Scene name `attack_tokens`: `{ "kinds": { "melee": 2, "ranged": 3 },
/// "steal": 48 }`. It is not saved: a load gives it back from its prefab
/// with none held, as it ends the attackers' behaviours.
///
/// ```
/// use tungsten_kit::AttackTokens;
///
/// let tokens = AttackTokens::new().with_kind("melee", 2).with_steal(32.0);
/// assert_eq!((tokens.limit("melee"), tokens.limit("ranged")), (Some(2), None));
/// assert_eq!((tokens.steal(), tokens.held().count()), (32.0, 0));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "AttackTokensDef", into = "AttackTokensDef")]
pub struct AttackTokens {
    /// Each kind and its tokens, by name.
    kinds: Vec<(String, u8)>,
    steal: f32,
    /// The tokens held, in the order taken.
    held: Vec<Token>,
}

/// A token held: its attacker, its kind's index and whether it has struck.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Token {
    attacker: Entity,
    kind: u8,
    struck: bool,
}

impl Default for AttackTokens {
    fn default() -> Self {
        Self::new()
    }
}

impl AttackTokens {
    /// No kinds, so no limit, and a steal of 48 px.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kinds: Vec::new(),
            steal: STEAL,
            held: Vec::new(),
        }
    }

    /// The pool with `count` tokens of `kind`, its count replaced when it
    /// names `kind` already.
    ///
    /// # Panics
    ///
    /// When `kind` is empty or it would name more than 16 kinds.
    #[must_use]
    #[track_caller]
    pub fn with_kind(mut self, kind: impl Into<String>, count: u8) -> Self {
        let kind = kind.into();
        assert!(!kind.is_empty(), "AttackTokens::with_kind: an empty kind");
        match self
            .kinds
            .binary_search_by(|(name, _)| name.as_str().cmp(&kind))
        {
            Ok(at) => self.kinds[at].1 = count,
            Err(at) => {
                assert!(
                    self.kinds.len() < MOST_KINDS,
                    "AttackTokens::with_kind: at most {MOST_KINDS} kinds"
                );
                self.kinds.insert(at, (kind, count));
                // The kinds past `at` moved up one, and their tokens with them.
                for token in &mut self.held {
                    if usize::from(token.kind) >= at {
                        token.kind += 1;
                    }
                }
            }
        }
        self
    }

    /// The pool with a steal of `steal` px.
    ///
    /// # Panics
    ///
    /// When `steal` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_steal(mut self, steal: f32) -> Self {
        assert!(
            steal.is_finite() && steal >= 0.0,
            "AttackTokens::with_steal: steal must be finite and >= 0 (got {steal})"
        );
        self.steal = steal;
        self
    }

    /// The tokens of `kind`; `None` when it does not name `kind`, which it
    /// then does not limit.
    #[must_use]
    pub fn limit(&self, kind: &str) -> Option<u8> {
        self.index_of(kind).map(|at| self.kinds[at].1)
    }

    /// The pixels by which a nearer waiter takes an unstruck holder's
    /// token.
    #[must_use]
    pub fn steal(&self) -> f32 {
        self.steal
    }

    /// The tokens held, in the order taken: each holder, its kind and
    /// whether it has struck.
    pub fn held(&self) -> impl Iterator<Item = (Entity, &str, bool)> + '_ {
        self.held.iter().map(|token| {
            (
                token.attacker,
                self.kinds[usize::from(token.kind)].0.as_str(),
                token.struck,
            )
        })
    }

    fn index_of(&self, kind: &str) -> Option<usize> {
        self.kinds
            .binary_search_by(|(name, _)| name.as_str().cmp(kind))
            .ok()
    }

    /// Whether `attacker` holds a token.
    fn held_by(&self, attacker: Entity) -> bool {
        self.held.iter().any(|token| token.attacker == attacker)
    }

    /// Gives back `attacker`'s token. Whether it held one.
    fn give_back(&mut self, attacker: Entity) -> bool {
        let before = self.held.len();
        self.held.retain(|token| token.attacker != attacker);
        self.held.len() != before
    }
}

/// The pool as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AttackTokensDef {
    #[serde(default)]
    kinds: BTreeMap<String, u8>,
    #[serde(default = "default_steal")]
    steal: f32,
}

fn default_steal() -> f32 {
    STEAL
}

impl TryFrom<AttackTokensDef> for AttackTokens {
    type Error = String;

    fn try_from(def: AttackTokensDef) -> Result<Self, Self::Error> {
        if def.kinds.len() > MOST_KINDS {
            return Err(format!(
                "kinds: {} kinds, at most {MOST_KINDS}",
                def.kinds.len()
            ));
        }
        if def.kinds.contains_key("") {
            return Err("kinds: a kind's name is empty".into());
        }
        if !def.steal.is_finite() || def.steal < 0.0 {
            return Err(format!(
                "steal: must be finite and at least 0 (got {})",
                def.steal
            ));
        }
        Ok(Self {
            kinds: def.kinds.into_iter().collect(),
            steal: def.steal,
            held: Vec::new(),
        })
    }
}

impl From<AttackTokens> for AttackTokensDef {
    fn from(tokens: AttackTokens) -> Self {
        Self {
            kinds: tokens.kinds.into_iter().collect(),
            steal: tokens.steal,
        }
    }
}

impl Inspectable for AttackTokens {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let kinds: Vec<String> = self
            .kinds
            .iter()
            .enumerate()
            .map(|(at, (kind, count))| {
                let of = self
                    .held
                    .iter()
                    .filter(|token| usize::from(token.kind) == at);
                let struck = of.clone().filter(|token| token.struck).count();
                format!("{kind} {}/{count} ({struck} struck)", of.count())
            })
            .collect();
        vec![
            (
                "held",
                if kinds.is_empty() {
                    "no limit".into()
                } else {
                    kinds.join(", ")
                },
            ),
            ("steal", format!("{:.1}", self.steal)),
        ]
    }
}

/// An `attack` step (redo 8.14's second plan, §2.6), at its behaviour's
/// object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "AttackFields", into = "AttackFields")]
pub(crate) struct Attack {
    /// The holder's ability used within reach.
    pub(crate) ability: String,
    /// The token kind taken.
    pub(crate) kind: String,
    /// Pixels between centres within which it uses its ability.
    pub(crate) reach: f32,
    /// The `patterns` entry it presses on without a token.
    pub(crate) pressure: String,
    /// The `patterns` entry it closes on with one.
    pub(crate) close: String,
    /// Game seconds a strike keeps its token.
    pub(crate) recover: f32,
    /// Game seconds a token is kept without a strike.
    pub(crate) hold: f32,
}

/// An `attack` step as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AttackFields {
    ability: String,
    kind: String,
    #[serde(default = "default_reach")]
    reach: f32,
    pressure: String,
    close: String,
    #[serde(default = "default_recover")]
    recover: f32,
    #[serde(default = "default_hold")]
    hold: f32,
}

fn default_reach() -> f32 {
    REACH
}

fn default_recover() -> f32 {
    RECOVER
}

fn default_hold() -> f32 {
    HOLD
}

impl TryFrom<AttackFields> for Attack {
    type Error = String;

    fn try_from(fields: AttackFields) -> Result<Self, Self::Error> {
        for (field, name) in [
            ("ability", &fields.ability),
            ("kind", &fields.kind),
            ("pressure", &fields.pressure),
            ("close", &fields.close),
        ] {
            if name.is_empty() {
                return Err(format!("{field}: an empty name"));
            }
        }
        for (field, value, least) in [
            ("reach", fields.reach, false),
            ("recover", fields.recover, true),
            ("hold", fields.hold, false),
        ] {
            let fits = value.is_finite() && if least { value >= 0.0 } else { value > 0.0 };
            if !fits {
                let bound = if least { "at least 0" } else { "above 0" };
                return Err(format!("{field}: must be finite and {bound} (got {value})"));
            }
        }
        Ok(Self {
            ability: fields.ability,
            kind: fields.kind,
            reach: fields.reach,
            pressure: fields.pressure,
            close: fields.close,
            recover: fields.recover,
            hold: fields.hold,
        })
    }
}

impl From<Attack> for AttackFields {
    fn from(attack: Attack) -> Self {
        Self {
            ability: attack.ability,
            kind: attack.kind,
            reach: attack.reach,
            pressure: attack.pressure,
            close: attack.close,
            recover: attack.recover,
            hold: attack.hold,
        }
    }
}

/// The `attack` step's load check, its entries at `field`: `pressure` and
/// `close` name `patterns` entries, and `ability` an `abilities` entry
/// whose use goes where its holder aims: target `aim` or `self` with
/// direction `aim` (`nearest` and `random` pick their own target,
/// `movement` and `away` turn from the aim).
pub(crate) fn check_attack(
    world: &World,
    field: &str,
    attack: &Attack,
) -> Result<(), MissingAsset> {
    let data = world.get_resource::<DataRegistry>();
    for (name, entry) in [("pressure", &attack.pressure), ("close", &attack.close)] {
        if data.is_none_or(|data| data.get::<PatternEntry>(entry).is_none()) {
            return Err(MissingAsset::new(
                format!("{field}.{name}"),
                "patterns entry",
                entry.as_str(),
            ));
        }
    }
    let Some(ability) = data.and_then(|data| data.get::<Ability>(&attack.ability)) else {
        return Err(MissingAsset::new(
            format!("{field}.ability"),
            "abilities entry",
            attack.ability.as_str(),
        ));
    };
    let bound = matches!(ability.target(), AbilityTarget::Itself | AbilityTarget::Aim)
        && ability.direction() == Direction::Aim;
    if bound {
        Ok(())
    } else {
        Err(MissingAsset::new(
            format!("{field}.ability"),
            "abilities entry used where its holder aims (target `aim` or `self`, direction `aim`)",
            attack.ability.as_str(),
        ))
    }
}

/// Where an attacker's step stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// No token: it presses on `pressure` and tries a take each step.
    Waiting,
    /// A token, or no limit: it closes on `close` and strikes within reach.
    Closing,
    /// Struck: it keeps its token through `recover` and its use's burst.
    Struck,
}

/// One attacker's running `attack` step.
#[derive(Debug, Clone)]
struct Running {
    attacker: Entity,
    target: Entity,
    attack: Arc<Attack>,
    /// Its pattern entry before the step, put back at its end.
    entry: String,
    phase: Phase,
    /// Game seconds in its phase.
    since: f32,
    /// It holds a token of its target's pool.
    token: bool,
    /// The run it belongs to: its behaviour, its step and its choice, so a
    /// run started over it without an end finds it stale.
    behaviour: String,
    step: usize,
    choice: Choice,
}

/// The running `attack` steps, by attacker slot, and the holders warned of
/// a refusal. A gone attacker's record stays until its slot's next entity
/// begins a step, so there are no more of them than slots. Not saved: a
/// restore ends every step.
#[derive(Debug, Default)]
pub(crate) struct Attacks {
    running: BTreeMap<u32, Running>,
    warned: Vec<Entity>,
}

impl Attacks {
    /// `attacker`'s record.
    fn of(&self, attacker: Entity) -> Option<&Running> {
        self.running
            .get(&attacker.id())
            .filter(|run| run.attacker == attacker)
    }

    fn of_mut(&mut self, attacker: Entity) -> Option<&mut Running> {
        self.running
            .get_mut(&attacker.id())
            .filter(|run| run.attacker == attacker)
    }

    /// `attacker`'s record, taken out.
    fn remove(&mut self, attacker: Entity) -> Option<Running> {
        self.of(attacker)?;
        self.running.remove(&attacker.id())
    }

    /// Whether `attacker` runs a step on `target` holding its token.
    fn holds(&self, attacker: Entity, target: Entity) -> bool {
        self.of(attacker)
            .is_some_and(|run| run.target == target && run.token)
    }
}

/// Registers [`Attacks`] and its restore hook: what the `behaviours` kind's
/// registration calls, so the step runs under [`MindPlugin`](crate::MindPlugin)
/// alone.
pub(crate) fn register_attacks(world: &mut World) {
    if !world.has_resource::<Attacks>() {
        world.insert_resource(Attacks::default());
    }
    save::on_restore(world, RESTORE_HOOK, restore_attacks);
}

/// The restore hook: each running step ended as its run is, its token
/// given back, its entry put back and its burst dropped; every pool
/// emptied.
fn restore_attacks(world: &mut World) {
    let running = world
        .get_resource_mut::<Attacks>()
        .map(|attacks| {
            attacks.warned.clear();
            std::mem::take(&mut attacks.running)
        })
        .unwrap_or_default();
    for run in running.values() {
        unwind(world, run);
    }
    if world.has_any::<AttackTokens>() {
        for tokens in world.query_mut::<&mut AttackTokens>() {
            tokens.held.clear();
        }
    }
}

/// Ends `attacker`'s running `attack` step, when it runs one: its token
/// given back, its pattern entry put back and a burst of its ability in
/// flight dropped. What a behaviour's end calls, whatever ends it.
pub(crate) fn finish(world: &mut World, attacker: Entity) {
    let run = world
        .get_resource_mut::<Attacks>()
        .and_then(|attacks| attacks.remove(attacker));
    if let Some(run) = run {
        unwind(world, &run);
    }
}

/// Ends `attacker`'s running step when its run moved on without an end: a
/// choice started over it.
pub(crate) fn settle(world: &mut World, attacker: Entity) {
    let stale = world
        .get_resource::<Attacks>()
        .and_then(|attacks| attacks.of(attacker))
        .is_some_and(|run| {
            world.get::<Mind>(attacker).is_none_or(|mind| {
                mind.run.choice != Some(run.choice)
                    || mind.run.step != run.step
                    || mind.run.behaviour.as_deref() != Some(run.behaviour.as_str())
            })
        });
    if stale {
        finish(world, attacker);
    }
}

/// A finished step's cleanup.
fn unwind(world: &mut World, run: &Running) {
    if let Some(tokens) = world.get_mut::<AttackTokens>(run.target) {
        tokens.give_back(run.attacker);
    }
    set_pattern(world, run.attacker, &run.entry);
    if let Some(state) = world
        .get_mut::<Abilities>(run.attacker)
        .and_then(|abilities| abilities.weapon_state_mut(&run.attack.ability))
    {
        state.burst = None;
    }
}

/// Why `attacker` cannot attack: no pattern to press and close on, neither
/// an intent nor an aim to bind its use, or an aim on another target than
/// its object.
fn refusal(world: &World, attacker: Entity) -> Option<&'static str> {
    if !world.has::<Pattern>(attacker) {
        return Some("no pattern");
    }
    match world.get::<Aim>(attacker) {
        Some(aim) if aim.target() != Some(&Target::object()) => Some("aim on another target"),
        None if !world.has::<Intent>(attacker) => Some("neither intent nor aim"),
        Some(_) | None => None,
    }
}

/// Logs `attacker`'s refusal once; the gone warned dropped at each new one.
fn warn_once(world: &mut World, attacker: Entity, why: &'static str) {
    if !world.has_resource::<Attacks>() {
        world.insert_resource(Attacks::default());
    }
    let warned = &world.resource::<Attacks>().warned;
    if warned.contains(&attacker) {
        return;
    }
    let kept: Vec<Entity> = warned
        .iter()
        .copied()
        .filter(|&warned| world.is_alive(warned))
        .chain(std::iter::once(attacker))
        .collect();
    world.resource_mut::<Attacks>().warned = kept;
    log::warn!("{attacker:?}: its `attack` step fails: {why}");
}

/// The current step's `attack`, with its behaviour's name and its index.
fn step_of(world: &World, attacker: Entity) -> Option<(Attack, String, usize)> {
    let mind = world.get::<Mind>(attacker)?;
    let name = mind.run.behaviour.as_deref()?;
    let behaviour = world
        .get_resource::<DataRegistry>()?
        .get::<Behaviour>(name)?;
    match behaviour.steps.get(mind.run.step)? {
        Step::Attack(attack) => Some((attack.clone(), name.to_owned(), mind.run.step)),
        _ => None,
    }
}

/// One pass of `attacker`'s `attack` step at `choice`'s object: its
/// refusals, its start, then its phase (§2.6).
pub(crate) fn attack(
    world: &mut World,
    attacker: Entity,
    choice: Option<Choice>,
    dt: f32,
) -> Progress {
    let Some(choice) = choice else {
        return Progress::Failed("no object");
    };
    if let Some(why) = refusal(world, attacker) {
        warn_once(world, attacker, why);
        return Progress::Failed(why);
    }
    if !world.has_resource::<Attacks>() {
        world.insert_resource(Attacks::default());
    }
    if let Some(run) = world.resource_mut::<Attacks>().of_mut(attacker) {
        run.since += dt;
    } else {
        let Some((attack, behaviour, step)) = step_of(world, attacker) else {
            return Progress::Failed("no attack");
        };
        let entry = world
            .get::<Pattern>(attacker)
            .map(|pattern| pattern.entry().to_owned())
            .unwrap_or_default();
        // A gone attacker's record in the slot is replaced.
        let running = Running {
            attacker,
            target: choice.object,
            attack: Arc::new(attack),
            entry,
            phase: Phase::Waiting,
            since: 0.0,
            token: false,
            behaviour,
            step,
            choice,
        };
        world
            .resource_mut::<Attacks>()
            .running
            .insert(attacker.id(), running);
    }
    advance(world, attacker)
}

/// The phase's work this pass, as many phases as change at once.
fn advance(world: &mut World, attacker: Entity) -> Progress {
    let Some(run) = world.resource::<Attacks>().of(attacker) else {
        return Progress::Failed("no attack");
    };
    let (target, mut phase, mut since, mut token, attack) = (
        run.target,
        run.phase,
        run.since,
        run.token,
        Arc::clone(&run.attack),
    );
    // A token its pool no longer lists (freed while its holder was held or
    // refused, or the pool replaced): a closer waits again, a striker
    // recovers without it.
    if token
        && !world
            .get::<AttackTokens>(target)
            .is_some_and(|tokens| tokens.held_by(attacker))
    {
        token = false;
        if phase == Phase::Closing {
            (phase, since) = (Phase::Waiting, 0.0);
        }
    }
    let (Some(from), Some(to)) = (centre_of(world, attacker), centre_of(world, target)) else {
        return Progress::Failed("no point");
    };
    let distance = from.distance(to);
    let progress = loop {
        match phase {
            Phase::Waiting => {
                let Some(taken) = take(world, attacker, target, &attack, (distance, to)) else {
                    set_pattern(world, attacker, &attack.pressure);
                    break Progress::Waiting;
                };
                (phase, since, token) = (Phase::Closing, 0.0, taken);
            }
            Phase::Closing => {
                set_pattern(world, attacker, &attack.close);
                if token && since >= attack.hold - TIME_EPSILON {
                    if let Some(tokens) = world.get_mut::<AttackTokens>(target) {
                        tokens.give_back(attacker);
                    }
                    (phase, since, token) = (Phase::Waiting, 0.0, false);
                    set_pattern(world, attacker, &attack.pressure);
                    break Progress::Waiting;
                }
                if distance > attack.reach {
                    break Progress::Waiting;
                }
                face_toward(world, attacker, to);
                if !bind(world, attacker, target, from, to)
                    || use_ability(world, attacker, &attack.ability) != Used::Used
                {
                    break Progress::Waiting;
                }
                (phase, since) = (Phase::Struck, 0.0);
                if token
                    && let Some(tokens) = world.get_mut::<AttackTokens>(target)
                    && let Some(held) = tokens
                        .held
                        .iter_mut()
                        .find(|held| held.attacker == attacker)
                {
                    held.struck = true;
                }
            }
            Phase::Struck => {
                face_toward(world, attacker, to);
                if !world.has::<Aim>(attacker) {
                    bind(world, attacker, target, from, to);
                }
                let bursting = world
                    .get::<Abilities>(attacker)
                    .and_then(|abilities| abilities.weapon_state(&attack.ability))
                    .is_some_and(|state| state.burst.is_some());
                if since >= attack.recover - TIME_EPSILON && !bursting {
                    finish(world, attacker);
                    return Progress::Done;
                }
                break Progress::Waiting;
            }
        }
    };
    if let Some(run) = world.resource_mut::<Attacks>().of_mut(attacker) {
        (run.phase, run.since, run.token) = (phase, since, token);
    }
    progress
}

/// Binds `attacker`'s use to `target`: with an [`Aim`], whether it
/// resolved to the target at its last aim step; without one, its intent's
/// aim set toward the target.
fn bind(world: &mut World, attacker: Entity, target: Entity, from: Vec2, to: Vec2) -> bool {
    if let Some(aim) = world.get::<Aim>(attacker) {
        return aim.target_entity() == Some(target);
    }
    let toward = (to - from).normalize_or_zero();
    match world.get_mut::<Intent>(attacker) {
        Some(intent) if toward != Vec2::ZERO => {
            intent.set_aim(Some(toward));
            true
        }
        _ => false,
    }
}

/// A take of `attack`'s kind on `target`, at `to`, by `attacker`,
/// `distance` from it: `Some(false)` without a limit (no pool, or none of
/// the kind); `Some(true)` with a free token, or the farthest unstruck
/// holder's of its kind when `attacker` is nearer by more than the pool's
/// `steal`, that holder sent back to waiting; `None` otherwise. A token
/// whose holder is gone or no longer attacks (no step on `target` holding
/// it, no behaviour running, its mind held or refused) is freed first.
fn take(
    world: &mut World,
    attacker: Entity,
    target: Entity,
    attack: &Attack,
    (distance, to): (f32, Vec2),
) -> Option<bool> {
    let Some(tokens) = world.get::<AttackTokens>(target) else {
        return Some(false);
    };
    let Some(kind) = tokens.index_of(&attack.kind) else {
        return Some(false);
    };
    let attacks = world.resource::<Attacks>();
    let stale = |token: &Token| {
        !world.is_alive(token.attacker)
            || !attacks.holds(token.attacker, target)
            || refused(world, token.attacker).is_some()
            || world
                .get::<Mind>(token.attacker)
                .is_none_or(|mind| mind.run.behaviour.is_none() || mind.run.held.is_some())
    };
    if tokens.held.iter().any(stale) {
        let gone: Vec<Entity> = tokens
            .held
            .iter()
            .filter(|token| stale(token))
            .map(|token| token.attacker)
            .collect();
        if let Some(tokens) = world.get_mut::<AttackTokens>(target) {
            tokens.held.retain(|token| !gone.contains(&token.attacker));
        }
    }
    let tokens = world.get::<AttackTokens>(target)?;
    let kind_index = u8::try_from(kind).unwrap_or(u8::MAX);
    let limit = usize::from(tokens.kinds[kind].1);
    let taken = Token {
        attacker,
        kind: kind_index,
        struck: false,
    };
    let of_kind = tokens
        .held
        .iter()
        .filter(|token| token.kind == kind_index)
        .count();
    if of_kind < limit {
        world.get_mut::<AttackTokens>(target)?.held.push(taken);
        return Some(true);
    }
    let mut farthest: Option<(usize, f32)> = None;
    for (at, token) in tokens.held.iter().enumerate() {
        if token.kind != kind_index || token.struck {
            continue;
        }
        let Some(point) = centre_of(world, token.attacker) else {
            continue;
        };
        let away = point.distance(to);
        if farthest.is_none_or(|(_, far)| away > far) {
            farthest = Some((at, away));
        }
    }
    let (at, far) = farthest?;
    if distance + tokens.steal >= far {
        return None;
    }
    let robbed = tokens.held[at].attacker;
    world.get_mut::<AttackTokens>(target)?.held[at] = taken;
    let sent_back = world.resource_mut::<Attacks>().of_mut(robbed).map(|run| {
        (run.phase, run.since, run.token) = (Phase::Waiting, 0.0, false);
        Arc::clone(&run.attack)
    });
    if let Some(sent_back) = sent_back {
        set_pattern(world, robbed, &sent_back.pressure);
    }
    Some(true)
}

/// Registers `attack_tokens` (redo 8.14's second plan, §2.6): a target's
/// attack tokens, which the behaviour step `attack` takes and gives back
/// in [`MindPlugin`](crate::MindPlugin)'s `behave`. It adds no system.
#[derive(Debug, Default, Clone, Copy)]
pub struct TokensPlugin;

impl Plugin for TokensPlugin {
    fn build(&self, _schedule: &mut Schedule, world: &mut World) {
        register_rows::<AttackTokens>(world, "AttackTokens");
        describe_tokens(world);
        world.register_component_with_assets(
            ATTACK_TOKENS,
            |_: &AttackTokens, _: &World| Ok(()),
            |tokens: AttackTokens, _: &SpawnContext<'_>| (tokens,),
        );
    }
}

/// The component's description.
fn describe_tokens(world: &mut World) {
    describe(
        world,
        ComponentDescription::new(
            ATTACK_TOKENS,
            "A target's attack tokens: how many attackers of each kind may hold one at once, an `attack` step taking one before it closes and giving it back after its strike; a kind it does not name limits nothing. Not saved: a load gives it back with none held.",
        )
        .field(
            FieldDescription::new(
                "kinds",
                FieldType::Object(KINDS_FORM),
                "each token kind and how many attackers of it may hold one at once; at most 16 kinds",
            )
            .default("{}"),
        )
        .field(
            FieldDescription::new(
                "steal",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "the pixels by which a waiter nearer the target than the farthest unstruck holder of its kind takes that holder's token",
            )
            .default("48.0"),
        )
        .genre(TOP_DOWN)
        .genre(ARPG)
        .sample(r#"{ "kinds": { "melee": 2, "ranged": 3 }, "steal": 48 }"#)
        .roundtrip(round_trip::<AttackTokens>),
    );
}

/// The `attack` step's shape, described once with the behaviours'.
pub(crate) fn describe_attack(world: &mut World) {
    let positive = || FieldType::F32 {
        min: Bound::Exclusive(0.0),
        max: Bound::Open,
    };
    describe_shape(
        world,
        ComponentDescription::new(
            ATTACK_SHAPE,
            "An attack on the behaviour's object: without a token of `kind` the holder presses on `pressure`, taking a free one or an unstruck farther holder's by the object's `steal`; holding one it closes on `close`, and within `reach` faces the object, aims at it and uses `ability`; struck, it keeps the token `recover` seconds and until the use's burst has run. A token kept `hold` seconds without a strike goes back. Its pattern entry before the step comes back at its end; it fails without a `pattern`, without an intent or an aim, or with an aim on another target than `object`.",
        )
        .field(FieldDescription::new(
            "ability",
            FieldType::Text,
            "the `abilities` ID of the holder's ability used within reach: its target `aim` or `self`, its direction `aim`",
        ))
        .field(FieldDescription::new(
            "kind",
            FieldType::Text,
            "the kind of token it takes from its object's `attack_tokens`",
        ))
        .field(
            FieldDescription::new(
                "reach",
                positive(),
                "the pixels between centres within which it uses its ability",
            )
            .default("20.0"),
        )
        .field(FieldDescription::new(
            "pressure",
            FieldType::Text,
            "the `patterns` ID it presses on without a token",
        ))
        .field(FieldDescription::new(
            "close",
            FieldType::Text,
            "the `patterns` ID it closes on with a token",
        ))
        .field(
            FieldDescription::new(
                "recover",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "game seconds a strike keeps its token, and until its use's burst has run",
            )
            .default("0.6"),
        )
        .field(
            FieldDescription::new(
                "hold",
                positive(),
                "game seconds a token is kept without a strike before it goes back",
            )
            .default("3.0"),
        )
        .sample(r#"{ "ability": "bite", "kind": "melee", "reach": 20, "pressure": "menace", "close": "lunge", "recover": 0.6, "hold": 3 }"#)
        .roundtrip(round_trip::<Attack>),
    );
}

#[cfg(test)]
#[path = "../tests/tokens.rs"]
mod tests;
