//! Warm-started soft contact solver (D-063) and the signed-distance narrow
//! phase that admits speculative contacts (D-064).

use super::pairs::pair_key;
use super::pool::ForkData;
use super::slope;
use super::{ContactConstraint, FrictionConstraint, NO_SPIN, Proxy, RollingConstraint, SpinState};
use crate::ecs::Entity;
use crate::physics::PhysicsConfig;
use crate::physics::collision::{
    Aabb, Contact, FACE_ONE_WAY, aabb_vs_aabb_speculative, aabb_vs_circle_speculative,
    circle_vs_circle_speculative,
};
use crate::physics::components::Shape;
use glam::Vec2;

/// Soft-constraint coefficients derived from (hertz, damping ratio, sub_dt).
#[derive(Debug, Clone, Copy)]
pub(super) struct Softness {
    bias_rate: f32,
    mass_scale: f32,
    impulse_scale: f32,
}

pub(super) fn soft_params(hertz: f32, damping_ratio: f32, h: f32) -> Softness {
    // Quarter of the substep rate is the stability ceiling.
    let hertz = hertz.min(0.25 / h);
    if hertz <= 0.0 {
        return Softness {
            bias_rate: 0.0,
            mass_scale: 1.0,
            impulse_scale: 0.0,
        };
    }
    let omega = std::f32::consts::TAU * hertz;
    let a1 = 2.0 * damping_ratio + h * omega;
    let c = h * omega * a1;
    Softness {
        bias_rate: omega / a1,
        mass_scale: c / (1.0 + c),
        impulse_scale: 1.0 / (1.0 + c),
    }
}

/// Apply a contact impulse through the inverse masses captured at contact
/// build; statics and sides asleep at build time carry 0 and never move.
pub(super) fn apply_impulse(proxies: &mut [Proxy], contact: &ContactConstraint, impulse: Vec2) {
    proxies[contact.a as usize].velocity += impulse * contact.inv_a;
    proxies[contact.b as usize].velocity -= impulse * contact.inv_b;
}

/// One Gauss-Seidel pass over the contact buffer. With `use_bias`, deep
/// contacts push out at the soft-constraint rate (capped by max push speed);
/// contacts inside the slop band limit approach instead. The bias-free relax
/// pass reuses the same accumulated impulses.
pub(super) fn solve_contacts(
    proxies: &mut [Proxy],
    contacts: &mut [ContactConstraint],
    config: &PhysicsConfig,
    soft: Softness,
    soft_static: Softness,
    inv_h: f32,
    use_bias: bool,
) {
    for contact in contacts.iter_mut() {
        let a = contact.a as usize;
        let b = contact.b as usize;
        let vn = (proxies[a].velocity - proxies[b].velocity).dot(contact.normal);

        // Separation relative to the slop band; negative = must push out.
        let s = config.linear_slop - contact.penetration;
        let (bias, mass_scale, impulse_scale) = if s > 0.0 {
            // Within slop: allow approach to close the band, never push.
            (s * inv_h, 1.0, 0.0)
        } else if use_bias {
            let softness = if contact.vs_static() {
                soft_static
            } else {
                soft
            };
            (
                (softness.bias_rate * s).max(-config.max_push_speed),
                softness.mass_scale,
                softness.impulse_scale,
            )
        } else {
            (0.0, 1.0, 0.0)
        };

        let raw = -contact.normal_mass * mass_scale * (vn + bias) - impulse_scale * contact.impulse;
        let new_impulse = (contact.impulse + raw).max(0.0);
        let delta = new_impulse - contact.impulse;
        contact.impulse = new_impulse;
        if delta != 0.0 {
            apply_impulse(proxies, contact, contact.normal * delta);
        }
    }
}

/// A contact's tangent: its normal turned a quarter, `(−n.y, n.x)`.
#[inline(always)]
pub(super) fn tangent(normal: Vec2) -> Vec2 {
    Vec2::new(-normal.y, normal.x)
}

