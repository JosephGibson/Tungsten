//! The tomes' systems: the take on the kit's interact and the panel over
//! the book the player's interactor focuses.

use glam::Vec2;
use tungsten::SceneEntity;
use tungsten::core::{
    AnimationState, Entity, EventCursor, EventQueue, Sprite, Transform, Visibility, World,
};
use tungsten::kit::{
    Health, Interacted, Interactor, Lifetime, Line, Modifier, PlatformerController, Shield, Stats,
    TagFilter, WorldCue,
};

use super::components::{Tome, TomeKind, Tomes};
use super::{
    ARCANE_FACTOR, ARCANE_SOURCE, BOUND_CENTRE, BOUND_CLIP, BOUND_COST, BOUND_SECS, BOUND_Z,
    PACT_DELAY, PACT_RECHARGE, PACT_SHIELD, PACT_SOURCE, TAKE_CENTRE, TAKE_SECS, TAKE_Z, focused,
};
use crate::features::combat::{SPELL, STATUS_THRESHOLD};
use crate::features::run::Run;
use crate::features::spells::SPELL_COST;
use crate::features::spells::hud;
use crate::game::GAMEPLAY;
use crate::shared::despawn_tree;
use crate::shell;

/// The pact's factor on the player's [`STATUS_THRESHOLD`]: 50 to 40, as
/// the kit's ladder had it at 30 plus a fifth of the halved health.
pub const PACT_THRESHOLD: f32 = 0.8;

/// The run's player while it lives.
fn live_player(world: &World) -> Option<Entity> {
    let player = world.get_resource::<Run>()?.player;
    world
        .get::<Health>(player)
        .is_some_and(|health| !health.is_dead())
        .then_some(player)
}

/// `tomes_take`, in the tick phase before the kit's `stats_apply`: the live
/// player takes each book it used in the last step, the kit's
/// [`Interacted`], which its interactor sends once a press, a press being
/// fresh in one fixed step alone, so a frame of two steps takes one book.
/// Its kind joins the player's [`Tomes`], its change applies ([`apply`]),
/// its take clip plays at its centre with its world cue, the tome data's
/// `take_cue`, its key burst and its pickup sound, and the book goes with
/// its children.
pub fn take(world: &mut World, used: &mut EventCursor<Interacted>) {
    let Some(events) = world.get_resource::<EventQueue<Interacted>>() else {
        return;
    };
    let presses: Vec<Interacted> = used.read(events).copied().collect();
    let Some(player) = live_player(world) else {
        return;
    };
    for press in presses.iter().filter(|press| press.interactor == player) {
        let book = press.interactable;
        let (Some(&Tome { kind }), Some(at)) =
            (world.get::<Tome>(book), super::centre(world, book))
        else {
            continue;
        };
        match world.get_mut::<Tomes>(player) {
            Some(tomes) => tomes.0.push(kind),
            None => world.insert(player, Tomes(vec![kind])),
        }
        apply(world, player, kind);
        despawn_tree(world, book);
        let (clip, cue) = {
            let tome = super::data(world, kind);
            (tome.take_clip.clone(), tome.take_cue.clone())
        };
        one_shot(world, &clip, at - TAKE_CENTRE, TAKE_SECS, TAKE_Z);
        WorldCue::new(cue, at).play(world);
    }
}

/// What taking `kind` changes on `player`. The pact: half the maximum
/// health for good, a `Mul(0.5)` on `max_health` that `stats_apply` writes
/// into `Health` in the take's own step, keeping its share, its status
/// threshold with it ([`PACT_THRESHOLD`], 50 to 40, as the ladder's fifth
/// of its health had it), and a full
/// shield of [`PACT_SHIELD`] that recharges [`PACT_RECHARGE`] a second
/// [`PACT_DELAY`] seconds after a hit. Bounding: an air jump past the
/// controller's free one costs [`BOUND_COST`] mana, with no cap. Arcane
/// power: [`SPELL_COST`] at a base of 1 where the player lacks it, an older
/// save's, times [`ARCANE_FACTOR`], and a line on its `damage_dealt`, at a
/// base of 1 where it lacks the stat, of [`ARCANE_FACTOR`] on the hits in
/// the [`SPELL`] context.
fn apply(world: &mut World, player: Entity, kind: TomeKind) {
    match kind {
        TomeKind::Pact => {
            if let Some(stats) = world.get_mut::<Stats>(player) {
                stats.add_modifier(Stats::MAX_HEALTH, PACT_SOURCE, Modifier::Mul(0.5));
                let threshold = Modifier::Mul(PACT_THRESHOLD);
                stats.add_modifier(STATUS_THRESHOLD, PACT_SOURCE, threshold);
            }
            let shield = Shield::new(PACT_SHIELD).with_recharge(PACT_RECHARGE, PACT_DELAY);
            world.insert(player, shield);
        }
        TomeKind::Bounding => {
            if let Some(controller) = world.get_mut::<PlatformerController>(player) {
                controller.set_air_jump_cost(Some(("mana", BOUND_COST)));
            }
        }
        TomeKind::Arcane => {
            if let Some(stats) = world.get_mut::<Stats>(player) {
                for stat in [SPELL_COST, Stats::DAMAGE_DEALT] {
                    if stats.base(stat).is_none() {
                        stats.set_base(stat, 1.0);
                    }
                }
                stats.add_modifier(SPELL_COST, ARCANE_SOURCE, Modifier::Mul(ARCANE_FACTOR));
                let spells = TagFilter::new().all([SPELL]);
                let line = Line::new(Modifier::Mul(ARCANE_FACTOR)).with(spells);
                stats.add_line(Stats::DAMAGE_DEALT, ARCANE_SOURCE, line);
            }
        }
    }
}

/// A bound's ring, opening under `feet`: its sparks, its trail and its
/// sound are the paid `air_jumped` rule's, in `cue_rules/sounds.json`.
pub fn bound(world: &mut World, feet: Vec2) {
    one_shot(world, BOUND_CLIP, feet - BOUND_CENTRE, BOUND_SECS, BOUND_Z);
}

/// The clip `clip` once, its sprite's top-left at `corner` at `z`, shown
/// (the sprite extract draws only what says so), owned by gameplay and gone
/// `secs` later, as it ends.
fn one_shot(world: &mut World, clip: &str, corner: Vec2, secs: f32, z: i32) {
    let Some(frame) = crate::shared::clip_sprite(world, clip) else {
        return;
    };
    let mut sprite = Sprite::new(frame);
    sprite.z_order = z;
    world.spawn_with((
        Transform::from_position(corner),
        sprite,
        Visibility { visible: true },
        AnimationState::new(clip),
        Lifetime::new(secs),
        SceneEntity { state_id: GAMEPLAY },
    ));
}

/// `tomes_panel`, in `PostUpdate` after the camera's update: while gameplay
/// is on top, the HUD's panel stands over the book the live player's
/// interactor focuses and hides with none. Under a pause its root hides
/// with gameplay's cover, and this leaves it be. A dead player's
/// interactor goes, so the kit's prompt goes with the panel.
pub fn panel(world: &mut World) {
    let player = live_player(world);
    if let (None, Some(dead)) = (player, world.get_resource::<Run>().map(|run| run.player)) {
        world.remove_component::<Interactor>(dead);
    }
    if shell::top(world) != Some(GAMEPLAY) {
        return;
    }
    let book = player.and_then(|player| focused(world, player));
    hud::panel(world, book.map(|(_, kind, at)| (kind, at)));
}
