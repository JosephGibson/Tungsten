//! Physics step: build broadphase -> fixed substeps (speculative contacts ->
//! soft solve -> integrate -> arrival pass) -> events.
//!
//! The substep count is fixed via `PhysicsConfig::substeps` (D-064); no
//! velocity-derived amplification exists. A world with a kinematic proxy,
//! moving or still, runs a step longer than 1/60 s in more substeps, up to
//! twice the count, so that no substep is longer than a 1/60 s step's up to
//! the default step bound: a crowd pressing on a kinematic body meets the
//! contact stiffness it has at 1/60 s. Tunneling safety comes from
//! speculative contacts: the narrow phase admits broadphase pairs with a
//! positive gap up to a per-pair margin (relative travel per substep plus
//! slack) as signed-distance contacts, and the solver's separated branch
//! removes exactly the excess approach velocity so fast bodies arrive at
//! touching instead of passing through — for every pair class (static/dynamic
//! AABBs and circles, dynamic-vs-dynamic). The slab sweep survives only as a
//! safety net for solver-injected velocity spikes vs statics (a pair whose
//! velocity changed after admission), conservatively promoting static circles
//! to their bounding squares. Once a frame's sweep queries outnumber the
//! statics, a statics-only grid answers them (D-080).
//!
//! Velocity the solver injects is checked before the bodies move (D-092): a
//! body whose velocity the solve changed by more than the admission slack is
//! clamped against every neighbour that velocity reaches, static or dynamic,
//! pushers first and walls last, so a body pushed at a wall arrives at it and
//! its pusher stops behind it, whatever order the contacts were solved in.
//!
//! Broadphase pairs persist across substeps under per-proxy travel budgets
//! (D-075). Each build stages fresh, symmetrically inflated AABBs for the
//! remaining frame. A proxy that exhausts its budget, or that a contact woke,
//! has its own pairs rebuilt before the next narrow phase (D-081, D-234); too
//! many of them at once rebuild the whole list. Narrow phase, solve, islands
//! and events stay per substep.
//!
//! Body state is gathered into the dense proxy array **once per frame**
//! through a columnar 4-way ECS query (`query2_opt2`, no per-entity random
//! lookups) and written back once per frame after the last substep (D-066).
//! Substeps run entirely on the dense arrays — zero `World` reads or writes
//! inside the substep loop; collision events accumulate across substeps and
//! drain to the `EventQueue` once per frame in substep order. Proxy order is
//! the gather query's archetype/row order and is frame-stable, so grid ids,
//! sleep flags, and the writeback zip stay valid frame-wide.
//!
//! Contact resolution is a warm-started soft solver (D-063, Box2D-v3 shape).
//! Per substep: the narrow phase runs once into a contact buffer, accumulated
//! normal impulses (clamped >= 0) carry by pair index between substeps and by
//! pair key across a repair, with a keyed map at frame boundaries and pair
//! rebuilds (D-076). Biased iterations recover
//! penetration through a soft constraint (contact hertz / damping ratio,
//! linear slop, max push speed) instead of positional MTV projection,
//! position integration turns the bias velocity into depenetration, one
//! bias-free relax iteration then strips the injected bias energy, and
//! restitution replays the approach velocity stored at contact build above an
//! inelastic threshold. Collision events are emitted from the pre-solve
//! narrow-phase results — the same contact set the old solver saw on
//! iteration 0 — and only for contacts with `penetration > 0`: speculative
//! positive-gap contacts stay silent until actual touch (D-064).
//!
//! Island sleeping (D-065): a serial deterministic union-find over each
//! frame's touching contacts builds islands of awake dynamic bodies; an
//! island sleeps once every member stays below `sleep_threshold` for
//! `time_to_sleep`. Sleeping bodies stay in the broadphase but never initiate
//! pairs (sleeping-sleeping pairs are skipped entirely), skip gravity,
//! integration, and writeback, and enter awake-vs-sleeping contacts as
//! immovable (effective inverse mass 0). Wake paths: a contact from an awake
//! body (touching with relative motion, or a speculative gap approached
//! faster than the threshold — a bullet wakes its impact fringe before touch
//! resolves), an external `Position`/`Velocity` write (sleeping state is
//! frozen, so a bit-mismatch at gather is an external write), body despawn
//! (the map entry fails to carry over and its island wakes), and the `wake`
//! API. Because sleeping-sleeping pairs skip the narrow phase, sleeping
//! islands emit no `CollisionEvent`s; waking resumes emission.
//!
//! Kinematic bodies are proxies that move by their velocity each substep,
//! with no gravity, and that no contact moves: inverse mass 0, the static
//! softness, no sleep entry and no island. They initiate pairs as awake
//! bodies do, inflated by their travel; the narrow phase drops their pairs
//! with static, kinematic and tile proxies as it drops static pairs, and
//! their events name the dynamic body as `a`. A moving one wakes a sleeper it
//! touches or closes on at any speed, since a slower pair would be dropped
//! with both sides immovable, and a body touching it keeps its island awake
//! through the frame-end pass. The wake reaches through that island, as this
//! frame's unions have built it so far: a sleeper one of its bodies touches
//! or closes on wakes at any speed and joins it, so a pressed row wakes body
//! by body instead of holding the pressed bodies against the kinematic body.
//! The safety net and its statics-only grid leave them out; the arrival pass
//! holds them immovable where the substep began.
//!
//! Sensors are gathered beside the proxies, never as one, so no substep,
//! pair, solve or sweep sees them. The writeback moves each by its velocity;
//! then the step builds the spatial index and tests each sensor, in gather
//! order, against the bodies it overlaps at their final positions and the
//! solid cells of the tile cache's grids, in a layer its mask holds. A pair
//! the previous step lacked sends `SensorEntered`, after the frame's
//! collision events, and a pair of the previous step this one lacks sends
//! `SensorExited`. A swept sensor is tested in each substep instead, its
//! share of the step's move against each moving body's substep move, and
//! once against the static bodies and cells its whole move meets. A pair's key holds the sensor's key in its high half
//! and the other's identity in its low half (a tile's names its map, layer
//! and cell), and a step without sensors forgets every pair. A sensor whose
//! identity, box and mask are the last pass's keeps its tile pairs and tests
//! only the cells the step's tile refresh changed.
//!
//! The contact record (`ContactBegan`, `ContactEnded`) runs while either
//! queue exists, which a game registers (`PhysicsPlugin` registers neither,
//! D-233). A pair touches in a substep when its contact penetrates or
//! the solve gave it a normal impulse, or an arrival or safety-net clamp
//! stopped one side against the other; a pair is its two sides, a tile by
//! its map, layer and cell (the cache's identity), never the solver's pair
//! key. Each contact carries the largest closing speed its pair had since
//! its last touch, sampled at its build and after the solve and the arrival
//! pass, by solver key between substeps and steps; a touch spends it. At
//! the step's end, before the sleep pass, a pair touched for the first time
//! begins and one not touched ends, unless both its sides were immovable
//! through the step (asleep, static, a tile or a still kinematic body) and
//! neither changed, or a changed kinematic side still overlaps it.
//!
//! Layers and masks: the gather keeps each proxy's layers and mask in an
//! array beside the proxies, as `pair_flags` is (D-080), a tile's those of
//! its collision layer, and notes whether any proxy or sensor is off the
//! defaults (layer 0, every layer met). Only
//! then do the pair build and repair, the safety net and the arrival pass
//! test that the two sides meet, so a world without layers runs the same
//! loops. A pair that does not meet is never admitted, so it makes no
//! contact, event, island, wake or clamp. A sleeper whose layers or mask
//! changed wakes its island, and a static or tile support whose layers or
//! mask changed wakes the sleepers near it.
//!
//! The whole step is serial and deterministic by design (D-067): a
//! color-parallel contact solver was built, measured and dropped — at 25k
//! awake bodies the contact-solve passes are ~2% of the frame (the cost is
//! pair query + narrow phase + contact build), so threading the solver cannot
//! move the number and the coloring/sort machinery alone cost the serial path
//! ~18%.

use super::PhysicsConfig;
use super::PhysicsWorkers;
use super::broadphase::{ProxyId, SpatialGrid};
use super::collision::{
    Aabb, Contact, FACE_ALL, FACE_BOTTOM, FACE_LEFT, FACE_ONE_WAY, FACE_RIGHT, FACE_TOP,
};
use super::components::{
    BodyKind, Collider, Position, PrevPosition, RigidBody, Shape, Spin, Velocity,
};
use super::events::{CollisionEvent, ContactBegan, ContactEnded, SensorEntered, SensorExited};
use super::query::{IndexEntry, SpatialIndex, TileHit, first_overlap, first_overlap_slope};
use crate::components::Transform;
use crate::ecs::{Entity, EventQueue, Without, World};
use crate::time::Time;
use glam::{Vec2, Vec4};

mod arrival;
mod gather;
mod outline;
mod pairs;
mod pool;
mod sleep;
pub(super) mod slope;
mod solver;
mod sweep;

use arrival::{ARRIVAL_SLOPS, ArrivalReach, ArrivalScratch, arrival_pass};
pub(super) use gather::{GridCell, TileRun};
use gather::{TileCache, entity_key, gather_proxies, key_entity};
use pairs::{
    ImpulseCarry, ImpulseMap, PairBudget, PairGrid, SentRecord, pair_key, refresh_pairs,
    sync_impulses,
};
use sleep::{SleepTable, island_holds_any, sleep_frame_end, sleep_frame_start, uf_union};
use solver::{
    apply_impulse as apply_contact_impulse, apply_restitution, apply_tangent, narrow_phase,
    one_way_holds, soft_params, solve_contacts, solve_friction, solve_rolling,
};
use sweep::{SweepGrid, speculative_pass};

/// Per-substep collider proxy; tile proxies use `entity = None`.
#[derive(Debug, Clone, Copy)]
// Independent per-proxy flags, packed into the 80-byte proxy's padding.
#[allow(clippy::struct_excessive_bools)]
struct Proxy {
    entity: Option<Entity>,
    /// Frame-stable warm-start identity (entity id or tile-position hash).
    key: u64,
    center: Vec2,
    /// Pre-integration center within the current substep, for the
    /// speculative sweep.
    prev_center: Vec2,
    velocity: Vec2,
    offset: Vec2,
    shape: Shape,
    is_dynamic: bool,
    /// Entity carries a `Velocity` component; gates gravity + writeback.
    has_velocity: bool,
    inv_mass: f32,
    restitution: f32,
    /// Tile exposed-face mask; internal faces suppress seam contacts.
    face_mask: u8,
    /// A tile's slope code (`step/slope.rs`), 0 for a full cell and every
    /// body.
    slope: u8,
    /// Body is in a sleeping island (D-065); set at frame start from the
    /// persistent sleep map, may flip awake mid-substep when a contact wakes
    /// the body. Proxies persist across substeps (D-066), so this carries
    /// through the frame.
    sleeping: bool,
    /// Kinematic body: moves by its velocity, which nothing changes within
    /// the frame, and counts as immovable (`is_dynamic` is false).
    kinematic: bool,
    /// A dynamic body that touched a moving kinematic body this frame; the
    /// frame-end sleep pass keeps its island awake.
    kept_awake: bool,
}

impl Proxy {
    /// The proxy moves within a substep: an awake dynamic body or a
    /// kinematic one. Only these initiate pairs and spend travel budgets.
    fn moves(&self) -> bool {
        (self.is_dynamic && !self.sleeping) || self.kinematic
    }

    fn world_aabb(&self) -> Aabb {
        Aabb::new(self.center, self.half_extents())
    }

    fn half_extents(&self) -> Vec2 {
        match self.shape {
            Shape::Aabb { half_extents } => half_extents,
            Shape::Circle { radius } => Vec2::splat(radius),
        }
    }

    fn min_half_extent(&self) -> f32 {
        match self.shape {
            Shape::Aabb { half_extents } => half_extents.x.min(half_extents.y),
            Shape::Circle { radius } => radius,
        }
    }

    /// Union of pre/post AABBs for the post-integration speculative sweep.
    fn swept_aabb(&self) -> Aabb {
        let cur = self.world_aabb();
        if self.prev_center == self.center {
            return cur;
        }
        let prev = Aabb::new(self.prev_center, self.half_extents());
        cur.union(&prev)
    }
}

/// A body's collision layers and mask, as its `RigidBody` holds them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Layers {
    /// The layers it is in.
    layers: u32,
    /// The layers it meets.
    mask: u32,
}

impl Layers {
    /// Layer 0, meeting every layer: every constructor's body, a collider
    /// without a `RigidBody`, and a tile of a collision layer that names no
    /// physics layers.
    const DEFAULT: Self = Self {
        layers: RigidBody::DEFAULT_LAYERS,
        mask: RigidBody::ALL_LAYERS,
    };

    fn of(body: &RigidBody) -> Self {
        Self {
            layers: body.layers,
            mask: body.mask,
        }
    }

    /// The contact rule ([`RigidBody::meets`]).
    fn meets(self, other: Self) -> bool {
        self.layers & other.mask != 0 && other.layers & self.mask != 0
    }
}

impl Default for Layers {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Each proxy's layers, in proxy order, read instead of the 80-byte `Proxy`
/// as `pair_flags` is (D-080).
#[derive(Debug, Default)]
struct ProxyLayers {
    of: Vec<Layers>,
    /// Some proxy or sensor is off [`Layers::DEFAULT`]; while it is false,
    /// every pair meets and no pass tests it.
    layered: bool,
}

impl ProxyLayers {
    /// Proxies `a` and `b` may touch: always while nothing is layered.
    #[inline]
    fn meet(&self, a: usize, b: usize) -> bool {
        !self.layered || self.of[a].meets(self.of[b])
    }
}

/// A sensor for the frame: never a proxy, so no substep sees it. The
/// writeback moves it and the sensor pass tests it.
#[derive(Debug, Clone, Copy)]
struct SensorBody {
    entity: Entity,
    /// Its entity key: the high half of its overlap keys.
    key: u64,
    /// Collider centre; the writeback moves it to the step's end.
    center: Vec2,
    shape: Shape,
    velocity: Vec2,
    /// Its mask picks what it reports; its layers matter to queries alone.
    layers: Layers,
}

/// One narrow-phase contact prepared for the soft solver.
#[derive(Debug, Clone, Copy)]
struct ContactConstraint {
    a: u32,
    b: u32,
    normal: Vec2,
    /// Signed distance at contact build; negative = speculative gap (D-064).
    penetration: f32,
    /// Inverse of the summed inverse masses along the normal.
    normal_mass: f32,
    /// Relative normal velocity at contact build (negative = approaching);
    /// restitution replays this instead of the post-solve velocity.
    approach: f32,
    /// Accumulated normal impulse, warm-started and clamped >= 0.
    impulse: f32,
    restitution: f32,
    /// Effective inverse masses captured at contact build; a sleeping side is
    /// frozen at 0 so the solver treats it as static for this substep (D-065).
    /// With either at 0 one side is immovable, and the contact is solved
    /// with the stiffer static softness.
    inv_a: f32,
    inv_b: f32,
    /// Index in the current broadphase pair list (D-076).
    pair_index: u32,
    /// Tests: the pair's key, for the oracles that follow a contact across
    /// steps. The step itself carries impulses by proxy index (D-269) and
    /// asks for a key only where a keyed record needs one.
    #[cfg(test)]
    key: u128,
}

/// A contact is 48 bytes, twelve words, outside tests, where it also holds
/// its key: the solve walks the contacts several times a substep.
#[cfg(not(test))]
const _: () = assert!(std::mem::size_of::<ContactConstraint>() == 48);

#[cfg(test)]
impl PhysicsBuffers {
    /// Tests: compare every warm start from here on with the reference
    /// model, which starts from the impulses the step carries now.
    fn check_warm_starts(&mut self) {
        let (normals, tangents) = self.extra.carry.by_key();
        self.reference_impulses = Some(normals);
        self.reference_tangents = tangents;
    }
}

impl ContactConstraint {
    /// One side is immovable.
    #[inline]
    fn vs_static(&self) -> bool {
        self.inv_a == 0.0 || self.inv_b == 0.0
    }
}

/// A contact's pair key, from its two proxies' keys: the keyed records ask
/// for it, the contact holds none.
fn contact_key(proxies: &[Proxy], contact: &ContactConstraint) -> u128 {
    pair_key(
        proxies[contact.a as usize].key,
        proxies[contact.b as usize].key,
    )
}

/// Physics scratch buffers reused across substeps/frames.
#[derive(Debug, Default)]
// Test-only oracle flags are independent switches, not solver states.
#[cfg_attr(test, allow(clippy::struct_excessive_bools))]
pub struct PhysicsBuffers {
    proxies: Vec<Proxy>,
    /// The entity proxies at the front of `proxies`; the tile proxies, from
    /// `tiles`, follow them.
    bodies: usize,
    /// The collision layers' tile proxies, kept until a map changes.
    tiles: TileCache,
    /// Inflated AABBs and travel allowances for D-075 pair reuse, each set
    /// at the proxy's last pair build or repair.
    pair_aabbs: Vec<Aabb>,
    pair_budgets: Vec<PairBudget>,
    /// `PAIR_*` bits per proxy. Pair queries read this byte instead of the
    /// 80-byte `Proxy` (D-080).
    pair_flags: Vec<u8>,
    /// Each proxy's layers and mask, set by the gather.
    layers: ProxyLayers,
    /// Moving proxies whose travel budget ran out, in proxy order (D-081);
    /// refilled before every substep.
    tripped: Vec<u32>,
    /// Proxies repaired since the last pair build, in repair order.
    repaired: Vec<u32>,
    /// `repaired` staged with their current inflated AABBs.
    repair_grid: SpatialGrid,
    /// Nonzero carried impulses of the pairs a repair removes, by pair key.
    repair_impulses: ImpulseMap,
    /// Scratch for filling `repair_impulses`.
    removed_impulses: Vec<(u128, f32)>,
    /// Set at frame start, for the gather's new proxy set; consumed before
    /// the first substep's narrow phase. Proxies never change mid-frame
    /// today, and a contact wake is repaired (D-234).
    pairs_invalidated: bool,
    #[cfg(test)]
    pair_builds: usize,
    #[cfg(test)]
    pair_repairs: usize,
    #[cfg(test)]
    check_pair_contacts: bool,
    #[cfg(test)]
    checked_substeps: usize,
    /// Substeps run since the buffers were made.
    #[cfg(test)]
    substeps_run: usize,
    /// D-063 reference model, rebuilt every substep in regression tests only.
    #[cfg(test)]
    reference_impulses: Option<ImpulseMap>,
    /// The reference model's tangent impulses, kept while it runs: every
    /// tangent a build's first substep seeds is compared with it.
    #[cfg(test)]
    reference_tangents: ImpulseMap,
    /// The random-scene oracle's probe, which reads the pair list after each
    /// refresh and the contacts after each substep (`step_oracle.rs`).
    #[cfg(test)]
    oracle: Option<Box<oracle::Probe>>,
    pairs: Vec<(u32, u32)>,
    events: Vec<CollisionEvent>,
    /// Sensors gathered this frame, in gather order.
    sensors: Vec<SensorBody>,
    /// Each tile proxy's identity, in proxy order after the entity proxies;
    /// filled only in a frame with sensors.
    tile_ids: Vec<u64>,
    /// The last step's sensor pairs, sorted: the sensor's key in the high
    /// half, the other's identity in the low half.
    sensor_pairs: Vec<u128>,
    /// Scratch for this step's sensor pairs.
    sensor_scratch: Vec<u128>,
    /// Scratch: this step's sensor pairs with bodies in visit order, which
    /// `StepExtra::sensor_visited` then keeps; the list given back is sorted
    /// and merged into `sensor_scratch`.
    sensor_body_pairs: Vec<u128>,
    /// Each sensor's tile pairs, by gather index, kept while the sensor and
    /// the tiles stay as they were; cleared by a step without sensors.
    sensor_tiles: Vec<SensorTiles>,
    /// Sensor passes run, which dates each `sensor_tiles` entry.
    sensor_passes: u64,
    /// The tile cells the last sensor pass tested.
    #[cfg(test)]
    sensor_cells: usize,
    sensor_events: Vec<SensorEntered>,
    candidates: Vec<ProxyId>,
    /// The pair grid: entity proxies staged per build, tiles per cache.
    grid: PairGrid,
    static_grid: SweepGrid,
    contacts: Vec<ContactConstraint>,
    /// The last synchronized contacts by pair key, filled only by a pair
    /// build that found the proxies changed (`StepExtra::carry`, D-269).
    impulses: ImpulseMap,
    /// Direct warm starts while D-075 pair indices remain stable.
    pair_impulses: Vec<f32>,
    /// First substep after a build seeds contacts from the carry.
    seed_pair_impulses: bool,
    /// Contacts have changed since the last synchronization of the carry.
    impulses_dirty: bool,
    /// Persistent per-body sleep state (D-065), parallel to `proxies` after
    /// `sleep_frame_start`.
    sleep: SleepTable,
    /// Union-find parent per proxy index; unions accumulate across substeps.
    island_parent: Vec<u32>,
    /// Proxies touching a moving kinematic body this frame
    /// (`Proxy::kept_awake`), in the order they first touched it.
    kept: Vec<u32>,
    /// Scratch: minimum member sleep timer per island root.
    island_min_timer: Vec<f32>,
    /// Scratch: adopted sleeping-island tag per island root (0 = fresh).
    island_tag: Vec<u64>,
    /// Scratch: island tags scheduled to wake this frame.
    wake_islands: Vec<u64>,
    arrival: ArrivalScratch,
    /// The step's state beyond the proxies' own.
    extra: Box<StepExtra>,
}

/// The step's state that no fixed field of [`PhysicsBuffers`] holds, boxed:
/// the step moves the buffers out of the World and back each step, so they
/// grow by this pointer alone. Its vectors are cleared and refilled, so a
/// steady world allocates nothing new a step.
impl StepExtra {
    /// Reads the World's [`PhysicsWorkers`] for this step. Out of line: the
    /// step's own function is one large body, and it holds this as a call.
    #[inline(never)]
    fn read_workers(&mut self, world: &World) {
        let workers = world.get_resource::<PhysicsWorkers>().copied();
        self.fork.participants = workers.map_or(1, |workers| workers.participants() as u32);
        self.fork.any = workers.is_some_and(PhysicsWorkers::forks_any);
        self.fork.spin_us = workers.map_or(0, PhysicsWorkers::spin_us);
    }

