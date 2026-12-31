use super::*;
use glam::Vec2;
use tungsten_core::physics::{Collider, Position, RigidBodyBundle};
use tungsten_core::{
    Bundle, CameraBounds, CameraRig, DataRef, FixedRig, InspectRegistry, Schedule, Transform,
};

use crate::{
    ActionInput, Aim, CameraRigId, CameraTarget, CharacterAnimator, Conversion, Cooldown, Counters,
    CueAction, Cues, DepthSort, Effect, EffectRequest, Facing, Flags, Follow, Health, HitFlash,
    Intent, KitDescriptions, KitPlugins, Knockback, Lifetime, LinearMotion, Modifier, Orbit,
    Oscillator, PathFollower, Penetration, Resist, SpawnChildren, Spawner, SpeedLimit, Stats,
    StayInView, Steering, TagFilter, Tags, Target, TopDownMover, Wrap, Zone, spawn_child,
};

fn world() -> World {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    KitPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    world
}

/// The rows every registered label gives for `entity`, flattened.
fn rows_of(world: &World, entity: Entity) -> Vec<(&'static str, &'static str, String)> {
    world
        .resource::<InspectRegistry>()
        .iter()
        .flat_map(|(label, rows)| {
            rows(world, entity)
                .into_iter()
                .map(move |(name, value)| (label, name, value))
        })
        .collect()
}

#[test]
fn a_world_from_the_kit_plugins_has_rows_for_each_described_component() {
    let world = world();
    let labels: Vec<&str> = world
        .resource::<InspectRegistry>()
        .iter()
        .map(|(label, _)| label)
        .collect();
    let described = world.resource::<KitDescriptions>();
    for (scene, label) in [
        ("tags", "Tags"),
        ("zone", "Zone"),
        ("action_input", "ActionInput"),
        ("camera_target", "CameraTarget"),
        ("camera_rig", "CameraRig"),
        ("camera_zone", "CameraZone"),
        ("lifetime", "Lifetime"),
        ("despawn_outside", "DespawnOutside"),
        ("spawner", "Spawner"),
        ("health", "Health"),
        ("hit_flash", "HitFlash"),
        ("path_follower", "PathFollower"),
        ("top_down_mover", "TopDownMover"),
        ("platformer_controller", "PlatformerController"),
        ("animation", "AnimationState"),
        ("stats", "Stats"),
        ("cues", "Cues"),
        ("cooldown", "Cooldown"),
        ("counters", "Counters"),
        ("flags", "Flags"),
        ("spawn_children", "SpawnChildren"),
        ("points", "BodyPoints"),
        ("at_point", "AtPoint"),
        ("linear_motion", "LinearMotion"),
        ("oscillator", "Oscillator"),
        ("follow", "Follow"),
        ("orbit", "Orbit"),
        ("steering", "Steering"),
        ("knockback", "Knockback"),
        ("speed_limit", "SpeedLimit"),
        ("wrap", "Wrap"),
        ("stay_in_view", "StayInView"),
        ("aim", "Aim"),
        ("facing", "Facing"),
        ("character_animator", "CharacterAnimator"),
        ("pieces", "Pieces"),
        ("depth_sort", "DepthSort"),
        ("hitbox", "Hitbox"),
        ("hurtbox", "Hurtbox"),
        ("contact_damage", "ContactDamage"),
        ("projectile", "Projectile"),
        ("pickup", "Pickup"),
        ("impact_damage", "ImpactDamage"),
        ("resist", "Resist"),
        ("shield", "Shield"),
        ("penetration", "Penetration"),
        ("conversion", "Conversion"),
        ("effects", "Effects"),
        ("abilities", "Abilities"),
        ("level", "Level"),
        ("smart_object", "SmartObject"),
        ("mind", "Mind"),
        ("squad", "Squad"),
        ("surround", "Surround"),
        ("formation", "Formation"),
        ("waves", "Waves"),
        ("relations", "Relations"),
        ("attack_tokens", "AttackTokens"),
        ("threat_table", "ThreatTable"),
    ] {
        assert!(described.get(scene).is_some(), "{scene} is described");
        assert!(labels.contains(&label), "{scene} has rows under {label}");
    }
    for label in ["Intent", "Source", "Parent", "Children", "LocalOffset"] {
        assert!(labels.contains(&label), "{label}");
    }
    assert_eq!(described.iter().count(), 72);
}

