//! The platform walker (redo 8.2's first plan, §2.9, S-6): a platformer
//! controller walked by what its casts find ahead, 01's goblin's way over
//! the ground made generic: it hops a body or a low wall, steps down a
//! short drop, leaps a gap its reach spans and turns or stops at the rest.
//! A game or a mind steers it at run time (redo 8.4): a goal it walks to
//! and stands at, and its target, heading and pace.

use std::collections::HashSet;

use glam::Vec2;
use serde::{Deserialize, Deserializer, Serialize};
use tungsten_core::physics::{
    BodyKind, Collider, PhysicsConfig, Position, RigidBody, Shape, SpatialFilter, SpatialHit,
    cast_ray_where, overlap,
};
use tungsten_core::{
    Entity, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext, World, floor_filter, system,
};

use super::navigator::NAVIGATE;
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, PLATFORMER, SHOOTER, describe,
    describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::{OrderKeys, order_of};
use crate::foundation::tags::{Tags, check_declared};
use crate::foundation::{non_negative, positive};
use crate::intent::action_input::Intent;
use crate::lifecycle::hit_stop::Stopped;
use crate::motion::path::PathFollower;
use crate::motion::platformer::PlatformerController;
use crate::motion::slide::step_dt;
use crate::motion::target::{Measure, Resolver, TARGET_SHAPE, Target, TargetDef, describe_target};

/// [`WalkerPlugin`]'s system, in the intent phase after [`NAVIGATE`], and
/// its scene component.
pub const WALKER: &str = "walker";

/// The shapes of a walker's hop and leap.
const WALKER_HOP: &str = "walker_hop";
const WALKER_LEAP: &str = "walker_leap";

/// The highest ground over its feet a leap lands on, px.
const LEAP_UP: f32 = 24.0;
/// The slack its reach keeps past where the far ground begins, px.
const LEAP_SLACK: f32 = 16.0;
/// The step between the columns a leap's look for ground tries, px.
const LEAP_LOOK: f32 = 2.0;
/// How far past the lowest ground it lands on a landing column's ray
/// reaches, px: a walker rests a hair over its ground.
const LAND_MARGIN: f32 = 2.0;
/// The depth under its toes, past its body, that counts as ground still:
/// below it is a ledge.
const LEDGE_SLACK: f32 = 14.0;
/// How far to its other side a target lies before a walker turns to it, px.
const TURN_PAST: f32 = 8.0;
/// How near its goal across, px, a grounded walker stands at it.
const ARRIVE: f32 = 12.0;
/// The most bodies a body-ahead overlap lists before the list grows.
const AHEAD_BODIES: usize = 8;

/// What a [`Walker`] judged lay ahead at its last grounded step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ahead {
    /// Nothing in its way: it walks on.
    Clear,
    /// A body or a wall it has room to hop.
    Hop,
    /// A gap its reach spans.
    Leap,
    /// A drop within its depth, which it walks off.
    Step,
    /// Its end: a wall, a body, a drop or a gap it cannot pass.
    End,
}

/// A hop: its speed up, px/s, and the height over its feet the way it
/// hops must stay clear above. A rise of 0, which a hop never has, is no
/// hop ([`Hop::NONE`]): no option's tag, so a walker keeps its size.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Hop {
    rise: f32,
    clear: f32,
}

impl Hop {
    /// No hop.
    const NONE: Self = Self {
        rise: 0.0,
        clear: 0.0,
    };

    /// The hop; `None` for [`Hop::NONE`].
    fn some(self) -> Option<Self> {
        (self.rise > 0.0).then_some(self)
    }
}

/// A hop as data and a save write it: with the tags whose dynamic body
/// ahead is its end, not a hop (redo 8.4), which the walker keeps beside
/// its hop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HopForm {
    #[serde(deserialize_with = "positive")]
    rise: f32,
    #[serde(default, deserialize_with = "non_negative")]
    clear: f32,
    #[serde(default, skip_serializing_if = "Tags::is_empty")]
    none: Tags,
}

impl HopForm {
    /// The hop, and the tags it refuses.
    fn split(form: Option<Self>) -> (Hop, Tags) {
        match form {
            Some(form) => (
                Hop {
                    rise: form.rise,
                    clear: form.clear,
                },
                form.none,
            ),
            None => (Hop::NONE, Tags::default()),
        }
    }

    /// The form of `hop` refusing `none`; none without a hop.
    fn join(hop: Hop, none: Tags) -> Option<Self> {
        hop.some().map(|hop| Self {
            rise: hop.rise,
            clear: hop.clear,
            none,
        })
    }
}

/// A leap: its speed across and up, px/s, and the seconds its input stays
/// locked, holding its speed across; its run carries it after.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Leap {
    #[serde(deserialize_with = "positive")]
    across: f32,
    #[serde(deserialize_with = "positive")]
    lift: f32,
    #[serde(default, deserialize_with = "non_negative")]
    lock: f32,
}