    /// Lets the pool's workers park (`D-300`): the step has run its last
    /// fork. Out of line, like [`Self::read_workers`].
    #[inline(never)]
    fn rest_workers(&mut self) {
        self.fork.rest();
    }
}

#[derive(Debug, Default)]
struct StepExtra {
    /// Each entity proxy's gravity scale, in proxy order; empty while every
    /// one is 1.
    gravity_scales: Vec<f32>,
    /// The moving proxies the last pair build left out of the pair grid as
    /// oversize (`pairs::OVERSIZE_CELLS`), in proxy order.
    oversize: Vec<u32>,
    /// The arrival pass's entries for its candidate cut and its pair runs.
    arrival_reach: ArrivalReach,
    /// The last synchronized contacts' impulses by proxy index, which seed
    /// the contacts of the first substep after a pair build (D-269).
    carry: ImpulseCarry,
    /// The pairs that sent their collision event this step (D-270).
    sent: SentRecord,
    /// Each proxy's pair box as the pair tests read it
    /// (`pairs::box_bounds`), set with its `PhysicsBuffers::pair_aabbs` box.
    pair_bounds: Vec<Vec4>,
    /// The staged tile boxes' bounds, beside `PairGrid::tile_aabbs`.
    tile_bounds: Vec<Vec4>,
    /// Each proxy's friction, the entity proxies' and then the tiles', in
    /// proxy order; empty while every one is 0, which leaves friction out
    /// of the frame.
    frictions: Vec<f32>,
    /// The substep's friction constraints, one for each contact whose
    /// friction is above 0, in contact order.
    friction: Vec<FrictionConstraint>,
    /// Tangent impulses carried by pair index between substeps, as
    /// `pair_impulses` carries normal ones; kept only in a frame with
    /// friction.
    pair_tangents: Vec<f32>,
    /// Nonzero tangent impulses by pair key, filled as
    /// `PhysicsBuffers::impulses` is.
    tangents: ImpulseMap,
    /// Nonzero carried tangents of the pairs a repair removes, by pair key.
    repair_tangents: ImpulseMap,
    /// Scratch for filling `repair_tangents`.
    removed_tangents: Vec<(u128, f32)>,
    /// Each proxy's slot in `spins`, in proxy order, [`NO_SPIN`] for one
    /// that does not spin; empty while nothing spins.
    spin_of: Vec<u32>,
    /// The spinning dynamic circles' turns, in proxy order.
    spins: Vec<SpinState>,
    /// Each proxy's rolling resistance, the tiles' included, in proxy
    /// order; empty while nothing spins or every one is 0.
    rollings: Vec<f32>,
    /// The substep's rolling resistance constraints, one for each contact
    /// with a spinning side whose rolling resistance is above 0.
    rolling: Vec<RollingConstraint>,
    /// The step keeps the contact record: a `ContactBegan` or `ContactEnded`
    /// queue exists.
    record_on: bool,
    /// The touching pairs and what tells their begins and ends.
    record: ContactRecord,
    /// The substep's contacts' carried closing speeds, parallel to the
    /// contacts; filled only while the record runs.
    contact_closing: Vec<f32>,
    /// The arrival pass's and the safety net's touches in the substep.
    touches: Vec<TouchObs>,
    /// The proxies the substep's contacts woke; after the last substep,
    /// those no pair build saw awake. Filled only while the record runs.
    woken: Vec<u32>,
    /// The step's begins and ends, sent after its collision events.
    began: Vec<ContactBegan>,
    ended: Vec<ContactEnded>,
    /// The step's swept sensors, in gather order.
    swept: Vec<SweptSensor>,
    /// Time the step's substeps have advanced, which places a swept sensor
    /// in each.
    swept_elapsed: f32,
    /// The bodies the swept sensors met in the substeps, in the order met.
    swept_meets: Vec<SweptMeet>,
    /// The last sensor pass's tile pairs with their cells, sorted by pair,
    /// which name an exit's cell; and scratch for this pass's.
    sensor_cells: Vec<(u128, TileHit)>,
    sensor_cells_next: Vec<(u128, TileHit)>,
    /// The step's sensor exits, sent after its entries.
    sensor_exits: Vec<SensorExited>,
    /// The last sensor pass's pairs with bodies in the order it visited
    /// them, each one a pair of `PhysicsBuffers::sensor_pairs`: the next
    /// pass compares its pairs with these in turn before it searches.
    sensor_visited: Vec<u128>,
    /// Scratch of the sensor pass: the sensors whose tile pairs it rewrote,
    /// by gather index.
    sensor_fresh: Vec<bool>,
    /// Scratch of the sensor pass: the sensors' gather indices in key order.
    sensor_order: Vec<usize>,
    /// Tests: the path the sensor pass takes and what its last run did.
    #[cfg(test)]
    sensor_path: SensorPath,
    #[cfg(test)]
    sensor_stats: SensorStats,
    /// The kinematic bodies' pushes ([`take_push`]).
    push: PushRecord,
    /// Scratch for the gather's static joins (`gather::mask_static_joins`):
    /// each static box's faces.
    static_faces: Vec<gather::StaticFace>,
    /// Scratch for the frame-end sleep pass: each proxy had a contact in the
    /// final substep; filled only under gravity.
    contacted: Vec<bool>,
    /// Tests: the static-join pass's face checks since the buffers were
    /// created.
    #[cfg(test)]
    static_join_checks: usize,
    /// How the step forks (`D-298`): the World's [`PhysicsWorkers`] as this
    /// step read it, and the worker threads, made at the first stage that
    /// forks. It and the fields after it sit last, so the fields above keep
    /// the places they had before them.
    fork: pool::Fork,
    /// The substep's contacts that can bounce, by index in contact order:
    /// those with some restitution whose approach passes the threshold.
    bouncing: Vec<u32>,
    /// By pair index: the pair has joined its two bodies' islands since the
    /// pair list was last built or repaired, so its later substeps need no
    /// union; and whether a build or repair has changed the list since the
    /// marks were last reset. A frame's first substep always builds, so the
    /// marks never outlive the frame's islands.
    joined: Vec<bool>,
    joined_stale: bool,
    /// Tests: every touching pair joins its islands in every substep, as
    /// before the marks; and the unions the marks left out.
    #[cfg(test)]
    join_always: bool,
    #[cfg(test)]
    joins_skipped: usize,
    /// Tests: the islands as a union in every substep builds them, which
    /// every substep's must equal.
    #[cfg(test)]
    shadow_parent: Vec<u32>,
    /// Scratch for the carry's remap by index (`D-299`).
    carry_remap: pairs::CarryRemap,
    /// What the sleep passes keep beside their table.
    sleep_kept: sleep::SleepKept,
    /// The narrow phase's slots, kept across forks for their capacity.
    narrow_slots: Vec<pool::NarrowSlot>,
    /// By proxy, the pair loop's writes while the proxies are the narrow
    /// fork's input ([`WOKEN`], [`KEPT`]), all zero between substeps; and
    /// the proxies they mark.
    loop_flags: Vec<u8>,
    loop_touched: Vec<u32>,
    /// Tests: how a forked narrow phase is made to fail or to run one way.
    #[cfg(test)]
    narrow_test: NarrowTest,
    /// The forked pair loop's island unions this substep, in its order
    /// (UNION-OFF): made by a worker while the step solves, or here before
    /// the loop reads an island ([`island_holds_listed`]).
    unions: Vec<(u32, u32)>,
    /// Tests: the island reads that made the unions listed before them.
    #[cfg(test)]
    unions_flushed: usize,
}

/// Tests: how a forked narrow phase is made to fail or to run one way.
#[cfg(test)]
#[derive(Debug, Default, Clone, Copy)]
struct NarrowTest {
    /// The chunk whose worker panics after claiming it.
    fail: Option<usize>,
    /// How long a worker waits before each claim: the pair loop's own
    /// thread then takes chunks itself.
    claim_delay: std::time::Duration,
    /// How long a worker waits between a claim and its chunk: the pair
    /// loop's own thread then waits for chunks taken but not whole.
    publish_delay: std::time::Duration,
    /// The pair loop's own thread starts once this many chunks (at most all)
    /// are claimed.
    caller_after: Option<usize>,
    /// Workers claim once this many chunks (at most all) are claimed: the
    /// pair loop's own thread takes the first ones, however late it starts.
    workers_after: Option<usize>,
    /// A narrow slot keeps the contacts it held before its chunk's: the
    /// stale slot the pair loop's reference catches (a negative control).
    stale: bool,
    /// The pair loop's fill is skipped: pairs without a contact keep their
    /// impulses, which the serial step forgets (a negative control).
    unfilled: bool,
}

/// The pair loop's writes to a proxy while it is the narrow fork's input: the
/// body woke, or a kinematic body keeps it awake.
const WOKEN: u8 = 1;
const KEPT: u8 = 2;

/// Whether proxy `index` sleeps, its pair loop's wake kept in `flags`.
#[inline(always)]
fn asleep(proxies: &[Proxy], flags: &[u8], index: usize) -> bool {
    proxies[index].sleeping && flags[index] & WOKEN == 0
}

/// Marks `bit` for proxy `index`, listing it at its first mark.
#[inline(always)]
fn mark(flags: &mut [u8], touched: &mut Vec<u32>, index: usize, bit: u8) {
    if flags[index] == 0 {
        touched.push(index as u32);
    }
    flags[index] |= bit;
}

/// [`kinematic_touch`] while the proxies are the narrow fork's input: the
/// pushed body's keep-awake goes to `flags`. Tests: `kept_reads` counts the
/// keeps the byte decided.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn kinematic_touch_flagged(
    proxies: &[Proxy],
    flags: &mut [u8],
    touched: &mut Vec<u32>,
    events: Option<&mut Vec<CollisionEvent>>,
    kept: &mut Vec<u32>,
    a_idx: usize,
    b_idx: usize,
    contact: &Contact,
    approach: f32,
    #[cfg(test)] kept_reads: &mut usize,
) {
    let (pushed, kinematic, normal) = if proxies[a_idx].kinematic {
        (b_idx, a_idx, -contact.normal)
    } else {
        (a_idx, b_idx, contact.normal)
    };
    #[cfg(test)]
    {
        *kept_reads += usize::from(!proxies[pushed].kept_awake && flags[pushed] & KEPT != 0);
    }
    let kept_awake = proxies[pushed].kept_awake || flags[pushed] & KEPT != 0;
    if proxies[kinematic].velocity != Vec2::ZERO && !kept_awake {
        mark(flags, touched, pushed, KEPT);
        kept.push(pushed as u32);
    }
    if let (Some(events), Some(entity)) = (events, proxies[pushed].entity) {
        events.push(CollisionEvent {
            a: entity,
            b: proxies[kinematic].entity,
            normal,
            penetration: contact.penetration,
            speed: (-approach).max(0.0),
            tile: None,
        });
    }
}

/// A swept sensor of the step ([`RigidBody::swept`]): its place among the
/// sensors and its centre at the gather.
#[derive(Debug, Clone, Copy)]
struct SweptSensor {
    sensor: u32,
    start: Vec2,
}

/// A body a swept sensor met in a substep: its proxy, and its centre where
/// they first touched.
#[derive(Debug, Clone, Copy)]
struct SweptMeet {
    sensor: u32,
    proxy: u32,
    point: Vec2,
}

/// [`StepExtra::spin_of`]'s slot for a proxy that does not spin.
const NO_SPIN: u32 = u32::MAX;

/// A spinning dynamic circle's turn for the step ([`Spin`]).
#[derive(Debug, Clone, Copy)]
struct SpinState {
    /// Its proxy and entity.
    proxy: u32,
    entity: Entity,
    angle: f32,
    angular_velocity: f32,
    radius: f32,
}

/// One contact's rolling resistance (`D-063`'s solver, a row on the spin
/// alone): an angular impulse opposing the spinning side's spin relative to
/// the other side's, accumulated within `±bound · λn`.
#[derive(Debug, Clone, Copy)]
struct RollingConstraint {
    /// Its contact's index in the substep's contacts.
    contact: u32,
    /// The two sides' slots in the spins, [`NO_SPIN`] for one that does
    /// not spin.
    spin_a: u32,
    spin_b: u32,
    /// The larger rolling resistance of the two sides times the spinning
    /// radius.
    bound: f32,
    /// Inverse of the summed inverse moments of inertia.
    mass: f32,
    /// Accumulated angular impulse.
    impulse: f32,
}
/// One contact's Coulomb friction (`D-063`'s solver, a tangent row beside
/// the normal one): solved after the normal pass of each iteration, its
/// accumulated impulse clamped to `±mu · λn`. A spinning side's rim speed
/// enters its tangent velocity, and the impulse turns it.
#[derive(Debug, Clone, Copy)]
struct FrictionConstraint {
    /// Its contact's index in the substep's contacts.
    contact: u32,
    /// The two sides' slots in the spins, [`NO_SPIN`] for one that does
    /// not spin.
    spin_a: u32,
    spin_b: u32,
    /// The geometric mean of the two sides' friction, above 0.
    mu: f32,
    /// Inverse of the summed inverse masses along the tangent.
    tangent_mass: f32,
    /// Accumulated impulse along the tangent `(−n.y, n.x)`, warm-started.
    impulse: f32,
}

