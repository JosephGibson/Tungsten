//! The frost crawler: an alien, many-legged walker on the kit's platformer
//! controller. It walks its ledge, turning at the ends and at walls,
//! chills what it touches and, after a hissing tell, lunges. It fears the
//! staff light past its drawn glow, to [`FEAR_SHARE`] of its reach: it
//! never steps over that edge, holding there facing the player, scared;
//! caught inside it, it backs out ([`retreat`]); it lunges only at a player
//! whose light is out. Chasing, searching or going home it hops bodies and
//! steps and leaps gaps on its hopping legs ([`legs`]). Not afraid, with
//! the player in its band and its cooldown spent, it flicks a snowball at it after a short
//! silent tell ([`super::snowball`]), the light burning or not.

use glam::Vec2;
use tungsten::core::{
    BodyKind, DataRef, Entity, PhysicsConfig, Position, RigidBody, Time, Velocity, World,
};
use tungsten::kit::{
    Ahead, EffectRequest, PathFollower, PlatformerController, StateMachine, Walker, lob_velocity,
};
use tungsten::physics::{SpatialFilter, cast_ray};

use super::components::{Brain, Enemy, EnemyKind, EnemyState, Strike};
use super::systems::{
    Going, chase_to, elapsed, face, go, grounded, player, rest, rested, sees, start_rest, walk_to,
    wander,
};
use super::{ARRIVED, STRIDE_HOP, WALK_DROP, centre, heading_of, snowball, troll};
use crate::features::audio::{self, components::Sound};
use crate::features::combat::has_status;
use crate::features::level::components::Glow;
use crate::features::player::components::Lantern;

/// Its patrol's and its search's share of its run speed.
pub const PATROL_PACE: f32 = 0.5;
pub const SEARCH_PACE: f32 = 0.7;
/// How near the player, across, its chase winds up a lunge.
pub const LUNGE_RANGE: f32 = 300.0;
/// How far above its centre the player's may be for a lunge: the leap
/// rises about 80 px, so at a player higher up it would only hop into the
/// step below them.
pub const LUNGE_RISE: f32 = 64.0;
/// The lunge's tell, its launch and how long its input stays locked. At
/// the level's gravity the leap flies 0.42 s, 80 px up and 270 px across;
/// the lock holds its speed just past the landing, about 20 px more, so
/// the lunge carries about 290 px, within its range.
pub const TELL_CLIP: &str = "ex10_crawler_windup";
pub const LUNGE_SPEED: f32 = 640.0;
pub const LUNGE_LIFT: f32 = 760.0;
pub const LUNGE_LOCK: f32 = 0.45;
/// The longest a lunge runs before the recovery, landed or not.
pub const LUNGE_MOST: f32 = 1.0;
/// The cold its touch deals, its prefab's `damage` stat and contact
/// damage, and its run, its `move_speed` stat and its controller's run
/// speed: restated so a save can move an older crawler's bases to them.
pub const DAMAGE: f32 = 15.0;
pub const MOVE_SPEED: f32 = 210.0;
/// How long its scared look holds after the light last refused its walk,
/// in game seconds, its `scared` and `retreating` effects' duration: a
/// refusal after that starts a new scare, whose effect's cue rules puff its
/// frost breath and hiss at its mouth (B4).
pub const SCARED_HOLD: f32 = 0.4;
pub const FROST_BREATH: &str = "ex10_frost_breath";
/// Its scare's statuses: held at the fear's edge, or backing out of it.
pub const SCARED: &str = "status.scared";
pub const RETREATING: &str = "status.retreating";
/// Its fear's reach over the staff light's drawn one (V20): 227.5 px for
/// the staff's 175, the drawn light unchanged.
pub const FEAR_SHARE: f32 = 1.3;
/// Its retreat's share of its run speed as it backs out of the fear.
pub const RETREAT_PACE: f32 = 0.8;
/// Its hops (V21), its hopping legs' ([`legs`]): a hop of 840 px/s up,
/// about 98 px high, over a body, but a keg or a bomb, or a step no higher
/// than 64 px, a step down a drop no deeper than 96 px, and a leap over a
/// gap of 420 px/s across and 740 up, its input locked 0.35 s, which rises
/// 76 px and carries it about 160 px to level ground.
pub const HOP_RISE: f32 = 840.0;
pub const HOP_CLEAR: f32 = 64.0;
pub const STEP_DOWN: f32 = 96.0;
pub const LEAP_ACROSS: f32 = 420.0;
pub const LEAP_LIFT: f32 = 740.0;
pub const LEAP_LOCK: f32 = 0.35;
/// Its snowball (V22): the player's band, from [`SNOWBALL_NEAR`] to
/// [`SNOWBALL_FAR`] across and no more than [`SNOWBALL_RISE`] above or
/// below; its silent tell and its throw's clip, seconds; the seconds
/// before it may throw again; and its flight's seconds a pixel to the
/// player, at least and at most, on the world's gravity. It lets go from
/// its body's `snowball` point, just ahead of its mouth and clear of its
/// body ([`flick`]).
pub const SNOWBALL_NEAR: f32 = 140.0;
pub const SNOWBALL_FAR: f32 = 290.0;
pub const SNOWBALL_RISE: f32 = 160.0;
pub const SNOWBALL_TELL_CLIP: &str = "ex10_crawler_snowball_windup";
pub const SNOWBALL_CLIP: &str = "ex10_crawler_snowball_throw";
pub const SNOWBALL_PACE: f32 = 1.0 / 650.0;
pub const SNOWBALL_LEAST: f32 = 0.3;
pub const SNOWBALL_MOST: f32 = 0.7;

