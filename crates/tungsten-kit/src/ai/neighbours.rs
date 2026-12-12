//! The neighbour index (redo 8.14's first plan, §2.3): one index a step over
//! every agent's point, bodiless movers included, in a fixed order, built in
//! the tick phase before perception, whose sharing and hearing read it in
//! place of their scans, each member's band by the view (§2.4) read at its
//! build, and which `steer`'s patterns read (§2.5); minds' partner searches
//! read it for the smart objects on members (redo 8.14's second plan).

use std::cmp::Ordering;

use glam::Vec2;
use tungsten_core::physics::{Collider, Velocity};
use tungsten_core::save;
use tungsten_core::{Entity, Floors, Schedule, World, floor_of, system};

use super::detail::{
    AI_QUEUE, AiBand, AiBudget, AiDetail, AiQueue, RESTORE_HOOK, ai_queue, restore_queue,
};
use super::influence::has_layers;
use super::mind::Mind;
use super::pattern::{CrowdCounts, Pattern};
use super::perception::{PERCEIVE, Perception};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::order_of;
use crate::motion::area::unshaken_view;
use crate::motion::drive::centre_of;
use crate::motion::top_down::TopDownMover;
use crate::sim::tiers::Tier;

/// The index's system, in the tick phase before [`PERCEIVE`].
pub const NEIGHBOURS: &str = "neighbours";

/// A cell's side by default, in pixels.
const CELL: f32 = 64.0;

/// A member that perceives.
pub(crate) const PERCEIVER: u8 = 1;
/// A member that hears.
pub(crate) const HEARER: u8 = 1 << 1;
/// A member that holds a pattern (Step 3).
pub(crate) const PATTERNED: u8 = 1 << 2;

/// One member's entry, as the step's build read it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Member {
    pub(crate) entity: Entity,
    /// Its place in the World's order, as perception sorts by it.
    pub(crate) key: (bool, u64),
    row: i32,
    col: i32,
    /// The point perception measures: [`centre_of`].
    pub(crate) centre: Vec2,
    /// Its `Velocity`, else zero.
    pub(crate) velocity: Vec2,
    /// Its collider's largest half extent, else a bodiless pattern
    /// holder's radius, else 0.
    pub(crate) radius: f32,
    /// [`PERCEIVER`], [`HEARER`] and [`PATTERNED`].
    pub(crate) flags: u8,
    /// Its band by the view, near without [`AiDetail`].
    pub(crate) band: AiBand,
    /// Its floor under a `Floors` table, else 0 (redo 8.13), in the
    /// padding.
    pub(crate) floor: i8,
}

/// The neighbour index: every holder of a `top_down_mover`, a `perception`,
/// a `mind` or a `pattern` whose [`centre_of`] gives a point, once each, by square cells
/// of [`Neighbours::cell`] pixels, rebuilt once a step in the tick phase
/// while something reads it. Its order is fixed: rows top to bottom,
/// columns left to right and a cell's members by the World's order. With
/// [`AiDetail`] each build reads a member's band by its distance to the
/// view ([`ai_band`](crate::ai_band)).
///
/// ```
/// use tungsten_kit::Neighbours;
///
/// let index = Neighbours::with_cell(32.0);
/// assert_eq!((index.len(), index.cell()), (0, 32.0));
/// assert_eq!(Neighbours::default().cell(), 64.0);
/// ```
#[derive(Debug, Clone)]
pub struct Neighbours {
    cell: f32,
    /// The members, sorted by row, column and order key.
    members: Vec<Member>,
    /// The holders, by index, as gathered at the World's structural
    /// totals in `gathered_at`; storage reused.
    gathered: Vec<Entity>,
    /// The World's archetype moves, spawns and despawns at the last gather:
    /// the holders change only with one of them, and a query allocates its
    /// match list, so a steady World is gathered once.
    gathered_at: Option<(u64, u64, u64)>,
    /// Each member's band, by index; the last build's kept for the hold.
    bands: Vec<(Entity, AiBand)>,
    last_bands: Vec<(Entity, AiBand)>,
    /// `bands` by the entity's slot (its `id()`), `None` where no member
    /// stands, so a band's read is one index and not a search; written
    /// with `bands`, its storage kept.
    slots: Vec<Option<(Entity, AiBand)>>,
    /// Whether a smart object sat on a member at `think`'s last gather:
    /// the index builds for minds' partner searches (A16).
    pub(crate) adverts: bool,
    /// Whether a threat table with `near` on stood at the `threat`
    /// system's last step: the index builds for its closeness (8.14's
    /// second plan).
    pub(crate) threats: bool,
    /// Whether the step's tick phase built it.
    built: bool,
}