impl PhysicsBuffers {
    /// Wake `entity`'s sleep island (D-065). The single public sleep surface:
    /// call after writing `Velocity`/`Position` from game code, though the
    /// step also detects such writes on sleeping bodies by itself. Waking an
    /// awake body just resets its sleep timer; unknown entities are a no-op.
    pub fn wake(&mut self, entity: Entity) {
        let Some(index) = self.sleep.index_of(entity_key(entity)) else {
            return;
        };
        let entry = &mut self.sleep.entries[index];
        if entry.sleeping {
            let island = entry.island;
            self.sleep.wake_islands(&[island]);
        } else {
            entry.timer = 0.0;
        }
    }

    /// True when `entity` is currently in a sleeping island.
    #[must_use]
    pub fn is_sleeping(&self, entity: Entity) -> bool {
        self.sleep
            .get(entity_key(entity))
            .is_some_and(|entry| entry.sleeping)
    }

    /// Whether the last step turned a spinner: the snapshot and the sync
    /// read [`Spin`]s only then.
    pub(crate) fn has_spins(&self) -> bool {
        !self.extra.spins.is_empty()
    }

    /// Number of sleeping bodies (diagnostic).
    #[must_use]
    pub fn sleeping_count(&self) -> usize {
        self.sleep.sleeping_count()
    }

    /// Proxies gathered by the last step: entities plus tile colliders
    /// (diagnostic).
    #[must_use]
    pub fn proxy_count(&self) -> usize {
        self.proxies.len()
    }

    /// The exposed faces of the tile outline's runs as world segments, at
    /// the last step's map positions, run by run in tile order, each run's
    /// top, bottom, left and right, a slope cell's legs along their spans
    /// and then its sloped face (diagnostic): what the physics overlay draws
    /// over a tile map.
    pub fn terrain_faces(&self) -> impl Iterator<Item = TerrainFace> + '_ {
        self.tiles.runs().iter().flat_map(|run| {
            let one_way = run.face_mask & FACE_ONE_WAY != 0;
            let mut faces = [None; 5];
            if run.slope == 0 {
                let (min, max) = (run.center - run.half, run.center + run.half);
                let sides = [
                    (FACE_TOP, min, Vec2::new(max.x, min.y), Vec2::NEG_Y),
                    (FACE_BOTTOM, Vec2::new(min.x, max.y), max, Vec2::Y),
                    (FACE_LEFT, min, Vec2::new(min.x, max.y), Vec2::NEG_X),
                    (FACE_RIGHT, Vec2::new(max.x, min.y), max, Vec2::X),
                ];
                for (slot, (face, start, end, normal)) in faces.iter_mut().zip(sides) {
                    if run.face_mask & face != 0 {
                        *slot = Some((start, end, normal));
                    }
                }
            } else {
                let sloped = slope::faces(run.slope, run.center, run.half, run.face_mask);
                for (slot, face) in faces.iter_mut().zip(sloped) {
                    *slot = Some(face);
                }
            }
            faces
                .into_iter()
                .flatten()
                .map(move |(start, end, normal)| TerrainFace {
                    start,
                    end,
                    normal,
                    one_way,
                })
        })
    }

    /// Chunks of tile outline traced since the buffers were made, a 16 × 16
    /// block of a collision layer's cells each (diagnostic): a map's every
    /// chunk when it appears, moves or is replaced, and for a written cell
    /// the chunks holding it and its four neighbours.
    #[must_use]
    pub fn terrain_traces(&self) -> u64 {
        self.tiles.traced()
    }

    /// Dynamic entity bodies gathered by the last step, the population
    /// `sleeping_count` is drawn from (diagnostic).
    #[must_use]
    pub fn dynamic_count(&self) -> usize {
        self.proxies
            .iter()
            .filter(|proxy| proxy.is_dynamic && proxy.entity.is_some())
            .count()
    }

    /// Broadphase pairs of the last step's final substep (diagnostic).
    #[must_use]
    pub fn pair_count(&self) -> usize {
        self.pairs.len()
    }

    /// Contact constraints of the last step's final substep (diagnostic).
    #[must_use]
    pub fn contact_count(&self) -> usize {
        self.contacts.len()
    }

    /// Tests: whether the sensor pass takes each sensor's candidates as a
    /// sorted list, as it did before it read them by bit
    /// ([`SensorPath::Search`]).
    #[cfg(test)]
    pub(super) fn sensor_candidates_sorted(&self) -> bool {
        self.extra.sensor_path == SensorPath::Search
    }

    /// The last step's entity proxies at their final positions, in proxy
    /// order, then its sensors: the spatial index's entries but the tiles,
    /// which [`Self::index_tiles`] gives. A body's identity is its key.
    /// Returns the entity proxy count, the first tile's index.
    pub(super) fn index_bodies(&self, out: &mut Vec<IndexEntry>) -> usize {
        let bodies = &self.proxies[..self.bodies];
        out.extend(
            bodies
                .iter()
                .zip(&self.layers.of)
                .map(|(proxy, layers)| IndexEntry {
                    entity: proxy.entity,
                    center: proxy.center,
                    shape: proxy.shape,
                    // Queries keep every entity face: a cast's filter or a
                    // despawn after the step can drop the box that covers a
                    // face the step's static joins mask (D-259).
                    face_mask: FACE_ALL,
                    slope: 0,
                    sensor: false,
                    identity: proxy.key,
                    layers: layers.layers,
                    mask: layers.mask,
                }),
        );
        out.extend(self.sensors.iter().map(|sensor| IndexEntry {
            entity: Some(sensor.entity),
            center: sensor.center,
            shape: sensor.shape,
            face_mask: FACE_ALL,
            slope: 0,
            sensor: true,
            identity: sensor.key,
            layers: sensor.layers.layers,
            mask: sensor.layers.mask,
        }));
        self.bodies
    }

    /// The tile outline's runs as index entries, in their first cell's tile
    /// order, each in its collision layer's layers, and the runs into
    /// `runs`; with the cache version they are of.
    pub(super) fn index_tiles(&self, out: &mut Vec<IndexEntry>, runs: &mut Vec<TileRun>) -> u64 {
        let tile_runs = self.tiles.runs();
        runs.extend_from_slice(tile_runs);
        out.extend(tile_runs.iter().map(|run| IndexEntry {
            entity: None,
            center: run.center,
            shape: Shape::Aabb {
                half_extents: run.half,
            },
            face_mask: run.face_mask,
            slope: run.slope,
            sensor: false,
            identity: run.identity,
            layers: run.layers,
            mask: run.mask,
        }));
        self.tiles.version()
    }

    /// The version of the tile cache the last step used.
    pub(super) fn tiles_version(&self) -> u64 {
        self.tiles.version()
    }

    /// The tile cache the last step used, whose grids region queries and
    /// sensors read.
    pub(super) fn grid_cells(&self) -> &TileCache {
        &self.tiles
    }
}

/// One exposed face of the tile outline, a world segment
/// ([`PhysicsBuffers::terrain_faces`]).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct TerrainFace {
    /// The face's left end, or its top end for an upright face.
    pub start: Vec2,
    /// Its other end.
    pub end: Vec2,
    /// Its outward unit normal.
    pub normal: Vec2,
    /// A one-way tile's face: solid from above alone.
    pub one_way: bool,
}

/// Wake `entity`'s sleep island (D-065); no-op when nothing has ever slept.
pub fn wake(world: &mut World, entity: Entity) {
    if let Some(buffers) = world.get_resource_mut::<PhysicsBuffers>() {
        buffers.wake(entity);
    }
}

/// Moves `entity` to `at` at once: its `Position`, `PrevPosition` and
/// `Transform.position`, each it has, set to `at`, its `Velocity` zeroed
/// when it has one, and its island woken, so nothing draws it sliding from
/// the old point. A kinematic body or a sensor jumps as a `Position` write
/// moves it: no contact sees the jump.
pub fn teleport(world: &mut World, entity: Entity, at: Vec2) {
    if let Some(position) = world.get_mut::<Position>(entity) {
        position.0 = at;
    }
    if let Some(prev) = world.get_mut::<PrevPosition>(entity) {
        prev.0 = at;
    }
    if let Some(transform) = world.get_mut::<Transform>(entity) {
        transform.position = at;
    }
    if let Some(velocity) = world.get_mut::<Velocity>(entity) {
        velocity.0 = Vec2::ZERO;
    }
    wake(world, entity);
}

/// Gives `entity` the impulse `impulse`, in mass times px/s, and returns
/// whether it took one: a dynamic body's `Velocity` changes by `impulse /
/// m` at once and its island wakes; a kinematic body with a mass `M`
/// ([`RigidBody::with_mass`]) keeps `impulse / M` in its push, which its
/// driver reads with [`take_push`]. A static body, a sensor, a kinematic
/// body without a mass, a missing body and a non-finite impulse take none.
///
/// ```
/// use tungsten_core::ecs::World;
/// use tungsten_core::physics::{Collider, Position, RigidBody, RigidBodyBundle, Velocity, apply_impulse};
/// use glam::Vec2;
///
/// let mut world = World::new();
/// let ball = world.spawn_with(
///     RigidBodyBundle::dynamic(Position(Vec2::ZERO), Collider::circle(4.0))
///         .with_body(RigidBody::dynamic().with_mass(2.0)),
/// );
/// assert!(apply_impulse(&mut world, ball, Vec2::new(100.0, 0.0)));
/// assert_eq!(world.get::<Velocity>(ball).unwrap().0, Vec2::new(50.0, 0.0));
/// ```
pub fn apply_impulse(world: &mut World, entity: Entity, impulse: Vec2) -> bool {
    if !impulse.is_finite() {
        return false;
    }
    let Some(&body) = world.get::<RigidBody>(entity) else {
        return false;
    };
    if !(body.inv_mass.is_finite() && body.inv_mass > 0.0) {
        return false;
    }
    match body.kind {
        BodyKind::Dynamic => {
            let Some(velocity) = world.get_mut::<Velocity>(entity) else {
                return false;
            };
            velocity.0 += impulse * body.inv_mass;
            wake(world, entity);
            true
        }
        BodyKind::Kinematic => {
            if !world.has_resource::<PhysicsBuffers>() {
                world.insert_resource(PhysicsBuffers::default());
            }
            let kept = &mut world.resource_mut::<PhysicsBuffers>().extra.push.kept;
            let push = impulse * body.inv_mass;
            match kept.iter_mut().find(|(owner, _)| *owner == entity) {
                Some((_, total)) => *total += push,
                None => kept.push((entity, push)),
            }
            true
        }
        BodyKind::Static | BodyKind::Sensor => false,
    }
}

/// Gives each dynamic or kinematic body that `filter` sees, and whose shape
/// lies within `radius` of `center` as [`overlap`](crate::physics::overlap)
/// finds it at the last step's positions, in its order, the impulse
/// `impulse · (1 − d / radius)` from `center` toward its centre, `d` its
/// surface's distance from `center` ([`Shape::distance`]), straight up
/// where the two coincide, as [`apply_impulse`] gives it; returns how many
/// took one. The falloff is linear; the candidates go through a buffer
/// the physics keeps, so a call allocates nothing once warm.
pub fn apply_radial_impulse(
    world: &mut World,
    center: Vec2,
    radius: f32,
    impulse: f32,
    filter: &super::SpatialFilter,
) -> usize {
    if !(center.is_finite() && radius.is_finite() && radius > 0.0 && impulse.is_finite()) {
        return 0;
    }
    let Some(buffers) = world.get_resource_mut::<PhysicsBuffers>() else {
        return 0;
    };
    let mut found = std::mem::take(&mut buffers.extra.push.found);
    super::overlap(world, Shape::Circle { radius }, center, filter, &mut found);
    let mut took = 0;
    for &entity in found.iter().flatten() {
        let (Some(body), Some(&collider), Some(position)) = (
            world.get::<RigidBody>(entity),
            world.get::<Collider>(entity),
            world.get::<Position>(entity),
        ) else {
            continue;
        };
        if !matches!(body.kind, BodyKind::Dynamic | BodyKind::Kinematic) {
            continue;
        }
        let at = collider.center(position.0);
        let distance = collider.shape.distance(center - at);
        if distance >= radius {
            continue;
        }
        let direction = (at - center).normalize_or(Vec2::NEG_Y);
        let share = direction * (impulse * (1.0 - distance / radius));
        took += usize::from(apply_impulse(world, entity, share));
    }
    if let Some(buffers) = world.get_resource_mut::<PhysicsBuffers>() {
        buffers.extra.push.found = found;
    }
    took
}

/// The push `entity`, a kinematic body with a mass `M`, has kept since this
/// was last called, a velocity change, and clears it: the impulses
/// [`apply_impulse`] gave it over `M`, and each hit's inelastic share, a
/// body of mass `m` that begins touching it at a closing speed `u` adding
/// `m · u / (m + M)` along the normal into it. Zero for any other
/// entity; a despawned body's push, or one that lost its mass, drops at the
/// next step.
pub fn take_push(world: &mut World, entity: Entity) -> Vec2 {
    world
        .get_resource_mut::<PhysicsBuffers>()
        .and_then(|buffers| {
            buffers
                .extra
                .push
                .kept
                .iter_mut()
                .find(|(owner, _)| *owner == entity)
                .map(|(_, push)| std::mem::take(push))
        })
        .unwrap_or(Vec2::ZERO)
}

/// Run one physics tick with fixed substeps (D-064), advancing at most
/// `PhysicsConfig::max_step_dt` of the frame's game dt, [`Time::delta`]
/// (D-094); a paused clock leaves every body as it is.
pub fn physics_step(world: &mut World) {
    // The floors pass (redo 8.13): each body on its floor's layers before
    // the gather reads them, a `Floor` code inserted included, paused or
    // not; nothing without a `Floors` table.
    crate::floors::floors_pass(world);
    let dt = world.get_resource::<Time>().map_or(0.0, Time::delta);
    if dt <= 0.0 {
        return;
    }

    let config = world
        .get_resource::<PhysicsConfig>()
        .copied()
        .unwrap_or_default();

    // Step bound (D-094): a longer substep would lower the contact-hertz cap
    // in `soft_params` and soften every contact, so the rest of a slow
    // frame's time is dropped instead of simulated.
    let dt = if config.max_step_dt > 0.0 {
        dt.min(config.max_step_dt)
    } else {
        dt
    };

    // Remove/reinsert buffers to avoid resource borrow + entity borrow overlap.
    let mut buffers = world
        .remove_resource::<PhysicsBuffers>()
        .unwrap_or_default();

    integrate_loose_bodies(world, dt, config.gravity);
    // The contact record runs while a queue reads it.
    let extra = &mut *buffers.extra;
    extra.read_workers(world);
    extra.swept_meets.clear();
    extra.swept_elapsed = 0.0;
    extra.record_on = world.has_resource::<EventQueue<ContactBegan>>()
        || world.has_resource::<EventQueue<ContactEnded>>();
    if extra.record_on {
        extra.record.begin_step();
    } else {
        extra.record.clear();
    }

    let kinematics = gather_proxies(
        world,
        &mut buffers.proxies,
        &mut buffers.layers,
        &mut buffers.sensors,
        &mut buffers.tile_ids,
        &mut buffers.tiles,
        &mut buffers.extra,
    );
    buffers.bodies = buffers.proxies.len() - buffers.tiles.len();
    let substeps = substep_count(&config, dt, kinematics > 0);
    let sub_dt = dt / substeps as f32;
    buffers.pairs_invalidated = true;
    buffers.static_grid.begin_frame();

    let sleep_enabled = config.sleep_threshold > 0.0;
    if sleep_enabled {
        // Gather leaves `sleeping = false` on every proxy; this flags the
        // proxies of persistent sleepers for the frame.
        // A sleeper within the speculative slack of a support that changed
        // wakes; one resting on it sits closer.
        sleep_frame_start(&mut buffers, 4.0 * config.linear_slop);
    }
    // Island union-find over this frame's touching contacts (D-065).
    buffers.island_parent.clear();
    buffers.island_parent.extend(0..buffers.bodies as u32);
    #[cfg(test)]
    {
        buffers.extra.shadow_parent.clear();
        buffers.extra.shadow_parent.extend(0..buffers.bodies as u32);
    }
    buffers.kept.clear();
    buffers.events.clear();
    buffers.extra.sent.begin_step(buffers.proxies.len());

    for step in 0..substeps {
        let time_left = (dt - step as f32 * sub_dt).max(sub_dt);
        substep(&config, sub_dt, time_left, &mut buffers, sleep_enabled);
        #[cfg(test)]
        {
            buffers.substeps_run += 1;
        }
    }
    buffers.extra.rest_workers();

    sync_impulses(&mut buffers);
    if buffers.extra.record_on {
        let PhysicsBuffers {
            proxies,
            bodies,
            tiles,
            layers,
            extra,
            ..
        } = &mut buffers;
        let StepExtra {
            record,
            began,
            ended,
            woken,
            ..
        } = &mut **extra;
        woken.sort_unstable();
        record.finish(proxies, *bodies, tiles, layers, woken, began, ended);
    }
    buffers.extra.push.finish(&buffers.proxies, buffers.bodies);
    write_back(
        world,
        &buffers.proxies,
        &mut buffers.sensors,
        &buffers.extra,
        dt,
    );
    // Queries see this step's final positions from here on.
    SpatialIndex::mark_stale(world, buffers.bodies);
    // A step without sensors keeps no pair, its last ones exiting.
    if buffers.sensors.is_empty() && buffers.sensor_pairs.is_empty() {
        buffers.sensor_tiles.clear();
    } else {
        sensor_pass(world, &mut buffers);
    }

    if sleep_enabled {
        sleep_frame_end(world, &config, dt, &mut buffers);
    }

    // Events accumulated across the frame's substeps are handed over once,
    // in substep order: the queue takes the buffer and gives back one it
    // filled in an earlier frame, so no event is copied.
    hand_over(world, &mut buffers.events);
    // Begins and ends follow the collision events.
    hand_over(world, &mut buffers.extra.began);
    hand_over(world, &mut buffers.extra.ended);
    hand_over(world, &mut buffers.sensor_events);
    hand_over(world, &mut buffers.extra.sensor_exits);

    world.insert_resource(buffers);
}

