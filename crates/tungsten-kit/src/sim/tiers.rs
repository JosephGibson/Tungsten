//! Near and far tiers (redo 8.9's second part, §2.11): a character with a
//! [`Tier`] drops the parts its near prefab names while the view's band
//! ([`AiDetail`](crate::AiDetail)) holds it far, its body's by type, and
//! walks bodiless; near again, the prefab's parts return where it stands.
//! Swaps follow the neighbour index's bands after its build, at most 32
//! each way a step: promotions nearest the view first, demotions farthest
//! first, the rest waiting for the next step.

use serde::{Deserialize, Serialize};
use tungsten_core::physics::{Collider, Position, PrevPosition, RigidBody, Spin, Velocity};
use tungsten_core::{
    CommandBuffer, ComponentRegistry, Entity, Inspectable, MissingAsset, Plugin, PrefabData,
    PrefabRegistry, Schedule, SpawnContext, Transform, World, system,
};

use crate::ai::detail::AiBand;
use crate::ai::neighbours::{NEIGHBOURS, Neighbours, ensure_crowd, outside};
use crate::ai::perception::{PERCEIVE, Perception};
use crate::foundation::describe::{
    ComponentDescription, FieldDescription, FieldType, RPG, SIM, describe, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::order_of;
use crate::motion::area::unshaken_view;
use crate::motion::drive::centre_of;
use crate::motion::top_down::TopDownMover;
use crate::overlap::interact::Interactor;

/// [`TiersPlugin`]'s system, in the tick phase after the neighbour index's
/// build and before perception.
pub const TIERS: &str = "tiers";

/// The scene component's name, and its save's.
const TIER: &str = "tier";

/// The most swaps each way a step.
const SWAPS: usize = 32;

/// The parts a near prefab may name: a body, a sensor and an interactor.
const BODY: &str = "rigid_body";
const SENSOR: &str = "perception";
const INTERACTOR: &str = "interactor";
const PARTS: [&str; 3] = [BODY, SENSOR, INTERACTOR];

/// A character's near and far tiers (redo 8.9's second part, §2.11): while
/// the neighbour index bands it far it holds none of the parts its `near`
/// prefab names, a body's `RigidBody`, `Collider` and `Spin`, its
/// `Perception` and its `Interactor`, and keeps its `Position`,
/// `PrevPosition`, `Velocity` and sprite; near again, the prefab's parts
/// return where it stands. Only a holder of a `top_down_mover` goes far:
/// it walks bodiless and the index bands it while far, and one that
/// leaves the index comes back near. It counts as near while it holds the
/// first part its prefab names (its body, else its sensor, else its
/// interactor), so a part a game takes off itself stays off. Saved as
/// `tier`; a game opts in by inserting [`AiDetail`](crate::AiDetail),
/// without which every band is near. Under a
/// [`Floors`](tungsten_core::Floors) table a far character keeps its
/// `Floor`, and near again its body returns on it, the floors pass putting
/// its layers there before the next step's pairs (redo 8.13).
///
/// ```
/// use tungsten_kit::sim::Tier;
///
/// assert_eq!(Tier::new("villager_near").near(), "villager_near");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tier {
    near: String,
}

impl Tier {
    /// The tiers whose near parts prefab `near` holds.
    #[must_use]
    pub fn new(near: impl Into<String>) -> Self {
        Self { near: near.into() }
    }

    /// The near parts' prefab, by ID.
    #[must_use]
    pub fn near(&self) -> &str {
        &self.near
    }
}

impl Inspectable for Tier {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        vec![("near", self.near.clone())]
    }
}

/// The parts a near prefab names, as bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Parts(u8);

impl Parts {
    pub(crate) const BODY: u8 = 1;
    pub(crate) const SENSOR: u8 = 1 << 1;
    pub(crate) const INTERACTOR: u8 = 1 << 2;

