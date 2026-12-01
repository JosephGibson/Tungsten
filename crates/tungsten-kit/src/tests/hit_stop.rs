use super::*;
use serde_json::json;
use tungsten_core::assets::AnimationFrame;
use tungsten_core::physics::{Collider, PhysicsPlugin, Position, PrevPosition, RigidBodyBundle};
use tungsten_core::save::{capture_world, restore_world};
use tungsten_core::{
    ActionMap, AnimationData, AnimationRegistry, AnimationState, Binding, Bundle, CommandBuffer,
    DataRef, EventQueue, InputState, KeyCode, PrefabData, PrefabRegistry, Sprite, SpriteAssetId,
    Stage, Tag, Transform,
};

use crate::foundation::trace::KitTrace;
use crate::{
    Abilities, AbilitiesPlugin, Ability, AbilityTarget, ActionInput, ActionInputPlugin,
    AnimationPlugin, CharacterAnimator, CharacterAnimatorPlugin, Cooldown, CooldownPlugin,
    CueAction, Cues, CuesPlugin, Health, HealthPlugin, Intent, KitPlugins, Lifetime,
    LifetimePlugin, LinearMotion, LinearMotionPlugin, Oscillator, OscillatorPlugin, Payload,
    StatsPlugin, TagsPlugin, Trigger, Used, Volley, Weapon, ZoneEntered, damage, use_ability,
};

const DT: f32 = 1.0 / 60.0;

/// `n` steps' seconds.
fn steps_of(n: u32) -> f32 {
    n as f32 * DT
}

/// A World with a clock, commands and a trace, the hit-stop's plugin built
/// first and then `build`'s.
fn rig_with(build: impl FnOnce(&mut Schedule, &mut World)) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    let mut schedule = Schedule::new();
    HitStopPlugin.build(&mut schedule, &mut world);
    build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

/// One frame of `dt` as the app runs one: each of its fixed steps, then
/// `post_update`, then the command and event flush.
fn frame(world: &mut World, schedule: &mut Schedule, dt: f32) {
    world.resource_mut::<Time>().advance_frame(dt);
    for _ in 0..world.resource::<Time>().fixed_steps_this_frame() {
        world.resource_mut::<Time>().enter_fixed_step();
        schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    }
    world.resource_mut::<Time>().leave_fixed_steps();
    schedule.run_stage(Stage::PostUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

/// `count` frames of one step each.
fn steps(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        frame(world, schedule, DT);
    }
}

fn left(world: &World, entity: Entity) -> u32 {
    world.resource::<HitStops>().steps_left(entity)
}

fn position(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

#[test]
fn a_stop_starts_the_next_step_and_lasts_its_steps() {
    let (mut world, mut schedule) = rig_with(|_, _| {});
    let struck = world.spawn();
    hit_stop(&mut world, struck, steps_of(3));
    assert!(!stopped(&world, struck), "not before the next step");
    assert_eq!(left(&world, struck), 3);
    let mut seen = Vec::new();
    for _ in 0..5 {
        steps(&mut world, &mut schedule, 1);
        seen.push((stopped(&world, struck), left(&world, struck)));
    }
    assert_eq!(
        seen,
        [(true, 2), (true, 1), (true, 0), (false, 0), (false, 0)]
    );
    assert!(
        world.resource::<HitStops>().is_empty(),
        "an ended stop is gone"
    );
    // Seconds round up to whole steps; a whole number of steps is that many.
    for (seconds, expected) in [(0.06, 4), (0.05, 3), (1e-6, 1), (steps_of(2), 2)] {
        let other = world.spawn();
        hit_stop(&mut world, other, seconds);
        assert_eq!(left(&world, other), expected, "{seconds} s");
    }
    // No time and no one: nothing.
    let unstruck = world.spawn();
    hit_stop(&mut world, unstruck, 0.0);
    let gone = world.spawn();
    world.despawn(gone);
    hit_stop(&mut world, gone, 0.1);
    assert_eq!((left(&world, unstruck), left(&world, gone)), (0, 0));
    // Without its present phase, an ended stop goes at a tick.
    let (mut world, mut schedule) = rig_with(|_, _| {});
    let struck = world.spawn();
    hit_stop(&mut world, struck, steps_of(2));
    for _ in 0..4 {
        world.resource_mut::<Time>().advance_frame(DT);
        schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
    }
    assert!(world.resource::<HitStops>().is_empty());
}

#[test]
fn a_stopped_oscillator_holds_its_presented_rotation_and_scale_at_any_alpha() {
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        OscillatorPlugin.build(schedule, world);
    });
    let mut base = Transform::from_position(Vec2::ZERO);
    base.rotation = 0.5;
    let sign = world.spawn_with((Oscillator::rotation(0.3, 0.8).with_scale(0.1, 0.5), base));
    let shown = |world: &World| {
        let transform = world.get::<Transform>(sign).unwrap();
        (transform.rotation, transform.scale)
    };
    for dt in [0.7, 0.9, 1.3] {
        frame(&mut world, &mut schedule, dt * DT);
    }
    // Free, a frame without a step moves it by its alpha alone.
    let before = shown(&world);
    frame(&mut world, &mut schedule, 0.05 * DT);
    assert_eq!(world.resource::<Time>().fixed_steps_this_frame(), 0);
    assert_ne!(shown(&world), before, "a free one interpolates");
    hit_stop(&mut world, sign, steps_of(4));
    frame(&mut world, &mut schedule, DT);
    assert!(stopped(&world, sign));
    let held = shown(&world);
    let mut alphas = vec![world.resource::<Time>().alpha()];
    let mut stepless = 0;
    for dt in [0.35, 0.4, 0.9, 0.2, 0.5, 0.65, 0.45] {
        frame(&mut world, &mut schedule, dt * DT);
        if !stopped(&world, sign) {
            break;
        }
        let alpha = world.resource::<Time>().alpha();
        assert_eq!(shown(&world), held, "at alpha {alpha}");
        alphas.push(alpha);
        stepless += usize::from(world.resource::<Time>().fixed_steps_this_frame() == 0);
    }
    assert!(!stopped(&world, sign), "the stop ended in the frames");
    assert_eq!(alphas.len(), 7, "the stop's frames: {alphas:?}");
    assert_eq!(stepless, 3, "three of them stepless");
    assert_ne!(shown(&world), held, "free again, it moves");
}