/// Hand the step's `events` to their queue in one append, or drop them in a
/// World without one; `events` is left empty with a buffer to fill again.
fn hand_over<T: 'static>(world: &mut World, events: &mut Vec<T>) {
    if events.is_empty() {
        return;
    }
    match world.get_resource_mut::<EventQueue<T>>() {
        Some(queue) => queue.append(events),
        None => events.clear(),
    }
}

/// The step's substep count (D-064): `PhysicsConfig::substeps`, or, in a
/// world with a kinematic proxy, enough that no substep is longer than a
/// 1/60 s step's, from `substeps` up to twice it. Contacts against a
/// kinematic body take the immovable softness, which `soft_params` caps at a
/// quarter of the substep rate, and a crowd pressing on the body needs what
/// a 1/60 s step gives it. A still kinematic body counts, so one that starts
/// or stops moving leaves the count as it was.
fn substep_count(config: &PhysicsConfig, dt: f32, kinematic: bool) -> u32 {
    let substeps = config.substeps.max(1);
    if !kinematic {
        return substeps;
    }
    // The 0.001 keeps rounding at 1/60 and 1/30 s from adding a substep.
    let wanted = (substeps as f32 * dt * 60.0 - 0.001).ceil();
    (wanted as u32).clamp(substeps, substeps.saturating_mul(2))
}

/// Write end-of-frame state back to the `World`, once per frame (D-066).
/// Sleeping bodies skip writeback so their components stay bit-frozen — the
/// invariant external-write detection relies on (D-065). A moving kinematic
/// body writes its `Position` only: the step never changes its velocity. A
/// sensor row pulls no proxy: it moves by `velocity · dt` and records its
/// new centre. An awake spinner writes its `Spin`'s angle, in [0, 2π), and angular
/// velocity. The mutable query iterates the exact archetype/row order
/// `gather_proxies` used, so entity proxies zip positionally with the query
/// rows.
fn write_back(
    world: &mut World,
    proxies: &[Proxy],
    sensors: &mut [SensorBody],
    extra: &StepExtra,
    dt: f32,
) {
    let mut rows = proxies.iter();
    let mut sensor_rows = sensors.iter_mut();
    for (entity, collider, position, body, velocity) in world.query_mut::<(
        Entity,
        &Collider,
        &mut Position,
        Option<&RigidBody>,
        Option<&mut Velocity>,
    )>() {
        if body.is_some_and(|body| body.kind == BodyKind::Sensor) {
            let sensor = sensor_rows
                .next()
                .expect("gather and writeback queries must agree on sensors");
            debug_assert_eq!(sensor.entity, entity, "sensor order diverged");
            if sensor.velocity != Vec2::ZERO {
                position.0 += sensor.velocity * dt;
            }
            sensor.center = position.0 + collider.offset;
            continue;
        }
        let proxy = rows
            .next()
            .expect("gather and writeback queries must agree on entity count");
        debug_assert_eq!(proxy.entity, Some(entity), "proxy order diverged");
        if !proxy.is_dynamic || proxy.sleeping {
            if proxy.kinematic && proxy.velocity != Vec2::ZERO {
                position.0 = proxy.center - proxy.offset;
            }
            continue;
        }
        position.0 = proxy.center - proxy.offset;
        if let Some(vel) = velocity {
            vel.0 = proxy.velocity;
        }
    }
    for turn in &extra.spins {
        if proxies[turn.proxy as usize].sleeping {
            continue;
        }
        if let Some(spin) = world.get_mut::<Spin>(turn.entity) {
            // The gather took the stored angle whole turns off and the end
            // is too; the previous angle moves by the same turns, so the
            // drawn turn does not sweep back.
            let (start, from) = (spin.angle, wrap_angle(spin.angle));
            let angle = wrap_angle(turn.angle);
            if from != start || angle != turn.angle {
                spin.prev_angle = from - (start - spin.prev_angle) - (turn.angle - angle);
            }
            spin.angle = angle;
            spin.angular_velocity = turn.angular_velocity;
        }
    }
}

/// `angle` whole turns off into [0, 2π), [`Spin`]'s range: an angle there
/// already, or NaN, as it is.
fn wrap_angle(angle: f32) -> f32 {
    use std::f32::consts::TAU;
    if (0.0..TAU).contains(&angle) {
        return angle;
    }
    let wrapped = angle.rem_euclid(TAU);
    // A tiny negative angle rounds up to a whole turn.
    if wrapped >= TAU { 0.0 } else { wrapped }
}

/// Dynamic bodies without a collider never enter the solver; integrate them
/// once per frame (old behavior integrated them per substep — for pure
/// ballistic motion the trajectories differ only at O(g·dt²)). A
/// collider-less kinematic body or sensor moves by its velocity, without
/// gravity. A dynamic one falls by its gravity scale.
/// Columnar pass over collider-less archetypes; no per-entity lookups.
fn integrate_loose_bodies(world: &mut World, dt: f32, gravity: Vec2) {
    for (_entity, velocity, position, body) in world.query_mut_filtered::<(
        Entity,
        &mut Velocity,
        &mut Position,
        &mut RigidBody,
    ), Without<Collider>>()
    {
        match body.kind {
            BodyKind::Dynamic => {
                velocity.0 += gravity * dt * body.gravity_scale;
                position.0 += velocity.0 * dt;
            }
            BodyKind::Kinematic | BodyKind::Sensor => position.0 += velocity.0 * dt,
            BodyKind::Static => {}
        }
    }
}

/// One solver substep: contacts once, warm-started soft solve, integrate,
/// arrival pass, relax, restitution, speculative safety net. Runs entirely on the
/// dense proxy arrays — no `World` access (D-066). Each pair budget reads
/// its own body's gravity scale (D-081). Never inlined: the step's own
/// function holds it as the call it always was.
#[inline(never)]
fn substep(
    config: &PhysicsConfig,
    sub_dt: f32,
    time_left: f32,
    buffers: &mut PhysicsBuffers,
    sleep_enabled: bool,
) {
    refresh_pairs(config, sub_dt, time_left, buffers);
    #[cfg(test)]
    if buffers.check_pair_contacts {
        tests::assert_pair_contacts(config, sub_dt, buffers);
        buffers.checked_substeps += 1;
    }
    #[cfg(test)]
    if buffers.oracle.is_some() {
        oracle::after_refresh(config, sub_dt, time_left, buffers);
    }
    // A pair list long enough to fork has its narrow phase computed beside it on
    // the step's participants (`D-298`); the rest of the substep is compiled
    // once for each, so the serial one holds nothing of the fork.
    if buffers
        .extra
        .fork
        .splits(buffers.pairs.len(), solver::NARROW_FORK_MIN)
    {
        substep_rest::<true>(config, sub_dt, buffers, sleep_enabled);
    } else {
        substep_rest::<false>(config, sub_dt, buffers, sleep_enabled);
    }
}

/// What a pair's warm start reads: whether this substep seeds from the
/// carry, by key or by index, the impulses the pair's slots held from the
/// substep before, and its two proxies.
#[derive(Clone, Copy)]
struct Seed {
    carry: bool,
    keyed: bool,
    cached: (f32, f32),
    pair: (u32, u32),
}

impl Seed {
    /// The pair's normal and tangent impulses from the substep before, or,
    /// in the first substep after a build, from the carry. Always inlined:
    /// as a closure it was compiled out of line, and the pair loop set its
    /// captures up and called it for every contact of every substep.
    #[inline(always)]
    fn impulses(self, proxies: &[Proxy], impulses: &ImpulseMap, extra: &StepExtra) -> (f32, f32) {
        if !self.carry {
            self.cached
        } else if self.keyed {
            let (a, b) = self.pair;
            let key = pair_key(proxies[a as usize].key, proxies[b as usize].key);
            (impulses.get(key), extra.tangents.get(key))
        } else {
            extra.carry.get(self.pair.0, self.pair.1)
        }
    }
}

