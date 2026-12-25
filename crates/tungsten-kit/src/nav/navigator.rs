//! The navigator (redo 8.2's first plan, §2.5): a mover walked to the first
//! of its goals that resolves, by paths searched on the grid of the tiles
//! it stands on, searching again as its goal moves or the walls change.

use std::collections::HashSet;

use glam::Vec2;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};
use tungsten_core::assets::room::{CompiledPlace, PlaceShape, RoomRegistry};
use tungsten_core::physics::{Collider, Position, RigidBody, SpatialFilter};
use tungsten_core::script::ScriptHooks;
use tungsten_core::{
    Climb, Entity, Floors, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext,
    TilemapInstance, TilemapRegistry, World, floor_filter, floor_of, system,
};

use super::door::{DOOR, Door, describe_door, pass_climbs, pass_doors, take_link_at};
use super::flow::{FieldKey, UNREACHED};
use super::grid::{DoorBox, NavBudget, NavGrids, Sight, footprint};
use super::search::{NavEnd, NavPath};
#[cfg(test)]
use crate::ai::detail::check_slowed;
use crate::ai::detail::{AiQueue, AiWork, order_lane, slowed_each};
use crate::ai::neighbours::ensure_crowd;
use crate::ai::pattern::steers;
use crate::ai::perception::{Perception, Recall, Sense};
use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, RPG, SHOOTER, SIM, TOP_DOWN,
    describe, describe_shape, round_trip,
};
use crate::foundation::inspect::{point, register_rows};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::{OrderKeys, order_of};
use crate::foundation::tags::Tags;
use crate::foundation::{non_negative, optional_vec2, positive};
use crate::intent::action_input::Intent;
use crate::lifecycle::hit_stop::Stopped;
use crate::motion::drive::point_of;
use crate::motion::platformer::PlatformerController;
use crate::motion::slide::step_dt;
use crate::motion::steering::Steering;
use crate::motion::target::{Measure, Resolver, TARGET_SHAPE, Target, TargetDef, describe_target};
use crate::motion::top_down::TopDownMover;
use crate::overlap::interact::INTERACT;
use crate::react::cues::{ARRIVED, KitCue, cue_named, push_kit_cue};
use crate::story::travel::destination;

/// [`NavPlugin`]'s system, in the intent phase after `interact`.
pub const NAVIGATE: &str = "navigate";

/// The scene component and the probe the plugin registers.
const NAVIGATOR: &str = "navigator";

/// The shape of a navigator's goal.
const NAV_GOAL: &str = "nav_goal";

/// The shape of a `remembered` goal.
const REMEMBERED_GOAL: &str = "remembered_goal";

/// The most goals a navigator holds.
const MAX_GOALS: usize = 8;

/// The cell side a navigator with no grid under it measures by, px.
const NO_GRID_CELL: f32 = 16.0;

/// The progress, px, a moving navigator makes toward its waypoint each
/// [`STUCK`] seconds before it searches again.
const PROGRESS: f32 = 2.0;

/// The seconds a navigator may make no progress before it searches again.
const STUCK: f32 = 1.0;

/// How far its goal moves, in cells, before a navigator searches again.
const MOVED_CELLS: f32 = 2.0;

/// Where a navigator goes (redo 8.2): a world point; a room's place,
/// `"<room>.<place>"`, a point being itself, an area its centre and a route
/// its stops in turn, back to the first after the last; or a [`Target`],
/// resolved each step. A place resolves while the navigator stands on its
/// room's live placement.
///
/// Data form, exactly one of `{ "point": [x, y] }`,
/// `{ "place": "maze.beat" }` and `{ "target": { "nearest": { "any":
/// ["team.player"], "range": 480 } } }`.
///
/// A point is on its navigator's floor unless it names another,
/// [`on_floor`](Self::on_floor), saved as `{ "point": [x, y], "floor": 1 }`
/// (redo 8.13); a scene's `navigator` names no floor beside a point, so a
/// scene sends one upstairs by a place. A place is on its place's floor, a
/// target on its entity's and a record on the floor it was sensed on. Under a [`Floors`] table a
/// navigator walks to a goal on another floor by the stairs and ladders
/// toward it.
///
/// ```
/// use glam::Vec2;
/// use serde_json::json;
/// use tungsten_kit::NavGoal;
///
/// let beat: NavGoal = serde_json::from_value(json!({ "place": "maze.beat" })).unwrap();
/// assert_eq!(beat, NavGoal::place("maze.beat"));
/// let there = NavGoal::point(Vec2::new(64.0, 32.0));
/// assert_eq!(serde_json::to_value(&there).unwrap(), json!({ "point": [64.0, 32.0] }));
/// assert!(serde_json::from_value::<NavGoal>(json!({ "point": [1, 2], "place": "a.b" })).is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "GoalData", into = "GoalData")]
pub struct NavGoal {
    kind: GoalKind,
}

/// The goal's forms.
#[derive(Debug, Clone, PartialEq)]
enum GoalKind {
    /// A world point, on the floor it names (redo 8.13).
    Point(Vec2, Option<i8>),
    Place(String),
    Target(Target),
    Remembered(Remembered),
}

/// A `remembered` goal: the freshest record of the navigator's own
/// perception younger than `within` seconds, of `sense` when given.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Remembered {
    #[serde(deserialize_with = "positive")]
    pub(crate) within: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) sense: Option<Sense>,
}

impl Remembered {
    /// Whether `entity`'s own perception holds such a record.
    pub(crate) fn recalls(self, world: &World, entity: Entity) -> bool {
        world
            .get::<Perception>(entity)
            .is_some_and(|perception| recalled(perception, self).is_some())
    }
}

impl NavGoal {
    /// The world point `point`.
    ///
    /// # Panics
    ///
    /// When `point` is not finite.
    #[must_use]
    #[track_caller]
    pub fn point(point: Vec2) -> Self {
        assert!(
            point.is_finite(),
            "NavGoal::point: the point must be finite (got {point})"
        );
        Self {
            kind: GoalKind::Point(point, None),
        }
    }

    /// The point goal on floor `floor` (redo 8.13): under a [`Floors`]
    /// table a navigator on another floor walks the stairs and ladders
    /// toward it.
    ///
    /// ```
    /// use glam::Vec2;
    /// use serde_json::json;
    /// use tungsten_kit::NavGoal;
    ///
    /// let loft = NavGoal::point(Vec2::new(64.0, 32.0)).on_floor(1);
    /// assert_eq!(
    ///     serde_json::to_value(&loft).unwrap(),
    ///     json!({ "point": [64.0, 32.0], "floor": 1 })
    /// );
    /// ```
    ///
    /// # Panics
    ///
    /// When the goal is not a point.
    #[must_use]
    #[track_caller]
    pub fn on_floor(mut self, floor: i8) -> Self {
        let GoalKind::Point(_, on) = &mut self.kind else {
            panic!("NavGoal::on_floor: only a point goal names a floor");
        };
        *on = Some(floor);
        self
    }

    /// The place `at`, `"<room>.<place>"`.
    #[must_use]
    pub fn place(at: impl Into<String>) -> Self {
        Self {
            kind: GoalKind::Place(at.into()),
        }
    }

    /// The target `target`, resolved each step from the navigator.
    #[must_use]
    pub fn target(target: Target) -> Self {
        Self {
            kind: GoalKind::Target(target),
        }
    }

    /// The point of the freshest record of the navigator's own
    /// [`Perception`](crate::Perception) younger than `within` seconds, of
    /// `sense` when given: where it last saw, heard or was told of its
    /// quarry. It resolves while such a record lasts.
    ///
    /// # Panics
    ///
    /// When `within` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn remembered(within: f32, sense: Option<Sense>) -> Self {
        assert!(
            within.is_finite() && within > 0.0,
            "NavGoal::remembered: within must be finite and > 0 (got {within})"
        );
        Self {
            kind: GoalKind::Remembered(Remembered { within, sense }),
        }
    }

    /// The goal in a line, for inspector rows.
    fn summary(&self) -> String {
        match &self.kind {
            GoalKind::Point(at, None) => format!("point {}", point(*at)),
            GoalKind::Point(at, Some(floor)) => format!("point {} floor {floor}", point(*at)),
            GoalKind::Place(at) => format!("place {at}"),
            GoalKind::Target(target) => format!("target {}", target.summary()),
            GoalKind::Remembered(remembered) => format!("remembered {:.1}s", remembered.within),
        }
    }
}

/// A goal as a save writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct GoalData {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "optional_vec2"
    )]
    point: Option<Vec2>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    place: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    target: Option<Target>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    remembered: Option<Remembered>,
    /// A point's floor (redo 8.13).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    floor: Option<i8>,
}

impl TryFrom<GoalData> for NavGoal {
    type Error = String;

    fn try_from(data: GoalData) -> Result<Self, Self::Error> {
        if data.floor.is_some() && data.point.is_none() {
            return Err("floor: only a point goal names one".to_string());
        }
        match (data.point, data.place, data.target, data.remembered) {
            (Some(at), None, None, None) if at.is_finite() => Ok(Self {
                kind: GoalKind::Point(at, data.floor),
            }),
            (Some(at), None, None, None) => Err(format!("point: must be finite (got {at})")),
            (None, Some(at), None, None) if !at.is_empty() => Ok(Self::place(at)),
            (None, Some(_), None, None) => Err("place: must not be empty".to_string()),
            (None, None, Some(target), None) => Ok(Self::target(target)),
            (None, None, None, Some(remembered)) => Ok(Self {
                kind: GoalKind::Remembered(remembered),
            }),
            _ => Err("exactly one of `point`, `place`, `target` and `remembered`".to_string()),
        }
    }
}

