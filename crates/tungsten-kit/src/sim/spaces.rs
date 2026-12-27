//! Spaces (redo 8.9): rooms and areas as sim holders with their own tags,
//! stats and statuses, found by point through an index; membership by
//! position, with no body or sensor; occupant statuses and an occupant
//! count; contributions from the objects inside; and one outdoors space
//! per World that reads the world's stats.

use std::cell::RefCell;
use std::collections::BTreeMap;

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::assets::room::PlaceShape;
use tungsten_core::save::Saved;
use tungsten_core::{
    Aabb, DataRef, Entity, Floors, MissingAsset, Plugin, Position, RoomRegistry, Schedule,
    SpatialGrid, SpawnContext, TilemapInstance, Transform, World, floor_of, system,
};

use crate::damage::effects::{EFFECTS, Effect, EffectRequest, end_effect};
use crate::foundation::describe::{
    ComponentDescription, FieldDescription, FieldType, RPG, SIM, TOP_DOWN, describe,
    describe_shape, round_trip,
};
use crate::foundation::fast_hash::{FastMap, FastSet};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::order_of;
use crate::foundation::spans::SimState;
use crate::foundation::stats::{Modifier, Stats, bounds_of, valid_stat};
use crate::foundation::tags::{TagFilter, Tags, check_declared, valid_tag};

/// The spaces' area-unload hook's name.
const UNLOAD_HOOK: &str = "kit.spaces";

/// The unload hook: each holder that stays in the World leaves the spaces
/// that go with `area` for the outdoors, before its record is captured,
/// while each is there to end its occupant statuses and send
/// [`SpaceExited`]; the next membership pass finds the holder's space
/// again. A holder that goes with the area keeps its space for its return.
fn on_unload(world: &mut World, area: &str) {
    let leaves = |world: &World, entity: Entity| {
        world
            .get::<tungsten_core::save::Saved>(entity)
            .is_some_and(|saved| saved.area() == Some(area))
    };
    let Some(index) = world.get_resource::<SpaceIndex>() else {
        return;
    };
    let outdoors = index.outdoors;
    let staying: Vec<(Entity, Entity)> = index
        .occupants
        .iter()
        .filter(|(space, _)| leaves(world, *space))
        .flat_map(|(space, list)| list.iter().map(move |holder| (*space, *holder)))
        .filter(|&(_, holder)| world.is_alive(holder) && !leaves(world, holder))
        .collect();
    if staying.is_empty() {
        return;
    }
    // Into the outdoors, so a save taken before the next pass names a
    // space; that pass checks every holder again, an unload that failed
    // after this hook included, and moves each on to where it stands.
    for (space, holder) in staying {
        change_space(world, holder, Some(space), outdoors);
    }
    world.resource_mut::<SpaceIndex>().rebuilt = true;
    #[cfg(test)]
    world.resource::<SpaceIndex>().check_listed();
}

/// The spaces' restore hook's name.
const RESTORE_HOOK: &str = "kit.spaces";

/// The restore hook: the index brought to the restored spaces, and each
/// holder counted in the space its restored state names, in save order,
/// none left in a space it was in before; the next membership pass checks
/// every holder again. A holder the restore took out stays listed until
/// that pass, which takes its lines off its space with it. A saved
/// contributor's lines stay as the save held them, under its save ID. A
/// line under an entity's slot is none of this World's (a contributor's no
/// save holds, or any contributor's in a save from before the ID named
/// it): each comes off, and the contributors of a space that lost one put
/// their own on again, in save order.
fn on_restored(world: &mut World) {
    if !world.has_resource::<SpaceIndex>() {
        return;
    }
    refresh_index(world);
    let index = world.resource::<SpaceIndex>();
    let outdoors = index.outdoors;
    let mut occupants: Vec<(Entity, Vec<Entity>)> = index
        .occupants
        .iter()
        .map(|(space, list)| {
            let gone = list
                .iter()
                .copied()
                .filter(|holder| !world.is_alive(*holder));
            (*space, gone.collect())
        })
        .collect();
    let order = order_of(world);
    let mut holders: Vec<((bool, u64), Entity, Entity)> = world
        .query::<(Entity, &SimState)>()
        .filter(|(entity, _)| !world.has::<Space>(*entity))
        .filter_map(|(entity, state)| {
            let space = state
                .space
                .or(if state.outdoors { outdoors } else { None })?;
            Some((order.key(entity), entity, space))
        })
        .collect();
    holders.sort_by_key(|&(key, ..)| key);
    for (_, entity, space) in holders {
        match occupants.iter_mut().find(|(held, _)| *held == space) {
            Some((_, list)) => list.push(entity),
            None => occupants.push((space, vec![entity])),
        }
    }
    let mut contributors: Vec<((bool, u64), Entity)> = world
        .query::<(Entity, &Contributes)>()
        .map(|(entity, _)| (order.key(entity), entity))
        .collect();
    contributors.sort_by_key(|&(key, _)| key);
    let mut contributed: Vec<(Entity, u64)> = contributors
        .iter()
        .filter_map(|&(_, entity)| Some((entity, saved_id(world, entity)?)))
        .collect();
    // One the restore took out keeps its ID for the pass that takes its
    // lines off, unless the save's own contributor holds them now.
    let gone: Vec<(Entity, u64)> = index
        .contributed
        .iter()
        .copied()
        .filter(|&(entity, id)| {
            !world.is_alive(entity) && !contributed.iter().any(|&(_, held)| held == id)
        })
        .collect();
    contributed.extend(gone);
    let index = world.resource_mut::<SpaceIndex>();
    index.set_occupants(occupants);
    #[cfg(test)]
    index.check_listed();
    index.rebuilt = true;
    index.contributed = contributed;
    let spaces: Vec<Entity> = world
        .query::<(Entity, &Space)>()
        .map(|(entity, _)| entity)
        .collect();
    let stripped: Vec<Entity> = spaces
        .into_iter()
        .filter(|&space| {
            world
                .get_mut::<Stats>(space)
                .is_some_and(|stats| stats.remove_modifiers_under(SLOT_SOURCES) > 0)
        })
        .collect();
    for (_, entity) in contributors {
        let space = world.get::<SimState>(entity).and_then(|state| state.space);
        if space.is_some_and(|space| stripped.contains(&space)) {
            contribute(world, entity);
        }
    }
    // A space whose lines moved reads them again at its next pass.
    let now = world
        .get_resource::<crate::sim::clock::SimClock>()
        .filter(|clock| clock.started())
        .map(crate::sim::clock::SimClock::now);
    if let Some(now) = now {
        for space in stripped {
            crate::sim::pass::mark_at(world, space, now);
        }
    }
}

/// [`SpacesPlugin`]'s membership system, in the overlap phase.
pub const SPACE_MEMBERSHIP: &str = "space_membership";

/// The scene components and their shapes.
const SPACE: &str = "space";
const CONTRIBUTES: &str = "contributes";
const SPACE_SHAPE: &str = "space_shape";
const CONTRIBUTION: &str = "contribution";

/// A space shape's `rect` and `polygon` forms, which the describe tests
/// probe with arrays.
pub(crate) const RECT_FORM: &str = "[x, y, width, height], its size above 0";
pub(crate) const POLYGON_FORM: &str = "[[x, y], ..], three or more points";

/// The stat the index keeps on every space: its occupants.
pub(crate) const OCCUPANTS: &str = "occupants";

/// What the source of a contributor no save holds begins with.
const SLOT_SOURCES: &str = "contrib:";

/// The source the lines of a contributor no save holds go under on its
/// space: its entity's slot's.
fn slot_source(contributor: Entity) -> String {
    format!("{SLOT_SOURCES}{}", contributor.id())
}