/// The staff light's drawn glow, its centre and its reach, while the
/// player lives and the light burns: the glow on the flame of the frame
/// shown (I8).
#[must_use]
pub fn light(world: &World) -> Option<(Vec2, f32)> {
    let (player, _) = player(world)?;
    let lit = world.get::<Lantern>(player).is_none_or(Lantern::lit);
    let glow = world.get::<Glow>(player)?;
    let at = world.get::<Position>(player)?.0;
    lit.then(|| (glow.centre(at), glow.reach()))
}

/// The edge of its fear while the light burns: the light's centre and
/// [`FEAR_SHARE`] of its reach.
#[must_use]
pub fn fear(world: &World) -> Option<(Vec2, f32)> {
    light(world).map(|(centre, reach)| (centre, FEAR_SHARE * reach))
}

/// Whether `crawler`'s centre lies inside its fear's edge.
#[must_use]
pub fn afraid(world: &World, crawler: Entity) -> bool {
    match (fear(world), centre(world, crawler)) {
        (Some((light, reach)), Some(at)) => at.distance(light) < reach,
        _ => false,
    }
}

/// Whether a step along `heading` takes `crawler` over its fear's edge.
fn into_light(world: &World, crawler: Entity, heading: f32) -> bool {
    let (Some((light, reach)), Some(at)) = (fear(world), centre(world, crawler)) else {
        return false;
    };
    let next = at + Vec2::new(heading * 8.0, 0.0);
    next.distance(light) <= reach && next.distance(light) < at.distance(light)
}

/// Whether `crawler` shows its scare: the light refused its walk, or drove
/// it back, within [`SCARED_HOLD`], its [`SCARED`] or [`RETREATING`]
/// status.
#[must_use]
pub fn scared(world: &World, crawler: Entity) -> bool {
    has_status(world, crawler, SCARED) || has_status(world, crawler, RETREATING)
}

/// The light refused `crawler`'s walk, or, `retreating`, drives it back:
/// its `scared` or `retreating` effect applied for [`SCARED_HOLD`], or
/// refreshed. A fresh one's cue rule puffs frost breath at its mouth and
/// hisses, or its retreat's longer hiss, unless the other shows already.
fn scare(world: &mut World, crawler: Entity, retreating: bool) {
    let effect = if retreating { "retreating" } else { "scared" };
    EffectRequest::new(crawler, DataRef::by_id(effect)).apply(world);
}

