//! Priorities and hauling (redo 8.9's second part, §2.4): a job's priority
//! as a line on its holder's weight stat; stockpiles, spaces cut into
//! cells that each hold one stack of the items they accept; and hauls, an
//! item's advert whose behaviour's `pick_up` takes the item as cargo and
//! reserves the free cell nearest it, `go: "drop"` walks there and `drop`
//! lays it, tagged `hauling.stored`; or, before any cell, the nearest
//! blueprint still short of the item, which its `drop` delivers to (§2.6).

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::save;
use tungsten_core::{
    DataRegistry, Entity, Inspectable, Plugin, Schedule, SpawnContext, World, system,
};

use crate::ai::mind::{Mind, entry_of};
use crate::ai::smart::{SMART_OBJECTS, leaving};
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, SIM, TOP_DOWN, describe,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::lines::Line;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::order_of;
use crate::foundation::stats::{Modifier, Stats, valid_stat};
use crate::foundation::tags::{HAULING_STORED, TagFilter, Tags, covers};
use crate::items::base::ItemBase;
use crate::items::ground::{GroundItem, lay};
use crate::items::item::{Item, saved_items};
use crate::lifecycle::ended::{KIT_DESPAWN, end, ensure_kit_despawn};
use crate::motion::drive::{centre_of, prefab_centre};
use crate::overlap::pickup::Pickup;
use crate::sim::construction::{Blueprint, blueprint_point, nearest_short};
use crate::sim::spaces::{WorldShape, space_shape};

/// [`HaulingPlugin`]'s system, in the intent phase after `smart_objects`:
/// it tags each ground item lying in a cell that accepts it
/// `hauling.stored` and clears the tag elsewhere.
pub const HAULING: &str = "hauling";

/// The scene component and its saved name.
const STOCKPILE: &str = "stockpile";
/// The cargo's saved name.
const CARGO: &str = "hauling";
/// The restore hook that lays every cargo at its holder.
const RESTORE_HOOK: &str = "kit.hauling";
/// The react system, before the kit's despawn, that lays the cargo of
/// each holder leaving play.
const LAY_LEAVING: &str = "hauling_lay";
/// A cell's side when a stockpile gives none, in pixels.
const CELL: f32 = 32.0;
/// The most cells a stockpile's grid holds a side.
const MOST_SIDE: u32 = 256;

/// A job's priority (redo 8.9's second part, §2.4): a factor on its
/// holder's weight in the context of the job's tag, which
/// [`set_priority`] writes as a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Priority {
    /// × 8.
    Top,
    /// × 4.
    High,
    /// × 2.
    Normal,
    /// × 1, as a job with no priority set reads.
    Low,
    /// × 0: never chosen.
    Never,
}

impl Priority {
    /// Its factor on the holder's weight.
    #[must_use]
    pub fn factor(self) -> f32 {
        match self {
            Priority::Top => 8.0,
            Priority::High => 4.0,
            Priority::Normal => 2.0,
            Priority::Low => 1.0,
            Priority::Never => 0.0,
        }
    }
}

/// Sets `holder`'s priority for `job` (redo 8.9's second part, §2.4): the
/// lines its source `priority.<job>` gave removed, then a line from it on
/// the holder's mind's weight stat (`weight` without a mind) multiplying
/// it by the priority's factor in the context of the job's tag,
/// `job.<job>`, which the job's adverts carry; `Never` disqualifies them.
/// False, changing nothing, without [`Stats`], with a mind whose entry the
/// data lacks, or for a `job` that is not `[a-z][a-z0-9_]*`.
///
/// # Examples
///
/// ```
/// use tungsten_core::World;
/// use tungsten_kit::Stats;
/// use tungsten_kit::sim::{Priority, set_priority};
///
/// let mut world = World::new();
/// let hauler = world.spawn_with((Stats::new(),));
/// assert!(set_priority(&mut world, hauler, "haul", Priority::High));
/// assert!(set_priority(&mut world, hauler, "haul", Priority::Never));
/// assert_eq!(world.get::<Stats>(hauler).unwrap().lines().count(), 1);
/// ```
pub fn set_priority(world: &mut World, holder: Entity, job: &str, priority: Priority) -> bool {
    if !valid_stat(job) || !world.has::<Stats>(holder) {
        return false;
    }
    let stat = match world.get::<Mind>(holder) {
        Some(mind) => match entry_of(world, mind) {
            Some(entry) => entry.weight.clone(),
            None => return false,
        },
        None => "weight".to_owned(),
    };
    let source = format!("priority.{job}");
    let line = Line::new(Modifier::Mul(priority.factor()))
        .with(TagFilter::new().all([format!("job.{job}")]));
    let stats = world.get_mut::<Stats>(holder).expect("checked");
    stats.remove_modifiers(&source);
    stats.add_line(&stat, &source, line);
    true
}

