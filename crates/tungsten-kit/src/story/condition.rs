//! Conditions (redo 8.1): a closed vocabulary that data writes where an
//! item holds only when the World says so: an interactable's `when`, a
//! dialogue line's, a choice's, a quest objective's and a cue rule's.

use serde::{Deserialize, Serialize};
use tungsten_core::{Entity, MissingAsset, World};

use crate::ai::relations::{OPINION_LIMIT, STANCE_NAMES, Stance, Stances, opinion, stance};
use crate::foundation::describe::{
    ComponentDescription, FieldDescription, FieldType, describe_shape, round_trip,
};
use crate::foundation::stats::{StatId, Stats, check_stat, valid_stat};
use crate::foundation::tags::{TagFilter, Tags, check_declared, valid_tag};
use crate::items::inventory::{check_base_ref, count_of};
use crate::react::counters::{Counters, Flags};
use crate::react::cues::Target;
use crate::sim::SimClock;
use crate::sim::pass::space_value;
use crate::sim::spaces::{Space, space_of};
use crate::sim::weather::{is_world_stat, world_stat};
use crate::story::quests::{QuestStatus, check_quest_ref, quests_of};

/// How deep conditions nest, the outermost counting as one.
pub(crate) const MAX_DEPTH: usize = 8;
/// How many conditions an `all` or `any` lists.
pub(crate) const MAX_LIST: usize = 32;

/// A test of the World that data writes as one object with one key, from a
/// closed set of forms, with no expressions:
///
/// | Form | Data | Holds when |
/// | --- | --- | --- |
/// | flag | `{ "flag": "nets_torn" }`, or `{ "flag": { "name": .., "target": "game" } }` | the target's [`Flags`] has it |
/// | counter | `{ "counter": { "name": "trust", "min": 3, "max": 9 } }`, one or both bounds, inclusive | the target's count, 0 when it holds none, lies in them |
/// | stat | `{ "stat": { "name": "vigour", "min": 20 } }`, none, one or both | the target has the stat and its [`Stats::get`] lies in them |
/// | tags | `{ "tags": { "all": [..], "any": [..], "none": [..] } }` | the target's [`Tags`] pass the filter |
/// | all, any | `{ "all": [..] }`, `{ "any": [..] }`, each at least one | every one, at least one |
/// | not | `{ "not": { .. } }` | the inner fails |
/// | quest | `{ "quest": { "id": "lamplight", "is": "active", "stage": "light" } }` | the target's quest is new (not taken), active (at `stage` when given), done or failed |
/// | item | `{ "item": { "id": "net", "min": 3, "max": 9 } }`, none, one or both, inclusive | the target holds that many of the base, bag and worn; with neither bound, at least 1 |
/// | stance | `{ "stance": { "is": "hostile", "from": "self" } }`, `is` a name or a list | the `from` side's [`stance`](crate::stance) toward the other side is one of `is`; false without both |
/// | opinion | `{ "opinion": { "min": 20, "max": 60, "from": "self" } }`, one or both bounds, inclusive, -100 to 100 | the `from` side's [`opinion`](crate::opinion) of the other side, 0 when it holds none, lies in them; false without both |
/// | phase | `{ "phase": "night" }`, or `{ "phase": ["dusk", "night"] }` | the phase of the day the calendar in use is in now is one of them |
/// | day | `{ "day": { "min": 3, "max": 9 } }`, one or both bounds, inclusive, from 0 | the clock's day, counted from 0 at world time 0 as [`PhaseBegan`](crate::sim::PhaseBegan) counts it, lies in them |
/// | hour | `{ "hour": { "min": 22, "max": 5 } }`, one or both bounds, inclusive, from 0 | the clock's hour of the day, minutes its fraction, lies in them; a `min` above its `max` wraps past midnight: from `min` on, or up to `max` |
/// | world | `{ "world": { "stat": "temperature", "min": -5 } }`, none, one or both, inclusive | the world gives its stats and this one, as [`world_stat`](crate::sim::world_stat) reads it now, lies in them |
/// | space | `{ "space": { "stat": "corruption", "min": 0.4, "target": "self" } }`, or `"tag": "space.district"` in place of the target; none, one or both bounds, inclusive | the space the target is in has the stat and its value now, by its span and not its `Stats`' last event, lies in them; with `tag`, one of the spaces carrying the tag does |
///
/// Each form but the lists, `stance`, `opinion` and the clock's and the
/// world's takes a `target`: `self` (the default), `other` or `game`, the
/// words of the cue actions beside it; `game` reads the World's own
/// counters and flags, so a `stat`, `tags`, `item` or `space` form refuses
/// it. A `stance` or `opinion` form reads both sides, `from` the one whose
/// stance or opinion it reads, `self` (the default) or `other`.
/// A target that is absent or dead holds no form, so a `not` of it holds.
/// The `phase`, `day`, `hour`, `world` and `space` forms read the
/// [`SimClock`]'s now: each holds none without the clock or before its
/// first step, a `phase` under a calendar with no phase so named, a
/// `world` where the calendar gives no world, and a `space` for a target
/// in no space. A `space` form takes a `target` or a `tag`, never both; a
/// target no space holds is in the outdoors, a space with stats of its own
/// and none of the world's, which the `world` form reads.
/// A storyteller's check tests its events at the check's own time
/// ([`holds_at`](Condition::holds_at)), live, in a catch-up and inside a
/// [`skip`](crate::sim::skip) alike.
/// Conditions nest at most 8 deep and a list holds at most 32, refused at
/// parse past either. The load checks a `stat` or `space` form's stat and
/// a `tags` form's tags and a `space` form's tag are declared, and a
/// `world` form's stat is one the world gives; flag and counter names stay
/// undeclared, as the cue actions' are, and a phase name is checked
/// against no calendar, since a run chooses its calendar.
///
/// # Examples
///
/// ```
/// use tungsten_core::World;
/// use tungsten_kit::{Condition, Counters, Flags};
///
/// let when: Condition = serde_json::from_str(
///     r#"{ "all": [{ "flag": "lamp.promised" }, { "not": { "counter": { "name": "trust", "max": 2 } } }] }"#,
/// )
/// .unwrap();
/// let mut world = World::new();
/// let keeper = world.spawn_with((Flags::new().with("lamp.promised"), Counters::new().with("trust", 3)));
/// assert!(when.holds(&world, Some(keeper), None));
/// world.get_mut::<Counters>(keeper).unwrap().set("trust", 1);
/// assert!(!when.holds(&world, Some(keeper), None));
/// assert!(!when.holds(&world, None, None), "no subject holds no form");
/// assert_eq!(when, Condition::all([
///     Condition::flag("lamp.promised"),
///     Condition::not(Condition::counter("trust", None, Some(2))),
/// ]));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "ConditionDef", into = "ConditionDef")]
pub struct Condition {
    form: Form,
}

