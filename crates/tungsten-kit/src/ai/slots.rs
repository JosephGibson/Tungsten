//! Slots (8.14's first plan, §2.7): places about an entity that holders
//! reserve. A `surround` on a target is rings of slots about its centre
//! that its attackers take; a `formation` on an anchor is offsets in its
//! frame, +x its heading, that its followers take. [`Slots`] records who
//! holds which, one slot a holder in all; the `steer` system's gather keeps,
//! takes and drops them in the World's order, and a pattern's `surround`
//! and `formation` contributors seek the held slot's point.

use std::f32::consts::TAU;

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::save;
use tungsten_core::{Entity, Inspectable, World};

use super::pattern::CrowdCounts;
use super::smart::leaving;
use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, RPG, SHOOTER, TOP_DOWN,
    describe, describe_shape, round_trip,
};
use crate::foundation::inspect::{point, register_rows};
use crate::foundation::{finite, positive};

/// The `surround` component's scene name.
pub(crate) const SURROUND: &str = "surround";

/// The `formation` component's scene name.
pub(crate) const FORMATION: &str = "formation";

/// A surround ring's shape.
const SURROUND_RING: &str = "surround_ring";

/// The restore hook that drops every slot.
const RESTORE_HOOK: &str = "kit.slots";

/// A surround's most rings.
const MOST_RINGS: usize = 4;

/// A ring's most slots.
const MOST_RING_SLOTS: u16 = 64;

/// A formation's most slots.
const MOST_OFFSETS: usize = 32;

/// The speed past which an anchor's velocity is its heading, px/s.
const MOVING: f32 = 1.0;

/// Two slots whose distances to a holder differ by no more than this, px,
/// tie.
const TIE: f32 = 1.0e-3;

/// One ring of a [`Surround`]: its slots evenly about the target's centre
/// at its radius, the first `turn` degrees from east.
///
/// ```
/// use tungsten_kit::SurroundRing;
///
/// let ring = SurroundRing::new(8, 40.0).turned(22.5);
/// assert_eq!((ring.slots(), ring.radius(), ring.turn()), (8, 40.0, 22.5));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "RingDef", into = "RingDef")]
pub struct SurroundRing {
    slots: u16,
    radius: f32,
    /// Degrees from east to its first slot.
    turn: f32,
}

impl SurroundRing {
    /// `slots` slots at `radius` px, the first due east.
    ///
    /// # Panics
    ///
    /// When `slots` is not 1 to 64 or `radius` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn new(slots: u16, radius: f32) -> Self {
        assert!(
            (1..=MOST_RING_SLOTS).contains(&slots),
            "SurroundRing::new: slots must be 1 to {MOST_RING_SLOTS} (got {slots})"
        );
        assert!(
            radius.is_finite() && radius > 0.0,
            "SurroundRing::new: radius must be finite and > 0 (got {radius})"
        );
        Self {
            slots,
            radius,
            turn: 0.0,
        }
    }

    /// The ring with its first slot `degrees` from east.
    ///
    /// # Panics
    ///
    /// When `degrees` is not finite.
    #[must_use]
    #[track_caller]
    pub fn turned(mut self, degrees: f32) -> Self {
        assert!(
            degrees.is_finite(),
            "SurroundRing::turned: degrees must be finite (got {degrees})"
        );
        self.turn = degrees;
        self
    }

    /// Its slots.
    #[must_use]
    pub fn slots(&self) -> u16 {
        self.slots
    }

    /// Its radius, px.
    #[must_use]
    pub fn radius(&self) -> f32 {
        self.radius
    }

    /// Degrees from east to its first slot.
    #[must_use]
    pub fn turn(&self) -> f32 {
        self.turn
    }

    /// Slot `slot`'s offset from the target's centre.
    fn offset(&self, slot: u16) -> Vec2 {
        let angle = TAU * f32::from(slot) / f32::from(self.slots) + self.turn.to_radians();
        Vec2::new(angle.cos(), angle.sin()) * self.radius
    }
}