/// The source a saved contributor's lines go under on its space: its save
/// ID's, which a load keeps, so the lines a save holds are still its own
/// in the World that loads it.
fn saved_source(id: u64) -> String {
    format!("contributes:{id:#x}")
}

/// `contributor`'s save ID, when a save holds it.
fn saved_id(world: &World, contributor: Entity) -> Option<u64> {
    world.get::<Saved>(contributor).map(|saved| saved.id().0)
}

/// The source a contributor's lines go under on its space.
fn contribution_source(world: &World, contributor: Entity) -> String {
    saved_id(world, contributor).map_or_else(|| slot_source(contributor), saved_source)
}

/// A space's shape (redo 8.9): a spawned room's place's rect
/// (`{ "place": "inn.hall" }`, the room's ID and the place's), or a rect
/// (`{ "rect": [x, y, width, height] }`) or a polygon (`{ "polygon": [[x,
/// y], ..] }`) in world pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SpaceShape {
    /// A spawned room's place, `room.place`, whose rect it takes.
    Place(String),
    /// `[x, y, width, height]`, its corner at the least `x` and `y`.
    Rect([f32; 4]),
    /// Three or more points.
    Polygon(Vec<[f32; 2]>),
}

impl SpaceShape {
    /// Its checks: a place `room.place`, a rect of finite numbers and a
    /// size above 0, a polygon of three or more finite points.
    fn check(&self) -> Result<(), String> {
        match self {
            SpaceShape::Place(place) => match place.rsplit_once('.') {
                Some((room, place)) if !room.is_empty() && !place.is_empty() => Ok(()),
                _ => Err(format!("shape.place: `{place}` is no `room.place`")),
            },
            SpaceShape::Rect([x, y, width, height]) => {
                if [x, y, width, height].iter().all(|v| v.is_finite())
                    && *width > 0.0
                    && *height > 0.0
                {
                    Ok(())
                } else {
                    Err("shape.rect: [x, y, width, height], finite, its size above 0".to_string())
                }
            }
            SpaceShape::Polygon(points) => {
                if points.len() >= 3 && points.iter().flatten().all(|v| v.is_finite()) {
                    Ok(())
                } else {
                    Err("shape.polygon: three or more finite points".to_string())
                }
            }
        }
    }
}

/// A space (redo 8.9), the scene component `space`: a holder with its own
/// tags, stats and statuses, holding the holders whose position its shape
/// holds. Its `temperature` approaches its `temperature_target` at its
/// `exchange` when the data declares them so; `from: { "space" }` on a
/// space reads its parent's; the index keeps its `occupants`; its
/// `occupant_statuses` are applied to a holder that enters and ended on
/// one that leaves. The outdoors, which [`SpacesPlugin`] makes once a
/// World, at the first pass that finds a holder, has no shape and holds
/// every point no space holds.
///
/// Under a [`Floors`] table (redo 8.13) a space is on a floor, a place's
/// on its place's and a rect's or polygon's on its `floor`, and holds the
/// holders on that floor alone; the outdoors holds every holder no space
/// on its floor holds. A space's depth and parent are read from the spaces
/// on its floor and on the floors between it and the ground, so a
/// ground-floor building is the parent of the rooms above and below it,
/// and an upstairs hall never a ground-floor room's. Without a table every
/// space and holder is on floor 0.
///
/// Scene name `space`: `{ "shape": { "rect": [0, 0, 64, 48] }, "tags":
/// ["space.enclosed"], "stats": { "temperature": 6, "exchange": 0.5 },
/// "occupant_statuses": ["in_enclosed"] }`. Its tags and stats are its
/// own: a prefab gives it no `tags` or `stats` component beside.
///
/// # Examples
///
/// ```
/// use tungsten_kit::sim::{Space, SpaceShape};
///
/// let shack = Space::new(SpaceShape::Rect([0.0, 0.0, 64.0, 48.0]));
/// assert!(!shack.is_outdoors());
/// assert!(Space::outdoors().is_outdoors());
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Space {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shape: Option<SpaceShape>,
    #[serde(default, skip_serializing_if = "is_zero")]
    floor: i8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    occupant_statuses: Vec<DataRef<Effect>>,
}

// The reference is serde's `skip_serializing_if` signature.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(floor: &i8) -> bool {
    *floor == 0
}

impl Space {
    /// A space of `shape`, with no occupant status.
    #[must_use]
    pub fn new(shape: SpaceShape) -> Self {
        Self {
            shape: Some(shape),
            floor: 0,
            occupant_statuses: Vec::new(),
        }
    }

    /// The outdoors: no shape, every point no space holds.
    #[must_use]
    pub fn outdoors() -> Self {
        Self {
            shape: None,
            floor: 0,
            occupant_statuses: Vec::new(),
        }
    }

    /// The space, applying `statuses` to each holder that enters and
    /// ending them on each one that leaves.
    #[must_use]
    pub fn with_occupant_statuses(
        mut self,
        statuses: impl IntoIterator<Item = DataRef<Effect>>,
    ) -> Self {
        self.occupant_statuses = statuses.into_iter().collect();
        self
    }

    /// The space on `floor` under a [`Floors`] table (redo 8.13): a rect's
    /// or polygon's floor; a place's space is on its place's, this one
    /// unread.
    #[must_use]
    pub fn with_floor(mut self, floor: i8) -> Self {
        self.floor = floor;
        self
    }

    /// Its own floor, as [`with_floor`](Self::with_floor) gives it, 0 by
    /// default: a place's space is on its place's floor whatever this one.
    #[must_use]
    pub fn floor(&self) -> i8 {
        self.floor
    }

    /// Whether it is the outdoors.
    #[must_use]
    pub fn is_outdoors(&self) -> bool {
        self.shape.is_none()
    }

    /// Its shape; none for the outdoors.
    #[must_use]
    pub fn shape(&self) -> Option<&SpaceShape> {
        self.shape.as_ref()
    }
}

/// The `space` component as a scene writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpaceDef {
    shape: SpaceShape,
    #[serde(default)]
    floor: i8,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    stats: BTreeMap<String, f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    occupant_statuses: Vec<DataRef<Effect>>,
}

/// One contribution's line: a stat of its space and its modifier, while
/// the contributor's tags pass its filter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Contribution {
    stat: String,
    modifier: Modifier,
    #[serde(
        default,
        rename = "while",
        skip_serializing_if = "TagFilter::is_everything"
    )]
    holder: TagFilter,
}

/// What an object puts on the space that holds it (redo 8.9), the scene
/// component `contributes`: lines on the space's stats, each while its
/// `while` passes the object's own tags, under a source of the object's
/// own: `contributes:<save ID>` for a saved one, which a load keeps, and
/// `contrib:<entity>` for one no save holds. Both prefixes are the
/// spaces' own: a restore takes every `contrib:` line off a space. The
/// object is a holder, so a band of its own (a stove's fuel running out)
/// ends a line at its crossing's time.
///
/// Scene name `contributes`: `{ "lines": [{ "stat": "temperature_target",
/// "modifier": { "add": 14 }, "while": { "all": ["fire.lit"] } }] }`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contributes {
    lines: Vec<Contribution>,
}

impl Contributes {
    /// The lines' count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Whether it holds no line.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

/// A holder entered a space, at the step's world time (redo 8.9): a plain
/// event, not a cue event (Q-e).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct SpaceEntered {
    /// The holder.
    pub entity: Entity,
    /// The space it entered.
    pub space: Entity,
}

/// A holder left a space, at the step's world time (redo 8.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct SpaceExited {
    /// The holder.
    pub entity: Entity,
    /// The space it left.
    pub space: Entity,
}

/// A space's shape in world pixels.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum WorldShape {
    Rect { min: Vec2, max: Vec2 },
    Polygon(Vec<Vec2>),
}

