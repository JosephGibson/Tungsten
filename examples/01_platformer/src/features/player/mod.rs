//! The player: a wizard on the kit's platformer controller, from the
//! `player` prefab, which the camera follows. The prefab holds its kit
//! items: input, the controller with one air jump, the aim, health,
//! hurtbox, knockback, hit flash, the hit's cues, facing, the character
//! animator and the camera target. 01 adds the staff light, which the code
//! names the lantern and which burns mana, the satchel, the zoom, the kill
//! row, the bursts its moves raise, the land, air-jump and hurt one-shots,
//! a cast's gesture and the staff's flare, and the jump's shove that throws
//! off what buries it.

pub mod components;
pub mod systems;

use glam::Vec2;
use tungsten::core::{Entity, EventCursor, Schedule, Stage, World, system};
use tungsten::kit::{
    ACTION_INPUT, CHARACTER_ANIMATOR, CUES, CharacterAnimator, DespawnOutside, Modifier, Phase,
    Stats, TagFilter, Tags, WorldBounds, ensure_phases,
};
use tungsten::{Plugin, SceneEntity};

use crate::features::combat::{BLAST, CRIT_CHANCE, CRIT_FACTOR, PLAYER_BLAST_SHARE};
use crate::features::level::components::Glow;
use crate::features::level::{self, GLOWS};
use crate::game::GAMEPLAY;
use crate::shared::{self, BODIES, Body, Bursts, SaveId, Saved};
use components::{Lantern, LanternAnchors, Moves, StaffGlow};

/// The player's prefab, by its manifest ID.
pub const PLAYER_PREFAB: &str = "player";
/// The name the player's save ID derives from ([`SaveId::authored`]),
/// which no map object takes.
pub const SAVE_NAME: &str = "player";
/// The side of the square the player's status overlays draw in, centred on
/// his body: the courier's 64 px frame, which they were drawn for.
pub const OVERLAY_SIDE: f32 = 64.0;
/// Game seconds a landing holds the land clip.
pub const LAND_SECS: f32 = 0.18;
/// Game seconds a cast's pose holds and the staff flares; a pressed
/// spell's clip, its ability's, lasts its own length.
pub const CAST_SECS: f32 = 0.3;
/// The pose tags, held while a pour's or a shot's [`CAST_SECS`] run, whose
/// rules in the player's prefab show the staff's and the pistol's strips
/// on the kit's animator, standing.
pub const POURING: &str = "state.pouring";
pub const AIMING: &str = "state.aiming";
/// The staff's flare over a cast: the staff light's halo radius, its hot
/// core and its light, each times the prefab's; its reach stays the
/// prefab's, which the crawlers' edge reads.
pub const FLARE_RADIUS: f32 = 1.35;
pub const FLARE_CORE: f32 = 1.6;
pub const FLARE_LIGHT: f32 = 1.5;
/// The staff light's own look: as it lights, its halo, core and lights
/// kindle from [`KINDLE_FROM`] of the prefab's to [`KINDLE_PEAK`] of it over
/// the first [`KINDLE_RISE`] of [`KINDLE_SECS`], and settle back to it; as
/// it gutters out they fade to nothing over [`GUTTER_SECS`], sputtering.
pub const KINDLE_SECS: f32 = 0.45;
pub const KINDLE_RISE: f32 = 0.25;
pub const KINDLE_FROM: f32 = 0.2;
pub const KINDLE_PEAK: f32 = 1.45;
pub const GUTTER_SECS: f32 = 0.7;
/// The staff light: its ability, which burns mana each step it is lit, the
/// tag its effect grants while it burns, the mana it relights at after
/// guttering out, and the puff it gutters with (L5's first half, Q15).
pub const STAFF_LIGHT: &str = "staff_light";
pub const STAFF_LIT: &str = "staff.lit";
pub const RELIGHT_MANA: f32 = 10.0;
pub const GUTTER_PUFF: &str = "ex10_staff_gutter";
/// The action that opens the satchel, the kit's inventory screen over the
/// player's `inventory`: I or the pad's Select, labelled "Satchel".
pub const SATCHEL: &str = "inventory";