/// A stockpile (redo 8.9's second part, §2.4), the scene component
/// `stockpile` beside a [`Space`](super::Space): its shape's bounding box
/// cut into `cell`-pixel squares from its least corner, at most 256 a
/// side, each whose centre the shape holds a cell of one stack of an item
/// whose base's tags `accepts` passes. A ground item lying in such a cell
/// is tagged `hauling.stored`; a haul's `pick_up` reserves the free cell
/// nearest its item, one an equal stack with room counting as free.
///
/// Scene name `stockpile`: `{ "accepts": { "all": ["item.log"] }, "cell":
/// 32 }`, every item and 32 px by default; the load checks the filter's
/// tags. Saved.
///
/// # Examples
///
/// ```
/// use tungsten_kit::TagFilter;
/// use tungsten_kit::sim::Stockpile;
///
/// let yard = Stockpile::new(TagFilter::new().all(["item.log"])).with_cell(24.0);
/// assert_eq!(yard.cell(), 24.0);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "StockpileFields", into = "StockpileFields")]
pub struct Stockpile {
    accepts: TagFilter,
    cell: f32,
}

impl Stockpile {
    /// A stockpile of 32 px cells accepting what `accepts` passes.
    #[must_use]
    pub fn new(accepts: TagFilter) -> Self {
        Self {
            accepts,
            cell: CELL,
        }
    }

    /// Its cells `cell` pixels a side.
    ///
    /// # Panics
    ///
    /// When `cell` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_cell(mut self, cell: f32) -> Self {
        assert!(
            cell.is_finite() && cell > 0.0,
            "Stockpile::with_cell: finite and above 0 (got {cell})"
        );
        self.cell = cell;
        self
    }

    /// What it accepts, by an item's base's tags.
    #[must_use]
    pub fn accepts(&self) -> &TagFilter {
        &self.accepts
    }

    /// Its cells' side in pixels.
    #[must_use]
    pub fn cell(&self) -> f32 {
        self.cell
    }

    /// Whether it accepts `item`: its filter passes the base's tags.
    fn takes(&self, world: &World, item: &Item) -> bool {
        let base = world
            .get_resource::<DataRegistry>()
            .and_then(|data| data.get::<ItemBase>(item.base()));
        self.accepts
            .matches_by(|tag| base.is_some_and(|base| base.tags().any(|name| covers(name, tag))))
    }
}

/// `stockpile` as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StockpileFields {
    #[serde(default)]
    accepts: TagFilter,
    #[serde(default = "cell")]
    cell: f32,
}

fn cell() -> f32 {
    CELL
}

impl TryFrom<StockpileFields> for Stockpile {
    type Error = String;

    fn try_from(fields: StockpileFields) -> Result<Self, Self::Error> {
        if !(fields.cell.is_finite() && fields.cell > 0.0) {
            return Err(format!("cell: finite and above 0 (got {})", fields.cell));
        }
        Ok(Self {
            accepts: fields.accepts,
            cell: fields.cell,
        })
    }
}

impl From<Stockpile> for StockpileFields {
    fn from(pile: Stockpile) -> Self {
        Self {
            accepts: pile.accepts,
            cell: pile.cell,
        }
    }
}

impl Inspectable for Stockpile {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        vec![
            (
                "accepts",
                serde_json::to_string(&self.accepts).unwrap_or_default(),
            ),
            ("cell", format!("{}", self.cell)),
        ]
    }
}