/// A tangent impulse `impulse` of `row`'s contact: along the tangent on the
/// two bodies, and on a spinning side's spin, `−2 · impulse · inv_m / r`
/// (its contact point sits `r` from its centre against the normal, its
/// moment of inertia is `m r² / 2`).
#[inline]
pub(super) fn apply_tangent(
    proxies: &mut [Proxy],
    spins: &mut [SpinState],
    contact: &ContactConstraint,
    row: &FrictionConstraint,
    impulse: f32,
) {
    apply_impulse(proxies, contact, tangent(contact.normal) * impulse);
    for (slot, inv) in [(row.spin_a, contact.inv_a), (row.spin_b, contact.inv_b)] {
        if slot != NO_SPIN && inv > 0.0 {
            let spin = &mut spins[slot as usize];
            spin.angular_velocity -= 2.0 * impulse * inv / spin.radius;
        }
    }
}

/// A side's rim speed along its contact's tangent, `r · ω`, which a spin of
/// `slot` subtracts from the tangent relative velocity; 0 for no spin.
#[inline]
fn rim(spins: &[SpinState], slot: u32) -> f32 {
    if slot == NO_SPIN {
        0.0
    } else {
        let spin = &spins[slot as usize];
        spin.radius * spin.angular_velocity
    }
}

/// One Gauss-Seidel pass of Coulomb friction after a normal pass: each
/// constraint's impulse removes its contact's tangent relative velocity, a
/// kinematic side's included and each spinning side's rim speed, its
/// accumulated value within `±mu` times the contact's normal impulse. An
/// empty list does nothing.
pub(super) fn solve_friction(
    proxies: &mut [Proxy],
    spins: &mut [SpinState],
    contacts: &[ContactConstraint],
    friction: &mut [FrictionConstraint],
) {
    for row in friction.iter_mut() {
        let contact = &contacts[row.contact as usize];
        let t = tangent(contact.normal);
        let a = contact.a as usize;
        let b = contact.b as usize;
        let vt = (proxies[a].velocity - proxies[b].velocity).dot(t)
            - rim(spins, row.spin_a)
            - rim(spins, row.spin_b);
        let bound = finite_bound(row.mu * contact.impulse);
        let new_impulse = (row.impulse - row.tangent_mass * vt).clamp(-bound, bound);
        let delta = new_impulse - row.impulse;
        row.impulse = new_impulse;
        if delta != 0.0 {
            apply_tangent(proxies, spins, contact, row, delta);
        }
    }
}

/// A friction or rolling row's bound, its coefficient times the contact's
/// normal impulse: 0 where an overflowed, infinite coefficient meets an
/// impulse of 0, whose NaN would fail the clamp. A contact without normal
/// impulse holds nothing; every other bound passes as it is.
fn finite_bound(bound: f32) -> f32 {
    if bound.is_nan() { 0.0 } else { bound }
}

/// One Gauss-Seidel pass of rolling resistance after the friction pass:
/// each constraint's angular impulse opposes its spinning side's spin
/// relative to the other side's, its accumulated value within `±bound`
/// times the contact's normal impulse. An empty list does nothing.
pub(super) fn solve_rolling(
    spins: &mut [SpinState],
    contacts: &[ContactConstraint],
    rolling: &mut [RollingConstraint],
) {
    let spin_of = |spins: &[SpinState], slot: u32| {
        if slot == NO_SPIN {
            0.0
        } else {
            spins[slot as usize].angular_velocity
        }
    };
    for row in rolling.iter_mut() {
        let contact = &contacts[row.contact as usize];
        let relative = spin_of(spins, row.spin_a) - spin_of(spins, row.spin_b);
        let bound = finite_bound(row.bound * contact.impulse);
        let new_impulse = (row.impulse - row.mass * relative).clamp(-bound, bound);
        let delta = new_impulse - row.impulse;
        row.impulse = new_impulse;
        if delta == 0.0 {
            continue;
        }
        for (slot, inv, sign) in [
            (row.spin_a, contact.inv_a, 1.0),
            (row.spin_b, contact.inv_b, -1.0),
        ] {
            if slot != NO_SPIN && inv > 0.0 {
                let spin = &mut spins[slot as usize];
                spin.angular_velocity += sign * delta * 2.0 * inv / (spin.radius * spin.radius);
            }
        }
    }
}