/// A clip of one frame long enough never to change, and three-frame clips
/// `idle` and `land` of 100 ms a frame.
fn clips() -> AnimationRegistry {
    let frames = |first: u32, count: u32, duration_ms: u32| AnimationData {
        looping: true,
        frames: (0..count)
            .map(|i| AnimationFrame {
                sprite: SpriteAssetId::new(first + i),
                duration_ms,
                sound: None,
            })
            .collect(),
    };
    let mut clips = AnimationRegistry::new();
    clips.insert("still".to_string(), frames(0, 1, 600_000));
    clips.insert("idle".to_string(), frames(10, 3, 100));
    clips.insert("land".to_string(), frames(20, 3, 100));
    clips
}

#[test]
fn a_frames_looks_advance_by_its_free_share_of_steps_and_hold_in_a_stepless_frame() {
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        world.insert_resource(clips());
        AnimationPlugin.build(schedule, world);
        CharacterAnimatorPlugin.build(schedule, world);
    });
    let still = || {
        (
            AnimationState::new("still"),
            Sprite::new(SpriteAssetId::new(0)),
        )
    };
    let struck = world.spawn_with(still());
    let free = world.spawn_with(still());
    let shown_ms =
        |world: &World, entity: Entity| world.get::<AnimationState>(entity).unwrap().accumulated_ms;
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let steps_run = |world: &World| world.resource::<Time>().fixed_steps_this_frame();
    // A frame of two steps, the first stopped: half the frame's time.
    hit_stop(&mut world, struck, steps_of(1));
    frame(&mut world, &mut schedule, 2.5 * DT);
    assert_eq!(steps_run(&world), 2);
    let whole = 2.5 * DT * 1000.0;
    assert!(near(shown_ms(&world, free), whole));
    assert!(
        near(shown_ms(&world, struck), whole * 0.5),
        "{}",
        shown_ms(&world, struck)
    );
    // A stopped step's frame and a stepless frame while stopped: nothing.
    hit_stop(&mut world, struck, steps_of(2));
    let (held, ran) = (shown_ms(&world, struck), shown_ms(&world, free));
    frame(&mut world, &mut schedule, DT);
    assert_eq!(steps_run(&world), 1);
    frame(&mut world, &mut schedule, 0.25 * DT);
    assert_eq!(steps_run(&world), 0);
    assert!(stopped(&world, struck));
    assert_eq!(shown_ms(&world, struck), held);
    assert!(near(shown_ms(&world, free), ran + 1.25 * DT * 1000.0));
    // Its last stopped step's frame, then a free one: that frame's whole.
    frame(&mut world, &mut schedule, DT);
    assert_eq!(shown_ms(&world, struck), held);
    frame(&mut world, &mut schedule, DT);
    assert!(!stopped(&world, struck));
    assert!(near(shown_ms(&world, struck), held + DT * 1000.0));
    // A one-shot waits out its animator's stop: it ends 30 steps later.
    let hero = || {
        (
            CharacterAnimator::new("idle"),
            Sprite::new(SpriteAssetId::new(10)),
        )
    };
    let heroes = [world.spawn_with(hero()), world.spawn_with(hero())];
    steps(&mut world, &mut schedule, 1);
    for hero in heroes {
        world
            .get_mut::<CharacterAnimator>(hero)
            .unwrap()
            .play("land");
    }
    steps(&mut world, &mut schedule, 1);
    hit_stop(&mut world, heroes[0], steps_of(30));
    let mut ended = [None, None];
    for i in 0..80 {
        steps(&mut world, &mut schedule, 1);
        for (end, hero) in ended.iter_mut().zip(heroes) {
            let playing = world.get::<CharacterAnimator>(hero).unwrap().playing();
            if end.is_none() && playing.is_none() {
                *end = Some(i);
            }
        }
    }
    let [Some(stopped_end), Some(free_end)] = ended else {
        panic!("both one-shots end: {ended:?}");
    };
    assert_eq!(stopped_end - free_end, 30, "{ended:?}");
}

