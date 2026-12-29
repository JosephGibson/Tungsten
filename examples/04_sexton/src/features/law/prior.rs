//! The Prior (SX36), who hears what the Sexton confesses ([`super::confession`])
//! and what he tells of others ([`super::report`]).
//!
//! By day he stands beside the engine, on a team of his own: he sees as a
//! Warden does and judges nobody. What he saw or was told of he keeps for as
//! long as the law would ([`learn`]), and tells the next Warden who comes near
//! him. By night he is nowhere: the same body, stood [`AWAY`] with nobody in
//! its sight, since what he knows would go with it.

use tungsten::SceneEntity;
use tungsten::core::save::Saved;
use tungsten::core::{Entity, MissingAsset, Transform, Vec2, World};
use tungsten::kit::sim::SimClock;
use tungsten::kit::{Perception, Relations, Tags, Witnessed, centre_of, tell};

use super::components::Prior;
use super::{Known, KnownAct, LAW, confession, hours, made_at, now};
use crate::features::town::{TOWN, Town};
use crate::features::{parish, sexton};
use crate::game::GAMEPLAY;

/// His prefab, by its manifest ID, and the scene component on it.
pub const PRIOR: &str = "prior";

/// His team, apart from the law's: he judges nobody.
pub const TEAM: &str = "team.prior";

/// The parish's word for him.
pub const SUBJECT: &str = "subject.prior";

/// Where he stands out of his hours: off every map, and out of everyone's
/// sight there.
pub const AWAY: Vec2 = Vec2::new(-4096.0, -4096.0);

/// The component's load check: he has hours of the day to stand there in.
pub fn check(prior: &Prior, _: &World) -> Result<(), MissingAsset> {
    let day = 0.0..=24.0;
    let holds = day.contains(&prior.from) && day.contains(&prior.to) && prior.from < prior.to;
    let holds = holds && Vec2::from(prior.by).is_finite();
    holds
        .then_some(())
        .ok_or_else(|| MissingAsset::new("from", "hours of a day for", PRIOR))
}

/// The run's Prior.
#[must_use]
pub fn entity(world: &World) -> Option<Entity> {
    let mut priors = world.query::<(Entity, &Prior)>();
    priors.next().map(|(prior, _)| prior)
}

/// `law_prior`, each step before anyone looks: the Prior where the hour has
/// him, spawned into a run that has none yet, saved with its town; and what he
/// knows told to a Warden near him.
pub fn prior(world: &mut World) {
    let Some(prior) = entity(world).or_else(|| spawn(world)) else {
        return;
    };
    place(world, prior);
    carry(world, prior);
}

/// Spawns a run its Prior; `None` with no run.
fn spawn(world: &mut World) -> Option<Entity> {
    world.get_resource::<Town>()?;
    let prior = world.prepare_prefab(PRIOR, AWAY);
    let prior = prior.inspect_err(|err| log::warn!("The town has no Prior: {err}"));
    let scene = SceneEntity { state_id: GAMEPLAY };
    let prior = prior.ok()?.with((scene,)).saved(world, Some(TOWN));
    Some(prior.spawn(world))
}

/// Stands `prior` beside the engine in his hours, and else [`AWAY`].
fn place(world: &mut World, prior: Entity) {
    let hour = world.get_resource::<SimClock>();
    let hour = hour.map(|clock| clock.calendar().hour);
    let hours = world.get::<Prior>(prior).copied();
    let there = hours
        .zip(hour)
        .filter(|(prior, hour)| (prior.from..prior.to).contains(hour));
    let engine = parish::engine(world).and_then(|engine| world.get::<Transform>(engine));
    let beside = engine
        .zip(there)
        .map(|(engine, (prior, _))| engine.position + Vec2::from(prior.by));
    let at = beside.unwrap_or(AWAY);
    if let Some(body) = world.get_mut::<Transform>(prior)
        && body.position != at
    {
        body.position = at;
    }
}

/// How near anyone stands who can be told a thing.
fn reach(world: &World) -> f32 {
    parish::data(world).map_or(0.0, |parish| parish.law.near)
}

/// `prior` tells the nearest Warden within the parish's reach of each act he
/// has not told of, but for what the Sexton has confessed to him
/// ([`confession::sealed`]). It is for the law to say which of them it judges.
fn carry(world: &mut World, prior: Entity) {
    let known = world.get::<Known>(prior);
    let untold = |known: &&Known| known.acts.iter().any(|act| !act.told);
    let Some(mut known) = known.filter(untold).cloned() else {
        return;
    };
    let (Some(at), reach) = (centre_of(world, prior), reach(world)) else {
        return;
    };
    let law = world.query::<(Entity, &Tags)>();
    let law = law.filter(|(_, tags)| tags.has(LAW));
    let far = law.filter_map(|(law, _)| Some((law, centre_of(world, law)?.distance(at))));
    let near = far.filter(|(_, far)| *far <= reach);
    let Some((law, _)) = near.min_by(|a, b| a.1.total_cmp(&b.1)) else {
        return;
    };
    for act in known.acts.iter_mut().filter(|act| !act.told) {
        if !confession::sealed(world, act) {
            tell(world, prior, law, act.number);
        }
        act.told = true;
    }
    world.insert(prior, known);
}

/// What a witnessing leaves with the Prior: its act, for as long and as many
/// as the kit keeps of his.
pub(super) fn learn(world: &mut World, seen: &Witnessed) {
    let prior = seen.witness;
    let (true, Some(relations), Some(by)) = (
        world.has::<Prior>(prior),
        world.get::<Relations>(prior),
        world.get::<Saved>(seen.actor).map(|saved| saved.id().0),
    ) else {
        return;
    };
    let (most, keep) = (usize::from(relations.acts()), relations.keep());
    let forgotten = keep.map(|keep| hours(world, f64::from(keep)));
    let forgotten = forgotten.map_or(0, |keep| now(world).saturating_sub(keep));
    let mut known = world.get::<Known>(prior).cloned().unwrap_or_default();
    known.acts.retain(|act| act.at >= forgotten);
    known.acts.push(KnownAct {
        number: seen.number,
        act: seen.act.clone(),
        by,
        at: made_at(world, seen),
        told: false,
    });
    // As the kit drops them: one he was told of late is an old one all the same.
    known.acts.sort_unstable_by_key(|act| act.number);
    let over = known.acts.len().saturating_sub(most);
    known.acts.drain(..over);
    world.insert(prior, known);
}

/// The Prior, where he stands near the Sexton and sees him: one of those he can
/// go to with what he has for the law ([`super::near`]).
#[must_use]
pub fn near(world: &World) -> Option<Entity> {
    let (him, prior) = (sexton::entity(world)?, entity(world)?);
    let sees = world.get::<Perception>(prior)?.sees(him);
    let far = centre_of(world, him)?.distance(centre_of(world, prior)?);
    (sees && far <= reach(world)).then_some(prior)
}