/// What a condition tests.
#[derive(Debug, Clone, PartialEq)]
enum Form {
    Flag {
        name: String,
        target: Target,
    },
    Counter {
        name: String,
        min: Option<i64>,
        max: Option<i64>,
        target: Target,
    },
    Stat {
        name: String,
        min: Option<f32>,
        max: Option<f32>,
        target: Target,
    },
    Tags {
        filter: TagFilter,
        target: Target,
    },
    All(Vec<Condition>),
    Any(Vec<Condition>),
    Not(Box<Condition>),
    /// A quest's status, or its stage while active: boxed, so the form
    /// keeps its size.
    Quest(Box<QuestConditionDef>),
    /// How many of an item base the target holds: boxed, as the quest
    /// form is.
    Item(Box<ItemConditionDef>),
    /// One side's stance toward the other (redo 8.14's second plan): `from`
    /// the subject or the other.
    Stance {
        is: Stances,
        from: Target,
    },
    /// One side's opinion of the other within inclusive bounds (redo
    /// 8.14's second plan): `from` the subject or the other.
    Opinion {
        min: Option<i64>,
        max: Option<i64>,
        from: Target,
    },
    /// The phase of the day the calendar in use is in now is one of these
    /// names (Sexton's grey-box kit).
    Phase(Vec<String>),
    /// The clock's day, from 0 at world time 0, within inclusive bounds.
    Day {
        min: Option<i64>,
        max: Option<i64>,
    },
    /// The clock's hour of the day within inclusive bounds; a `min` above
    /// its `max` wraps past midnight.
    Hour {
        min: Option<f32>,
        max: Option<f32>,
    },
    /// A world stat now within bounds: boxed, as the quest form is.
    World(Box<WorldConditionDef>),
    /// A stat of the target's space, or of a tagged one, now: boxed.
    Space(Box<SpaceConditionDef>),
}

/// The sim clock once it runs: before its first step it has no calendar
/// from the World's data and no time to read.
fn clock_of(world: &World) -> Option<&SimClock> {
    world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
}

/// Whether `value` lies in the inclusive bounds given, compared at the
/// bounds' precision as the stat form's are: a value on a bound holds it.
fn within(value: f64, min: Option<f32>, max: Option<f32>) -> bool {
    let value = value as f32;
    min.is_none_or(|min| value >= min) && max.is_none_or(|max| value <= max)
}

impl Condition {
    fn of(form: Form) -> Self {
        Self { form }
    }

    /// Holds when the subject's [`Flags`] has `name`.
    #[must_use]
    pub fn flag(name: impl Into<String>) -> Self {
        Self::of(Form::Flag {
            name: name.into(),
            target: Target::Subject,
        })
    }

    /// Holds when the subject's count of `name`, 0 when it holds none, lies
    /// in the inclusive bounds given.
    ///
    /// # Panics
    ///
    /// When neither bound is given, or `min` exceeds `max`.
    #[must_use]
    #[track_caller]
    pub fn counter(name: impl Into<String>, min: Option<i64>, max: Option<i64>) -> Self {
        if let Err(error) = counter_bounds(min, max) {
            panic!("Condition::counter: {error}");
        }
        Self::of(Form::Counter {
            name: name.into(),
            min,
            max,
            target: Target::Subject,
        })
    }

    /// Holds when the subject has stat `name` and its value lies in the
    /// inclusive bounds given, if any.
    ///
    /// # Panics
    ///
    /// When a bound is not finite, or `min` exceeds `max`.
    #[must_use]
    #[track_caller]
    pub fn stat(name: impl Into<String>, min: Option<f32>, max: Option<f32>) -> Self {
        if let Err(error) = stat_bounds(min, max) {
            panic!("Condition::stat: {error}");
        }
        Self::of(Form::Stat {
            name: name.into(),
            min,
            max,
            target: Target::Subject,
        })
    }

    /// Holds when the subject holds a count of item base `id`, bag and
    /// worn, in the inclusive bounds given; at least 1 with neither.
    ///
    /// # Panics
    ///
    /// When `min` exceeds `max`.
    #[must_use]
    #[track_caller]
    pub fn item(id: impl Into<String>, min: Option<i64>, max: Option<i64>) -> Self {
        if let (Some(min), Some(max)) = (min, max) {
            assert!(
                min <= max,
                "Condition::item: `min` {min} exceeds `max` {max}"
            );
        }
        Self::of(Form::Item(Box::new(ItemConditionDef {
            id: id.into(),
            min,
            max,
            target: Target::Subject,
        })))
    }

    /// Holds when the subject's [`Tags`] pass `filter`.
    #[must_use]
    pub fn tags(filter: TagFilter) -> Self {
        Self::of(Form::Tags {
            filter,
            target: Target::Subject,
        })
    }

    /// Holds when the subject's [`stance`](crate::stance) toward the other
    /// entity is `is` (redo 8.14's second plan); false without both. A
    /// second call's `is` is added by [`or_stance`](Self::or_stance).
    #[must_use]
    pub fn stance(is: Stance) -> Self {
        Self::of(Form::Stance {
            is: Stances::ANY.with(is),
            from: Target::Subject,
        })
    }

    /// Holds when the subject's [`opinion`](crate::opinion) of the other
    /// entity lies within `min` and `max`, inclusive, either open (redo
    /// 8.14's second plan); false without both.
    ///
    /// # Panics
    ///
    /// With neither bound, a bound past ±100, or `min` above `max`.
    #[must_use]
    #[track_caller]
    pub fn opinion(min: Option<i64>, max: Option<i64>) -> Self {
        if let Err(error) = opinion_bounds(min, max) {
            panic!("Condition::opinion: {error}");
        }
        Self::of(Form::Opinion {
            min,
            max,
            from: Target::Subject,
        })
    }

    /// A `stance` condition that also holds at `is`.
    ///
    /// # Panics
    ///
    /// When it is not a `stance` condition.
    #[must_use]
    #[track_caller]
    pub fn or_stance(mut self, also: Stance) -> Self {
        match &mut self.form {
            Form::Stance { is, .. } => *is = is.with(also),
            form => panic!(
                "Condition::or_stance: a `{}` condition has no stance",
                form.name()
            ),
        }
        self
    }

    /// Holds when every one of `conditions` does.
    ///
    /// # Panics
    ///
    /// When the list is empty or longer than 32, or nests past 8.
    #[must_use]
    #[track_caller]
    pub fn all(conditions: impl IntoIterator<Item = Condition>) -> Self {
        Self::checked(Form::All(conditions.into_iter().collect()), "all")
    }

    /// Holds when at least one of `conditions` does.
    ///
    /// # Panics
    ///
    /// When the list is empty or longer than 32, or nests past 8.
    #[must_use]
    #[track_caller]
    pub fn any(conditions: impl IntoIterator<Item = Condition>) -> Self {
        Self::checked(Form::Any(conditions.into_iter().collect()), "any")
    }

    /// Holds when `condition` fails.
    ///
    /// # Panics
    ///
    /// When it nests past 8.
    #[must_use]
    #[track_caller]
    #[allow(clippy::should_implement_trait)]
    pub fn not(condition: Condition) -> Self {
        Self::checked(Form::Not(Box::new(condition)), "not")
    }

    #[track_caller]
    fn checked(form: Form, method: &str) -> Self {
        let condition = Self::of(form);
        if let Err(error) = condition.check_shape() {
            panic!("Condition::{method}: {error}");
        }
        condition
    }

    /// The condition, reading the event's other entity instead: an
    /// interactable's interactor, a conversation's listener.
    ///
    /// # Panics
    ///
    /// When it is an `all`, `any` or `not`, which take no target.
    #[must_use]
    #[track_caller]
    pub fn for_other(self) -> Self {
        self.retarget(Target::Other, "for_other")
    }

    /// The condition, reading the World's own counters or flags instead.
    ///
    /// # Panics
    ///
    /// When it is not a `flag` or `counter`.
    #[must_use]
    #[track_caller]
    pub fn for_game(self) -> Self {
        self.retarget(Target::Game, "for_game")
    }