#[test]
fn a_longer_stop_extends_and_a_shorter_does_not() {
    let (mut world, mut schedule) = rig_with(|_, _| {});
    let struck = world.spawn();
    hit_stop(&mut world, struck, steps_of(4));
    steps(&mut world, &mut schedule, 1);
    assert_eq!(left(&world, struck), 3);
    hit_stop(&mut world, struck, steps_of(2));
    assert_eq!(left(&world, struck), 3, "a shorter stop leaves it");
    hit_stop(&mut world, struck, steps_of(6));
    assert_eq!(
        left(&world, struck),
        6,
        "a longer one runs from the next step"
    );
    let mut stopped_steps = 1;
    for _ in 0..10 {
        steps(&mut world, &mut schedule, 1);
        stopped_steps += usize::from(stopped(&world, struck));
    }
    assert_eq!(stopped_steps, 7);
}

/// The states of two runs of the same entity, one stopped for `stop` steps
/// after `after`: the stopped run holds through its stop, then runs as the
/// free one did.
fn assert_waited<T: PartialEq + std::fmt::Debug>(
    stopped: &[T],
    free: &[T],
    after: usize,
    stop: usize,
) {
    assert_eq!(stopped[..=after], free[..=after], "the same until the stop");
    for (i, state) in stopped[after..=after + stop].iter().enumerate() {
        assert_eq!(state, &stopped[after], "held at step {}", after + i);
    }
    assert_eq!(
        stopped[after + stop..],
        free[after..free.len() - stop],
        "then as the free one"
    );
}

#[test]
fn a_stopped_bodiless_mover_holds_and_resumes() {
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        LinearMotionPlugin.build(schedule, world);
    });
    let mover = || {
        (
            LinearMotion::new(Vec2::new(60.0, 0.0)).with_acceleration(Vec2::new(0.0, 120.0)),
            Position(Vec2::ZERO),
        )
    };
    let struck = world.spawn_with(mover());
    let free = world.spawn_with(mover());
    let state = |world: &World, entity: Entity| {
        (
            position(world, entity),
            world.get::<LinearMotion>(entity).unwrap().velocity(),
        )
    };
    let (mut stopped_run, mut free_run) = (vec![state(&world, struck)], vec![state(&world, free)]);
    for step in 0..12 {
        if step == 2 {
            hit_stop(&mut world, struck, steps_of(3));
        }
        steps(&mut world, &mut schedule, 1);
        stopped_run.push(state(&world, struck));
        free_run.push(state(&world, free));
    }
    assert_waited(&stopped_run, &free_run, 2, 3);
    assert_ne!(stopped_run[2], stopped_run[6], "it resumed");
}