/// A surround ring as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RingDef {
    slots: u16,
    #[serde(deserialize_with = "positive")]
    radius: f32,
    #[serde(default, deserialize_with = "finite")]
    turn: f32,
}

impl TryFrom<RingDef> for SurroundRing {
    type Error = String;

    fn try_from(def: RingDef) -> Result<Self, Self::Error> {
        if !(1..=MOST_RING_SLOTS).contains(&def.slots) {
            return Err(format!("slots: {}, 1 to {MOST_RING_SLOTS}", def.slots));
        }
        Ok(Self::new(def.slots, def.radius).turned(def.turn))
    }
}

impl From<SurroundRing> for RingDef {
    fn from(ring: SurroundRing) -> Self {
        Self {
            slots: ring.slots,
            radius: ring.radius,
            turn: ring.turn,
        }
    }
}

/// A target's surround (8.14's first plan): 1 to 4 rings of slots about
/// its centre, each held by one attacker whose pattern's `surround` aims at
/// it; an attacker with no free slot keeps its range.
///
/// Scene name `surround`: `{ "rings": [{ "slots": 8, "radius": 40 }] }`.
/// It is not saved: its slots are held in the unsaved [`Slots`], which a
/// restore drops, and the attackers take theirs again.
///
/// ```
/// use glam::Vec2;
/// use tungsten_kit::{Surround, SurroundRing};
///
/// let surround = Surround::new([SurroundRing::new(4, 40.0), SurroundRing::new(8, 72.0)]);
/// assert_eq!(surround.rings().len(), 2);
/// let east = surround.point(Vec2::ZERO, 0, 0).unwrap();
/// assert!(east.abs_diff_eq(Vec2::new(40.0, 0.0), 1e-4));
/// assert_eq!(surround.point(Vec2::ZERO, 0, 4), None);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "SurroundDef", into = "SurroundDef")]
pub struct Surround {
    rings: Vec<SurroundRing>,
}

impl Surround {
    /// A surround of `rings`.
    ///
    /// # Panics
    ///
    /// When `rings` gives not 1 to 4.
    #[must_use]
    #[track_caller]
    pub fn new(rings: impl IntoIterator<Item = SurroundRing>) -> Self {
        let rings: Vec<SurroundRing> = rings.into_iter().collect();
        assert!(
            (1..=MOST_RINGS).contains(&rings.len()),
            "Surround::new: 1 to {MOST_RINGS} rings (got {})",
            rings.len()
        );
        Self { rings }
    }

    /// Its rings.
    #[must_use]
    pub fn rings(&self) -> &[SurroundRing] {
        &self.rings
    }

    /// Where ring `ring`'s slot `slot` stands about `centre`; `None` past
    /// its rings or that ring's slots.
    #[must_use]
    pub fn point(&self, centre: Vec2, ring: usize, slot: u16) -> Option<Vec2> {
        let ring = self.rings.get(ring)?;
        (slot < ring.slots).then(|| centre + ring.offset(slot))
    }
}

/// The `surround` component as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SurroundDef {
    rings: Vec<SurroundRing>,
}

impl TryFrom<SurroundDef> for Surround {
    type Error = String;

    fn try_from(def: SurroundDef) -> Result<Self, Self::Error> {
        if !(1..=MOST_RINGS).contains(&def.rings.len()) {
            return Err(format!("rings: {}, 1 to {MOST_RINGS}", def.rings.len()));
        }
        Ok(Self { rings: def.rings })
    }
}

impl From<Surround> for SurroundDef {
    fn from(surround: Surround) -> Self {
        Self {
            rings: surround.rings,
        }
    }
}

impl Inspectable for Surround {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let rings: Vec<String> = self
            .rings
            .iter()
            .map(|ring| format!("{} at {:.1}", ring.slots, ring.radius))
            .collect();
        vec![("rings", rings.join(", "))]
    }
}