impl WorldShape {
    /// Its least and greatest corners.
    pub(crate) fn bounds(&self) -> (Vec2, Vec2) {
        match self {
            WorldShape::Rect { min, max } => (*min, *max),
            WorldShape::Polygon(points) => points.iter().fold(
                (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
                |(min, max), &point| (min.min(point), max.max(point)),
            ),
        }
    }

    fn area(&self) -> f32 {
        match self {
            WorldShape::Rect { min, max } => (*max - *min).x * (*max - *min).y,
            WorldShape::Polygon(points) => {
                let mut twice = 0.0;
                for (i, a) in points.iter().enumerate() {
                    let b = points[(i + 1) % points.len()];
                    twice += a.x * b.y - b.x * a.y;
                }
                (twice / 2.0).abs()
            }
        }
    }

    /// Whether the shape holds `point`: a rect's left and top edges hold,
    /// its right and bottom do not; a polygon by the even-odd rule.
    pub(crate) fn holds(&self, point: Vec2) -> bool {
        match self {
            WorldShape::Rect { min, max } => {
                point.x >= min.x && point.x < max.x && point.y >= min.y && point.y < max.y
            }
            WorldShape::Polygon(points) => {
                let mut inside = false;
                let mut j = points.len() - 1;
                for i in 0..points.len() {
                    let (a, b) = (points[i], points[j]);
                    if (a.y > point.y) != (b.y > point.y)
                        && point.x < (b.x - a.x) * (point.y - a.y) / (b.y - a.y) + a.x
                    {
                        inside = !inside;
                    }
                    j = i;
                }
                inside
            }
        }
    }

    fn centre(&self) -> Vec2 {
        let (min, max) = self.bounds();
        (min + max) / 2.0
    }
}

/// `shape` in world pixels: a place's from its spawned room's instance,
/// `None` while the room is not spawned or lacks the place.
fn world_shape(world: &World, shape: &SpaceShape) -> Option<WorldShape> {
    match shape {
        SpaceShape::Place(place) => {
            let (room, place) = place.rsplit_once('.')?;
            let rooms = world.get_resource::<RoomRegistry>()?;
            let origin = world.get::<TilemapInstance>(rooms.live(room)?)?.origin;
            match rooms.compiled(room)?.places.get(place)?.shape {
                PlaceShape::Rect { min, size } => Some(WorldShape::Rect {
                    min: origin + min,
                    max: origin + min + size,
                }),
                _ => None,
            }
        }
        SpaceShape::Rect([x, y, width, height]) => Some(WorldShape::Rect {
            min: Vec2::new(*x, *y),
            max: Vec2::new(x + width, y + height),
        }),
        SpaceShape::Polygon(points) => Some(WorldShape::Polygon(
            points.iter().map(|&[x, y]| Vec2::new(x, y)).collect(),
        )),
    }
}

/// `space`'s floor (redo 8.13): a place's its place's, 0 while its room
/// is not registered; a rect's or polygon's its own.
fn space_floor(world: &World, space: &Space) -> i8 {
    match &space.shape {
        Some(SpaceShape::Place(place)) => place
            .rsplit_once('.')
            .and_then(|(room, place)| {
                let rooms = world.get_resource::<RoomRegistry>()?;
                Some(rooms.compiled(room)?.places.get(place)?.floor)
            })
            .unwrap_or(0),
        _ => space.floor,
    }
}

/// Whether a space on `floor` may hold one on `child`'s as its parent
/// (redo 8.13): one on its floor or between it and the ground, floor 0
/// included.
fn toward_ground(child: i8, floor: i8) -> bool {
    if child >= 0 {
        (0..=child).contains(&floor)
    } else {
        (child..=0).contains(&floor)
    }
}

/// One indexed space.
#[derive(Debug, Clone)]
struct Indexed {
    entity: Entity,
    shape: WorldShape,
    area: f32,
    /// How many other spaces hold its centre.
    depth: u32,
    /// The innermost space that holds its centre; the outdoors for none.
    parent: Option<Entity>,
    /// Its floor under a [`Floors`] table, else 0 (redo 8.13).
    floor: i8,
}

/// The space index and membership, a World resource [`SpacesPlugin`]
/// inserts (redo 8.9): each space's shape in world pixels in core's grid,
/// rebuilt when a space is added, removed or changes shape; the outdoors;
/// each space's occupants; each holder's position at its last check. Not
/// saved: a holder's space is its [`SimState`]'s, and a load checks every
/// holder again.
#[derive(Default)]
pub(crate) struct SpaceIndex {
    /// By save order.
    spaces: Vec<Indexed>,
    grid: RefCell<Option<SpatialGrid>>,
    outdoors: Option<Entity>,
    fingerprint: u64,
    /// Whether it was rebuilt since the membership last checked every
    /// holder.
    rebuilt: bool,
    /// Each space's occupants, by space.
    occupants: Vec<(Entity, Vec<Entity>)>,
    /// Each space's place in `occupants` (the deep perf pass's S1): its
    /// lookup in place of a walk of every list, rebuilt when the lists are
    /// replaced or one goes.
    slot_of: FastMap<Entity, usize>,
    /// Each `(space, holder)` pair `occupants` lists, beside it: every push
    /// and removal on a list goes through [`SpaceIndex::list`] and
    /// [`SpaceIndex::unlist`], so a holder's membership is a set read and
    /// the lists keep their order (S1).
    listed: FastSet<(Entity, Entity)>,
    /// The membership's holders in its query's order at the pass that last
    /// sorted them: a query that repeats them reads its order back (S1).
    kept_input: Vec<Entity>,
    /// The places in `kept_input` of its holders in save order, which a
    /// repeated query takes while their keys still ascend (S1).
    kept_order: Vec<u32>,
    /// Each saved contributor that put lines on a space, with its save ID:
    /// what its lines are under once it is gone.
    contributed: Vec<(Entity, u64)>,
    /// Each holder's position at its last check, by slot.
    checked: Vec<(Entity, Vec2)>,
    /// Under a [`Floors`] table, each of `checked`'s floors beside it
    /// (redo 8.13); empty without one.
    floors: Vec<i8>,
}

/// The grid's cell, in world pixels.
const CELL: f32 = 64.0;

impl SpaceIndex {
    /// Keeps saved contributor `entity`'s save ID for the pass that takes
    /// its lines off once it is gone.
    fn note_contributor(&mut self, entity: Entity, id: u64) {
        if !self.contributed.iter().any(|&(held, _)| held == entity) {
            self.contributed.push((entity, id));
        }
    }

    fn find(&self, entity: Entity) -> Option<&Indexed> {
        self.spaces.iter().find(|indexed| indexed.entity == entity)
    }

    /// The innermost space holding `point`: the greatest depth, then the
    /// least area, then the first in save order; the outdoors for none.
    /// With a `floor`, the spaces on it alone (redo 8.13).
    fn at(&self, point: Vec2, floor: Option<i8>) -> Option<Entity> {
        let mut best: Option<&Indexed> = None;
        let mut grid = self.grid.borrow_mut();
        if let Some(grid) = grid.as_mut() {
            let probe = Aabb {
                center: point,
                half_extents: Vec2::splat(0.01),
            };
            let spaces = &self.spaces;
            grid.for_each_in(&probe, None, |id| {
                let candidate = &spaces[id as usize];
                if floor.is_some_and(|floor| candidate.floor != floor)
                    || !candidate.shape.holds(point)
                {
                    return;
                }
                let better = match best {
                    None => true,
                    Some(held) => {
                        candidate.depth > held.depth
                            || (candidate.depth == held.depth && candidate.area < held.area)
                            || (candidate.depth == held.depth
                                && candidate.area == held.area
                                && (id as usize)
                                    < spaces
                                        .iter()
                                        .position(|other| other.entity == held.entity)
                                        .unwrap_or(usize::MAX))
                    }
                };
                if better {
                    best = Some(candidate);
                }
            });
        }
        best.map(|indexed| indexed.entity).or(self.outdoors)
    }