impl From<NavGoal> for GoalData {
    fn from(goal: NavGoal) -> Self {
        let mut data = Self {
            point: None,
            place: None,
            target: None,
            remembered: None,
            floor: None,
        };
        match goal.kind {
            GoalKind::Point(at, floor) => {
                data.point = Some(at);
                data.floor = floor;
            }
            GoalKind::Place(at) => data.place = Some(at),
            GoalKind::Target(target) => data.target = Some(target),
            GoalKind::Remembered(remembered) => data.remembered = Some(remembered),
        }
        data
    }
}

/// A goal as a scene writes it: its target's tag names kept as written, so
/// a load's error names the field.
#[derive(Serialize, Deserialize)]
#[serde(try_from = "GoalFields")]
struct GoalDef {
    #[serde(skip_serializing_if = "Option::is_none", with = "optional_vec2")]
    point: Option<Vec2>,
    #[serde(skip_serializing_if = "Option::is_none")]
    place: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<TargetDef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    remembered: Option<Remembered>,
}

/// A goal as data writes it, before exactly one form is checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GoalFields {
    #[serde(default, with = "optional_vec2")]
    point: Option<Vec2>,
    #[serde(default)]
    place: Option<String>,
    #[serde(default)]
    target: Option<TargetDef>,
    #[serde(default)]
    remembered: Option<Remembered>,
}

impl TryFrom<GoalFields> for GoalDef {
    type Error = String;

    fn try_from(fields: GoalFields) -> Result<Self, Self::Error> {
        let forms = usize::from(fields.point.is_some())
            + usize::from(fields.place.is_some())
            + usize::from(fields.target.is_some())
            + usize::from(fields.remembered.is_some());
        if forms != 1 {
            return Err("exactly one of `point`, `place`, `target` and `remembered`".to_string());
        }
        if let Some(at) = fields.point
            && !at.is_finite()
        {
            return Err(format!("point: must be finite (got {at})"));
        }
        if fields.place.as_ref().is_some_and(String::is_empty) {
            return Err("place: must not be empty".to_string());
        }
        Ok(Self {
            point: fields.point,
            place: fields.place,
            target: fields.target,
            remembered: fields.remembered,
        })
    }
}

impl GoalDef {
    /// Checks the goal's names against the World: its target's tags, and
    /// its place against the rooms when the World holds any.
    fn check(&self, world: &World, field: &str) -> Result<(), MissingAsset> {
        if let Some(target) = &self.target {
            target.check(world, &format!("{field}.target"))?;
        }
        if let Some(at) = &self.place
            && let Some(rooms) = world
                .get_resource::<RoomRegistry>()
                .filter(|rooms| rooms.ids().next().is_some())
        {
            let field = format!("{field}.place");
            let Some((room, place)) = destination(at) else {
                return Err(MissingAsset::new(&field, "`<room>.<place>`", at));
            };
            if rooms.place(room, place).is_none() {
                return Err(MissingAsset::new(&field, "room's place", at));
            }
        }
        Ok(())
    }
}

impl From<GoalDef> for NavGoal {
    fn from(def: GoalDef) -> Self {
        match (def.point, def.place, def.target, def.remembered) {
            (Some(at), ..) => Self::point(at),
            (None, Some(at), ..) => Self::place(at),
            (None, None, Some(target), _) => Self::target(target.into()),
            (None, None, None, Some(remembered)) => Self {
                kind: GoalKind::Remembered(remembered),
            },
            (None, None, None, None) => unreachable!("checked at deserialization"),
        }
    }
}

/// A mover walked to the first of its goals that resolves (redo 8.2): each
/// step it resolves its goals in order, follows the first that resolves and
/// stands when none does. A path to it is searched on the grid of the tiles
/// under the body ([`find_path`](crate::find_path)'s rules, by its
/// `top_down_mover`'s own filter and its body's box), the searches waiting
/// in a queue served first in, first out, at most
/// [`NavBudget::searches`] a step. It searches again when its goal changes
/// or moves more than two cells, at most every `repath` seconds, when its
/// remaining path crosses a cell whose passability changed (standing,
/// halted, until the search is served), at the end of a
/// [`Bounded`](crate::NavEnd::Bounded) path, at the end of an
/// [`Unreachable`](crate::NavEnd::Unreachable) one once a cell of its grid
/// changed, and when it makes no 2 px of progress toward its waypoint in a
/// second. With no grid under it, its path is the straight line.
///
/// Each step it moves it writes its [`Intent`]'s movement, the direction to
/// its waypoint times its pace, which its `top_down_mover` takes; off,
/// standing or arrived it writes a stop once. It arrives within `arrive` of
/// the end of a complete path, or of one ending beside a goal its box
/// cannot stand on: it stops, [`arrived`](Self::arrived) reads true and the
/// cue event `arrived` is pushed at the goal, once a goal or a route's stop.
/// One on a `platformer_controller`, or beside a `steering` that is on,
/// writes nothing, warned once.
///
/// Under a [`Floors`] table it searches on its own floor (redo 8.13), and
/// a goal on another walks it to the first link of the shortest chain
/// toward the goal's room and floor, over at most 16 of them: a stair or a
/// ladder of its own room, a place whose `to` names one on another floor,
/// it takes ([`take_link`](crate::take_link)), with no `arrived`, and
/// searches again from where it lands; a door it arrives at, as without
/// floors. While its body climbs it waits. A flowing navigator stands at a
/// stair or ladder, as at a door.
///
/// Scene name `navigator`:
/// `{ "goals": [{ "target": { "nearest": { "any": ["team.player"], "range": 480 } } },
/// { "place": "maze.beat" }], "pace": 1, "arrive": 4, "repath": 0.5, "on": true }`;
/// its data form spawns an `Intent` beside it. A save keeps its goals and
/// settings, a route's next stop and whether it has arrived; not its path,
/// so a loaded navigator searches at its first step, and one that had
/// arrived stays arrived with no cue sent again.
///
/// ```
/// use glam::Vec2;
/// use tungsten_kit::{NavGoal, Navigator};
///
/// let mut guard = Navigator::new(NavGoal::point(Vec2::new(64.0, 32.0)))
///     .with_goal(NavGoal::place("maze.beat"))
///     .with_pace(0.5);
/// assert_eq!(guard.goals().len(), 2);
/// assert!(!guard.arrived() && guard.is_on());
/// guard.set_on(false);
/// assert!(!guard.is_on());
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "NavigatorSave", into = "NavigatorSave")]
pub struct Navigator {
    goals: Vec<NavGoal>,
    pace: f32,
    arrive: f32,
    repath: f32,
    on: bool,
    /// The next stop of the route it follows.
    stop: u32,
    arrived: bool,
    /// It samples a shared flow field instead of searching a path.
    flow: bool,
    /// Not saved: its path and what it searched for.
    walk: Walk,
}

/// What its last search was for.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sought {
    /// The goal's index.
    index: usize,
    /// The route's stop then.
    stop: u32,
    /// The goal's point then.
    point: Vec2,
}

/// A navigator's walk between steps: none of it saved.
#[derive(Debug, Clone, Default, PartialEq)]
// Independent marks of the walk's state, each set and cleared on its own.
#[allow(clippy::struct_excessive_bools)]
struct Walk {
    /// The path it follows.
    path: Option<NavPath>,
    /// A search was served since its goal last changed.
    searched: bool,
    /// The grid its last search ran on.
    grid: Option<u64>,
    /// That grid's cell side, px.
    cell: f32,
    /// The next waypoint.
    next: usize,
    /// What its last search was for.
    sought: Option<Sought>,
    /// Seconds since its last search.
    since: f32,
    /// It waits in the queue.
    queued: bool,
    /// A search is wanted.
    redo: bool,
    /// Its path crosses a cell that changed, or its grid went: it stands,
    /// halted, until its search is served.
    stale: bool,
    /// The goal that resolved at its last step: its index and point.
    goal: Option<(usize, Vec2)>,
    /// That goal is a door link's hop: a place of its own room whose `to`
    /// leads toward the goal's room.
    hop: bool,
    /// The hop's `to`, kept while it stands.
    hop_to: Option<String>,
    /// Flowing: the field it samples, and the one its moved goal asked for,
    /// sampled once built.
    field: Option<FieldKey>,
    wanted: Option<FieldKey>,
    /// Its last search reached its goal, or beside it.
    reachable: bool,
    /// It wrote its stop.
    still: bool,
    /// The nearest it came to its waypoint, and the seconds since.
    best: f32,
    stuck: f32,
    /// Beside a pattern (8.14): the heading and pace its last step would
    /// have written, `None` while it stands; the pattern's `path` reads it.
    heading: Option<(Vec2, f32)>,
}

impl Navigator {
    /// A navigator after `goal`, at full pace, arriving within 4 px and
    /// searching for a moving goal at most every 0.5 s.
    #[must_use]
    pub fn new(goal: NavGoal) -> Self {
        Self {
            goals: vec![goal],
            pace: 1.0,
            arrive: 4.0,
            repath: 0.5,
            on: true,
            stop: 0,
            arrived: false,
            flow: false,
            walk: Walk::default(),
        }
    }