/// [`substep`] after its pairs are refreshed. With `FORKED`, the pair loop
/// takes each pair's contact from a narrow phase the step's participants run
/// beside it, a chunk at a time in pair order (NARROW-2): the narrow phase
/// reads a proxy's shape, centre, velocity, face mask and slope, none of
/// which the loop writes, so they are the contacts the loop computes.
/// Without it this is the serial substep. Never inlined, so each is one
/// function of its own.
#[inline(never)]
fn substep_rest<const FORKED: bool>(
    config: &PhysicsConfig,
    sub_dt: f32,
    buffers: &mut PhysicsBuffers,
    sleep_enabled: bool,
) {
    let PhysicsBuffers {
        proxies,
        bodies,
        tiles,
        sensors,
        pair_budgets,
        pair_flags,
        layers,
        repaired,
        repair_grid,
        pairs,
        events,
        candidates,
        grid,
        static_grid,
        contacts,
        impulses,
        pair_impulses,
        seed_pair_impulses,
        impulses_dirty,
        #[cfg(test)]
        reference_impulses,
        #[cfg(test)]
        reference_tangents,
        sleep,
        island_parent,
        kept,
        arrival,
        extra,
        ..
    } = buffers;
    candidates.clear();
    contacts.clear();
    extra.bouncing.clear();
    extra.friction.clear();
    extra.rolling.clear();
    extra.contact_closing.clear();
    extra.touches.clear();
    extra.woken.clear();
    let bodies = *bodies;
    let friction_on = !extra.frictions.is_empty();
    let spins_on = !extra.spin_of.is_empty();
    let record_on = extra.record_on;
    let seed_impulses = std::mem::take(seed_pair_impulses);
    // A seed reads the carry by proxy index, or the keyed maps when the
    // build found the proxies changed (D-269).
    let seed_keyed = extra.carry.keyed();

    // Narrow phase once per substep; solver iterations reuse these contacts.
    // Speculative admission (D-064): pairs separated by less than one substep
    // of relative travel (plus slack for gravity/solver-injected velocity)
    // enter the buffer with negative penetration (= gap); the solver's
    // separated branch then clamps approach so they arrive exactly touching.
    // Events emit from this pre-solve pass — the exact contact set the old
    // solver saw on iteration 0 — but only once actually penetrating;
    // positive-gap contacts stay silent until touch.
    let speculative_slack = 4.0 * config.linear_slop;
    let wake_threshold = config.sleep_threshold.max(0.0);
    if sleep_enabled
        && (std::mem::take(&mut extra.joined_stale) || extra.joined.len() != pairs.len())
    {
        extra.joined.clear();
        extra.joined.resize(pairs.len(), false);
    }
    if FORKED {
        // NARROW-2: the narrow phase forks a chunk a slot on the step's
        // participants (`D-298`), and this thread consumes each chunk in pair
        // order as soon as it is whole, computing one itself when no
        // participant has taken it. The proxies are the workers' input
        // meanwhile, so the loop's two writes to them, a body woken and a
        // body kept awake, wait in a byte a body until the fork ends; the
        // narrow phase reads neither.
        let mut fork = std::mem::take(&mut extra.fork);
        let chunk = fork.chunk(solver::NARROW_CHUNK, solver::NARROW_CHUNK_FORCED);
        let chunks = pairs.len().div_ceil(chunk);
        let mut slots = std::mem::take(&mut extra.narrow_slots);
        if slots.len() < chunks {
            slots.resize_with(chunks, pool::NarrowSlot::default);
        }
        for slot in &mut slots[..chunks] {
            *slot.done.get_mut() = false;
        }
        let mut flag_store = std::mem::take(&mut extra.loop_flags);
        flag_store.resize(proxies.len(), 0);
        let mut touched_store = std::mem::take(&mut extra.loop_touched);
        #[cfg(test)]
        let narrow_test = extra.narrow_test;
        // CONSUME-1: each contact's slot entry carries what the loop reads of
        // its pair that no pair before it changes, the seeds among them, so
        // the seeds' sources are the participants' input too.
        let reads = solver::NarrowReads {
            sub_dt,
            slack: speculative_slack,
            wake: wake_threshold,
            carry: seed_impulses,
            keyed: seed_keyed,
            friction_on,
        };
        let data = pool::ForkData {
            stage: pool::Stage::Narrow {
                reads,
                chunk,
                chunks,
            },
            proxies: std::mem::take(proxies),
            pairs: std::mem::take(pairs),
            narrow_slots: slots,
            pair_impulses: std::mem::take(pair_impulses),
            pair_tangents: std::mem::take(&mut extra.pair_tangents),
            carry: std::mem::take(&mut extra.carry),
            keyed_impulses: std::mem::take(impulses),
            keyed_tangents: std::mem::take(&mut extra.tangents),
            #[cfg(test)]
            fail_narrow: narrow_test.fail,
            #[cfg(test)]
            claim_delay: narrow_test.claim_delay,
            #[cfg(test)]
            publish_delay: narrow_test.publish_delay,
            #[cfg(test)]
            workers_after: narrow_test.workers_after,
            #[cfg(test)]
            stale_narrow: narrow_test.stale,
            ..Default::default()
        };
        let workers = fork.workers();
        // Tests: the chunks this thread took and waited for, and the wakes and
        // keeps the byte decided.
        let (data, counts) = workers.fork_with(data, |data, _, shared| {
            #[cfg(test)]
            if let Some(claimed) = narrow_test.caller_after {
                let claimed = claimed.min(chunks);
                let waited = std::time::Instant::now();
                while data.next.load(std::sync::atomic::Ordering::Acquire) < claimed
                    && waited.elapsed() < std::time::Duration::from_secs(5)
                {
                    std::thread::yield_now();
                }
            }
            let (px, flags, touched) = (&data.proxies[..], &mut flag_store[..], &mut touched_store);
            #[cfg_attr(not(test), allow(unused_mut))]
            let mut counts = [0usize; 4];
            for k in 0..chunks {
                let slot = &data.narrow_slots[k];
                if !slot.done.load(std::sync::atomic::Ordering::Acquire) {
                    let free = data.next.compare_exchange(
                        k,
                        k + 1,
                        std::sync::atomic::Ordering::Relaxed,
                        std::sync::atomic::Ordering::Relaxed,
                    );
                    if free.is_ok() {
                        solver::narrow_slot(data, k, chunk, &reads);
                        #[cfg(test)]
                        {
                            counts[0] += 1;
                        }
                    } else {
                        pool::wait_slot(slot, shared);
                        #[cfg(test)]
                        {
                            counts[1] += 1;
                        }
                    }
                }
                let computed_chunk = slot
                    .contacts
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                #[cfg(test)]
                solver::assert_narrow_slot(data, k, chunk, &reads, &computed_chunk);
                // The chunk's contacts alone, in pair order (COMPACT), each in
                // its pair's record: what the loop reads of the pair that no
                // pair before it changes (CONSUME-1). A one-way tile's contact
                // the loop leaves out has none: the record's maker read the
                // pair's seed and the bodies' places, which no pair changes.
                for record in computed_chunk.iter() {
                    let pair_index = record.pair as usize;
                    let (a_u, b_u) = (record.a, record.b);
                    let a_idx = a_u as usize;
                    let b_idx = b_u as usize;
                    let contact = record.contact;
                    let bits = record.bits;
                    // Wake test (D-065): a touching contact with real relative motion, or
                    // a speculative gap approached faster than the threshold, wakes the
                    // sleeping side before the solver sees the contact — a bullet wakes
                    // its impact fringe while still a gap away. Resting-speed contacts
                    // leave the sleeper frozen (immovable below), so wake waves damp out
                    // where motion dies instead of sweeping the whole pile.
                    #[cfg(test)]
                    {
                        counts[2] += usize::from(px[b_idx].sleeping && flags[b_idx] & WOKEN != 0);
                    }
                    // `b` sleeps: it slept as the loop started and no pair
                    // before this one woke it. The branches the record holds
                    // read the proxies alone; the island's reads the unions
                    // and the kept bodies the pairs before made.
                    let mut b_asleep =
                        bits & solver::RECORD_B_ASLEEP != 0 && flags[b_idx] & WOKEN == 0;
                    if b_asleep {
                        debug_assert!(!asleep(px, flags, a_idx), "sleeping bodies never initiate");
                        let wakes = if bits & solver::RECORD_A_KINEMATIC != 0 {
                            // A moving kinematic body wakes a sleeper it touches or
                            // closes on at any speed: under the threshold both sides
                            // would stay immovable, the pair would be dropped below and
                            // the kinematic body would pass through. A still one wakes
                            // nothing, as a static body does.
                            bits & solver::RECORD_WAKE_KINEMATIC != 0
                        } else if !kept.is_empty()
                            && island_holds_listed(island_parent, extra, a_u, kept)
                        {
                            // The same wake reaches through the island a moving
                            // kinematic body presses: a sleeper ahead of it would hold
                            // the pressed bodies at inverse mass 0 against the
                            // kinematic body, and they would sink into it.
                            bits & solver::RECORD_WAKE_PRESSED != 0
                        } else {
                            bits & solver::RECORD_WAKE_PLAIN != 0
                        };
                        // A woken body keeps the list: it moves now without its awake
                        // pair flag, so the next refresh repairs it (D-234).
                        if wakes {
                            mark(flags, touched, b_idx, WOKEN);
                            let entry = &mut sleep.entries[b_idx];
                            entry.sleeping = false;
                            entry.timer = 0.0;
                            if record_on {
                                extra.woken.push(b_u);
                            }
                            b_asleep = false;
                        }
                    }
                    debug_assert_eq!(b_asleep, asleep(px, flags, b_idx));
                    // A sleeping side is frozen at inverse mass 0 for this substep.
                    let inv_a = record.inv_a;
                    let inv_b = if b_asleep { 0.0 } else { record.inv_b };
                    let inv_mass_sum = inv_a + inv_b;
                    if inv_mass_sum <= 0.0 {
                        continue;
                    }
                    let approach = record.approach;
                    // The pair's normal and tangent impulses from the substep before,
                    // or, in the first substep after a build, from the carry.
                    let (impulse, seeded_tangent) = (record.impulse, record.tangent);
                    #[cfg(test)]
                    let key = pair_key(px[a_idx].key, px[b_idx].key);
                    #[cfg(test)]
                    if let Some(reference) = reference_impulses.as_ref() {
                        assert_eq!(
                            impulse.to_bits(),
                            reference.get(key).to_bits(),
                            "warm-start diverged"
                        );
                    }
                    let restitution = record.restitution;
                    // A contact bounces only with some restitution and an approach past
                    // the threshold, both fixed here: restitution walks these alone.
                    if !(restitution == 0.0 || approach > -config.restitution_threshold) {
                        extra.bouncing.push(contacts.len() as u32);
                    }
                    contacts.push(ContactConstraint {
                        a: a_u,
                        b: b_u,
                        normal: contact.normal,
                        penetration: contact.penetration,
                        normal_mass: 1.0 / inv_mass_sum,
                        approach,
                        impulse,
                        restitution,
                        inv_a,
                        inv_b,
                        pair_index: record.pair,
                        #[cfg(test)]
                        key,
                    });
                    // The record carries the largest closing speed of a pair in reach
                    // since its last touch.
                    if record_on {
                        let key = pair_key(px[a_idx].key, px[b_idx].key);
                        let carried = extra.record.closing.get(key);
                        extra.contact_closing.push(carried.max(-approach));
                    }
                    // Friction rides beside the contact when both sides have some, and
                    // rolling resistance when a side spins. A spinning side's moment of
                    // inertia is `m r² / 2`, so its rim adds `r² / I = 2 / m` to the
                    // tangent's inverse mass.
                    let (spin_a, spin_b) = if spins_on {
                        (extra.spin_of[a_idx], extra.spin_of[b_idx])
                    } else {
                        (NO_SPIN, NO_SPIN)
                    };
                    if friction_on {
                        let mu = (extra.frictions[a_idx] * extra.frictions[b_idx]).sqrt();
                        if mu > 0.0 {
                            let mut inv_tangent = inv_mass_sum;
                            if spin_a != NO_SPIN {
                                inv_tangent += 2.0 * inv_a;
                            }
                            if spin_b != NO_SPIN {
                                inv_tangent += 2.0 * inv_b;
                            }
                            extra.friction.push(FrictionConstraint {
                                contact: (contacts.len() - 1) as u32,
                                spin_a,
                                spin_b,
                                mu,
                                tangent_mass: 1.0 / inv_tangent,
                                impulse: seeded_tangent,
                            });
                            #[cfg(test)]
                            if seed_impulses && reference_impulses.is_some() {
                                assert_eq!(
                                    seeded_tangent.to_bits(),
                                    reference_tangents.get(key).to_bits(),
                                    "tangent warm-start diverged"
                                );
                            }
                        }
                    }
                    if (spin_a != NO_SPIN || spin_b != NO_SPIN) && !extra.rollings.is_empty() {
                        let k = extra.rollings[a_idx].max(extra.rollings[b_idx]);
                        let radius_of = |slot: u32, inv: f32| {
                            if slot == NO_SPIN || inv == 0.0 {
                                (0.0, 0.0)
                            } else {
                                let radius = extra.spins[slot as usize].radius;
                                (radius, 2.0 * inv / (radius * radius))
                            }
                        };
                        let ((ra, inv_ia), (rb, inv_ib)) =
                            (radius_of(spin_a, inv_a), radius_of(spin_b, inv_b));
                        if k > 0.0 && inv_ia + inv_ib > 0.0 {
                            extra.rolling.push(RollingConstraint {
                                contact: (contacts.len() - 1) as u32,
                                spin_a,
                                spin_b,
                                bound: k * ra.max(rb),
                                mass: 1.0 / (inv_ia + inv_ib),
                                impulse: 0.0,
                            });
                        }
                    }
                    if contact.penetration > 0.0 {
                        // A pair sends its event once a step, in the first substep its
                        // contact penetrates, unless the safety net's clamp sent it
                        // (D-270).
                        let net_side = bits & solver::RECORD_NET_SIDE != 0;
                        let send = extra.sent.send(pair_index, a_u, b_u, net_side);
                        if bits & solver::RECORD_KINEMATIC != 0 {
                            let events = send.then_some(&mut *events);
                            #[cfg(test)]
                            kinematic_touch_flagged(
                                px,
                                flags,
                                touched,
                                events,
                                kept,
                                a_idx,
                                b_idx,
                                &contact,
                                approach,
                                &mut counts[3],
                            );
                            #[cfg(not(test))]
                            kinematic_touch_flagged(
                                px, flags, touched, events, kept, a_idx, b_idx, &contact, approach,
                            );
                            continue;
                        }
                        // Touching contacts between awake dynamic bodies join one island;
                        // islands sleep and re-sleep as a unit (D-065). Without a
                        // kinematic side, `a` is an awake dynamic body.
                        // A pair joins them once: two bodies of one island stay so
                        // until the frame ends, and a union of two such changes no set.
                        if sleep_enabled && bits & solver::RECORD_JOINS != 0 && !b_asleep {
                            let joined = std::mem::replace(&mut extra.joined[pair_index], true);
                            #[cfg(test)]
                            let joined = {
                                if extra.shadow_parent.len() == island_parent.len() {
                                    uf_union(&mut extra.shadow_parent, a_u, b_u);
                                }
                                extra.joins_skipped += usize::from(joined && !extra.join_always);
                                joined && !extra.join_always
                            };
                            // Listed, made after the loop (UNION-OFF).
                            if !joined {
                                extra.unions.push((a_u, b_u));
                            }
                        }
                        if send && let Some(a_entity) = record.a_entity {
                            events.push(CollisionEvent {
                                a: a_entity,
                                b: record.b_entity,
                                normal: contact.normal,
                                penetration: contact.penetration,
                                speed: (-approach).max(0.0),
                                // A body's proxy stands for no tile: it stays
                                // unread.
                                tile: if record.b_entity.is_some() {
                                    None
                                } else {
                                    tile_hit(tiles, bodies, b_idx, &px[b_idx])
                                },
                            });
                        }
                    }
                }
            }
            counts
        });
        *proxies = data.proxies;
        *pairs = data.pairs;
        extra.narrow_slots = data.narrow_slots;
        *pair_impulses = data.pair_impulses;
        extra.pair_tangents = data.pair_tangents;
        extra.carry = data.carry;
        *impulses = data.keyed_impulses;
        extra.tangents = data.keyed_tangents;
        // Forget every pair's impulses, contact or none, before the carry
        // writes the substep's: the state the serial loop's zeroing a pair at
        // a time leaves, and the one the first substep after a build needs
        // (its seeds read the carry, never these). The records above read
        // each contact's own entry alone (COMPACT).
        #[cfg(test)]
        let forget = !narrow_test.unfilled;
        #[cfg(not(test))]
        let forget = true;
        if forget {
            pair_impulses[..pairs.len()].fill(0.0);
            if friction_on {
                extra.pair_tangents[..pairs.len()].fill(0.0);
            }
        }
        // The loop's writes, now that the proxies are the step's again.
        for &body in &touched_store {
            let body = body as usize;
            let bits = std::mem::take(&mut flag_store[body]);
            if bits & WOKEN != 0 {
                proxies[body].sleeping = false;
            }
            if bits & KEPT != 0 {
                proxies[body].kept_awake = true;
            }
        }
        touched_store.clear();
        extra.loop_flags = flag_store;
        extra.loop_touched = touched_store;
        #[cfg(test)]
        {
            let workers = fork.workers();
            workers.narrow_forks += 1;
            workers.caller_claims += counts[0];
            workers.caller_waits += counts[1];
            workers.woken_by_byte += counts[2];
            workers.kept_by_byte += counts[3];
        }
        #[cfg(not(test))]
        let _ = counts;
        extra.fork = fork;
    } else {
        for (pair_index, &(a_u, b_u)) in pairs.iter().enumerate() {
            // Forget a disappearing contact immediately, even if it returns
            // later without a broadphase rebuild.
            let cached_impulse = std::mem::replace(&mut pair_impulses[pair_index], 0.0);
            let cached_tangent = if friction_on {
                std::mem::replace(&mut extra.pair_tangents[pair_index], 0.0)
            } else {
                0.0
            };
            let a_idx = a_u as usize;
            let b_idx = b_u as usize;
            let margin = (proxies[a_idx].velocity - proxies[b_idx].velocity).length() * sub_dt
                + speculative_slack;
            let Some(contact) = narrow_phase(&proxies[a_idx], &proxies[b_idx], margin) else {
                continue;
            };
            // A one-way tile's new contact needs the body's bottom within the
            // slack of its top face; one the pair carried last substep keeps the
            // narrow phase's quarter cell, so a pressed body does not sink
            // through.
            // The pair's normal and tangent impulses from the substep before,
            // or, in the first substep after a build, from the carry.
            let seed = Seed {
                carry: seed_impulses,
                keyed: seed_keyed,
                cached: (cached_impulse, cached_tangent),
                pair: (a_u, b_u),
            };
            if proxies[b_idx].face_mask & FACE_ONE_WAY != 0 {
                let held = seed.impulses(proxies, impulses, extra).0;
                let (a, b) = (&proxies[a_idx], &proxies[b_idx]);
                if held <= 0.0
                    && !one_way_holds(a, a.center, b, b.center, contact.normal, speculative_slack)
                {
                    continue;
                }
            }
            // Wake test (D-065): a touching contact with real relative motion, or
            // a speculative gap approached faster than the threshold, wakes the
            // sleeping side before the solver sees the contact — a bullet wakes
            // its impact fringe while still a gap away. Resting-speed contacts
            // leave the sleeper frozen (immovable below), so wake waves damp out
            // where motion dies instead of sweeping the whole pile.
            if proxies[b_idx].sleeping {
                debug_assert!(!proxies[a_idx].sleeping, "sleeping bodies never initiate");
                let relative = proxies[a_idx].velocity - proxies[b_idx].velocity;
                let wakes = if proxies[a_idx].kinematic {
                    // A moving kinematic body wakes a sleeper it touches or
                    // closes on at any speed: under the threshold both sides
                    // would stay immovable, the pair would be dropped below and
                    // the kinematic body would pass through. A still one wakes
                    // nothing, as a static body does.
                    proxies[a_idx].velocity != Vec2::ZERO
                        && (contact.penetration > 0.0 || relative.dot(contact.normal) < 0.0)
                } else if !kept.is_empty() && island_holds_any(island_parent, a_u, kept) {
                    // The same wake reaches through the island a moving
                    // kinematic body presses: a sleeper ahead of it would hold
                    // the pressed bodies at inverse mass 0 against the
                    // kinematic body, and they would sink into it.
                    contact.penetration > 0.0 || relative.dot(contact.normal) < 0.0
                } else if contact.penetration > 0.0 {
                    relative.length_squared() > wake_threshold * wake_threshold
                } else {
                    relative.dot(contact.normal) < -wake_threshold
                };
                // A woken body keeps the list: it moves now without its awake
                // pair flag, so the next refresh repairs it (D-234).
                if wakes {
                    proxies[b_idx].sleeping = false;
                    let entry = &mut sleep.entries[b_idx];
                    entry.sleeping = false;
                    entry.timer = 0.0;
                    if record_on {
                        extra.woken.push(b_u);
                    }
                }
            }
            // A sleeping side is frozen at inverse mass 0 for this substep.
            let inv_a = proxies[a_idx].inv_mass;
            let inv_b = if proxies[b_idx].sleeping {
                0.0
            } else {
                proxies[b_idx].inv_mass
            };
            let inv_mass_sum = inv_a + inv_b;
            if inv_mass_sum <= 0.0 {
                continue;
            }
            let approach = (proxies[a_idx].velocity - proxies[b_idx].velocity).dot(contact.normal);
            let (impulse, seeded_tangent) = seed.impulses(proxies, impulses, extra);
            #[cfg(test)]
            let key = pair_key(proxies[a_idx].key, proxies[b_idx].key);
            #[cfg(test)]
            if let Some(reference) = reference_impulses.as_ref() {
                assert_eq!(
                    impulse.to_bits(),
                    reference.get(key).to_bits(),
                    "warm-start diverged"
                );
            }
            let restitution = proxies[a_idx].restitution.max(proxies[b_idx].restitution);
            // A contact bounces only with some restitution and an approach past
            // the threshold, both fixed here: restitution walks these alone.
            if !(restitution == 0.0 || approach > -config.restitution_threshold) {
                extra.bouncing.push(contacts.len() as u32);
            }
            contacts.push(ContactConstraint {
                a: a_u,
                b: b_u,
                normal: contact.normal,
                penetration: contact.penetration,
                normal_mass: 1.0 / inv_mass_sum,
                approach,
                impulse,
                restitution,
                inv_a,
                inv_b,
                pair_index: pair_index as u32,
                #[cfg(test)]
                key,
            });
            // The record carries the largest closing speed of a pair in reach
            // since its last touch.
            if record_on {
                let key = pair_key(proxies[a_idx].key, proxies[b_idx].key);
                let carried = extra.record.closing.get(key);
                extra.contact_closing.push(carried.max(-approach));
            }
            // Friction rides beside the contact when both sides have some, and
            // rolling resistance when a side spins. A spinning side's moment of
            // inertia is `m r² / 2`, so its rim adds `r² / I = 2 / m` to the
            // tangent's inverse mass.
            let (spin_a, spin_b) = if spins_on {
                (extra.spin_of[a_idx], extra.spin_of[b_idx])
            } else {
                (NO_SPIN, NO_SPIN)
            };
            if friction_on {
                let mu = (extra.frictions[a_idx] * extra.frictions[b_idx]).sqrt();
                if mu > 0.0 {
                    let mut inv_tangent = inv_mass_sum;
                    if spin_a != NO_SPIN {
                        inv_tangent += 2.0 * inv_a;
                    }
                    if spin_b != NO_SPIN {
                        inv_tangent += 2.0 * inv_b;
                    }
                    extra.friction.push(FrictionConstraint {
                        contact: (contacts.len() - 1) as u32,
                        spin_a,
                        spin_b,
                        mu,
                        tangent_mass: 1.0 / inv_tangent,
                        impulse: seeded_tangent,
                    });
                    #[cfg(test)]
                    if seed_impulses && reference_impulses.is_some() {
                        assert_eq!(
                            seeded_tangent.to_bits(),
                            reference_tangents.get(key).to_bits(),
                            "tangent warm-start diverged"
                        );
                    }
                }
            }
            if (spin_a != NO_SPIN || spin_b != NO_SPIN) && !extra.rollings.is_empty() {
                let k = extra.rollings[a_idx].max(extra.rollings[b_idx]);
                let radius_of = |slot: u32, inv: f32| {
                    if slot == NO_SPIN || inv == 0.0 {
                        (0.0, 0.0)
                    } else {
                        let radius = extra.spins[slot as usize].radius;
                        (radius, 2.0 * inv / (radius * radius))
                    }
                };
                let ((ra, inv_ia), (rb, inv_ib)) =
                    (radius_of(spin_a, inv_a), radius_of(spin_b, inv_b));
                if k > 0.0 && inv_ia + inv_ib > 0.0 {
                    extra.rolling.push(RollingConstraint {
                        contact: (contacts.len() - 1) as u32,
                        spin_a,
                        spin_b,
                        bound: k * ra.max(rb),
                        mass: 1.0 / (inv_ia + inv_ib),
                        impulse: 0.0,
                    });
                }
            }
            if contact.penetration > 0.0 {
                // A pair sends its event once a step, in the first substep its
                // contact penetrates, unless the safety net's clamp sent it
                // (D-270).
                let net_side = !proxies[b_idx].is_dynamic && !proxies[b_idx].kinematic;
                let send = extra.sent.send(pair_index, a_u, b_u, net_side);
                if proxies[a_idx].kinematic || proxies[b_idx].kinematic {
                    let events = send.then_some(&mut *events);
                    kinematic_touch(proxies, events, kept, a_idx, b_idx, &contact, approach);
                    continue;
                }
                // Touching contacts between awake dynamic bodies join one island;
                // islands sleep and re-sleep as a unit (D-065). Without a
                // kinematic side, `a` is an awake dynamic body.
                // A pair joins them once: two bodies of one island stay so
                // until the frame ends, and a union of two such changes no set.
                if sleep_enabled
                    && proxies[b_idx].is_dynamic
                    && !proxies[b_idx].sleeping
                    && proxies[b_idx].entity.is_some()
                {
                    let joined = std::mem::replace(&mut extra.joined[pair_index], true);
                    #[cfg(test)]
                    let joined = {
                        if extra.shadow_parent.len() == island_parent.len() {
                            uf_union(&mut extra.shadow_parent, a_u, b_u);
                        }
                        extra.joins_skipped += usize::from(joined && !extra.join_always);
                        joined && !extra.join_always
                    };
                    if !joined {
                        uf_union(island_parent, a_u, b_u);
                    }
                }
                if send && let Some(a_entity) = proxies[a_idx].entity {
                    events.push(CollisionEvent {
                        a: a_entity,
                        b: proxies[b_idx].entity,
                        normal: contact.normal,
                        penetration: contact.penetration,
                        speed: (-approach).max(0.0),
                        tile: tile_hit(tiles, bodies, b_idx, &proxies[b_idx]),
                    });
                }
            }
        }
    }
    // The forked loop listed its unions: a worker makes them while this
    // thread solves, and the substep's end takes the islands back.
    let unions_lent = FORKED && lend_unions(&mut extra.fork, &mut extra.unions, island_parent);

    // The push record samples its pairs' closing speeds at the build.
    let push_on = !extra.push.reaction.is_empty();
    if push_on {
        extra.push.build(proxies, contacts);
    }

    // Integrate velocities (gravity), then warm start from stored impulses.
    // Each awake body's velocity is kept as the narrow phase saw it: the
    // arrival pass measures what the solve adds against it (D-092).
    // Tile proxies follow the entity proxies and never move: the passes
    // that skip them walk the entity proxies alone.
    // A body falls by its gravity scale; while every scale is 1 the loop
    // reads none.
    arrival.fit(proxies.len());
    let gravity = config.gravity * sub_dt;
    if extra.gravity_scales.is_empty() {
        for (proxy, admitted) in proxies[..bodies]
            .iter_mut()
            .zip(arrival.admitted.iter_mut())
        {
            if proxy.is_dynamic && !proxy.sleeping {
                *admitted = proxy.velocity;
                if proxy.has_velocity {
                    proxy.velocity += gravity;
                }
            }
        }
    } else {
        for ((proxy, admitted), &scale) in proxies[..bodies]
            .iter_mut()
            .zip(arrival.admitted.iter_mut())
            .zip(&extra.gravity_scales)
        {
            if proxy.is_dynamic && !proxy.sleeping {
                *admitted = proxy.velocity;
                if proxy.has_velocity {
                    proxy.velocity += gravity * scale;
                }
            }
        }
    }
    for contact in contacts.iter() {
        if contact.impulse > 0.0 {
            apply_contact_impulse(proxies, contact, contact.normal * contact.impulse);
        }
    }
    for friction in &extra.friction {
        if friction.impulse != 0.0 {
            let contact = &contacts[friction.contact as usize];
            apply_tangent(
                proxies,
                &mut extra.spins,
                contact,
                friction,
                friction.impulse,
            );
        }
    }

    let inv_h = 1.0 / sub_dt;
    let soft = soft_params(config.contact_hertz, config.contact_damping_ratio, sub_dt);
    // Contacts against immovables get the stiffer static softness.
    let soft_static = soft_params(
        2.0 * config.contact_hertz,
        config.contact_damping_ratio,
        sub_dt,
    );

    for _ in 0..config.solver_iterations.max(1) {
        solve_contacts(proxies, contacts, config, soft, soft_static, inv_h, true);
        solve_friction(proxies, &mut extra.spins, contacts, &mut extra.friction);
        solve_rolling(&mut extra.spins, contacts, &mut extra.rolling);
    }

    // Position integration converts the bias velocity into depenetration. A
    // body whose velocity the solve changed by more than the arrival
    // threshold is listed on the way (D-092).
    let arrival_threshold = ARRIVAL_SLOPS * config.linear_slop * inv_h;
    let arrival_threshold_sq = arrival_threshold * arrival_threshold;
    arrival.list.clear();
    for (index, (proxy, admitted)) in proxies[..bodies]
        .iter_mut()
        .zip(arrival.admitted.iter())
        .enumerate()
    {
        if !proxy.is_dynamic || proxy.sleeping {
            // A kinematic body moves by its velocity; no solve changed it,
            // so it is never listed.
            if proxy.kinematic {
                proxy.prev_center = proxy.center;
                proxy.center += proxy.velocity * sub_dt;
            }
            continue;
        }
        if (proxy.velocity - *admitted).length_squared() > arrival_threshold_sq {
            arrival.list.push(index as u32);
        }
        proxy.prev_center = proxy.center;
        let travel = proxy.velocity * sub_dt;
        proxy.center += travel;
    }
    // A spinner turns as it moves; one asleep stays as it was.
    for spin in &mut extra.spins {
        if !proxies[spin.proxy as usize].sleeping {
            spin.angle += spin.angular_velocity * sub_dt;
        }
    }

    // A velocity the solve handed a body is checked against what it reaches
    // from where the substep began, and the move is corrected.
    if !arrival.list.is_empty() {
        arrival_pass(
            config,
            sub_dt,
            proxies,
            grid,
            repair_grid,
            pair_flags,
            layers,
            repaired,
            &mut extra.oversize,
            candidates,
            arrival,
            &mut extra.arrival_reach,
            (record_on || push_on).then_some(&mut extra.touches),
            &mut extra.fork,
        );
    }
    // The record samples each contact's closing speed after the solve and
    // the arrival pass, which catches a body knocked into a contact built
    // while it rested; the arrival pass's clamps are touches, of the push
    // record's pairs too, which samples none here: these velocities carry
    // the solve's bias.
    if record_on {
        for (contact, closing) in contacts.iter().zip(extra.contact_closing.iter_mut()) {
            let approach = (proxies[contact.a as usize].velocity
                - proxies[contact.b as usize].velocity)
                .dot(contact.normal);
            *closing = closing.max(-approach);
        }
        for &touch in &extra.touches {
            extra.record.observe(proxies, bodies, tiles, touch);
        }
    }
    if push_on {
        for &touch in &extra.touches {
            extra.push.clamp(proxies, touch);
        }
    }
    extra.touches.clear();

    // One bias-free relax iteration strips the injected bias energy.
    solve_contacts(proxies, contacts, config, soft, soft_static, inv_h, false);
    solve_friction(proxies, &mut extra.spins, contacts, &mut extra.friction);
    solve_rolling(&mut extra.spins, contacts, &mut extra.rolling);
    // The push record samples again where the relax has stripped the bias,
    // before restitution adds to the same velocities, and its contacts
    // touch as the record's do.
    if push_on {
        extra.push.relax(proxies, contacts);
    }

    // Tests: the list is what a scan of every contact finds now, so no
    // contact's restitution or approach moved since the pair loop listed it.
    #[cfg(test)]
    {
        let scanned: Vec<u32> = contacts
            .iter()
            .enumerate()
            .filter(|(_, contact)| {
                !(contact.restitution == 0.0 || contact.approach > -config.restitution_threshold)
            })
            .map(|(index, _)| index as u32)
            .collect();
        assert_eq!(
            extra.bouncing, scanned,
            "restitution's list left the scan of the contacts"
        );
    }
    apply_restitution(proxies, contacts, &extra.bouncing);

    // A contact that penetrates or that the solve gave an impulse touches;
    // a touch spends its pair's carried speed.
    if record_on {
        for (contact, closing) in contacts.iter().zip(extra.contact_closing.iter_mut()) {
            if contact.penetration > 0.0 || contact.impulse > 0.0 {
                let (a, b, normal) = if proxies[contact.a as usize].kinematic {
                    (contact.b, contact.a, -contact.normal)
                } else {
                    (contact.a, contact.b, contact.normal)
                };
                let touch = TouchObs {
                    a,
                    b,
                    normal,
                    speed: *closing,
                };
                extra.record.observe(proxies, bodies, tiles, touch);
                *closing = 0.0;
            }
        }
        extra
            .record
            .carry(proxies, contacts, &extra.contact_closing);
    }

    // Direct indexed carry between substeps; synchronize the keyed map only
    // at frame end or when a pair rebuild invalidates these indices.
    for contact in contacts.iter() {
        pair_impulses[contact.pair_index as usize] = contact.impulse;
    }
    for friction in &extra.friction {
        let pair = contacts[friction.contact as usize].pair_index as usize;
        extra.pair_tangents[pair] = friction.impulse;
    }
    *impulses_dirty = true;
    #[cfg(test)]
    if let Some(reference) = reference_impulses.as_mut() {
        reference.reset(contacts.len());
        for contact in contacts.iter().filter(|c| c.impulse > 0.0) {
            reference.insert(contact.key, contact.impulse);
        }
        reference_tangents.reset(extra.friction.len());
        for friction in extra.friction.iter().filter(|row| row.impulse != 0.0) {
            reference_tangents.insert(contacts[friction.contact as usize].key, friction.impulse);
        }
    }

    // Safety net: clamp extreme dynamics to first static sweep hit (covers
    // solver-injected velocity a speculative pair admission never saw).
    // Events keep accumulating across substeps; the frame drains them once.
    speculative_pass(
        config,
        proxies,
        bodies,
        layers,
        grid,
        static_grid,
        candidates,
        events,
        &mut extra.sent.found,
        tiles,
        record_on.then_some(&mut extra.touches),
    );
    if record_on {
        for &touch in &extra.touches {
            extra.record.observe(proxies, bodies, tiles, touch);
        }
    }

    // Swept sensors meet the moving bodies along this substep's moves.
    if !extra.swept.is_empty() {
        sweep_sensors(proxies, bodies, layers, sensors, extra, sub_dt);
    }

    // Sum displacement between narrow phases, including the sweep's clamp.
    // This bounds distance from the build center even after direction changes.
    for (proxy, budget) in proxies[..bodies].iter().zip(pair_budgets) {
        if proxy.moves() {
            budget.travel += (proxy.center - proxy.prev_center).length();
        }
    }
    if unions_lent {
        take_unions(&mut extra.fork, &mut extra.unions, island_parent);
    }
    // Tests: the islands are those a union in every substep builds. A step
    // run by hand, outside `physics_step`, has no shadow to compare.
    #[cfg(test)]
    if sleep_enabled && extra.shadow_parent.len() == island_parent.len() {
        for body in 0..island_parent.len() as u32 {
            assert_eq!(
                sleep::uf_find(island_parent, body),
                sleep::uf_find(&mut extra.shadow_parent, body),
                "body {body}'s island left the one every union builds"
            );
        }
    }
    #[cfg(test)]
    if buffers.oracle.is_some() {
        oracle::after_substep(config, sub_dt, buffers);
    }
}