#[test]
fn a_stopped_kinematic_body_holds_and_keeps_its_velocity() {
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        PhysicsPlugin.build(schedule, world);
        LinearMotionPlugin.build(schedule, world);
    });
    let body =
        || RigidBodyBundle::kinematic(Position(Vec2::ZERO), Collider::aabb(Vec2::splat(4.0)));
    let driven = world.spawn_with(body().with((LinearMotion::new(Vec2::new(120.0, 0.0)),)));
    let coasting = world.spawn_with(body());
    world.get_mut::<Velocity>(coasting).unwrap().0 = Vec2::new(0.0, 60.0);
    steps(&mut world, &mut schedule, 2);
    let start = [position(&world, driven), position(&world, coasting)];
    assert!((start[0].x - 4.0).abs() < 1e-3 && (start[1].y - 2.0).abs() < 1e-3);
    for entity in [driven, coasting] {
        hit_stop(&mut world, entity, steps_of(3));
    }
    for _ in 0..3 {
        steps(&mut world, &mut schedule, 1);
        assert_eq!(
            [position(&world, driven), position(&world, coasting)],
            start,
            "held over the physics step"
        );
        assert_eq!(
            world.get::<Velocity>(driven).unwrap().0,
            Vec2::new(120.0, 0.0)
        );
        assert_eq!(
            world.get::<Velocity>(coasting).unwrap().0,
            Vec2::new(0.0, 60.0)
        );
    }
    steps(&mut world, &mut schedule, 2);
    assert!(!stopped(&world, driven));
    assert!((position(&world, driven).x - 8.0).abs() < 1e-3);
    assert!((position(&world, coasting).y - 4.0).abs() < 1e-3);
}

#[test]
fn a_stopped_entitys_windows_keep_their_length() {
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        HealthPlugin.build(schedule, world);
        LifetimePlugin.build(schedule, world);
        CooldownPlugin.build(schedule, world);
    });
    let spawn = |world: &mut World| {
        world.spawn_with((
            Health::new(10.0).with_invulnerability(0.2),
            Lifetime::new(1.0),
            Cooldown::new(0.25),
        ))
    };
    let struck = spawn(&mut world);
    let free = spawn(&mut world);
    for entity in [struck, free] {
        damage(&mut world, entity, 1.0);
    }
    let state = |world: &World, entity: Entity| {
        (
            world.get::<Health>(entity).unwrap().is_invulnerable(),
            world.get::<Lifetime>(entity).unwrap().timer().elapsed(),
            world.get::<Cooldown>(entity).unwrap().left(),
        )
    };
    let (mut stopped_run, mut free_run) = (vec![state(&world, struck)], vec![state(&world, free)]);
    hit_stop(&mut world, struck, steps_of(6));
    for _ in 0..30 {
        steps(&mut world, &mut schedule, 1);
        stopped_run.push(state(&world, struck));
        free_run.push(state(&world, free));
    }
    assert_waited(&stopped_run, &free_run, 0, 6);
    let closed = |run: &[(bool, f32, f32)]| run.iter().position(|state| !state.0).unwrap();
    assert_eq!(
        closed(&stopped_run),
        closed(&free_run) + 6,
        "its invulnerability's whole length in its own time"
    );
}