    /// The parts `near`'s components name; any other name is left out.
    pub(crate) fn of(near: &PrefabData) -> Self {
        Self(near.components.keys().fold(0, |bits, name| {
            bits | match name.as_str() {
                BODY => Self::BODY,
                SENSOR => Self::SENSOR,
                INTERACTOR => Self::INTERACTOR,
                _ => 0,
            }
        }))
    }

    fn has(self, part: u8) -> bool {
        self.0 & part != 0
    }

    /// Whether `entity` holds its near parts now, by the first of them, as
    /// a swap takes them all; `None` for a prefab that names none.
    fn held(self, world: &World, entity: Entity) -> Option<bool> {
        if self.has(Self::BODY) {
            Some(world.has::<RigidBody>(entity))
        } else if self.has(Self::SENSOR) {
            Some(world.has::<Perception>(entity))
        } else if self.has(Self::INTERACTOR) {
            Some(world.has::<Interactor>(entity))
        } else {
            None
        }
    }
}

/// Queues `entity`'s near parts off, by type: a body's `RigidBody`,
/// `Collider` and `Spin`, its `Perception`, its `Interactor`, as `parts`
/// names them. Its `Position`, `PrevPosition` and `Velocity` stay.
pub(crate) fn queue_far(commands: &mut CommandBuffer, entity: Entity, parts: Parts) {
    if parts.has(Parts::BODY) {
        commands.remove_component::<RigidBody>(entity);
        commands.remove_component::<Collider>(entity);
        commands.remove_component::<Spin>(entity);
    }
    if parts.has(Parts::SENSOR) {
        commands.remove_component::<Perception>(entity);
    }
    if parts.has(Parts::INTERACTOR) {
        commands.remove_component::<Interactor>(entity);
    }
}

/// Queues `near`'s parts on `entity`, built where it stands through the
/// registered builds, then its own `Position`, `PrevPosition` and
/// `Velocity` after them, so its body appears where it stands and moves on
/// as it moved, and a rolling body turned as its sprite was left. Nothing
/// is queued when a part fails to build.
pub(crate) fn queue_near(
    world: &World,
    commands: &mut CommandBuffer,
    entity: Entity,
    near: &PrefabData,
) -> Result<(), String> {
    let registry = world
        .get_resource::<ComponentRegistry>()
        .ok_or_else(|| "no component registry".to_owned())?;
    let position = world.get::<Position>(entity).copied();
    let mut transform = world.get::<Transform>(entity).copied().unwrap_or_default();
    if let Some(position) = position {
        transform.position = position.0;
    }
    // The near prefab's sprite, whose boxes its parts may name (redo 8.3).
    let mut at = SpawnContext::new(world, transform);
    if let Some(sprite) = &near.sprite {
        at = at.with_sprite(&sprite.asset_id);
    }
    let mut prepared = Vec::with_capacity(PARTS.len());
    let mut body = false;
    for (name, value) in &near.components {
        body |= name == BODY;
        if PARTS.contains(&name.as_str()) {
            prepared.push(
                registry
                    .prepare(name, value, &at)
                    .map_err(|err| err.to_string())?,
            );
        }
    }
    for part in prepared {
        part.insert_live(commands, entity);
    }
    if let Some(position) = position {
        commands.insert(entity, position);
    }
    if let Some(prev) = world.get::<PrevPosition>(entity).copied() {
        commands.insert(entity, prev);
    }
    if let Some(velocity) = world.get::<Velocity>(entity).copied() {
        commands.insert(entity, velocity);
    }
    if body {
        commands.call(entity, keep_turn);
    }
    Ok(())
}

/// Turns a promoted body's `Spin` to where its sprite was left turned:
/// its prefab's comes at rest, unturned.
fn keep_turn(world: &mut World, entity: Entity) {
    let Some(turn) = world
        .get::<Transform>(entity)
        .map(|transform| transform.rotation)
    else {
        return;
    };
    if let Some(spin) = world.get_mut::<Spin>(entity) {
        spin.angle = turn;
        spin.prev_angle = turn;
    }
}

/// One swap a step may run: how far outside the view its holder stands,
/// its order key, the holder and its near parts.
type Swap = (f32, (bool, u64), Entity, Parts);