/// An anchor's formation (8.14's first plan): 1 to 32 offsets in its frame,
/// +x its heading (its velocity past 1 px/s, else its `facing`, else its
/// last heading, east before its first), each held by one follower whose
/// pattern's `formation` aims at it.
///
/// Scene name `formation`: `{ "slots": [[-24, -16], [-24, 16]] }`. It is
/// not saved: its slots are held in the unsaved [`Slots`], which a restore
/// drops, and the followers take theirs again.
///
/// ```
/// use glam::Vec2;
/// use tungsten_kit::Formation;
///
/// let wedge = Formation::new([Vec2::new(-24.0, -16.0), Vec2::new(-24.0, 16.0)]);
/// // Heading +y, the slot behind and to the left stands at +x, -y.
/// assert_eq!(wedge.point(Vec2::ZERO, Vec2::Y, 0), Some(Vec2::new(16.0, -24.0)));
/// assert_eq!(wedge.point(Vec2::ZERO, Vec2::Y, 2), None);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "FormationDef", into = "FormationDef")]
pub struct Formation {
    slots: Vec<Vec2>,
}

impl Formation {
    /// A formation of `slots`, offsets in px, +x ahead.
    ///
    /// # Panics
    ///
    /// When `slots` gives not 1 to 32 or one is not finite.
    #[must_use]
    #[track_caller]
    pub fn new(slots: impl IntoIterator<Item = Vec2>) -> Self {
        let slots: Vec<Vec2> = slots.into_iter().collect();
        assert!(
            (1..=MOST_OFFSETS).contains(&slots.len()),
            "Formation::new: 1 to {MOST_OFFSETS} slots (got {})",
            slots.len()
        );
        assert!(
            slots.iter().all(|slot| slot.is_finite()),
            "Formation::new: each slot must be finite"
        );
        Self { slots }
    }

    /// Its offsets, px, +x ahead.
    #[must_use]
    pub fn slots(&self) -> &[Vec2] {
        &self.slots
    }

    /// Where slot `slot` stands about `centre` with its anchor heading
    /// along `heading`, a unit vector; `None` past its slots.
    #[must_use]
    pub fn point(&self, centre: Vec2, heading: Vec2, slot: usize) -> Option<Vec2> {
        self.slots
            .get(slot)
            .map(|&offset| centre + heading.rotate(offset))
    }
}

/// The `formation` component as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FormationDef {
    slots: Vec<[f32; 2]>,
}

impl TryFrom<FormationDef> for Formation {
    type Error = String;

    fn try_from(def: FormationDef) -> Result<Self, Self::Error> {
        if !(1..=MOST_OFFSETS).contains(&def.slots.len()) {
            return Err(format!("slots: {}, 1 to {MOST_OFFSETS}", def.slots.len()));
        }
        if let Some(i) = def
            .slots
            .iter()
            .position(|slot| !Vec2::from(*slot).is_finite())
        {
            return Err(format!("slots.{i}: not finite"));
        }
        Ok(Self {
            slots: def.slots.into_iter().map(Vec2::from).collect(),
        })
    }
}

impl From<Formation> for FormationDef {
    fn from(formation: Formation) -> Self {
        Self {
            slots: formation.slots.iter().map(Vec2::to_array).collect(),
        }
    }
}

impl Inspectable for Formation {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let slots: Vec<String> = self.slots.iter().map(|&slot| point(slot)).collect();
        vec![("slots", slots.join(", "))]
    }
}

/// What a slot is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotKind {
    /// A [`Surround`]'s ring.
    Surround,
    /// A [`Formation`]'s offsets.
    Formation,
}

/// A held slot (8.14's first plan): its anchor, what it is of, its ring (0
/// in a formation) and index, and its point at its holder's last steer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeldSlot {
    holder: Entity,
    anchor: Entity,
    kind: SlotKind,
    ring: u8,
    slot: u16,
    point: Vec2,
}

impl HeldSlot {
    /// The entity whose surround or formation it is.
    #[must_use]
    pub fn anchor(&self) -> Entity {
        self.anchor
    }