/// A hauler's cargo (redo 8.9's second part, §2.4): the item its haul's
/// `pick_up` took, whole, carried apart from any bag until its `drop`
/// lays it in its cell. An end before the drop, a break among them, lays
/// it where its holder stands, as a load does. Saved as `hauling`, at
/// version 2.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hauling {
    item: Item,
}

impl Hauling {
    /// The item carried.
    #[must_use]
    pub fn item(&self) -> &Item {
        &self.item
    }
}

/// A cell a haul reserved: its holder's, until its `drop`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Haul {
    pub(crate) holder: Entity,
    pub(crate) stockpile: Entity,
    pub(crate) cell: u32,
}

/// A delivery a haul holds (redo 8.9's second part, §2.6): `count` of a
/// blueprint's need, its holder's until its `drop`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Delivery {
    pub(crate) holder: Entity,
    pub(crate) blueprint: Entity,
    pub(crate) need: usize,
    pub(crate) count: u32,
}

/// The cells and deliveries the hauls hold, a World resource, not saved: a
/// load lays every cargo, so none is held after it.
#[derive(Debug, Default)]
pub(crate) struct Hauls {
    pub(crate) held: Vec<Haul>,
    pub(crate) deliveries: Vec<Delivery>,
    /// The tags want a sweep with no stockpile and no cargo: one was set,
    /// or a load may have brought one.
    sweep: bool,
}

impl Hauls {
    fn of(&self, holder: Entity) -> Option<Haul> {
        self.held.iter().copied().find(|haul| haul.holder == holder)
    }

    fn delivery_of(&self, holder: Entity) -> Option<Delivery> {
        self.deliveries
            .iter()
            .copied()
            .find(|delivery| delivery.holder == holder)
    }

    /// How much of `blueprint`'s need `need` the hauls hold on the way,
    /// but `but`'s.
    pub(crate) fn on_the_way(&self, blueprint: Entity, need: usize, but: Option<Entity>) -> u32 {
        self.deliveries
            .iter()
            .filter(|delivery| {
                delivery.blueprint == blueprint
                    && delivery.need == need
                    && Some(delivery.holder) != but
            })
            .map(|delivery| delivery.count)
            .sum()
    }

    fn holds(&self, stockpile: Entity, cell: u32) -> bool {
        self.held
            .iter()
            .any(|haul| haul.stockpile == stockpile && haul.cell == cell)
    }
}

/// A stockpile's cells: its shape's bounding box in squares from its least
/// corner.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Grid {
    origin: Vec2,
    side: f32,
    cols: u32,
    rows: u32,
}

impl Grid {
    fn of(shape: &WorldShape, side: f32) -> Self {
        let (min, max) = shape.bounds();
        let size = (max - min).max(Vec2::ZERO) / side;
        Self {
            origin: min,
            side,
            cols: (size.x.ceil() as u32).min(MOST_SIDE),
            rows: (size.y.ceil() as u32).min(MOST_SIDE),
        }
    }

    fn len(&self) -> u32 {
        self.cols * self.rows
    }

    fn centre(&self, index: u32) -> Vec2 {
        let (col, row) = (index % self.cols, index / self.cols);
        self.origin + (Vec2::new(col as f32, row as f32) + 0.5) * self.side
    }

    /// The square `point` lies in.
    fn index_at(&self, point: Vec2) -> Option<u32> {
        let at = ((point - self.origin) / self.side).floor();
        if !(at.x >= 0.0 && at.y >= 0.0) {
            return None;
        }
        let (col, row) = (at.x as u32, at.y as u32);
        (col < self.cols && row < self.rows).then_some(row * self.cols + col)
    }
}

/// One stockpile's cells as a step reads them.
#[derive(Debug, Clone)]
pub(crate) struct Pile {
    pub(crate) entity: Entity,
    shape: WorldShape,
    grid: Grid,
}

