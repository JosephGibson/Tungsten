//! The enemies' systems: the state machine and the hooks every kind
//! shares, the sight, the alerts, the hold, the deaths, the tags their
//! clips and looks read, and the steps and drawing their clips need.

use glam::Vec2;
use tungsten::core::{
    AnimationState, DataRef, Entity, EventCursor, EventQueue, Position, PrefabRegistry, Time,
    Transform, Visibility, World,
};
use tungsten::kit::{
    ContactDamage, Cooldown, Damaged, EffectRequest, Health, Hitbox, Perception,
    PlatformerController, Recall, StateMachine, StateMachinePlugin, Steering, Tags, Target,
    TopDownMover, Walker, end_effect, steered_direction,
};

use super::components::{Brain, Displaced, Enemy, EnemyKind, EnemyState, Shown, Spotted, Strike};
use super::{
    ALERT_REACH, ARRIVED, DORMANT_PAST, ENEMY_STATES, FirstLooks, SEARCH_SECS, bat, beetle, centre,
    crawler, goblin, heading_of, troll, turn, wisp,
};
use crate::features::audio::{self, components::Sound};
use crate::features::combat::{BURNING, FROZEN, STUNNED, has_status};
use crate::features::elements;
use crate::features::run::Run;
use crate::shared::spawn_key_burst;

/// The machine every enemy thinks on: each state's hooks run its kind's
/// rules.
#[must_use]
pub fn machine() -> StateMachinePlugin<EnemyState> {
    StateMachinePlugin::new(ENEMY_STATES)
        .on_enter(EnemyState::Patrol, enter_patrol)
        .on_update(EnemyState::Patrol, patrol)
        .on_enter(EnemyState::Alert, enter_alert)
        .on_update(EnemyState::Alert, alert)
        .on_enter(EnemyState::Chase, enter_chase)
        .on_update(EnemyState::Chase, chase)
        .on_enter(EnemyState::WindUp, enter_windup)
        .on_update(EnemyState::WindUp, windup)
        .on_enter(EnemyState::Attack, enter_attack)
        .on_update(EnemyState::Attack, attack)
        .on_update(EnemyState::Recover, recover)
        .on_enter(EnemyState::Search, enter_search)
        .on_update(EnemyState::Search, search)
        .on_enter(EnemyState::Return, enter_chase)
        .on_update(EnemyState::Return, home)
        .on_enter(EnemyState::Panic, enter_panic)
        .on_update(EnemyState::Panic, panic)
}

/// `enemy`'s kind.
fn kind(world: &World, enemy: Entity) -> Option<EnemyKind> {
    world.get::<Enemy>(enemy).map(|enemy| enemy.kind)
}

/// `enemy`'s machine.
pub fn machine_of(world: &mut World, enemy: Entity) -> Option<&mut StateMachine<EnemyState>> {
    world.get_mut::<StateMachine<EnemyState>>(enemy)
}

/// The seconds `enemy` has spent in its state.
#[must_use]
pub fn elapsed(world: &World, enemy: Entity) -> f32 {
    world
        .get::<StateMachine<EnemyState>>(enemy)
        .map_or(0.0, StateMachine::elapsed)
}

/// Asks `enemy`'s machine for `state` at its next visit.
pub fn go(world: &mut World, enemy: Entity, state: EnemyState) {
    if let Some(machine) = machine_of(world, enemy) {
        machine.go(state);
    }
}

/// The run's player's body centre, while it lives.
#[must_use]
pub fn player(world: &World) -> Option<(Entity, Vec2)> {
    let player = world.get_resource::<Run>()?.player;
    if world.get::<Health>(player).is_none_or(Health::is_dead) {
        return None;
    }
    Some((player, crate::features::player::centre(world, player)?))
}

/// Whether `enemy` sees the living player: its brain's `seeing`, which
/// the sight keeps from its perception's looks ([`sight`]).
#[must_use]
pub fn sees(world: &World, enemy: Entity) -> bool {
    player(world).is_some() && world.get::<Brain>(enemy).is_some_and(|brain| brain.seeing)
}

/// Where `enemy`'s perception saw `player` at its last look, if that look
/// saw it.
fn seen(world: &World, enemy: Entity, player: Entity) -> Option<Vec2> {
    let perception = world.get::<Perception>(enemy)?;
    if !perception.sees(player) {
        return None;
    }
    perception
        .memory()
        .iter()
        .find(|recall| recall.target() == Some(player))
        .map(Recall::point)
}