/// Which way a walker heads, as data writes it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Side {
    Left,
    #[default]
    Right,
}

/// What a walker does at its end, as data writes it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Ends {
    /// It turns back.
    #[default]
    Turn,
    /// It stands.
    Stop,
}

/// A platformer controller walked by what lies ahead (redo 8.2, S-6): each
/// step it is grounded it judges, by casts, in 01's order: a dynamic body
/// ahead it hops when it has room; else a clear way it walks on; a wall it
/// hops when it has room, else its end; a drop within `drop` it walks off;
/// a gap its leap's reach spans it leaps; else its end, where `ends` turns
/// it back or stops it. Walls and ground are tiles, static bodies and the
/// kinematic bodies a path follower drives; its casts pass dynamic bodies
/// and other characters. A dynamic body carrying a tag of its hop's `none`
/// is its end, not a hop. It writes its [`Intent`]'s movement, its heading
/// times its pace, which the controller runs by; a hop launches it up at
/// its rise, a leap across and up and locks its input; it never presses
/// jump. With `toward` it turns to its target's side while the target
/// resolves, more than 8 px off, so it chases.
///
/// A goal ([`set_goal`](Self::set_goal)), set at run time and never
/// saved, overrides `toward`: it turns to the goal's side more than 8 px
/// off, waits at an end toward it rather than turning back
/// ([`blocked`](Self::blocked)), and grounded within 12 px across it
/// stands ([`arrived`](Self::arrived)). [`set_toward`](Self::set_toward),
/// [`set_heading`](Self::set_heading) and [`set_pace`](Self::set_pace)
/// change its settings in place of a game writing its `Intent`.
///
/// It needs a `platformer_controller` on a kinematic body; on another it is
/// refused, warned once.
///
/// Scene name `walker`:
/// `{ "heading": "right", "pace": 1, "hop": { "rise": 840, "clear": 64, "none": ["keg"] },
/// "drop": 96, "leap": { "across": 420, "lift": 740, "lock": 0.35 }, "ends": "turn",
/// "toward": { "nearest": { "any": ["team.player"], "range": 320 } }, "on": true }`;
/// its data form spawns an `Intent` beside it. A save keeps its heading and
/// settings; what it last judged ([`ahead`](Self::ahead)) is judged again,
/// and a goal is set again by whoever set it.
///
/// ```
/// use tungsten_kit::Walker;
///
/// let goblin = Walker::new(-1.0).with_hop(600.0, 24.0).with_leap(300.0, 500.0, 0.3);
/// assert_eq!(goblin.heading(), -1.0);
/// assert_eq!(goblin.ahead(), None, "it has judged nothing yet");
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "WalkerSave", into = "WalkerSave")]
pub struct Walker {
    heading: f32,
    pace: f32,
    /// [`Hop::NONE`] for none.
    hop: Hop,
    drop: f32,
    leap: Option<Leap>,
    ends: Ends,
    toward: Option<Target>,
    on: bool,
    /// Not saved: what it judged at its last grounded step.
    ahead: Option<Ahead>,
    /// Not saved: it wrote its stop.
    still: bool,
    /// Its hop's refused tags and its goal, when it has either.
    steer: Option<Box<Steer>>,
}

/// What few walkers hold, boxed apart so a walker keeps its size (02's
/// `fray` guard counts its bytes): its hop's refused tags, saved in its
/// hop's form, and its goal with what its steps judged of it, not saved.
#[derive(Debug, Clone, Default, PartialEq)]
struct Steer {
    none: Tags,
    /// The point it walks to.
    goal: Option<Vec2>,
    /// It stood at its goal at its last grounded step.
    arrived: bool,
    /// Its last grounded judgement toward its goal was its end.
    blocked: bool,
}

impl Steer {
    /// A box refusing `none`, when it names a tag.
    fn refusing(none: Tags) -> Option<Box<Self>> {
        (!none.is_empty()).then(|| {
            Box::new(Self {
                none,
                ..Self::default()
            })
        })
    }
}

impl Walker {
    /// A walker heading right for a `heading` above 0, left below, at full
    /// pace, with no hop, no drop and no leap, turning at its ends.
    ///
    /// # Panics
    ///
    /// When `heading` is not finite or is 0.
    #[must_use]
    #[track_caller]
    pub fn new(heading: f32) -> Self {
        assert!(
            heading.is_finite() && heading != 0.0,
            "Walker::new: heading must be finite and not 0 (got {heading})"
        );
        Self {
            heading: heading.signum(),
            pace: 1.0,
            hop: Hop::NONE,
            drop: 0.0,
            leap: None,
            ends: Ends::Turn,
            toward: None,
            on: true,
            ahead: None,
            still: false,
            steer: None,
        }
    }