    /// `space`'s place in `occupants`, by `slot_of`; under test checked
    /// against the walk it replaces (`D-342`'s reference).
    fn slot(&self, space: Entity) -> Option<usize> {
        let at = self.slot_of.get(&space).copied();
        #[cfg(test)]
        assert_eq!(
            at,
            self.occupants.iter().position(|(held, _)| *held == space),
            "space membership index: the place of {space:?}'s list"
        );
        at
    }

    fn occupants_of(&self, space: Entity) -> &[Entity] {
        self.slot(space)
            .map_or(&[], |at| self.occupants[at].1.as_slice())
    }

    /// `space`'s place in `occupants`, an empty list added at the end for
    /// one without a list, as each write on a list adds it.
    fn slot_or_add(&mut self, space: Entity) -> usize {
        if let Some(at) = self.slot(space) {
            return at;
        }
        self.occupants.push((space, Vec::new()));
        let at = self.occupants.len() - 1;
        self.slot_of.insert(space, at);
        at
    }

    /// Puts `holder` at the end of `space`'s list unless the list holds it:
    /// whether it did not. The test is a set read, under test checked
    /// against the list's `contains` it replaces.
    fn list(&mut self, space: Entity, holder: Entity) -> bool {
        let at = self.slot_or_add(space);
        let fresh = self.listed.insert((space, holder));
        #[cfg(test)]
        assert_eq!(
            fresh,
            !self.occupants[at].1.contains(&holder),
            "space membership index: {holder:?} on {space:?}'s list"
        );
        if fresh {
            self.occupants[at].1.push(holder);
        }
        fresh
    }

    /// Takes `holder` off `space`'s list, an empty list added for a space
    /// without one as before; the list's walk only when the set holds it.
    fn unlist(&mut self, space: Entity, holder: Entity) {
        let at = self.slot_or_add(space);
        let held = self.listed.remove(&(space, holder));
        #[cfg(test)]
        assert_eq!(
            held,
            self.occupants[at].1.contains(&holder),
            "space membership index: {holder:?} on {space:?}'s list"
        );
        if held {
            self.occupants[at].1.retain(|listed| *listed != holder);
        }
    }

    /// Replaces the lists, the set and the places built again from them.
    fn set_occupants(&mut self, occupants: Vec<(Entity, Vec<Entity>)>) {
        self.occupants = occupants;
        self.listed.clear();
        for (space, list) in &self.occupants {
            self.listed
                .extend(list.iter().map(|&holder| (*space, holder)));
        }
        self.reslot();
    }

    /// `slot_of` built again from `occupants`, a space's first list its
    /// place, as the walk finds it.
    fn reslot(&mut self) {
        self.slot_of.clear();
        for (at, (space, _)) in self.occupants.iter().enumerate() {
            self.slot_of.entry(*space).or_insert(at);
        }
    }

    /// Under test, the whole of the set and the places against the lists:
    /// each listed pair in the set and no other, each list once and at its
    /// place (`D-342`'s reference, after each pass that wrote the lists).
    #[cfg(test)]
    fn check_listed(&self) {
        let mut pairs = 0;
        for (at, (space, list)) in self.occupants.iter().enumerate() {
            assert_eq!(
                self.slot_of.get(space),
                Some(&at),
                "space membership index: the place of {space:?}'s list"
            );
            for holder in list {
                assert!(
                    self.listed.contains(&(*space, *holder)),
                    "space membership index: {holder:?} on {space:?}'s list and not the set"
                );
            }
            pairs += list.len();
        }
        assert_eq!(
            self.slot_of.len(),
            self.occupants.len(),
            "space membership index: a place of no list"
        );
        assert_eq!(
            self.listed.len(),
            pairs,
            "space membership index: a pair in the set and on no list"
        );
    }