impl Pile {
    /// `entity`'s, when it is a stockpile with a shape.
    pub(crate) fn of(world: &World, entity: Entity) -> Option<Self> {
        let side = world.get::<Stockpile>(entity)?.cell;
        let shape = space_shape(world, entity)?;
        Some(Self {
            entity,
            grid: Grid::of(&shape, side),
            shape,
        })
    }

    /// The cell `point` lies in.
    pub(crate) fn cell_at(&self, point: Vec2) -> Option<u32> {
        let index = self.grid.index_at(point)?;
        self.shape.holds(self.grid.centre(index)).then_some(index)
    }

    /// Its cells and their centres, in index order: row by row from its
    /// least corner.
    pub(crate) fn cells(&self) -> impl Iterator<Item = (u32, Vec2)> + '_ {
        (0..self.grid.len())
            .map(|index| (index, self.grid.centre(index)))
            .filter(|&(_, centre)| self.shape.holds(centre))
    }

    /// `cell`'s centre, when the stockpile still has that cell: in its
    /// grid, the centre in its shape.
    pub(crate) fn centre(&self, cell: u32) -> Option<Vec2> {
        let centre = (cell < self.grid.len()).then(|| self.grid.centre(cell))?;
        self.shape.holds(centre).then_some(centre)
    }
}

/// Whether the stack `stack` lying in a cell takes `item` whole: equal
/// items with room under the base's stack.
fn takes_onto(world: &World, stack: Entity, item: &Item) -> bool {
    let Some(lying) = world.get::<GroundItem>(stack).map(GroundItem::item) else {
        return false;
    };
    let most = world
        .get_resource::<DataRegistry>()
        .and_then(|data| data.get::<ItemBase>(item.base()))
        .map_or(1, ItemBase::stack);
    lying.stacks_with(item) && lying.count().saturating_add(item.count()) <= most
}

/// The ground items lying in `piles`' cells, as (pile's index, cell,
/// item), sorted.
fn lying(world: &World, piles: &[Pile]) -> Vec<(usize, u32, Entity)> {
    let mut lying = Vec::new();
    if piles.is_empty() || !world.has_any::<GroundItem>() {
        return lying;
    }
    for (entity, _) in world.query::<(Entity, &GroundItem)>() {
        if leaving(world, entity) {
            continue;
        }
        let Some(at) = centre_of(world, entity) else {
            continue;
        };
        for (index, pile) in piles.iter().enumerate() {
            if let Some(cell) = pile.cell_at(at) {
                lying.push((index, cell, entity));
            }
        }
    }
    lying.sort_unstable_by_key(|&(index, cell, entity)| (index, cell, entity.id()));
    lying
}

/// The stockpiles that accept `item`, in save order.
fn piles_for(world: &World, item: &Item) -> Vec<Pile> {
    let order = order_of(world);
    let mut entities: Vec<Entity> = world
        .query::<(Entity, &Stockpile)>()
        .filter(|(_, pile)| pile.takes(world, item))
        .map(|(entity, _)| entity)
        .collect();
    entities.sort_by_key(|&entity| order.key(entity));
    entities
        .into_iter()
        .filter_map(|entity| Pile::of(world, entity))
        .collect()
}

/// The free cell of `piles`, those that accept `item`, nearest `from`:
/// unreserved, and empty or holding a stack that takes it whole; ties to
/// the first stockpile in save order, then the first cell.
fn nearest_free(world: &World, piles: &[Pile], item: &Item, from: Vec2) -> Option<(Entity, u32)> {
    let lying = lying(world, piles);
    let hauls = world.get_resource::<Hauls>();
    let mut best: Option<(f32, Entity, u32)> = None;
    for (index, pile) in piles.iter().enumerate() {
        for (cell, centre) in pile.cells() {
            if hauls.is_some_and(|hauls| hauls.holds(pile.entity, cell)) {
                continue;
            }
            let at = lying.partition_point(|&(i, c, _)| (i, c) < (index, cell));
            let mut stacks = lying[at..]
                .iter()
                .take_while(|&&(i, c, _)| (i, c) == (index, cell))
                .peekable();
            let free = stacks.peek().is_none()
                || stacks.any(|&(_, _, stack)| takes_onto(world, stack, item));
            let distance = centre.distance_squared(from);
            if free && best.is_none_or(|(least, ..)| distance < least) {
                best = Some((distance, pile.entity, cell));
            }
        }
    }
    best.map(|(_, pile, cell)| (pile, cell))
}