    /// The walker walking at `pace` of its controller's run speed.
    ///
    /// # Panics
    ///
    /// When `pace` is not finite, above 0 and at most 1.
    #[must_use]
    #[track_caller]
    pub fn with_pace(mut self, pace: f32) -> Self {
        assert!(
            pace.is_finite() && pace > 0.0 && pace <= 1.0,
            "Walker::with_pace: pace must be finite, > 0 and <= 1 (got {pace})"
        );
        self.pace = pace;
        self
    }

    /// The walker hopping at `rise` px/s up, the way kept clear `clear` px
    /// over its feet.
    ///
    /// # Panics
    ///
    /// When `rise` is not finite and above 0, or `clear` not finite and at
    /// least 0.
    #[must_use]
    #[track_caller]
    pub fn with_hop(mut self, rise: f32, clear: f32) -> Self {
        assert!(
            rise.is_finite() && rise > 0.0 && clear.is_finite() && clear >= 0.0,
            "Walker::with_hop: rise must be finite and > 0, clear finite and >= 0"
        );
        self.hop = Hop { rise, clear };
        self
    }

    /// The walker taking a dynamic body ahead that carries one of `tags`
    /// as its end, not a hop: data's `hop.none`, saved with its hop, so a
    /// walker with no hop, which hops nothing anyway, saves none.
    ///
    /// # Panics
    ///
    /// When a name is not a tag name.
    #[must_use]
    #[track_caller]
    pub fn not_hopping(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let none = Tags::new(tags);
        if !none.is_empty() || self.steer.is_some() {
            self.steer.get_or_insert_with(Box::default).none = none;
        }
        self
    }

    /// The walker walking off a drop down to `drop` px under its feet.
    ///
    /// # Panics
    ///
    /// When `drop` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_drop(mut self, drop: f32) -> Self {
        assert!(
            drop.is_finite() && drop >= 0.0,
            "Walker::with_drop: drop must be finite and >= 0 (got {drop})"
        );
        self.drop = drop;
        self
    }

    /// The walker leaping a gap at `across` and `lift` px/s, its input
    /// locked `lock` seconds.
    ///
    /// # Panics
    ///
    /// When `across` or `lift` is not finite and above 0, or `lock` not
    /// finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_leap(mut self, across: f32, lift: f32, lock: f32) -> Self {
        assert!(
            across.is_finite()
                && across > 0.0
                && lift.is_finite()
                && lift > 0.0
                && lock.is_finite()
                && lock >= 0.0,
            "Walker::with_leap: across and lift must be finite and > 0, lock finite and >= 0"
        );
        self.leap = Some(Leap { across, lift, lock });
        self
    }

    /// The walker standing at its ends instead of turning back.
    #[must_use]
    pub fn stopping(mut self) -> Self {
        self.ends = Ends::Stop;
        self
    }

    /// The walker turning to `target`'s side while it resolves.
    #[must_use]
    pub fn toward(mut self, target: Target) -> Self {
        self.toward = Some(target);
        self
    }

    /// Its heading: 1 right, -1 left.
    #[must_use]
    pub fn heading(&self) -> f32 {
        self.heading
    }

    /// What it judged lay ahead at its last grounded step; `None` before
    /// its first, after a load and while it stands at its goal.
    #[must_use]
    pub fn ahead(&self) -> Option<Ahead> {
        self.ahead
    }

    /// Switches it on or off; off, it writes a stop once and nothing more,
    /// and judges nothing, so it has neither arrived nor been blocked.
    pub fn set_on(&mut self, on: bool) {
        if !on && self.on {
            self.still = false;
        }
        if !on && let Some(steer) = self.steer.as_mut() {
            steer.arrived = false;
            steer.blocked = false;
        }
        self.on = on;
    }

    /// Whether it walks.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Sets the point it walks to, overriding `toward`, or clears it; a
    /// new goal is neither reached nor blocked until its next grounded
    /// step judges it. A goal is its point's column: the walker stands
    /// within 12 px across of it at whatever height its ground is.
    ///
    /// # Panics
    ///
    /// When the goal is not finite.
    #[track_caller]
    pub fn set_goal(&mut self, goal: Option<Vec2>) {
        assert!(
            goal.is_none_or(Vec2::is_finite),
            "Walker::set_goal: the goal must be finite (got {goal:?})"
        );
        if goal.is_none() && self.steer.is_none() {
            return;
        }
        let steer = self.steer.get_or_insert_with(Box::default);
        if steer.goal != goal {
            steer.arrived = false;
            steer.blocked = false;
        }
        steer.goal = goal;
    }

    /// The point it walks to, if any.
    #[must_use]
    pub fn goal(&self) -> Option<Vec2> {
        self.steer.as_ref().and_then(|steer| steer.goal)
    }

    /// Whether it stood within 12 px across of its goal at its last
    /// grounded step.
    #[must_use]
    pub fn arrived(&self) -> bool {
        self.steer.as_ref().is_some_and(|steer| steer.arrived)
    }

    /// Whether its last grounded judgement toward its goal was its end, at
    /// which it waits.
    #[must_use]
    pub fn blocked(&self) -> bool {
        self.steer.as_ref().is_some_and(|steer| steer.blocked)
    }

    /// The tags its hop refuses, when it names any.
    fn none(&self) -> Option<&Tags> {
        self.steer
            .as_deref()
            .map(|steer| &steer.none)
            .filter(|none| !none.is_empty())
    }

    /// Sets the target it turns to, or clears it.
    pub fn set_toward(&mut self, target: Option<Target>) {
        self.toward = target;
    }

    /// Heads it right for a `heading` above 0, left below.
    ///
    /// # Panics
    ///
    /// When `heading` is not finite or is 0.
    #[track_caller]
    pub fn set_heading(&mut self, heading: f32) {
        assert!(
            heading.is_finite() && heading != 0.0,
            "Walker::set_heading: heading must be finite and not 0 (got {heading})"
        );
        self.heading = heading.signum();
    }

    /// Walks it at `pace` of its controller's run speed.
    ///
    /// # Panics
    ///
    /// When `pace` is not finite, above 0 and at most 1.
    #[track_caller]
    pub fn set_pace(&mut self, pace: f32) {
        if let Err(error) = check_pace(pace) {
            panic!("Walker::set_pace: {error}");
        }
        self.pace = pace;
    }
}