impl Default for Neighbours {
    fn default() -> Self {
        Self::with_cell(CELL)
    }
}

impl Neighbours {
    /// An empty index of square cells `cell` pixels on a side.
    ///
    /// # Panics
    ///
    /// When `cell` is not positive and finite.
    #[must_use]
    pub fn with_cell(cell: f32) -> Self {
        assert!(
            cell.is_finite() && cell > 0.0,
            "Neighbours::with_cell: a cell of {cell} px"
        );
        Self {
            cell,
            members: Vec::new(),
            gathered: Vec::new(),
            gathered_at: None,
            bands: Vec::new(),
            last_bands: Vec::new(),
            slots: Vec::new(),
            adverts: false,
            threats: false,
            built: false,
        }
    }

    /// The members the last build found.
    #[must_use]
    pub fn len(&self) -> usize {
        self.members.len()
    }

    /// Whether the last build found no member, or none was built.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// A cell's side, in pixels.
    #[must_use]
    pub fn cell(&self) -> f32 {
        self.cell
    }

    /// The members, in the index's order.
    pub(crate) fn members(&self) -> &[Member] {
        &self.members
    }

    /// Whether the step's tick phase built it: false while nothing reads
    /// it, or before its first build.
    pub(crate) fn built(&self) -> bool {
        self.built
    }

    /// Visits each member whose centre lies within `radius` of `point`, in
    /// the index's order: the rows the radius covers top to bottom, each
    /// row's cells left to right, a cell's members by their order key; with
    /// a `floor`, those on it alone (redo 8.13).
    pub(crate) fn within(
        &self,
        point: Vec2,
        radius: f32,
        floor: Option<i8>,
        mut visit: impl FnMut(&Member),
    ) {
        self.within_at(point, radius, floor, |_, member| visit(member));
    }

    /// As [`within`](Self::within), each member visited with its place in
    /// [`members`](Self::members).
    pub(crate) fn within_at(
        &self,
        point: Vec2,
        radius: f32,
        floor: Option<i8>,
        mut visit: impl FnMut(usize, &Member),
    ) {
        if self.members.is_empty() || radius.is_nan() || radius < 0.0 {
            return;
        }
        // A margin past the rounding of `point ± radius`, so a member at
        // the radius on a cell's edge is never in a cell the box misses.
        let margin = (point.abs().max_element() + radius) * 1.0e-6 + 1.0e-6;
        let reach = radius + margin;
        let (top, bottom) = (self.cell_of(point.y - reach), self.cell_of(point.y + reach));
        let (left, right) = (self.cell_of(point.x - reach), self.cell_of(point.x + reach));
        let mut at = self.members.partition_point(|member| member.row < top);
        while let Some(first) = self.members.get(at) {
            let row = first.row;
            if row > bottom {
                break;
            }
            let end = at + self.members[at..].partition_point(|member| member.row == row);
            let start = at + self.members[at..end].partition_point(|member| member.col < left);
            for (offset, member) in self.members[start..end].iter().enumerate() {
                if member.col > right {
                    break;
                }
                if member.centre.distance(point) <= radius
                    && floor.is_none_or(|floor| member.floor == floor)
                {
                    visit(start + offset, member);
                }
            }
            at = end;
        }
    }

    /// Whether the last build took `entity` as a member.
    pub(crate) fn holds(&self, entity: Entity) -> bool {
        let holds = self.slot(entity).is_some();
        #[cfg(test)]
        assert_eq!(
            holds,
            self.searched_holds(entity),
            "the band slots differ from the bands on {entity:?}'s membership"
        );
        holds
    }