    /// What it is of.
    #[must_use]
    pub fn kind(&self) -> SlotKind {
        self.kind
    }

    /// Its ring, from 0; 0 in a formation.
    #[must_use]
    pub fn ring(&self) -> u8 {
        self.ring
    }

    /// Its index in its ring or formation, from 0.
    #[must_use]
    pub fn slot(&self) -> u16 {
        self.slot
    }

    /// Where it stood at its holder's last steer, in world pixels.
    #[must_use]
    pub fn point(&self) -> Vec2 {
        self.point
    }
}

/// Who holds which slot (8.14's first plan), a World resource
/// [`PatternPlugin`](super::pattern::PatternPlugin) inserts: each holder
/// holds at most one slot in all, and each slot one holder. Not saved: a
/// restore drops every slot, and the holders take theirs again.
///
/// ```
/// use tungsten_kit::Slots;
///
/// let slots = Slots::default();
/// assert!(slots.is_empty());
/// ```
#[derive(Debug, Clone, Default)]
pub struct Slots {
    /// Sorted by holder's index: a holder's found by a search.
    held: Vec<HeldSlot>,
    /// Each formation anchor's last heading.
    headings: Vec<(Entity, Vec2)>,
}

/// What a take reads of the anchor its holder aims at.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Anchor {
    pub(crate) entity: Entity,
    pub(crate) centre: Vec2,
    pub(crate) velocity: Vec2,
    pub(crate) facing: Option<Vec2>,
}

impl Slots {
    /// The slots held.
    #[must_use]
    pub fn len(&self) -> usize {
        self.held.len()
    }

    /// Whether none is held.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// `holder`'s slot.
    #[must_use]
    pub fn of(&self, holder: Entity) -> Option<&HeldSlot> {
        self.find(holder).map(|place| &self.held[place])
    }

    /// `holder`'s place in `held`. A drop runs before each gather's takes,
    /// so a live holder's index is held once at most.
    fn find(&self, holder: Entity) -> Option<usize> {
        self.held
            .binary_search_by_key(&holder.id(), |held| held.holder.id())
            .ok()
            .filter(|&place| self.held[place].holder == holder)
    }

    /// The slots held about `anchor`.
    #[must_use]
    pub fn about(&self, anchor: Entity) -> usize {
        self.held
            .iter()
            .filter(|held| held.anchor == anchor)
            .count()
    }

    /// The drops at a gather's start (§2.7): a holder or anchor dead,
    /// despawning, ending or gone; an anchor without the slot's surround or
    /// formation, or with that slot no longer in it; a holder whose entry,
    /// by `kind_of`, no longer names a contributor of the slot's kind
    /// first. The headings of anchors gone or without a formation go too.
    pub(crate) fn drop_stale(
        &mut self,
        world: &World,
        kind_of: impl Fn(Entity) -> Option<SlotKind>,
    ) {
        self.held.retain(|held| {
            !leaving(world, held.holder)
                && !leaving(world, held.anchor)
                && in_place(world, held)
                && kind_of(held.holder) == Some(held.kind)
        });
        self.headings
            .retain(|&(anchor, _)| !leaving(world, anchor) && world.has::<Formation>(anchor));
    }

    /// Drops `holder`'s slot.
    pub(crate) fn release(&mut self, holder: Entity) {
        if let Some(place) = self.find(holder) {
            self.held.remove(place);
        }
    }