impl Inspectable for Walker {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        vec![
            ("heading", format!("{:+.0}", self.heading)),
            ("ahead", format!("{:?}", self.ahead)),
            ("on", self.on.to_string()),
        ]
    }
}

/// A walker as a save writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WalkerSave {
    heading: Side,
    pace: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hop: Option<HopForm>,
    #[serde(default)]
    drop: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    leap: Option<Leap>,
    #[serde(default)]
    ends: Ends,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    toward: Option<Target>,
    #[serde(default = "yes")]
    on: bool,
}

fn yes() -> bool {
    true
}

fn full_pace() -> f32 {
    1.0
}

impl TryFrom<WalkerSave> for Walker {
    type Error = String;

    fn try_from(save: WalkerSave) -> Result<Self, Self::Error> {
        check_pace(save.pace)?;
        if !(save.drop.is_finite() && save.drop >= 0.0) {
            return Err(format!("drop: must be finite and >= 0 (got {})", save.drop));
        }
        let (hop, none) = HopForm::split(save.hop);
        Ok(Self {
            heading: if save.heading == Side::Left {
                -1.0
            } else {
                1.0
            },
            pace: save.pace,
            hop,
            drop: save.drop,
            leap: save.leap,
            ends: save.ends,
            toward: save.toward,
            on: save.on,
            ahead: None,
            still: false,
            steer: Steer::refusing(none),
        })
    }
}

impl From<Walker> for WalkerSave {
    fn from(walker: Walker) -> Self {
        Self {
            heading: if walker.heading < 0.0 {
                Side::Left
            } else {
                Side::Right
            },
            pace: walker.pace,
            hop: HopForm::join(
                walker.hop,
                walker.steer.map(|steer| steer.none).unwrap_or_default(),
            ),
            drop: walker.drop,
            leap: walker.leap,
            ends: walker.ends,
            toward: walker.toward,
            on: walker.on,
        }
    }
}

/// A pace's rule: finite, above 0 and at most 1.
fn check_pace(pace: f32) -> Result<(), String> {
    if pace.is_finite() && pace > 0.0 && pace <= 1.0 {
        Ok(())
    } else {
        Err(format!("pace: must be finite, > 0 and <= 1 (got {pace})"))
    }
}

/// `components.walker` as a scene writes it: its target's tag names kept
/// as written, so a load's error names the field.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WalkerDef {
    #[serde(default)]
    heading: Side,
    #[serde(default = "full_pace", deserialize_with = "pace_field")]
    pace: f32,
    #[serde(default)]
    hop: Option<HopForm>,
    #[serde(default, deserialize_with = "non_negative")]
    drop: f32,
    #[serde(default)]
    leap: Option<Leap>,
    #[serde(default)]
    ends: Ends,
    #[serde(default)]
    toward: Option<TargetDef>,
    #[serde(default = "yes")]
    on: bool,
}

/// A pace as data writes it: finite, above 0 and at most 1.
fn pace_field<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    let pace = f32::deserialize(deserializer)?;
    check_pace(pace)
        .map(|()| pace)
        .map_err(serde::de::Error::custom)
}