/// Turns `enemy` to face `x` from its body's centre, past a pixel's dead
/// zone, by its `Facing` ([`turn`]).
pub fn face(world: &mut World, enemy: Entity, x: f32) {
    let Some(at) = centre(world, enemy) else {
        return;
    };
    if (x - at.x).abs() > 1.0 {
        turn(world, enemy, (x - at.x).signum());
    }
}

/// Stops `enemy`'s mover: a walker's walker off, which writes its stop
/// once, a borrowed controller's run at rest, a flyer's direction at rest
/// and its steering off, so a held flyer, frozen on a borrowed controller
/// too, is steered by none.
pub fn rest(world: &mut World, enemy: Entity) {
    if let Some(walker) = world.get_mut::<Walker>(enemy) {
        walker.set_on(false);
    }
    if let Some(controller) = world.get_mut::<PlatformerController>(enemy) {
        controller.set_run(0.0);
    }
    if let Some(mover) = world.get_mut::<TopDownMover>(enemy) {
        mover.set_direction(Vec2::ZERO);
    }
    if let Some(steering) = world.get_mut::<Steering>(enemy) {
        steering.set_on(false);
    }
}

/// Flies `flyer` toward `point` at `pace` of its speed on the kit's
/// steering, its prefab's arrive easing in over its last 20 px: the
/// steering's target the point less the body's centre, so its centre
/// arrives there, at `pace`, switched on; it faces the point while the
/// direction its mover takes from it points across. At rest with no point
/// ([`rest`]). Whether its centre is within [`ARRIVED`] of the point.
pub fn fly(world: &mut World, flyer: Entity, point: Option<Vec2>, pace: f32) -> bool {
    let (Some(at), Some(point), Some(from)) = (
        centre(world, flyer),
        point,
        world.get::<Position>(flyer).map(|position| position.0),
    ) else {
        rest(world, flyer);
        return true;
    };
    let Some(steering) = world.get_mut::<Steering>(flyer) else {
        rest(world, flyer);
        return true;
    };
    steering.set_target(Target::point(point - (at - from)));
    steering.set_pace(pace);
    steering.set_on(true);
    let dt = world.resource::<Time>().delta();
    if steered_direction(world, flyer, dt).is_some_and(|direction| direction.x.abs() > 0.05) {
        face(world, flyer, point.x);
    }
    at.distance(point) <= ARRIVED
}

/// Whether `walker` stands on something.
#[must_use]
pub fn grounded(world: &World, walker: Entity) -> bool {
    world
        .get::<PlatformerController>(walker)
        .is_some_and(PlatformerController::grounded)
}

/// How near its goal across the kit's walker stands at it, px: a goal
/// this far past a distance stands a walker at that distance.
pub const STANDS_WITHIN: f32 = 12.0;

/// What a walker's last grounded step judged of the point [`walk_to`]
/// sends it to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Going {
    /// On its way, or not judged yet.
    On,
    /// It stands at the point's column.
    There,
    /// Its end lies before the point, where it waits.
    Stuck,
}

/// Walks `walker` its ground at `pace` of its run on the kit's walker, its
/// prefab's, which hops, steps down and leaps as its numbers let it and
/// turns at its ends; in the air it keeps its run.
pub fn wander(world: &mut World, walker: Entity, pace: f32) {
    if let Some(legs) = world.get_mut::<Walker>(walker) {
        legs.set_goal(None);
        legs.set_toward(None);
        legs.set_pace(pace);
        legs.set_on(true);
    }
}

/// Walks `walker` its ground at `pace`, turning at its ends ([`wander`]);
/// in the air it waits to land.
pub fn pace(world: &mut World, walker: Entity, pace: f32) {
    if grounded(world, walker) {
        wander(world, walker, pace);
    } else {
        rest(world, walker);
    }
}

/// Walks `walker` at its full run toward `point`'s side, as a chase does:
/// its walker turns to the point once it is 8 px off and waits at an end
/// before it.
pub fn chase_to(world: &mut World, walker: Entity, point: Vec2) {
    if let Some(legs) = world.get_mut::<Walker>(walker) {
        legs.set_goal(None);
        legs.set_toward(Some(Target::point(point)));
        legs.set_pace(1.0);
        legs.set_on(true);
    }
}

/// Walks `walker` to `point`'s column at `pace` of its run, its walker's
/// goal, which stands it within 12 px across of the point and waits at an
/// end before it. What its last grounded step judged of the goal it had,
/// when that lay within [`ARRIVED`] across of `point`: a goal the point
/// carries along, as a player's moving does.
pub fn walk_to(world: &mut World, walker: Entity, point: Vec2, pace: f32) -> Going {
    let Some(legs) = world.get_mut::<Walker>(walker) else {
        return Going::There;
    };
    let same = legs
        .goal()
        .is_some_and(|goal| (goal.x - point.x).abs() <= ARRIVED);
    let going = if same && legs.arrived() {
        Going::There
    } else if same && legs.blocked() {
        Going::Stuck
    } else {
        Going::On
    };
    legs.set_toward(None);
    legs.set_goal(Some(point));
    legs.set_pace(pace);
    legs.set_on(true);
    going
}