    /// `holder`'s slot of `kind` about `anchor`, from its centre `at`: the
    /// one it holds there, else the free one nearest it, ties to the inner
    /// ring and then the lower index, reserved; that slot's point. A slot
    /// it holds elsewhere is dropped first. `None` when the anchor has no
    /// free slot or nothing of `kind`, or either is leaving (A13's rule),
    /// which holds none.
    pub(crate) fn take(
        &mut self,
        world: &World,
        holder: Entity,
        at: Vec2,
        kind: SlotKind,
        anchor: &Anchor,
    ) -> Option<Vec2> {
        if leaving(world, holder) || leaving(world, anchor.entity) {
            self.release(holder);
            return None;
        }
        let heading = match kind {
            SlotKind::Formation => self.heading(anchor),
            SlotKind::Surround => Vec2::X,
        };
        if let Some(place) = self.find(holder) {
            let held = self.held[place];
            if held.anchor == anchor.entity
                && held.kind == kind
                && let Some(point) = point_of(world, kind, anchor, heading, held.ring, held.slot)
            {
                self.held[place].point = point;
                return Some(point);
            }
            self.held.remove(place);
        }
        // Each ring's held slots, a bit each: four rings of 64 at most.
        let mut taken = [0_u64; MOST_RINGS];
        for held in &self.held {
            if held.anchor == anchor.entity
                && held.kind == kind
                && let Some(bits) = taken.get_mut(usize::from(held.ring))
            {
                *bits |= 1_u64.checked_shl(u32::from(held.slot)).unwrap_or(0);
            }
        }
        // (distance, ring radius, ring, slot, point).
        let mut best: Option<(f32, f32, u8, u16, Vec2)> = None;
        let mut consider = |radius: f32, ring: u8, slot: u16, point: Vec2| {
            let distance = at.distance(point);
            let better = best.is_none_or(|(nearest, inner, ..)| {
                distance < nearest - TIE || (distance <= nearest + TIE && radius < inner)
            });
            if better {
                best = Some((distance, radius, ring, slot, point));
            }
        };
        match kind {
            SlotKind::Surround => {
                let surround = world.get::<Surround>(anchor.entity)?;
                for (r, ring) in surround.rings.iter().enumerate() {
                    for slot in 0..ring.slots {
                        if taken[r] & (1_u64 << slot) == 0 {
                            let point = anchor.centre + ring.offset(slot);
                            consider(ring.radius, r as u8, slot, point);
                        }
                    }
                }
            }
            SlotKind::Formation => {
                let formation = world.get::<Formation>(anchor.entity)?;
                for (slot, &offset) in formation.slots.iter().enumerate() {
                    if taken[0] & (1_u64 << slot) == 0 {
                        let point = anchor.centre + heading.rotate(offset);
                        consider(0.0, 0, slot as u16, point);
                    }
                }
            }
        }
        let (.., ring, slot, point) = best?;
        let place = self
            .held
            .partition_point(|held| held.holder.id() < holder.id());
        self.held.insert(
            place,
            HeldSlot {
                holder,
                anchor: anchor.entity,
                kind,
                ring,
                slot,
                point,
            },
        );
        Some(point)
    }

    /// `anchor`'s heading for its formation: its velocity past 1 px/s,
    /// else its facing, else its last, else east; kept as its last.
    fn heading(&mut self, anchor: &Anchor) -> Vec2 {
        let live = if anchor.velocity.length() > MOVING {
            Some(anchor.velocity.normalize())
        } else {
            anchor
                .facing
                .map(Vec2::normalize_or_zero)
                .filter(|facing| *facing != Vec2::ZERO)
        };
        let kept = self
            .headings
            .iter_mut()
            .find(|(entity, _)| *entity == anchor.entity);
        match (live, kept) {
            (Some(heading), Some((_, last))) => {
                *last = heading;
                heading
            }
            (Some(heading), None) => {
                self.headings.push((anchor.entity, heading));
                heading
            }
            (None, Some((_, last))) => *last,
            (None, None) => Vec2::X,
        }
    }
}

/// Whether `held`'s anchor still holds its slot.
fn in_place(world: &World, held: &HeldSlot) -> bool {
    match held.kind {
        SlotKind::Surround => world
            .get::<Surround>(held.anchor)
            .and_then(|surround| surround.rings.get(usize::from(held.ring)))
            .is_some_and(|ring| held.slot < ring.slots),
        SlotKind::Formation => world
            .get::<Formation>(held.anchor)
            .is_some_and(|formation| usize::from(held.slot) < formation.slots.len()),
    }
}