/// [`masked_contact`] against a slope tile: a box's or a circle's contact
/// with its polygon.
#[cold]
#[inline(never)]
fn slope_contact(
    a: &Proxy,
    a_center: Vec2,
    b: &Proxy,
    b_center: Vec2,
    margin: f32,
) -> Option<Contact> {
    let poly = slope::polygon(b.slope, b_center, b.half_extents());
    match a.shape {
        Shape::Circle { radius } => {
            slope::circle_contact(a_center, radius, &poly, b.face_mask, margin)
        }
        Shape::Aabb { half_extents } => {
            slope::box_contact(a_center, half_extents, &poly, b.face_mask, margin)
        }
    }
}

/// Restitution from the approach velocity stored at contact build; contacts
/// slower than the threshold stay inelastic so piles can settle. `bouncing`
/// names, in contact order, the contacts with some restitution whose
/// approach passes the threshold, which the pair loop found as it built
/// them; the solve has since set their impulses, so that test stays here.
/// Always inlined, as it was while the substep had one compile (`D-298`).
#[inline(always)]
pub(super) fn apply_restitution(
    proxies: &mut [Proxy],
    contacts: &mut [ContactConstraint],
    bouncing: &[u32],
) {
    for &index in bouncing {
        let contact = &mut contacts[index as usize];
        if contact.impulse <= 0.0 {
            continue;
        }
        let a = contact.a as usize;
        let b = contact.b as usize;
        let vn = (proxies[a].velocity - proxies[b].velocity).dot(contact.normal);
        let raw = -contact.normal_mass * (vn + contact.restitution * contact.approach);
        let new_impulse = (contact.impulse + raw).max(0.0);
        let delta = new_impulse - contact.impulse;
        contact.impulse = new_impulse;
        if delta != 0.0 {
            apply_impulse(proxies, contact, contact.normal * delta);
        }
    }
}

/// Signed-distance narrow phase (D-064): separated pairs with a gap under
/// `margin` return contacts with negative penetration for speculative CCD.
/// Always inlined: the substep's pair loop is the hottest loop of the step,
/// and a second caller must not turn it into a call.
#[inline(always)]
pub(super) fn narrow_phase(a: &Proxy, b: &Proxy, margin: f32) -> Option<Contact> {
    narrow_phase_at(a, a.center, b, b.center, margin)
}

/// The pairs a participant takes at a time in a forked narrow phase, and in
/// one the lockstep tests force; and the fewest pairs whose narrow phase runs
/// beside the pair loop (`D-298`).
pub(super) const NARROW_CHUNK: usize = 1024;
pub(super) const NARROW_CHUNK_FORCED: usize = 8;
pub(super) const NARROW_FORK_MIN: usize = 4096;

/// What a forked narrow phase reads beside its proxies and pairs to make a
/// pair's [`NarrowRecord`] (CONSUME-1): the substep's margin terms, its wake
/// threshold (`D-065`), where its seeds come from and whether it has
/// friction.
#[derive(Debug, Clone, Copy)]
pub(super) struct NarrowReads {
    pub(super) sub_dt: f32,
    pub(super) slack: f32,
    /// The substep's wake threshold, at least 0.
    pub(super) wake: f32,
    /// The first substep after a pair build: the seeds read the carry, or
    /// the keyed maps when `keyed` (`D-269`); otherwise each pair's slots.
    pub(super) carry: bool,
    pub(super) keyed: bool,
    /// The frame has friction: a pair's tangent seed is read.
    pub(super) friction_on: bool,
}

