//! The kit's saves through `App`: every described component saved or named
//! unsaved, and runs restored into Apps whose entities took other indices.

use std::collections::BTreeSet;

use glam::Vec2;
use tungsten_core::physics::{Collider, Position, PrevPosition, RigidBodyBundle, Velocity};
use tungsten_core::save::{self, SaveRegistry, WorldSave, capture_world, restore_world};
use tungsten_core::{Config, DataRef, Entity, PrefabRegistry, Schedule, Time, Transform, World};

use crate::App;
use crate::kit::{
    ContactDamage, ContactTouch, Damaged, Effect, EffectRequest, Effects, Health, HitShape, Hitbox,
    Hurtbox, KitDescriptions, KitPlugins, UNSAVED_COMPONENTS,
};
use crate::testing::Harness;

/// What a restored spawn takes, as a state's marker.
#[derive(Debug, Clone, Copy)]
struct Restored;

/// An App with the kit at one fixed step a frame, which spawned and
/// despawned `churn` entities first.
fn harness(churn: usize) -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    app.add_plugins(KitPlugins::set());
    let mut harness = Harness::new(app);
    harness.set_dt(1.0 / 60.0);
    let world = harness.world_mut();
    let spawned: Vec<Entity> = (0..churn).map(|_| world.spawn()).collect();
    for entity in spawned {
        world.despawn(entity);
    }
    harness
}

fn named(world: &mut World, entity: Entity, name: &str) -> Entity {
    save::name(world, entity, None, name).unwrap();
    entity
}

fn at(x: f32) -> (Position, PrevPosition) {
    (Position(Vec2::new(x, 0.0)), PrevPosition(Vec2::new(x, 0.0)))
}

fn health(harness: &Harness, entity: Entity) -> f32 {
    harness.world().get::<Health>(entity).unwrap().current()
}

fn capture(harness: &Harness) -> WorldSave {
    capture_world(harness.world()).unwrap()
}