    /// The navigator sampling a flow field toward its goal's cell, one
    /// field shared by every flowing navigator after the same cell, instead
    /// of searching a path of its own: for crowds after a shared goal, and
    /// bodiless movers, which the field alone keeps out of walls.
    #[must_use]
    pub fn with_flow(mut self) -> Self {
        self.flow = true;
        self
    }

    /// Whether it samples a flow field ([`with_flow`](Self::with_flow)).
    #[must_use]
    pub fn is_flowing(&self) -> bool {
        self.flow
    }

    /// The navigator, `goal` followed when no earlier goal resolves.
    ///
    /// # Panics
    ///
    /// When it already holds 8 goals.
    #[must_use]
    #[track_caller]
    pub fn with_goal(mut self, goal: NavGoal) -> Self {
        assert!(
            self.goals.len() < MAX_GOALS,
            "Navigator::with_goal: at most {MAX_GOALS} goals"
        );
        self.goals.push(goal);
        self
    }

    /// The navigator walking at `pace`, the share of its mover's speed.
    ///
    /// # Panics
    ///
    /// When `pace` is not finite, above 0 and at most 1.
    #[must_use]
    #[track_caller]
    pub fn with_pace(mut self, pace: f32) -> Self {
        assert!(
            pace.is_finite() && pace > 0.0 && pace <= 1.0,
            "Navigator::with_pace: pace must be finite, > 0 and <= 1 (got {pace})"
        );
        self.pace = pace;
        self
    }

    /// The navigator arriving within `arrive` px of its goal; at least half
    /// its mover's step, so the step does not leap past it.
    ///
    /// # Panics
    ///
    /// When `arrive` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_arrive(mut self, arrive: f32) -> Self {
        assert!(
            arrive.is_finite() && arrive >= 0.0,
            "Navigator::with_arrive: arrive must be finite and >= 0 (got {arrive})"
        );
        self.arrive = arrive;
        self
    }

    /// The navigator searching for a moving goal at most every `repath`
    /// seconds.
    ///
    /// # Panics
    ///
    /// When `repath` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_repath(mut self, repath: f32) -> Self {
        assert!(
            repath.is_finite() && repath > 0.0,
            "Navigator::with_repath: repath must be finite and > 0 (got {repath})"
        );
        self.repath = repath;
        self
    }

    /// Its goals, in order.
    #[must_use]
    pub fn goals(&self) -> &[NavGoal] {
        &self.goals
    }

    /// Switches it on or off; off, it writes a stop once and nothing more,
    /// and back on it searches afresh.
    pub fn set_on(&mut self, on: bool) {
        if on && !self.on {
            self.walk = Walk::default();
        }
        if !on && self.on {
            self.walk.still = false;
        }
        self.on = on;
    }

    /// Whether it walks.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Whether it has arrived at its goal: true from its arrival until its
    /// goal changes or moves on.
    #[must_use]
    pub fn arrived(&self) -> bool {
        self.arrived
    }

    /// Whether its last search reached its goal, or the cell beside a goal
    /// its box cannot stand on.
    #[must_use]
    pub fn reachable(&self) -> bool {
        self.walk.reachable
    }

    /// The waypoints left on its path, world px; empty with none.
    #[must_use]
    pub fn waypoints(&self) -> &[Vec2] {
        self.walk.path.as_ref().map_or(&[], |path| {
            &path.points()[self.walk.next.min(path.points().len())..]
        })
    }

    /// The point of the goal it followed at its last step; `None` when none
    /// resolved.
    #[must_use]
    pub fn goal_point(&self) -> Option<Vec2> {
        self.walk.goal.map(|(_, at)| at)
    }

    /// Beside a pattern: the heading and pace its last step recorded in
    /// place of its intent, `None` while it stands (8.14's `path`).
    pub(crate) fn heading(&self) -> Option<(Vec2, f32)> {
        self.walk.heading
    }

    /// The `to` of the door place it has arrived at, `"<room>.<place>"`,
    /// while it stands there: a place goal in another room walks it to the
    /// place of its own room linked toward that room, and crossing is the
    /// game's or the residents'. `None` while it has not arrived at one; a
    /// stair or ladder of its own room on its way it takes itself (redo
    /// 8.13).
    #[must_use]
    pub fn door(&self) -> Option<&str> {
        if self.arrived && self.walk.hop {
            self.walk.hop_to.as_deref()
        } else {
            None
        }
    }

    /// The flow field it samples, flowing.
    #[cfg(test)]
    pub(crate) fn field(&self) -> Option<FieldKey> {
        self.walk.field
    }

    /// Its goals replaced by `goal`, its arrival and its path cleared.
    fn replace_goal(&mut self, goal: NavGoal) {
        self.goals.clear();
        self.goals.push(goal);
        self.stop = 0;
        self.arrived = false;
        let queued = self.walk.queued;
        self.walk = Walk {
            queued,
            ..Walk::default()
        };
    }

    /// The pass radius of a waypoint, px.
    fn pass(&self) -> f32 {
        self.arrive.max(self.walk.cell * 0.25)
    }
}

/// Whether `entity`'s navigator found its goal out of reach (redo 8.2's
/// second plan, a behaviour's `go`): searching, a search served since its
/// goal last changed that found no path or one ending unreachable;
/// flowing, its centre on a cell its built field for the goal cannot
/// reach. False while it waits for a search or a field, and without a
/// navigator.
pub(crate) fn goal_unreachable(world: &World, entity: Entity) -> bool {
    let Some(navigator) = world.get::<Navigator>(entity) else {
        return false;
    };
    let walk = &navigator.walk;
    if !navigator.flow {
        return walk.searched
            && walk
                .path
                .as_ref()
                .is_none_or(|path| path.end() == NavEnd::Unreachable);
    }
    if walk.wanted.is_some() {
        return false;
    }
    let (Some(key), Some(grid_id), Some(at)) = (walk.field, walk.grid, centre(world, entity))
    else {
        return false;
    };
    let Some(grids) = world.get_resource::<NavGrids>() else {
        return false;
    };
    let Some(grid) = grids.grids.iter().find(|grid| grid.id == grid_id) else {
        return false;
    };
    grids
        .flows
        .fields
        .iter()
        .find(|field| field.key == key && field.valid)
        .is_some_and(|field| field.cost(grid.footprint_at(at, field.key.k)) == UNREACHED)
}

/// Whether `entity`'s navigator has planned since its goals last changed
/// and found none to walk to, as one on a floor no link leads toward.
pub(crate) fn goal_unresolved(world: &World, entity: Entity) -> bool {
    let unresolved = |navigator: &Navigator| {
        let walk = &navigator.walk;
        navigator.on && walk.goal.is_none() && walk.since > 0.0
    };
    world.get::<Navigator>(entity).is_some_and(unresolved)
}

/// Sends `entity`'s navigator after `goal` alone, its arrival cleared: the
/// goal takes effect at its next step, as a state machine's `go` does.
/// False when `entity` has no navigator.
pub fn navigate(world: &mut World, entity: Entity, goal: NavGoal) -> bool {
    let Some(navigator) = world.get_mut::<Navigator>(entity) else {
        return false;
    };
    navigator.replace_goal(goal);
    true
}

impl Inspectable for Navigator {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let goal = self.walk.goal.map_or_else(
            || "none".to_string(),
            |(index, _)| self.goals[index].summary(),
        );
        vec![
            ("goal", goal),
            ("on", self.on.to_string()),
            ("arrived", self.arrived.to_string()),
            ("reachable", self.walk.reachable.to_string()),
            ("waypoints", self.waypoints().len().to_string()),
        ]
    }
}

/// A navigator as a save writes it, before its values are checked.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NavigatorSave {
    goals: Vec<NavGoal>,
    pace: f32,
    arrive: f32,
    repath: f32,
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    on: bool,
    #[serde(default, skip_serializing_if = "is_zero")]
    stop: u32,
    #[serde(default, skip_serializing_if = "is_no")]
    arrived: bool,
    #[serde(default, skip_serializing_if = "Mode::is_path")]
    mode: Mode,
}

/// How a navigator finds its way, as data writes it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
    /// A path searched on the grid.
    #[default]
    Path,
    /// A shared flow field sampled.
    Flow,
}

impl Mode {
    // The reference is serde's `skip_serializing_if` signature.
    #[allow(clippy::trivially_copy_pass_by_ref)]
    fn is_path(mode: &Mode) -> bool {
        *mode == Mode::Path
    }
}

fn yes() -> bool {
    true
}