    /// `holders`, in their query's order, sorted by key as the stable sort
    /// does (S1). When the query gave the same holders in the same order as
    /// at the pass that last sorted them, their places then are read back
    /// and taken while the keys, read again, ascend strictly along them,
    /// which makes that the one sorted order; else they sort by key and
    /// then place, the stable sort's order, and the places are kept. Under
    /// test checked against the stable sort (`D-342`'s reference).
    fn in_save_order(&mut self, holders: &[Holder]) -> Vec<Holder> {
        #[cfg(test)]
        let reference: Vec<((bool, u64), Entity)> = {
            let mut reference = holders.to_vec();
            reference.sort_by_key(|&(key, ..)| key);
            reference
                .into_iter()
                .map(|(key, entity, _)| (key, entity))
                .collect()
        };
        let repeats = self.kept_input.len() == holders.len()
            && holders
                .iter()
                .zip(&self.kept_input)
                .all(|(&(_, entity, _), &kept)| entity == kept);
        let mut sorted = None;
        if repeats {
            let again: Vec<Holder> = self
                .kept_order
                .iter()
                .map(|&at| holders[at as usize])
                .collect();
            if again.windows(2).all(|pair| pair[0].0 < pair[1].0) {
                sorted = Some(again);
            }
        }
        let sorted = sorted.unwrap_or_else(|| {
            let mut keyed: Vec<((bool, u64), u32)> = holders
                .iter()
                .enumerate()
                .map(|(at, &(key, ..))| (key, at as u32))
                .collect();
            keyed.sort_unstable();
            self.kept_input.clear();
            self.kept_input
                .extend(holders.iter().map(|&(_, entity, _)| entity));
            self.kept_order.clear();
            self.kept_order.extend(keyed.iter().map(|&(_, at)| at));
            keyed.iter().map(|&(_, at)| holders[at as usize]).collect()
        });
        #[cfg(test)]
        assert!(
            sorted
                .iter()
                .map(|&(key, entity, _)| (key, entity))
                .eq(reference.iter().copied()),
            "space membership order: the holders' order differs from sort_by_key's"
        );
        sorted
    }
}

/// A membership holder: its save-order key, itself and where it is.
type Holder = ((bool, u64), Entity, Vec2);

/// The innermost space holding `point` (redo 8.9): by depth, then the
/// smaller area, then save order; the outdoors where no space holds it,
/// `None` without [`SpacesPlugin`] or before its first pass. Under a
/// [`Floors`] table, floor 0's (redo 8.13).
#[must_use]
pub fn space_at(world: &World, point: Vec2) -> Option<Entity> {
    let floor = world.has_resource::<Floors>().then_some(0);
    world.get_resource::<SpaceIndex>()?.at(point, floor)
}

/// The centre of `space`'s shape in world pixels (redo 8.2's smart
/// objects' anchor): `None` for no space, the outdoors or a place whose
/// room is not spawned.
pub(crate) fn space_centre(world: &World, space: Entity) -> Option<Vec2> {
    let shape = world.get::<Space>(space)?.shape()?;
    world_shape(world, shape).map(|shape| shape.centre())
}

/// `space`'s shape in world pixels (redo 8.9's second part, §2.4: a
/// stockpile's cells): `None` for no space, the outdoors or a place whose
/// room is not spawned.
pub(crate) fn space_shape(world: &World, space: Entity) -> Option<WorldShape> {
    world_shape(world, world.get::<Space>(space)?.shape()?)
}

/// The space `entity` is in (redo 8.9): its [`SimState`]'s, the outdoors
/// for a holder in none.
#[must_use]
pub fn space_of(world: &World, entity: Entity) -> Option<Entity> {
    world.get::<SimState>(entity)?.space
}

/// The space a holder's `from: { "space" }` reads: a space's parent, the
/// outdoors' none (the world), a holder's own space. `None` reads the
/// world. The tests' and the reference pass's; the pass reads a holder's
/// state out of the World ([`read_space_with`]).
#[cfg(test)]
pub(crate) fn read_space(world: &World, entity: Entity) -> Option<Entity> {
    let own = world.get::<SimState>(entity).and_then(|state| state.space);
    read_space_with(world, entity, own)
}

/// [`read_space`] for a holder in space `own`, its state's: the pass reads
/// a holder's state out of the World while its event runs.
pub(crate) fn read_space_with(
    world: &World,
    entity: Entity,
    own: Option<Entity>,
) -> Option<Entity> {
    let index = world.get_resource::<SpaceIndex>()?;
    let space = if world.has::<Space>(entity) {
        index.find(entity)?.parent?
    } else {
        own?
    };
    (Some(space) != index.outdoors).then_some(space)
}

/// Whether the World has a space index, and the index's outdoors: what
/// [`read_space_with`] reads, for the sim pass's systems fork.
pub(crate) fn outdoors_of(world: &World) -> (bool, Option<Entity>) {
    world
        .get_resource::<SpaceIndex>()
        .map_or((false, None), |index| (true, index.outdoors))
}

/// The occupants `space` holds now.
pub(crate) fn occupants_of(world: &World, space: Entity) -> Vec<Entity> {
    world
        .get_resource::<SpaceIndex>()
        .map(|index| index.occupants_of(space).to_vec())
        .unwrap_or_default()
}

/// The count the index keeps of `space`'s occupants.
pub(crate) fn occupant_count(world: &World, space: Entity) -> f64 {
    world
        .get_resource::<SpaceIndex>()
        .map_or(0.0, |index| index.occupants_of(space).len() as f64)
}

/// A holder's tier in the pass (§5.3): contributors first, then spaces,
/// the outer before the inner, then every other holder.
pub(crate) fn tier_of(world: &World, entity: Entity) -> u32 {
    if world.has::<Contributes>(entity) {
        return 0;
    }
    if world.has::<Space>(entity) {
        let depth = world
            .get_resource::<SpaceIndex>()
            .and_then(|index| index.find(entity))
            .map_or(0, |indexed| indexed.depth);
        return 1 + depth.min(u32::MAX - 3);
    }
    u32::MAX
}

/// `contributor`'s lines on its space brought to its tags (redo 8.9): the
/// lines whose `while` passes go on the space under its source, the rest
/// come off. The space it changed, when one did.
pub(crate) fn contribute(world: &mut World, contributor: Entity) -> Option<Entity> {
    let contributes = world.get::<Contributes>(contributor)?;
    let space = world.get::<SimState>(contributor)?.space?;
    let tags = world.get::<Tags>(contributor);
    let saved = saved_id(world, contributor);
    let source = saved.map_or_else(|| slot_source(contributor), saved_source);
    let held = world.get::<Stats>(space)?;
    // The passing lines on the stats the space has, in the order its own
    // modifiers list them (its stats', then the lines'): a stat it lacks
    // takes nothing, so a line on one, or the lines in another order, would
    // read as a change at every pass, and the contributor and its space
    // would mark each other at one world time forever.
    let position = |stat: &str| held.iter().position(|(name, _)| name == stat);
    let mut active: Vec<(String, Modifier)> = contributes
        .lines
        .iter()
        .filter(|line| line.holder.matches(tags) && position(&line.stat).is_some())
        .map(|line| (line.stat.clone(), line.modifier))
        .collect();
    active.sort_by_key(|(stat, _)| position(stat));
    let stats = world.get_mut::<Stats>(space)?;
    // One saved since it wrote its lines under its slot: those come off.
    let renamed = saved.is_some() && stats.remove_modifiers(&slot_source(contributor)) > 0;
    let before: Vec<(String, Modifier)> = stats.modifiers_from(&source);
    if before == active && !renamed {
        return None;
    }
    stats.remove_modifiers(&source);
    for (stat, modifier) in &active {
        stats.add_modifier(stat, &source, *modifier);
    }
    if let Some(id) = saved
        && let Some(index) = world.get_resource_mut::<SpaceIndex>()
    {
        index.note_contributor(contributor, id);
    }
    Some(space)
}

/// [`shapes_now`]'s reading: the shaped spaces, the outdoors and the
/// shapes' floors.
type Shapes = (Vec<(Entity, WorldShape)>, Option<Entity>, Option<Vec<i8>>);

/// Each space's shape in world pixels now, with its entity, by save
/// order; the outdoors; under a [`Floors`] table each shaped space's floor
/// in the same order (redo 8.13), `None` without one.
fn shapes_now(world: &World) -> Shapes {
    let order = order_of(world);
    let mut spaces: Vec<((bool, u64), Entity, Option<WorldShape>)> = world
        .query::<(Entity, &Space)>()
        .map(|(entity, space)| {
            let shape = space
                .shape
                .as_ref()
                .and_then(|shape| world_shape(world, shape));
            (order.key(entity), entity, shape)
        })
        .collect();
    spaces.sort_by_key(|&(key, ..)| key);
    let outdoors = world
        .query::<(Entity, &Space)>()
        .filter(|(_, space)| space.is_outdoors())
        .map(|(entity, _)| (order.key(entity), entity))
        .min_by_key(|&(key, _)| key)
        .map(|(_, entity)| entity);
    let shaped: Vec<(Entity, WorldShape)> = spaces
        .into_iter()
        .filter_map(|(_, entity, shape)| Some((entity, shape?)))
        .collect();
    let floors = world.has_resource::<Floors>().then(|| {
        shaped
            .iter()
            .map(|&(entity, _)| {
                world
                    .get::<Space>(entity)
                    .map_or(0, |space| space_floor(world, space))
            })
            .collect()
    });
    (shaped, outdoors, floors)
}

/// `entity`'s handle as one word, its slot and its generation, so a space
/// in a gone space's slot folds apart from it.
fn handle_word(entity: Entity) -> u64 {
    use std::hash::{Hash, Hasher};
    /// The last eight bytes written: a handle's two words whole.
    struct Words(u64);
    impl Hasher for Words {
        fn finish(&self) -> u64 {
            self.0
        }
        fn write(&mut self, bytes: &[u8]) {
            for &byte in bytes {
                self.0 = (self.0 << 8) | u64::from(byte);
            }
        }
    }
    let mut words = Words(0);
    entity.hash(&mut words);
    words.finish()
}

/// A fold of the spaces' entities and shapes, and under a [`Floors`]
/// table their floors, which a change moves.
fn fingerprint(
    spaces: &[(Entity, WorldShape)],
    floors: Option<&[i8]>,
    outdoors: Option<Entity>,
) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut fold = |word: u64| {
        hash = (hash ^ word).wrapping_mul(0x0000_0100_0000_01b3);
    };
    fold(outdoors.map_or(u64::MAX, handle_word));
    for (entity, shape) in spaces {
        fold(handle_word(*entity));
        let (min, max) = shape.bounds();
        for value in [min.x, min.y, max.x, max.y] {
            fold(u64::from(value.to_bits()));
        }
        if let WorldShape::Polygon(points) = shape {
            fold(points.len() as u64);
        }
    }
    // A table's coming or going moves it as well, so every holder is
    // checked again (redo 8.13).
    if let Some(floors) = floors {
        fold(u64::MAX - 1);
        for &floor in floors {
            fold(u64::from(floor as u8));
        }
    }
    hash
}