/// [`TIERS`]'s state: the tier holders whose band changed and whose swap
/// has not run, by index; the near prefabs it warned of as missing; and
/// the step's swaps and commands, storage reused.
#[derive(Default)]
struct Swapper {
    pending: Vec<Entity>,
    warned: Vec<String>,
    changed: Vec<Entity>,
    promotions: Vec<Swap>,
    demotions: Vec<Swap>,
    commands: CommandBuffer,
}

impl Swapper {
    /// The step's swaps: each tier holder the index's last build banded
    /// anew joins the waiting ones; each whose band its parts disagree
    /// with swaps, at most [`SWAPS`] each way, promotions nearest the view
    /// first and demotions farthest, in save order at a tie; the rest wait,
    /// as do those whose near prefab is missing, warned of once a prefab.
    /// Applied at once, before the step's perception and movement.
    fn run(&mut self, world: &mut World) {
        if !world.has_any::<Tier>() {
            self.pending.clear();
            return;
        }
        let Some(index) = world
            .get_resource::<Neighbours>()
            .filter(|index| index.built())
        else {
            return;
        };
        self.changed.clear();
        index.band_changes(|entity, _| {
            if world.has::<Tier>(entity) {
                self.changed.push(entity);
            }
        });
        if !self.changed.is_empty() {
            self.pending.append(&mut self.changed);
            self.pending.sort_unstable_by_key(|entity| entity.id());
            self.pending.dedup();
        }
        if self.pending.is_empty() {
            return;
        }
        let view = unshaken_view(world);
        let order = order_of(world);
        let prefabs = world.get_resource::<PrefabRegistry>();
        self.promotions.clear();
        self.demotions.clear();
        let (promotions, demotions) = (&mut self.promotions, &mut self.demotions);
        let warned = &mut self.warned;
        self.pending.retain(|&entity| {
            let Some(tier) = world.get::<Tier>(entity) else {
                return false;
            };
            let Some(near) = prefabs.and_then(|prefabs| prefabs.get(&tier.near)) else {
                if !warned.contains(&tier.near) {
                    log::warn!(
                        "tier: the near prefab `{}` is not registered; its holders wait",
                        tier.near
                    );
                    warned.push(tier.near.clone());
                }
                return true;
            };
            let parts = Parts::of(near);
            let Some(held) = parts.held(world, entity) else {
                return false;
            };
            // A non-member reads near: one that left the index comes back.
            let near_band = index.band_of(entity) == AiBand::Near;
            if near_band == held || (!near_band && !world.has::<TopDownMover>(entity)) {
                return false;
            }
            let distance = match (view, centre_of(world, entity)) {
                (Some(view), Some(centre)) => outside(centre, view),
                _ => 0.0,
            };
            let swap = (distance, order.key(entity), entity, parts);
            if near_band {
                promotions.push(swap);
            } else {
                demotions.push(swap);
            }
            true
        });
        let by_key = |a: &Swap, b: &Swap| a.1.cmp(&b.1);
        self.promotions
            .sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then_with(|| by_key(a, b)));
        self.demotions
            .sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then_with(|| by_key(a, b)));
        self.promotions.truncate(SWAPS);
        self.demotions.truncate(SWAPS);
        for &(_, _, entity, parts) in &self.demotions {
            queue_far(&mut self.commands, entity, parts);
        }
        for &(_, _, entity, _) in &self.promotions {
            let near = world
                .get::<Tier>(entity)
                .and_then(|tier| prefabs.and_then(|prefabs| prefabs.get(&tier.near)));
            if let Some(near) = near
                && let Err(err) = queue_near(world, &mut self.commands, entity, near)
            {
                log::warn!("tier: {entity:?}'s near parts: {err}; it stays far");
            }
        }
        // Each swap ran or warned: it waits no more.
        self.changed.extend(
            self.promotions
                .iter()
                .chain(&self.demotions)
                .map(|&(_, _, entity, _)| entity),
        );
        self.changed.sort_unstable_by_key(|entity| entity.id());
        let ran = &self.changed;
        self.pending.retain(|entity| {
            !matches!(
                ran.binary_search_by_key(&entity.id(), |ran| ran.id()),
                Ok(at) if ran[at] == *entity
            )
        });
        self.changed.clear();
        if !self.commands.is_empty() {
            world.flush_reusing(&mut self.commands);
        }
    }
}