/// The `ground` prefab of `item`'s base.
fn ground_of(world: &World, item: &Item) -> Option<String> {
    world
        .get_resource::<DataRegistry>()?
        .get::<ItemBase>(item.base())?
        .ground()
        .map(str::to_owned)
}

/// Tags `entity` `hauling.stored`, or clears the tag; nothing when it
/// already reads so.
fn set_stored(world: &mut World, entity: Entity, stored: bool) {
    match world.get_mut::<Tags>(entity) {
        Some(tags) if tags.has(HAULING_STORED) == stored => {}
        Some(tags) if stored => {
            tags.insert(HAULING_STORED);
        }
        Some(tags) => {
            tags.remove(HAULING_STORED);
        }
        None if stored => world.insert(entity, Tags::new([HAULING_STORED])),
        None => {}
    }
}

/// A haul's `pick_up` (redo 8.9's second part, §2.4, §2.6): holds the
/// delivery of as much of `object`'s ground item as the nearest blueprint
/// still short of it needs, the rest laid anew where it lay, else reserves
/// the free cell nearest the item that accepts it and takes it whole; the
/// cargo goes into `holder`'s [`Hauling`] and the object is listed for the
/// step's despawn, its pickup gone at once; or fails, changing nothing,
/// with no ground item, a base with no `ground` to lay it back on, no
/// blueprint short of it and the item lying in a cell that accepts it
/// already, or no free cell.
pub(crate) fn pick_up(
    world: &mut World,
    holder: Entity,
    object: Entity,
) -> Result<(), &'static str> {
    if world.has::<Hauling>(holder) {
        return Err("already carrying");
    }
    let Some(item) = world
        .get::<GroundItem>(object)
        .map(|ground| ground.item().clone())
    else {
        return Err("no item");
    };
    let Some(ground) = ground_of(world, &item) else {
        return Err("no ground prefab");
    };
    let at = centre_of(world, object);
    let from = at.unwrap_or(Vec2::ZERO);
    if let Some((blueprint, need, count)) = nearest_short(world, &item, from) {
        if count < item.count() {
            // The stack keeps its uid; the part split off takes none, as a
            // bag's part drop does.
            let rest = item.clone().with_count(item.count() - count);
            let mut cargo = item.with_count(count);
            cargo.set_uid(0);
            let point = from - prefab_centre(world, &ground);
            take_up(world, holder, object, cargo);
            lay(world, &rest, point, holder);
        } else {
            take_up(world, holder, object, item);
        }
        hauls_mut(world).deliveries.push(Delivery {
            holder,
            blueprint,
            need,
            count,
        });
        return Ok(());
    }
    let piles = piles_for(world, &item);
    if at.is_some_and(|at| piles.iter().any(|pile| pile.cell_at(at).is_some())) {
        return Err("stored");
    }
    let Some((stockpile, cell)) = nearest_free(world, &piles, &item, from) else {
        return Err("no free cell");
    };
    take_up(world, holder, object, item);
    hauls_mut(world).held.push(Haul {
        holder,
        stockpile,
        cell,
    });
    Ok(())
}

/// `object`'s ground item taken up as `holder`'s cargo: its ground item and
/// pickup gone at once, the object listed for the step's despawn.
fn take_up(world: &mut World, holder: Entity, object: Entity, item: Item) {
    world.remove_component::<GroundItem>(object);
    world.remove_component::<Pickup>(object);
    end(world, object, HAULING);
    world.insert(holder, Hauling { item });
}

/// Where `holder`'s haul drops: its blueprint's centre, or its reserved
/// cell's.
pub(crate) fn drop_point(world: &World, holder: Entity) -> Option<Vec2> {
    let hauls = world.get_resource::<Hauls>()?;
    if let Some(delivery) = hauls.delivery_of(holder) {
        return blueprint_point(world, delivery.blueprint);
    }
    let haul = hauls.of(holder)?;
    Pile::of(world, haul.stockpile)?.centre(haul.cell)
}