/// Makes the unions the forked pair loop listed (UNION-OFF): lent with the
/// union-find to the first worker, which makes them while this thread
/// solves, at [`sleep::UNION_LEND_MIN`] and over, else here. True when
/// lent: [`take_unions`] takes the union-find back before anything reads
/// it, and a fork before then takes the worker's scratch back first.
#[inline(never)]
fn lend_unions(fork: &mut pool::Fork, unions: &mut Vec<(u32, u32)>, parent: &mut Vec<u32>) -> bool {
    if unions.is_empty() {
        return false;
    }
    if fork.splits(unions.len(), sleep::UNION_LEND_MIN) {
        let workers = fork.workers();
        if let Some(scratch) = workers.scratches.get_mut(1) {
            std::mem::swap(&mut scratch.islands, parent);
            std::mem::swap(&mut scratch.unions, unions);
            workers.lend_first(pool::Stage::Unions);
            return true;
        }
    }
    sleep::apply_unions(parent, unions);
    unions.clear();
    false
}

/// Takes the union-find [`lend_unions`] lent back from the first worker,
/// its unions made, and empties their list.
#[inline(never)]
fn take_unions(fork: &mut pool::Fork, unions: &mut Vec<(u32, u32)>, parent: &mut Vec<u32>) {
    let workers = fork.workers();
    workers.take_lent();
    let scratch = &mut workers.scratches[1];
    std::mem::swap(&mut scratch.islands, parent);
    std::mem::swap(&mut scratch.unions, unions);
    unions.clear();
}

/// [`island_holds_any`] for the forked pair loop, which lists its unions
/// (UNION-OFF): it makes those listed so far first, so the island it reads,
/// and the union-find after the read, are the serial loop's.
#[cold]
#[inline(never)]
fn island_holds_listed(parent: &mut [u32], extra: &mut StepExtra, a: u32, kept: &[u32]) -> bool {
    #[cfg(test)]
    {
        extra.unions_flushed += usize::from(!extra.unions.is_empty());
    }
    sleep::apply_unions(parent, &extra.unions);
    extra.unions.clear();
    island_holds_any(parent, a, kept)
}

/// One sensor's tile pairs, sorted, each with its cell, and what they were
/// found for.
#[derive(Debug, Default)]
struct SensorTiles {
    key: Option<SensorKey>,
    /// The sensor pass that last found or kept them.
    used: u64,
    pairs: Vec<(u128, TileHit)>,
}

/// What a sensor's tile overlaps depend on beside the tiles: the sensor,
/// its box and its mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SensorKey {
    identity: u64,
    center: [u32; 2],
    shape: [u32; 3],
    mask: u32,
}

impl SensorKey {
    fn of(sensor: &IndexEntry) -> Self {
        let shape = match sensor.shape {
            Shape::Aabb { half_extents } => [0, half_extents.x.to_bits(), half_extents.y.to_bits()],
            Shape::Circle { radius } => [1, radius.to_bits(), 0],
        };
        Self {
            identity: sensor.identity,
            center: [sensor.center.x.to_bits(), sensor.center.y.to_bits()],
            shape,
            mask: sensor.mask,
        }
    }
}

/// Each swept sensor's substep share of its step's move against every
/// dynamic and kinematic body whose box over its own substep move meets the
/// sensor's: a body met for the first time this step is noted with its
/// centre where they first touched. A sleeper's move is none. Static
/// bodies and cells wait for the sensor pass, which meets them once.
fn sweep_sensors(
    proxies: &[Proxy],
    bodies: usize,
    layers: &ProxyLayers,
    sensors: &[SensorBody],
    extra: &mut StepExtra,
    sub_dt: f32,
) {
    let StepExtra {
        swept,
        swept_elapsed,
        swept_meets,
        ..
    } = extra;
    for sweep in swept.iter() {
        let sensor = &sensors[sweep.sensor as usize];
        let start = sweep.start + sensor.velocity * *swept_elapsed;
        let motion = sensor.velocity * sub_dt;
        let half = sensor.shape.half_extents();
        let reach = Aabb::new(start, half).union(&Aabb::new(start + motion, half));
        for (index, proxy) in proxies[..bodies].iter().enumerate() {
            if !(proxy.is_dynamic || proxy.kinematic)
                || sensor.layers.mask & layers.of[index].layers == 0
            {
                continue;
            }
            let moved = if proxy.moves() {
                proxy.center - proxy.prev_center
            } else {
                Vec2::ZERO
            };
            let from = proxy.center - moved;
            if !reach.overlaps(&Aabb::new(from, proxy.half_extents()).union(&proxy.world_aabb())) {
                continue;
            }
            let Some(t) = first_overlap(sensor.shape, start, motion, proxy.shape, from, moved)
            else {
                continue;
            };
            let met = swept_meets
                .iter()
                .any(|meet| meet.sensor == sweep.sensor && meet.proxy == index as u32);
            if !met {
                swept_meets.push(SweptMeet {
                    sensor: sweep.sensor,
                    proxy: index as u32,
                    point: from + moved * t,
                });
            }
        }
    }
    *swept_elapsed += sub_dt;
}

/// Tests: the path the sensor pass takes. `Search` is the pass as it stood
/// before it compared its pairs in visit order: every pair searched in the
/// sorted previous pairs, a sensor's candidates gathered into a sorted list,
/// and the pairs sorted and merged every pass. `TrustCursor` is broken on
/// purpose, for a negative control: a pair that is not the cursor's is taken
/// as new without the search.
#[cfg(test)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum SensorPath {
    #[default]
    InOrder,
    Search,
    TrustCursor,
}

/// Tests: what the last sensor pass did.
#[cfg(test)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct SensorStats {
    /// Body pairs found at the cursor.
    in_turn: usize,
    /// Body pairs that took the search of the sorted previous pairs.
    searched: usize,
    /// Searched pairs that moved the cursor up to them.
    caught_up: usize,
    /// The pass kept the last one's sorted pairs whole.
    unchanged: bool,
}

/// How far past the cursor a pair found by the search is looked for among
/// the last pass's visits, so the cursor follows when the pairs before it
/// left.
const SENSOR_CATCH_UP: usize = 8;