/// A crawler's patrol walks on its patrol's legs ([`crawler::legs`]).
fn enter_patrol(world: &mut World, enemy: Entity) {
    if kind(world, enemy) == Some(EnemyKind::Crawler) {
        crawler::legs(world, enemy, false);
    }
}

/// A crawler's chase, search and way home go on its hopping legs.
fn enter_chase(world: &mut World, enemy: Entity) {
    if kind(world, enemy) == Some(EnemyKind::Crawler) {
        crawler::legs(world, enemy, true);
    }
}

fn patrol(world: &mut World, enemy: Entity) {
    match kind(world, enemy) {
        Some(EnemyKind::Wisp) => wisp::patrol(world, enemy),
        Some(EnemyKind::Crawler) => crawler::patrol(world, enemy),
        Some(EnemyKind::Beetle) => beetle::patrol(world, enemy),
        Some(EnemyKind::Bat) => bat::patrol(world, enemy),
        Some(EnemyKind::Troll) => troll::patrol(world, enemy),
        Some(EnemyKind::Goblin) => goblin::patrol(world, enemy),
        None => rest(world, enemy),
    }
}

/// Its tell on spotting the player: it stops and faces where the alert
/// came from; a wisp flares, a troll roars, a goblin cackles. A fresh
/// alert, from its patrol or its way home, never from a search, shows its
/// "!", its [`ALERT_MARK`] effect, and stings: the cue's interval makes the
/// spotter's and its neighbours' one sting.
fn enter_alert(world: &mut World, enemy: Entity) {
    rest(world, enemy);
    let point = world
        .get::<Brain>(enemy)
        .and_then(|brain| brain.alert.or(brain.last_seen));
    if let Some(point) = point {
        face(world, enemy, point[0]);
    }
    // No state before: its first visit, out of its first patrol.
    let fresh = world
        .get::<StateMachine<EnemyState>>(enemy)
        .is_some_and(|machine| {
            machine
                .previous()
                .is_none_or(|before| matches!(before, EnemyState::Patrol | EnemyState::Return))
        });
    if fresh {
        EffectRequest::new(enemy, DataRef::by_id(ALERT_MARK)).apply(world);
        if let Some(at) = centre(world, enemy) {
            audio::play(world, Sound::Alerted, at);
        }
    }
    match kind(world, enemy) {
        Some(EnemyKind::Wisp) => wisp::flare(world, enemy),
        Some(EnemyKind::Troll) => troll::roar(world, enemy),
        Some(EnemyKind::Goblin) => goblin::cackle(world, enemy),
        _ => {}
    }
}

/// The alert lasts the kind's alert seconds, then the chase; a crawler
/// afraid of the light backs out meanwhile, as its patrol and chase do.
fn alert(world: &mut World, enemy: Entity) {
    let Some(kind) = kind(world, enemy) else {
        return;
    };
    if kind == EnemyKind::Crawler && crawler::afraid(world, enemy) {
        crawler::retreat(world, enemy);
    } else {
        rest(world, enemy);
    }
    if elapsed(world, enemy) >= super::info(world, kind).alert {
        if let Some(brain) = world.get_mut::<Brain>(enemy) {
            // A neighbour's alert gives it the point to chase toward.
            if brain.last_seen.is_none() {
                brain.last_seen = brain.alert;
            }
            brain.alert = None;
        }
        go(world, enemy, EnemyState::Chase);
    }
}

fn chase(world: &mut World, enemy: Entity) {
    match kind(world, enemy) {
        Some(EnemyKind::Wisp) => wisp::chase(world, enemy),
        Some(EnemyKind::Crawler) => crawler::chase(world, enemy),
        Some(EnemyKind::Beetle) => beetle::chase(world, enemy),
        Some(EnemyKind::Bat) => bat::chase(world, enemy),
        Some(EnemyKind::Troll) => troll::chase(world, enemy),
        Some(EnemyKind::Goblin) => goblin::chase(world, enemy),
        None => go(world, enemy, EnemyState::Search),
    }
}