// The references are serde's `skip_serializing_if` signature.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_yes(on: &bool) -> bool {
    *on
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_no(on: &bool) -> bool {
    !*on
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(stop: &u32) -> bool {
    *stop == 0
}

impl TryFrom<NavigatorSave> for Navigator {
    type Error = String;

    fn try_from(save: NavigatorSave) -> Result<Self, Self::Error> {
        check_settings(save.goals.len(), save.pace, save.arrive, save.repath)?;
        Ok(Self {
            goals: save.goals,
            pace: save.pace,
            arrive: save.arrive,
            repath: save.repath,
            on: save.on,
            stop: save.stop,
            arrived: save.arrived,
            flow: save.mode == Mode::Flow,
            walk: Walk::default(),
        })
    }
}

impl From<Navigator> for NavigatorSave {
    fn from(navigator: Navigator) -> Self {
        Self {
            goals: navigator.goals,
            pace: navigator.pace,
            arrive: navigator.arrive,
            repath: navigator.repath,
            on: navigator.on,
            stop: navigator.stop,
            arrived: navigator.arrived,
            mode: if navigator.flow {
                Mode::Flow
            } else {
                Mode::Path
            },
        }
    }
}

/// The settings' rules: 1 to 8 goals, a pace in (0, 1], an arrival of at
/// least 0 and a repath above 0, each finite.
fn check_settings(goals: usize, pace: f32, arrive: f32, repath: f32) -> Result<(), String> {
    if goals == 0 || goals > MAX_GOALS {
        return Err(format!("goals: 1 to {MAX_GOALS} (got {goals})"));
    }
    if !(pace.is_finite() && pace > 0.0 && pace <= 1.0) {
        return Err(format!("pace: must be finite, > 0 and <= 1 (got {pace})"));
    }
    if !(arrive.is_finite() && arrive >= 0.0) {
        return Err(format!("arrive: must be finite and >= 0 (got {arrive})"));
    }
    if !(repath.is_finite() && repath > 0.0) {
        return Err(format!("repath: must be finite and > 0 (got {repath})"));
    }
    Ok(())
}

/// `components.navigator` as a scene writes it.
#[derive(Serialize, Deserialize)]
#[serde(try_from = "NavigatorFields")]
struct NavigatorDef {
    goals: Vec<GoalDef>,
    mode: Mode,
    pace: f32,
    arrive: f32,
    repath: f32,
    on: bool,
}

/// `components.navigator` before its rules are checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NavigatorFields {
    goals: Vec<GoalDef>,
    #[serde(default)]
    mode: Mode,
    #[serde(default = "full_pace", deserialize_with = "pace_field")]
    pace: f32,
    #[serde(default = "default_arrive", deserialize_with = "non_negative")]
    arrive: f32,
    #[serde(default = "default_repath", deserialize_with = "positive")]
    repath: f32,
    #[serde(default = "yes")]
    on: bool,
}

fn full_pace() -> f32 {
    1.0
}

fn default_arrive() -> f32 {
    4.0
}

fn default_repath() -> f32 {
    0.5
}

/// A pace: finite, above 0 and at most 1.
fn pace_field<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    let pace = f32::deserialize(deserializer)?;
    if pace.is_finite() && pace > 0.0 && pace <= 1.0 {
        Ok(pace)
    } else {
        Err(serde::de::Error::custom(format!(
            "must be finite, > 0 and <= 1 (got {pace})"
        )))
    }
}

impl TryFrom<NavigatorFields> for NavigatorDef {
    type Error = String;

    fn try_from(fields: NavigatorFields) -> Result<Self, Self::Error> {
        check_settings(
            fields.goals.len(),
            fields.pace,
            fields.arrive,
            fields.repath,
        )?;
        Ok(Self {
            goals: fields.goals,
            mode: fields.mode,
            pace: fields.pace,
            arrive: fields.arrive,
            repath: fields.repath,
            on: fields.on,
        })
    }
}

/// Registers the `navigator` and `door` scene components, the `nav_goal`
/// shape, the [`NavGrids`] resource, the `navigator` script probe and
/// [`NAVIGATE`] in the intent phase, after the interactor when it is
/// registered: the climbs' pass ([`take_link`](crate::take_link), redo
/// 8.13), the doors', then the navigators'. The system returns before any
/// query in a World with no navigator, no door, no door it last read shut
/// and no climb.
#[derive(Debug, Default, Clone, Copy)]
pub struct NavPlugin;

impl Plugin for NavPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        ensure_crowd(schedule, world);
        register_rows::<Navigator>(world, "Navigator");
        register_rows::<Door>(world, "Door");
        world.register_saved::<Navigator>(NAVIGATOR);
        if !world.has_resource::<NavGrids>() {
            world.insert_resource(NavGrids::default());
        }
        describe_navigator(world);
        world.register_component_with_assets(
            NAVIGATOR,
            |def: &NavigatorDef, world: &World| {
                for (i, goal) in def.goals.iter().enumerate() {
                    goal.check(world, &format!("goals.{i}"))?;
                }
                Ok(())
            },
            |def: NavigatorDef, _: &SpawnContext<'_>| {
                let mut goals = def.goals.into_iter().map(NavGoal::from);
                let mut navigator = Navigator::new(goals.next().expect("checked: a goal"))
                    .with_pace(def.pace)
                    .with_arrive(def.arrive)
                    .with_repath(def.repath);
                for goal in goals {
                    navigator = navigator.with_goal(goal);
                }
                if def.mode == Mode::Flow {
                    navigator = navigator.with_flow();
                }
                navigator.set_on(def.on);
                (navigator, Intent::default())
            },
        );
        world.register_component_with_assets(
            DOOR,
            |door: &Door, world: &World| door.open_condition().check(world, "open"),
            |door: Door, _: &SpawnContext<'_>| (door,),
        );
        register_probe(world);
        let mut runner = Runner::default();
        schedule.add(
            Phase::Intent.stage(),
            Phase::Intent
                .join(system(NAVIGATE, move |world: &mut World| runner.run(world)))
                .after_if_present(INTERACT),
        );
    }
}

/// The components' and the goal's descriptions.
fn describe_navigator(world: &mut World) {
    describe_target(world);
    describe_door(world);
    describe(
        world,
        ComponentDescription::new(
            NAVIGATOR,
            "Walks its `top_down_mover` to the first of its goals that resolves, by paths on the grid of the tiles under it, round walls, searching again as its goal moves or the walls change; arrives once a goal, pushing `arrived`.",
        )
        .field(FieldDescription::new(
            "goals",
            FieldType::List(Box::new(FieldType::Shape(NAV_GOAL))),
            "1 to 8 goals in order: each step the first that resolves is followed, and with none it stands",
        ))
        .field(
            FieldDescription::new(
                "mode",
                FieldType::Enum(&["path", "flow"]),
                "a path searched on the grid, or a flow field toward its goal's cell sampled, one shared by every flowing navigator after that cell",
            )
            .default("\"path\""),
        )
        .field(
            FieldDescription::new(
                "pace",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Inclusive(1.0),
                },
                "the share of its mover's speed it walks at",
            )
            .default("1.0"),
        )
        .field(
            FieldDescription::new(
                "arrive",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "world pixels from its path's end within which it arrives; at least half its mover's step",
            )
            .default("4.0"),
        )
        .field(
            FieldDescription::new(
                "repath",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "seconds at least between searches for a goal that moves",
            )
            .default("0.5"),
        )
        .field(
            FieldDescription::new(
                "on",
                FieldType::Bool,
                "whether it walks; off, it writes a stop once and nothing more",
            )
            .default("true"),
        )
        .genre(TOP_DOWN)
        .genre(RPG)
        .genre(SHOOTER)
        .genre(ARPG)
        .genre(SIM)
        .sample(r#"{ "goals": [{ "point": [64, 32] }] }"#)
        .roundtrip(round_trip::<NavigatorDef>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            NAV_GOAL,
            "Where a navigator goes: a world point, a room's place or a target.",
        )
        .one_of()
        .field(FieldDescription::new("point", FieldType::Vec2, "a world point"))
        .field(FieldDescription::new(
            "place",
            FieldType::Text,
            "`<room>.<place>`: a point, an area's centre or a route's stops in turn; it resolves while the navigator stands in the room; the load checks it against the World's rooms when it holds any",
        ))
        .field(FieldDescription::new(
            "target",
            FieldType::Shape(TARGET_SHAPE),
            "a target resolved each step from the navigator; the load checks its tags",
        ))
        .field(FieldDescription::new(
            "remembered",
            FieldType::Shape(REMEMBERED_GOAL),
            "the freshest record of its own `perception` younger than `within`: where it last sensed its quarry",
        ))
        .sample(r#"{ "point": [64, 32] }"#)
        .roundtrip(round_trip::<GoalDef>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            REMEMBERED_GOAL,
            "A navigator's goal in its perception's memory: the freshest record younger than `within`, of `sense` when given.",
        )
        .field(FieldDescription::new(
            "within",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "seconds: a record older than this does not resolve",
        ))
        .field(
            FieldDescription::new(
                "sense",
                FieldType::Enum(&["seen", "heard", "told"]),
                "the sense its record came by; any when left out",
            )
            .default("null"),
        )
        .sample(r#"{ "within": 6 }"#)
        .roundtrip(round_trip::<Remembered>),
    );
}

/// The `navigator` probe: the first entity holding a tag, with its
/// navigator's goal, arrival, reach and waypoints.
fn register_probe(world: &mut World) {
    if world
        .get_resource::<ScriptHooks>()
        .is_some_and(|hooks| hooks.has_probe(NAVIGATOR))
    {
        return;
    }
    world.add_script_probe(
        NAVIGATOR,
        "The first entity holding `{\"tag\": t}` with a navigator: `{goal: [x, y], arrived, reachable, waypoints: [[x, y], ..]}`, `goal` null when none resolves; null for none.",
        |world, args| {
            let tag = args
                .get("tag")
                .and_then(Value::as_str)
                .ok_or("`tag` is required")?;
            let found = world
                .query::<(Entity, &Tags, &Navigator)>()
                .filter(|(_, tags, _)| tags.has(tag))
                .min_by_key(|(entity, _, _)| entity.id());
            Ok(found.map_or(Value::Null, |(_, _, navigator)| {
                let waypoints: Vec<[f32; 2]> = navigator
                    .waypoints()
                    .iter()
                    .map(|at| [at.x, at.y])
                    .collect();
                json!({
                    "goal": navigator.goal_point().map(|at| [at.x, at.y]),
                    "arrived": navigator.arrived(),
                    "reachable": navigator.reachable(),
                    "waypoints": waypoints,
                })
            }))
        },
    );
}

/// Why a navigator writes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Refusal {
    /// It stands on a platformer controller: the walker is the platform way.
    Platformer,
    /// A steering that is on drives its mover.
    Steered,
    /// It has no `Intent` to write.
    NoIntent,
}

impl Refusal {
    fn why(self) -> &'static str {
        match self {
            Refusal::Platformer => {
                "on a platformer_controller, which a walker drives instead; it writes nothing"
            }
            Refusal::Steered => {
                "beside a steering that is on, which its mover follows; it writes nothing"
            }
            Refusal::NoIntent => "no Intent beside it to write; it writes nothing",
        }
    }
}

