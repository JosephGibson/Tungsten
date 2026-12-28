//! Where the law looks (SX56): at an offender one of its own sees, else once
//! where it last knew them to be, else along its beat.
//!
//! A Warden knows no more than he saw or was told. While a look of the law's
//! holds an offender they carry [`SEEN`], which opens their `confront` to it,
//! or their `arrest` where they carry [`TAKE`] too. Once none does, the law
//! knows a place and no more ([`Sought`]): where a Warden's own memory last
//! had them, or where what he was told of was done. A marker nobody sees
//! stands there ([`SEEK`]), for a Warden's mind to take over his beat and
//! under an offender in his sight, and he rings his hand bell as he sets out
//! for it. Once he has stood there the place is searched, and he goes back to
//! his beat, the offence as open as it was, until a sight or a word sets the
//! place anew.

use tungsten::SceneEntity;
use tungsten::core::{Entity, Vec2, World};
use tungsten::kit::{Counters, Perception, Recall, Sense, Tags};

use super::{HERESY, Held, LAW, Offences, Sought, bodies, now, stocks};
use crate::game::GAMEPLAY;

/// The tag of an offender a look of the law's holds, and that of one it has
/// to arrest and not to confront.
pub const SEEN: &str = "law.seen";
pub const TAKE: &str = "law.arrest";

/// The prefab of the marker at the place to look, and the counter its search
/// sets once a Warden has stood there.
pub const SEEK: &str = "seek";
pub const SEARCHED: &str = "searched";

/// The game seconds a sight of an offender outlasts the look it was: longer
/// than from one look to the next.
const LASTS: f32 = 0.6;

/// What the law has to do with an offender.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Want {
    /// To confront them over an offence nothing has answered.
    Confront,
    /// To arrest them, for all that stands against them.
    Arrest,
}

/// On the marker of a place: whose it is, and the world time the law knew
/// them there, so one of an older word is no marker of a newer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seeks {
    pub who: Entity,
    pub at: u64,
}

/// What the law wants of `who`: nothing of one it has nothing open against,
/// nor of one the stocks hold.
#[must_use]
pub fn wanted(world: &World, who: Entity) -> Option<Want> {
    if world.has::<Held>(who) {
        return None;
    }
    let counters = world.get::<Counters>(who);
    let heresy = counters.map_or(0, |counters| counters.get(HERESY));
    if stocks::terms(world).is_some_and(|(_, terms)| heresy >= terms.heresy) {
        return Some(Want::Arrest);
    }
    let offences = world.get::<Offences>(who)?;
    let open = offences.kept.iter().any(|kept| kept.answered.is_none());
    open.then_some(Want::Confront)
}

/// A word of where `who` was at world time `at`, by an act of theirs that an
/// edict forbids: the next place to look, unless the law knows of a later one.
pub fn word(world: &mut World, who: Entity, point: Option<Vec2>, at: u64) {
    let later = world.get::<Sought>(who).is_some_and(|known| known.at >= at);
    if let Some(point) = point.filter(|_| !later) {
        know(world, who, point, at);
    }
}

/// The law knows `who` to have been at `point` at world time `at`, and nobody
/// has stood there since.
fn know(world: &mut World, who: Entity, point: Vec2, at: u64) {
    let sought = Sought {
        point: point.to_array(),
        at,
        searched: false,
    };
    world.insert(who, sought);
}

/// Whether a look of the law's holds `who`, and where the Warden whose it is
/// remembers them: nowhere, where a crowd left his memory no room for them.
fn seen(world: &World, who: Entity) -> (bool, Option<Vec2>) {
    let (mut sees, mut last) = (false, None::<&Recall>);
    let law = world.query::<(&Tags, &Perception)>();
    for (_, eye) in law.filter(|(tags, _)| tags.has(LAW)) {
        let mut memory = eye.memory().iter();
        let recall = memory.find(|recall| recall.target() == Some(who));
        let fresh = |recall: &Recall| recall.sense() == Sense::Seen && recall.age() <= LASTS;
        if !eye.sees(who) && !recall.is_some_and(fresh) {
            continue;
        }
        sees = true;
        last = [last, recall]
            .into_iter()
            .flatten()
            .min_by(|a, b| a.age().total_cmp(&b.age()));
    }
    (sees, last.map(Recall::point))
}

/// Gives `who` the tag `tag`, or takes it.
fn mark(world: &mut World, who: Entity, tag: &str, on: bool) {
    if let Some(tags) = world.get_mut::<Tags>(who)
        && tags.has(tag) != on
    {
        _ = if on {
            tags.insert(tag)
        } else {
            tags.remove(tag)
        };
    }
}

/// `law_look`, each step after the law has heard and everyone has looked:
/// each offender's tags by who sees them now, and the place the law last knew
/// them to be. A marker stands at it while nobody has them in sight and
/// nobody has searched it, spawned unsaved, so after a load it stands anew.
pub fn look(world: &mut World) {
    let markers: Vec<(Entity, Seeks)> = world
        .query::<(Entity, &Seeks)>()
        .map(|(marker, seeks)| (marker, *seeks))
        .collect();
    for &(marker, Seeks { who, at }) in &markers {
        let counters = world.get::<Counters>(marker);
        if counters.is_some_and(|counters| counters.get(SEARCHED) > 0)
            && let Some(sought) = world.get_mut::<Sought>(who)
            && sought.at == at
        {
            sought.searched = true;
        }
    }
    let now = now(world);
    let mut places: Vec<(Seeks, Vec2)> = Vec::new();
    for who in bodies(world) {
        let want = wanted(world, who);
        let (sees, point) = want.map_or((false, None), |_| seen(world, who));
        mark(world, who, SEEN, sees);
        mark(world, who, TAKE, want == Some(Want::Arrest));
        if want.is_none() {
            world.remove_component::<Sought>(who);
        } else if let Some(point) = point {
            know(world, who, point, now);
        }
        if !sees
            && let Some(sought) = world.get::<Sought>(who)
            && !sought.searched
        {
            let at = sought.at;
            places.push((Seeks { who, at }, Vec2::from(sought.point)));
        }
    }
    for (marker, seeks) in markers {
        let stands = places.iter().position(|(place, _)| *place == seeks);
        if let Some(stands) = stands {
            places.swap_remove(stands);
        } else {
            world.despawn(marker);
        }
    }
    for (seeks, point) in places {
        let scene = (SceneEntity { state_id: GAMEPLAY }, seeks);
        match world.prepare_prefab(SEEK, point) {
            Ok(marker) => {
                marker.with(scene).spawn(world);
            }
            Err(err) => log::warn!("No marker where the law looks: {err}"),
        }
    }
}