fn enter_windup(world: &mut World, enemy: Entity) {
    rest(world, enemy);
    match kind(world, enemy) {
        Some(EnemyKind::Crawler) => crawler::enter_windup(world, enemy),
        Some(EnemyKind::Beetle) => beetle::enter_windup(world, enemy),
        Some(EnemyKind::Bat) => bat::enter_windup(world, enemy),
        Some(EnemyKind::Goblin) => goblin::enter_windup(world, enemy),
        Some(EnemyKind::Troll) => troll::enter_windup(world, enemy),
        Some(EnemyKind::Wisp) | None => {}
    }
}

fn windup(world: &mut World, enemy: Entity) {
    match kind(world, enemy) {
        Some(EnemyKind::Crawler) => crawler::windup(world, enemy),
        Some(EnemyKind::Beetle) => beetle::windup(world, enemy),
        Some(EnemyKind::Bat) => bat::windup(world, enemy),
        Some(EnemyKind::Troll) => troll::windup(world, enemy),
        Some(EnemyKind::Goblin) => goblin::windup(world, enemy),
        Some(EnemyKind::Wisp) | None => go(world, enemy, EnemyState::Chase),
    }
}

fn enter_attack(world: &mut World, enemy: Entity) {
    match kind(world, enemy) {
        Some(EnemyKind::Crawler) => crawler::enter_attack(world, enemy),
        Some(EnemyKind::Beetle) => beetle::enter_attack(world, enemy),
        Some(EnemyKind::Bat) => bat::enter_attack(world, enemy),
        Some(EnemyKind::Troll) => troll::enter_attack(world, enemy),
        Some(EnemyKind::Goblin) => goblin::enter_attack(world, enemy),
        Some(EnemyKind::Wisp) | None => {}
    }
}

fn attack(world: &mut World, enemy: Entity) {
    match kind(world, enemy) {
        Some(EnemyKind::Crawler) => crawler::attack(world, enemy),
        Some(EnemyKind::Beetle) => beetle::attack(world, enemy),
        Some(EnemyKind::Bat) => bat::attack(world, enemy),
        Some(EnemyKind::Troll) => troll::attack(world, enemy),
        Some(EnemyKind::Goblin) => goblin::attack(world, enemy),
        Some(EnemyKind::Wisp) | None => go(world, enemy, EnemyState::Recover),
    }
}

/// After an attack it stands for its kind's recovery, the step's slack
/// below it, then chases on sight or searches; a bat climbs back to its
/// roost first.
fn recover(world: &mut World, enemy: Entity) {
    let Some(kind) = kind(world, enemy) else {
        return;
    };
    if kind == EnemyKind::Bat {
        bat::recover(world, enemy);
        return;
    }
    rest(world, enemy);
    if elapsed(world, enemy) >= super::info(world, kind).recover - 1e-4 {
        let next = if sees(world, enemy) {
            EnemyState::Chase
        } else {
            EnemyState::Search
        };
        go(world, enemy, next);
    }
}

/// Its search begins at the point it last saw the player, a crawler's on
/// its hopping legs.
fn enter_search(world: &mut World, enemy: Entity) {
    if let Some(brain) = world.get_mut::<Brain>(enemy) {
        brain.search = brain.last_seen;
    }
    enter_chase(world, enemy);
}

/// It goes to the search's point and looks there for [`SEARCH_SECS`],
/// then goes home.
fn search(world: &mut World, enemy: Entity) {
    if elapsed(world, enemy) >= SEARCH_SECS {
        go(world, enemy, EnemyState::Return);
        return;
    }
    let point = world
        .get::<Brain>(enemy)
        .and_then(|brain| brain.search)
        .map(Vec2::from);
    match kind(world, enemy) {
        Some(EnemyKind::Wisp) => {
            wisp::seek(world, enemy, point);
        }
        Some(EnemyKind::Crawler) => {
            crawler::seek(world, enemy, point);
        }
        Some(EnemyKind::Beetle) => {
            beetle::seek(world, enemy, point);
        }
        Some(EnemyKind::Bat) => {
            bat::seek(world, enemy, point);
        }
        Some(EnemyKind::Troll) => {
            troll::seek(world, enemy, point);
        }
        Some(EnemyKind::Goblin) => {
            goblin::seek(world, enemy, point);
        }
        None => rest(world, enemy),
    }
}

/// A goblin's panic while it burns: its yelp and its startled skip away
/// from the player; then its flight. No other kind panics.
fn enter_panic(world: &mut World, enemy: Entity) {
    if kind(world, enemy) == Some(EnemyKind::Goblin) {
        goblin::enter_panic(world, enemy);
    }
}

fn panic(world: &mut World, enemy: Entity) {
    match kind(world, enemy) {
        Some(EnemyKind::Goblin) => goblin::panic(world, enemy),
        _ => go(world, enemy, EnemyState::Search),
    }
}