/// The zoom's range over the window's base, and one press's step.
pub const ZOOM_MIN: f32 = 0.35;
pub const ZOOM_MAX: f32 = 3.0;
pub const ZOOM_STEP: f32 = 0.25;
/// The controller's jump speed, as the prefab sets it.
pub const JUMP_SPEED: f32 = 1280.0;
/// The jump's shove: the bodies over the head and shoulders, in a box this
/// tall and as wide as the courier and [`SHOVE_SIDE`] each side, take
/// [`SHOVE_OVER`] over their mass, faster than the courier's rise, and
/// those beside it, this wide each side, [`SHOVE_BESIDE`]; a jump they
/// blocked, the courier within [`STUCK_BY`] of its press, is launched again
/// at [`JUMP_SPEED`] the next step.
pub const SHOVE_HEAD: f32 = 48.0;
pub const SHOVE_SIDE: f32 = 16.0;
pub const SHOVE_OVER: f32 = 1600.0;
pub const SHOVE_BESIDE: f32 = 600.0;
pub const STUCK_BY: f32 = 2.0;

/// How far the player draws a pickup in, its prefab's `pickup_radius`
/// stat: restated so a save can move an older player's reach to it.
pub const PICKUP_RADIUS: f32 = 192.0;

/// The player's full health at every difficulty, its prefab's
/// `max_health` stat and `health.max`: a hazard's touch takes 34, so it
/// falls on the third. Restated so a save can move an older player's
/// maximum to it.
pub const MAX_HEALTH: f32 = 100.0;

/// The player as a plugin: the `player` marker its prefab names, the
/// lantern's anchors, its actions and its staff light in the intent phase
/// before the spells, the jump's shove there before the controller, the
/// kill row in the
/// overlap phase, its hurt and its moves' bursts in the react phase, and in
/// the present
/// phase its one-shot clips after the animator and its lantern's glow
/// before the level draws the glows.
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        // Before the manifest loads, which checks each prefab's components.
        world.register_component::<components::Player>("player");
        world.register_saved::<components::Lantern>("lantern");
        world.register_data_kind::<LanternAnchors>("lantern_anchors");
        world.register_data_kind::<Body>(BODIES);
        ensure_phases(schedule);
        let mut cursor = EventCursor::new();
        // Before the kit's cues, which play its sound in the same step.
        let hurt = system("player_hurt", move |world: &mut World| {
            systems::hurt(world, &mut cursor);
        })
        .before(CUES);
        // Before the spells, so a cast at full mana leaves its cost alone.
        let staff = system("player_staff_light", systems::staff_light)
            .after("player_actions")
            .before("spells_cast");
        let unstick = system("player_unstick", systems::unstick).after(ACTION_INPUT);
        let fixed = [
            (Phase::Intent, system("player_actions", systems::actions)),
            (Phase::Intent, staff),
            (Phase::Intent, unstick),
            (Phase::React, hurt),
            (Phase::React, system("player_moves", systems::moves)),
        ];
        for (phase, desc) in fixed {
            schedule.add(Stage::FixedUpdate, phase.join(desc));
        }
        let clips = system("player_clips", systems::clips).after(CHARACTER_ANIMATOR);
        let lantern = system("player_lantern", systems::lantern)
            .after("player_clips")
            .before(GLOWS);
        for desc in [clips, lantern] {
            schedule.add(Stage::PostUpdate, Phase::Present.join(desc));
        }
    }
}

/// What a cast shows the wizard doing, by its spell or the gun, for
/// [`CAST_SECS`]: a pressed spell's flare, its clip its ability's, or,
/// standing, a pose along the aim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gesture {
    /// A pressed spell: the staff flares, and its ability's clip, a twin
    /// set by the aim, plays on the kit's animator (a toss, a bolt, a push
    /// or a conjuring strike).
    Cast,
    /// The held sprays and the small balls: the staff levelled along the
    /// aim, a pose.
    Pour,
    /// A shot: the pistol along the aim, a pose.
    Shoot,
}

/// The rule that kills a player who falls past the map's kill row or
/// leaves the level's box by a side: the kit's `despawn_outside` over a
/// region, killing, built from the map's [`level::KILL_MARKER`] place and
/// the run's `WorldBounds`. The kit tests the entity's point, its
/// `Position`, so the region is where that point may be: past the kill row
/// by the body's centre, past a side by its whole box, and never over the
/// top, where a bound may carry the wizard and gravity brings him back.
/// None before the level has spawned.
fn fall_rule(world: &World) -> Option<DespawnOutside> {
    let bounds = world.get_resource::<WorldBounds>()?;
    let kill = level::marker(world, level::KILL_MARKER)?;
    let (centre, half) = (body(world).centre, body(world).half);
    let min = Vec2::new(bounds.min().x - centre.x - half.x, f32::MIN);
    let max = Vec2::new(bounds.max().x - centre.x + half.x, kill.y - centre.y);
    Some(DespawnOutside::region(min, max).killing())
}