/// A haul's `drop`: `holder`'s cargo delivered to its blueprint, or laid
/// in its reserved cell, centred there, or onto the equal stack lying
/// there, tagged `hauling.stored` at once, the cargo and the cell let go;
/// or fails, changing nothing, with no cargo, no blueprint (built or gone),
/// no cell (its stockpile no longer has it) or a cell whose stacks none
/// takes it.
pub(crate) fn drop_cargo(world: &mut World, holder: Entity) -> Result<(), &'static str> {
    let Some(cargo) = world
        .get::<Hauling>(holder)
        .map(|hauling| hauling.item.clone())
    else {
        return Err("no cargo");
    };
    if let Some(delivery) = world
        .get_resource::<Hauls>()
        .and_then(|hauls| hauls.delivery_of(holder))
    {
        return drop_delivery(world, delivery, &cargo);
    }
    let Some((pile, cell, centre)) = world
        .get_resource::<Hauls>()
        .and_then(|hauls| hauls.of(holder))
        .and_then(|haul| {
            let pile = Pile::of(world, haul.stockpile)?;
            let centre = pile.centre(haul.cell)?;
            Some((pile, haul.cell, centre))
        })
    else {
        return Err("no cell");
    };
    let lying = lying(world, &[pile]);
    let mut stacks = lying
        .iter()
        .filter(|&&(_, at, _)| at == cell)
        .map(|&(_, _, stack)| stack)
        .peekable();
    let empty = stacks.peek().is_none();
    match stacks.find(|&stack| takes_onto(world, stack, &cargo)) {
        Some(stack) => {
            let ground = world.get_mut::<GroundItem>(stack).expect("lying");
            ground.add(cargo.count());
            set_stored(world, stack, true);
        }
        None if !empty => return Err("cell taken"),
        None => {
            let ground = ground_of(world, &cargo).ok_or("no ground prefab")?;
            let point = centre - prefab_centre(world, &ground);
            let laid = lay(world, &cargo, point, holder).ok_or("no ground prefab")?;
            set_stored(world, laid, true);
        }
    }
    world.remove_component::<Hauling>(holder);
    let hauls = hauls_mut(world);
    hauls.held.retain(|haul| haul.holder != holder);
    hauls.sweep = true;
    Ok(())
}

/// A delivery's `drop` (redo 8.9's second part, §2.6): as much of the
/// cargo as its blueprint's need still lacks, the other hauls' deliveries
/// counted, taken into the blueprint, and any rest (the need changed on
/// the way) laid where the holder stands, as a laid cargo; the cargo and
/// the delivery let go. Fails, changing nothing, with the blueprint built
/// or gone, or a rest with no `ground` to lay it on.
fn drop_delivery(world: &mut World, delivery: Delivery, cargo: &Item) -> Result<(), &'static str> {
    let Delivery {
        holder,
        blueprint,
        need,
        ..
    } = delivery;
    let Some(point) = blueprint_point(world, blueprint) else {
        return Err("no blueprint");
    };
    let others = world
        .resource::<Hauls>()
        .on_the_way(blueprint, need, Some(holder));
    let short = world
        .get::<Blueprint>(blueprint)
        .map_or(0, |blueprint| blueprint.short(need).saturating_sub(others));
    let used = cargo.count().min(short);
    let rest = match cargo.count() - used {
        0 => None,
        rest => {
            let rest = cargo.clone().with_count(rest);
            ground_of(world, &rest).ok_or("no ground prefab")?;
            let at = centre_of(world, holder).unwrap_or(point);
            Some((rest, at))
        }
    };
    if used > 0
        && let Some(blueprint) = world.get_mut::<Blueprint>(blueprint)
    {
        blueprint.deliver(need, used);
    }
    if let Some((rest, at)) = rest {
        lay(world, &rest, at, holder);
    }
    world.remove_component::<Hauling>(holder);
    let hauls = hauls_mut(world);
    hauls
        .deliveries
        .retain(|delivery| delivery.holder != holder);
    hauls.sweep = true;
    Ok(())
}