/// Back home, then on patrol.
fn home(world: &mut World, enemy: Entity) {
    let Some(home) = world.get::<Enemy>(enemy).map(Enemy::home) else {
        return;
    };
    let arrived = match kind(world, enemy) {
        Some(EnemyKind::Wisp) => wisp::seek(world, enemy, Some(home)),
        Some(EnemyKind::Crawler) => crawler::seek(world, enemy, Some(home)),
        Some(EnemyKind::Beetle) => beetle::seek(world, enemy, Some(home)),
        Some(EnemyKind::Bat) => bat::seek(world, enemy, Some(home)),
        Some(EnemyKind::Troll) => troll::seek(world, enemy, Some(home)),
        Some(EnemyKind::Goblin) => goblin::seek(world, enemy, Some(home)),
        None => true,
    };
    if arrived {
        go(world, enemy, EnemyState::Patrol);
    }
}

/// Whether `enemy` thinks nothing this step, and so is held: dead, more than
/// [`DORMANT_PAST`] from the player (or with no player), frozen or stunned.
fn asleep(world: &World, enemy: Entity, player: Option<Vec2>) -> bool {
    let dead = world.get::<Health>(enemy).is_none_or(Health::is_dead);
    let far = match (player, centre(world, enemy)) {
        (Some(player), Some(at)) => at.distance(player) > DORMANT_PAST,
        _ => true,
    };
    dead || far || has_status(world, enemy, FROZEN) || has_status(world, enemy, STUNNED)
}

/// The enemies, in entity order.
fn enemies(world: &World) -> Vec<Entity> {
    let mut enemies: Vec<Entity> = world
        .query::<(Entity, &Enemy)>()
        .map(|(entity, _)| entity)
        .collect();
    enemies.sort_unstable_by_key(|entity| entity.id());
    enemies
}

/// `enemy_sight`, in the intent phase, after the kit's perception has
/// looked (every [`super::LOOK_EVERY`] seconds, from its eye, over the tiles, the
/// static bodies and the bodies tagged to hide, its prefab's
/// `perception`): an awake enemy keeps in its brain whether its last look
/// saw the player, and where, and a sight that turns on sends [`Spotted`].
/// For a load's first [`super::LOOK_EVERY`] seconds, before the kit's perception,
/// which no save holds, has looked for each, a sight the save held stays
/// on ([`FirstLooks`]).
pub fn sight(world: &mut World) {
    let dt = world.resource::<Time>().delta();
    if dt <= 0.0 {
        return;
    }
    let Some((player, at)) = player(world) else {
        return;
    };
    let settling = world.get_resource_mut::<FirstLooks>().is_some_and(|left| {
        let settling = left.0 > 0.0;
        left.0 -= dt;
        settling
    });
    let mut spotted = Vec::new();
    for enemy in enemies(world) {
        if asleep(world, enemy, Some(at)) {
            continue;
        }
        let point = seen(world, enemy, player);
        let from = centre(world, enemy);
        let Some(brain) = world.get_mut::<Brain>(enemy) else {
            continue;
        };
        let was = brain.seeing;
        if let Some(point) = point {
            brain.last_seen = Some(point.to_array());
            brain.seeing = true;
        } else if !settling {
            brain.seeing = false;
        }
        if brain.seeing
            && !was
            && let Some(from) = from
        {
            spotted.push(Spotted {
                spotter: enemy,
                at: from,
                player,
            });
        }
    }
    if let Some(queue) = world.get_resource_mut::<EventQueue<Spotted>>() {
        for event in spotted {
            queue.send(event);
        }
    }
}

/// Whether `state` is the chase or the attack it leads to, or a goblin's
/// panic, which an alert does not cut short.
fn chasing(state: EnemyState) -> bool {
    matches!(
        state,
        EnemyState::Alert
            | EnemyState::Chase
            | EnemyState::WindUp
            | EnemyState::Attack
            | EnemyState::Recover
            | EnemyState::Panic
    )
}