/// Spawns the player with its body's centre at `centre`, owned by gameplay,
/// at its prefab's health, with the save ID of [`SAVE_NAME`], its body
/// from its data ([`shared::fit_body`]), its staff light off, and its
/// prefab's glow at its staff's orb ([`systems::anchor`]), kept for the
/// staff's flare, and the rule a fall kills it by ([`fall_rule`]). Its
/// prefab's crit and blast share are the values 01's code names, which a
/// debug build checks ([`holds_combat_values`]).
pub fn spawn(world: &mut World, centre: Vec2) -> Entity {
    let at = centre - body(world).centre;
    let id = SaveId::authored(SAVE_NAME);
    let falls = fall_rule(world);
    if falls.is_none() {
        log::warn!("the player spawns before its level: no fall kills it");
    }
    let prepared = world
        .prepare_prefab(PLAYER_PREFAB, at.to_array())
        .expect("the manifest's prefabs load with it")
        .with((
            SceneEntity { state_id: GAMEPLAY },
            Saved::kept(id),
            Lantern::default(),
            Moves::default(),
        ));
    let player = match falls {
        Some(rule) => prepared.with((rule,)),
        None => prepared,
    }
    .spawn(world);
    shared::fit_body(world, player, PLAYER_PREFAB);
    debug_assert!(
        holds_combat_values(world, player),
        "player.json's crit_chance, crit_multiplier and hit.blast damage_taken line are CRIT_CHANCE, CRIT_FACTOR and PLAYER_BLAST_SHARE"
    );
    let anchor = systems::anchor(world, player);
    if let Some(glow) = world.get_mut::<Glow>(player) {
        glow.offset = anchor.unwrap_or(glow.offset);
        let glow = *glow;
        world.insert(player, StaffGlow(glow));
    }
    world.insert_resource(Bursts::default());
    player
}

/// Whether `player`'s stats hold [`CRIT_CHANCE`], [`CRIT_FACTOR`] as its
/// `crit_multiplier`, and its `damage_taken` line for [`BLAST`] at
/// [`PLAYER_BLAST_SHARE`]: the values its prefab gives the kit's rules.
#[must_use]
pub fn holds_combat_values(world: &World, player: Entity) -> bool {
    let Some(stats) = world.get::<Stats>(player) else {
        return false;
    };
    let blasts = TagFilter::new().all([BLAST]);
    stats.get(Stats::CRIT_CHANCE) == Some(CRIT_CHANCE)
        && stats.get(Stats::CRIT_MULTIPLIER) == Some(CRIT_FACTOR)
        && stats.lines().any(|(stat, _, line)| {
            stat == Stats::DAMAGE_TAKEN
                && line.modifier() == Modifier::Mul(PLAYER_BLAST_SHARE)
                && line.context_filter() == &blasts
        })
}

/// Shows a cast by `player` with `gesture`, for [`CAST_SECS`]:
/// a spell's flares the staff; a shot, the gun's, leaves it be. A pour or a
/// shot cuts a pressed spell's clip short and takes its pose's tag at once,
/// the other's going, so a switch shows its pose on its first frame.
pub fn cast(world: &mut World, player: Entity, gesture: Gesture) {
    if matches!(gesture, Gesture::Pour | Gesture::Shoot)
        && let Some(animator) = world.get_mut::<CharacterAnimator>(player)
    {
        animator.stop();
    }
    pose_tags(world, player, Some(gesture));
    if let Some(moves) = world.get_mut::<Moves>(player) {
        if gesture != Gesture::Shoot {
            moves.glow = CAST_SECS;
        }
        moves.gesture = Some(gesture);
        moves.cast = CAST_SECS;
    }
}

/// Gives `player` the pose tag of `gesture`, [`POURING`] for a pour and
/// [`AIMING`] for a shot, and takes the other's: neither for a pressed
/// spell's cast or none. Only a changed tag is inserted or removed.
pub fn pose_tags(world: &mut World, player: Entity, gesture: Option<Gesture>) {
    let Some(tags) = world.get_mut::<Tags>(player) else {
        return;
    };
    for (tag, wanted) in [
        (POURING, gesture == Some(Gesture::Pour)),
        (AIMING, gesture == Some(Gesture::Shoot)),
    ] {
        if wanted != tags.has(tag) {
            if wanted {
                tags.insert(tag);
            } else {
                tags.remove(tag);
            }
        }
    }
}

/// The player's body, as its data holds it now.
#[must_use]
pub fn body(world: &World) -> &Body {
    shared::body(world, PLAYER_PREFAB)
}

/// Where the player's body is: its centre.
#[must_use]
pub fn centre(world: &World, player: Entity) -> Option<Vec2> {
    crate::shared::body_centre(world, player)
}
