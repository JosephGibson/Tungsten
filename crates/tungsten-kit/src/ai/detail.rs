//! The level of detail and the one queue (redo 8.14's first plan, §2.4): a
//! member's band by its distance to the view, near or far, a far one
//! looking, rechecking and searching again less often; and one queue of the
//! AI's deferred work in four lanes, each lane served near before far, then
//! oldest first, then by the World's order, under a step cap a game may
//! set.

use std::collections::VecDeque;

use tungsten_core::{Entity, World};

use super::mind::MindBudget;
use super::neighbours::Neighbours;
use crate::nav::grid::NavBudget;

/// The queue's system: its step counted and, under a cap, the step's shares
/// set, first among the AI's in the tick phase.
pub const AI_QUEUE: &str = "ai_queue";

/// The restore hook's name: a restore empties the lanes.
pub(crate) const RESTORE_HOOK: &str = "kit.ai_queue";

/// How far from the view a member stands, as the neighbour index's build
/// last read it: near (within [`AiDetail::near`] of the view, or no view,
/// or no [`AiDetail`]) or far.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum AiBand {
    /// Near the view: full rates.
    #[default]
    Near,
    /// Past the view's reach: a perceiver's looks, a mind's rechecks and a
    /// navigator's searches for a moving goal [`AiDetail::slow`] times
    /// rarer.
    Far,
}

/// The level of detail, a resource a game inserts (none by default): a
/// member is near within `near` px of the view's edge (0 inside it) and far
/// past `near + hold`, keeping its band between, so one at the edge does
/// not flicker; a far one's looks and a moving goal's repaths `slow` times
/// rarer, and a far bodied mind rechecks at its entry's `recheck.far`.
/// Without it every member is near.
///
/// ```
/// use tungsten_kit::AiDetail;
///
/// let detail = AiDetail::new().with_near(200.0).with_slow(2);
/// assert_eq!((detail.near(), detail.hold(), detail.slow()), (200.0, 64.0, 2));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AiDetail {
    near: f32,
    hold: f32,
    slow: u32,
}

impl Default for AiDetail {
    fn default() -> Self {
        Self {
            near: 160.0,
            hold: 64.0,
            slow: 4,
        }
    }
}

impl AiDetail {
    /// The defaults: near within 160 px of the view, a 64 px hold and far
    /// work four times rarer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Near within `near` px of the view's edge.
    ///
    /// # Panics
    ///
    /// When `near` is not finite and at least 0.
    #[must_use]
    pub fn with_near(mut self, near: f32) -> Self {
        assert!(
            near.is_finite() && near >= 0.0,
            "AiDetail::with_near: near must be finite and >= 0 (got {near})"
        );
        self.near = near;
        self
    }

    /// A member between `near` and `near + hold` keeps its band.
    ///
    /// # Panics
    ///
    /// When `hold` is not finite and at least 0.
    #[must_use]
    pub fn with_hold(mut self, hold: f32) -> Self {
        assert!(
            hold.is_finite() && hold >= 0.0,
            "AiDetail::with_hold: hold must be finite and >= 0 (got {hold})"
        );
        self.hold = hold;
        self
    }

    /// A far look's interval and a moving goal's repath `slow` times longer.
    ///
    /// # Panics
    ///
    /// When `slow` is 0.
    #[must_use]
    pub fn with_slow(mut self, slow: u32) -> Self {
        assert!(slow >= 1, "AiDetail::with_slow: slow must be at least 1");
        self.slow = slow;
        self
    }

    /// Px past the view's edge a near member stands within.
    #[must_use]
    pub fn near(&self) -> f32 {
        self.near
    }

    /// Px past `near` a member keeps its band within.
    #[must_use]
    pub fn hold(&self) -> f32 {
        self.hold
    }

    /// How many times rarer a far member's work is.
    #[must_use]
    pub fn slow(&self) -> u32 {
        self.slow
    }

    /// The band of a member `distance` px from the view, from `last` (none
    /// for a new member).
    pub(crate) fn band(&self, distance: f32, last: Option<AiBand>) -> AiBand {
        if distance <= self.near {
            AiBand::Near
        } else if distance > self.near + self.hold {
            AiBand::Far
        } else {
            last.unwrap_or(AiBand::Far)
        }
    }
}