/// The system's state between steps.
#[derive(Default)]
struct Runner {
    /// The step's navigators, in the World's order.
    entities: Vec<Entity>,
    /// Each one's slow factor, read once a pass (`slows[at]` for
    /// `entities[at]`); empty when every factor is 1 ([`slowed_each`]).
    slows: Vec<f32>,
    /// The step's sort keys beside their entities, kept ([`Order::sort`]).
    keys: OrderKeys,
    resolver: Resolver,
    warned: HashSet<(Entity, Refusal)>,
    /// The step's doors, in the World's order, and the shut ones' boxes.
    doors: Vec<Entity>,
    shut: Vec<DoorBox>,
    /// The doors refused, each warned once.
    refused_doors: HashSet<Entity>,
    /// The step's climbers (redo 8.13).
    climbers: Vec<Entity>,
    /// The World holds a `Floors` table this step.
    floored: bool,
    /// A body climbs after the climbs' pass.
    climbing: bool,
}

impl Runner {
    fn run(&mut self, world: &mut World) {
        let doors_shut = world
            .get_resource::<NavGrids>()
            .is_some_and(|grids| !grids.doors.is_empty());
        let navigating = world.has_any::<Navigator>() || world.has_any::<Door>() || doors_shut;
        let climbing = world.has_any::<Climb>();
        if !(navigating || climbing) {
            return;
        }
        let dt = step_dt(world);
        if dt <= 0.0 {
            return;
        }
        if climbing {
            pass_climbs(world, &mut self.climbers, dt);
        }
        if !navigating {
            return;
        }
        self.climbing = climbing && world.has_any::<Climb>();
        self.floored = world.has_resource::<Floors>();
        if !world.has_resource::<AiQueue>() {
            // Its plugin's queue gone: one of its own, so searches wait.
            world.insert_resource(AiQueue::default());
        }
        let Some(grids) = world.get_resource_mut::<NavGrids>() else {
            return;
        };
        let mut grids = std::mem::take(grids);
        let budget = world
            .get_resource::<NavBudget>()
            .copied()
            .unwrap_or_default();
        grids.refresh(world);
        grids.update_all(world);
        pass_doors(
            world,
            &mut grids,
            &mut self.doors,
            &mut self.shut,
            &mut self.refused_doors,
        );
        grids.flows.clock += 1;
        grids.invalidate_fields();
        let order = order_of(world);
        self.entities.clear();
        self.entities.extend(
            world
                .query::<(Entity, &Navigator)>()
                .map(|(entity, _)| entity),
        );
        order.sort(&mut self.entities, &mut self.keys);
        Stopped::of(world).drop_from(&mut self.entities);
        if self.climbing {
            // A climbing navigator waits for its crossing (redo 8.13).
            self.entities.retain(|&entity| !world.has::<Climb>(entity));
        }
        // Nothing the plans do moves a band or the detail.
        slowed_each(world, &self.entities, &mut self.slows);
        self.resolver.begin();
        for at in 0..self.entities.len() {
            let entity = self.entities[at];
            let slow = self.slows.get(at).copied().unwrap_or(1.0);
            self.plan(world, &mut grids, entity, dt, slow);
        }
        serve(world, &mut grids, budget, self.climbing);
        grids.build_fields(budget.fields());
        for at in 0..self.entities.len() {
            let entity = self.entities[at];
            if world
                .get::<Navigator>(entity)
                .is_some_and(|navigator| navigator.flow)
            {
                self.walk_flow(world, &mut grids, entity);
            } else {
                self.walk(world, entity, dt);
            }
        }
        grids.end_pass();
        *world.resource_mut::<NavGrids>() = grids;
    }

    /// Why `entity`'s navigator writes nothing, warned once; `None` when it
    /// may.
    fn refused(&mut self, world: &World, entity: Entity) -> Option<Refusal> {
        let refusal = if world.has::<PlatformerController>(entity) {
            Refusal::Platformer
        } else if world.get::<Steering>(entity).is_some_and(Steering::is_on) {
            Refusal::Steered
        } else if !world.has::<Intent>(entity) {
            Refusal::NoIntent
        } else {
            return None;
        };
        if self.warned.insert((entity, refusal)) {
            log::warn!("Navigator on {entity:?}: {}", refusal.why());
        }
        Some(refusal)
    }

    /// The step's goal resolved, and a search queued when one is wanted;
    /// `slow` its factor ([`slowed_each`]).
    fn plan(
        &mut self,
        world: &mut World,
        grids: &mut NavGrids,
        entity: Entity,
        dt: f32,
        slow: f32,
    ) {
        let Some(navigator) = world.get::<Navigator>(entity) else {
            return;
        };
        if !navigator.on || self.refused(world, entity).is_some() {
            return;
        }
        if navigator.flow {
            self.plan_flow(world, grids, entity, dt, slow);
            return;
        }
        let Some(centre) = centre(world, entity) else {
            return;
        };
        let resolved = self.resolve(world, navigator, entity, centre);
        // The hop's `to`, copied only when it changes.
        let hop_to = match resolved.and_then(|resolved| resolved.hop) {
            Some(to) if navigator.walk.hop_to.as_deref() != Some(to) => Some(Some(to.to_owned())),
            Some(_) => None,
            None => Some(None),
        };
        let resolved =
            resolved.map(|resolved| (resolved.index, resolved.point, resolved.hop.is_some()));
        // A far navigator's moving goal waits `slow` times longer.
        #[cfg(test)]
        check_slowed(world, entity, slow);
        let key = order_of(world).key(entity);
        let navigator = world.get_mut::<Navigator>(entity).unwrap();
        let stop = navigator.stop;
        let (repath, pass) = (navigator.repath * slow, navigator.pass());
        let walk = &mut navigator.walk;
        if let Some(hop_to) = hop_to {
            walk.hop_to = hop_to;
        }
        walk.goal = resolved.map(|(index, at, _)| (index, at));
        walk.hop = resolved.is_some_and(|(_, _, hop)| hop);
        walk.since += dt;
        let Some((index, at, _)) = resolved else {
            return;
        };
        let mut redo = walk.redo || !walk.searched;
        if let Some(sought) = walk.sought {
            if sought.index != index || sought.stop != stop {
                redo = true;
            }
            if sought.point.distance(at) > MOVED_CELLS * walk.cell && walk.since >= repath {
                redo = true;
            }
        }
        if walk.searched {
            match walk.grid.map(|id| grids.grid(id)) {
                // Its grid went: the terrain under it is another's.
                Some(None) => {
                    redo = true;
                    walk.stale = walk.path.is_some();
                }
                Some(Some(grid)) if grid.replaced => {
                    redo = true;
                    walk.stale = walk.path.is_some();
                }
                Some(Some(grid)) if !grid.changed.is_empty() => match &walk.path {
                    Some(path) => {
                        let rest = &path.points()[walk.next.min(path.points().len())..];
                        if path.meets(&grid.changed)
                            && grid.crosses(centre, rest, path.half, &grid.changed)
                        {
                            redo = true;
                            walk.stale = true;
                        } else if !arrives_by(path.end(), walk.hop)
                            && path.end() != NavEnd::Bounded
                            && at_end(path, walk.next, centre, pass)
                        {
                            // Standing at an end that does not arrive: an
                            // unreachable one, or a hop's door place it
                            // cannot stand on.
                            redo = true;
                        }
                    }
                    // A search that found no path tries again.
                    None => redo = true,
                },
                _ => {}
            }
        }
        if let Some(path) = &walk.path
            && path.end() == NavEnd::Bounded
            && at_end(path, walk.next, centre, pass)
        {
            redo = true;
        }
        walk.redo = redo;
        if redo && !walk.queued {
            walk.queued = true;
            if let Some(queue) = world.get_resource_mut::<AiQueue>() {
                queue.push(AiWork::Search, entity, key);
            }
        }
    }