#[test]
fn a_world_from_both_sets_has_rows_for_a_stockpile_a_blueprint_and_a_tier() {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    KitPlugins::set().build(&mut schedule, &mut world);
    crate::sim::SimPlugins::set().build(&mut schedule, &mut world);
    crate::build::BuildPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let yard = crate::sim::Stockpile::new(TagFilter::new().all(["item.log"])).with_cell(24.0);
    let yard = world.spawn_with((yard,));
    let rows = rows_of(&world, yard);
    assert!(
        rows.contains(&("Stockpile", "cell", "24".to_owned())),
        "{rows:?}"
    );
    assert!(
        rows.iter().any(
            |(label, name, value)| (*label, *name) == ("Stockpile", "accepts")
                && value.contains("item.log")
        ),
        "{rows:?}"
    );
    let wall = crate::sim::Blueprint::new("walls", "rock")
        .with_need(TagFilter::new().all(["item.log"]), 2);
    let wall = world.spawn_with((wall,));
    let rows = rows_of(&world, wall);
    assert!(
        rows.contains(&("Blueprint", "tile", "rock on walls".to_owned()))
            && rows.contains(&("Blueprint", "delivered", "0/2".to_owned())),
        "{rows:?}"
    );
    let villager = world.spawn_with((crate::sim::Tier::new("villager_near"),));
    let rows = rows_of(&world, villager);
    assert!(
        rows.contains(&("Tier", "near", "villager_near".to_owned())),
        "{rows:?}"
    );
    let described = world.resource::<KitDescriptions>();
    assert!(
        ["stockpile", "blueprint", "tier"]
            .iter()
            .all(|name| described.get(name).is_some())
    );
    assert_eq!(
        described.iter().count(),
        82,
        "the kit's, the sim's and the build's"
    );
}