/// [`NarrowRecord::bits`]: `b` slept as the pair loop started.
pub(super) const RECORD_B_ASLEEP: u32 = 1;
/// `a` is kinematic.
pub(super) const RECORD_A_KINEMATIC: u32 = 1 << 1;
/// `a` or `b` is kinematic.
pub(super) const RECORD_KINEMATIC: u32 = 1 << 2;
/// The safety net clamps against `b`: it is neither dynamic nor kinematic.
pub(super) const RECORD_NET_SIDE: u32 = 1 << 3;
/// `b` is a dynamic body with an entity, whose island the pair can join.
pub(super) const RECORD_JOINS: u32 = 1 << 4;
/// The wake test's pure branches, read while `b` sleeps: a kinematic `a`'s
/// (moving, and touching or closing), a pressed island's (touching or
/// closing) and the threshold's.
pub(super) const RECORD_WAKE_KINEMATIC: u32 = 1 << 5;
pub(super) const RECORD_WAKE_PRESSED: u32 = 1 << 6;
pub(super) const RECORD_WAKE_PLAIN: u32 = 1 << 7;

/// A pair's contact with every value the substep's pair loop reads of the
/// pair that no pair before it in the loop changes (CONSUME-1): the proxies'
/// masses, restitution, flags and entities, the approach, the seeds and the
/// wake test's pure branches, all read from the fork's proxies, which no
/// participant writes. The loop keeps the reads a pair before can change:
/// whether `b` woke since the loop started, the islands, the kept bodies and
/// the sent flags. A one-way tile's contact the loop leaves out has none.
#[derive(Debug, Clone, Copy)]
pub(super) struct NarrowRecord {
    pub(super) pair: u32,
    pub(super) a: u32,
    pub(super) b: u32,
    /// `RECORD_*` bits.
    pub(super) bits: u32,
    pub(super) contact: Contact,
    /// The closing speed along the normal, `(va − vb) · n`.
    pub(super) approach: f32,
    /// The pair's normal and tangent seeds.
    pub(super) impulse: f32,
    pub(super) tangent: f32,
    /// `a`'s inverse mass, and `b`'s while awake.
    pub(super) inv_a: f32,
    pub(super) inv_b: f32,
    /// The larger restitution of the two.
    pub(super) restitution: f32,
    pub(super) a_entity: Option<Entity>,
    pub(super) b_entity: Option<Entity>,
}

/// A worker's share of a forked narrow phase: the chunks it takes, each
/// computed into its slot.
pub(super) fn narrow_work(data: &ForkData, reads: &NarrowReads, chunk_size: usize, chunks: usize) {
    while let Some(chunk) = claim_narrow(data, chunks) {
        #[cfg(test)]
        {
            assert!(
                data.fail_narrow != Some(chunk),
                "a test's narrow chunk fails"
            );
            if !data.publish_delay.is_zero() {
                std::thread::sleep(data.publish_delay);
            }
        }
        narrow_slot(data, chunk, chunk_size, reads);
    }
}

/// A worker's next narrow chunk. Tests: a slow worker waits before it
/// claims, leaving the chunks to the pair loop's own thread, and a held one
/// waits until that thread has claimed the first ones.
fn claim_narrow(data: &ForkData, chunks: usize) -> Option<usize> {
    #[cfg(test)]
    {
        if let Some(after) = data.workers_after {
            let after = after.min(chunks);
            let waited = std::time::Instant::now();
            while data.next.load(std::sync::atomic::Ordering::Acquire) < after
                && waited.elapsed() < std::time::Duration::from_secs(5)
            {
                std::thread::yield_now();
            }
        }
        if !data.claim_delay.is_zero() {
            std::thread::sleep(data.claim_delay);
        }
    }
    data.take_chunk(chunks)
}

