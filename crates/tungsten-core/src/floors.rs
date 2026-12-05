//! Floors (redo 8.13): storeys on the flat ground plane, opt-in. A floor
//! is a set of physics layers: the World's [`Floors`] table gives each
//! level its own copies of the game's base layers, so a body on floor 1
//! meets floor 1's copies and the layers no level copies, never floor 0's.
//! The step, spatial queries and the grids keep to a floor through their
//! layer filters; no collision code knows a floor.
//!
//! A body's [`Floor`] is saved; its layer bits are derived from it, never
//! saved, as `RigidBody` is not: the floors pass at each step's start, and
//! a restore's before it settles bodies, puts every body's `layers` and
//! `mask` on its floor ([`Floors::bits_on`]). Drawing lifts each floor by
//! the table's storey ([`Floors::lift`]).
//!
//! A World without the table runs as before: no floor is read, no bits
//! move and nothing is registered, so its saves keep their bytes.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::ecs::{Entity, World};
use crate::physics::{PhysicsLayers, RigidBody, SpatialFilter};
use crate::save::{SaveOptions, SaveRegistry};

/// The saved component a body's floor goes under.
const FLOOR: &str = "floor";
/// The saved component a climb goes under.
const CLIMB: &str = "climb";
/// Rows in [`Remap::on`]: one per floor from [`Floors::LOWEST`] to
/// [`Floors::HIGHEST`].
const ROWS: usize = 33;

/// A body's floor (redo 8.13); absent reads as 0. Saved as `floor`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Floor(pub i8);

/// A body crossing a stair or ladder link: held `left` seconds, then put
/// at `to` on `floor`. Saved as `climb`; the kit runs it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climb {
    /// Where the body stands once it has crossed: the far place's point.
    pub to: Vec2,
    /// The floor it crosses to.
    pub floor: i8,
    /// Seconds left before it crosses.
    pub left: f32,
}

/// What hides above the focus's floor (redo 8.13).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Above {
    /// Every floor above the focus's is hidden whole.
    #[default]
    Hide,
    /// Floors above the focus's are cut away only over a cutaway place
    /// that holds the focus.
    Cut,
}

/// The World's floors (redo 8.13): each level's copy of every base layer,
/// the storey and what hides above the focus. Floor 0 is the base itself;
/// a level is any other floor from [`Self::LOWEST`] to [`Self::HIGHEST`].
/// So (levels + 1) × base layers, beside the game's own uncopied layers,
/// fit the 32.
///
/// A room's `floors` builds it, or a game's code, and [`insert_floors`]
/// makes it the World's.
#[derive(Clone, Debug, PartialEq)]
pub struct Floors {
    storey: f32,
    above: Above,
    base: Vec<String>,
    /// Each level, lowest first, with its copies' names in base order.
    levels: Vec<(i8, Vec<String>)>,
    remap: Remap,
}

/// The bit mapping a table gives: each moved bit's slot, a base name's
/// index, and each floor's layer per slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Remap {
    /// The base and copy bits: the bits a remap moves.
    moved: u32,
    /// Each moved bit's slot.
    slot_of: [u8; 32],
    /// Each floor's layer per slot, [`Floors::LOWEST`] first; a floor the
    /// table lacks holds the base's.
    on: [[u8; 32]; ROWS],
}

impl Remap {
    /// `bits` with every base and copy bit put on `floor`'s copy of its
    /// slot; other bits kept.
    #[inline]
    pub(crate) fn bits_on(&self, bits: u32, floor: i8) -> u32 {
        let moved = bits & self.moved;
        let mut out = bits & !self.moved;
        if moved == 0 {
            return out;
        }
        let row = &self.on[row(floor)];
        let mut rest = moved;
        while rest != 0 {
            let bit = rest.trailing_zeros() as usize;
            rest &= rest - 1;
            out |= 1 << row[usize::from(self.slot_of[bit])];
        }
        out
    }

    /// `body`'s layers and mask put on `floor`, written only where they
    /// change.
    fn put(&self, body: &mut RigidBody, floor: i8) {
        let layers = self.bits_on(body.layers, floor);
        let mask = self.bits_on(body.mask, floor);
        if layers != body.layers {
            body.layers = layers;
        }
        if mask != body.mask {
            body.mask = mask;
        }
    }
}