/// `enemy_alerts`, in the intent phase after the sight: each spotting gives
/// every awake enemy within [`ALERT_REACH`] of the one that saw, itself
/// too, that is not already chasing, the point it saw from; it enters its
/// alert at its next visit.
pub fn alerts(world: &mut World, cursor: &mut EventCursor<Spotted>) {
    let Some(queue) = world.get_resource::<EventQueue<Spotted>>() else {
        return;
    };
    let events: Vec<Spotted> = cursor.read(queue).copied().collect();
    let player = player(world).map(|(_, at)| at);
    for spotted in events {
        let Some(from) = centre(world, spotted.spotter) else {
            continue;
        };
        let target = world
            .get::<Brain>(spotted.spotter)
            .and_then(|brain| brain.last_seen);
        for enemy in enemies(world) {
            if asleep(world, enemy, player)
                || centre(world, enemy).is_none_or(|at| at.distance(from) > ALERT_REACH)
            {
                continue;
            }
            let Some(state) = world
                .get::<StateMachine<EnemyState>>(enemy)
                .map(|machine| machine.pending().unwrap_or(machine.state()))
            else {
                continue;
            };
            if chasing(state) {
                continue;
            }
            if let Some(brain) = world.get_mut::<Brain>(enemy) {
                brain.alert = target.or(Some(spotted.at.to_array()));
            }
            go(world, enemy, EnemyState::Alert);
        }
    }
}

/// The effect a fresh alert's "!" is: [`ALERTED`] for its seconds, on the
/// kit's clock, saved with its time.
pub const ALERT_MARK: &str = "alert_mark";
/// The tag a foe holds while its "!" shows.
pub const ALERTED: &str = "mark.alert";

/// Starts `foe`'s rest after an attack: a fresh [`Cooldown`] of its
/// prefab's `cooldown.seconds` that elapses once, over the one it holds or
/// in its place, which the kit's tick spends before the machine each step,
/// held or not. A foe whose prefab names no cooldown rests nothing.
pub fn start_rest(world: &mut World, foe: Entity) {
    if let Some(seconds) = rest_seconds(world, foe) {
        world.insert(foe, Cooldown::new(seconds).with_count(1));
    }
}

/// Whether `foe` may attack again: its cooldown has no elapse left, or it
/// holds none, as a fresh foe's spent one and an older record's stripped
/// one stand.
#[must_use]
pub fn rested(world: &World, foe: Entity) -> bool {
    world
        .get::<Cooldown>(foe)
        .is_none_or(|cooldown| cooldown.remaining() == Some(0))
}

/// The seconds of `foe`'s rest, its prefab's `cooldown.seconds`, read from
/// the prefab registry as [`super::restored`] reads its health's policy.
fn rest_seconds(world: &World, foe: Entity) -> Option<f32> {
    let mine = world.get::<Enemy>(foe)?;
    let seconds = world
        .get_resource::<PrefabRegistry>()?
        .get(super::prefab(mine.kind, mine.variant))?
        .components
        .get("cooldown")?
        .get("seconds")?
        .as_f64()?;
    (seconds > 0.0).then_some(seconds as f32)
}

/// Whether `foe`'s windowed attack still hits: its hitbox's window, which
/// its ability's `hitbox` payload opened, runs. The bat's dive and the
/// beetle's charge end once it disarms.
#[must_use]
pub fn armed(world: &World, foe: Entity) -> bool {
    world
        .get::<Hitbox>(foe)
        .is_some_and(|hitbox| hitbox.window().is_some() && hitbox.is_armed())
}

/// `enemy_hold`, in the intent phase before the machine: each enemy that
/// thinks nothing this step is held (dead, dormant, frozen or stunned) and
/// its mover put at rest, the others let go. A stun replaces a wind-up's
/// tell with the recovery, so the attack never lands; a freeze holds it,
/// so the tell resumes at the thaw with the time it had left. A frozen
/// flyer falls on a borrowed controller, its own mover set aside until the
/// thaw; a frozen bat shatters once it lands. A frozen enemy's touch is
/// switched off until the thaw too, so a frozen crawler chills nothing and
/// a thrown one hurts by the throw.
pub fn hold(world: &mut World) {
    let player = player(world).map(|(_, at)| at);
    for enemy in enemies(world) {
        let held = asleep(world, enemy, player);
        let frozen = has_status(world, enemy, FROZEN);
        let stunned = has_status(world, enemy, STUNNED);
        swap_driver(world, enemy, frozen);
        swap_touch(world, enemy, frozen);
        if frozen && kind(world, enemy) == Some(EnemyKind::Bat) {
            bat::land(world, enemy);
        }
        let Some(machine) = machine_of(world, enemy) else {
            continue;
        };
        if stunned && machine.state() == EnemyState::WindUp {
            machine.go(EnemyState::Recover);
        }
        machine.set_held(held);
        if held {
            rest(world, enemy);
        }
    }
}