    /// [`holds`](Self::holds) by a search of the bands, as before the
    /// slots: the reference each read is checked against (`D-342`).
    #[cfg(test)]
    fn searched_holds(&self, entity: Entity) -> bool {
        matches!(
            self.bands
                .binary_search_by_key(&entity.id(), |(member, _)| member.id()),
            Ok(at) if self.bands[at].0 == entity
        )
    }

    /// Visits each member the last build banded otherwise than the build
    /// before, or that the build before did not take, with its band, and
    /// each the build before took that the last did not, with near, as
    /// [`band_of`](Self::band_of) reads a non-member, by index: what a
    /// tier's swap reads (redo 8.9's second part, §2.11).
    pub(crate) fn band_changes(&self, mut visit: impl FnMut(Entity, AiBand)) {
        // Both lists by index: one merge.
        let (mut now, mut was) = (0, 0);
        loop {
            match (self.bands.get(now), self.last_bands.get(was)) {
                (Some(&(entity, band)), Some(&(last, last_band))) => {
                    match entity.id().cmp(&last.id()) {
                        Ordering::Less => {
                            visit(entity, band);
                            now += 1;
                        }
                        Ordering::Greater => {
                            visit(last, AiBand::Near);
                            was += 1;
                        }
                        Ordering::Equal => {
                            if entity != last {
                                // The index's entity went, another took it.
                                visit(last, AiBand::Near);
                                visit(entity, band);
                            } else if band != last_band {
                                visit(entity, band);
                            }
                            now += 1;
                            was += 1;
                        }
                    }
                }
                (Some(&(entity, band)), None) => {
                    visit(entity, band);
                    now += 1;
                }
                (None, Some(&(last, _))) => {
                    visit(last, AiBand::Near);
                    was += 1;
                }
                (None, None) => return,
            }
        }
    }

    /// `entity`'s band at the last build: near for a non-member.
    pub(crate) fn band_of(&self, entity: Entity) -> AiBand {
        let band = self.slot(entity).unwrap_or(AiBand::Near);
        #[cfg(test)]
        assert_eq!(
            band,
            self.searched_band_of(entity),
            "the band slots differ from the bands on {entity:?}'s band"
        );
        band
    }

    /// [`band_of`](Self::band_of) by a search of the bands, as before the
    /// slots: the reference each read is checked against (`D-342`).
    #[cfg(test)]
    fn searched_band_of(&self, entity: Entity) -> AiBand {
        match self
            .bands
            .binary_search_by_key(&entity.id(), |(member, _)| member.id())
        {
            Ok(at) if self.bands[at].0 == entity => self.bands[at].1,
            _ => AiBand::Near,
        }
    }

    /// `entity`'s band by its slot, when the last build took it.
    fn slot(&self, entity: Entity) -> Option<AiBand> {
        match self.slots.get(entity.id() as usize) {
            Some(&Some((member, band))) if member == entity => Some(band),
            _ => None,
        }
    }

    /// Empties the bands' slots, the bands left as they are.
    fn clear_slots(&mut self) {
        for &(entity, _) in &self.bands {
            self.slots[entity.id() as usize] = None;
        }
    }

    /// Writes the bands into their slots, the table grown to the last's
    /// (the bands go by index, so the last is the highest).
    fn fill_slots(&mut self) {
        let Some(&(last, _)) = self.bands.last() else {
            return;
        };
        let len = last.id() as usize + 1;
        if self.slots.len() < len {
            self.slots.resize(len, None);
        }
        for &(entity, band) in &self.bands {
            self.slots[entity.id() as usize] = Some((entity, band));
        }
    }

    /// The cell holding `at` along one axis.
    fn cell_of(&self, at: f32) -> i32 {
        // Saturating: a point past i32's cells shares the last.
        (at / self.cell).floor() as i32
    }