/// Stands `crawler` at its fear's edge, facing the player, scared.
fn hold(world: &mut World, crawler: Entity) {
    rest(world, crawler);
    if let Some((_, at)) = player(world) {
        face(world, crawler, at.x);
    }
    scare(world, crawler, false);
}

/// Backs `crawler` out of its fear (V20): facing the player, it runs
/// straight away from the light's centre at [`RETREAT_PACE`] of its run;
/// stopped behind by a wall or a ledge, it stands, cornered, its touch
/// hurting as ever. Its scare shows throughout, its first step puffing
/// frost breath with a hiss, its `retreating` effect's cue rule; in the
/// air it keeps its run.
pub fn retreat(world: &mut World, crawler: Entity) {
    let (Some((light, _)), Some(at)) = (fear(world), centre(world, crawler)) else {
        return;
    };
    if let Some((_, target)) = player(world) {
        face(world, crawler, target.x);
    }
    scare(world, crawler, true);
    if !grounded(world, crawler) {
        // Its input locked, as its backing's is, so it keeps its run.
        let dt = world.resource::<Time>().delta();
        if let Some(controller) = world.get_mut::<PlatformerController>(crawler) {
            controller.lock_input(dt);
        }
        return;
    }
    let heading = heading_of(world, crawler).unwrap_or(1.0);
    let away = if (at.x - light.x).abs() > 1.0 {
        (at.x - light.x).signum()
    } else {
        -heading
    };
    if blocked(world, crawler, away) {
        rest(world, crawler);
    } else {
        back(world, crawler, away);
    }
}

/// Backs `crawler` along `away` at [`RETREAT_PACE`] of its run, its own
/// move as a beetle's charge is: its walker off, so its facing holds on
/// the player, it is launched along the ground each step, its input locked
/// for the step.
fn back(world: &mut World, crawler: Entity, away: f32) {
    rest(world, crawler);
    let dt = world.resource::<Time>().delta();
    let fall = world
        .get::<Velocity>(crawler)
        .map_or(0.0, |velocity| velocity.0.y);
    if let Some(controller) = world.get_mut::<PlatformerController>(crawler) {
        let run = controller.run_speed();
        controller.launch(Vec2::new(away * RETREAT_PACE * run, fall));
        controller.lock_input(dt);
    }
}

/// The most dynamic bodies [`solid`]'s ray looks past.
const PAST_BODIES: usize = 4;

/// Whether a cast from `from` along `direction` meets ground within
/// `distance`: a solid tile, a static body or a moving platform, never an
/// enemy or the player. It looks past a ball, a rock, a crate or any
/// dynamic body, its ray going on from inside the body it met, which it
/// then passes, so a body hides no wall or ground behind it.
fn solid(world: &World, from: Vec2, direction: Vec2, distance: f32, me: Entity) -> bool {
    let filter = SpatialFilter::new().excluding(me);
    let (mut from, mut left) = (from, distance);
    for _ in 0..=PAST_BODIES {
        let Some(hit) = cast_ray(world, from, direction, left, &filter) else {
            return false;
        };
        let Some(entity) = hit.entity else {
            return true;
        };
        match world.get::<RigidBody>(entity).map(|body| body.kind) {
            Some(BodyKind::Static) => return true,
            // A moving platform or the elevator's deck, not a character.
            Some(BodyKind::Kinematic) if world.has::<PathFollower>(entity) => {
                return true;
            }
            Some(BodyKind::Dynamic) => {
                // A hair inside its edge, where the ray passes it.
                let into = hit.distance + 0.01;
                from += direction * into;
                left -= into;
                if left <= 0.0 {
                    return false;
                }
            }
            _ => return false,
        }
    }
    false
}