    #[track_caller]
    fn retarget(mut self, to: Target, method: &str) -> Self {
        match &mut self.form {
            Form::Flag { target, .. } | Form::Counter { target, .. } => *target = to,
            Form::Stat { target, .. } | Form::Tags { target, .. } if to == Target::Other => {
                *target = to;
            }
            Form::Stance { from, .. } | Form::Opinion { from, .. } if to == Target::Other => {
                *from = to;
            }
            Form::Quest(quest) => quest.target = to,
            Form::Item(item) if to == Target::Other => item.target = to,
            Form::Space(space) if to == Target::Other && space.tag.is_none() => space.target = to,
            form => panic!(
                "Condition::{method}: a `{}` condition takes no such target",
                form.name()
            ),
        }
        self
    }

    /// Whether it holds now, `subject` and `other` the entities its
    /// `self` and `other` targets read; allocates nothing. The `phase`,
    /// `day`, `hour`, `world` and `space` forms read the [`SimClock`]'s
    /// now: [`holds_at`](Self::holds_at) at that time.
    #[must_use]
    pub fn holds(&self, world: &World, subject: Option<Entity>, other: Option<Entity>) -> bool {
        self.test(world, subject, other, None)
    }

    /// Whether it holds at world time `at`: [`holds`](Self::holds) with the
    /// `phase`, `day`, `hour`, `world` and `space` forms reading `at` in
    /// place of the clock's now, as a storyteller's check reads its own
    /// time; every other form reads the World as it stands. The hour is the
    /// calendar in use's at `at`, and a `space`'s stat its span at `at`, or
    /// the oldest it still keeps for a time before that. A `world` stat is
    /// the hour's with the lines of the weather drawn to `at`: the weather
    /// is drawn to the clock's now, and to a skip's end inside one, so a
    /// time past both reads the season's alone. Each of the five holds none
    /// without the clock or before its first step; allocates nothing.
    #[must_use]
    pub fn holds_at(
        &self,
        world: &World,
        subject: Option<Entity>,
        other: Option<Entity>,
        at: u64,
    ) -> bool {
        self.test(world, subject, other, Some(at))
    }

    /// The test both reads share: `at` the world time the clock's and the
    /// world's forms read, the clock's now when `None`.
    fn test(
        &self,
        world: &World,
        subject: Option<Entity>,
        other: Option<Entity>,
        at: Option<u64>,
    ) -> bool {
        let entity = |target: Target| -> Option<Entity> {
            match target {
                Target::Subject => subject,
                Target::Other => other,
                Target::Game => None,
            }
            .filter(|&entity| world.is_alive(entity))
        };
        match &self.form {
            Form::Flag { name, target } => {
                let flags = if *target == Target::Game {
                    world.get_resource::<Flags>()
                } else {
                    entity(*target).and_then(|entity| world.get::<Flags>(entity))
                };
                flags.is_some_and(|flags| flags.has(name))
            }
            Form::Counter {
                name,
                min,
                max,
                target,
            } => {
                let count = if *target == Target::Game {
                    world
                        .get_resource::<Counters>()
                        .map(|counters| counters.get(name))
                } else {
                    entity(*target).map(|entity| {
                        world
                            .get::<Counters>(entity)
                            .map_or(0, |counters| counters.get(name))
                    })
                };
                count.is_some_and(|count| {
                    min.is_none_or(|min| count >= min) && max.is_none_or(|max| count <= max)
                })
            }
            Form::Stat {
                name,
                min,
                max,
                target,
            } => entity(*target)
                .and_then(|entity| world.get::<Stats>(entity))
                .and_then(|stats| stats.get(name))
                .is_some_and(|value| {
                    min.is_none_or(|min| value >= min) && max.is_none_or(|max| value <= max)
                }),
            Form::Tags { filter, target } => {
                entity(*target).is_some_and(|entity| filter.matches(world.get::<Tags>(entity)))
            }
            Form::All(list) => list
                .iter()
                .all(|condition| condition.test(world, subject, other, at)),
            Form::Any(list) => list
                .iter()
                .any(|condition| condition.test(world, subject, other, at)),
            Form::Not(inner) => !inner.test(world, subject, other, at),
            Form::Quest(quest) => {
                let holder = match quest.target {
                    Target::Game => None,
                    target => match entity(target) {
                        Some(entity) => Some(entity),
                        None => return false,
                    },
                };
                let state = quests_of(world, holder).and_then(|quests| quests.get(&quest.id));
                match (quest.is, state) {
                    (QuestIs::New, state) => state.is_none(),
                    (QuestIs::Active, Some(state)) => {
                        state.status() == QuestStatus::Active
                            && quest
                                .stage
                                .as_deref()
                                .is_none_or(|stage| stage == state.stage())
                    }
                    (QuestIs::Done, Some(state)) => state.status() == QuestStatus::Done,
                    (QuestIs::Failed, Some(state)) => state.status() == QuestStatus::Failed,
                    _ => false,
                }
            }
            Form::Item(item) => entity(item.target).is_some_and(|entity| {
                let count = i64::from(count_of(world, entity, &item.id));
                match (item.min, item.max) {
                    (None, None) => count >= 1,
                    (min, max) => {
                        min.is_none_or(|min| count >= min) && max.is_none_or(|max| count <= max)
                    }
                }
            }),
            Form::Stance { is, from } => {
                let (viewer, toward) = if *from == Target::Other {
                    (Target::Other, Target::Subject)
                } else {
                    (Target::Subject, Target::Other)
                };
                match (entity(viewer), entity(toward)) {
                    (Some(viewer), Some(toward)) => is.has(stance(world, viewer, toward)),
                    _ => false,
                }
            }
            Form::Opinion { min, max, from } => {
                let (holder, of) = if *from == Target::Other {
                    (Target::Other, Target::Subject)
                } else {
                    (Target::Subject, Target::Other)
                };
                match (entity(holder), entity(of)) {
                    (Some(holder), Some(of)) => {
                        let value = i64::from(opinion(world, holder, of));
                        min.is_none_or(|min| value >= min) && max.is_none_or(|max| value <= max)
                    }
                    _ => false,
                }
            }
            Form::Phase(names) => clock_of(world).is_some_and(|clock| {
                let calendar = clock.calendar_in_use();
                calendar
                    .phase_at(at.unwrap_or(clock.now()))
                    .and_then(|(phase, _)| calendar.phase_name(phase))
                    .is_some_and(|phase| names.iter().any(|name| name == phase))
            }),
            Form::Day { min, max } => clock_of(world).is_some_and(|clock| {
                let day = at.unwrap_or(clock.now()) / clock.calendar_in_use().day_ms().max(1);
                let day = i64::try_from(day).unwrap_or(i64::MAX);
                min.is_none_or(|min| day >= min) && max.is_none_or(|max| day <= max)
            }),
            Form::Hour { min, max } => clock_of(world).is_some_and(|clock| {
                let read = clock.calendar_in_use().read(at.unwrap_or(clock.now()));
                let hour = read.hour as f32;
                let from = min.is_none_or(|min| hour >= min);
                let to = max.is_none_or(|max| hour <= max);
                match (min, max) {
                    // Past midnight: the evening's part or the morning's.
                    (Some(min), Some(max)) if min > max => from || to,
                    _ => from && to,
                }
            }),
            Form::World(read) => clock_of(world)
                .and_then(|clock| world_stat(world, &read.stat, at.unwrap_or(clock.now())))
                .is_some_and(|value| within(value, read.min, read.max)),
            Form::Space(read) => clock_of(world).is_some_and(|clock| {
                let (now, id) = (at.unwrap_or(clock.now()), StatId::of(&read.stat));
                let holds = |space: Entity| {
                    space_value(world, space, id, &read.stat, now)
                        .is_some_and(|value| within(value, read.min, read.max))
                };
                match &read.tag {
                    Some(tag) => {
                        world.has_any::<Space>()
                            && world
                                .query::<(Entity, &Space, &Tags)>()
                                .any(|(space, _, tags)| tags.has(tag) && holds(space))
                    }
                    None => entity(read.target)
                        .and_then(|entity| space_of(world, entity))
                        .is_some_and(holds),
                }
            }),
        }
    }