/// The walker a scene's [`WalkerDef`] gives.
fn walker_of(def: WalkerDef) -> Walker {
    let (hop, none) = HopForm::split(def.hop);
    Walker {
        heading: if def.heading == Side::Left { -1.0 } else { 1.0 },
        pace: def.pace,
        hop,
        drop: def.drop,
        leap: def.leap,
        ends: def.ends,
        toward: def.toward.map(Target::from),
        on: def.on,
        ahead: None,
        still: false,
        steer: Steer::refusing(none),
    }
}

/// The load's check of a scene's walker: its target's tags and its hop's
/// `none`, each declared.
fn check_walker(def: &WalkerDef, world: &World) -> Result<(), MissingAsset> {
    if let Some(target) = &def.toward {
        target.check(world, "toward")?;
    }
    if let Some(hop) = &def.hop {
        for name in hop.none.iter() {
            check_declared(world, "hop.none", name)?;
        }
    }
    Ok(())
}

/// Registers the `walker` scene component, its hop and leap shapes and
/// [`WALKER`] in the intent phase, after the navigators when they are
/// registered. The system returns before any query in a World with no
/// walker.
#[derive(Debug, Default, Clone, Copy)]
pub struct WalkerPlugin;

impl Plugin for WalkerPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<Walker>(world, "Walker");
        world.register_saved::<Walker>(WALKER);
        describe_walker(world);
        world.register_component_with_assets(
            WALKER,
            check_walker,
            |def: WalkerDef, _: &SpawnContext<'_>| (walker_of(def), Intent::default()),
        );
        let mut runner = Runner::default();
        schedule.add(
            Phase::Intent.stage(),
            Phase::Intent
                .join(system(WALKER, move |world: &mut World| runner.run(world)))
                .after_if_present(NAVIGATE),
        );
    }
}