    /// The first of `navigator`'s goals that resolves for `entity` at
    /// `centre`: its index, its point and, for a place in another room or a
    /// goal on another floor (redo 8.13), the link's `to` its point is the
    /// hop of.
    fn resolve<'w>(
        &mut self,
        world: &'w World,
        navigator: &Navigator,
        entity: Entity,
        centre: Vec2,
    ) -> Option<Resolved<'w>> {
        // Under a table its floor, from which a goal on another is walked
        // to by the links toward it (redo 8.13).
        let floor = self.floored.then(|| floor_of(world, entity));
        navigator
            .goals
            .iter()
            .enumerate()
            .find_map(|(index, goal)| {
                let (point, on) = match &goal.kind {
                    GoalKind::Point(at, on) => (*at, *on),
                    GoalKind::Place(at) => {
                        let (point, hop) = place_point(world, at, navigator.stop, centre, floor)?;
                        return Some(Resolved { index, point, hop });
                    }
                    GoalKind::Target(target) => {
                        let (found, at) =
                            self.resolver
                                .resolve(world, target, entity, centre, Measure::Now)?;
                        let on = found
                            .filter(|_| floor.is_some())
                            .map(|found| floor_of(world, found));
                        (at, on)
                    }
                    GoalKind::Remembered(remembered) => {
                        let perception = world.get::<Perception>(entity)?;
                        if floor.is_some() {
                            let record = recalled(perception, *remembered)?;
                            (record.point(), Some(record.floor()))
                        } else {
                            let at = perception.recall(remembered.within, remembered.sense)?;
                            (at, None)
                        }
                    }
                };
                match (floor, on) {
                    (Some(floor), Some(on)) if on != floor => {
                        let (point, hop) = link_toward(world, centre, floor, point, on)?;
                        Some(Resolved {
                            index,
                            point,
                            hop: Some(hop),
                        })
                    }
                    _ => Some(Resolved {
                        index,
                        point,
                        hop: None,
                    }),
                }
            })
    }

    /// A flowing navigator's step: its goal resolved to a cell of the grid
    /// under it, the field for that cell its key, asked for while it is not
    /// built; a goal that moved cell asks for its new field at most every
    /// `repath` seconds and keeps sampling the old until the new is built.
    fn plan_flow(
        &mut self,
        world: &mut World,
        grids: &mut NavGrids,
        entity: Entity,
        dt: f32,
        slow: f32,
    ) {
        let Some(centre) = centre(world, entity) else {
            return;
        };
        let navigator = world.get::<Navigator>(entity).unwrap();
        let resolved = self
            .resolve(world, navigator, entity, centre)
            .map(|resolved| (resolved.index, resolved.point, resolved.hop.is_some()));
        let size = body_size(world, entity);
        let sight = Sight::of(&mover_filter(world, entity));
        // The grid under it, and the goal's cell on it.
        let under = resolved.and_then(|(_, at, _)| {
            let found = grids.grid_at(world, centre, sight)?;
            let grid = &grids.grids[found];
            let k = footprint(size, grid.cell);
            let goal = grid
                .cell_under(at)
                .and_then(|_| grid.snap(grid.footprint_at(at, k), k))
                .map(|goal| FieldKey {
                    grid: grid.id,
                    goal: goal as u32,
                    k,
                });
            Some((grid.id, grid.cell.max_element(), goal))
        });
        #[cfg(test)]
        check_slowed(world, entity, slow);
        let navigator = world.get_mut::<Navigator>(entity).unwrap();
        let repath = navigator.repath * slow;
        let walk = &mut navigator.walk;
        walk.goal = resolved.map(|(index, at, _)| (index, at));
        walk.hop = resolved.is_some_and(|(_, _, hop)| hop);
        walk.since += dt;
        match under {
            // Off every grid: straight at the goal.
            None => {
                walk.grid = None;
                walk.field = None;
                walk.wanted = None;
            }
            Some((grid, cell, key)) => {
                walk.grid = Some(grid);
                walk.cell = cell;
                match (key, walk.field) {
                    (None, _) => {
                        walk.field = None;
                        walk.wanted = None;
                    }
                    (Some(key), None) => {
                        walk.field = Some(key);
                        walk.wanted = None;
                        walk.since = 0.0;
                    }
                    (Some(key), Some(current)) if key == current => walk.wanted = None,
                    (Some(key), Some(current)) => {
                        if current.grid != key.grid || current.k != key.k {
                            walk.field = Some(key);
                            walk.wanted = None;
                            walk.since = 0.0;
                        } else if walk.wanted != Some(key) && walk.since >= repath {
                            walk.wanted = Some(key);
                            walk.since = 0.0;
                        }
                    }
                }
            }
        }
        if let Some(wanted) = walk.wanted {
            if grids.flows.ready(wanted) {
                walk.field = Some(wanted);
                walk.wanted = None;
                navigator.arrived = false;
            } else {
                grids.flows.ask(wanted);
            }
        }
        if let Some(key) = navigator.walk.field
            && !grids.flows.ready(key)
        {
            grids.flows.ask(key);
        }
    }

    /// A flowing navigator's move: down its field from the footprint's
    /// cell, ties in a fixed order; on its goal's cell straight at the goal
    /// when the field is its present goal's and the box fits there, else
    /// it stands there; off every grid straight at the goal. It arrives
    /// within `arrive` of the goal, straight and by the field. With its
    /// field not built, or stale, or on an unreached cell, it stands,
    /// halted.
    fn walk_flow(&mut self, world: &mut World, grids: &mut NavGrids, entity: Entity) {
        let Some(navigator) = world.get::<Navigator>(entity) else {
            return;
        };
        if !navigator.on {
            if !navigator.walk.still {
                stand(world, entity, false);
            }
            return;
        }
        if self.refused(world, entity).is_some() {
            return;
        }
        let Some(centre) = centre(world, entity) else {
            return;
        };
        let navigator = world.get::<Navigator>(entity).unwrap();
        let Some((_, goal)) = navigator.walk.goal else {
            if !navigator.walk.still {
                stand(world, entity, false);
            }
            return;
        };
        if navigator.arrived {
            if !navigator.walk.still {
                stand(world, entity, false);
            }
            return;
        }
        let (arrive, pace) = (navigator.arrive, navigator.pace);
        let size = body_size(world, entity);
        // Where it heads, `None` to stand halted, and whether it arrives.
        let (toward, arrives, reachable) = match navigator.walk.grid {
            None => {
                let there = centre.distance(goal) <= arrive;
                (Some(goal), there, true)
            }
            Some(grid_id) => {
                let present = navigator.walk.wanted.is_none();
                let NavGrids {
                    grids: list, flows, ..
                } = grids;
                let grid = list.iter().find(|grid| grid.id == grid_id);
                let sampled = navigator.walk.field.and_then(|key| {
                    let grid = grid?;
                    let field = flows.sample(key)?;
                    field.valid.then_some((grid, field))
                });
                match sampled {
                    None => (None, false, navigator.walk.reachable),
                    Some((grid, field)) => {
                        let k = field.key.k;
                        let cell = grid.footprint_at(centre, k);
                        // Within `arrive` of the goal, straight and by the
                        // field, a cell's slack: a crowd of bodies round
                        // one goal arrives, one across a wall does not.
                        let side = grid.cell.max_element();
                        let by_field = f32::from(field.cost(cell)) / 10.0 * side;
                        let near = field.cost(cell) != UNREACHED
                            && centre.distance(goal) <= arrive
                            && by_field <= arrive + side;
                        if near && present {
                            (None, true, true)
                        } else if cell == field.key.goal as usize {
                            let half = size.min(grid.cell * f32::from(k)) * 0.5;
                            if present && grid.sweep(goal, goal, half, None) {
                                (Some(goal), centre.distance(goal) <= arrive, true)
                            } else {
                                (None, true, true)
                            }
                        } else if field.cost(cell) == UNREACHED {
                            (None, false, false)
                        } else {
                            match field.next(grid, cell) {
                                Some(next) => (Some(grid.footprint_centre(next, k)), false, true),
                                None => (None, false, false),
                            }
                        }
                    }
                }
            }
        };
        let navigator = world.get_mut::<Navigator>(entity).unwrap();
        navigator.walk.reachable = reachable;
        if arrives {
            navigator.arrived = true;
            if cue_named(world, entity, ARRIVED) {
                push_kit_cue(world, KitCue::about(ARRIVED, entity, goal));
            }
            stand(world, entity, false);
            return;
        }
        let Some(toward) = toward else {
            stand(world, entity, true);
            return;
        };
        navigator.walk.still = false;
        let distance = centre.distance(toward);
        let direction = if distance > 0.0 {
            (toward - centre) / distance
        } else {
            Vec2::ZERO
        };
        head(world, entity, direction, pace);
    }

    /// The step's move: toward its waypoint, or a stop.
    fn walk(&mut self, world: &mut World, entity: Entity, dt: f32) {
        let Some(navigator) = world.get::<Navigator>(entity) else {
            return;
        };
        if !navigator.on {
            if !navigator.walk.still {
                stand(world, entity, false);
            }
            return;
        }
        if self.refused(world, entity).is_some() {
            return;
        }
        let Some(centre) = centre(world, entity) else {
            return;
        };
        let navigator = world.get::<Navigator>(entity).unwrap();
        if navigator.walk.stale {
            stand(world, entity, true);
            return;
        }
        let (Some(path), Some((_, goal))) = (&navigator.walk.path, navigator.walk.goal) else {
            if !navigator.walk.still {
                stand(world, entity, false);
            }
            return;
        };
        if navigator.arrived {
            if !navigator.walk.still {
                stand(world, entity, false);
            }
            return;
        }
        let points = path.points();
        let last = points.len() - 1;
        let pass = navigator.pass();
        let mut next = navigator.walk.next.min(last);
        while next < last && centre.distance(points[next]) <= pass {
            next += 1;
        }
        let target = points[next];
        let distance = centre.distance(target);
        let end = path.end();
        let hop = navigator.walk.hop;
        let arrives = arrives_by(end, hop);
        let (arrive, pace) = (navigator.arrive, navigator.pace);
        let moved_on = next != navigator.walk.next;
        let route = if hop {
            None
        } else {
            place_route(world, navigator)
        };
        if next == last && arrives && distance <= arrive {
            // A stair or ladder of its own room: taken, and it searches
            // again from where it lands (redo 8.13).
            if hop && self.floored && take_hop(world, entity, centre) {
                return;
            }
            let navigator = world.get_mut::<Navigator>(entity).unwrap();
            navigator.walk.next = next;
            match route {
                // On to the next stop, standing until its search is served.
                Some(stops) => {
                    navigator.stop = (navigator.stop + 1) % stops;
                    navigator.walk.path = None;
                    navigator.walk.searched = false;
                }
                None => navigator.arrived = true,
            }
            if cue_named(world, entity, ARRIVED) {
                push_kit_cue(world, KitCue::about(ARRIVED, entity, goal));
            }
            stand(world, entity, false);
            return;
        }
        if next == last && distance <= pass && !arrives {
            // The end of a bounded path searches on, one that does not
            // arrive stands: either way it stops here.
            let navigator = world.get_mut::<Navigator>(entity).unwrap();
            navigator.walk.next = next;
            if !navigator.walk.still {
                stand(world, entity, false);
            }
            return;
        }
        let navigator = world.get_mut::<Navigator>(entity).unwrap();
        let walk = &mut navigator.walk;
        walk.next = next;
        walk.still = false;
        if moved_on || walk.best <= 0.0 || distance < walk.best - PROGRESS {
            walk.best = distance;
            walk.stuck = 0.0;
        } else {
            walk.stuck += dt;
            if walk.stuck >= STUCK {
                walk.redo = true;
                walk.stuck = 0.0;
                walk.best = distance;
            }
        }
        let direction = if distance > 0.0 {
            (target - centre) / distance
        } else {
            Vec2::ZERO
        };
        head(world, entity, direction, pace);
    }
}