/// Lays `holder`'s cargo, if any, where it stands, as a drop from a bag
/// lands, its cell or delivery let go: a behaviour's end before its
/// `drop`, a switch to another, a load and the holder leaving play.
pub(crate) fn lay_cargo(world: &mut World, holder: Entity) {
    if !world.has::<Hauling>(holder) {
        return;
    }
    if let Some(hauls) = world.get_resource_mut::<Hauls>() {
        hauls.held.retain(|haul| haul.holder != holder);
        hauls
            .deliveries
            .retain(|delivery| delivery.holder != holder);
    }
    let Some(Hauling { item }) = world.remove_component::<Hauling>(holder) else {
        return;
    };
    let at = centre_of(world, holder).unwrap_or(Vec2::ZERO);
    if lay(world, &item, at, holder).is_none() {
        log::warn!("Hauling on {holder:?}: its cargo found no `ground` prefab and is gone");
    }
}

fn hauls_mut(world: &mut World) -> &mut Hauls {
    if !world.has_resource::<Hauls>() {
        world.insert_resource(Hauls::default());
    }
    world.resource_mut::<Hauls>()
}

/// The restore hook: every cargo laid at its holder in save order, every
/// reserved cell and delivery let go and the tags swept.
fn restore_hauls(world: &mut World) {
    let hauls = hauls_mut(world);
    hauls.held.clear();
    hauls.deliveries.clear();
    hauls.sweep = true;
    if !world.has_any::<Hauling>() {
        return;
    }
    let order = order_of(world);
    let mut holders: Vec<Entity> = world
        .query::<(Entity, &Hauling)>()
        .map(|(entity, _)| entity)
        .collect();
    holders.sort_by_key(|&entity| order.key(entity));
    for holder in holders {
        lay_cargo(world, holder);
    }
}

/// [`LAY_LEAVING`]: each holder leaving play, a death or any other end the
/// kit's despawn takes, lays its cargo where it stands, in save order,
/// before the despawn takes it with the cargo; nothing with no cargo.
fn lay_leaving(world: &mut World, holders: &mut Vec<Entity>) {
    if !world.has_any::<Hauling>() {
        return;
    }
    holders.clear();
    holders.extend(
        world
            .query::<(Entity, &Hauling)>()
            .map(|(entity, _)| entity)
            .filter(|&entity| leaving(world, entity)),
    );
    if holders.len() > 1 {
        let order = order_of(world);
        holders.sort_by_key(|&entity| order.key(entity));
    }
    for &holder in holders.iter() {
        lay_cargo(world, holder);
    }
}

/// [`HAULING`]'s scratch lists, kept so a step allocates little once warm.
#[derive(Default)]
struct Hauler {
    piles: Vec<Pile>,
    keys: Vec<((bool, u64), Entity)>,
    items: Vec<(Entity, bool)>,
}

impl Hauler {
    /// The hauls of holders gone or no longer carrying let go; each ground
    /// item tagged by whether it lies in a cell that accepts it.
    fn run(&mut self, world: &mut World) {
        let piles = world.has_any::<Stockpile>();
        let carrying = world.has_any::<Hauling>();
        // A haul still counted is checked too: its holder may be gone
        // with the last cargo.
        let sweep = world.get_resource::<Hauls>().is_some_and(|hauls| {
            hauls.sweep || !hauls.held.is_empty() || !hauls.deliveries.is_empty()
        });
        if !piles && !carrying && !sweep {
            return;
        }
        let mut held = std::mem::take(&mut hauls_mut(world).held);
        held.retain(|haul| world.is_alive(haul.holder) && world.has::<Hauling>(haul.holder));
        hauls_mut(world).held = held;
        let mut deliveries = std::mem::take(&mut hauls_mut(world).deliveries);
        deliveries.retain(|delivery| {
            world.is_alive(delivery.holder) && world.has::<Hauling>(delivery.holder)
        });
        hauls_mut(world).deliveries = deliveries;
        self.piles.clear();
        if piles {
            let order = order_of(world);
            self.keys.clear();
            self.keys.extend(
                world
                    .query::<(Entity, &Stockpile)>()
                    .map(|(entity, _)| (order.key(entity), entity)),
            );
            self.keys.sort_unstable_by_key(|&(key, _)| key);
            for &(_, entity) in &self.keys {
                if let Some(pile) = Pile::of(world, entity) {
                    self.piles.push(pile);
                }
            }
        }
        self.items.clear();
        if world.has_any::<GroundItem>() {
            for (entity, ground) in world.query::<(Entity, &GroundItem)>() {
                let stored = centre_of(world, entity).is_some_and(|at| {
                    self.piles.iter().any(|pile| {
                        pile.cell_at(at).is_some()
                            && world
                                .get::<Stockpile>(pile.entity)
                                .is_some_and(|stockpile| stockpile.takes(world, ground.item()))
                    })
                });
                self.items.push((entity, stored));
            }
        }
        let mut any = false;
        for &(entity, stored) in &self.items {
            set_stored(world, entity, stored);
            any |= stored;
        }
        hauls_mut(world).sweep = any;
    }
}