/// `floor`'s row in [`Remap::on`]; a floor past the range reads as 0's,
/// as any floor the table lacks does.
fn row(floor: i8) -> usize {
    let floor = if (Floors::LOWEST..=Floors::HIGHEST).contains(&floor) {
        floor
    } else {
        0
    };
    (i32::from(floor) - i32::from(Floors::LOWEST)) as usize
}

/// Why a floors table is refused: each error names its level, 0 for the
/// base, and its layer name.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum FloorsError {
    /// The storey is negative or not finite.
    #[error("`storey` must be finite and at least 0 (got {0})")]
    Storey(f32),
    /// A level is floor 0, which the base layers are.
    #[error("a level is nonzero: floor 0 is the base layers")]
    ZeroLevel,
    /// A level is named twice.
    #[error("floor {0} is given twice")]
    Repeated(i8),
    /// A level lies past [`Floors::LOWEST`] or [`Floors::HIGHEST`].
    #[error("floor {0} is out of range: levels are -16 to 16")]
    OutOfRange(i8),
    /// A level copies a different number of layers than the base names.
    #[error("floor {floor} copies {copies} layers where the base names {base}")]
    Unequal {
        /// The level.
        floor: i8,
        /// The layers it copies.
        copies: usize,
        /// The base's layers.
        base: usize,
    },
    /// The base leaves out layer 0, the layer of default bodies, bodiless
    /// colliders and tiles.
    #[error("the base must hold layer 0{}", .0.as_ref().map(|name| format!(", `{name}`")).unwrap_or_default())]
    NoWorldLayer(Option<String>),
    /// A name the game's physics layers lack.
    #[error("floor {floor}: unknown physics layer `{name}`")]
    Unknown {
        /// The level, 0 for the base.
        floor: i8,
        /// The name.
        name: String,
    },
    /// A name whose layer the base or another copy already holds.
    #[error("floor {floor}: `{name}` is layer {layer}, which `{other}` already holds")]
    Shared {
        /// The level, 0 for the base.
        floor: i8,
        /// The name.
        name: String,
        /// Its layer.
        layer: u32,
        /// The name that holds it first.
        other: String,
    },
    /// A table whose base differs from the World's.
    #[error(
        "the base layers differ from the World's table: the base never changes under a live World"
    )]
    BaseChanged,
}

impl Floors {
    /// The lowest level a table takes.
    pub const LOWEST: i8 = -16;
    /// The highest level a table takes.
    pub const HIGHEST: i8 = 16;

    /// A table: `base` names the game's layers that every level copies, in
    /// order, and `levels` each level with its copies' names, one per base
    /// name. Each name is one of `layers`'.
    ///
    /// # Errors
    ///
    /// [`FloorsError`]: a storey below 0, a level that is 0, repeated or
    /// past −16..=16, a level whose copies are more or fewer than the base,
    /// a base without layer 0's name, an unknown name, or two names on one
    /// layer.
    pub fn new(
        storey: f32,
        above: Above,
        base: &[&str],
        levels: &[(i8, &[&str])],
        layers: &PhysicsLayers,
    ) -> Result<Self, FloorsError> {
        if !storey.is_finite() || storey < 0.0 {
            return Err(FloorsError::Storey(storey));
        }
        let mut held: Vec<(u32, &str)> = Vec::with_capacity(base.len() * (levels.len() + 1));
        let mut base_layers = Vec::with_capacity(base.len());
        for &name in base {
            base_layers.push(claim(layers, &mut held, 0, name)?);
        }
        if !base_layers.contains(&0) {
            let world = layers
                .iter()
                .find(|&(_, layer)| layer == 0)
                .map(|(name, _)| name.to_owned());
            return Err(FloorsError::NoWorldLayer(world));
        }
        let mut sorted: Vec<(i8, Vec<String>, Vec<u8>)> = Vec::with_capacity(levels.len());
        for &(floor, copies) in levels {
            if floor == 0 {
                return Err(FloorsError::ZeroLevel);
            }
            if !(Self::LOWEST..=Self::HIGHEST).contains(&floor) {
                return Err(FloorsError::OutOfRange(floor));
            }
            if sorted.iter().any(|(known, _, _)| *known == floor) {
                return Err(FloorsError::Repeated(floor));
            }
            if copies.len() != base.len() {
                return Err(FloorsError::Unequal {
                    floor,
                    copies: copies.len(),
                    base: base.len(),
                });
            }
            let mut copy_layers = Vec::with_capacity(copies.len());
            for &name in copies {
                copy_layers.push(claim(layers, &mut held, floor, name)?);
            }
            sorted.push((
                floor,
                copies.iter().map(|&name| name.to_owned()).collect(),
                copy_layers,
            ));
        }
        sorted.sort_by_key(|&(floor, _, _)| floor);

        let mut remap = Remap {
            moved: 0,
            slot_of: [0; 32],
            on: [[0; 32]; ROWS],
        };
        for (slot, &layer) in base_layers.iter().enumerate() {
            remap.moved |= 1 << layer;
            remap.slot_of[usize::from(layer)] = slot as u8;
            for floor_row in &mut remap.on {
                floor_row[slot] = layer;
            }
        }
        for (floor, _, copy_layers) in &sorted {
            for (slot, &layer) in copy_layers.iter().enumerate() {
                remap.moved |= 1 << layer;
                remap.slot_of[usize::from(layer)] = slot as u8;
                remap.on[row(*floor)][slot] = layer;
            }
        }
        Ok(Self {
            storey,
            above,
            base: base.iter().map(|&name| name.to_owned()).collect(),
            levels: sorted
                .into_iter()
                .map(|(floor, names, _)| (floor, names))
                .collect(),
            remap,
        })
    }