    /// Gathers the holders of a `top_down_mover`, a `perception`, a `mind`
    /// or a `pattern`, once each, by index.
    fn gather(&mut self, world: &World) {
        self.gathered.clear();
        self.gathered.extend(
            world
                .query::<(Entity, &TopDownMover)>()
                .map(|(entity, _)| entity),
        );
        self.gathered.extend(
            world
                .query::<(Entity, &Perception)>()
                .map(|(entity, _)| entity),
        );
        self.gathered
            .extend(world.query::<(Entity, &Mind)>().map(|(entity, _)| entity));
        if world.has_any::<Pattern>() {
            self.gathered.extend(
                world
                    .query::<(Entity, &Pattern)>()
                    .map(|(entity, _)| entity),
            );
        }
        // Once each: a live entity's index is its own.
        self.gathered.sort_unstable_by_key(|entity| entity.id());
        self.gathered.dedup();
    }

    /// Rebuilds the index from where every member stands now, the holders
    /// gathered again only after a structural change.
    fn build(&mut self, world: &World) {
        let counters = world.counters();
        let at = (
            counters.archetype_moves,
            counters.spawned,
            counters.despawned,
        );
        if self.gathered_at != Some(at) {
            self.gather(world);
            self.gathered_at = Some(at);
        }
        let order = order_of(world);
        let detail = world.get_resource::<AiDetail>().copied();
        let view = detail.and_then(|_| unshaken_view(world));
        let floored = world.has_resource::<Floors>();
        self.clear_slots();
        std::mem::swap(&mut self.bands, &mut self.last_bands);
        self.bands.clear();
        let mut last = 0;
        self.members.clear();
        for &entity in &self.gathered {
            let Some(centre) = centre_of(world, entity) else {
                continue;
            };
            // The last build's band, the two lists both by index.
            while self
                .last_bands
                .get(last)
                .is_some_and(|(member, _)| member.id() < entity.id())
            {
                last += 1;
            }
            let was = self
                .last_bands
                .get(last)
                .filter(|(member, _)| *member == entity)
                .map(|&(_, band)| band);
            let band = match (detail, view) {
                (Some(detail), Some(view)) => detail.band(outside(centre, view), was),
                _ => AiBand::Near,
            };
            self.bands.push((entity, band));
            let pattern = world.get::<Pattern>(entity);
            let flags = world.get::<Perception>(entity).map_or(0, |perception| {
                if perception.hears() {
                    PERCEIVER | HEARER
                } else {
                    PERCEIVER
                }
            }) | if pattern.is_some() { PATTERNED } else { 0 };
            self.members.push(Member {
                entity,
                key: order.key(entity),
                row: self.cell_of(centre.y),
                col: self.cell_of(centre.x),
                centre,
                velocity: world.get::<Velocity>(entity).map_or_else(
                    || {
                        world
                            .get::<TopDownMover>(entity)
                            .map_or(Vec2::ZERO, TopDownMover::velocity)
                    },
                    |velocity| velocity.0,
                ),
                radius: world.get::<Collider>(entity).map_or_else(
                    || pattern.map_or(0.0, Pattern::radius),
                    |collider| collider.shape.half_extents().max_element(),
                ),
                flags,
                band,
                floor: if floored { floor_of(world, entity) } else { 0 },
            });
        }
        self.fill_slots();
        // Keys are distinct (live save IDs are, naming refusing a clash or
        // a taken name), so the unstable sort's order is the one order.
        self.members
            .sort_unstable_by_key(|member| (member.row, member.col, member.key));
    }
}

/// Fills `out` with the members of the step's [`Neighbours`] whose centres
/// lay within `radius` of `point` when the tick phase built it, before the
/// step's movement, in the index's order (rows top to bottom, columns left
/// to right, a cell's members by the World's order), on every floor; empty
/// without the index or while nothing reads it.
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::World;
/// use tungsten_kit::{Neighbours, neighbours_within};
///
/// let mut world = World::new();
/// world.insert_resource(Neighbours::default());
/// let mut near = vec![];
/// neighbours_within(&world, Vec2::ZERO, 64.0, &mut near);
/// assert!(near.is_empty(), "no build yet");
/// ```
pub fn neighbours_within(world: &World, point: Vec2, radius: f32, out: &mut Vec<Entity>) {
    out.clear();
    if let Some(index) = world.get_resource::<Neighbours>() {
        index.within(point, radius, None, |member| out.push(member.entity));
    }
}