/// Builds the index from `spaces`: each one's depth and parent by the
/// others holding its centre, the grid over their bounds; under a
/// [`Floors`] table each one's floor from `floors`, and its depth and
/// parent by the others on its floor or between it and the ground (redo
/// 8.13).
fn build(
    spaces: &[(Entity, WorldShape)],
    floors: Option<&[i8]>,
    outdoors: Option<Entity>,
    index: &mut SpaceIndex,
) {
    let mut indexed: Vec<Indexed> = spaces
        .iter()
        .enumerate()
        .map(|(n, (entity, shape))| Indexed {
            entity: *entity,
            shape: shape.clone(),
            area: shape.area(),
            depth: 0,
            parent: outdoors,
            floor: floors.map_or(0, |floors| floors[n]),
        })
        .collect();
    for i in 0..indexed.len() {
        let centre = indexed[i].shape.centre();
        let floor = indexed[i].floor;
        let mut holders: Vec<usize> = (0..indexed.len())
            .filter(|&j| {
                j != i
                    && toward_ground(floor, indexed[j].floor)
                    && indexed[j].shape.holds(centre)
                    && indexed[j].area > indexed[i].area
            })
            .collect();
        indexed[i].depth = holders.len() as u32 + 1;
        holders.sort_by(|&a, &b| indexed[a].area.total_cmp(&indexed[b].area));
        if let Some(&inner) = holders.first() {
            indexed[i].parent = Some(indexed[inner].entity);
        }
    }
    let mut grid = SpatialGrid::new(CELL);
    for (id, space) in indexed.iter().enumerate() {
        let (min, max) = space.shape.bounds();
        grid.insert(
            id as u32,
            &Aabb {
                center: (min + max) / 2.0,
                half_extents: (max - min) / 2.0,
            },
        );
    }
    index.spaces = indexed;
    *index.grid.borrow_mut() = Some(grid);
    index.outdoors = outdoors;
}

/// Where `entity` is: its body's `Position`, else its `Transform`.
fn position_of(world: &World, entity: Entity) -> Option<Vec2> {
    world
        .get::<Position>(entity)
        .map(|position| position.0)
        .or_else(|| world.get::<Transform>(entity).map(|t| t.position))
}

/// Brings the index to the spaces as they are, rebuilt when they changed,
/// which the next membership pass reads to check every holder again: the
/// membership's first work, and a catch-up's, which runs an area's spaces
/// before any pass has seen them. Whether a [`Floors`] table gives the
/// shapes floors. Nothing without the index.
pub(crate) fn refresh_index(world: &mut World) -> bool {
    if !world.has_resource::<SpaceIndex>() {
        return false;
    }
    let (spaces, outdoors, floors) = shapes_now(world);
    let fresh = fingerprint(&spaces, floors.as_deref(), outdoors);
    let index = world.resource_mut::<SpaceIndex>();
    if index.fingerprint != fresh || index.grid.borrow().is_none() {
        index.fingerprint = fresh;
        build(&spaces, floors.as_deref(), outdoors, index);
        index.rebuilt = true;
    }
    floors.is_some()
}

/// [`SPACE_MEMBERSHIP`]: nothing while no entity holds a [`SimState`]
/// (`D-247`), so a World with the set and no holder spawns nothing; else
/// the outdoors made at the first such pass; the index rebuilt when the
/// spaces changed; each holder whose position changed since its last
/// check, every holder after a rebuild, looking its space up by its cell's
/// candidates and their exact shapes, so a doorway crossed inside one cell
/// counts. Under a [`Floors`] table a holder that changed floor is checked
/// too, and its space is one on its floor (redo 8.13).
fn membership(world: &mut World) {
    if !world.has_resource::<SpaceIndex>() || !world.has_any::<SimState>() {
        return;
    }
    if !world.query::<&Space>().any(Space::is_outdoors) {
        world.spawn_with((
            Space::outdoors(),
            Stats::new(),
            Tags::new([] as [&str; 0]),
            SimState::new(),
        ));
    }
    let floored = refresh_index(world);
    // A rebuild since the last pass, here or at a catch-up before it.
    let rebuilt = std::mem::take(&mut world.resource_mut::<SpaceIndex>().rebuilt);
    // Each holder that is no space, by save order.
    let order = order_of(world);
    let holders: Vec<Holder> = world
        .query::<(Entity, &SimState)>()
        .filter(|(entity, _)| !world.has::<Space>(*entity))
        .filter_map(|(entity, _)| Some((order.key(entity), entity, position_of(world, entity)?)))
        .collect();
    let holders = world.resource_mut::<SpaceIndex>().in_save_order(&holders);
    let moved = check_moves(world, &holders, rebuilt);
    for (n, (_, entity, at)) in holders.into_iter().enumerate() {
        if moved[n] {
            place(world, entity, at, floored);
        }
    }
    drop_gone(world);
}

/// Puts `entity`, which stands at `at`, in the space it stands in, out of
/// the one its state names; with a [`Floors`] table (`floored`), one on its
/// floor. The space, when its state named it already and the index did not
/// count it there: a load's, saved with it counted, or one brought back.
fn place(world: &mut World, entity: Entity, at: Vec2, floored: bool) -> Option<Entity> {
    let floor = floored.then(|| floor_of(world, entity));
    let index = world.resource::<SpaceIndex>();
    let (now_in, outdoors) = (index.at(at, floor), index.outdoors);
    // A load brings the outdoors back by its flag, no reference.
    let was_in = world
        .get::<SimState>(entity)
        .and_then(|state| state.space.or(if state.outdoors { outdoors } else { None }));
    if now_in != was_in {
        change_space(world, entity, was_in, now_in);
        return None;
    }
    // A load restored its space: the index counts it again.
    let space = now_in?;
    if world
        .get::<SimState>(entity)
        .is_some_and(|state| state.space != now_in)
    {
        world.get_mut::<SimState>(entity).unwrap().space = now_in;
    }
    if !world.resource_mut::<SpaceIndex>().list(space, entity) {
        return None;
    }
    apply_missing(world, entity, space);
    Some(space)
}

/// The membership's work for what a storyteller's rule made and took inside
/// a skip, where no pass runs (Sexton's step 11): each of `fresh`, by save
/// order, and each holder whose space is gone is put in the space it stands
/// in, one brought back out of the one it was saved in, and each holder gone
/// leaves the one that counted it. Any other holder keeps the space the skip
/// found it in.
pub(crate) fn follow(world: &mut World, fresh: &[Entity]) {
    if !world.has_resource::<SpaceIndex>() {
        return;
    }
    let floored = refresh_index(world);
    let mut moving = fresh.to_vec();
    {
        let order = order_of(world);
        let mut left: Vec<((bool, u64), Entity)> = world
            .query::<(Entity, &SimState)>()
            .filter(|(_, state)| state.space.is_some_and(|space| !world.is_alive(space)))
            .map(|(entity, _)| (order.key(entity), entity))
            .collect();
        left.sort_unstable_by_key(|&(key, _)| key);
        moving.extend(left.into_iter().map(|(_, entity)| entity));
    }
    for entity in moving {
        if !world.has::<Space>(entity)
            && let Some(at) = position_of(world, entity)
            && let Some(space) = place(world, entity, at, floored)
        {
            // Back in the space it was saved in, which counted it out when
            // it left: its count and its lines are the space's again.
            crate::sim::pass::settle_together(world, &[Some(space), Some(entity)]);
            contribute(world, entity);
            crate::sim::pass::mark(world, space);
        }
    }
    drop_gone(world);
}

/// Each holder gone out of the count of the space that held it, and each
/// gone space's list, once it is empty.
fn drop_gone(world: &mut World) {
    let gone: Vec<(Entity, Entity)> = {
        let index = world.resource::<SpaceIndex>();
        index
            .occupants
            .iter()
            .flat_map(|(space, list)| list.iter().map(move |holder| (*space, *holder)))
            .filter(|(_, holder)| !world.is_alive(*holder))
            .collect()
    };
    for (space, holder) in gone {
        take_out(world, space, holder);
    }
    // A gone space's list goes once it is empty.
    let index = world.resource::<SpaceIndex>();
    let dead: Vec<Entity> = index
        .occupants
        .iter()
        .filter(|(space, list)| list.is_empty() && !world.is_alive(*space))
        .map(|(space, _)| *space)
        .collect();
    if !dead.is_empty() {
        // Empty lists alone: the set holds none of their pairs.
        let index = world.resource_mut::<SpaceIndex>();
        index.occupants.retain(|(space, _)| !dead.contains(space));
        index.reslot();
    }
    #[cfg(test)]
    world.resource::<SpaceIndex>().check_listed();
}