/// Whether backing `crawler` along `heading` is blocked: a wall behind, or
/// no ground under its trailing feet within [`WALK_DROP`], so it stands
/// cornered at a ledge as at a wall.
fn blocked(world: &World, crawler: Entity, heading: f32) -> bool {
    let Some(at) = centre(world, crawler) else {
        return true;
    };
    let half = super::body(world, EnemyKind::Crawler).half;
    let wall = solid(world, at, Vec2::new(heading, 0.0), half.x + 8.0, crawler);
    let toes = Vec2::new(at.x + heading * (half.x + 6.0), at.y);
    let ledge = !solid(world, toes, Vec2::Y, half.y + WALK_DROP, crawler);
    wall || ledge
}

/// Puts `crawler` on its patrol's legs, which keep its ledge, a strider's
/// ([`STRIDE_HOP`]) stepping down no deeper than [`WALK_DROP`], or,
/// `hopping`, on its chase's, search's and way home's, which hop, step
/// down and leap by [`HOP_RISE`] and the rest; either refuses a keg or a
/// bomb, stops at its ends, where its patrol turns it ([`patrol`]), and
/// keeps its heading and whether it walks. Its prefab's walker is its
/// patrol's legs.
pub fn legs(world: &mut World, crawler: Entity, hopping: bool) {
    let Some((heading, on)) = world
        .get::<Walker>(crawler)
        .map(|walker| (walker.heading(), walker.is_on()))
    else {
        return;
    };
    let legs = Walker::new(heading)
        .with_pace(PATROL_PACE)
        .not_hopping(["keg", "bomb"])
        .stopping();
    let legs = if hopping {
        legs.with_hop(HOP_RISE, HOP_CLEAR)
            .with_drop(STEP_DOWN)
            .with_leap(LEAP_ACROSS, LEAP_LIFT, LEAP_LOCK)
    } else {
        legs.with_hop(STRIDE_HOP, 0.0).with_drop(WALK_DROP)
    };
    let mut legs = legs;
    legs.set_on(on);
    world.insert(crawler, legs);
}

/// Whether `crawler`'s state walks it on its hopping legs: its chase, its
/// search or its way home.
#[must_use]
pub fn hopping(world: &World, crawler: Entity) -> bool {
    world
        .get::<StateMachine<EnemyState>>(crawler)
        .is_some_and(|machine| {
            matches!(
                machine.state(),
                EnemyState::Chase | EnemyState::Search | EnemyState::Return
            )
        })
}

/// `crawler_chitters`, in the intent phase after the kit's walker: a
/// crawler on its hopping legs whose walker judged a hop or a leap from
/// the ground this step chitters; its patrol's strider's hop, which walks
/// it into a body, is none.
pub fn chitters(world: &mut World) {
    let hopped: Vec<Entity> = world
        .query::<(Entity, &Enemy, &Walker, &PlatformerController)>()
        .filter(|(crawler, enemy, walker, controller)| {
            enemy.kind == EnemyKind::Crawler
                && hopping(world, *crawler)
                && walker.is_on()
                && controller.grounded()
                && matches!(walker.ahead(), Some(Ahead::Hop | Ahead::Leap))
        })
        .map(|(crawler, ..)| crawler)
        .collect();
    for crawler in hopped {
        if let Some(at) = centre(world, crawler) {
            audio::play(world, Sound::CrawlerHopped, at);
        }
    }
}

/// Goes toward `point`'s side in its chase at its full run, held at its
/// fear's edge as its walk is.
fn scuttle(world: &mut World, crawler: Entity, point: Vec2) {
    let Some(at) = centre(world, crawler) else {
        return;
    };
    if into_light(world, crawler, (point.x - at.x).signum()) {
        hold(world, crawler);
    } else {
        chase_to(world, crawler, point);
    }
}