/// Chunk `chunk`'s contacts, the contact the substep's pair loop computes for
/// each of its pairs at the margin it computes, into its slot with its
/// pair's record, then the slot marked whole. A pair without one, or whose
/// one-way tile leaves it out, leaves no entry (COMPACT).
pub(super) fn narrow_slot(data: &ForkData, chunk: usize, chunk_size: usize, reads: &NarrowReads) {
    let (proxies, pairs) = (&data.proxies[..], &data.pairs[..]);
    let slot = &data.narrow_slots[chunk];
    let mut contacts = slot
        .contacts
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    #[cfg(test)]
    let stale = data.stale_narrow;
    #[cfg(not(test))]
    let stale = false;
    if !stale {
        contacts.clear();
    }
    let from = chunk * chunk_size;
    let to = (from + chunk_size).min(pairs.len());
    for (offset, &(a_u, b_u)) in pairs[from..to].iter().enumerate() {
        let (a, b) = (&proxies[a_u as usize], &proxies[b_u as usize]);
        let margin = (a.velocity - b.velocity).length() * reads.sub_dt + reads.slack;
        if let Some(contact) = narrow_phase(a, b, margin)
            && let Some(record) = narrow_record(data, reads, from + offset, (a_u, b_u), contact)
        {
            contacts.push(record);
        }
    }
    drop(contacts);
    slot.done.store(true, std::sync::atomic::Ordering::Release);
}

/// The record of pair `pair`, `(a, b)`, whose contact is `contact`, as the
/// serial pair loop reads it: `None` for a one-way tile's contact the loop
/// leaves out, which needs the body's bottom within the slack of the tile's
/// top unless the pair held an impulse.
#[inline(always)]
fn narrow_record(
    data: &ForkData,
    reads: &NarrowReads,
    pair: usize,
    (a_u, b_u): (u32, u32),
    contact: Contact,
) -> Option<NarrowRecord> {
    let (a, b) = (&data.proxies[a_u as usize], &data.proxies[b_u as usize]);
    // The seeds, as `Seed::impulses` reads them.
    let (impulse, tangent) = if !reads.carry {
        let tangent = if reads.friction_on {
            data.pair_tangents[pair]
        } else {
            0.0
        };
        (data.pair_impulses[pair], tangent)
    } else if reads.keyed {
        let key = pair_key(a.key, b.key);
        (data.keyed_impulses.get(key), data.keyed_tangents.get(key))
    } else {
        data.carry.get(a_u, b_u)
    };
    if b.face_mask & FACE_ONE_WAY != 0
        && impulse <= 0.0
        && !one_way_holds(a, a.center, b, b.center, contact.normal, reads.slack)
    {
        return None;
    }
    let relative = a.velocity - b.velocity;
    let mut bits = 0;
    if b.sleeping {
        bits |= RECORD_B_ASLEEP;
        let closing = contact.penetration > 0.0 || relative.dot(contact.normal) < 0.0;
        if a.velocity != Vec2::ZERO && closing {
            bits |= RECORD_WAKE_KINEMATIC;
        }
        if closing {
            bits |= RECORD_WAKE_PRESSED;
        }
        let plain = if contact.penetration > 0.0 {
            relative.length_squared() > reads.wake * reads.wake
        } else {
            relative.dot(contact.normal) < -reads.wake
        };
        if plain {
            bits |= RECORD_WAKE_PLAIN;
        }
    }
    if a.kinematic {
        bits |= RECORD_A_KINEMATIC;
    }
    if a.kinematic || b.kinematic {
        bits |= RECORD_KINEMATIC;
    }
    if !b.is_dynamic && !b.kinematic {
        bits |= RECORD_NET_SIDE;
    }
    if b.is_dynamic && b.entity.is_some() {
        bits |= RECORD_JOINS;
    }
    Some(NarrowRecord {
        pair: pair as u32,
        a: a_u,
        b: b_u,
        bits,
        contact,
        approach: relative.dot(contact.normal),
        impulse,
        tangent,
        inv_a: a.inv_mass,
        inv_b: b.inv_mass,
        restitution: a.restitution.max(b.restitution),
        a_entity: a.entity,
        b_entity: b.entity,
    })
}