    /// The load's check, its errors naming `field` and the path inside it
    /// (`when.all.1.stat.name`): a `stat` form's stat, a `tags` form's
    /// tags and a `space` form's stat and tag declared, a `world` form's
    /// stat one the world gives.
    pub(crate) fn check(&self, world: &World, field: &str) -> Result<(), MissingAsset> {
        match &self.form {
            Form::Flag { .. }
            | Form::Counter { .. }
            | Form::Stance { .. }
            | Form::Opinion { .. }
            | Form::Phase(_)
            | Form::Day { .. }
            | Form::Hour { .. } => Ok(()),
            Form::World(read) if is_world_stat(world, &read.stat) => Ok(()),
            Form::World(read) => Err(MissingAsset::new(
                format!("{field}.world.stat"),
                "world stat (`temperature`, `rain`, `wind`, `light` or one a weather line names)",
                read.stat.as_str(),
            )),
            Form::Space(space) => {
                check_stat(world, &format!("{field}.space.stat"), &space.stat)?;
                match &space.tag {
                    Some(tag) => check_declared(world, &format!("{field}.space.tag"), tag),
                    None => Ok(()),
                }
            }
            Form::Stat { name, .. } => check_stat(world, &format!("{field}.stat.name"), name),
            Form::Tags { filter, .. } => filter.check(world, &format!("{field}.tags")),
            Form::All(list) | Form::Any(list) => {
                let form = self.form.name();
                for (i, condition) in list.iter().enumerate() {
                    condition.check(world, &format!("{field}.{form}.{i}"))?;
                }
                Ok(())
            }
            Form::Not(inner) => inner.check(world, &format!("{field}.not")),
            Form::Quest(quest) => check_quest_ref(
                world,
                &format!("{field}.quest"),
                &quest.id,
                quest.stage.as_deref(),
            ),
            Form::Item(item) => check_base_ref(world, &format!("{field}.item.id"), &item.id),
        }
    }

    /// Whether any form reads the event's other entity: a check for lists
    /// and objectives that run with none.
    pub(crate) fn reads_other(&self) -> bool {
        match &self.form {
            Form::Flag { target, .. }
            | Form::Counter { target, .. }
            | Form::Stat { target, .. }
            | Form::Tags { target, .. } => *target == Target::Other,
            Form::Quest(quest) => quest.target == Target::Other,
            Form::Item(item) => item.target == Target::Other,
            Form::Stance { .. } | Form::Opinion { .. } => true,
            Form::Space(space) => space.tag.is_none() && space.target == Target::Other,
            Form::Phase(_) | Form::Day { .. } | Form::Hour { .. } | Form::World(_) => false,
            Form::All(list) | Form::Any(list) => list.iter().any(Condition::reads_other),
            Form::Not(inner) => inner.reads_other(),
        }
    }

    /// The lone `counter` form's name, target and least bound, when it is
    /// one with a `min` above 0 and no `max`, so its count at the `min` is
    /// the form holding: a journal shows its count against it.
    pub(crate) fn counter_goal(&self) -> Option<(&str, Target, i64)> {
        match &self.form {
            Form::Counter {
                name,
                min: Some(min),
                max: None,
                target,
            } if *min > 0 => Some((name, *target, *min)),
            _ => None,
        }
    }

    /// How deep it nests, itself counting as one.
    fn depth(&self) -> usize {
        match &self.form {
            Form::All(list) | Form::Any(list) => {
                1 + list.iter().map(Condition::depth).max().unwrap_or(0)
            }
            Form::Not(inner) => 1 + inner.depth(),
            _ => 1,
        }
    }

    /// The bounds' check: a list of 1 to 32, at most 8 deep.
    fn check_shape(&self) -> Result<(), String> {
        if let Form::All(list) | Form::Any(list) = &self.form {
            if list.is_empty() {
                return Err(format!("an `{}` lists at least one", self.form.name()));
            }
            if list.len() > MAX_LIST {
                return Err(format!(
                    "an `{}` lists at most {MAX_LIST}, not {}",
                    self.form.name(),
                    list.len()
                ));
            }
        }
        let depth = self.depth();
        if depth > MAX_DEPTH {
            return Err(format!(
                "conditions nest at most {MAX_DEPTH} deep, not {depth}"
            ));
        }
        Ok(())
    }
}

impl Form {
    /// Its data key.
    fn name(&self) -> &'static str {
        match self {
            Form::Flag { .. } => "flag",
            Form::Counter { .. } => "counter",
            Form::Stat { .. } => "stat",
            Form::Tags { .. } => "tags",
            Form::All(_) => "all",
            Form::Any(_) => "any",
            Form::Not(_) => "not",
            Form::Quest(_) => "quest",
            Form::Item(_) => "item",
            Form::Stance { .. } => "stance",
            Form::Opinion { .. } => "opinion",
            Form::Phase(_) => "phase",
            Form::Day { .. } => "day",
            Form::Hour { .. } => "hour",
            Form::World(_) => "world",
            Form::Space(_) => "space",
        }
    }
}

/// A phase form's names: 1 to 32, each a name as a calendar's phase is.
fn phase_names(names: &[String]) -> Result<(), String> {
    if names.is_empty() {
        return Err("phase: lists at least one name".into());
    }
    if names.len() > MAX_LIST {
        return Err(format!(
            "phase: lists at most {MAX_LIST} names, not {}",
            names.len()
        ));
    }
    match names.iter().find(|name| !valid_stat(name)) {
        Some(name) => Err(format!(
            "phase: `{name}` is not a phase name (`[a-z][a-z0-9_]*`)"
        )),
        None => Ok(()),
    }
}

/// A day form's bounds: one or both, each at least 0, `min` no more than
/// `max`.
fn day_bounds(min: Option<i64>, max: Option<i64>) -> Result<(), String> {
    for (field, bound) in [("min", min), ("max", max)] {
        if bound.is_some_and(|bound| bound < 0) {
            return Err(format!("`{field}` must be at least 0"));
        }
    }
    match (min, max) {
        (None, None) => Err("a day condition takes `min`, `max` or both".into()),
        (Some(min), Some(max)) if min > max => Err(format!("`min` {min} exceeds `max` {max}")),
        _ => Ok(()),
    }
}