/// Takes `holder` off `space`'s count, its lines off the space with it: a
/// saved contributor's under its save ID, any other's under its slot, where
/// a contributor in that slot here has written its own over them.
fn take_out(world: &mut World, space: Entity, holder: Entity) {
    let index = world.resource_mut::<SpaceIndex>();
    index.unlist(space, holder);
    let at = index
        .contributed
        .iter()
        .position(|&(held, _)| held == holder);
    let saved = at.map(|at| index.contributed.swap_remove(at).1);
    let taken = world
        .resource::<SpaceIndex>()
        .occupants_of(space)
        .iter()
        .any(|held| held.id() == holder.id() && world.has::<Contributes>(*held));
    if let Some(stats) = world.get_mut::<Stats>(space) {
        if let Some(id) = saved {
            stats.remove_modifiers(&saved_source(id));
        }
        if !taken {
            stats.remove_modifiers(&slot_source(holder));
        }
    }
    crate::sim::pass::changed(world, space);
}

/// Takes `holder` out of its space as its run ends or the next begins, with
/// no event: off the space's count, its lines off the space and each of the
/// space's occupant statuses off it, the instance leaving live would end, so
/// another of the same effect stays. With its state kept, it enters again at
/// its next check.
pub(crate) fn leave(world: &mut World, holder: Entity) {
    let Some(space) = world.get::<SimState>(holder).and_then(|state| state.space) else {
        return;
    };
    if world.has_resource::<SpaceIndex>() {
        take_out(world, space, holder);
    }
    let held: Vec<u64> = match (
        world.get::<Space>(space),
        world.get::<crate::damage::effects::Effects>(holder),
    ) {
        (Some(space), Some(effects)) => space
            .occupant_statuses
            .iter()
            .filter_map(|status| {
                effects
                    .instances()
                    .find(|instance| instance.effect() == status)
            })
            .map(crate::damage::effects::EffectInstance::serial)
            .collect(),
        _ => Vec::new(),
    };
    for serial in held {
        crate::damage::effects::end_effect_serial_quietly(world, holder, serial);
    }
    let state = world.get_mut::<SimState>(holder).expect("held");
    state.space = None;
    state.outdoors = false;
}

/// Forgets where each holder was checked last, so its next check places it
/// though it has not moved: a run's end took each out of its space.
pub(crate) fn check_again(world: &mut World) {
    if let Some(index) = world.get_resource_mut::<SpaceIndex>() {
        index.checked.clear();
        index.floors.clear();
    }
}