/// Priorities and hauling (redo 8.9's second part, §2.4): registers the
/// `stockpile` component (saved) and its description, the saved `hauling`
/// cargo, the `Hauls` table, a restore hook that lays every cargo at its
/// holder, [`HAULING`] in the intent phase after `smart_objects`, and a
/// react system before the kit's despawn that lays the cargo of each
/// holder leaving play. It does nothing in a World with no stockpile, no
/// cargo and no stored tag to clear.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Plugin, Schedule, World};
/// use tungsten_kit::sim::{HAULING, HaulingPlugin};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// HaulingPlugin.build(&mut schedule, &mut world);
/// assert!(schedule.contains(HAULING));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct HaulingPlugin;

impl Plugin for HaulingPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        ensure_kit_despawn(schedule, world);
        register_rows::<Stockpile>(world, "Stockpile");
        if !world.has_resource::<Hauls>() {
            world.insert_resource(Hauls::default());
        }
        world.register_saved::<Stockpile>(STOCKPILE);
        world.register_saved_with(CARGO, saved_items::<Hauling>());
        world.register_component_with_assets(
            STOCKPILE,
            |def: &Stockpile, world: &World| def.accepts.check(world, "accepts"),
            |def: Stockpile, _: &SpawnContext<'_>| (def,),
        );
        save::on_restore(world, RESTORE_HOOK, restore_hauls);
        describe_stockpile(world);
        let mut hauler = Hauler::default();
        schedule.add(
            Phase::Intent.stage(),
            Phase::Intent.join(
                system(HAULING, move |world: &mut World| hauler.run(world))
                    .after_if_present(SMART_OBJECTS),
            ),
        );
        let mut holders = Vec::new();
        schedule.add(
            Phase::React.stage(),
            Phase::React.join(
                system(LAY_LEAVING, move |world: &mut World| {
                    lay_leaving(world, &mut holders);
                })
                .before_if_present(KIT_DESPAWN),
            ),
        );
    }
}

fn describe_stockpile(world: &mut World) {
    describe(
        world,
        ComponentDescription::new(
            STOCKPILE,
            "A space's cells, each holding one stack of an item it accepts: a ground item lying in one is tagged `hauling.stored`, and a haul's `pick_up` reserves the free one nearest its item.",
        )
        .field(
            FieldDescription::new(
                "accepts",
                FieldType::Filter,
                "the items it takes, by their base's tags; the load checks its tags",
            )
            .default("{}"),
        )
        .field(
            FieldDescription::new(
                "cell",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "a cell's side in pixels, the space's bounding box cut from its least corner, at most 256 a side; a cell whose centre the shape holds counts",
            )
            .default("32.0"),
        )
        .genre(TOP_DOWN)
        .genre(SIM)
        .sample(r#"{ "accepts": { "all": ["item.log"] } }"#)
        .roundtrip(crate::foundation::describe::round_trip::<Stockpile>),
    );
}

#[cfg(test)]
#[path = "../tests/sim_hauling.rs"]
pub(crate) mod tests;