/// A flyer's driver for its state: frozen, a borrowed controller with no
/// input, so it falls, its own mover set aside; thawed, its own mover back
/// where it is.
fn swap_driver(world: &mut World, enemy: Entity, frozen: bool) {
    let flyer = kind(world, enemy).is_some_and(|kind| super::info(world, kind).flyer);
    if !flyer {
        return;
    }
    if frozen {
        if let Some(mover) = world.get::<TopDownMover>(enemy).cloned() {
            world.remove_component::<TopDownMover>(enemy);
            world.insert(enemy, Displaced(mover));
            let borrowed = PlatformerController::new(1.0, 1.0).with_filter(super::walk_filter());
            world.insert(enemy, borrowed);
        }
    } else if let Some(Displaced(mut mover)) = world.get::<Displaced>(enemy).cloned() {
        world.remove_component::<Displaced>(enemy);
        world.remove_component::<PlatformerController>(enemy);
        // A mover set aside has run, since movers run before effects land
        // in a step; a load's leaves the flag out, so its first step back
        // would stand still.
        mover.set_started(true);
        world.insert(enemy, mover);
    }
}

/// An enemy's touch for its state: frozen, switched off, its targets'
/// times kept; thawed, on again with them; dead, left off, as its death
/// policy's `disarm` switched it.
fn swap_touch(world: &mut World, enemy: Entity, frozen: bool) {
    if world.get::<Health>(enemy).is_some_and(Health::is_dead) {
        return;
    }
    if let Some(touch) = world.get_mut::<ContactDamage>(enemy)
        && touch.is_on() == frozen
    {
        touch.set_on(!frozen);
    }
}

/// `enemy_deaths`, in the react phase after the step's reactions: each
/// enemy a hit killed, whose death policy's `disarm` switched its touch
/// and hitbox off at the kill, ends in one burst by its state, and its
/// sprite goes with it.
pub fn deaths(world: &mut World, cursor: &mut EventCursor<Damaged>) {
    let Some(events) = world.get_resource::<EventQueue<Damaged>>() else {
        return;
    };
    let killed: Vec<Entity> = cursor
        .read(events)
        .filter(|hit| hit.killed && world.has::<Enemy>(hit.entity))
        .map(|hit| hit.entity)
        .collect();
    for enemy in killed {
        end(world, enemy);
    }
}

/// An enemy's one burst: a shatter if frozen, gore if an iron blow killed
/// it this step, a burn-out if burning, a poof otherwise; its sprite
/// hidden.
fn end(world: &mut World, enemy: Entity) {
    end_effect(world, enemy, &DataRef::by_id(ALERT_MARK));
    let Some(at) = centre(world, enemy) else {
        return;
    };
    if let Some(visibility) = world.get_mut::<Visibility>(enemy) {
        visibility.visible = false;
    }
    if has_status(world, enemy, FROZEN) {
        spawn_key_burst(world, "ex10_ice_shatter", at);
        elements::ice_pulse(world, at, 64.0, true);
    } else if elements::systems::iron_killed(world, enemy) {
        spawn_key_burst(world, "ex10_gore_burst", at);
    } else if has_status(world, enemy, BURNING) {
        spawn_key_burst(world, "ex10_burn_out", at);
    } else {
        spawn_key_burst(world, "ex10_poof", at);
    }
}

/// The tag a live foe holds while its machine is held: dead, dormant,
/// frozen or stunned ([`hold`]), which its animator holds its clip by.
pub const HELD: &str = "state.held";
/// The tags a troll holds while it holds something over its head, a
/// crawler while it stands inside its fear's edge and a bat while it hangs
/// at its roost.
pub const TROLL_HOLDING: &str = "troll.holding";
pub const CRAWLER_AFRAID: &str = "crawler.afraid";
pub const BAT_ROOSTING: &str = "bat.roosting";
/// The tag a live foe holds while its search has run
/// [`SEARCH_MARK_AFTER`](super::SEARCH_MARK_AFTER), on its machine's saved
/// and held-aware time: its "?" look shows while it holds it and no "!".
pub const SEARCHING: &str = "mark.search";

/// Every tag [`foe_tags`] keeps.
fn foe_tag_names() -> impl Iterator<Item = &'static str> {
    EnemyState::ALL
        .into_iter()
        .map(EnemyState::tag)
        .chain([HELD])
        .chain(Strike::ALL.into_iter().map(Strike::tag))
        .chain([TROLL_HOLDING, CRAWLER_AFRAID, BAT_ROOSTING, SEARCHING])
}