    /// How far one floor draws above the one below it, in view pixels up
    /// the screen.
    #[must_use]
    pub fn storey(&self) -> f32 {
        self.storey
    }

    /// What hides above the focus's floor.
    #[must_use]
    pub fn above(&self) -> Above {
        self.above
    }

    /// The base layers' names, in order.
    #[must_use]
    pub fn base(&self) -> &[String] {
        &self.base
    }

    /// The levels, lowest first; floor 0, the base, is not among them.
    pub fn levels(&self) -> impl Iterator<Item = i8> + '_ {
        self.levels.iter().map(|&(floor, _)| floor)
    }

    /// `floor`'s layer names in base order: the base's for 0, a level's
    /// copies, `None` for a floor the table lacks.
    #[must_use]
    pub fn copies(&self, floor: i8) -> Option<&[String]> {
        if floor == 0 {
            return Some(&self.base);
        }
        self.levels
            .iter()
            .find(|&&(level, _)| level == floor)
            .map(|(_, names)| names.as_slice())
    }

    /// Whether `floor` is 0 or one of the levels.
    #[must_use]
    pub fn has(&self, floor: i8) -> bool {
        floor == 0 || self.levels.iter().any(|&(level, _)| level == floor)
    }

    /// The lowest floor: the lowest level, or 0 when every level is above.
    #[must_use]
    pub fn lowest(&self) -> i8 {
        self.levels.first().map_or(0, |&(floor, _)| floor.min(0))
    }

    /// The highest floor: the highest level, or 0 when every level is
    /// below.
    #[must_use]
    pub fn highest(&self) -> i8 {
        self.levels.last().map_or(0, |&(floor, _)| floor.max(0))
    }

    /// `bits` put on `floor`: every copy bit of any level goes back to its
    /// base bit, then every base bit to `floor`'s copy (floor 0's is the
    /// base itself). Other bits stay, so a layer no level copies is shared
    /// by every floor. Stateless and idempotent, and 0 stays 0. A floor
    /// the table lacks reads as 0's.
    #[must_use]
    pub fn bits_on(&self, bits: u32, floor: i8) -> u32 {
        self.remap.bits_on(bits, floor)
    }

    /// How far `floor` draws above the ground plane: `floor` × the storey,
    /// in view pixels up the screen.
    #[must_use]
    pub fn lift(&self, floor: i8) -> f32 {
        f32::from(floor) * self.storey
    }

    /// `filter`, its mask and skipped layers put on `floor`
    /// ([`bits_on`](Self::bits_on)): every layer's filter sees `floor`'s
    /// copies and the shared layers alone.
    #[must_use]
    pub fn narrow(&self, filter: SpatialFilter, floor: i8) -> SpatialFilter {
        filter
            .with_mask(self.bits_on(filter.mask(), floor))
            .without_layers(self.bits_on(filter.without(), floor))
    }

    /// The layers and mask of a collider without a body on `floor`: layer
    /// 0 meeting every layer, put on `floor`.
    pub(crate) fn bodiless(&self, floor: i8) -> (u32, u32) {
        (
            self.bits_on(RigidBody::DEFAULT_LAYERS, floor),
            self.bits_on(RigidBody::ALL_LAYERS, floor),
        )
    }

    /// The bit mapping, copied out so a pass can hold it beside a query.
    pub(crate) fn remap(&self) -> Remap {
        self.remap
    }

    /// Whether `other` names the same base on the same layers.
    fn same_base(&self, other: &Self) -> bool {
        let slots = self.base.len();
        self.base == other.base && self.remap.on[row(0)][..slots] == other.remap.on[row(0)][..slots]
    }
}