/// The component's and its shapes' descriptions.
fn describe_walker(world: &mut World) {
    describe_target(world);
    let speed = |name: &'static str, what: &'static str| {
        FieldDescription::new(
            name,
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            what,
        )
    };
    let at_least_0 = |name: &'static str, what: &'static str| {
        FieldDescription::new(
            name,
            FieldType::F32 {
                min: Bound::Inclusive(0.0),
                max: Bound::Open,
            },
            what,
        )
    };
    describe(
        world,
        ComponentDescription::new(
            WALKER,
            "Walks its `platformer_controller` by what its casts find ahead: it hops a body or a wall it has room over, walks off a drop within its depth, leaps a gap its reach spans, and turns or stops at its ends; with `toward` it turns to its target's side.",
        )
        .field(
            FieldDescription::new(
                "heading",
                FieldType::Enum(&["left", "right"]),
                "the way it heads at its spawn",
            )
            .default("\"right\""),
        )
        .field(
            FieldDescription::new(
                "pace",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Inclusive(1.0),
                },
                "the share of its controller's run speed it walks at",
            )
            .default("1.0"),
        )
        .field(
            FieldDescription::new(
                "hop",
                FieldType::Shape(WALKER_HOP),
                "how it hops a body or a wall; with none it hops nothing",
            )
            .default("null"),
        )
        .field(
            at_least_0(
                "drop",
                "world pixels under its feet a drop it walks off reaches at most",
            )
            .default("0.0"),
        )
        .field(
            FieldDescription::new(
                "leap",
                FieldType::Shape(WALKER_LEAP),
                "how it leaps a gap; with none it leaps nothing",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "ends",
                FieldType::Enum(&["turn", "stop"]),
                "at its end it turns back or stands",
            )
            .default("\"turn\""),
        )
        .field(
            FieldDescription::new(
                "toward",
                FieldType::Shape(TARGET_SHAPE),
                "a target it turns to while it resolves; the load checks its tags",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "on",
                FieldType::Bool,
                "whether it walks; off, it writes a stop once and nothing more",
            )
            .default("true"),
        )
        .genre(PLATFORMER)
        .genre(SHOOTER)
        .sample(r#"{ "heading": "left", "hop": { "rise": 600, "clear": 24 } }"#)
        .roundtrip(round_trip::<WalkerDef>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            WALKER_HOP,
            "A walker's hop: its speed up and the height its way must stay clear over its feet.",
        )
        .field(speed("rise", "world pixels per second up"))
        .field(
            at_least_0(
                "clear",
                "world pixels over its feet the way ahead must stay clear",
            )
            .default("0.0"),
        )
        .field(
            FieldDescription::new(
                "none",
                FieldType::List(Box::new(FieldType::Tag)),
                "tags whose dynamic body ahead is its end, not a hop; the load checks each",
            )
            .default("null"),
        )
        .sample(r#"{ "rise": 600 }"#)
        .roundtrip(round_trip::<HopForm>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            WALKER_LEAP,
            "A walker's leap over a gap: its speeds across and up and the seconds its input stays locked; its run carries it after.",
        )
        .field(speed("across", "world pixels per second across"))
        .field(speed("lift", "world pixels per second up"))
        .field(at_least_0("lock", "seconds its input stays locked").default("0.0"))
        .sample(r#"{ "across": 300, "lift": 500 }"#)
        .roundtrip(round_trip::<Leap>),
    );
}

/// Why a walker writes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Refusal {
    /// No platformer controller on a kinematic body.
    NoController,
}

/// The system's state between steps.
#[derive(Default)]
struct Runner {
    entities: Vec<Entity>,
    /// The step's sort keys beside their entities, kept ([`Order::sort`]).
    keys: OrderKeys,
    resolver: Resolver,
    warned: HashSet<(Entity, Refusal)>,
    /// A body-ahead overlap's list, reused.
    met: Vec<Option<Entity>>,
}

/// A walker's rules a step reads, copied out of it.
#[derive(Debug, Clone, Copy)]
struct Rules {
    pace: f32,
    hop: Option<Hop>,
    drop: f32,
    leap: Option<Leap>,
    ends: Ends,
}

/// What a walk judges from: its body's centre and half size, its gravity,
/// its run speed at its pace.
#[derive(Debug, Clone, Copy)]
struct Body {
    me: Entity,
    at: Vec2,
    half: Vec2,
    gravity: f32,
    run: f32,
}

impl Runner {
    fn run(&mut self, world: &mut World) {
        if !world.has_any::<Walker>() || step_dt(world) <= 0.0 {
            return;
        }
        let order = order_of(world);
        self.entities.clear();
        self.entities
            .extend(world.query::<(Entity, &Walker)>().map(|(entity, _)| entity));
        order.sort(&mut self.entities, &mut self.keys);
        Stopped::of(world).drop_from(&mut self.entities);
        self.resolver.begin();
        for at in 0..self.entities.len() {
            let entity = self.entities[at];
            self.walk(world, entity);
        }
    }

    /// One walker's step.
    fn walk(&mut self, world: &mut World, entity: Entity) {
        let Some(walker) = world.get::<Walker>(entity) else {
            return;
        };
        if !walker.on {
            if !walker.still {
                write(world, entity, 0.0);
                world.get_mut::<Walker>(entity).unwrap().still = true;
            }
            return;
        }
        let Some(body) = walker_body(world, entity) else {
            if self.warned.insert((entity, Refusal::NoController)) {
                log::warn!(
                    "Walker on {entity:?}: needs a platformer_controller on a kinematic body with a collider; refused"
                );
            }
            return;
        };
        let walker = world.get::<Walker>(entity).unwrap();
        let rules = Rules {
            pace: walker.pace,
            hop: walker.hop.some(),
            drop: walker.drop,
            leap: walker.leap,
            ends: walker.ends,
        };
        let mut heading = walker.heading;
        let goal = walker.goal();
        let mut chasing = false;
        if let Some(goal) = goal {
            // A goal overrides its target: it heads to the goal's side.
            chasing = true;
            let off = goal.x - body.at.x;
            if off.abs() > TURN_PAST {
                heading = off.signum();
            }
        } else if let Some(target) = &walker.toward
            && let Some((_, at)) =
                self.resolver
                    .resolve(world, target, entity, body.at, Measure::Now)
        {
            chasing = true;
            let off = at.x - body.at.x;
            if off.abs() > TURN_PAST {
                heading = off.signum();
            }
        }
        let walker = rules;
        let grounded = world
            .get::<PlatformerController>(entity)
            .is_some_and(PlatformerController::grounded);
        let arrived = grounded && goal.is_some_and(|goal| (goal.x - body.at.x).abs() <= ARRIVE);
        let mut judged = None;
        let mut walking = !arrived;
        if grounded && !arrived {
            let body = Body {
                run: walker.pace * body.run,
                ..body
            };
            let none = world.get::<Walker>(entity).unwrap().none();
            let mut ahead = self.judge(world, &body, heading, &walker, none);
            // A chaser waits at an end on its target's or its goal's side.
            if ahead == Ahead::End && walker.ends == Ends::Turn && !chasing {
                heading = -heading;
                ahead = self.judge(world, &body, heading, &walker, none);
            }
            judged = Some(ahead);
            match ahead {
                Ahead::Hop => {
                    let rise = walker.hop.map_or(0.0, |hop| hop.rise);
                    if let Some(controller) = world.get_mut::<PlatformerController>(entity) {
                        controller.launch(Vec2::new(0.0, -rise));
                    }
                }
                Ahead::Leap => {
                    if let (Some(leap), Some(controller)) =
                        (walker.leap, world.get_mut::<PlatformerController>(entity))
                    {
                        controller.launch(Vec2::new(heading * leap.across, -leap.lift));
                        controller.lock_input(leap.lock);
                    }
                }
                Ahead::End => walking = false,
                Ahead::Clear | Ahead::Step => {}
            }
        }
        let mine = world.get_mut::<Walker>(entity).unwrap();
        mine.heading = heading;
        if judged.is_some() || arrived {
            mine.ahead = judged;
        }
        if grounded
            && goal.is_some()
            && let Some(steer) = mine.steer.as_mut()
        {
            steer.arrived = arrived;
            steer.blocked = judged == Some(Ahead::End);
        }
        if walking {
            mine.still = false;
            write(world, entity, heading * walker.pace);
        } else if !mine.still {
            mine.still = true;
            write(world, entity, 0.0);
        }
    }

    /// What lies ahead of `body` along `heading`, in 01's order; a body
    /// carrying a tag of `none` is its end.
    fn judge(
        &mut self,
        world: &World,
        body: &Body,
        heading: f32,
        walker: &Rules,
        none: Option<&Tags>,
    ) -> Ahead {
        match self.body_ahead(world, body, heading, none) {
            Met::Refused => return Ahead::End,
            Met::Body => {
                return if walker
                    .hop
                    .is_some_and(|hop| room(world, body, heading, hop))
                {
                    Ahead::Hop
                } else {
                    Ahead::End
                };
            }
            Met::Nothing => {}
        }
        let (at, half) = (body.at, body.half);
        let wall = solid(world, body, at, Vec2::new(heading, 0.0), half.x + 8.0);
        let toes = Vec2::new(at.x + heading * (half.x + 6.0), at.y);
        let ground = solid(world, body, toes, Vec2::Y, half.y + LEDGE_SLACK);
        if !wall && ground {
            return Ahead::Clear;
        }
        if wall {
            return if walker
                .hop
                .is_some_and(|hop| room(world, body, heading, hop))
            {
                Ahead::Hop
            } else {
                Ahead::End
            };
        }
        if walker.drop > 0.0 && solid(world, body, toes, Vec2::Y, half.y + walker.drop) {
            return Ahead::Step;
        }
        match walker.leap {
            Some(leap) if leaps(world, body, heading, walker.drop, leap) => Ahead::Leap,
            _ => Ahead::End,
        }
    }

    /// What dynamic body lies just ahead at its height, probed from inside
    /// its own edge, so one it presses against counts.
    fn body_ahead(&mut self, world: &World, body: &Body, heading: f32, none: Option<&Tags>) -> Met {
        let probe = body.at + Vec2::new(heading * (body.half.x + 4.0), 0.0);
        let shape = Shape::Aabb {
            half_extents: Vec2::new(8.0, (body.half.y - 4.0).max(1.0)),
        };
        let filter = SpatialFilter::new().with_tiles(false).excluding(body.me);
        let filter = floor_filter(world, body.me, filter);
        if self.met.capacity() == 0 {
            self.met.reserve(AHEAD_BODIES);
        }
        overlap(world, shape, probe, &filter, &mut self.met);
        let mut met = Met::Nothing;
        for &entity in self.met.iter().flatten() {
            let dynamic = world
                .get::<RigidBody>(entity)
                .is_some_and(|met| met.kind == BodyKind::Dynamic);
            if !dynamic {
                continue;
            }
            let Some(none) = none else {
                return Met::Body;
            };
            let refused = world
                .get::<Tags>(entity)
                .is_some_and(|tags| none.iter().any(|tag| tags.has(tag)));
            if refused {
                return Met::Refused;
            }
            met = Met::Body;
        }
        met
    }
}

/// What a walker's body-ahead probe met.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Met {
    /// No dynamic body.
    Nothing,
    /// A dynamic body it may hop.
    Body,
    /// A dynamic body carrying a tag its hop refuses.
    Refused,
}