/// Tests: chunk `chunk`'s records as the serial pair loop reads its pairs,
/// computed again from the fork's buffers, which no participant writes, a
/// pair at a time with the serial loop's own expressions: `slot` must hold
/// each contact the loop keeps, with its pair's values bit for bit, and no
/// other entry, in pair order. The pair loop asserts every chunk it consumes
/// against it (`D-342`'s reference).
#[cfg(test)]
pub(super) fn assert_narrow_slot(
    data: &ForkData,
    chunk: usize,
    chunk_size: usize,
    reads: &NarrowReads,
    slot: &[NarrowRecord],
) {
    let (proxies, pairs) = (&data.proxies[..], &data.pairs[..]);
    let from = chunk * chunk_size;
    let to = (from + chunk_size).min(pairs.len());
    let entity_bits = |entity: Option<Entity>| {
        entity.map_or([0, 0, 0], |entity| [1, entity.index, entity.generation])
    };
    let row = |r: &NarrowRecord| {
        let [ah, ai, ag] = entity_bits(r.a_entity);
        let [bh, bi, bg] = entity_bits(r.b_entity);
        [
            r.pair,
            r.a,
            r.b,
            r.bits,
            r.contact.normal.x.to_bits(),
            r.contact.normal.y.to_bits(),
            r.contact.penetration.to_bits(),
            r.approach.to_bits(),
            r.impulse.to_bits(),
            r.tangent.to_bits(),
            r.inv_a.to_bits(),
            r.inv_b.to_bits(),
            r.restitution.to_bits(),
            ah,
            ai,
            ag,
            bh,
            bi,
            bg,
        ]
    };
    let flag = |on: bool, bit: u32| if on { bit } else { 0 };
    let mut want = Vec::new();
    for (index, &(a_u, b_u)) in pairs.iter().enumerate().take(to).skip(from) {
        let (a, b) = (&proxies[a_u as usize], &proxies[b_u as usize]);
        let margin = (a.velocity - b.velocity).length() * reads.sub_dt + reads.slack;
        let Some(contact) = narrow_phase(a, b, margin) else {
            continue;
        };
        let cached = (
            data.pair_impulses[index],
            if reads.friction_on {
                data.pair_tangents[index]
            } else {
                0.0
            },
        );
        let seed = if !reads.carry {
            cached
        } else if reads.keyed {
            let key = pair_key(a.key, b.key);
            (data.keyed_impulses.get(key), data.keyed_tangents.get(key))
        } else {
            data.carry.get(a_u, b_u)
        };
        if b.face_mask & FACE_ONE_WAY != 0
            && seed.0 <= 0.0
            && !one_way_holds(a, a.center, b, b.center, contact.normal, reads.slack)
        {
            continue;
        }
        let relative = a.velocity - b.velocity;
        let mut bits = 0;
        if b.sleeping {
            bits |= RECORD_B_ASLEEP;
            let kinematic_wakes = a.velocity != Vec2::ZERO
                && (contact.penetration > 0.0 || relative.dot(contact.normal) < 0.0);
            let pressed_wakes = contact.penetration > 0.0 || relative.dot(contact.normal) < 0.0;
            let plain_wakes = if contact.penetration > 0.0 {
                relative.length_squared() > reads.wake * reads.wake
            } else {
                relative.dot(contact.normal) < -reads.wake
            };
            bits |= flag(kinematic_wakes, RECORD_WAKE_KINEMATIC)
                | flag(pressed_wakes, RECORD_WAKE_PRESSED)
                | flag(plain_wakes, RECORD_WAKE_PLAIN);
        }
        bits |= flag(a.kinematic, RECORD_A_KINEMATIC)
            | flag(a.kinematic || b.kinematic, RECORD_KINEMATIC)
            | flag(!b.is_dynamic && !b.kinematic, RECORD_NET_SIDE)
            | flag(b.is_dynamic && b.entity.is_some(), RECORD_JOINS);
        want.push(row(&NarrowRecord {
            pair: index as u32,
            a: a_u,
            b: b_u,
            bits,
            contact,
            approach: (a.velocity - b.velocity).dot(contact.normal),
            impulse: seed.0,
            tangent: seed.1,
            inv_a: a.inv_mass,
            inv_b: b.inv_mass,
            restitution: a.restitution.max(b.restitution),
            a_entity: a.entity,
            b_entity: b.entity,
        }));
    }
    let got: Vec<_> = slot.iter().map(row).collect();
    assert!(
        got == want,
        "narrow chunk {chunk}'s slot left its pairs' contacts: {} entries, {} contacts",
        got.len(),
        want.len()
    );
}