#[test]
fn a_press_during_a_stop_lands_on_its_first_free_step() {
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        let mut actions = ActionMap::new();
        for (action, code) in [
            ("left", KeyCode::ArrowLeft),
            ("right", KeyCode::ArrowRight),
            ("jump", KeyCode::Space),
        ] {
            actions.replace_bindings(action, vec![Binding::Key { code }]);
        }
        world.insert_resource(actions);
        world.insert_resource(InputState::new());
        ActionInputPlugin.build(schedule, world);
    });
    let reader = || {
        (
            ActionInput::new("left", "right").with_slot("jump", "jump"),
            Intent::default(),
        )
    };
    let hero = world.spawn_with(reader());
    let twin = world.spawn_with(reader());
    // An intent a game writes by hand: its press is let go in the stop.
    let mut written = Intent::default();
    written.set_slot("interact", true, true);
    let puppet = world.spawn_with((written,));
    let read = |world: &World, entity: Entity| {
        let intent = world.get::<Intent>(entity).unwrap();
        (intent.pressed("jump"), intent.movement().x)
    };
    for entity in [hero, puppet] {
        hit_stop(&mut world, entity, steps_of(3));
    }
    let mut seen = Vec::new();
    for step in 0..6 {
        {
            let input = world.resource_mut::<InputState>();
            input.begin_frame();
            match step {
                1 => {
                    input.key_down(KeyCode::Space);
                    input.key_down(KeyCode::ArrowRight);
                }
                2 => input.key_up(KeyCode::Space),
                _ => {}
            }
        }
        steps(&mut world, &mut schedule, 1);
        seen.push((
            stopped(&world, hero),
            read(&world, hero),
            read(&world, twin),
        ));
        if step == 0 {
            let intent = world.get::<Intent>(puppet).unwrap();
            assert!(intent.held("interact") && !intent.pressed("interact"));
        }
    }
    assert_eq!(
        seen,
        [
            (true, (false, 0.0), (false, 0.0)),
            (true, (false, 0.0), (true, 1.0)),
            (true, (false, 0.0), (false, 1.0)),
            (false, (true, 1.0), (false, 1.0)),
            (false, (false, 1.0), (false, 1.0)),
            (false, (false, 1.0), (false, 1.0)),
        ],
        "its intent held through the stop, the hero's press lands once, on its first free step"
    );
}

/// A World with the plugins an ability reads and the prefabs `bolt` (a
/// `linear_motion`) and `puff`.
fn armory() -> (World, Schedule) {
    let (mut world, schedule) = rig_with(|schedule, world| {
        TagsPlugin::new().build(schedule, world);
        StatsPlugin::new().build(schedule, world);
        LinearMotionPlugin.build(schedule, world);
        CuesPlugin.build(schedule, world);
        AbilitiesPlugin.build(schedule, world);
    });
    let mut prefabs = PrefabRegistry::new();
    for (id, data) in [
        (
            "bolt",
            json!({ "tag": "bolt", "components": { "linear_motion": { "velocity": [0, 0] } } }),
        ),
        ("puff", json!({ "tag": "puff" })),
    ] {
        let data: PrefabData = serde_json::from_value(data).unwrap();
        prefabs.insert(id.to_string(), data);
    }
    world.insert_resource(prefabs);
    (world, schedule)
}

#[test]
fn a_stopped_abilitys_cooldown_burst_and_hold_wait() {
    let volley = |prefab: &str| Payload::Volley(Box::new(Volley::new(prefab).with_speed(100.0)));
    let burst = Ability::new()
        .with_target(AbilityTarget::Aim)
        .with_payload(volley("bolt"))
        .with_weapon(Weapon::new().with_burst(3, 0.25))
        .with_cooldown(1.0);
    let spun = Ability::new()
        .with_trigger(Trigger::Held("fire".to_string()))
        .with_target(AbilityTarget::Aim)
        .with_payload(volley("puff"))
        .with_weapon(Weapon::new().with_spin_up(0.5))
        .with_cooldown(0.25);
    let count = |world: &World, tag: &str| {
        world
            .query::<(Entity, &Tag)>()
            .filter(|(_, named)| named.name == tag)
            .count()
    };
    let run = |stop: bool| {
        let (mut world, mut schedule) = armory();
        let mut intent = Intent::default();
        intent.set_aim(Some(Vec2::X));
        intent.set_slot("fire", true, false);
        let user = world.spawn_with((
            Position(Vec2::ZERO),
            PrevPosition(Vec2::ZERO),
            Transform::from_position(Vec2::ZERO),
            intent,
            Abilities::new()
                .with(DataRef::inline(burst.clone()))
                .with(DataRef::inline(spun.clone())),
        ));
        assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
        let mut states = Vec::new();
        for step in 0..90 {
            if stop && step == 1 {
                hit_stop(&mut world, user, steps_of(10));
            }
            steps(&mut world, &mut schedule, 1);
            let abilities = world.get::<Abilities>(user).unwrap();
            states.push((
                count(&world, "bolt"),
                count(&world, "puff"),
                abilities.cooldown_left("#0"),
                abilities.held_for("#1"),
            ));
        }
        states
    };
    let (stopped_run, free_run) = (run(true), run(false));
    assert_waited(&stopped_run, &free_run, 0, 10);
    // The free run's burst, cooldown and hold each moved in those steps.
    assert_eq!(free_run[0].0, 1);
    assert_eq!(free_run[40].0, 3, "the burst's later runs");
    assert!(free_run[40].1 >= 1, "the spin-up's first use");
    assert!(free_run[10].2 < free_run[0].2, "the cooldown counts");
    assert!(free_run[10].3 > free_run[0].3, "the hold builds");
}