/// Applies each of `space`'s occupant statuses `entity` holds no instance
/// of, as the index counts it in the space its saved form names: a
/// population row ends its plain statuses and keeps its sim ones, so its
/// promotion in its space loses none and takes none twice.
fn apply_missing(world: &mut World, entity: Entity, space: Entity) {
    let missing: Vec<DataRef<Effect>> = world
        .get::<Space>(space)
        .map(|space| {
            space
                .occupant_statuses
                .iter()
                .filter(|status| {
                    !world
                        .get::<crate::damage::effects::Effects>(entity)
                        .is_some_and(|effects| {
                            effects
                                .instances()
                                .any(|instance| instance.effect() == *status)
                        })
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    for status in missing {
        EffectRequest::new(entity, status).apply(world);
    }
}

/// Whether each of `holders` moved since its last check, every one after
/// a rebuild: one sorted merge of the holders by slot against the
/// positions checked last (A17), which then hold this check's; a gone
/// holder's dropped, another's kept. Under a [`Floors`] table a holder
/// whose floor changed moved too, each check's floor kept beside it (redo
/// 8.13).
fn check_moves(
    world: &mut World,
    holders: &[((bool, u64), Entity, Vec2)],
    rebuilt: bool,
) -> Vec<bool> {
    use std::cmp::Ordering;
    let floored = world.has_resource::<Floors>();
    let index = world.resource_mut::<SpaceIndex>();
    let last = std::mem::take(&mut index.checked);
    let last_floors = std::mem::take(&mut index.floors);
    // Floors kept for every last check; not when the table has just come,
    // when a holder's last check is no check on its floor.
    let kept = last_floors.len() == last.len();
    let mut by_slot: Vec<(u32, usize)> = holders
        .iter()
        .enumerate()
        .map(|(n, &(_, entity, _))| (entity.id(), n))
        .collect();
    by_slot.sort_unstable();
    let mut moved = vec![true; holders.len()];
    let mut checked: Vec<(Entity, Vec2)> = Vec::with_capacity(last.len().max(holders.len()));
    let mut floors: Vec<i8> = if floored {
        Vec::with_capacity(checked.capacity())
    } else {
        Vec::new()
    };
    let (mut i, mut j) = (0, 0);
    while i < last.len() || j < by_slot.len() {
        let order = match (last.get(i), by_slot.get(j)) {
            (Some(&(held, _)), Some(&(slot, _))) => held.id().cmp(&slot),
            (Some(_), None) => Ordering::Less,
            _ => Ordering::Greater,
        };
        match order {
            Ordering::Less => {
                // Not checked this time: kept while it lives, and under a
                // table while its floor's check is known, else checked
                // again when it is next.
                if world.is_alive(last[i].0) && (!floored || kept) {
                    checked.push(last[i]);
                    if floored {
                        floors.push(last_floors[i]);
                    }
                }
                i += 1;
            }
            Ordering::Greater | Ordering::Equal => {
                let n = by_slot[j].1;
                let (_, entity, at) = holders[n];
                let floor = if floored { floor_of(world, entity) } else { 0 };
                // A slot's last check is this holder's only for the same
                // generation.
                if order == Ordering::Equal {
                    let (held, was) = last[i];
                    let climbed = floored && !(kept && last_floors[i] == floor);
                    moved[n] = rebuilt || held != entity || was != at || climbed;
                    i += 1;
                }
                checked.push((entity, at));
                if floored {
                    floors.push(floor);
                }
                j += 1;
            }
        }
    }
    let index = world.resource_mut::<SpaceIndex>();
    index.checked = checked;
    index.floors = floors;
    moved
}

/// Moves `entity` from the space `from` to `to` at world time now: both
/// spaces and the holder settled and marked, the old occupant statuses
/// ended and the new applied, the counts moved, the events sent.
fn change_space(world: &mut World, entity: Entity, from: Option<Entity>, to: Option<Entity>) {
    // The spaces before the holder, and again while a lagging one's events
    // marked the other early: a space's reach its occupants, a
    // contributor's its space.
    crate::sim::pass::settle_together(world, &[from, to, Some(entity)]);
    if let Some(from) = from {
        let statuses = world
            .get::<Space>(from)
            .map(|space| space.occupant_statuses.clone())
            .unwrap_or_default();
        for status in &statuses {
            end_effect(world, entity, status);
        }
        world.resource_mut::<SpaceIndex>().unlist(from, entity);
        if let Some(queue) = world.get_resource_mut::<tungsten_core::EventQueue<SpaceExited>>() {
            queue.send(SpaceExited {
                entity,
                space: from,
            });
        }
    }
    let outdoors = to.is_some_and(|to| world.get::<Space>(to).is_some_and(Space::is_outdoors));
    if let Some(state) = world.get_mut::<SimState>(entity) {
        state.space = to;
        state.outdoors = outdoors;
    }
    if let Some(to) = to {
        let statuses = world
            .get::<Space>(to)
            .map(|space| space.occupant_statuses.clone())
            .unwrap_or_default();
        for status in statuses {
            EffectRequest::new(entity, status).apply(world);
        }
        world.resource_mut::<SpaceIndex>().list(to, entity);
        if let Some(queue) = world.get_resource_mut::<tungsten_core::EventQueue<SpaceEntered>>() {
            queue.send(SpaceEntered { entity, space: to });
        }
    }
    // Its own space moved, so a contributor's lines move with it.
    if world.has::<Contributes>(entity) {
        let source = contribution_source(world, entity);
        if let Some(from) = from
            && let Some(stats) = world.get_mut::<Stats>(from)
        {
            stats.remove_modifiers(&source);
            // One saved since it wrote them left them under its slot.
            stats.remove_modifiers(&slot_source(entity));
        }
        contribute(world, entity);
    }
    crate::sim::pass::mark(world, entity);
    for space in [from, to].into_iter().flatten() {
        crate::sim::pass::mark(world, space);
    }
}

/// The spaces, their membership and contributions (redo 8.9): registers
/// the `space` and `contributes` components (saved), the index, the
/// [`SpaceEntered`] and [`SpaceExited`] events and [`SPACE_MEMBERSHIP`] in
/// the overlap phase.
#[derive(Debug, Default, Clone, Copy)]
pub struct SpacesPlugin;

impl Plugin for SpacesPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        if !world.has_resource::<SpaceIndex>() {
            world.insert_resource(SpaceIndex::default());
        }
        world.register_event::<SpaceEntered>();
        world.register_event::<SpaceExited>();
        world.register_saved::<Space>(SPACE);
        world.register_saved::<Contributes>(CONTRIBUTES);
        world.register_component_with_assets(
            SPACE,
            |def: &SpaceDef, world: &World| check_space(def, world),
            |def: SpaceDef, context: &SpawnContext<'_>| {
                let mut stats = Stats::new();
                for (name, value) in &def.stats {
                    stats = stats.with(name, *value);
                    if let Some((min, max)) = bounds_of(context.world(), name) {
                        stats = stats.with_bounds(name, min, max);
                    }
                }
                let space = Space {
                    shape: Some(def.shape),
                    floor: def.floor,
                    occupant_statuses: def.occupant_statuses,
                };
                (space, Tags::new(def.tags), stats, SimState::new())
            },
        );
        world.register_component_with_assets(
            CONTRIBUTES,
            |def: &Contributes, world: &World| {
                for (i, line) in def.lines.iter().enumerate() {
                    line.holder.check(world, &format!("lines.{i}.while"))?;
                }
                Ok(())
            },
            |def: Contributes, _: &SpawnContext<'_>| (def, SimState::new()),
        );
        tungsten_core::save::on_area_unload(world, UNLOAD_HOOK, on_unload);
        tungsten_core::save::on_restore(world, RESTORE_HOOK, on_restored);
        describe_spaces(world);
        schedule.add(
            Phase::Overlap.stage(),
            Phase::Overlap.join(system(SPACE_MEMBERSHIP, membership)),
        );
    }
}

/// A `space` component's load check: its shape's numbers, its stats'
/// names, its tags declared and its occupant statuses there.
fn check_space(def: &SpaceDef, world: &World) -> Result<(), MissingAsset> {
    def.shape
        .check()
        .map_err(|why| MissingAsset::new("shape", "space shape", why))?;
    for (name, value) in &def.stats {
        if !valid_stat(name) || !value.is_finite() {
            return Err(MissingAsset::new(
                format!("stats.{name}"),
                "stat name with a finite value",
                name.as_str(),
            ));
        }
    }
    for (i, tag) in def.tags.iter().enumerate() {
        if !valid_tag(tag) {
            return Err(MissingAsset::new(
                format!("tags.{i}"),
                "tag name",
                tag.as_str(),
            ));
        }
        check_declared(world, &format!("tags.{i}"), tag)?;
    }
    for (i, status) in def.occupant_statuses.iter().enumerate() {
        status.check(world, &format!("occupant_statuses.{i}"))?;
    }
    Ok(())
}

/// The descriptions of the two components and their shapes.
fn describe_spaces(world: &mut World) {
    describe(
        world,
        ComponentDescription::new(
            SPACE,
            "A space: a holder with its own tags, stats and statuses, holding the holders its shape holds.",
        )
        .field(FieldDescription::new(
            "shape",
            FieldType::Shape(SPACE_SHAPE),
            "a spawned room's place's rect, or a rect or polygon in world pixels",
        ))
        .field(
            FieldDescription::new(
                "floor",
                FieldType::I64 {
                    min: Some(i64::from(i8::MIN)),
                    max: Some(i64::from(i8::MAX)),
                },
                "a rect's or polygon's floor under a `Floors` table, holding the holders on it alone; a place's space is on its place's floor, this one unread",
            )
            .default("0"),
        )
        .field(
            FieldDescription::new(
                "tags",
                FieldType::List(Box::new(FieldType::Tag)),
                "its own tags; the load checks each",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "stats",
                FieldType::Object("stat name → base"),
                "its own stats, each bounded as the data declares it: `temperature` approaching `temperature_target` at `exchange` where the data says so; the index keeps `occupants`",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "occupant_statuses",
                FieldType::List(Box::new(FieldType::Data(EFFECTS))),
                "statuses applied to a holder that enters and ended on one that leaves",
            )
            .default("null"),
        )
        .genre(TOP_DOWN)
        .genre(RPG)
        .genre(SIM)
        .sample(r#"{ "shape": { "rect": [0, 0, 64, 48] } }"#)
        .roundtrip(round_trip::<SpaceDef>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            SPACE_SHAPE,
            "A space's shape: one of a spawned room's place, a rect and a polygon.",
        )
        .field(FieldDescription::new(
            "place",
            FieldType::Text,
            "`room.place`: the place's rect, moved to where the room spawned",
        ))
        .field(FieldDescription::new(
            "rect",
            FieldType::Object(RECT_FORM),
            "a rect in world pixels",
        ))
        .field(FieldDescription::new(
            "polygon",
            FieldType::Object(POLYGON_FORM),
            "a polygon in world pixels, by the even-odd rule",
        ))
        .one_of()
        .sample(r#"{ "rect": [0, 0, 64, 48] }"#)
        .roundtrip(round_trip::<SpaceShape>),
    );
    describe(
        world,
        ComponentDescription::new(
            CONTRIBUTES,
            "Lines an object puts on the space that holds it, each while its filter passes the object's tags.",
        )
        .field(FieldDescription::new(
            "lines",
            FieldType::List(Box::new(FieldType::Shape(CONTRIBUTION))),
            "the lines, under the object's own source on the space: `contributes:<save ID>`, or `contrib:<entity>` for an object no save holds",
        ))
        .genre(TOP_DOWN)
        .genre(RPG)
        .sample(r#"{ "lines": [{ "stat": "temperature_target", "modifier": { "add": 14 } }] }"#)
        .roundtrip(round_trip::<Contributes>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            CONTRIBUTION,
            "A contribution's line: a stat of the space, its modifier, and the filter on the object's tags.",
        )
        .field(FieldDescription::new(
            "stat",
            FieldType::Text,
            "a stat of the space",
        ))
        .field(FieldDescription::new(
            "modifier",
            FieldType::Object("{ \"add\" | \"pct\" | \"mul\" | \"set\": number }"),
            "the line's modifier",
        ))
        .field(
            FieldDescription::new(
                "while",
                FieldType::Filter,
                "the object's tags it holds while; every tag set when left out",
            )
            .default("null"),
        )
        .sample(r#"{ "stat": "temperature_target", "modifier": { "add": 14 } }"#)
        .roundtrip(round_trip::<Contribution>),
    );
}

#[cfg(test)]
#[path = "../tests/sim_spaces.rs"]
mod tests;