/// On patrol it walks its ledge, turning at each end, at walls and, on a
/// leash, once that far from its home; never over its fear's edge, where
/// it holds, its turn at an end too, which its walker leaves to it; afraid,
/// it backs out first; in the air it waits to land.
pub fn patrol(world: &mut World, crawler: Entity) {
    if afraid(world, crawler) {
        retreat(world, crawler);
        return;
    }
    let (Some(mine), Some((walked, ended))) = (
        world.get::<Enemy>(crawler).copied(),
        world
            .get::<Walker>(crawler)
            .map(|walker| (walker.heading(), walker.ahead() == Some(Ahead::End))),
    ) else {
        return;
    };
    let mut heading = walked;
    if let (Some(leash), Some(at)) = (mine.leash, centre(world, crawler)) {
        let out = at.x - mine.home().x;
        if out.abs() >= leash && out.signum() == heading {
            heading = -heading;
        }
    }
    if ended && heading == walked {
        heading = -heading;
    }
    if !grounded(world, crawler) {
        rest(world, crawler);
        return;
    }
    if into_light(world, crawler, heading) {
        hold(world, crawler);
        return;
    }
    if let Some(walker) = world.get_mut::<Walker>(crawler) {
        walker.set_heading(heading);
    }
    wander(world, crawler, PATROL_PACE);
}

/// The chase: afraid, it backs out first; else, while it sees the player
/// and stands, its snowball's tell with the player in its band and its
/// cooldown spent; else a lunge's once within [`LUNGE_RANGE`] across and
/// no more than [`LUNGE_RISE`] above it, unless the staff light burns;
/// else toward the player, hopping and leaping on its way, the fear's edge
/// holding it. It searches once it loses sight; in the air it keeps its
/// run.
pub fn chase(world: &mut World, crawler: Entity) {
    if afraid(world, crawler) {
        retreat(world, crawler);
        return;
    }
    if !sees(world, crawler) {
        go(world, crawler, EnemyState::Search);
        return;
    }
    let (Some((_, target)), Some(at)) = (player(world), centre(world, crawler)) else {
        return;
    };
    if !grounded(world, crawler) {
        return;
    }
    let across = target.x - at.x;
    let lit = light(world).is_some();
    let rise = at.y - target.y;
    let cooling = !rested(world, crawler);
    let band = (SNOWBALL_NEAR..=SNOWBALL_FAR).contains(&across.abs());
    if !cooling && band && rise.abs() <= SNOWBALL_RISE {
        face(world, crawler, target.x);
        if let Some(brain) = world.get_mut::<Brain>(crawler) {
            brain.strike = Some(Strike::Snowball);
        }
        go(world, crawler, EnemyState::WindUp);
        rest(world, crawler);
        return;
    }
    if !lit && across.abs() <= LUNGE_RANGE && rise <= LUNGE_RISE && -rise <= 2.0 * LUNGE_RANGE {
        face(world, crawler, target.x);
        go(world, crawler, EnemyState::WindUp);
        rest(world, crawler);
        return;
    }
    scuttle(world, crawler, target);
}

/// Whether its brain keeps a snowball's strike.
fn snowballing(world: &World, crawler: Entity) -> bool {
    world
        .get::<Brain>(crawler)
        .is_some_and(|brain| brain.strike == Some(Strike::Snowball))
}

/// Its tell: it faces the player and rears, hissing before a lunge, silent
/// before a snowball.
pub fn enter_windup(world: &mut World, crawler: Entity) {
    if let Some((_, target)) = player(world) {
        face(world, crawler, target.x);
    }
    if !snowballing(world, crawler)
        && let Some(at) = centre(world, crawler)
    {
        audio::play(world, Sound::CrawlerHiss, at);
    }
}

/// The tell lasts its clip, [`SNOWBALL_TELL_CLIP`] before a snowball, else
/// [`TELL_CLIP`], then the attack; afraid, it spends its strike and chases again, so it
/// backs out.
pub fn windup(world: &mut World, crawler: Entity) {
    rest(world, crawler);
    if afraid(world, crawler) {
        if let Some(brain) = world.get_mut::<Brain>(crawler) {
            brain.strike = None;
        }
        go(world, crawler, EnemyState::Chase);
        return;
    }
    let tell = if snowballing(world, crawler) {
        SNOWBALL_TELL_CLIP
    } else {
        TELL_CLIP
    };
    if elapsed(world, crawler) >= super::clip_secs(world, tell) - 1e-4 {
        go(world, crawler, EnemyState::Attack);
    }
}