/// Writes `entity`'s move toward `direction` at `pace`: its intent, or
/// beside a pattern that steers the heading the pattern's `path` reads
/// (8.14).
fn head(world: &mut World, entity: Entity, direction: Vec2, pace: f32) {
    if steers(world, entity) {
        if let Some(navigator) = world.get_mut::<Navigator>(entity) {
            navigator.walk.heading = Some((direction, pace));
        }
    } else if let Some(intent) = world.get_mut::<Intent>(entity) {
        intent.set_movement(direction * pace);
    }
}

/// Whether a path ending `end` arrives: a complete one, or one beside a
/// goal its box cannot stand on, but for a door link's hop, which arrives
/// on its own cell alone.
fn arrives_by(end: NavEnd, hop: bool) -> bool {
    end == NavEnd::Complete || (end == NavEnd::Near && !hop)
}

/// A goal resolved: its index, its point and the `to` of the door link its
/// point is the hop of.
#[derive(Clone, Copy)]
struct Resolved<'w> {
    index: usize,
    point: Vec2,
    hop: Option<&'w str>,
}

/// Whether a navigator at `centre` on `path`, its next waypoint `next`,
/// stands at the path's end.
fn at_end(path: &NavPath, next: usize, centre: Vec2, pass: f32) -> bool {
    let points = path.points();
    next + 1 >= points.len() && centre.distance(points[points.len() - 1]) <= pass
}

/// Writes `entity`'s stop: a zero movement, and with `halt` its mover's
/// kept velocity zeroed too, so it stops at once.
fn stand(world: &mut World, entity: Entity, halt: bool) {
    // Beside a pattern that steers it records no heading and writes
    // nothing: the pattern steers.
    let patterned = steers(world, entity);
    if !patterned {
        if let Some(intent) = world.get_mut::<Intent>(entity) {
            intent.set_movement(Vec2::ZERO);
        }
        if halt && let Some(mover) = world.get_mut::<TopDownMover>(entity) {
            mover.halt();
        }
    }
    if let Some(navigator) = world.get_mut::<Navigator>(entity) {
        navigator.walk.still = true;
        navigator.walk.heading = None;
    }
}

/// Serves the search lane of the AI's queue in its order, at most the
/// budget's searches or, under a step cap, the lane's share; while a body
/// climbs (`climbing`), a climbing navigator's search is dropped, searched
/// again from where its climb puts it (redo 8.13).
fn serve(world: &mut World, grids: &mut NavGrids, budget: NavBudget, climbing: bool) {
    let Some(allowance) = world.get_resource::<AiQueue>().map(|queue| {
        queue
            .allowance(AiWork::Search, Some(budget.searches()))
            .unwrap_or(budget.searches())
    }) else {
        return;
    };
    order_lane(world, AiWork::Search);
    let mut served = 0;
    while served < allowance {
        let Some(entity) = world.resource_mut::<AiQueue>().pop(AiWork::Search) else {
            break;
        };
        let Some(navigator) = world.get::<Navigator>(entity) else {
            continue;
        };
        if !navigator.walk.queued {
            // Stale: its navigator replaced or switched back on since.
            continue;
        }
        if climbing && world.has::<Climb>(entity) {
            world.get_mut::<Navigator>(entity).unwrap().walk.queued = false;
            continue;
        }
        let goal = navigator.walk.goal;
        let (on, stop) = (navigator.on, navigator.stop);
        let (Some((index, at)), true, Some(centre)) = (goal, on, centre(world, entity)) else {
            if let Some(navigator) = world.get_mut::<Navigator>(entity) {
                navigator.walk.queued = false;
            }
            continue;
        };
        let size = body_size(world, entity);
        let sight = Sight::of(&mover_filter(world, entity));
        let (path, grid, cell) = match grids.grid_at(world, centre, sight) {
            Some(found) => {
                let grid = &mut grids.grids[found];
                (
                    grid.search(centre, at, size, budget.nodes()),
                    Some(grid.id),
                    grid.cell.max_element(),
                )
            }
            None => (Some(NavPath::straight(at)), None, NO_GRID_CELL),
        };
        grids.searches += 1;
        served += 1;
        // A bounded search that ends within two cells of its start made no
        // progress: as good as unreachable.
        let path = path.map(|path| {
            let last = *path.points().last().unwrap();
            if path.end() == NavEnd::Bounded && last.distance(centre) <= MOVED_CELLS * cell {
                path.ending(NavEnd::Unreachable)
            } else {
                path
            }
        });
        let navigator = world.get_mut::<Navigator>(entity).unwrap();
        let hop = navigator.walk.hop;
        let reachable = path
            .as_ref()
            .is_some_and(|path| arrives_by(path.end(), hop));
        // It stays arrived only where the new path would arrive it.
        navigator.arrived = navigator.arrived
            && path.as_ref().is_some_and(|path| {
                arrives_by(path.end(), hop)
                    && path.points().last().unwrap().distance(centre) <= navigator.arrive
            });
        let walk = &mut navigator.walk;
        walk.path = path;
        walk.searched = true;
        walk.grid = grid;
        walk.cell = cell;
        walk.next = 0;
        walk.sought = Some(Sought {
            index,
            stop,
            point: at,
        });
        walk.since = 0.0;
        walk.queued = false;
        walk.redo = false;
        walk.stale = false;
        walk.reachable = reachable;
        walk.best = 0.0;
        walk.stuck = 0.0;
    }
    if served > 0 {
        world
            .resource_mut::<AiQueue>()
            .count(AiWork::Search, served);
    }
}

/// Frees every navigator's waiting search, the search lane emptied by a
/// restore: each queues again at its next pass.
pub(crate) fn unqueue_searches(world: &mut World) {
    if !world.has_any::<Navigator>() {
        return;
    }
    for navigator in world.query_mut::<&mut Navigator>() {
        navigator.walk.queued = false;
    }
}

/// The centre a navigator walks by: its collider's on its body, else its
/// point.
fn centre(world: &World, entity: Entity) -> Option<Vec2> {
    if let (Some(position), Some(collider)) =
        (world.get::<Position>(entity), world.get::<Collider>(entity))
        && world.has::<RigidBody>(entity)
    {
        return Some(collider.center(position.0));
    }
    point_of(world, entity)
}

/// The box a navigator's body fills: its collider's on its body, none
/// without one.
pub(crate) fn body_size(world: &World, entity: Entity) -> Vec2 {
    if !world.has::<RigidBody>(entity) {
        return Vec2::ZERO;
    }
    world
        .get::<Collider>(entity)
        .map_or(Vec2::ZERO, |collider| collider.shape.half_extents() * 2.0)
}