#[test]
fn others_run_on_through_a_stop() {
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        PhysicsPlugin.build(schedule, world);
        LinearMotionPlugin.build(schedule, world);
        LifetimePlugin.build(schedule, world);
    });
    let mover = || {
        (
            LinearMotion::new(Vec2::new(60.0, 0.0)),
            Lifetime::new(1.0),
            Position(Vec2::ZERO),
        )
    };
    let struck = world.spawn_with(mover());
    let other = world.spawn_with(mover());
    // A dynamic body is the World's to move: it runs on through its stop.
    let thrown = world.spawn_with(RigidBodyBundle::dynamic(
        Position(Vec2::ZERO),
        Collider::aabb(Vec2::splat(4.0)),
    ));
    world.get_mut::<Velocity>(thrown).unwrap().0 = Vec2::new(60.0, 0.0);
    for entity in [struck, thrown] {
        hit_stop(&mut world, entity, steps_of(10));
    }
    let clock = world.resource::<Time>().elapsed();
    steps(&mut world, &mut schedule, 10);
    assert!(stopped(&world, struck) && !stopped(&world, other));
    assert_eq!(position(&world, struck), Vec2::ZERO);
    assert_eq!(
        world.get::<Lifetime>(struck).unwrap().timer().elapsed(),
        0.0
    );
    assert!((position(&world, other).x - 10.0).abs() < 1e-3);
    assert!((world.get::<Lifetime>(other).unwrap().timer().elapsed() - 10.0 * DT).abs() < 1e-5);
    assert!(
        position(&world, thrown).x > 9.0,
        "{}",
        position(&world, thrown)
    );
    assert!((world.resource::<Time>().elapsed() - clock - f64::from(10.0 * DT)).abs() < 1e-6);
}