#[test]
fn the_rows_print_each_components_state() {
    let mut world = world();
    let hero = world.spawn_with(
        RigidBodyBundle::kinematic(Position::new(0.0, 0.0), Collider::aabb(Vec2::splat(8.0))).with(
            (
                Transform::default(),
                Tags::new(["team.player", "flying"]),
                ActionInput::new("left", "right").with_slot("jump", "jump"),
                Intent::default(),
                Health::new(5.0),
                HitFlash::new([1.0; 4], 0.2),
                Lifetime::new(2.0),
                Spawner::new("slime", 1.0).with_count(3),
                PathFollower::new([Vec2::ZERO, Vec2::X * 10.0], 5.0),
                TopDownMover::new(120.0),
                Zone::new(TagFilter::new().all(["team.player"])),
                CameraTarget,
                CameraRig::fixed(FixedRig::Corner(Vec2::ZERO))
                    .with_priority(2)
                    .with_view_height(360.0)
                    .with_bounds(CameraBounds::new(Vec2::ZERO, Vec2::new(1280.0, 720.0)))
                    .lowered(),
                CameraRigId::new("room.hall"),
            ),
        ),
    );
    let pod = spawn_child(
        &mut world,
        hero,
        Vec2::new(4.0, 0.0),
        (Transform::default(),),
    );
    let rows = rows_of(&world, hero);
    let find = |label: &str, name: &str| -> String {
        rows.iter()
            .find(|(l, n, _)| *l == label && *n == name)
            .map_or_else(
                || panic!("no row {label}.{name} in {rows:?}"),
                |(_, _, value)| value.clone(),
            )
    };
    assert_eq!(find("Tags", "tags"), "flying, team.player");
    assert_eq!(find("ActionInput", "move"), "left, right");
    assert_eq!(find("ActionInput", "slots"), "jump = jump");
    assert_eq!(find("Intent", "movement"), "(0.00, 0.00)");
    assert_eq!(find("Health", "hp"), "5 / 5");
    assert!(find("HitFlash", "flash").starts_with("off"));
    assert_eq!(find("Lifetime", "left"), "2.00 s");
    assert_eq!(find("Spawner", "remaining"), "3");
    assert_eq!(find("PathFollower", "mode"), "stop");
    assert_eq!(find("TopDownMover", "speed"), "120.0");
    assert_eq!(find("Zone", "filter"), "all: team.player");
    assert_eq!(find("CameraTarget", "camera"), "follows");
    assert_eq!(find("CameraRig", "kind"), "fixed");
    assert_eq!(find("CameraRig", "priority"), "2");
    assert_eq!(find("CameraRig", "live"), "false");
    assert_eq!(find("CameraRig", "id"), "room.hall");
    assert_eq!(find("CameraRig", "view"), "360 tall \u{d7}1.00");
    assert_eq!(find("CameraRig", "bounds"), "0, 0 to 1280, 720");
    assert_eq!(find("Children", "children"), "1");
    let mut stats = Stats::new().with("armor", 2.0);
    stats.add_modifier("armor", "stone", Modifier::Add(1.0));
    let keeper = world.spawn_with((
        stats,
        Cues::new().on("damaged", [CueAction::flash(), CueAction::shake(0.1)]),
        Cooldown::new(0.5).with_count(2),
        Counters::new().with("coins", 3),
        Flags::new().with("door.locked").with("has_key"),
        SpawnChildren::new().with_child("glow", Vec2::ZERO),
    ));
    let rows = rows_of(&world, keeper);
    let find = |label: &str, name: &str| -> String {
        rows.iter()
            .find(|(l, n, _)| *l == label && *n == name)
            .map_or_else(
                || panic!("no row {label}.{name} in {rows:?}"),
                |(_, _, value)| value.clone(),
            )
    };
    assert_eq!(find("Stats", "stat"), "armor = 3 (base 2, 1 mods)");
    assert_eq!(find("Cues", "cues"), "damaged: 2");
    assert_eq!(find("Cooldown", "next"), "0.50 s");
    assert_eq!(find("Cooldown", "remaining"), "2");
    assert_eq!(find("Counters", "counter"), "coins = 3");
    assert_eq!(find("Flags", "flags"), "door.locked, has_key");
    assert_eq!(find("SpawnChildren", "children"), "glow");
    let hero_tag = TagFilter::new().all(["team.player"]);
    let mover = world.spawn_with((
        LinearMotion::new(Vec2::new(0.0, 120.0)),
        Oscillator::position(Vec2::new(0.0, 3.0), 1.2).with_rotation(0.3, 0.8),
        Steering::seek(Target::nearest(hero_tag.clone()), 90.0),
        Knockback::new(0.2),
        SpeedLimit::y(900.0),
        Wrap::view(0.0),
        Aim::cursor(),
        Facing::new().four_way(),
        CharacterAnimator::new("idle"),
        DepthSort::new().with_offset(32.0),
    ));
    let placer = world.spawn_with((
        Follow::new(Target::source()).with_lag(0.15),
        Orbit::new(48.0, 3.0).around(Target::point(Vec2::new(10.0, 20.0))),
        StayInView::region(Vec2::ZERO, Vec2::new(640.0, 480.0)),
    ));
    let rows = rows_of(&world, mover);
    let find = |label: &str, name: &str| -> String {
        rows.iter()
            .find(|(l, n, _)| *l == label && *n == name)
            .map_or_else(
                || panic!("no row {label}.{name} in {rows:?}"),
                |(_, _, value)| value.clone(),
            )
    };
    assert_eq!(find("LinearMotion", "velocity"), "(0.00, 120.00)");
    assert_eq!(
        find("Oscillator", "channels"),
        "position (0.00, 3.00) / 1.20 s, rotation 0.30 / 0.80 s"
    );
    assert_eq!(find("Steering", "target"), "nearest all: team.player: none");
    assert_eq!(find("Knockback", "left"), "0.00 of 0.20 s");
    assert_eq!(find("SpeedLimit", "y"), "900.0");
    assert_eq!(find("Wrap", "area"), "view, margin 0");
    assert_eq!(find("Aim", "source"), "cursor");
    assert_eq!(find("Aim", "direction"), "none");
    assert_eq!(find("Facing", "source"), "motion, snap four");
    assert_eq!(find("CharacterAnimator", "state"), "idle");
    assert_eq!(find("DepthSort", "z_order"), "no sprite");
    let rows = rows_of(&world, placer);
    let find = |label: &str, name: &str| -> String {
        rows.iter()
            .find(|(l, n, _)| *l == label && *n == name)
            .map_or_else(
                || panic!("no row {label}.{name} in {rows:?}"),
                |(_, _, value)| value.clone(),
            )
    };
    assert_eq!(find("Follow", "target"), "source: none");
    assert_eq!(find("Orbit", "centre"), "point (10.00, 20.00)");
    assert_eq!(
        find("StayInView", "area"),
        "region (0.00, 0.00)..(640.00, 480.00)"
    );
    let mut resist = Resist::new().with_factor("fire", 0.5);
    resist.add_modifier("fire", "curse", Modifier::Mul(2.0));
    let warded = world.spawn_with((
        resist.with_factor("ice", 0.25),
        Penetration::new().with_points("fire", 0.25),
        Conversion::new().with_rule("fire", "ice", 0.5),
    ));
    let rows = rows_of(&world, warded);
    let find = |label: &str, name: &str| -> String {
        rows.iter()
            .find(|(l, n, _)| *l == label && *n == name)
            .map_or_else(
                || panic!("no row {label}.{name} in {rows:?}"),
                |(_, _, value)| value.clone(),
            )
    };
    assert_eq!(
        find("Resist", "resist"),
        "fire × 1 (base 0.5; curse Mul(2.0)), ice × 0.25"
    );
    assert_eq!(find("Penetration", "penetration"), "fire 0.25");
    assert_eq!(find("Conversion", "conversion"), "fire → ice × 0.5");
    let pod_rows = rows_of(&world, pod);
    assert!(
        pod_rows
            .iter()
            .any(|(l, n, v)| *l == "LocalOffset" && *n == "offset" && v == "(4.00, 0.00)")
    );
    assert!(pod_rows.iter().any(|(l, ..)| *l == "Parent"));
}