/// `entity`'s band as the step's neighbour index read it: near for a
/// non-member, without [`AiDetail`] and without a view.
#[must_use]
pub fn ai_band(world: &World, entity: Entity) -> AiBand {
    world
        .get_resource::<Neighbours>()
        .map_or(AiBand::Near, |index| index.band_of(entity))
}

/// How many times rarer `entity`'s work is: [`AiDetail::slow`] when far, 1
/// otherwise.
pub(crate) fn slowed(world: &World, entity: Entity) -> f32 {
    match (world.get_resource::<AiDetail>(), ai_band(world, entity)) {
        (Some(detail), AiBand::Far) => detail.slow as f32,
        _ => 1.0,
    }
}

/// [`slowed`] for each of `entities`, `out[at]` for `entities[at]`, with
/// [`AiDetail`] and the neighbour index read once: `out` left empty without
/// either, where every factor is 1. A pass reads its factors from `out`
/// while nothing it does moves a band or the detail.
pub(crate) fn slowed_each(world: &World, entities: &[Entity], out: &mut Vec<f32>) {
    out.clear();
    let (Some(detail), Some(index)) = (
        world.get_resource::<AiDetail>(),
        world.get_resource::<Neighbours>(),
    ) else {
        return;
    };
    let slow = detail.slow as f32;
    out.extend(entities.iter().map(|&entity| match index.band_of(entity) {
        AiBand::Far => slow,
        AiBand::Near => 1.0,
    }));
}

/// The reference for a factor [`slowed_each`] read at a pass's start:
/// [`slowed`] at its use, asserted equal (`D-342`).
#[cfg(test)]
pub(crate) fn check_slowed(world: &World, entity: Entity, slow: f32) {
    assert_eq!(
        slow,
        slowed(world, entity),
        "the pass's slow factor for {entity:?} differs from slowed's"
    );
}

/// The AI's deferred work, a lane of [`AiQueue`] each, in lane order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AiWork {
    /// A perceiver's look past the step's room.
    Look,
    /// A mind's choice.
    Choice,
    /// A navigator's search.
    Search,
    /// An influence layer's refresh.
    Refresh,
}

impl AiWork {
    /// Every lane, in lane order.
    pub const ALL: [AiWork; 4] = [
        AiWork::Look,
        AiWork::Choice,
        AiWork::Search,
        AiWork::Refresh,
    ];

    fn lane(self) -> usize {
        self as usize
    }
}

/// The AI's step cap and the budgets of the lanes no other resource
/// bounds, a resource the AI's plugins insert: no cap by default, so each
/// lane serves up to its own budget a step ([`MindBudget`]'s choices,
/// [`NavBudget`]'s searches, and here looks and refreshes, unbounded by
/// default). Under a cap the step's work is split among the lanes by what
/// waits at its start.
///
/// ```
/// use tungsten_kit::AiBudget;
///
/// assert_eq!(AiBudget::default().cap(), None);
/// let budget = AiBudget::new().with_cap(24).with_looks(16);
/// assert_eq!((budget.cap(), budget.looks(), budget.refreshes()), (Some(24), Some(16), None));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AiBudget {
    cap: Option<u32>,
    looks: Option<u32>,
    refreshes: Option<u32>,
}

impl AiBudget {
    /// No cap and no budget of looks or refreshes.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// At most `cap` pieces of the AI's deferred work a step, all lanes
    /// together.
    ///
    /// # Panics
    ///
    /// When `cap` is 0.
    #[must_use]
    pub fn with_cap(mut self, cap: u32) -> Self {
        assert!(cap >= 1, "AiBudget::with_cap: cap must be at least 1");
        self.cap = Some(cap);
        self
    }

    /// At most `looks` looks a step.
    ///
    /// # Panics
    ///
    /// When `looks` is 0.
    #[must_use]
    pub fn with_looks(mut self, looks: u32) -> Self {
        assert!(looks >= 1, "AiBudget::with_looks: looks must be at least 1");
        self.looks = Some(looks);
        self
    }

    /// At most `refreshes` influence refreshes a step.
    ///
    /// # Panics
    ///
    /// When `refreshes` is 0.
    #[must_use]
    pub fn with_refreshes(mut self, refreshes: u32) -> Self {
        assert!(
            refreshes >= 1,
            "AiBudget::with_refreshes: refreshes must be at least 1"
        );
        self.refreshes = Some(refreshes);
        self
    }

    /// The step cap, if any.
    #[must_use]
    pub fn cap(&self) -> Option<u32> {
        self.cap
    }