/// Sensor pass: each sensor, in gather order, against the bodies it
/// overlaps at the step's final positions, in index order (the spatial
/// index, built here), then the solid cells of the tile cache's grids, in
/// tile order; then each swept sensor's meetings over its step: the bodies
/// its substeps met, in the order met, then the static bodies and the
/// cells its whole move meets. A pair the previous step lacked sends
/// `SensorEntered`, with the other's centre (where a swept sensor first met
/// it, a cell's centre) and a tile's cell; a pair of the previous step this
/// one lacks sends `SensorExited`, in pair order; the step's pairs, sorted,
/// replace the previous ones. A sensor whose key matches the one the last
/// pass kept keeps its tile pairs, drops those of the cells the step's
/// refresh changed and tests those cells alone; the events and the pairs
/// are those a test of every cell gives.
///
/// A pair with a body is old when the sorted previous pairs hold it. The
/// last pass's body pairs are kept in the order it visited them, each of
/// them a previous pair, with a cursor: a pair equal to the cursor's entry
/// is old without a search, and any other pair takes the search, so the
/// answer is the search's in every case. A pass whose body pairs are the
/// last one's in turn, with no sensor's tile pairs rewritten and no sensor
/// swept, has the last pass's sorted pairs, and keeps them without the
/// sort, the merge and the walk for exits.
///
/// Out of line, so a profile counts the whole pass under its name.
#[inline(never)]
fn sensor_pass(world: &World, buffers: &mut PhysicsBuffers) {
    let mut pairs = std::mem::take(&mut buffers.sensor_scratch);
    let mut body_pairs = std::mem::take(&mut buffers.sensor_body_pairs);
    let mut entered = std::mem::take(&mut buffers.sensor_events);
    let mut kept = std::mem::take(&mut buffers.sensor_tiles);
    let mut cells = std::mem::take(&mut buffers.extra.sensor_cells_next);
    let visited = std::mem::take(&mut buffers.extra.sensor_visited);
    let mut fresh = std::mem::take(&mut buffers.extra.sensor_fresh);
    let mut order = std::mem::take(&mut buffers.extra.sensor_order);
    buffers.sensor_passes += 1;
    let pass = buffers.sensor_passes;
    let (replaced, written) = (buffers.tiles.replaced(), buffers.tiles.written_ids());
    #[cfg(test)]
    let path = buffers.extra.sensor_path;
    #[cfg(test)]
    let mut stats = SensorStats::default();
    // The tile pairs stand as the last pass left them until a sensor's are
    // rewritten below: a sensor more or fewer, a swept one, a key that
    // changed, a tile written under one.
    let mut tiles_stand = kept.len() == buffers.sensors.len() && buffers.extra.swept.is_empty();
    kept.resize_with(buffers.sensors.len(), SensorTiles::default);
    fresh.clear();
    fresh.resize(buffers.sensors.len(), false);
    body_pairs.clear();
    let previous = &buffers.sensor_pairs;
    let pair_of = |sensor: u64, other: u64| (u128::from(sensor) << 64) | u128::from(other);
    let swept = &buffers.extra.swept;
    let is_swept = |index: usize| {
        swept
            .binary_search_by_key(&(index as u32), |sweep| sweep.sensor)
            .is_ok()
    };
    // Whether every body pair so far is the last pass's at its own place.
    let mut in_turn = true;
    {
        let kept = &mut kept;
        let fresh = &mut fresh;
        let entered = &mut entered;
        let body_pairs = &mut body_pairs;
        let visited = &visited;
        let in_turn = &mut in_turn;
        #[cfg(test)]
        let stats = &mut stats;
        let mut cursor = 0;
        // Both closures below take the event list and the kept pairs, so
        // they go through cells shared by the three callbacks.
        let entered = std::cell::RefCell::new(entered);
        let kept = std::cell::RefCell::new(kept);
        let tile_pairs_pushed = std::cell::Cell::new(false);
        let tested = SpatialIndex::sensor_overlaps(
            world,
            buffers,
            is_swept,
            |index, sensor| {
                let key = SensorKey::of(sensor);
                let mut kept = kept.borrow_mut();
                let entry = &mut kept[index];
                if entry.key == Some(key) && entry.used + 1 == pass {
                    entry.used = pass;
                    if !(replaced.is_empty() && written.is_empty()) {
                        entry.pairs.retain(|&(pair, cell)| {
                            !replaced.contains(&cell.map)
                                && written.binary_search(&(pair as u64)).is_err()
                        });
                        fresh[index] = true;
                    }
                    true
                } else {
                    entry.key = Some(key);
                    entry.used = pass;
                    entry.pairs.clear();
                    fresh[index] = true;
                    false
                }
            },
            |sensor, other| {
                let pair = pair_of(sensor.identity, other.identity);
                let at = body_pairs.len();
                body_pairs.push(pair);
                #[cfg(test)]
                let at_cursor = path != SensorPath::Search && visited.get(cursor) == Some(&pair);
                #[cfg(not(test))]
                let at_cursor = visited.get(cursor) == Some(&pair);
                let old = if at_cursor {
                    *in_turn &= cursor == at;
                    cursor += 1;
                    #[cfg(test)]
                    {
                        stats.in_turn += 1;
                    }
                    true
                } else {
                    *in_turn = false;
                    #[cfg(test)]
                    let found =
                        path != SensorPath::TrustCursor && previous.binary_search(&pair).is_ok();
                    #[cfg(not(test))]
                    let found = previous.binary_search(&pair).is_ok();
                    #[cfg(test)]
                    {
                        stats.searched += 1;
                    }
                    if found {
                        // An old pair out of turn: the pairs before it left,
                        // so the cursor moves past it where it is near.
                        let from = (cursor + 1).min(visited.len());
                        let to = (from + SENSOR_CATCH_UP).min(visited.len());
                        if let Some(skipped) = visited[from..to].iter().position(|&was| was == pair)
                        {
                            cursor = from + skipped + 1;
                            #[cfg(test)]
                            {
                                stats.caught_up += 1;
                            }
                        }
                    }
                    found
                };
                if !old && let Some(entity) = sensor.entity {
                    entered
                        .borrow_mut()
                        .push(SensorEntered::new(entity, other.entity).with_point(other.center));
                }
            },
            |index, sensor, tile, cell| {
                let pair = pair_of(sensor.identity, tile.identity);
                kept.borrow_mut()[index].pairs.push((pair, cell));
                tile_pairs_pushed.set(true);
                if previous.binary_search(&pair).is_err()
                    && let Some(entity) = sensor.entity
                {
                    entered.borrow_mut().push(
                        SensorEntered::new(entity, None)
                            .with_tile(cell)
                            .with_point(tile.center),
                    );
                }
            },
        );
        tiles_stand &= !tile_pairs_pushed.get();
        #[cfg(test)]
        {
            buffers.sensor_cells = tested;
        }
        #[cfg(not(test))]
        let _ = tested;
    }
    // The swept sensors' meetings: the substeps' bodies, then the static
    // bodies and cells over the whole move, each once.
    let bodies = buffers.bodies;
    for sweep in &buffers.extra.swept {
        let index = sweep.sensor as usize;
        let sensor = &buffers.sensors[index];
        let motion = sensor.center - sweep.start;
        let half = sensor.shape.half_extents();
        let reach = Aabb::new(sweep.start, half).union(&Aabb::new(sensor.center, half));
        let mut meet = |other: u64, entity: Option<Entity>, point: Vec2| {
            let pair = pair_of(sensor.key, other);
            if body_pairs.contains(&pair) {
                return;
            }
            body_pairs.push(pair);
            if previous.binary_search(&pair).is_err() {
                entered.push(SensorEntered::new(sensor.entity, entity).with_point(point));
            }
        };
        for found in &buffers.extra.swept_meets {
            if found.sensor == sweep.sensor {
                let proxy = &buffers.proxies[found.proxy as usize];
                meet(proxy.key, proxy.entity, found.point);
            }
        }
        for (at, proxy) in buffers.proxies[..bodies].iter().enumerate() {
            let fixed = !proxy.is_dynamic && !proxy.kinematic;
            if fixed
                && sensor.layers.mask & buffers.layers.of[at].layers != 0
                && reach.overlaps(&proxy.world_aabb())
                && first_overlap(
                    sensor.shape,
                    sweep.start,
                    motion,
                    proxy.shape,
                    proxy.center,
                    Vec2::ZERO,
                )
                .is_some()
            {
                meet(proxy.key, proxy.entity, proxy.center);
            }
        }
        let entry = &mut kept[index];
        entry.key = None;
        entry.used = pass;
        entry.pairs.clear();
        fresh[index] = true;
        let (min, max) = (reach.min(), reach.max());
        buffers.tiles.cells_in(min, max, |cell| {
            let met = sensor.layers.mask & cell.layers != 0
                && if cell.slope == 0 {
                    first_overlap(
                        sensor.shape,
                        sweep.start,
                        motion,
                        Shape::Aabb {
                            half_extents: cell.half,
                        },
                        cell.center,
                        Vec2::ZERO,
                    )
                } else {
                    let poly = slope::polygon(cell.slope, cell.center, cell.half);
                    first_overlap_slope(sensor.shape, sweep.start, motion, &poly)
                }
                .is_some();
            if met {
                let pair = pair_of(sensor.key, cell.identity);
                entry.pairs.push((pair, cell.cell));
                if previous.binary_search(&pair).is_err() {
                    entered.push(
                        SensorEntered::new(sensor.entity, None)
                            .with_tile(cell.cell)
                            .with_point(cell.center),
                    );
                }
            }
        });
    }
    tiles_stand &= !fresh.contains(&true);
    // The body pairs are the last pass's in turn and no tile pair moved: the
    // sorted pairs and their cells are the last pass's too, and none exits.
    let unchanged = in_turn && body_pairs.len() == visited.len() && tiles_stand;
    #[cfg(test)]
    let unchanged = unchanged && path != SensorPath::Search;
    #[cfg(test)]
    {
        stats.unchanged = unchanged;
        buffers.extra.sensor_stats = stats;
    }
    if unchanged {
        buffers.sensor_scratch = pairs;
        buffers.sensor_body_pairs = body_pairs;
        buffers.sensor_events = entered;
        buffers.sensor_tiles = kept;
        buffers.extra.sensor_cells_next = cells;
        buffers.extra.sensor_visited = visited;
        buffers.extra.sensor_fresh = fresh;
        buffers.extra.sensor_order = order;
        return;
    }
    for (entry, &fresh) in kept.iter_mut().zip(&fresh) {
        if fresh {
            entry.pairs.sort_unstable_by_key(|&(pair, _)| pair);
        }
    }
    // Every pair, sorted: the body pairs merged with each sensor's sorted
    // tile pairs, the sensors in key order, since a pair's high half is its
    // sensor's identity; the tile pairs' cells beside them. The body pairs
    // are sorted in a copy, the last pass's visits' list, which this pass
    // has done with; their visit order is the next pass's.
    let mut sorted = visited;
    sorted.clear();
    sorted.extend_from_slice(&body_pairs);
    sorted.sort_unstable();
    order.clear();
    order.extend(0..kept.len());
    order.sort_unstable_by_key(|&index| buffers.sensors.get(index).map_or(0, |sensor| sensor.key));
    pairs.clear();
    cells.clear();
    let mut bodies = sorted.iter().copied().peekable();
    for &index in &order {
        for &(tile, cell) in &kept[index].pairs {
            while let Some(body) = bodies.next_if(|&body| body < tile) {
                pairs.push(body);
            }
            pairs.push(tile);
            cells.push((tile, cell));
        }
    }
    pairs.extend(bodies);
    // The previous pairs this pass lacks exit, naming their cells.
    let old_cells = &buffers.extra.sensor_cells;
    let exits = &mut buffers.extra.sensor_exits;
    let mut now = pairs.iter().peekable();
    for &pair in previous {
        while now.next_if(|&&next| next < pair).is_some() {}
        if now.peek() == Some(&&pair) {
            continue;
        }
        let other = pair as u64;
        let sensor = key_entity((pair >> 64) as u64);
        exits.push(if other >> 63 == 1 {
            SensorExited::new(sensor, Some(key_entity(other)))
        } else {
            let exit = SensorExited::new(sensor, None);
            match old_cells.binary_search_by_key(&pair, |&(pair, _)| pair) {
                Ok(at) => exit.with_tile(old_cells[at].1),
                Err(_) => exit,
            }
        });
    }
    buffers.extra.sensor_cells_next = std::mem::replace(&mut buffers.extra.sensor_cells, cells);
    buffers.sensor_scratch = std::mem::replace(&mut buffers.sensor_pairs, pairs);
    buffers.sensor_body_pairs = sorted;
    buffers.sensor_events = entered;
    buffers.sensor_tiles = kept;
    buffers.extra.sensor_visited = body_pairs;
    buffers.extra.sensor_fresh = fresh;
    buffers.extra.sensor_order = order;
}

/// A touching contact with a kinematic side; the other is an awake dynamic
/// body, since a pair of immovables never reaches here. Its event names the
/// dynamic body as `a`, pushed along `normal`, and a moving kinematic body
/// keeps that body's island awake for the frame and lists it in `kept`,
/// through which the island wakes the sleepers it reaches. Kinematic bodies
/// join no island.
#[cold]
#[inline(never)]
fn kinematic_touch(
    proxies: &mut [Proxy],
    events: Option<&mut Vec<CollisionEvent>>,
    kept: &mut Vec<u32>,
    a_idx: usize,
    b_idx: usize,
    contact: &Contact,
    approach: f32,
) {
    let (pushed, kinematic, normal) = if proxies[a_idx].kinematic {
        (b_idx, a_idx, -contact.normal)
    } else {
        (a_idx, b_idx, contact.normal)
    };
    if proxies[kinematic].velocity != Vec2::ZERO && !proxies[pushed].kept_awake {
        proxies[pushed].kept_awake = true;
        kept.push(pushed as u32);
    }
    if let (Some(events), Some(entity)) = (events, proxies[pushed].entity) {
        events.push(CollisionEvent {
            a: entity,
            b: proxies[kinematic].entity,
            normal,
            penetration: contact.penetration,
            speed: (-approach).max(0.0),
            tile: None,
        });
    }
}

/// The cell a tile proxy at `index` stands for; `None` for a body's.
fn tile_hit(tiles: &TileCache, bodies: usize, index: usize, proxy: &Proxy) -> Option<TileHit> {
    if proxy.entity.is_some() {
        return None;
    }
    tiles.cell_hit(index - bodies, proxy.center)
}

/// One touch a substep saw, by proxy: `a` the body it pushed along
/// `normal`, as `CollisionEvent` names it, and the pair's closing speed.
#[derive(Debug, Clone, Copy)]
struct TouchObs {
    a: u32,
    b: u32,
    normal: Vec2,
    speed: f32,
}

/// Flat open-addressing map from a 128-bit key to a `u32`.
#[derive(Debug, Default)]
struct KeyIndex {
    keys: Vec<u128>,
    values: Vec<u32>,
    mask: u64,
}

impl KeyIndex {
    /// Clear and size for `expected` insertions at <= 0.5 load factor.
    fn reset(&mut self, expected: usize) {
        let capacity = (expected * 2).next_power_of_two().max(64);
        self.mask = capacity as u64 - 1;
        self.keys.clear();
        self.keys.resize(capacity, u128::MAX);
        self.values.clear();
        self.values.resize(capacity, 0);
    }

    /// Empty the map, keeping its buffers.
    fn clear(&mut self) {
        self.keys.clear();
        self.values.clear();
        self.mask = 0;
    }