/// An hour form's bounds: one or both, each finite and at least 0. A
/// `min` above its `max` wraps past midnight, and a day's length is its
/// calendar's, so neither is refused here.
fn hour_bounds(min: Option<f32>, max: Option<f32>) -> Result<(), String> {
    for (field, bound) in [("min", min), ("max", max)] {
        if bound.is_some_and(|bound| !(bound.is_finite() && bound >= 0.0)) {
            return Err(format!("`{field}` must be finite and at least 0"));
        }
    }
    if min.is_none() && max.is_none() {
        return Err("an hour condition takes `min`, `max` or both".into());
    }
    Ok(())
}

/// A world or space form's stat: a name as a stat's is.
fn read_stat(form: &str, stat: &str) -> Result<(), String> {
    if valid_stat(stat) {
        Ok(())
    } else {
        Err(format!(
            "{form}: `{stat}` is not a stat name (`[a-z][a-z0-9_]*`)"
        ))
    }
}

/// An opinion form's bounds: one or both, each -100 to 100, `min` no
/// more than `max`.
fn opinion_bounds(min: Option<i64>, max: Option<i64>) -> Result<(), String> {
    let limit = i64::from(OPINION_LIMIT);
    for (field, bound) in [("min", min), ("max", max)] {
        if bound.is_some_and(|bound| bound.abs() > limit) {
            return Err(format!("`{field}` must be -100 to 100"));
        }
    }
    match (min, max) {
        (None, None) => Err("an opinion condition takes `min`, `max` or both".into()),
        (Some(min), Some(max)) if min > max => Err(format!("`min` {min} exceeds `max` {max}")),
        _ => Ok(()),
    }
}

/// A counter form's bounds: one or both, `min` no more than `max`.
fn counter_bounds(min: Option<i64>, max: Option<i64>) -> Result<(), String> {
    match (min, max) {
        (None, None) => Err("a counter condition takes `min`, `max` or both".into()),
        (Some(min), Some(max)) if min > max => Err(format!("`min` {min} exceeds `max` {max}")),
        _ => Ok(()),
    }
}

/// A stat form's bounds: finite, `min` no more than `max`.
fn stat_bounds(min: Option<f32>, max: Option<f32>) -> Result<(), String> {
    for (field, bound) in [("min", min), ("max", max)] {
        if bound.is_some_and(|bound| !bound.is_finite()) {
            return Err(format!("`{field}` must be finite"));
        }
    }
    match (min, max) {
        (Some(min), Some(max)) if min > max => Err(format!("`min` {min} exceeds `max` {max}")),
        _ => Ok(()),
    }
}

/// A condition as data writes it: one key.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum ConditionDef {
    Flag(FlagConditionDef),
    Counter(CounterConditionDef),
    Stat(StatConditionDef),
    Tags(TagsConditionDef),
    All(Vec<Condition>),
    Any(Vec<Condition>),
    Not(Box<Condition>),
    Quest(QuestConditionDef),
    Item(ItemConditionDef),
    Stance(StanceConditionDef),
    Opinion(OpinionConditionDef),
    Phase(PhaseConditionDef),
    Day(DayConditionDef),
    Hour(HourConditionDef),
    World(WorldConditionDef),
    Space(SpaceConditionDef),
}

/// A phase form: a phase's name alone, or a list of names.
#[derive(Serialize, Deserialize)]
#[serde(untagged, expecting = "a phase's name or a list of names")]
pub(crate) enum PhaseConditionDef {
    Name(String),
    Names(Vec<String>),
}

/// A day form's object: inclusive bounds, one or both.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "DayConditionFields")]
pub(crate) struct DayConditionDef {
    #[serde(skip_serializing_if = "Option::is_none")]
    min: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DayConditionFields {
    #[serde(default)]
    min: Option<i64>,
    #[serde(default)]
    max: Option<i64>,
}

impl TryFrom<DayConditionFields> for DayConditionDef {
    type Error = String;

    fn try_from(fields: DayConditionFields) -> Result<Self, Self::Error> {
        day_bounds(fields.min, fields.max)?;
        Ok(Self {
            min: fields.min,
            max: fields.max,
        })
    }
}

/// An hour form's object: inclusive bounds, one or both, which may wrap.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "HourConditionFields")]
pub(crate) struct HourConditionDef {
    #[serde(skip_serializing_if = "Option::is_none")]
    min: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max: Option<f32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HourConditionFields {
    #[serde(default)]
    min: Option<f32>,
    #[serde(default)]
    max: Option<f32>,
}

impl TryFrom<HourConditionFields> for HourConditionDef {
    type Error = String;

    fn try_from(fields: HourConditionFields) -> Result<Self, Self::Error> {
        hour_bounds(fields.min, fields.max)?;
        Ok(Self {
            min: fields.min,
            max: fields.max,
        })
    }
}

/// A world form's object: a world stat and inclusive bounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "WorldConditionFields", into = "WorldConditionFields")]
pub(crate) struct WorldConditionDef {
    stat: String,
    min: Option<f32>,
    max: Option<f32>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WorldConditionFields {
    stat: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    min: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max: Option<f32>,
}

impl TryFrom<WorldConditionFields> for WorldConditionDef {
    type Error = String;

    fn try_from(fields: WorldConditionFields) -> Result<Self, Self::Error> {
        read_stat("world", &fields.stat)?;
        stat_bounds(fields.min, fields.max).map_err(|error| format!("world: {error}"))?;
        Ok(Self {
            stat: fields.stat,
            min: fields.min,
            max: fields.max,
        })
    }
}

impl From<WorldConditionDef> for WorldConditionFields {
    fn from(def: WorldConditionDef) -> Self {
        Self {
            stat: def.stat,
            min: def.min,
            max: def.max,
        }
    }
}

/// A space form's object: a stat, inclusive bounds, and whose space it
/// reads, the target's or, with `tag`, any carrying the tag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "SpaceConditionFields", into = "SpaceConditionFields")]
pub(crate) struct SpaceConditionDef {
    stat: String,
    min: Option<f32>,
    max: Option<f32>,
    target: Target,
    tag: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpaceConditionFields {
    stat: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    min: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    target: Option<EntityTarget>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tag: Option<String>,
}

impl TryFrom<SpaceConditionFields> for SpaceConditionDef {
    type Error = String;

    fn try_from(fields: SpaceConditionFields) -> Result<Self, Self::Error> {
        read_stat("space", &fields.stat)?;
        stat_bounds(fields.min, fields.max).map_err(|error| format!("space: {error}"))?;
        if fields.target.is_some() && fields.tag.is_some() {
            return Err("space: takes one of `target` and `tag`, not both".into());
        }
        if let Some(tag) = &fields.tag
            && !valid_tag(tag)
        {
            return Err(format!(
                "space: `{tag}` is not a tag name (`[a-z][a-z0-9_]*` segments joined by dots)"
            ));
        }
        Ok(Self {
            stat: fields.stat,
            min: fields.min,
            max: fields.max,
            target: fields.target.unwrap_or_default().into(),
            tag: fields.tag,
        })
    }
}

impl From<SpaceConditionDef> for SpaceConditionFields {
    fn from(def: SpaceConditionDef) -> Self {
        Self {
            stat: def.stat,
            min: def.min,
            max: def.max,
            // A tagged space is no target's: the target is written only
            // where it is read.
            target: def.tag.is_none().then(|| def.target.into()),
            tag: def.tag,
        }
    }
}

/// An opinion form's object: inclusive bounds, one or both, and whose
/// opinion it reads.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "OpinionConditionFields")]
pub(crate) struct OpinionConditionDef {
    #[serde(skip_serializing_if = "Option::is_none")]
    min: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max: Option<i64>,
    from: EntityTarget,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpinionConditionFields {
    #[serde(default)]
    min: Option<i64>,
    #[serde(default)]
    max: Option<i64>,
    #[serde(default)]
    from: EntityTarget,
}

impl TryFrom<OpinionConditionFields> for OpinionConditionDef {
    type Error = String;