/// What a walker judges by, when it has a controller on a kinematic
/// body with a collider: its full run speed in `run`.
fn walker_body(world: &World, entity: Entity) -> Option<Body> {
    let controller = world.get::<PlatformerController>(entity)?;
    let kind = world.get::<RigidBody>(entity)?.kind;
    if kind != BodyKind::Kinematic {
        return None;
    }
    let collider = world.get::<Collider>(entity)?;
    let position = world.get::<Position>(entity)?.0;
    let gravity = controller.gravity().unwrap_or_else(|| {
        world
            .get_resource::<PhysicsConfig>()
            .copied()
            .unwrap_or_default()
            .gravity
            .y
    });
    Some(Body {
        me: entity,
        at: collider.center(position),
        half: collider.shape.half_extents(),
        gravity,
        run: controller.run_speed(),
    })
}

/// Writes `entity`'s run: its intent's movement across.
fn write(world: &mut World, entity: Entity, run: f32) {
    if let Some(intent) = world.get_mut::<Intent>(entity) {
        intent.set_movement(Vec2::new(run, 0.0));
    }
}

/// Whether `hit` is ground or wall to a walker: a tile, a static body or a
/// kinematic body a path follower drives.
fn firm(world: &World, hit: &SpatialHit) -> bool {
    let Some(entity) = hit.entity else {
        return true;
    };
    match world.get::<RigidBody>(entity).map(|body| body.kind) {
        Some(BodyKind::Static) => true,
        Some(BodyKind::Kinematic) => world.has::<PathFollower>(entity),
        _ => false,
    }
}