/// What prefab `id` and the bases it extends name: the first component a
/// near prefab may not hold, and whether they name a part.
fn scan_near(world: &World, id: &str) -> (Option<String>, bool) {
    let Some(prefabs) = world.get_resource::<PrefabRegistry>() else {
        return (None, false);
    };
    let (mut at, mut part) = (prefabs.get(id), false);
    for _ in 0..16 {
        let Some(data) = at else {
            break;
        };
        for name in data.components.keys() {
            if !PARTS.contains(&name.as_str()) {
                return (Some(name.clone()), part);
            }
            part = true;
        }
        at = data.extends.as_deref().and_then(|base| prefabs.get(base));
    }
    (None, part)
}

/// The load's check of a tier: its near prefab there, naming a
/// `rigid_body`, a `perception` or an `interactor` and no other
/// component, its bases' included.
fn check_tier(tier: &Tier, world: &World) -> Result<(), MissingAsset> {
    world.check_prefab_id("near", &tier.near)?;
    match scan_near(world, &tier.near) {
        (Some(name), _) => Err(MissingAsset::new(
            "near",
            "near prefab with only `rigid_body`, `perception` and `interactor`",
            format!("{} (names `{name}`)", tier.near),
        )),
        (None, false) => Err(MissingAsset::new(
            "near",
            "near prefab with a `rigid_body`, `perception` or `interactor`",
            format!("{} (names none)", tier.near),
        )),
        (None, true) => Ok(()),
    }
}

/// Near and far tiers (redo 8.9's second part, §2.11): registers the `tier`
/// component (saved) and its description, the neighbour index when missing
/// (as the AI plugins do), and [`TIERS`] in the tick phase after the
/// index's build and before perception. Each step it
/// swaps the tiers whose band the index changed, at most 32 each way: a
/// far one's near parts off by type, a near one's back from its prefab
/// where it stands. It does nothing in a World with no tier, and without
/// [`AiDetail`](crate::AiDetail) every band is near.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Plugin, Schedule, World};
/// use tungsten_kit::sim::{TIERS, TiersPlugin};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// TiersPlugin.build(&mut schedule, &mut world);
/// assert!(schedule.contains(TIERS));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct TiersPlugin;

impl Plugin for TiersPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        ensure_crowd(schedule, world);
        register_rows::<Tier>(world, "Tier");
        world.register_saved::<Tier>(TIER);
        world.register_component_with_assets(
            TIER,
            check_tier,
            |def: Tier, _: &SpawnContext<'_>| (def,),
        );
        describe_tier(world);
        let mut swapper = Swapper::default();
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(TIERS, move |world: &mut World| swapper.run(world)))
                .after_if_present(NEIGHBOURS)
                .before_if_present(PERCEIVE),
        );
    }
}

fn describe_tier(world: &mut World) {
    describe(
        world,
        ComponentDescription::new(
            TIER,
            "A character's near and far tiers: while the view's band holds it far (with `AiDetail`), a holder of a `top_down_mover` drops the parts its near prefab names and walks bodiless, keeping its place, motion and sprite; near again they return where it stands. At most 32 swap each way a step, the nearest promoted and the farthest demoted first.",
        )
        .field(FieldDescription::new(
            "near",
            FieldType::Prefab,
            "the prefab of its parts while near: its `rigid_body` and, if it has them, its `perception` and `interactor`; one naming none of them or any other component, its bases' included, is refused",
        ))
        .genre(RPG)
        .genre(SIM)
        .sample(r#"{ "near": "villager_near" }"#)
        .roundtrip(round_trip::<Tier>),
    );
}

#[cfg(test)]
#[path = "../tests/sim_tiers.rs"]
mod tests;