    fn try_from(fields: OpinionConditionFields) -> Result<Self, Self::Error> {
        opinion_bounds(fields.min, fields.max)?;
        Ok(Self {
            min: fields.min,
            max: fields.max,
            from: fields.from,
        })
    }
}

/// A stance form's object: the stances that hold and whose stance it reads.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StanceConditionDef {
    is: Stances,
    #[serde(default)]
    from: EntityTarget,
}

/// An item form's object: a base, inclusive bounds and an entity's bag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "ItemConditionFields", into = "ItemConditionFields")]
pub(crate) struct ItemConditionDef {
    id: String,
    min: Option<i64>,
    max: Option<i64>,
    target: Target,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemConditionFields {
    id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    min: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max: Option<i64>,
    #[serde(default)]
    target: Target,
}

impl TryFrom<ItemConditionFields> for ItemConditionDef {
    type Error = String;

    fn try_from(fields: ItemConditionFields) -> Result<Self, Self::Error> {
        if fields.id.is_empty() {
            return Err("item: `id` names an `item_bases` entry".into());
        }
        if fields.target == Target::Game {
            return Err("item: a bag is an entity's; `target` is `self` or `other`".into());
        }
        if let (Some(min), Some(max)) = (fields.min, fields.max)
            && min > max
        {
            return Err(format!("item: `min` {min} exceeds `max` {max}"));
        }
        Ok(Self {
            id: fields.id,
            min: fields.min,
            max: fields.max,
            target: fields.target,
        })
    }
}

impl From<ItemConditionDef> for ItemConditionFields {
    fn from(def: ItemConditionDef) -> Self {
        Self {
            id: def.id,
            min: def.min,
            max: def.max,
            target: def.target,
        }
    }
}

/// A quest form's object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct QuestConditionDef {
    id: String,
    #[serde(default)]
    is: QuestIs,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stage: Option<String>,
    #[serde(default)]
    target: Target,
}

/// What a quest form asks of its quest.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum QuestIs {
    /// Not taken.
    New,
    /// Under way, at `stage` when given.
    #[default]
    Active,
    /// Done.
    Done,
    /// Failed.
    Failed,
}

/// A flag form: its name alone, or the object.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum FlagConditionDef {
    Name(String),
    Object(FlagConditionFields),
}

/// A flag form's object.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FlagConditionFields {
    name: String,
    #[serde(default)]
    target: Target,
}

/// A counter form's object.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "CounterConditionFields")]
pub(crate) struct CounterConditionDef {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    min: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max: Option<i64>,
    target: Target,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CounterConditionFields {
    name: String,
    #[serde(default)]
    min: Option<i64>,
    #[serde(default)]
    max: Option<i64>,
    #[serde(default)]
    target: Target,
}

impl TryFrom<CounterConditionFields> for CounterConditionDef {
    type Error = String;

    fn try_from(fields: CounterConditionFields) -> Result<Self, Self::Error> {
        counter_bounds(fields.min, fields.max)?;
        Ok(Self {
            name: fields.name,
            min: fields.min,
            max: fields.max,
            target: fields.target,
        })
    }
}

/// An entity's target, as a `stat` or `tags` form writes it: never the
/// game's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum EntityTarget {
    #[default]
    #[serde(rename = "self")]
    Subject,
    Other,
}

impl From<EntityTarget> for Target {
    fn from(target: EntityTarget) -> Self {
        match target {
            EntityTarget::Subject => Target::Subject,
            EntityTarget::Other => Target::Other,
        }
    }
}

impl From<Target> for EntityTarget {
    fn from(target: Target) -> Self {
        match target {
            Target::Other => EntityTarget::Other,
            Target::Subject | Target::Game => EntityTarget::Subject,
        }
    }
}

/// A stat form's object.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "StatConditionFields")]
pub(crate) struct StatConditionDef {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    min: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max: Option<f32>,
    target: EntityTarget,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StatConditionFields {
    name: String,
    #[serde(default)]
    min: Option<f32>,
    #[serde(default)]
    max: Option<f32>,
    #[serde(default)]
    target: EntityTarget,
}

impl TryFrom<StatConditionFields> for StatConditionDef {
    type Error = String;

    fn try_from(fields: StatConditionFields) -> Result<Self, Self::Error> {
        stat_bounds(fields.min, fields.max)?;
        Ok(Self {
            name: fields.name,
            min: fields.min,
            max: fields.max,
            target: fields.target,
        })
    }
}

/// A tags form's object: a tag filter's lists and a target.
#[derive(Serialize, Deserialize)]
#[serde(try_from = "TagsConditionFields")]
pub(crate) struct TagsConditionDef {
    #[serde(flatten)]
    filter: TagFilter,
    target: EntityTarget,
}

/// A tags form's object as data writes it, each key named: a flattened
/// filter would take an unknown key for one of its own and drop it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TagsConditionFields {
    #[serde(default)]
    all: Vec<String>,
    #[serde(default)]
    any: Vec<String>,
    #[serde(default)]
    none: Vec<String>,
    #[serde(default)]
    target: EntityTarget,
}

impl TryFrom<TagsConditionFields> for TagsConditionDef {
    type Error = String;

    fn try_from(fields: TagsConditionFields) -> Result<Self, Self::Error> {
        let lists = serde_json::json!({
            "all": fields.all,
            "any": fields.any,
            "none": fields.none,
        });
        Ok(Self {
            filter: serde_json::from_value(lists).map_err(|error| error.to_string())?,
            target: fields.target,
        })
    }
}

impl TryFrom<ConditionDef> for Condition {
    type Error = String;