    fn slot(&self, key: u128) -> usize {
        let h = (key as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ ((key >> 64) as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        ((h ^ (h >> 29)) & self.mask) as usize
    }

    fn insert(&mut self, key: u128, value: u32) {
        debug_assert!(key != u128::MAX && !self.keys.is_empty());
        let mut i = self.slot(key);
        loop {
            if self.keys[i] == u128::MAX || self.keys[i] == key {
                self.keys[i] = key;
                self.values[i] = value;
                return;
            }
            i = (i + 1) & self.mask as usize;
        }
    }

    fn get(&self, key: u128) -> Option<u32> {
        if self.keys.is_empty() {
            return None;
        }
        let mut i = self.slot(key);
        loop {
            if self.keys[i] == key {
                return Some(self.values[i]);
            }
            if self.keys[i] == u128::MAX {
                return None;
            }
            i = (i + 1) & self.mask as usize;
        }
    }
}

/// A pair's identity in the contact record: its two sides, each an entity
/// key or a tile's identity (its map, layer and cell), smaller first.
fn side_pair(a: u64, b: u64) -> u128 {
    let (lo, hi) = if a < b { (a, b) } else { (b, a) };
    (u128::from(hi) << 64) | u128::from(lo)
}

/// A kinematic proxy's centre, box and layers, hashed, so the record sees
/// one written between steps; 0 for every other kind, which a change wakes
/// or solves.
fn kinematic_state(proxy: &Proxy, layers: Layers) -> u64 {
    if !proxy.kinematic {
        return 0;
    }
    let half = proxy.half_extents();
    [
        proxy.center.x.to_bits(),
        proxy.center.y.to_bits(),
        half.x.to_bits(),
        half.y.to_bits(),
        layers.layers,
        layers.mask,
    ]
    .into_iter()
    .fold(0x243F_6A88_85A3_08D3_u64, |h, word| {
        (h ^ u64::from(word)).wrapping_mul(0x0000_0100_0000_01B3)
    }) | 1
}

/// Whether a proxy is static or a tile: neither dynamic nor kinematic.
fn fixed(proxy: &Proxy) -> bool {
    !proxy.is_dynamic && !proxy.kinematic
}

/// Whether a proxy cannot move in the step: static, a tile, asleep through
/// it, or a kinematic body at rest.
fn immovable(proxy: &Proxy) -> bool {
    (!proxy.is_dynamic && !proxy.kinematic)
        || proxy.sleeping
        || (proxy.kinematic && proxy.velocity == Vec2::ZERO)
}

/// One touching pair of the contact record.
#[derive(Debug, Clone, Copy)]
struct RecordEntry {
    id: u128,
    /// Its sides and normal as its first touching contact named them, and
    /// its tile side's cell.
    a: Entity,
    b: Option<Entity>,
    tile: Option<TileHit>,
    normal: Vec2,
    /// The begin's speed: the largest closing speed of its touches in the
    /// step it began.
    speed: f32,
    /// The record step that last found it touching, and the one it began.
    touched: u64,
    began: u64,
    /// Its sides' keys, a tile's identity for `b` when `b_tile`.
    a_key: u64,
    b_key: u64,
    b_tile: bool,
    /// Where its sides were: a body's proxy index, a tile's ordinal.
    a_at: u32,
    b_at: u32,
    /// Its kinematic sides' [`kinematic_state`].
    a_state: u64,
    b_state: u64,
}

/// The contact record (`ContactBegan`, `ContactEnded`): the pairs touching
/// at the last step's end, in the order they began. A step's touches mark
/// their pairs, a new one beginning; at its end a pair it did not touch ends,
/// unless its sides are both immovable through the step and still where
/// they were, or still overlapping.
#[derive(Debug, Default)]
struct ContactRecord {
    entries: Vec<RecordEntry>,
    /// Each entry's place by its identity.
    index: KeyIndex,
    /// Steps the record has run.
    stamp: u64,
    /// The closing speeds carried from the last substep, by solver pair key:
    /// each pair in reach the largest it had since its last touch, the
    /// nonzero ones.
    closing: ImpulseMap,
    next_closing: ImpulseMap,
    /// Entity proxy indices by key and tile ordinals by identity, built the
    /// first time a step's stored place misses.
    by_key: KeyIndex,
    by_key_built: bool,
    by_identity: KeyIndex,
    by_identity_built: bool,
}

impl ContactRecord {
    /// Forgets every pair and carried speed.
    fn clear(&mut self) {
        self.entries.clear();
        self.index.clear();
        self.closing.clear();
        self.next_closing.clear();
    }

    /// A new step: its touches take a new stamp, and the places are looked up
    /// afresh.
    fn begin_step(&mut self) {
        self.stamp += 1;
        self.by_key_built = false;
        self.by_identity_built = false;
    }

    /// Notes `touch`: its pair touches this step, beginning when the record
    /// does not hold it.
    fn observe(&mut self, proxies: &[Proxy], bodies: usize, tiles: &TileCache, touch: TouchObs) {
        let (pa, pb) = (&proxies[touch.a as usize], &proxies[touch.b as usize]);
        let Some(a) = pa.entity else {
            return;
        };
        let (b_key, b_at, b_tile) = if pb.entity.is_some() {
            (pb.key, touch.b, false)
        } else {
            let ordinal = touch.b as usize - bodies;
            (tiles.ids[ordinal], ordinal as u32, true)
        };
        let id = side_pair(pa.key, b_key);
        let stamp = self.stamp;
        if let Some(at) = self.index.get(id) {
            let entry = &mut self.entries[at as usize];
            entry.touched = stamp;
            if entry.began == stamp {
                entry.speed = entry.speed.max(touch.speed);
            }
            if entry.a_key == pa.key {
                (entry.a_at, entry.b_at) = (touch.a, b_at);
            } else {
                (entry.a_at, entry.b_at) = (b_at, touch.a);
            }
            return;
        }
        if self.index.keys.is_empty() || self.entries.len() * 2 >= self.index.keys.len() {
            self.reindex(self.entries.len() + 1);
        }
        self.index.insert(id, self.entries.len() as u32);
        self.entries.push(RecordEntry {
            id,
            a,
            b: pb.entity,
            tile: if b_tile {
                tiles.cell_hit(b_at as usize, pb.center)
            } else {
                None
            },
            normal: touch.normal,
            speed: touch.speed,
            touched: stamp,
            began: stamp,
            a_key: pa.key,
            b_key,
            b_tile,
            a_at: touch.a,
            b_at,
            a_state: 0,
            b_state: 0,
        });
    }

    /// The map of the entries' places, rebuilt for `expected` of them.
    fn reindex(&mut self, expected: usize) {
        self.index.reset(expected);
        for (at, entry) in self.entries.iter().enumerate() {
            self.index.insert(entry.id, at as u32);
        }
    }

    /// The closing speeds the next substep carries: each contact's still in
    /// reach, the nonzero ones.
    fn carry(&mut self, proxies: &[Proxy], contacts: &[ContactConstraint], closing: &[f32]) {
        let carried = closing.iter().filter(|&&speed| speed > 0.0).count();
        if carried == 0 {
            self.next_closing.clear();
        } else {
            self.next_closing.reset(carried);
            for (contact, &speed) in contacts.iter().zip(closing) {
                if speed > 0.0 {
                    self.next_closing
                        .insert(contact_key(proxies, contact), speed);
                }
            }
        }
        std::mem::swap(&mut self.closing, &mut self.next_closing);
    }

    /// The proxy index of the body keyed `key`, last at `at`.
    fn body(&mut self, proxies: &[Proxy], bodies: usize, key: u64, at: u32) -> Option<usize> {
        let at = at as usize;
        if at < bodies && proxies[at].key == key {
            return Some(at);
        }
        if !self.by_key_built {
            self.by_key.reset(bodies);
            for (index, proxy) in proxies[..bodies].iter().enumerate() {
                self.by_key.insert(u128::from(proxy.key), index as u32);
            }
            self.by_key_built = true;
        }
        self.by_key.get(u128::from(key)).map(|index| index as usize)
    }

    /// The proxy index of the tile of identity `identity`, last ordinal `at`.
    fn tile(&mut self, tiles: &TileCache, bodies: usize, identity: u64, at: u32) -> Option<usize> {
        let at = at as usize;
        if tiles.ids.get(at) == Some(&identity) {
            return Some(bodies + at);
        }
        if !self.by_identity_built {
            self.by_identity.reset(tiles.ids.len());
            for (ordinal, &id) in tiles.ids.iter().enumerate() {
                self.by_identity.insert(u128::from(id), ordinal as u32);
            }
            self.by_identity_built = true;
        }
        self.by_identity
            .get(u128::from(identity))
            .map(|ordinal| bodies + ordinal as usize)
    }

    /// The step's end: a pair it touched and the last did not begins; one it
    /// did not touch ends, unless its sides are both immovable through the
    /// step and neither changed (two static or tile sides: while they
    /// overlap), or they still overlap, or a side is one the last substep
    /// woke, sorted in `woken`, and they still overlap. Begins come in
    /// first-touch order, ends in the record's.
    #[allow(clippy::too_many_arguments)]
    fn finish(
        &mut self,
        proxies: &[Proxy],
        bodies: usize,
        tiles: &TileCache,
        layers: &ProxyLayers,
        woken: &[u32],
        began: &mut Vec<ContactBegan>,
        ended: &mut Vec<ContactEnded>,
    ) {
        let stamp = self.stamp;
        let mut entries = std::mem::take(&mut self.entries);
        let before = entries.len();
        entries.retain_mut(|entry| {
            let ends = |entry: &RecordEntry, ended: &mut Vec<ContactEnded>| {
                ended.push(ContactEnded {
                    a: entry.a,
                    b: entry.b,
                    tile: entry.tile,
                });
            };
            let a = self.body(proxies, bodies, entry.a_key, entry.a_at);
            let b = if entry.b_tile {
                self.tile(tiles, bodies, entry.b_key, entry.b_at)
            } else {
                self.body(proxies, bodies, entry.b_key, entry.b_at)
            };
            let (Some(a), Some(b)) = (a, b) else {
                // A side went: a despawned body or an emptied cell.
                if entry.touched != stamp {
                    ends(entry, ended);
                    return false;
                }
                return true;
            };
            let state = |index: usize| kinematic_state(&proxies[index], layers.of[index]);
            let overlaps = || {
                layers.meet(a, b)
                    && narrow_phase(&proxies[a], &proxies[b], 0.0)
                        .is_some_and(|contact| contact.penetration > 0.0)
            };
            if entry.touched != stamp {
                // A pair the step solved touches only as solved; one it did
                // not keeps touching while its sides stay as they were, or
                // still overlap. A side the last substep woke slept when its
                // pairs were built, so no substep solved its pair: it keeps
                // touching while they overlap.
                if !(immovable(&proxies[a]) && immovable(&proxies[b])) {
                    let woke_late = [a, b]
                        .iter()
                        .any(|&side| woken.binary_search(&(side as u32)).is_ok());
                    if !(woke_late && overlaps()) {
                        ends(entry, ended);
                        return false;
                    }
                } else if ((state(a), state(b)) != (entry.a_state, entry.b_state)
                    || fixed(&proxies[a]) && fixed(&proxies[b]))
                    && !overlaps()
                {
                    // Two fixed sides, a body turned static against its
                    // floor, keep touching while they overlap: no state of
                    // theirs tells a move, and no substep solves them.
                    ends(entry, ended);
                    return false;
                }
                entry.touched = stamp;
            } else if entry.began == stamp {
                began.push(ContactBegan {
                    a: entry.a,
                    b: entry.b,
                    normal: entry.normal,
                    speed: entry.speed,
                    tile: entry.tile,
                });
            }
            entry.a_at = a as u32;
            entry.b_at = if entry.b_tile {
                (b - bodies) as u32
            } else {
                b as u32
            };
            (entry.a_state, entry.b_state) = (state(a), state(b));
            true
        });
        self.entries = entries;
        if self.entries.len() != before {
            self.reindex(self.entries.len());
        }
    }
}

/// The push record ([`take_push`]): what hits bring the kinematic bodies
/// with a mass. A pair of a dynamic body and such a body touches as the
/// contact record's pairs do, an arrival clamp included, and keeps the
/// largest closing speed it had since it came within reach or last touched
/// at a step's end, sampled where the relax has stripped the solve's bias:
/// at each build and after each relax, before restitution. At the step's
/// end a pair that touched and did not at the last begins, adding
/// `m · u / (m + M)` to the kinematic body's push along its first touch's
/// normal into it; a pair that touched clears its speed. A pair the step
/// did not solve, both sides immovable, keeps touching. Its vectors stay
/// empty while no kinematic body has a mass.
#[derive(Debug, Default)]
struct PushRecord {
    /// Each proxy's reaction inverse mass: `1 / M` for a kinematic body
    /// with a mass `M`, 0 for every other, in proxy order; empty while no
    /// kinematic body has one, when the record runs none of the rest.
    reaction: Vec<f32>,
    /// The pairs in reach of the last substep's build or touched this
    /// step, sorted by solver pair key.
    pairs: Vec<PushPair>,
    /// The substep's contacts of those pairs, by index.
    contacts: Vec<u32>,
    /// The keys of the pairs the step touched, in first-touch order.
    touched: Vec<u128>,
    /// The pairs touching at the last step's end, sorted by key; and
    /// scratch for this step's.
    touching: Vec<PushSides>,
    touching_next: Vec<PushSides>,
    /// The step's pushes, parallel to `reaction`.
    step: Vec<Vec2>,
    /// Each kinematic body's push not yet taken, in proxy order, and
    /// scratch.
    kept: Vec<(Entity, Vec2)>,
    kept_next: Vec<(Entity, Vec2)>,
    /// The entity proxies by key, sorted, built when a stored place misses.
    by_key: Vec<(u64, u32)>,
    /// [`apply_radial_impulse`]'s candidates.
    found: Vec<Option<Entity>>,
}

/// A pair of the push record.
#[derive(Debug, Clone, Copy)]
struct PushPair {
    key: u128,
    /// Its largest closing speed since it came within reach or last touched
    /// at a step's end.
    closing: f32,
    /// The last build reached it.
    in_reach: bool,
    /// The step touched it; its sides and the normal into the kinematic
    /// body at its first touch.
    touched: bool,
    sides: PushSides,
    into: Vec2,
}

/// A pair's sides: the dynamic body's and the kinematic body's proxies and
/// keys, where the pair last touched.
#[derive(Debug, Clone, Copy)]
struct PushSides {
    key: u128,
    body: u32,
    kinematic: u32,
    body_key: u64,
    kinematic_key: u64,
}

impl PushRecord {
    /// The place of the pair keyed `key`, inserted untouched with no speed
    /// when missing.
    fn pair(&mut self, key: u128) -> usize {
        match self.pairs.binary_search_by_key(&key, |pair| pair.key) {
            Ok(at) => at,
            Err(at) => {
                self.pairs.insert(
                    at,
                    PushPair {
                        key,
                        closing: 0.0,
                        in_reach: false,
                        touched: false,
                        sides: PushSides {
                            key,
                            body: 0,
                            kinematic: 0,
                            body_key: 0,
                            kinematic_key: 0,
                        },
                        into: Vec2::ZERO,
                    },
                );
                at
            }
        }
    }

    /// The pair's sides from proxy `body`, the dynamic body, and
    /// `kinematic`.
    fn sides(proxies: &[Proxy], key: u128, body: usize, kinematic: usize) -> PushSides {
        PushSides {
            key,
            body: body as u32,
            kinematic: kinematic as u32,
            body_key: proxies[body].key,
            kinematic_key: proxies[kinematic].key,
        }
    }

    /// Notes the first touch this step of the pair at `at`.
    fn touch(&mut self, at: usize, sides: PushSides, into: Vec2) {
        let pair = &mut self.pairs[at];
        if !pair.touched {
            pair.touched = true;
            pair.sides = sides;
            pair.into = into;
            self.touched.push(pair.key);
        }
    }

    /// The build: each contact of a dynamic body and a kinematic body with
    /// a mass comes within reach at its closing speed.
    fn build(&mut self, proxies: &[Proxy], contacts: &[ContactConstraint]) {
        self.contacts.clear();
        for pair in &mut self.pairs {
            pair.in_reach = false;
        }
        for (index, contact) in contacts.iter().enumerate() {
            if self.reaction[contact.a as usize] > 0.0 || self.reaction[contact.b as usize] > 0.0 {
                self.contacts.push(index as u32);
                let at = self.pair(contact_key(proxies, contact));
                let pair = &mut self.pairs[at];
                pair.in_reach = true;
                pair.closing = pair.closing.max(-contact.approach);
            }
        }
    }

    /// An arrival clamp, `touch`, of a dynamic body against a kinematic
    /// body with a mass touches their pair; its speed carries the solve's
    /// bias, so it is not sampled.
    fn clamp(&mut self, proxies: &[Proxy], touch: TouchObs) {
        let (x, y) = (touch.a as usize, touch.b as usize);
        let (body, kinematic, into) = if self.reaction[y] > 0.0 {
            (x, y, -touch.normal)
        } else if self.reaction[x] > 0.0 {
            (y, x, touch.normal)
        } else {
            return;
        };
        if !proxies[body].is_dynamic {
            return;
        }
        let key = pair_key(proxies[x].key, proxies[y].key);
        let at = self.pair(key);
        self.touch(at, Self::sides(proxies, key, body, kinematic), into);
    }

    /// After the relax: each contact's closing speed, then its touch when it
    /// penetrates or the solve gave it an impulse; a pair out of reach that
    /// the step did not touch drops its speed.
    fn relax(&mut self, proxies: &[Proxy], contacts: &[ContactConstraint]) {
        for at in 0..self.contacts.len() {
            let contact = &contacts[self.contacts[at] as usize];
            let (a, b) = (contact.a as usize, contact.b as usize);
            let approach = (proxies[a].velocity - proxies[b].velocity).dot(contact.normal);
            let (body, kinematic, into) = if self.reaction[b] > 0.0 {
                (a, b, -contact.normal)
            } else {
                (b, a, contact.normal)
            };
            let key = contact_key(proxies, contact);
            let place = self.pair(key);
            let pair = &mut self.pairs[place];
            pair.closing = pair.closing.max(-approach);
            if contact.penetration > 0.0 || contact.impulse > 0.0 {
                let sides = Self::sides(proxies, key, body, kinematic);
                self.touch(place, sides, into);
            }
        }
        self.pairs.retain(|pair| pair.in_reach || pair.touched);
    }

    /// The proxy of the entity keyed `key`, last at `at`.
    fn body(&mut self, proxies: &[Proxy], bodies: usize, key: u64, at: u32) -> Option<usize> {
        let at = at as usize;
        if at < bodies && proxies[at].key == key {
            return Some(at);
        }
        if self.by_key.is_empty() {
            self.by_key.extend(
                proxies[..bodies]
                    .iter()
                    .enumerate()
                    .map(|(index, proxy)| (proxy.key, index as u32)),
            );
            self.by_key.sort_unstable();
        }
        self.by_key
            .binary_search_by_key(&key, |&(key, _)| key)
            .ok()
            .map(|found| self.by_key[found].1 as usize)
    }

    /// The step's end: the begins push their kinematic bodies, in
    /// first-touch order; the pairs touching now replace the last step's;
    /// the step's pushes join each kinematic body's untaken one, in proxy
    /// order, a body no longer kinematic with a mass dropping its own.
    fn finish(&mut self, proxies: &[Proxy], bodies: usize) {
        if self.reaction.is_empty() {
            if !(self.pairs.is_empty() && self.touching.is_empty() && self.kept.is_empty()) {
                self.pairs.clear();
                self.touched.clear();
                self.touching.clear();
                self.kept.clear();
            }
            return;
        }
        self.step.clear();
        self.step.resize(self.reaction.len(), Vec2::ZERO);
        self.by_key.clear();
        // A pair the step did not touch keeps touching while both its sides
        // are immovable through the step, so no substep solved it.
        self.touching_next.clear();
        for at in 0..self.touching.len() {
            let sides = self.touching[at];
            let touched = self
                .pairs
                .binary_search_by_key(&sides.key, |pair| pair.key)
                .is_ok_and(|place| self.pairs[place].touched);
            if touched {
                continue;
            }
            let body = self.body(proxies, bodies, sides.body_key, sides.body);
            let kinematic = self.body(proxies, bodies, sides.kinematic_key, sides.kinematic);
            if let (Some(body), Some(kinematic)) = (body, kinematic)
                && immovable(&proxies[body])
                && immovable(&proxies[kinematic])
            {
                self.touching_next
                    .push(Self::sides(proxies, sides.key, body, kinematic));
            }
        }
        for at in 0..self.touched.len() {
            let key = self.touched[at];
            let Ok(place) = self.pairs.binary_search_by_key(&key, |pair| pair.key) else {
                continue;
            };
            let pair = &mut self.pairs[place];
            let begins = self
                .touching
                .binary_search_by_key(&key, |sides| sides.key)
                .is_err();
            let (body, kinematic) = (pair.sides.body as usize, pair.sides.kinematic as usize);
            let (inverse, reaction) = (proxies[body].inv_mass, self.reaction[kinematic]);
            if begins && inverse > 0.0 && reaction > 0.0 {
                self.step[kinematic] +=
                    pair.into * (pair.closing * reaction / (reaction + inverse));
            }
            pair.closing = 0.0;
            pair.touched = false;
            self.touching_next.push(pair.sides);
        }
        self.touched.clear();
        self.pairs.retain(|pair| pair.in_reach);
        self.touching_next.sort_unstable_by_key(|sides| sides.key);
        std::mem::swap(&mut self.touching, &mut self.touching_next);
        self.kept_next.clear();
        for (index, &reaction) in self.reaction[..bodies].iter().enumerate() {
            let Some(entity) = proxies[index].entity.filter(|_| reaction > 0.0) else {
                continue;
            };
            let carried = self
                .kept
                .iter()
                .find(|(owner, _)| *owner == entity)
                .map_or(Vec2::ZERO, |&(_, push)| push);
            self.kept_next.push((entity, carried + self.step[index]));
        }
        std::mem::swap(&mut self.kept, &mut self.kept_next);
    }
}

#[cfg(test)]
#[path = "../../tests/physics/step.rs"]
mod tests;

#[cfg(test)]
#[path = "../../tests/physics/step_oracle.rs"]
mod oracle;