    /// The looks a step, if bounded.
    #[must_use]
    pub fn looks(&self) -> Option<u32> {
        self.looks
    }

    /// The refreshes a step, if bounded.
    #[must_use]
    pub fn refreshes(&self) -> Option<u32> {
        self.refreshes
    }
}

/// Whose a piece of work is: an entity's, or an influence layer's
/// refresh by the layer's serial.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Subject {
    Entity(Entity),
    Layer(u32),
}

impl Subject {
    /// Its tiebreak after the key: an entity's index, a layer's serial.
    fn id(self) -> u32 {
        match self {
            Subject::Entity(entity) => entity.id(),
            Subject::Layer(serial) => serial,
        }
    }
}

/// One piece of waiting work: whose, the step it began waiting and its
/// place in the World's order, its band read when its lane is served.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Work {
    subject: Subject,
    since: u64,
    key: (bool, u64),
    band: AiBand,
}

/// The one queue of the AI's deferred work (redo 8.14's first plan), a
/// resource the AI's plugins insert: a lane a kind of [`AiWork`], each
/// served by its own system's pass near before far, then oldest first,
/// then by the World's order, up to the lane's budget a step or, under
/// [`AiBudget::cap`], its share of the cap. Not saved: a restore empties
/// it and the work falls due again.
#[derive(Debug, Default)]
pub struct AiQueue {
    lanes: [VecDeque<Work>; 4],
    served: [u64; 4],
    /// Steps counted by [`AI_QUEUE`].
    step: u64,
    /// The step's shares under a cap.
    shares: Option<[u32; 4]>,
    /// The lane the remainder starts at the next capped step.
    turn: usize,
}

impl AiQueue {
    /// The pieces of `work` waiting.
    #[must_use]
    pub fn waiting(&self, work: AiWork) -> usize {
        self.lanes[work.lane()].len()
    }

    /// The pieces of `work` served since the queue was made, cumulative.
    #[must_use]
    pub fn served(&self, work: AiWork) -> u64 {
        self.served[work.lane()]
    }

    /// `entity`'s `work` waits from this step.
    pub(crate) fn push(&mut self, work: AiWork, entity: Entity, key: (bool, u64)) {
        let since = self.step;
        self.lanes[work.lane()].push_back(Work {
            subject: Subject::Entity(entity),
            since,
            key,
            band: AiBand::Near,
        });
    }

    /// The next of `work`'s waiting, in the lane's order.
    pub(crate) fn pop(&mut self, work: AiWork) -> Option<Entity> {
        let lane = &mut self.lanes[work.lane()];
        while let Some(piece) = lane.pop_front() {
            if let Subject::Entity(entity) = piece.subject {
                return Some(entity);
            }
        }
        None
    }

    /// The refresh of the influence layer of serial `serial` waits from
    /// this step, in the [`AiWork::Refresh`] lane, near, keyed by `place`.
    pub(crate) fn push_layer(&mut self, serial: u32, place: u64) {
        let since = self.step;
        self.lanes[AiWork::Refresh.lane()].push_back(Work {
            subject: Subject::Layer(serial),
            since,
            key: (false, place),
            band: AiBand::Near,
        });
    }

    /// The waiting refreshes kept to the layers whose serials `live`
    /// passes: a layer made again or gone has none waiting.
    pub(crate) fn keep_layers(&mut self, live: impl Fn(u32) -> bool) {
        self.lanes[AiWork::Refresh.lane()].retain(|piece| match piece.subject {
            Subject::Layer(serial) => live(serial),
            Subject::Entity(_) => true,
        });
    }

    /// The serial of the next layer whose refresh waits.
    pub(crate) fn pop_layer(&mut self) -> Option<u32> {
        let lane = &mut self.lanes[AiWork::Refresh.lane()];
        while let Some(piece) = lane.pop_front() {
            if let Subject::Layer(serial) = piece.subject {
                return Some(serial);
            }
        }
        None
    }

    /// `count` pieces of `work` served.
    pub(crate) fn count(&mut self, work: AiWork, count: u32) {
        self.served[work.lane()] += u64::from(count);
    }

    /// How much of `work` a pass may serve this step: its share under a
    /// cap, else `budget` (`None`: unbounded).
    pub(crate) fn allowance(&self, work: AiWork, budget: Option<u32>) -> Option<u32> {
        match self.shares {
            Some(shares) => Some(shares[work.lane()]),
            None => budget,
        }
    }
}