/// How far `point` lies outside the box `view` (its least and greatest
/// corners): 0 inside it.
pub(crate) fn outside(point: Vec2, (least, most): (Vec2, Vec2)) -> f32 {
    let x = (least.x - point.x).max(point.x - most.x).max(0.0);
    let y = (least.y - point.y).max(point.y - most.y).max(0.0);
    Vec2::new(x, y).length()
}

/// Inserts [`Neighbours`], [`AiQueue`], [`AiBudget`] and [`CrowdCounts`]
/// when missing, registers the queue's restore hook and adds [`AI_QUEUE`] then
/// [`NEIGHBOURS`] in the tick phase before [`PERCEIVE`] when the schedule
/// lacks them, so each AI plugin that reads the index or the queue calls it
/// and a game adding any of them gets it once.
pub(crate) fn ensure_crowd(schedule: &mut Schedule, world: &mut World) {
    ensure_phases(schedule);
    if !world.has_resource::<Neighbours>() {
        world.insert_resource(Neighbours::default());
    }
    if !world.has_resource::<AiQueue>() {
        world.insert_resource(AiQueue::default());
    }
    if !world.has_resource::<AiBudget>() {
        world.insert_resource(AiBudget::default());
    }
    if !world.has_resource::<CrowdCounts>() {
        world.insert_resource(CrowdCounts::default());
    }
    save::on_restore(world, RESTORE_HOOK, restore_queue);
    if !schedule.contains(AI_QUEUE) {
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(AI_QUEUE, ai_queue))
                .before(NEIGHBOURS)
                .before_if_present(PERCEIVE),
        );
    }
    if !schedule.contains(NEIGHBOURS) {
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(NEIGHBOURS, neighbours))
                .before_if_present(PERCEIVE),
        );
    }
}

/// Whether anything reads the index this step: a perceiver, a pattern
/// holder, an influence layer, [`AiDetail`] with a mover or a mind to
/// band, a tier, whose swaps follow the bands (so one far comes back
/// once `AiDetail` goes), a smart object on a member for minds' partner
/// searches, or a threat table with `near` on.
fn read(world: &World) -> bool {
    world.has_any::<Perception>()
        || world.has_any::<Pattern>()
        || has_layers(world)
        || (world.has_resource::<AiDetail>()
            && (world.has_any::<TopDownMover>() || world.has_any::<Mind>()))
        || world.has_any::<Tier>()
        || world
            .get_resource::<Neighbours>()
            .is_some_and(|index| index.adverts || index.threats)
}

/// Whether the index takes `entity` as a member: a holder of a
/// `top_down_mover`, a `perception`, a `mind` or a `pattern` with a
/// [`centre_of`].
pub(crate) fn is_member(world: &World, entity: Entity) -> bool {
    (world.has::<TopDownMover>(entity)
        || world.has::<Perception>(entity)
        || world.has::<Mind>(entity)
        || world.has::<Pattern>(entity))
        && centre_of(world, entity).is_some()
}

/// The [`NEIGHBOURS`] system: the index rebuilt while something reads it,
/// else emptied, its storage kept either way.
pub(crate) fn neighbours(world: &mut World) {
    let reading = read(world);
    let Some(index) = world.get_resource_mut::<Neighbours>() else {
        return;
    };
    if !reading {
        index.members.clear();
        index.clear_slots();
        index.bands.clear();
        index.built = false;
        if let Some(counts) = world.get_resource_mut::<CrowdCounts>() {
            counts.members = 0;
            counts.far = 0;
        }
        return;
    }
    let cell = index.cell;
    let mut index = std::mem::replace(index, Neighbours::with_cell(cell));
    index.build(world);
    index.built = true;
    let far = index
        .bands
        .iter()
        .filter(|(_, band)| *band == AiBand::Far)
        .count();
    let members = index.members.len();
    *world.resource_mut::<Neighbours>() = index;
    if let Some(counts) = world.get_resource_mut::<CrowdCounts>() {
        counts.members = members as u64;
        counts.far = far as u64;
    }
}

#[cfg(test)]
#[path = "../tests/neighbours.rs"]
mod tests;