/// What a navigator's mover casts against: its top-down mover's filter on
/// a body, the default for a bodiless mover, which casts nothing; under a
/// [`Floors`](tungsten_core::Floors) table, narrowed to its floor (redo
/// 8.13), so each floor's movers search their own floor's grids.
pub(crate) fn mover_filter(world: &World, entity: Entity) -> SpatialFilter {
    let filter = if world.has::<RigidBody>(entity) {
        world
            .get::<TopDownMover>(entity)
            .map_or_else(SpatialFilter::new, TopDownMover::filter)
    } else {
        SpatialFilter::new()
    };
    floor_filter(world, entity, filter)
}

/// Place `at`'s point in world px, its route's stop `stop`, for a
/// navigator at `centre`, on `floor` under a [`Floors`] table: on the
/// place's room's live placement and floor, the place itself; else the hop
/// toward it ([`first_hop`]) with its `to`; `None` off every live room or
/// with no way linked.
fn place_point<'w>(
    world: &'w World,
    at: &str,
    stop: u32,
    centre: Vec2,
    floor: Option<i8>,
) -> Option<(Vec2, Option<&'w str>)> {
    let (room, place) = destination(at)?;
    let rooms = world.get_resource::<RoomRegistry>()?;
    let (here, origin) = room_under(world, rooms, centre)?;
    let goal = rooms.place(room, place);
    // Under a table the goal's floor: its place's, 0 for one the rooms
    // lack (redo 8.13).
    let on = floor.map(|_| goal.map_or(0, |goal| goal.floor));
    if here == room {
        let goal = goal?;
        if on == floor {
            return Some((origin + place_spot(&goal.shape, stop)?, None));
        }
    }
    let (_, hop) = first_hop(
        rooms,
        (here, floor.unwrap_or(0)),
        (room, on.unwrap_or(0)),
        floor.is_some(),
    )?;
    Some((origin + place_spot(&hop.shape, 0)?, hop.to.as_deref()))
}

/// A place's spot in its room's px, its route's stop `stop`: a point
/// itself, an area its centre; `None` for a route with no stop.
pub(crate) fn place_spot(shape: &PlaceShape, stop: u32) -> Option<Vec2> {
    match shape {
        PlaceShape::Point(point) => Some(*point),
        PlaceShape::Rect { min, size } => Some(*min + *size * 0.5),
        PlaceShape::Route(stops) if !stops.is_empty() => Some(stops[stop as usize % stops.len()]),
        _ => None,
    }
}

/// The link toward `point` on floor `on` for a navigator at `centre` on
/// `floor` (redo 8.13): the first hop of the shortest chain of links from
/// the room under it to the room whose live placement holds the point,
/// with its spot in world px and its `to`.
fn link_toward(
    world: &World,
    centre: Vec2,
    floor: i8,
    point: Vec2,
    on: i8,
) -> Option<(Vec2, &str)> {
    let rooms = world.get_resource::<RoomRegistry>()?;
    let (here, origin) = room_under(world, rooms, centre)?;
    let (there, _) = room_under(world, rooms, point)?;
    let (_, hop) = first_hop(rooms, (here, floor), (there, on), true)?;
    Some((origin + place_spot(&hop.shape, 0)?, hop.to.as_deref()?))
}

/// The freshest record of `perception` younger than `remembered`'s
/// seconds, of its sense when given, as [`Perception::recall`] reads it:
/// under a table its floor too (redo 8.13).
fn recalled(perception: &Perception, remembered: Remembered) -> Option<&Recall> {
    perception
        .memory()
        .iter()
        .filter(|record| {
            record.age() < remembered.within
                && remembered.sense.is_none_or(|sense| record.sense() == sense)
        })
        .min_by(|a, b| a.age().total_cmp(&b.age()))
}

/// At its hop's end, a stair or ladder of its own room taken (redo 8.13):
/// the place of the room under `centre` on its floor whose `to` is its
/// hop's; it stands, halted, while it climbs. False for a door, whose
/// crossing is the game's or the residents'.
fn take_hop(world: &mut World, entity: Entity, centre: Vec2) -> bool {
    let link = world
        .get::<Navigator>(entity)
        .and_then(|navigator| navigator.walk.hop_to.as_deref())
        .and_then(|to| link_of(world, centre, floor_of(world, entity), to))
        .map(|(room, id)| (room.to_owned(), id.to_owned()));
    let Some((room, id)) = link else {
        return false;
    };
    if take_link_at(world, entity, &room, &id).is_err() {
        return false;
    }
    stand(world, entity, true);
    true
}

/// The stair or ladder of the room under `centre` on `floor` whose `to` is
/// `to`, a place of the same room: its room and ID, the first by ID.
fn link_of<'w>(world: &'w World, centre: Vec2, floor: i8, to: &str) -> Option<(&'w str, &'w str)> {
    let rooms = world.get_resource::<RoomRegistry>()?;
    let (here, _) = room_under(world, rooms, centre)?;
    if destination(to)?.0 != here {
        return None;
    }
    rooms
        .compiled(here)?
        .places
        .iter()
        .find(|(_, place)| place.floor == floor && place.to.as_deref() == Some(to))
        .map(|(id, _)| (here, id.as_str()))
}

/// `entity`'s navigator after a stair or ladder put it on another floor
/// (redo 8.13): its walk dropped, its search in the queue kept, so it
/// searches again from where it stands.
pub(crate) fn climbed(world: &mut World, entity: Entity) {
    if let Some(navigator) = world.get_mut::<Navigator>(entity) {
        let queued = navigator.walk.queued;
        navigator.walk = Walk {
            queued,
            ..Walk::default()
        };
    }
}

/// The room whose live placement holds `centre`, with its origin: the
/// first by ID.
fn room_under<'w>(world: &World, rooms: &'w RoomRegistry, centre: Vec2) -> Option<(&'w str, Vec2)> {
    let maps = world.get_resource::<TilemapRegistry>()?;
    rooms.ids().find_map(|id| {
        let instance = rooms.live(id).filter(|&live| world.is_alive(live))?;
        let placed = world.get::<TilemapInstance>(instance)?;
        maps.get(&placed.id)?.cell_at(placed.origin, centre)?;
        Some((id, placed.origin))
    })
}

/// The rooms a door link's search reaches at most without a [`Floors`]
/// table, its own among them.
const LINKED_ROOMS: usize = 8;

/// The (room, floor) pairs a link search reaches at most under a
/// [`Floors`] table, its own among them (redo 8.13).
const LINKED_NODES: usize = 16;

/// A link search's node: a room and a floor, and the first hop that
/// reached it, with its ID.
type Node<'w> = (&'w str, i8, Option<(&'w str, &'w CompiledPlace)>);

/// The place of room `from.0` on floor `from.1` whose `to` leads toward
/// floor `goal.1` of room `goal.0`, with its ID: one naming a place there,
/// else the first hop of the shortest chain of places linked by `to`,
/// breadth first over at most 16 (room, floor) pairs, a place's `to` on its
/// floor leading to the floor of the place it names, ties by place ID; a
/// `to` of its own room leading on only to a place on another floor, a
/// stair or ladder as [`take_link`](crate::take_link) takes it, so a typo
/// is no way and no door; `None` when no chain reaches it. Without a table (`floored` false)
/// every place is on floor 0 and the search reaches at most 8 rooms (redo
/// 8.13).
fn first_hop<'w>(
    rooms: &'w RoomRegistry,
    from: (&'w str, i8),
    goal: (&str, i8),
    floored: bool,
) -> Option<(&'w str, &'w CompiledPlace)> {
    let most = if floored { LINKED_NODES } else { LINKED_ROOMS };
    let mut seen: [(&str, i8); LINKED_NODES] = [("", 0); LINKED_NODES];
    let mut queue: [Node<'w>; LINKED_NODES] = [("", 0, None); LINKED_NODES];
    let (mut known, mut head) = (1, 0);
    seen[0] = from;
    queue[0] = (from.0, from.1, None);
    while head < known {
        let (room, floor, first) = queue[head];
        head += 1;
        let Some(compiled) = rooms.compiled(room) else {
            continue;
        };
        for (id, place) in &compiled.places {
            if floored && place.floor != floor {
                continue;
            }
            let Some((next, far)) = place.to.as_deref().and_then(destination) else {
                continue;
            };
            let on = if floored {
                let far = rooms.place(next, far);
                if next == room && far.is_none_or(|far| far.floor == floor) {
                    continue;
                }
                far.map_or(0, |far| far.floor)
            } else {
                0
            };
            let hop = first.unwrap_or((id.as_str(), place));
            if (next, on) == goal {
                return Some(hop);
            }
            if known < most && !seen[..known].contains(&(next, on)) {
                seen[known] = (next, on);
                queue[known] = (next, on, Some(hop));
                known += 1;
            }
        }
    }
    None
}

/// The stops of the route `navigator` follows, when its goal at its last
/// step was a route place.
fn place_route(world: &World, navigator: &Navigator) -> Option<u32> {
    let (index, _) = navigator.walk.goal?;
    let GoalKind::Place(at) = &navigator.goals[index].kind else {
        return None;
    };
    let (room, place) = destination(at)?;
    match &world
        .get_resource::<RoomRegistry>()?
        .place(room, place)?
        .shape
    {
        PlaceShape::Route(stops) if !stops.is_empty() => Some(stops.len() as u32),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../tests/navigator.rs"]
mod tests;