/// Its snowball, at its attack's start: from its body's `snowball` point
/// as it faces, at the player's centre on the world's gravity, a flight of
/// its distance at [`SNOWBALL_PACE`] held to
/// [`SNOWBALL_LEAST`]–[`SNOWBALL_MOST`], at its damage factor now; its
/// cooldown starts, with its sound.
fn flick(world: &mut World, crawler: Entity) {
    let (Some((_, target)), Some(at)) = (player(world), centre(world, crawler)) else {
        return;
    };
    let heading = heading_of(world, crawler).unwrap_or(1.0);
    let body = super::body(world, EnemyKind::Crawler);
    let Some(from) = body.point("snowball", heading) else {
        return;
    };
    let from = at + from - body.centre;
    let gravity = world
        .get_resource::<PhysicsConfig>()
        .map_or(Vec2::ZERO, |config| config.gravity);
    let time = (from.distance(target) * SNOWBALL_PACE).clamp(SNOWBALL_LEAST, SNOWBALL_MOST);
    let velocity = lob_velocity(from, target, time, gravity);
    let factor = troll::factor(world, crawler);
    snowball::throw(world, from, velocity, Some(crawler), factor);
    start_rest(world, crawler);
    audio::play(world, Sound::SnowballThrown, from);
}

/// The attack: its snowball's flick, or the lunge, a leap at the player at
/// [`LUNGE_SPEED`], its input locked while it flies, its touch what hurts.
pub fn enter_attack(world: &mut World, crawler: Entity) {
    if snowballing(world, crawler) {
        flick(world, crawler);
        return;
    }
    let Some(heading) = heading_of(world, crawler) else {
        return;
    };
    if let Some(controller) = world.get_mut::<PlatformerController>(crawler) {
        controller.launch(Vec2::new(heading * LUNGE_SPEED, -LUNGE_LIFT));
        controller.lock_input(LUNGE_LOCK);
    }
    if let Some(at) = centre(world, crawler) {
        audio::play(world, Sound::CrawlerLunge, at);
    }
}

/// The throw's clip, [`SNOWBALL_CLIP`], runs out, then it spends its strike and
/// recovers; the lunge ends when it lands, or after [`LUNGE_MOST`].
pub fn attack(world: &mut World, crawler: Entity) {
    let t = elapsed(world, crawler);
    if snowballing(world, crawler) {
        rest(world, crawler);
        if t >= super::clip_secs(world, SNOWBALL_CLIP) - 1e-4 {
            if let Some(brain) = world.get_mut::<Brain>(crawler) {
                brain.strike = None;
            }
            go(world, crawler, EnemyState::Recover);
        }
        return;
    }
    if (t > 0.15 && grounded(world, crawler)) || t >= LUNGE_MOST {
        go(world, crawler, EnemyState::Recover);
    }
}

/// Goes toward `point`'s column, hopping and leaping on its way: its
/// search's or its home's; afraid, it backs out first. Whether it is there,
/// or can go no nearer.
pub fn seek(world: &mut World, crawler: Entity, point: Option<Vec2>) -> bool {
    if afraid(world, crawler) {
        retreat(world, crawler);
        return false;
    }
    let (Some(point), Some(at)) = (point, centre(world, crawler)) else {
        rest(world, crawler);
        return true;
    };
    let across = point.x - at.x;
    if across.abs() <= ARRIVED {
        rest(world, crawler);
        return true;
    }
    if !grounded(world, crawler) {
        return false;
    }
    if into_light(world, crawler, across.signum()) {
        hold(world, crawler);
        return false;
    }
    walk_to(world, crawler, point, SEARCH_PACE) != Going::On
}