/// `narrow_phase` with the two bodies placed at `a_center` and `b_center`.
/// A one-way tile `b` gives a contact only from above: one pushing `a` up
/// with its bottom at most a quarter cell below the tile's top face.
#[inline(always)]
pub(super) fn narrow_phase_at(
    a: &Proxy,
    a_center: Vec2,
    b: &Proxy,
    b_center: Vec2,
    margin: f32,
) -> Option<Contact> {
    let contact = masked_contact(a, a_center, b, b_center, margin)?;
    if b.face_mask & FACE_ONE_WAY != 0
        && !one_way_holds(
            a,
            a_center,
            b,
            b_center,
            contact.normal,
            0.5 * b.half_extents().y,
        )
    {
        return None;
    }
    Some(contact)
}

/// Whether the one-way tile `b` at `b_center` holds `a` at `a_center` with a
/// contact along `normal`: one pushing it up, its bottom at most `depth`
/// below the tile's top face.
#[inline(always)]
pub(super) fn one_way_holds(
    a: &Proxy,
    a_center: Vec2,
    b: &Proxy,
    b_center: Vec2,
    normal: Vec2,
    depth: f32,
) -> bool {
    let bottom = a_center.y + a.half_extents().y;
    let top = b_center.y - b.half_extents().y;
    normal.y < 0.0 && bottom <= top + depth
}

/// The signed-distance contact of `a` at `a_center` against `b` at
/// `b_center`, a tile by its face mask and a slope tile by its polygon.
#[inline(always)]
fn masked_contact(
    a: &Proxy,
    a_center: Vec2,
    b: &Proxy,
    b_center: Vec2,
    margin: f32,
) -> Option<Contact> {
    if b.slope != 0 {
        return slope_contact(a, a_center, b, b_center, margin);
    }
    match (a.shape, b.shape) {
        (
            Shape::Aabb {
                half_extents: ha, ..
            },
            Shape::Aabb {
                half_extents: hb, ..
            },
        ) => aabb_vs_aabb_speculative(
            &Aabb::new(a_center, ha),
            &Aabb::new(b_center, hb),
            b.face_mask,
            margin,
        ),
        (Shape::Circle { radius: ra }, Shape::Circle { radius: rb }) => {
            circle_vs_circle_speculative(a_center, ra, b_center, rb, margin)
        }
        (Shape::Aabb { half_extents }, Shape::Circle { radius }) => aabb_vs_circle_speculative(
            &Aabb::new(a_center, half_extents),
            b_center,
            radius,
            a.face_mask,
            margin,
        ),
        (Shape::Circle { radius }, Shape::Aabb { half_extents }) => {
            // Helper returns AABB escape normal; circle needs the opposite.
            aabb_vs_circle_speculative(
                &Aabb::new(b_center, half_extents),
                a_center,
                radius,
                b.face_mask,
                margin,
            )
            .map(|c| Contact {
                normal: -c.normal,
                penetration: c.penetration,
            })
        }
    }
}