    fn try_from(def: ConditionDef) -> Result<Self, Self::Error> {
        let form = match def {
            ConditionDef::Flag(FlagConditionDef::Name(name)) => Form::Flag {
                name,
                target: Target::Subject,
            },
            ConditionDef::Flag(FlagConditionDef::Object(fields)) => Form::Flag {
                name: fields.name,
                target: fields.target,
            },
            ConditionDef::Counter(def) => Form::Counter {
                name: def.name,
                min: def.min,
                max: def.max,
                target: def.target,
            },
            ConditionDef::Stat(def) => Form::Stat {
                name: def.name,
                min: def.min,
                max: def.max,
                target: def.target.into(),
            },
            ConditionDef::Tags(def) => Form::Tags {
                filter: def.filter,
                target: def.target.into(),
            },
            ConditionDef::All(list) => Form::All(list),
            ConditionDef::Any(list) => Form::Any(list),
            ConditionDef::Not(inner) => Form::Not(inner),
            ConditionDef::Quest(quest) => {
                if quest.stage.is_some() && quest.is != QuestIs::Active {
                    return Err(
                        "quest: a `stage` reads an active quest; `is` must be `active`".into(),
                    );
                }
                Form::Quest(Box::new(quest))
            }
            ConditionDef::Item(item) => Form::Item(Box::new(item)),
            ConditionDef::Stance(def) => Form::Stance {
                is: def.is,
                from: def.from.into(),
            },
            ConditionDef::Opinion(def) => Form::Opinion {
                min: def.min,
                max: def.max,
                from: def.from.into(),
            },
            ConditionDef::Phase(def) => {
                let names = match def {
                    PhaseConditionDef::Name(name) => vec![name],
                    PhaseConditionDef::Names(names) => names,
                };
                phase_names(&names)?;
                Form::Phase(names)
            }
            ConditionDef::Day(def) => Form::Day {
                min: def.min,
                max: def.max,
            },
            ConditionDef::Hour(def) => Form::Hour {
                min: def.min,
                max: def.max,
            },
            ConditionDef::World(def) => Form::World(Box::new(def)),
            ConditionDef::Space(def) => Form::Space(Box::new(def)),
        };
        if let Form::Flag { name, .. } | Form::Counter { name, .. } = &form
            && !valid_tag(name)
        {
            return Err(format!(
                "{}: `{name}` is not a {} name (`[a-z][a-z0-9_]*` segments joined by dots)",
                form.name(),
                form.name()
            ));
        }
        let condition = Self::of(form);
        condition.check_shape()?;
        Ok(condition)
    }
}

impl From<Condition> for ConditionDef {
    fn from(condition: Condition) -> Self {
        match condition.form {
            Form::Flag {
                name,
                target: Target::Subject,
            } => ConditionDef::Flag(FlagConditionDef::Name(name)),
            Form::Flag { name, target } => {
                ConditionDef::Flag(FlagConditionDef::Object(FlagConditionFields {
                    name,
                    target,
                }))
            }
            Form::Counter {
                name,
                min,
                max,
                target,
            } => ConditionDef::Counter(CounterConditionDef {
                name,
                min,
                max,
                target,
            }),
            Form::Stat {
                name,
                min,
                max,
                target,
            } => ConditionDef::Stat(StatConditionDef {
                name,
                min,
                max,
                target: target.into(),
            }),
            Form::Tags { filter, target } => ConditionDef::Tags(TagsConditionDef {
                filter,
                target: target.into(),
            }),
            Form::All(list) => ConditionDef::All(list),
            Form::Any(list) => ConditionDef::Any(list),
            Form::Not(inner) => ConditionDef::Not(inner),
            Form::Quest(quest) => ConditionDef::Quest(*quest),
            Form::Item(item) => ConditionDef::Item(*item),
            Form::Stance { is, from } => ConditionDef::Stance(StanceConditionDef {
                is,
                from: from.into(),
            }),
            Form::Opinion { min, max, from } => ConditionDef::Opinion(OpinionConditionDef {
                min,
                max,
                from: from.into(),
            }),
            Form::Phase(mut names) => ConditionDef::Phase(if names.len() == 1 {
                PhaseConditionDef::Name(names.remove(0))
            } else {
                PhaseConditionDef::Names(names)
            }),
            Form::Day { min, max } => ConditionDef::Day(DayConditionDef { min, max }),
            Form::Hour { min, max } => ConditionDef::Hour(HourConditionDef { min, max }),
            Form::World(world) => ConditionDef::World(*world),
            Form::Space(space) => ConditionDef::Space(*space),
        }
    }
}

/// The described target of a form: its words and whom they read.
fn target_field(values: &'static [&'static str], doc: &'static str) -> FieldDescription {
    FieldDescription::new("target", FieldType::Enum(values), doc).default(r#""self""#)
}

/// The shapes of a condition and its forms, described once.
pub(crate) fn describe_conditions(world: &mut World) {
    let shapes = [
        ComponentDescription::new(
            "condition",
            "A test of the World: one form, no expressions; a target absent or dead holds none.",
        )
        .one_of()
        .field(FieldDescription::new(
            "flag",
            FieldType::Shape("flag_condition"),
            "the target has the flag; a name alone reads as `{ \"name\": .. }`",
        ))
        .field(FieldDescription::new(
            "counter",
            FieldType::Shape("counter_condition"),
            "the target's count, 0 when it holds none, lies in the bounds",
        ))
        .field(FieldDescription::new(
            "stat",
            FieldType::Shape("stat_condition"),
            "the target has the stat and it lies in the bounds; the load checks the stat",
        ))
        .field(FieldDescription::new(
            "tags",
            FieldType::Shape("tags_condition"),
            "the target's tags pass the filter; the load checks its tags",
        ))
        .field(FieldDescription::new(
            "all",
            FieldType::List(Box::new(FieldType::Shape("condition"))),
            "every one holds: 1 to 32, nested at most 8 deep",
        ))
        .field(FieldDescription::new(
            "any",
            FieldType::List(Box::new(FieldType::Shape("condition"))),
            "at least one holds: 1 to 32, nested at most 8 deep",
        ))
        .field(FieldDescription::new(
            "not",
            FieldType::Shape("condition"),
            "the inner fails",
        ))
        .field(FieldDescription::new(
            "quest",
            FieldType::Shape("quest_condition"),
            "the target's quest has the status, or the stage while active; the load checks both",
        ))
        .field(FieldDescription::new(
            "item",
            FieldType::Shape("item_condition"),
            "the target holds that many of the base, bag and worn; the load checks the base",
        ))
        .field(FieldDescription::new(
            "stance",
            FieldType::Shape("stance_condition"),
            "one side's stance toward the other is one of these; false without both",
        ))
        .field(FieldDescription::new(
            "opinion",
            FieldType::Shape("opinion_condition"),
            "one side's opinion of the other lies in the bounds; false without both",
        ))
        .field(FieldDescription::new(
            "phase",
            FieldType::List(Box::new(FieldType::Text)),
            "the phase of the day the calendar in use is in now is one of these names, a name alone reading as a list of one; false without a running sim clock or a phase so named",
        ))
        .field(FieldDescription::new(
            "day",
            FieldType::Shape("day_condition"),
            "the sim clock's day, from 0 at world time 0, lies in the bounds",
        ))
        .field(FieldDescription::new(
            "hour",
            FieldType::Shape("hour_condition"),
            "the sim clock's hour of the day lies in the bounds, which may wrap past midnight",
        ))
        .field(FieldDescription::new(
            "world",
            FieldType::Shape("world_condition"),
            "a stat of the world now lies in the bounds; false where the calendar in use gives no world",
        ))
        .field(FieldDescription::new(
            "space",
            FieldType::Shape("space_condition"),
            "a stat of the target's space, or of a tagged one, lies in the bounds now; the load checks the stat and the tag",
        ))
        .sample(r#"{ "flag": "door.open" }"#)
        .roundtrip(round_trip::<Condition>),
        ComponentDescription::new("flag_condition", "A flag the target has.")
            .field(FieldDescription::new(
                "name",
                FieldType::Text,
                "the flag: dotted, undeclared",
            ))
            .field(target_field(
                &["self", "other", "game"],
                "the subject's flags, the other entity's or the game's",
            ))
            .sample(r#"{ "name": "door.open" }"#)
            .roundtrip(round_trip::<FlagConditionFields>),
        ComponentDescription::new(
            "counter_condition",
            "A count within inclusive bounds: one or both of `min` and `max`.",
        )
        .field(FieldDescription::new(
            "name",
            FieldType::Text,
            "the counter: dotted, undeclared",
        ))
        .field(
            FieldDescription::new(
                "min",
                FieldType::I64 {
                    min: None,
                    max: None,
                },
                "the least count that holds",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "max",
                FieldType::I64 {
                    min: None,
                    max: None,
                },
                "the greatest count that holds",
            )
            .default("null"),
        )
        .field(target_field(
            &["self", "other", "game"],
            "the subject's counters, the other entity's or the game's",
        ))
        .sample(r#"{ "name": "trust", "min": 3 }"#)
        .roundtrip(round_trip::<CounterConditionDef>),
        ComponentDescription::new(
            "stat_condition",
            "A stat the target has, within inclusive finite bounds when given.",
        )
        .field(FieldDescription::new(
            "name",
            FieldType::Text,
            "the stat: well known or declared; the load checks it",
        ))
        .field(
            FieldDescription::new(
                "min",
                FieldType::F32 {
                    min: crate::Bound::Open,
                    max: crate::Bound::Open,
                },
                "the least value that holds",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "max",
                FieldType::F32 {
                    min: crate::Bound::Open,
                    max: crate::Bound::Open,
                },
                "the greatest value that holds",
            )
            .default("null"),
        )
        .field(target_field(
            &["self", "other"],
            "the subject or the other entity",
        ))
        .sample(r#"{ "name": "vigour" }"#)
        .roundtrip(round_trip::<StatConditionDef>),
        ComponentDescription::new("tags_condition", "A tag filter the target's tags pass.")
            .field(
                FieldDescription::new(
                    "all",
                    FieldType::List(Box::new(FieldType::Tag)),
                    "every one of these",
                )
                .default("[]"),
            )
            .field(
                FieldDescription::new(
                    "any",
                    FieldType::List(Box::new(FieldType::Tag)),
                    "at least one of these, when any are given",
                )
                .default("[]"),
            )
            .field(
                FieldDescription::new(
                    "none",
                    FieldType::List(Box::new(FieldType::Tag)),
                    "none of these",
                )
                .default("[]"),
            )
            .field(target_field(
                &["self", "other"],
                "the subject or the other entity",
            ))
            .sample(r#"{ "all": ["team.player"] }"#)
            .roundtrip(tags_round_trip),
        ComponentDescription::new(
            "stance_condition",
            "One side's stance toward the other: the subject's toward the other entity, or the other's toward the subject.",
        )
        .field(FieldDescription::new(
            "is",
            FieldType::Enum(STANCE_NAMES),
            "the stance that holds, or a list of stances",
        ))
        .field(
            FieldDescription::new(
                "from",
                FieldType::Enum(&["self", "other"]),
                "whose stance it reads: the subject's toward the other, or the other's toward the subject",
            )
            .default(r#""self""#),
        )
        .sample(r#"{ "is": "hostile" }"#)
        .roundtrip(round_trip::<StanceConditionDef>),
        ComponentDescription::new(
            "opinion_condition",
            "One side's opinion of the other, 0 when it holds none, within inclusive bounds: `min`, `max` or both.",
        )
        .field(
            FieldDescription::new(
                "min",
                FieldType::I64 {
                    min: Some(-i64::from(OPINION_LIMIT)),
                    max: Some(i64::from(OPINION_LIMIT)),
                },
                "the least opinion that holds",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "max",
                FieldType::I64 {
                    min: Some(-i64::from(OPINION_LIMIT)),
                    max: Some(i64::from(OPINION_LIMIT)),
                },
                "the greatest opinion that holds",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "from",
                FieldType::Enum(&["self", "other"]),
                "whose opinion it reads: the subject's of the other, or the other's of the subject",
            )
            .default(r#""self""#),
        )
        .sample(r#"{ "min": 20 }"#)
        .roundtrip(round_trip::<OpinionConditionDef>),
        ComponentDescription::new(
            "day_condition",
            "The sim clock's day, counted from 0 at world time 0, within inclusive bounds: `min`, `max` or both; false without a running clock.",
        )
        .field(
            FieldDescription::new(
                "min",
                FieldType::I64 {
                    min: Some(0),
                    max: None,
                },
                "the first day that holds",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "max",
                FieldType::I64 {
                    min: Some(0),
                    max: None,
                },
                "the last day that holds",
            )
            .default("null"),
        )
        .sample(r#"{ "min": 3 }"#)
        .roundtrip(round_trip::<DayConditionDef>),
        ComponentDescription::new(
            "hour_condition",
            "The sim clock's hour of the day, minutes its fraction, within inclusive bounds: `min`, `max` or both, a `min` above its `max` wrapping past midnight; false without a running clock.",
        )
        .field(
            FieldDescription::new(
                "min",
                FieldType::F32 {
                    min: crate::Bound::Inclusive(0.0),
                    max: crate::Bound::Open,
                },
                "the hour it holds from",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "max",
                FieldType::F32 {
                    min: crate::Bound::Inclusive(0.0),
                    max: crate::Bound::Open,
                },
                "the hour it holds to",
            )
            .default("null"),
        )
        .sample(r#"{ "min": 22, "max": 5 }"#)
        .roundtrip(round_trip::<HourConditionDef>),
        ComponentDescription::new(
            "world_condition",
            "A stat of the world now, within inclusive finite bounds when given: `temperature`, `rain`, `wind`, `light` or one a weather line names, which the load checks; false where the calendar in use gives no world.",
        )
        .field(FieldDescription::new(
            "stat",
            FieldType::Text,
            "the world's stat; the load checks it",
        ))
        .field(
            FieldDescription::new(
                "min",
                FieldType::F32 {
                    min: crate::Bound::Open,
                    max: crate::Bound::Open,
                },
                "the least value that holds",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "max",
                FieldType::F32 {
                    min: crate::Bound::Open,
                    max: crate::Bound::Open,
                },
                "the greatest value that holds",
            )
            .default("null"),
        )
        .sample(r#"{ "stat": "temperature" }"#)
        .roundtrip(round_trip::<WorldConditionDef>),
        ComponentDescription::new(
            "space_condition",
            "A stat of a space now, by its span, within inclusive finite bounds when given: the space the target is in, the outdoors for one no space holds, or, with `tag`, any space carrying it; false where no such space has the stat.",
        )
        .field(FieldDescription::new(
            "stat",
            FieldType::Text,
            "the space's stat: well known or declared; the load checks it",
        ))
        .field(
            FieldDescription::new(
                "min",
                FieldType::F32 {
                    min: crate::Bound::Open,
                    max: crate::Bound::Open,
                },
                "the least value that holds",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "max",
                FieldType::F32 {
                    min: crate::Bound::Open,
                    max: crate::Bound::Open,
                },
                "the greatest value that holds",
            )
            .default("null"),
        )
        .field(target_field(
            &["self", "other"],
            "whose space: the subject's or the other entity's; not beside `tag`",
        ))
        .field(
            FieldDescription::new(
                "tag",
                FieldType::Tag,
                "a tag a space carries, in place of `target`: it holds when one of those spaces does; the load checks it",
            )
            .default("null"),
        )
        .sample(r#"{ "stat": "temperature" }"#)
        .roundtrip(round_trip::<SpaceConditionDef>),
    ];
    for shape in shapes {
        describe_shape(world, shape);
    }
}

/// The `tags_condition` round trip: an empty list left out, which the
/// description writes as its default `[]`.
fn tags_round_trip(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let mut out = round_trip::<TagsConditionDef>(value)?;
    if let Some(object) = out.as_object_mut() {
        for list in ["all", "any", "none"] {
            object
                .entry(list)
                .or_insert_with(|| serde_json::Value::Array(Vec::new()));
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "../tests/condition.rs"]
mod tests;