/// `work`'s lane sorted near before far, then oldest first, then by the
/// World's order, its bands read from the step's index; without
/// [`AiDetail`] every piece is near and its lane is already in that order.
pub(crate) fn order_lane(world: &mut World, work: AiWork) {
    if !world.has_resource::<AiDetail>() {
        return;
    }
    let Some(queue) = world.get_resource_mut::<AiQueue>() else {
        return;
    };
    if queue.lanes[work.lane()].len() < 2 {
        return;
    }
    let mut lane = std::mem::take(&mut queue.lanes[work.lane()]);
    for piece in &mut lane {
        piece.band = match piece.subject {
            Subject::Entity(entity) => ai_band(world, entity),
            Subject::Layer(_) => AiBand::Near,
        };
    }
    lane.make_contiguous()
        .sort_unstable_by_key(|piece| (piece.band, piece.since, piece.key, piece.subject.id()));
    world.resource_mut::<AiQueue>().lanes[work.lane()] = lane;
}

/// The cap's split among the lanes at a step's start: by `waiting` (each
/// counted at most its lane's budget), in proportion when that exceeds the
/// cap, the remainder one at a time in lane order from `turn`; else the
/// waiting work in full and the rest in lane order, up to each budget, for
/// work falling due during the step.
pub(crate) fn split(
    cap: u32,
    waiting: [usize; 4],
    budgets: [Option<u32>; 4],
    turn: usize,
) -> [u32; 4] {
    let wants: [u32; 4] = std::array::from_fn(|lane| {
        let waiting = u32::try_from(waiting[lane]).unwrap_or(u32::MAX);
        budgets[lane].map_or(waiting, |budget| waiting.min(budget))
    });
    let total: u64 = wants.iter().map(|&want| u64::from(want)).sum();
    let mut shares = [0_u32; 4];
    if total > u64::from(cap) {
        for lane in 0..4 {
            // Floor of the lane's part of the cap: under it, a u32.
            shares[lane] = (u64::from(cap) * u64::from(wants[lane]) / total) as u32;
        }
        let mut left = cap - shares.iter().sum::<u32>();
        let mut lane = turn % 4;
        while left > 0 {
            if shares[lane] < wants[lane] {
                shares[lane] += 1;
                left -= 1;
            }
            lane = (lane + 1) % 4;
        }
    } else {
        shares = wants;
        let mut left = cap - shares.iter().sum::<u32>();
        for lane in 0..4 {
            let room = budgets[lane].map_or(left, |budget| (budget - shares[lane]).min(left));
            shares[lane] += room;
            left -= room;
        }
    }
    shares
}

/// The [`AI_QUEUE`] system: the step counted and, under a cap, the cap
/// split by the work waiting now.
pub(crate) fn ai_queue(world: &mut World) {
    let cap = world.get_resource::<AiBudget>().and_then(AiBudget::cap);
    let budgets = cap.map(|_| {
        let budget = world
            .get_resource::<AiBudget>()
            .copied()
            .unwrap_or_default();
        [
            budget.looks,
            Some(
                world
                    .get_resource::<MindBudget>()
                    .copied()
                    .unwrap_or_default()
                    .choices(),
            ),
            Some(
                world
                    .get_resource::<NavBudget>()
                    .copied()
                    .unwrap_or_default()
                    .searches(),
            ),
            budget.refreshes,
        ]
    });
    let Some(queue) = world.get_resource_mut::<AiQueue>() else {
        return;
    };
    queue.step += 1;
    queue.shares = match (cap, budgets) {
        (Some(cap), Some(budgets)) => {
            let waiting = std::array::from_fn(|lane| queue.lanes[lane].len());
            let shares = split(cap, waiting, budgets, queue.turn);
            queue.turn = (queue.turn + 1) % 4;
            Some(shares)
        }
        _ => None,
    };
}

/// The restore hook: every lane emptied and each piece's holder freed to
/// fall due again at its next pass.
pub(crate) fn restore_queue(world: &mut World) {
    if let Some(queue) = world.get_resource_mut::<AiQueue>() {
        for lane in &mut queue.lanes {
            lane.clear();
        }
        queue.shares = None;
    }
    super::perception::unqueue_looks(world);
    super::mind::unqueue_choices(world);
    crate::nav::navigator::unqueue_searches(world);
    super::influence::unqueue_refreshes(world);
}

#[cfg(test)]
#[path = "../tests/detail.rs"]
mod tests;
