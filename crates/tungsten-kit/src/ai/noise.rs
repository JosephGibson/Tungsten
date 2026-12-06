//! Noises (redo 8.2's first plan, §2.11): a point and a radius a perceiver
//! with hearing hears at its next pass. "Noise is perception, not
//! chemistry" (the paper designs' P8-9): no stimulus, no rule, and walls
//! are not read.

use std::collections::VecDeque;

use glam::Vec2;
use tungsten_core::{Entity, Floors, World, floor_of};

use crate::foundation::tags::Tags;

/// The noises the queue holds at most: past it the oldest is dropped.
pub(crate) const MOST_NOISES: usize = 256;

/// One noise: where, how far it carries, what made it and a copy of that
/// source's tags, taken when it was made, so a source despawned before the
/// next pass is heard by them; and the floor it was made on (redo 8.13).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Noise {
    pub(crate) point: Vec2,
    pub(crate) radius: f32,
    pub(crate) source: Option<Entity>,
    pub(crate) tags: Option<Tags>,
    /// The floor it was made on: under a `Floors` table, hearing keeps to
    /// it.
    pub(crate) floor: i8,
}

/// `entity`, `None` for [`Entity::PLACEHOLDER`]: what a hearing holds for
/// no source.
pub(crate) fn known(entity: Entity) -> Option<Entity> {
    (entity != Entity::PLACEHOLDER).then_some(entity)
}

/// The noises waiting for the next perception pass (redo 8.2), a resource
/// [`PerceptionPlugin`](crate::PerceptionPlugin) inserts: at most 256, the
/// oldest dropped and counted. Not saved.
#[derive(Debug, Default)]
pub struct Noises {
    pub(crate) waiting: VecDeque<Noise>,
    dropped: u64,
}

impl Noises {
    /// The noises waiting.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }

    /// The noises dropped past the bound, cumulative.
    #[must_use]
    pub fn dropped(&self) -> u64 {
        self.dropped
    }
}

/// Makes a noise at `point` that carries `radius` px, made by `source`:
/// every perceiver with hearing whose filter its source's tags pass hears
/// it at the next perception pass, a noise with no source only by a hearing
/// with no filter. The cue action `noise` makes one at its subject's
/// centre, or a world cue's at its point with no source. Under a
/// [`Floors`] table it is made on its source's floor, or floor 0 with no
/// source, and heard on that floor alone (redo 8.13). With no [`Noises`] in
/// the World (no [`PerceptionPlugin`](crate::PerceptionPlugin)) it does
/// nothing.
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::World;
/// use tungsten_kit::{Noises, make_noise};
///
/// let mut world = World::new();
/// world.insert_resource(Noises::default());
/// make_noise(&mut world, Vec2::new(40.0, 0.0), 240.0, None);
/// assert_eq!(world.resource::<Noises>().waiting(), 1);
/// ```
pub fn make_noise(world: &mut World, point: Vec2, radius: f32, source: Option<Entity>) {
    let floor = match source {
        Some(source) if world.has_resource::<Floors>() => floor_of(world, source),
        _ => 0,
    };
    make_noise_on(world, point, radius, source, floor);
}

/// [`make_noise`] on `floor` (redo 8.13): under a [`Floors`] table the
/// perceivers with hearing on that floor hear it, though its source has
/// climbed or despawned by the pass; without a table the floor is not read.
pub fn make_noise_on(
    world: &mut World,
    point: Vec2,
    radius: f32,
    source: Option<Entity>,
    floor: i8,
) {
    if !(point.is_finite() && radius.is_finite() && radius > 0.0) {
        return;
    }
    let source = source.filter(|&source| world.is_alive(source));
    let tags = source.and_then(|source| world.get::<Tags>(source).cloned());
    let Some(noises) = world.get_resource_mut::<Noises>() else {
        return;
    };
    if noises.waiting.len() >= MOST_NOISES {
        noises.waiting.pop_front();
        noises.dropped += 1;
    }
    noises.waiting.push_back(Noise {
        point,
        radius,
        source,
        tags,
        floor,
    });
}