/// `name`'s layer, claimed for `floor`: an unknown name, or a layer the
/// base or an earlier copy holds, is the error.
fn claim<'a>(
    layers: &PhysicsLayers,
    held: &mut Vec<(u32, &'a str)>,
    floor: i8,
    name: &'a str,
) -> Result<u8, FloorsError> {
    let layer = layers.layer(name).ok_or_else(|| FloorsError::Unknown {
        floor,
        name: name.to_owned(),
    })?;
    if let Some(&(_, other)) = held.iter().find(|&&(known, _)| known == layer) {
        return Err(FloorsError::Shared {
            floor,
            name: name.to_owned(),
            layer,
            other: other.to_owned(),
        });
    }
    held.push((layer, name));
    Ok(layer as u8)
}

/// `entity`'s floor: its [`Floor`], else 0.
#[must_use]
pub fn floor_of(world: &World, entity: Entity) -> i8 {
    world.get::<Floor>(entity).map_or(0, |floor| floor.0)
}

/// `filter` narrowed to `entity`'s floor ([`Floors::narrow`]); `filter`
/// itself in a World without [`Floors`].
#[must_use]
pub fn floor_filter(world: &World, entity: Entity, filter: SpatialFilter) -> SpatialFilter {
    match world.get_resource::<Floors>() {
        Some(floors) => floors.narrow(filter, floor_of(world, entity)),
        None => filter,
    }
}

/// Puts `entity` on `floor`: writes its [`Floor`], inserted the first time
/// and kept, at 0 too, and puts its body's layers and mask on the floor at
/// once under the World's [`Floors`]. A dead entity is left alone.
pub fn set_floor(world: &mut World, entity: Entity, floor: i8) {
    if let Some(held) = world.get_mut::<Floor>(entity) {
        held.0 = floor;
    } else if world.is_alive(entity) {
        world.insert(entity, Floor(floor));
    } else {
        return;
    }
    let Some(remap) = world.get_resource::<Floors>().map(Floors::remap) else {
        return;
    };
    if let Some(body) = world.get_mut::<RigidBody>(entity) {
        remap.put(body, floor);
    }
}

/// Makes `table` the World's [`Floors`] and saves [`Floor`] as `floor` and
/// [`Climb`] as `climb` (idempotent); returns whether the World holds
/// `table` after it. A name the game's own saved component holds stays
/// the game's, in a warning, and floors leave that one unsaved.
///
/// Every body goes on its floor's layers at once. Over a different table,
/// each body's bits first go back to floor 0 through the old table, so a
/// level whose copies moved takes its bodies along; a body on a level the
/// new table lacks goes to floor 0, in one warning. A table whose base
/// names or layers differ from the World's is refused with a warning and
/// the old one kept: the base never changes under a live World.
pub fn insert_floors(world: &mut World, table: Floors) -> bool {
    if let Some(old) = world.get_resource::<Floors>() {
        if *old == table {
            return true;
        }
        if !old.same_base(&table) {
            log::warn!(
                "floors: {}; the World keeps its table",
                FloorsError::BaseChanged
            );
            return false;
        }
        let old = old.remap();
        for body in world.query_mut::<&mut RigidBody>() {
            old.put(body, 0);
        }
    }
    let mut dropped = 0_usize;
    for floor in world.query_mut::<&mut Floor>() {
        if !table.has(floor.0) {
            floor.0 = 0;
            dropped += 1;
        }
    }
    if dropped > 0 {
        log::warn!("floors: {dropped} bodies on a level the table lacks went to floor 0");
    }
    world.insert_resource(table);
    register_saved(world);
    if !saves_floors(world) {
        log::warn!(
            "floors: the game saves its own `{FLOOR}` or `{CLIMB}` component, so bodies' floors or climbs are not saved"
        );
    }
    floors_pass(world);
    true
}