#[test]
fn the_cue_action_stops_its_subject_or_the_other() {
    for (action, data) in [
        (CueAction::hit_stop(0.0625), json!({ "hit_stop": 0.0625 })),
        (
            CueAction::hit_stop(0.125).for_other(),
            json!({ "hit_stop": { "seconds": 0.125, "target": "other" } }),
        ),
    ] {
        assert_eq!(serde_json::to_value(&action).unwrap(), data, "{action:?}");
        assert_eq!(serde_json::from_value::<CueAction>(data).unwrap(), action);
        assert_eq!(action.name(), "hit_stop");
    }
    let object: CueAction =
        serde_json::from_value(json!({ "hit_stop": { "seconds": 0.0625 } })).unwrap();
    assert_eq!(
        object,
        CueAction::hit_stop(0.0625),
        "on the subject by default"
    );
    for refused in [
        json!({ "hit_stop": 0 }),
        json!({ "hit_stop": -0.1 }),
        json!({ "hit_stop": { "seconds": 0.1, "target": "game" } }),
        json!({ "hit_stop": { "seconds": 0.1, "for": "other" } }),
    ] {
        assert!(
            serde_json::from_value::<CueAction>(refused.clone()).is_err(),
            "{refused}"
        );
    }
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        world.register_event::<ZoneEntered>();
        CuesPlugin.build(schedule, world);
    });
    let hero = world.spawn();
    let gate = world.spawn_with((Cues::new().on(
        "zone_entered",
        [
            CueAction::hit_stop(steps_of(2)),
            CueAction::hit_stop(steps_of(4)).for_other(),
        ],
    ),));
    world
        .resource_mut::<EventQueue<ZoneEntered>>()
        .send(ZoneEntered::new(gate, hero, Vec2::ZERO));
    steps(&mut world, &mut schedule, 1);
    assert!(
        !stopped(&world, gate) && !stopped(&world, hero),
        "from the next step"
    );
    assert_eq!((left(&world, gate), left(&world, hero)), (2, 4));
    let mut seen = Vec::new();
    for _ in 0..5 {
        steps(&mut world, &mut schedule, 1);
        seen.push((stopped(&world, gate), stopped(&world, hero)));
    }
    assert_eq!(
        seen,
        [
            (true, true),
            (true, true),
            (false, true),
            (false, true),
            (false, false)
        ]
    );
    // An event whose other is gone stops the subject alone, the rest
    // skipped and traced.
    let gone = world.spawn();
    world.despawn(gone);
    world
        .resource_mut::<EventQueue<ZoneEntered>>()
        .send(ZoneEntered::new(gate, gone, Vec2::ZERO));
    steps(&mut world, &mut schedule, 1);
    assert_eq!(left(&world, gate), 2);
    assert!(
        world.resource::<KitTrace>().about(gate).any(|entry| entry
            .to_string()
            .contains("zone_entered: hit_stop skipped, the event has no other entity")),
        "traced"
    );
}

#[test]
fn hit_stops_idle_without_stops() {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(PrefabRegistry::new());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    KitPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    for (name, stage) in [
        (HIT_STOP_TICK, Stage::FixedUpdate),
        (HIT_STOP_HOLD, Stage::FixedUpdate),
        (HIT_STOP_RELEASE, Stage::FixedUpdate),
        (HIT_STOP_PRESENT, Stage::PostUpdate),
    ] {
        assert_eq!(schedule.stage_of(name), Some(stage), "{name}");
    }
    let mover = world.spawn_with((
        LinearMotion::new(Vec2::new(60.0, 0.0)),
        Position(Vec2::ZERO),
    ));
    steps(&mut world, &mut schedule, 10);
    assert!(world.resource::<HitStops>().is_empty());
    assert!(!stopped(&world, mover));
    assert!((position(&world, mover).x - 10.0).abs() < 1e-3);
    // Without the resource or a clock, a stop is nothing.
    let mut bare = World::new();
    bare.insert_resource(Time::new());
    let alone = bare.spawn();
    hit_stop(&mut bare, alone, 0.1);
    assert!(!stopped(&bare, alone) && !bare.has_resource::<HitStops>());
    let mut clockless = World::new();
    clockless.insert_resource(HitStops::default());
    let alone = clockless.spawn();
    hit_stop(&mut clockless, alone, 0.1);
    assert!(clockless.resource::<HitStops>().is_empty());
}

/// What a restore's spawns take.
#[derive(Debug, Clone, Copy)]
struct Restored;

#[test]
fn a_restore_ends_every_stop() {
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        PhysicsPlugin.build(schedule, world);
        LinearMotionPlugin.build(schedule, world);
    });
    let mover = world.spawn_with((
        LinearMotion::new(Vec2::new(60.0, 0.0)),
        Position(Vec2::ZERO),
    ));
    steps(&mut world, &mut schedule, 1);
    let saved = capture_world(&world).unwrap();
    hit_stop(&mut world, mover, steps_of(30));
    steps(&mut world, &mut schedule, 2);
    assert!(stopped(&world, mover));
    restore_world(&mut world, &saved, &(Restored,)).unwrap();
    assert!(world.resource::<HitStops>().is_empty(), "every stop ended");
    let restored = world
        .query::<(Entity, &LinearMotion)>()
        .map(|(entity, _)| entity)
        .next()
        .unwrap();
    assert!(!stopped(&world, restored));
    let from = position(&world, restored);
    steps(&mut world, &mut schedule, 1);
    assert!(
        (position(&world, restored).x - from.x - 1.0).abs() < 1e-3,
        "it moves"
    );
}