/// The tags `foe` holds now: none dead; else its state's, [`HELD`] while
/// its machine is held, its brain's strike's, its kind's own while
/// [`troll::held`], [`crawler::afraid`] or [`bat::roosting`] says so, and
/// [`SEARCHING`] once its search has run its first
/// [`SEARCH_MARK_AFTER`](super::SEARCH_MARK_AFTER).
fn wanted_tags(world: &World, foe: Entity) -> [Option<&'static str>; 5] {
    let live = world
        .get::<Health>(foe)
        .is_some_and(|health| !health.is_dead());
    let Some(machine) = world.get::<StateMachine<EnemyState>>(foe).filter(|_| live) else {
        return [None; 5];
    };
    let strike = world.get::<Brain>(foe).and_then(|brain| brain.strike);
    let own = match kind(world, foe) {
        Some(EnemyKind::Troll) => troll::held(world, foe).is_some().then_some(TROLL_HOLDING),
        Some(EnemyKind::Crawler) => crawler::afraid(world, foe).then_some(CRAWLER_AFRAID),
        Some(EnemyKind::Bat) => bat::roosting(world, foe).then_some(BAT_ROOSTING),
        _ => None,
    };
    let searching = machine.state() == EnemyState::Search
        && machine.elapsed() >= super::SEARCH_MARK_AFTER - 1e-4;
    [
        Some(machine.state().tag()),
        machine.is_held().then_some(HELD),
        strike.map(Strike::tag),
        own,
        searching.then_some(SEARCHING),
    ]
}

/// `foe_tags`, in the react phase after the deaths: each foe's tags from
/// its machine, its brain and its kind's rules, which its prefab's clip
/// rules and looks read (`D-247`): `state.<state>`, [`HELD`], its strike's
/// `strike.<strike>` and its kind's own; a dead one holds none. Only a
/// changed tag is inserted or removed. `foes` is the step's scratch list.
pub fn foe_tags(world: &mut World, foes: &mut Vec<Entity>) {
    foes.clear();
    foes.extend(world.query::<(Entity, &Enemy)>().map(|(entity, _)| entity));
    for &foe in foes.iter() {
        let wanted = wanted_tags(world, foe);
        let Some(tags) = world.get_mut::<Tags>(foe) else {
            continue;
        };
        for tag in foe_tag_names() {
            let want = wanted.contains(&Some(tag));
            if want != tags.has(tag) {
                if want {
                    tags.insert(tag);
                } else {
                    tags.remove(tag);
                }
            }
        }
    }
}

/// The troll's walk frames its feet land on, where its steps sound.
const TROLL_STEPS: [usize; 2] = [0, 4];
/// The troll's walks, the armoured and the stripped one's too.
const TROLL_WALKS: [&str; 3] = [
    "ex10_troll_walk",
    "ex10_troll_armoured_walk",
    "ex10_troll_stripped_walk",
];

/// `enemy_clips`, in the present phase after the kit's character animator,
/// which shows each enemy's clip by the rules its prefab holds over the
/// tags [`foe_tags`] keeps, holding its frame while [`HELD`], and before
/// the late look pass: a troll's feet sound as they land, and a kind whose
/// body is off its frame's centre (the troll) draws a `_left` frame, its
/// right one mirrored, shifted by twice the difference, its body over its
/// box, where the looks and the bar find it. The physics sync writes the
/// transform again each frame.
pub fn clips(world: &mut World) {
    for enemy in enemies(world) {
        steps(world, enemy);
        mirror(world, enemy);
    }
}

/// A troll's step, when its walk reaches a frame its foot lands on: the
/// clip and frame its animator shows against those [`Shown`] kept.
fn steps(world: &mut World, enemy: Entity) {
    let (Some(state), Some(shown)) = (
        world.get::<AnimationState>(enemy),
        world.get::<Shown>(enemy),
    ) else {
        return;
    };
    let frame = state.frame_index as usize;
    let walking = TROLL_WALKS
        .iter()
        .any(|walk| state.animation_id.starts_with(walk));
    let changed = (shown.clip != state.animation_id).then(|| state.animation_id.clone());
    let landed = changed.is_some() || shown.frame != frame;
    if let Some(shown) = world.get_mut::<Shown>(enemy) {
        shown.frame = frame;
        if let Some(clip) = changed {
            shown.clip = clip;
        }
    }
    if walking
        && landed
        && TROLL_STEPS.contains(&frame)
        && let Some(at) = centre(world, enemy)
    {
        audio::play(world, Sound::TrollStep, at);
    }
}

/// Shifts a left-facing enemy's drawing so its mirrored frame's body sits
/// over its box.
fn mirror(world: &mut World, enemy: Entity) {
    let Some(mine) = world.get::<Enemy>(enemy).copied() else {
        return;
    };
    let body = super::body(world, mine.kind);
    let shift = 2.0 * body.centre.x - body.frame.x;
    if heading_of(world, enemy) == Some(-1.0)
        && shift != 0.0
        && let Some(transform) = world.get_mut::<Transform>(enemy)
    {
        transform.position.x += shift;
    }
}