/// Where ring `ring`'s slot `slot` of `kind` stands about `anchor`.
fn point_of(
    world: &World,
    kind: SlotKind,
    anchor: &Anchor,
    heading: Vec2,
    ring: u8,
    slot: u16,
) -> Option<Vec2> {
    match kind {
        SlotKind::Surround => {
            world
                .get::<Surround>(anchor.entity)?
                .point(anchor.centre, usize::from(ring), slot)
        }
        SlotKind::Formation => {
            world
                .get::<Formation>(anchor.entity)?
                .point(anchor.centre, heading, usize::from(slot))
        }
    }
}

/// `holder`'s slot as its last steer held it (8.14's first plan); `None`
/// without one.
#[must_use]
pub fn slot_of(world: &World, holder: Entity) -> Option<HeldSlot> {
    world.get_resource::<Slots>()?.of(holder).copied()
}

/// Registers the `surround` and `formation` components, their rows and
/// descriptions, [`Slots`] and the restore hook: what
/// [`PatternPlugin`](super::pattern::PatternPlugin) calls.
pub(crate) fn register_slots(world: &mut World) {
    if !world.has_resource::<Slots>() {
        world.insert_resource(Slots::default());
    }
    register_rows::<Surround>(world, "Surround");
    register_rows::<Formation>(world, "Formation");
    describe_slots(world);
    world.register_component::<Surround>(SURROUND);
    world.register_component::<Formation>(FORMATION);
    save::on_restore(world, RESTORE_HOOK, drop_every_slot);
}

/// The restore hook: every slot dropped, and the anchors' last headings.
fn drop_every_slot(world: &mut World) {
    if let Some(slots) = world.get_resource_mut::<Slots>() {
        slots.held.clear();
        slots.headings.clear();
    }
    if let Some(counts) = world.get_resource_mut::<CrowdCounts>() {
        counts.slotted = 0;
    }
}

/// The components' and the ring's descriptions.
fn describe_slots(world: &mut World) {
    describe(
        world,
        ComponentDescription::new(
            SURROUND,
            "A target's rings of slots, each held by one attacker whose pattern's `surround` aims at it; an attacker with no free slot keeps its range.",
        )
        .field(FieldDescription::new(
            "rings",
            FieldType::List(Box::new(FieldType::Shape(SURROUND_RING))),
            "1 to 4",
        ))
        .genre(TOP_DOWN)
        .genre(ARPG)
        .sample(r#"{ "rings": [{ "slots": 8, "radius": 40 }] }"#)
        .roundtrip(round_trip::<Surround>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            SURROUND_RING,
            "One ring of a surround: its slots evenly about the target's centre, the first `turn` degrees from east.",
        )
        .field(FieldDescription::new(
            "slots",
            FieldType::U32 {
                min: Some(1),
                max: Some(u32::from(MOST_RING_SLOTS)),
            },
            "the slots on it",
        ))
        .field(FieldDescription::new(
            "radius",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "px from the target's centre",
        ))
        .field(
            FieldDescription::new(
                "turn",
                FieldType::F32 {
                    min: Bound::Open,
                    max: Bound::Open,
                },
                "degrees from east to its first slot",
            )
            .default("0.0"),
        )
        .sample(r#"{ "slots": 8, "radius": 40 }"#)
        .roundtrip(round_trip::<SurroundRing>),
    );
    describe(
        world,
        ComponentDescription::new(
            FORMATION,
            "An anchor's slots in its frame, +x its heading (its velocity, else its facing, else its last), each held by one follower whose pattern's `formation` aims at it.",
        )
        .field(FieldDescription::new(
            "slots",
            FieldType::List(Box::new(FieldType::Vec2)),
            "1 to 32 offsets, px, +x ahead",
        ))
        .genre(RPG)
        .genre(SHOOTER)
        .sample(r#"{ "slots": [[-24, -16], [-24, 16]] }"#)
        .roundtrip(round_trip::<Formation>),
    );
}

#[cfg(test)]
#[path = "../tests/slots.rs"]
mod tests;