/// Whether a ray from `from` along `direction` meets ground or wall within
/// `distance`, passing every other body, on the body's floor.
fn solid(world: &World, body: &Body, from: Vec2, direction: Vec2, distance: f32) -> bool {
    let filter = floor_filter(world, body.me, SpatialFilter::new().excluding(body.me));
    cast_ray_where(world, from, direction, distance, &filter, |hit| {
        firm(world, hit)
    })
    .is_some()
}

/// The first ground or wall a ray meets on the body's floor, its hit.
fn first(
    world: &World,
    body: &Body,
    from: Vec2,
    direction: Vec2,
    distance: f32,
) -> Option<SpatialHit> {
    let filter = floor_filter(world, body.me, SpatialFilter::new().excluding(body.me));
    cast_ray_where(world, from, direction, distance, &filter, |hit| {
        firm(world, hit)
    })
}

/// Whether a hop along `heading` has room: nothing over its head for the
/// hop's height, nothing ahead `clear` over its feet, and ground beyond.
fn room(world: &World, body: &Body, heading: f32, hop: Hop) -> bool {
    if body.gravity <= 0.0 {
        return false;
    }
    let (at, half) = (body.at, body.half);
    let rise = hop.rise * hop.rise / (2.0 * body.gravity);
    let head = !solid(world, body, at, Vec2::NEG_Y, half.y + rise);
    let over = Vec2::new(at.x, at.y + half.y - hop.clear - 6.0);
    let clear = !solid(world, body, over, Vec2::new(heading, 0.0), half.x + 64.0);
    let beyond = Vec2::new(at.x + heading * (half.x + 72.0), over.y);
    let ground = solid(
        world,
        body,
        beyond,
        Vec2::Y,
        hop.clear + half.y * 2.0 + 64.0,
    );
    head && clear && ground
}

/// How far across `leap` carries a walker falling by `gravity` at `run`
/// px/s once its lock ends, before it comes down to `up` px over its feet;
/// none when it never rises that high.
fn reach(leap: Leap, up: f32, run: f32, gravity: f32) -> Option<f32> {
    let left = leap.lift * leap.lift - 2.0 * gravity * up;
    if left < 0.0 || gravity <= 0.0 {
        return None;
    }
    let flight = (leap.lift + left.sqrt()) / gravity;
    Some(leap.across * flight.min(leap.lock) + run * (flight - leap.lock).max(0.0))
}

/// Whether `leap` takes the walker over the gap along `heading`: room over
/// its head for the leap's height, and ground across from [`LEAP_UP`] over
/// its feet to `drop` under them, beginning within its reach there, less
/// [`LEAP_SLACK`], of its leading edge; ground higher than that before it
/// ends the look.
fn leaps(world: &World, body: &Body, heading: f32, drop: f32, leap: Leap) -> bool {
    let (at, half) = (body.at, body.half);
    let apex = leap.lift * leap.lift / (2.0 * body.gravity.max(f32::EPSILON));
    if solid(world, body, at, Vec2::NEG_Y, half.y + apex) {
        return false;
    }
    let Some(farthest) = reach(leap, -drop, body.run, body.gravity) else {
        return false;
    };
    let feet = at.y + half.y;
    let front = at.x + heading * half.x;
    let over = Vec2::new(front, feet - LEAP_UP - 1.0);
    let wall = first(world, body, over, Vec2::new(heading, 0.0), farthest)
        .map_or(farthest, |hit| hit.distance);
    let mut look = 6.0;
    while look <= wall {
        let column = Vec2::new(front + heading * look, over.y);
        if let Some(hit) = first(
            world,
            body,
            column,
            Vec2::Y,
            LEAP_UP + 1.0 + drop + LAND_MARGIN,
        ) {
            let up = feet - hit.point.y;
            return reach(leap, up, body.run, body.gravity)
                .is_some_and(|reach| look <= reach - LEAP_SLACK);
        }
        look += LEAP_LOOK;
    }
    false
}

#[cfg(test)]
#[path = "../tests/walker.rs"]
mod tests;