/// The floors pass: every `RigidBody`'s layers and mask put on its floor
/// under the World's [`Floors`], written only where they change. The step
/// runs it first and a restore before it settles bodies, so a `Floor` that
/// code inserted takes effect before the step's pairs. Nothing without a
/// table.
pub(crate) fn floors_pass(world: &mut World) {
    let Some(remap) = world.get_resource::<Floors>().map(Floors::remap) else {
        return;
    };
    for (body, floor) in world.query_mut::<(&mut RigidBody, Option<&Floor>)>() {
        remap.put(body, floor.map_or(0, |floor| floor.0));
    }
}

/// A restore's floors, before it settles bodies: each of `placed` on a
/// level the World's table lacks goes to floor 0, a line each in
/// `dropped`, as [`insert_floors`] moves them; then the floors pass. Nothing
/// without a table.
pub(crate) fn restore_pass(world: &mut World, placed: &[Entity], dropped: &mut Vec<String>) {
    let Some(floors) = world.get_resource::<Floors>() else {
        return;
    };
    let lacking: Vec<(Entity, i8)> = placed
        .iter()
        .filter_map(|&entity| {
            let floor = world.get::<Floor>(entity)?.0;
            (!floors.has(floor)).then_some((entity, floor))
        })
        .collect();
    for (entity, floor) in lacking {
        if let Some(held) = world.get_mut::<Floor>(entity) {
            held.0 = 0;
        }
        let id = world
            .get::<crate::save::Saved>(entity)
            .map_or(0, |saved| saved.id().0);
        dropped.push(format!(
            "body of save ID {id}: floor {floor} is not in the World's floors table, so floor 0"
        ));
    }
    floors_pass(world);
}

/// Saves [`Floor`] as `floor` and [`Climb`] as `climb` in `world`, as
/// [`register_saved_in`] does.
pub(crate) fn register_saved(world: &mut World) {
    if !world.has_resource::<SaveRegistry>() {
        world.insert_resource(SaveRegistry::new());
    }
    register_saved_in(world.resource_mut::<SaveRegistry>());
}

/// Saves [`Floor`] as `floor` and [`Climb`] as `climb` in `registry`, each
/// only while its name is free: a game whose own component holds the
/// name keeps it, and floors leave that one unsaved.
pub(crate) fn register_saved_in(registry: &mut SaveRegistry) {
    if free::<Floor>(registry, FLOOR) {
        registry.register(FLOOR, SaveOptions::<Floor>::new());
    }
    if free::<Climb>(registry, CLIMB) {
        registry.register(CLIMB, SaveOptions::<Climb>::form::<SavedClimb>());
    }
}

/// Whether `T` is unsaved and `name` names no saved component.
fn free<T: 'static>(registry: &SaveRegistry, name: &str) -> bool {
    registry.component_name::<T>().is_none() && registry.component_version(name).is_none()
}

/// Whether `world` saves [`Floor`] as `floor` and [`Climb`] as `climb`.
fn saves_floors(world: &World) -> bool {
    world
        .get_resource::<SaveRegistry>()
        .is_some_and(|registry| {
            registry.component_name::<Floor>() == Some(FLOOR)
                && registry.component_name::<Climb>() == Some(CLIMB)
        })
}

/// Whether a save's component versions name `floor` or `climb`.
pub(crate) fn names_floors<'a>(mut names: impl Iterator<Item = &'a String>) -> bool {
    names.any(|name| name == FLOOR || name == CLIMB)
}

/// [`Climb`] in a save.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedClimb {
    to: [f32; 2],
    floor: i8,
    left: f32,
}

impl From<&Climb> for SavedClimb {
    fn from(climb: &Climb) -> Self {
        Self {
            to: climb.to.to_array(),
            floor: climb.floor,
            left: climb.left,
        }
    }
}

impl From<SavedClimb> for Climb {
    fn from(saved: SavedClimb) -> Self {
        Self {
            to: Vec2::from_array(saved.to),
            floor: saved.floor,
            left: saved.left,
        }
    }
}

#[cfg(test)]
#[path = "tests/floors.rs"]
mod tests;