fn restore(harness: &mut Harness, saved: &WorldSave) {
    let report = restore_world(harness.world_mut(), saved, &(Restored,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
}

#[test]
fn every_described_kit_component_is_saved_or_named_unsaved() {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    KitPlugins::set().build(&mut schedule, &mut world);
    crate::kit::sim::SimPlugins::set().build(&mut schedule, &mut world);
    crate::kit::build::BuildPlugins::set().build(&mut schedule, &mut world);
    let described: BTreeSet<&str> = world
        .resource::<KitDescriptions>()
        .iter()
        .map(crate::kit::ComponentDescription::name)
        .collect();
    let registered: BTreeSet<&str> = world.resource::<SaveRegistry>().component_names().collect();
    let saved: BTreeSet<&str> = described.intersection(&registered).copied().collect();
    let unsaved: BTreeSet<&str> = UNSAVED_COMPONENTS.iter().map(|&(name, _)| name).collect();
    assert_eq!(unsaved.len(), UNSAVED_COMPONENTS.len(), "each named once");
    assert!(
        saved.is_disjoint(&unsaved),
        "{:?}",
        saved.intersection(&unsaved)
    );
    assert_eq!(
        saved.union(&unsaved).copied().collect::<BTreeSet<_>>(),
        described,
        "together, every described component"
    );
    assert!(UNSAVED_COMPONENTS.iter().all(|(_, why)| !why.is_empty()));
    assert!(saved.contains("passives"), "the build's passives are saved");
    assert!(
        saved.contains("monster_rarity"),
        "a monster's rarity is saved whole"
    );
}

/// A sword whose window is open, a target in its reach and one beyond it.
fn duel(world: &mut World) -> [Entity; 3] {
    let mut sword = Hitbox::new(HitShape::circle(20.0), 1.0).with_window(0.5);
    sword.arm();
    let sword = world.spawn_with((at(0.0).0, at(0.0).1, sword));
    let target = |world: &mut World, x: f32| {
        let (position, prev) = at(x);
        world.spawn_with((
            position,
            prev,
            Hurtbox::new(HitShape::circle(4.0)),
            Health::new(10.0),
        ))
    };
    let near = target(world, 10.0);
    let far = target(world, 100.0);
    [
        named(world, sword, "sword"),
        named(world, near, "near"),
        named(world, far, "far"),
    ]
}

#[test]
fn a_save_mid_hit_loads_in_a_churned_world_without_a_second_hit() {
    let mut a = harness(0);
    let [_, near_a, far_a] = duel(a.world_mut());
    a.step(1);
    assert_eq!((health(&a, near_a), health(&a, far_a)), (9.0, 10.0));
    let saved = capture(&a);

    let mut b = harness(100);
    let [sword, near, far] = duel(b.world_mut());
    assert_ne!(near, near_a, "another entity holds the name");
    restore(&mut b, &saved);
    assert_eq!(
        b.world().get::<Hitbox>(sword).unwrap().hit_targets(),
        [near]
    );
    let (position, prev) = at(12.0);
    b.world_mut().insert(far, position);
    b.world_mut().insert(far, prev);
    b.step(40);
    assert!(
        !b.world().get::<Hitbox>(sword).unwrap().is_armed(),
        "ran out"
    );
    assert_eq!(
        (health(&b, near), health(&b, far)),
        (9.0, 9.0),
        "the first took one hit, the second its first"
    );
}

/// A mage and a golem burning from the mage's effect.
fn burning(world: &mut World) -> [Entity; 2] {
    let mage = world.spawn_with((at(0.0).0,));
    let golem = world.spawn_with((at(50.0).0, Health::new(20.0)));
    [named(world, mage, "mage"), named(world, golem, "golem")]
}

#[test]
fn an_effect_restored_in_a_churned_world_keeps_its_source_and_time() {
    let mut a = harness(0);
    let [mage_a, golem_a] = burning(a.world_mut());
    let burn = DataRef::inline(
        Effect::new()
            .with_duration(2.0)
            .with_period(0.5)
            .with_damage(1.0),
    );
    EffectRequest::new(golem_a, burn)
        .with_source(mage_a)
        .apply(a.world_mut());
    a.step(20);
    let saved = capture(&a);

    let mut b = harness(100);
    let [mage_b, golem_b] = burning(b.world_mut());
    restore(&mut b, &saved);
    let instance = |harness: &Harness, golem: Entity| {
        harness
            .world()
            .get::<Effects>(golem)
            .and_then(|effects| effects.instances().next().cloned())
    };
    let (kept, then) = (
        instance(&b, golem_b).unwrap(),
        instance(&a, golem_a).unwrap(),
    );
    assert_eq!(kept.source(), Some(mage_b));
    assert_eq!(kept.left(), then.left(), "its time");
    for frame in 0..120 {
        a.step(1);
        b.step(1);
        assert_eq!(health(&a, golem_a), health(&b, golem_b), "frame {frame}");
        let sources = |harness: &Harness, mage: Entity| {
            harness
                .events::<Damaged>()
                .map(|damaged| damaged.source == Some(mage))
                .collect::<Vec<_>>()
        };
        assert_eq!(sources(&a, mage_a), sources(&b, mage_b), "frame {frame}");
    }
    assert!(instance(&b, golem_b).is_none(), "it ran out on time");
    assert!(health(&b, golem_b) < 20.0);
}

/// Spikes touching a hero.
fn spikes(world: &mut World) -> [Entity; 2] {
    let spikes = world.spawn_with((
        at(0.0).0,
        at(0.0).1,
        ContactDamage::new(1.0)
            .with_interval(0.5)
            .with_shape(HitShape::circle(8.0), Vec2::ZERO),
    ));
    let hero = world.spawn_with((
        at(4.0).0,
        at(4.0).1,
        Hurtbox::new(HitShape::circle(4.0)),
        Health::new(10.0),
    ));
    [named(world, spikes, "spikes"), named(world, hero, "hero")]
}

#[test]
fn a_touch_restored_in_a_churned_world_keeps_its_schedule() {
    let mut a = harness(0);
    let [spikes_a, hero_a] = spikes(a.world_mut());
    a.step(12);
    assert_eq!(health(&a, hero_a), 9.0, "hurt at once");
    let touch: Vec<ContactTouch> = a
        .world()
        .get::<ContactDamage>(spikes_a)
        .unwrap()
        .touches()
        .collect();
    assert_eq!(touch.len(), 1);
    let saved = capture(&a);

    let mut b = harness(100);
    let [spikes_b, hero_b] = spikes(b.world_mut());
    restore(&mut b, &saved);
    let restored: Vec<ContactTouch> = b
        .world()
        .get::<ContactDamage>(spikes_b)
        .unwrap()
        .touches()
        .collect();
    assert_eq!(restored.len(), 1);
    assert_eq!(restored[0].target(), hero_b);
    assert_eq!(
        (restored[0].since_hit(), restored[0].since_met()),
        (touch[0].since_hit(), touch[0].since_met())
    );
    for frame in 0..60 {
        a.step(1);
        b.step(1);
        assert_eq!(health(&a, hero_a), health(&b, hero_b), "frame {frame}");
    }
    assert_eq!(health(&b, hero_b), 7.0, "two more hits, on the schedule");
}

/// Two hazards, each touching both heroes on its own interval.
fn hazards(world: &mut World) {
    for (name, interval) in [("brambles", 0.25), ("embers", 0.4)] {
        let hazard = world.spawn_with((
            at(0.0).0,
            at(0.0).1,
            ContactDamage::new(1.0)
                .with_interval(interval)
                .with_shape(HitShape::circle(24.0), Vec2::ZERO),
        ));
        named(world, hazard, name);
    }
    for (name, x) in [("ana", 6.0), ("bo", -6.0)] {
        let hero = world.spawn_with((
            at(x).0,
            at(x).1,
            Hurtbox::new(HitShape::circle(4.0)),
            Health::new(1000.0),
        ));
        named(world, hero, name);
    }
}

/// Each frame's hits: the hurt entity's and the source's save IDs, and the
/// amount, in the order the step resolved them.
fn hits_over(harness: &mut Harness, frames: u32) -> Vec<Vec<(u64, Option<u64>, f32)>> {
    let id = |world: &World, entity: Entity| {
        world
            .get::<tungsten_core::Saved>(entity)
            .map(|saved| saved.id().0)
    };
    (0..frames)
        .map(|_| {
            harness.step(1);
            let world = harness.world();
            harness
                .events::<Damaged>()
                .map(|damaged| {
                    (
                        id(world, damaged.entity).unwrap(),
                        damaged.source.and_then(|source| id(world, source)),
                        damaged.amount,
                    )
                })
                .collect()
        })
        .collect()
}

#[test]
fn a_loaded_run_resolves_its_steps_hits_as_the_uninterrupted_run() {
    let mut a = harness(0);
    hazards(a.world_mut());
    a.step(30);
    let saved = capture(&a);

    let mut b = harness(100);
    hazards(b.world_mut());
    restore(&mut b, &saved);
    let uninterrupted = hits_over(&mut a, 120);
    let loaded = hits_over(&mut b, 120);
    assert!(
        uninterrupted.iter().filter(|hits| hits.len() > 1).count() > 3,
        "steps with several hits"
    );
    assert_eq!(loaded, uninterrupted);
    for name in ["ana", "bo"] {
        let health = |harness: &Harness| {
            let entity = harness
                .world()
                .resource::<save::SaveState>()
                .named_entity(save::SaveId::authored(name))
                .unwrap();
            health(harness, entity)
        };
        assert_eq!(health(&b), health(&a), "{name}");
    }
}

/// A golem burning from a mage the game keeps itself: a kept identity.
fn kept_burning(world: &mut World, id: Option<save::SaveId>) -> [Entity; 2] {
    let golem = world.spawn_with((at(50.0).0, Health::new(20.0)));
    named(world, golem, "golem");
    let id = id.unwrap_or_else(|| save::take_id(world).unwrap());
    let mage = world.spawn_with((at(0.0).0, save::Saved::kept(id)));
    [mage, golem]
}

#[test]
fn an_effect_from_a_kept_source_keeps_it_after_a_restore_that_spawned_it_back() {
    let mut a = harness(0);
    let [mage_a, golem_a] = kept_burning(a.world_mut(), None);
    let id = a.world().get::<save::Saved>(mage_a).unwrap().id();
    let burn = DataRef::inline(
        Effect::new()
            .with_duration(2.0)
            .with_period(0.5)
            .with_damage(1.0),
    );
    EffectRequest::new(golem_a, burn)
        .with_source(mage_a)
        .apply(a.world_mut());
    a.step(20);
    let saved = capture(&a);
    assert_eq!(saved.dropped_refs(), 0, "the source by its ID");

    let mut b = harness(100);
    let [mage_b, golem_b] = kept_burning(b.world_mut(), Some(id));
    assert_ne!(mage_b, mage_a, "another entity holds the ID");
    restore(&mut b, &saved);
    let source = |harness: &Harness, golem: Entity| {
        harness.world().get::<Effects>(golem).and_then(|effects| {
            effects
                .instances()
                .next()
                .and_then(crate::kit::EffectInstance::source)
        })
    };
    assert_eq!(source(&b, golem_b), Some(mage_b));
    for frame in 0..120 {
        a.step(1);
        b.step(1);
        assert_eq!(health(&a, golem_a), health(&b, golem_b), "frame {frame}");
        let sources = |harness: &Harness, mage: Entity| {
            harness
                .events::<Damaged>()
                .map(|damaged| damaged.source == Some(mage))
                .collect::<Vec<_>>()
        };
        assert_eq!(sources(&a, mage_a), sources(&b, mage_b), "frame {frame}");
    }
    assert!(health(&b, golem_b) < 20.0);
}

/// The prefab a moving spawn comes back from: a kinematic disc.
fn orbs(world: &mut World) {
    let mut prefabs = PrefabRegistry::new();
    prefabs.insert(
        "orb".into(),
        serde_json::from_value(serde_json::json!({ "components": { "rigid_body": {
            "kind": "kinematic", "shape": { "kind": "circle", "radius": 4 } } } }))
        .unwrap(),
    );
    world.insert_resource(prefabs);
}

/// A run's start: a dynamic body at rest named `deck` and a sign named
/// `sign` with a `Transform` and no `Position`.
fn movers(world: &mut World) -> [Entity; 2] {
    orbs(world);
    let deck = world.spawn_with(RigidBodyBundle::dynamic(
        Position(Vec2::new(40.0, 0.0)),
        Collider::circle(4.0),
    ));
    world.insert(deck, Transform::from_position(Vec2::new(40.0, 0.0)));
    named(world, deck, "deck");
    let sign = world.spawn_with((Transform::from_position(Vec2::new(8.0, 8.0)),));
    named(world, sign, "sign");
    [deck, sign]
}

#[test]
fn a_moving_body_saves_its_position_as_its_transforms_and_a_held_load_saves_the_same() {
    let mut a = harness(0);
    let [deck, sign] = movers(a.world_mut());
    let world = a.world_mut();
    let orb = world
        .prepare_prefab("orb", [0.0, 60.0])
        .unwrap()
        .with(
            RigidBodyBundle::kinematic(Position(Vec2::new(0.0, 60.0)), Collider::circle(4.0))
                .with_velocity(Velocity(Vec2::new(0.0, -120.0))),
        )
        .saved(world, None)
        .spawn(world);
    world.get_mut::<Velocity>(deck).unwrap().0 = Vec2::new(90.0, 0.0);
    world.get_mut::<Transform>(sign).unwrap().position = Vec2::new(12.0, 20.0);
    // Five frames of 1/90 s at 1/60 s steps: three steps, a third of one
    // left, so each body is drawn between its last two points.
    a.set_dt(1.0 / 90.0);
    a.step(5);
    let world = a.world();
    let alpha = world.resource::<Time>().alpha();
    assert!(alpha > 0.0 && alpha < 1.0, "{alpha}");
    for body in [deck, orb] {
        let drawn = world.get::<Transform>(body).unwrap().position;
        let at = world.get::<Position>(body).unwrap().0;
        assert!(
            drawn.distance(at) > 0.1,
            "{body:?} drawn at {drawn} off {at}"
        );
    }

    let saved = capture(&a);
    let text = serde_json::to_value(&saved).unwrap();
    let point = |at: Vec2| serde_json::json!([at.x, at.y]);
    let deck_at = world.get::<Position>(deck).unwrap().0;
    let orb_at = world.get::<Position>(orb).unwrap().0;
    assert_eq!(
        text["global"]["named"]["deck"]["components"]["transform"]["position"],
        point(deck_at),
        "the named body's transform at its position"
    );
    assert_eq!(
        text["global"]["spawns"][0]["components"]["transform"]["position"],
        point(orb_at),
        "the spawn's transform at its position"
    );
    assert_eq!(
        text["global"]["named"]["sign"]["components"]["transform"]["position"],
        point(Vec2::new(12.0, 20.0)),
        "a transform without a position as it is"
    );

    let mut b = harness(7);
    movers(b.world_mut());
    restore(&mut b, &saved);
    b.world_mut().resource_mut::<Time>().pause();
    b.step(1);
    assert_eq!(
        serde_json::to_value(capture(&b)).unwrap(),
        text,
        "a held load saves what it loaded"
    );
}