#[test]
fn an_effect_row_names_its_restore_and_its_hold_only_when_set() {
    let mut world = world();
    let regen = DataRef::inline(
        Effect::new()
            .with_period(0.1)
            .with_restore("mana", 1.5, "max_mana")
            .with_suppressed_by(["casting"]),
    );
    let plain = DataRef::inline(Effect::new().with_duration(2.0));
    let mage = world.spawn_with((Stats::new().with("mana", 0.0).with("max_mana", 10.0),));
    for effect in [regen, plain] {
        EffectRequest::new(mage, effect).apply(&mut world);
    }
    let lines = |world: &World| -> Vec<String> {
        rows_of(world, mage)
            .into_iter()
            .filter(|(label, name, _)| *label == "Effects" && *name == "effect")
            .map(|(.., value)| value)
            .collect()
    };
    let free = lines(&world);
    assert_eq!(free.len(), 2, "{free:?}");
    assert!(free[0].ends_with(", restores mana"), "{}", free[0]);
    assert!(!free[1].contains("restores") && !free[1].contains("suppressed"));
    world.insert(mage, Tags::new(["casting"]));
    let held = lines(&world);
    assert!(
        held[0].ends_with(", restores mana, suppressed"),
        "{}",
        held[0]
    );
    assert!(!held[1].contains("suppressed"), "{}", held[1]);
}

#[test]
fn a_bare_world_gets_a_registry_and_an_app_keeps_its_own() {
    let mut world = World::new();
    let mut registry = InspectRegistry::new();
    registry.register_with("Engine", |_, _| vec![("engine", "first".to_string())]);
    world.insert_resource(registry);
    let mut schedule = Schedule::new();
    KitPlugins::set().build(&mut schedule, &mut world);
    let labels: Vec<&str> = world
        .resource::<InspectRegistry>()
        .iter()
        .map(|(label, _)| label)
        .collect();
    assert_eq!(labels[0], "Engine", "the engine's rows stay first");
    assert!(labels.contains(&"Tags"));
}
