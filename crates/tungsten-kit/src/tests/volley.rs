use super::*;
use serde_json::json;
use tungsten_core::physics::{Position, PrevPosition};
use tungsten_core::{DataRef, EventQueue, Plugin, PrefabData, Schedule, Tag, Time, Transform};

use crate::foundation::lines::Line;
use crate::foundation::stats::{Modifier, StatsPlugin};
use crate::foundation::tags::{TagFilter, TagsPlugin};
use crate::foundation::trace::KitTrace;
use crate::intent::ability::{
    Abilities, AbilitiesPlugin, Ability, AbilityTarget, AbilityUsed, Direction, Payload, Used,
    use_ability,
};
use crate::intent::action_input::Intent;
use crate::intent::sheet::{Skill, SkillLine};
use crate::lifecycle::cap::CapPlugin;
use crate::motion::knockback::{Knockback, KnockbackPlugin};
use crate::motion::linear::LinearMotionPlugin;
use crate::overlap::projectile::{Projectile, ProjectilePlugin};

/// A World with a command buffer, a trace, the plugins a volley reads and
/// the prefabs `bolt` (a `linear_motion` and a projectile of pierce 2),
/// `puff` (neither) and `capped` (a `linear_motion` in a cap of two).
fn rig() -> World {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["team.enemy", "skill.projectile"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    LinearMotionPlugin.build(&mut schedule, &mut world);
    KnockbackPlugin.build(&mut schedule, &mut world);
    ProjectilePlugin.build(&mut schedule, &mut world);
    CapPlugin.build(&mut schedule, &mut world);
    AbilitiesPlugin.build(&mut schedule, &mut world);
    let mut prefabs = PrefabRegistry::new();
    for (id, data) in [
        (
            "bolt",
            json!({ "tag": "bolt", "components": {
                "linear_motion": { "velocity": [0, 0] },
                "projectile": { "pierce": 2, "range": 600 }
            } }),
        ),
        ("puff", json!({ "tag": "puff" })),
        (
            "capped",
            json!({ "tag": "capped", "components": {
                "linear_motion": { "velocity": [0, 0] },
                "cap": { "group": "capped", "max": 2, "past": "refuse" }
            } }),
        ),
    ] {
        let data: PrefabData = serde_json::from_value(data).unwrap();
        prefabs.insert(id.to_string(), data);
    }
    world.insert_resource(prefabs);
    world
}

/// The command flush that lands queued spawns.
fn flush(world: &mut World) {
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

/// An entity at `(x, y)` aiming along `aim`, owning `ability` as `#0`.
fn shooter(world: &mut World, x: f32, y: f32, aim: Vec2, ability: Ability) -> Entity {
    let mut intent = Intent::default();
    intent.set_aim(Some(aim));
    world.spawn_with((
        Position(Vec2::new(x, y)),
        PrevPosition(Vec2::new(x, y)),
        Transform::from_position(Vec2::new(x, y)),
        intent,
        Abilities::new().with(DataRef::inline(ability)),
    ))
}

/// An ability aimed along its user's aim, firing `volley`.
fn aimed(volley: Volley) -> Ability {
    Ability::new()
        .with_target(AbilityTarget::Aim)
        .with_payload(Payload::Volley(Box::new(volley)))
}

/// The rounds tagged `tag`, by index: each one's point and velocity.
fn rounds_of(world: &World, tag: &str) -> Vec<(Entity, Vec2, Vec2)> {
    let mut found: Vec<(Entity, Vec2, Vec2)> = world
        .query::<(Entity, &Tag, &Transform, Option<&LinearMotion>)>()
        .filter(|(_, named, ..)| named.name == tag)
        .map(|(entity, _, transform, motion)| {
            (
                entity,
                transform.position,
                motion.map_or(Vec2::ZERO, LinearMotion::velocity),
            )
        })
        .collect();
    found.sort_by_key(|(entity, ..)| entity.id());
    found
}

/// The angles in degrees of the rounds' velocities, by index.
fn headings(world: &World, tag: &str) -> Vec<f32> {
    rounds_of(world, tag)
        .iter()
        .map(|(_, _, velocity)| velocity.y.atan2(velocity.x).to_degrees())
        .collect()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// Whether two angles in degrees are the same direction.
fn same_angle(a: f32, b: f32) -> bool {
    let turn = (a - b).rem_euclid(360.0);
    turn < 1e-3 || 360.0 - turn < 1e-3
}

fn skipped(world: &World, entity: Entity) -> Vec<(&'static str, &'static str)> {
    world
        .resource::<KitTrace>()
        .about(entity)
        .filter_map(|entry| match entry.kind {
            TraceKind::Skipped { action, why, .. } => Some((action, why)),
            _ => None,
        })
        .collect()
}

#[test]
fn one_round_flies_along_the_direction() {
    let mut world = rig();
    let aim = Vec2::new(0.6, 0.8);
    let user = shooter(
        &mut world,
        10.0,
        20.0,
        aim,
        aimed(Volley::new("bolt").with_speed(100.0)),
    );
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    flush(&mut world);
    let rounds = rounds_of(&world, "bolt");
    assert_eq!(rounds.len(), 1);
    let (_, point, velocity) = rounds[0];
    assert_eq!(velocity, aim * 100.0, "exactly along the direction");
    assert_eq!(point, Vec2::new(10.0, 20.0), "from the user's centre");
    assert_eq!(
        world.resource::<EventQueue<AbilityUsed>>().iter().count(),
        1
    );
}

#[test]
fn rounds_spread_evenly_across_the_arc() {
    let mut world = rig();
    let user = shooter(
        &mut world,
        0.0,
        0.0,
        Vec2::Y,
        aimed(
            Volley::new("bolt")
                .with_speed(100.0)
                .with_count(5)
                .with_arc(60.0),
        ),
    );
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    flush(&mut world);
    let headings = headings(&world, "bolt");
    // Centred on 90 (down): −arc/2 + i·arc/(count−1).
    let want = [60.0, 75.0, 90.0, 105.0, 120.0];
    assert_eq!(headings.len(), 5);
    for (got, want) in headings.iter().zip(want) {
        assert!(close(*got, want), "{headings:?}");
    }
    assert_eq!(
        round_turn(60.0, 1, 0),
        0.0,
        "one round sits on the direction"
    );
    assert_eq!(round_turn(0.0, 3, 2), 0.0, "an arc of 0 stacks them");
}

#[test]
fn an_arc_of_360_rings_the_rounds_without_doubling_the_first() {
    let mut world = rig();
    let user = shooter(
        &mut world,
        0.0,
        0.0,
        Vec2::X,
        aimed(
            Volley::new("bolt")
                .with_speed(50.0)
                .with_count(4)
                .with_arc(360.0),
        ),
    );
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    flush(&mut world);
    let headings = headings(&world, "bolt");
    assert_eq!(headings.len(), 4);
    for (got, want) in headings.iter().zip([0.0, 90.0, 180.0, 270.0]) {
        assert!(same_angle(*got, want), "{headings:?}");
    }
    assert!(
        !same_angle(round_turn(360.0, 4, 3), 0.0),
        "the last is not the first"
    );
}

#[test]
fn spin_turns_each_run_by_its_angle() {
    let mut world = rig();
    let turret = shooter(
        &mut world,
        0.0,
        0.0,
        Vec2::X,
        aimed(
            Volley::new("bolt")
                .with_speed(10.0)
                .with_count(2)
                .with_arc(360.0)
                .fixed_at(0.0)
                .with_spin(15.0),
        ),
    );
    let mut runs = Vec::new();
    for _ in 0..3 {
        assert_eq!(use_ability(&mut world, turret, "#0"), Used::Used);
        flush(&mut world);
        let fresh: Vec<f32> = headings(&world, "bolt")
            .into_iter()
            .skip(runs.len() * 2)
            .collect();
        runs.push(fresh);
    }
    for (run, turn) in runs.iter().zip([0.0, 15.0, 30.0]) {
        assert!(
            same_angle(run[0], turn) && same_angle(run[1], turn + 180.0),
            "{runs:?}"
        );
    }
    assert_eq!(
        world.get::<Abilities>(turret).unwrap().runs("#0"),
        3,
        "counted per run"
    );
    // A replaced entry's spin starts over, as its cooldown does.
    let abilities = world.get_mut::<Abilities>(turret).unwrap();
    abilities.add(DataRef::by_id("#0"));
    assert_eq!(abilities.runs("#0"), 0, "a replaced entry starts over");
    // A long spin keeps its step: 7° × 1e6 runs within a turn.
    assert!(close(spin_turn(7.0, 1_000_000), (7.0e6_f64 % 360.0) as f32));
    assert_eq!(spin_turn(0.0, 9), 0.0);
}

#[test]
fn a_fixed_volley_needs_no_direction() {
    let mut world = rig();
    let down = Ability::new().with_payload(Payload::Volley(Box::new(
        Volley::new("bolt").with_speed(100.0).fixed_at(90.0),
    )));
    let loose = Ability::new().with_payload(Payload::Volley(Box::new(
        Volley::new("bolt").with_speed(100.0),
    )));
    // No aim, no intent: a `self` target with no direction.
    let user = world.spawn_with((
        Position(Vec2::ZERO),
        Transform::default(),
        Abilities::new()
            .with(DataRef::inline(down))
            .with(DataRef::inline(loose)),
    ));
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    assert_eq!(
        use_ability(&mut world, user, "#1"),
        Used::NoTarget,
        "an unfixed volley needs a direction"
    );
    flush(&mut world);
    let rounds = rounds_of(&world, "bolt");
    assert_eq!(rounds.len(), 1);
    assert!(
        close(rounds[0].2.x, 0.0) && close(rounds[0].2.y, 100.0),
        "90 points down: {:?}",
        rounds[0].2
    );
}

#[test]
fn spread_draws_once_a_round_and_never_at_zero() {
    let mut world = rig();
    world.insert_resource(KitRng::seeded(11));
    let user = shooter(
        &mut world,
        0.0,
        0.0,
        Vec2::X,
        aimed(
            Volley::new("bolt")
                .with_speed(100.0)
                .with_count(5)
                .with_spread(4.0),
        ),
    );
    let steady = shooter(
        &mut world,
        0.0,
        0.0,
        Vec2::X,
        aimed(Volley::new("puff").with_count(5)),
    );
    assert_eq!(use_ability(&mut world, steady, "#0"), Used::Used);
    assert_eq!(world.resource::<KitRng>().draws(), 0, "no draw at 0");
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    assert_eq!(world.resource::<KitRng>().draws(), 5, "one a round");
    flush(&mut world);
    let headings = headings(&world, "bolt");
    assert!(
        headings.iter().all(|turn| turn.abs() <= 4.0 + 1e-3),
        "within the spread either side: {headings:?}"
    );
    assert!(
        headings.iter().any(|turn| turn.abs() > 1e-3),
        "a draw turned one: {headings:?}"
    );
    // The same seed draws the same turns.
    let mut again = rig();
    again.insert_resource(KitRng::seeded(11));
    let user = shooter(
        &mut again,
        0.0,
        0.0,
        Vec2::X,
        aimed(
            Volley::new("bolt")
                .with_speed(100.0)
                .with_count(5)
                .with_spread(4.0),
        ),
    );
    use_ability(&mut again, user, "#0");
    flush(&mut again);
    assert_eq!(self::headings(&again, "bolt"), headings);
}

#[test]
fn each_round_takes_its_cap_its_offset_and_the_delivery() {
    let mut world = rig();
    // Offset: each round's centre on the user's plus 8 along its own way.
    let user = shooter(
        &mut world,
        30.0,
        40.0,
        Vec2::X,
        aimed(
            Volley::new("bolt")
                .with_speed(10.0)
                .with_offset(8.0)
                .with_count(2)
                .with_arc(180.0),
        ),
    );
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    flush(&mut world);
    let points: Vec<Vec2> = rounds_of(&world, "bolt")
        .iter()
        .map(|(_, point, _)| *point)
        .collect();
    assert_eq!(points.len(), 2);
    assert!(
        close(points[0].x, 30.0) && close(points[0].y, 32.0),
        "−90 from the right, up: {points:?}"
    );
    assert!(
        close(points[1].x, 30.0) && close(points[1].y, 48.0),
        "+90, down: {points:?}"
    );
    // A cap of two takes two of three; the third is skipped and traced.
    let capper = shooter(
        &mut world,
        0.0,
        0.0,
        Vec2::X,
        aimed(Volley::new("capped").with_speed(10.0).with_count(3)),
    );
    assert_eq!(use_ability(&mut world, capper, "#0"), Used::Used);
    flush(&mut world);
    assert_eq!(rounds_of(&world, "capped").len(), 2);
    assert_eq!(
        skipped(&world, capper),
        [("spawn", crate::lifecycle::cap::FULL)]
    );
    // A skill's volley: every round carries the use's delivery.
    let skilled = aimed(Volley::new("puff").with_count(3)).with_skill(Skill::new().with_damage(
        "damage.fire",
        2.0,
        3.0,
    ));
    let caster = shooter(&mut world, 0.0, 0.0, Vec2::X, skilled);
    assert_eq!(use_ability(&mut world, caster, "#0"), Used::Used);
    flush(&mut world);
    let carried: Vec<Option<Entity>> = world
        .query::<(&Tag, Option<&Delivery>)>()
        .filter(|(tag, _)| tag.name == "puff")
        .map(|(_, delivery)| delivery.and_then(Delivery::holder))
        .collect();
    assert_eq!(carried, [Some(caster); 3]);
}

/// The pierce of each `bolt`, by index.
fn pierces(world: &World) -> Vec<u32> {
    rounds_of(world, "bolt")
        .iter()
        .map(|(entity, ..)| world.get::<Projectile>(*entity).unwrap().pierce())
        .collect()
}

/// A skilled volley of `bolt`, its own count and pierce `count`, `pierce`.
fn skilled(count: u32, pierce: Option<u32>) -> Ability {
    let volley = Volley::new("bolt").with_speed(10.0).with_count(count);
    let volley = match pierce {
        Some(pierce) => volley.with_pierce(pierce),
        None => volley,
    };
    aimed(volley).with_skill(Skill::new().with_damage("damage.fire", 2.0, 3.0))
}

/// The bolts and their pierces a use of `ability` gives with the
/// skill-local `lines` on its entry.
fn sheet_run(ability: Ability, lines: Vec<SkillLine>) -> (usize, Vec<u32>) {
    let mut world = rig();
    let user = shooter(&mut world, 0.0, 0.0, Vec2::X, ability);
    world
        .get_mut::<Abilities>(user)
        .unwrap()
        .add_skill_lines("#0", "support:test", lines);
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    flush(&mut world);
    (rounds_of(&world, "bolt").len(), pierces(&world))
}

fn count_line(modifier: Modifier) -> SkillLine {
    SkillLine::stat(Stats::PROJECTILE_COUNT, Line::new(modifier))
}

fn pierce_line(modifier: Modifier) -> SkillLine {
    SkillLine::stat(Stats::PIERCE, Line::new(modifier))
}

#[test]
fn a_sheet_sets_count_and_pierce_from_its_lines() {
    // Threefold's +2 on a volley of one; a pierce line on a volley with
    // none starts from 0, so the sheet's pierce replaces the prefab's 2.
    let (count, pierces) = sheet_run(
        skilled(1, None),
        vec![
            count_line(Modifier::Add(2.0)),
            pierce_line(Modifier::Add(1.0)),
        ],
    );
    assert_eq!((count, pierces), (3, vec![1, 1, 1]));
    // Lines scoped by the skill's context reach it; others do not.
    let scoped = |tag: &str| {
        SkillLine::stat(
            Stats::PROJECTILE_COUNT,
            Line::new(Modifier::Add(1.0)).with(TagFilter::new().all([tag])),
        )
    };
    let (count, _) = sheet_run(
        skilled(2, None).with_tags(["skill.projectile"]),
        vec![scoped("skill.projectile"), scoped("team.enemy")],
    );
    assert_eq!(count, 3, "2 and the projectile line alone");
    // No lines: the volley's own count and pierce, else 0.
    assert_eq!(sheet_run(skilled(2, Some(3)), vec![]), (2, vec![3, 3]));
    assert_eq!(sheet_run(skilled(1, None), vec![]), (1, vec![0]));
}

#[test]
fn sheet_counts_clamp_to_their_bounds_then_floor() {
    assert_eq!(
        sheet_run(
            skilled(1, None),
            vec![
                count_line(Modifier::Add(40.0)),
                pierce_line(Modifier::Add(20.0))
            ]
        )
        .0,
        32,
        "projectile_count stops at 32"
    );
    let (_, pierces) = sheet_run(skilled(1, None), vec![pierce_line(Modifier::Add(20.0))]);
    assert_eq!(pierces, [16], "pierce stops at 16");
    let (count, pierces) = sheet_run(
        skilled(1, Some(1)),
        vec![
            count_line(Modifier::Add(1.7)),
            pierce_line(Modifier::Pct(0.9)),
        ],
    );
    assert_eq!((count, pierces), (2, vec![1, 1]), "2.7 and 1.9 floor");
    assert_eq!(
        sheet_run(skilled(4, None), vec![count_line(Modifier::Mul(0.0))]).0,
        1,
        "at least one round"
    );
    // A volley's count past the bound stops there under a sheet.
    assert_eq!(sheet_run(skilled(64, None), vec![]).0, 32);
}

#[test]
fn without_a_sheet_the_volleys_pierce_replaces_the_prefabs() {
    let mut world = rig();
    let user = shooter(
        &mut world,
        0.0,
        0.0,
        Vec2::X,
        aimed(
            Volley::new("bolt")
                .with_speed(10.0)
                .with_count(2)
                .with_pierce(5),
        ),
    );
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    flush(&mut world);
    assert_eq!(pierces(&world), [5, 5]);
    // The rest of the prefab's projectile stands.
    let first = rounds_of(&world, "bolt")[0].0;
    assert_eq!(world.get::<Projectile>(first).unwrap().range(), Some(600.0));
    let mut world = rig();
    let user = shooter(
        &mut world,
        0.0,
        0.0,
        Vec2::X,
        aimed(Volley::new("bolt").with_speed(10.0)),
    );
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    flush(&mut world);
    assert_eq!(pierces(&world), [2], "no pierce: the prefab's");
}

#[test]
fn away_points_from_the_target_to_the_user() {
    let mut world = rig();
    let flee = |target: AbilityTarget| {
        Ability::new()
            .with_target(target)
            .with_direction(Direction::Away)
            .with_payload(Payload::Volley(Box::new(
                Volley::new("bolt").with_speed(100.0),
            )))
    };
    let stalker = world.spawn_with((
        Position(Vec2::new(100.0, 0.0)),
        Transform::from_position(Vec2::new(100.0, 0.0)),
        crate::foundation::tags::Tags::new(["team.enemy"]),
    ));
    let nearest = AbilityTarget::Nearest {
        filter: TagFilter::new().all(["team.enemy"]),
        range: None,
    };
    let skitter = shooter(&mut world, 0.0, 0.0, Vec2::Y, flee(nearest));
    assert_eq!(use_ability(&mut world, skitter, "#0"), Used::Used);
    flush(&mut world);
    let rounds = rounds_of(&world, "bolt");
    assert_eq!(rounds.len(), 1);
    assert_eq!(
        rounds[0].2,
        Vec2::new(-100.0, 0.0),
        "from the stalker at +x to the user"
    );
    assert!(world.is_alive(stalker));
    // An aim target turns against its aim.
    let backer = shooter(&mut world, 0.0, 0.0, Vec2::Y, flee(AbilityTarget::Aim));
    assert_eq!(use_ability(&mut world, backer, "#0"), Used::Used);
    flush(&mut world);
    let rounds = rounds_of(&world, "bolt");
    assert_eq!(rounds[1].2, Vec2::new(0.0, -100.0), "against the aim down");
    // A `self` target has no point to turn from.
    let lost = shooter(&mut world, 0.0, 0.0, Vec2::Y, flee(AbilityTarget::Itself));
    assert_eq!(use_ability(&mut world, lost, "#0"), Used::NoTarget);
}

#[test]
fn a_negative_impulse_pushes_against_the_direction() {
    let mut world = rig();
    let kick = Ability::new()
        .with_target(AbilityTarget::Aim)
        .with_payload(Payload::Impulse(-120.0));
    let user = shooter(&mut world, 0.0, 0.0, Vec2::X, kick);
    world.insert(user, Knockback::new(0.2));
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    let push = world.get::<Knockback>(user).unwrap().push();
    assert_eq!(push, Vec2::new(-120.0, 0.0), "back against the aim");
    let data: Ability = serde_json::from_value(json!({
        "target": { "aim": {} },
        "payload": [{ "impulse": -120 }]
    }))
    .unwrap();
    assert_eq!(data.payload(), [Payload::Impulse(-120.0)]);
}

#[test]
fn the_load_refuses_a_bad_volley_or_away_on_itself() {
    let volley = |fields: serde_json::Value| {
        let mut volley = json!({ "prefab": "bolt" });
        volley
            .as_object_mut()
            .unwrap()
            .extend(fields.as_object().unwrap().clone());
        json!({ "target": { "aim": {} }, "payload": [{ "volley": volley }] })
    };
    for bad in [
        volley(json!({ "count": 0 })),
        volley(json!({ "count": 257 })),
        volley(json!({ "arc": -1 })),
        volley(json!({ "arc": 361 })),
        volley(json!({ "spread": -1 })),
        volley(json!({ "speed": -1 })),
        volley(json!({ "pierce": 256 })),
        volley(json!({ "fixed": "up" })),
        volley(json!({ "spin": "fast" })),
        volley(json!({ "homing": true })),
        json!({ "target": { "aim": {} }, "payload": [{ "volley": {} }] }),
        json!({ "direction": "away", "payload": [{ "impulse": 1 }] }),
        json!({ "target": { "self": {} }, "direction": "away", "payload": [{ "impulse": 1 }] }),
    ] {
        assert!(
            serde_json::from_value::<Ability>(bad.clone()).is_err(),
            "{bad}"
        );
    }
    let read: Ability = serde_json::from_value(volley(json!({
        "speed": 520, "offset": 10, "count": 256, "arc": 360, "spread": 4,
        "spin": -15, "fixed": 90, "pierce": 255
    })))
    .unwrap();
    let Payload::Volley(read) = &read.payload()[0] else {
        panic!("a volley");
    };
    assert_eq!(
        **read,
        Volley::new("bolt")
            .with_speed(520.0)
            .with_offset(10.0)
            .with_count(256)
            .with_arc(360.0)
            .with_spread(4.0)
            .with_spin(-15.0)
            .fixed_at(90.0)
            .with_pierce(255)
    );
    let away: Ability = serde_json::from_value(json!({
        "target": { "nearest": { "all": ["team.enemy"] } },
        "direction": "away",
        "payload": [{ "impulse": 1 }]
    }))
    .unwrap();
    assert_eq!(away.direction(), Direction::Away);
    // The asset check: the prefab, its motion for a speed, its projectile
    // for a pierce.
    let world = rig();
    let check = |volley: Volley| aimed(volley).check(&world).map_err(|e| format!("{e:?}"));
    assert!(check(Volley::new("bolt").with_speed(1.0).with_pierce(1)).is_ok());
    assert!(check(Volley::new("puff")).is_ok());
    for (volley, field) in [
        (Volley::new("nonesuch"), "payload.0.volley.prefab"),
        (
            Volley::new("puff").with_speed(1.0),
            "payload.0.volley.prefab",
        ),
        (
            Volley::new("capped").with_pierce(1),
            "payload.0.volley.prefab",
        ),
    ] {
        let error = check(volley).unwrap_err();
        assert!(error.contains(field), "{error}");
    }
}

// Redo 8.7's first plan, Step 2: rounds at the sheet's speed.

#[test]
fn a_volleys_rounds_and_forks_fly_at_the_sheets_speed() {
    use tungsten_core::{DataRegistry, Stage};

    use crate::damage::health::{Health, HealthPlugin};
    use crate::overlap::hit::{HitPlugin, HitShape, Hurtbox};
    // Hits, health, projectiles, `damage.fire` a damage type, and `dart`:
    // a `linear_motion`, a hitbox of radius 2 on `team.enemy`, a projectile.
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["team.enemy", "damage.fire"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    HealthPlugin.build(&mut schedule, &mut world);
    LinearMotionPlugin.build(&mut schedule, &mut world);
    HitPlugin.build(&mut schedule, &mut world);
    ProjectilePlugin.build(&mut schedule, &mut world);
    AbilitiesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "damage.fire": {} })).unwrap();
    world.resource_mut::<DataRegistry>().insert("types", types);
    let mut prefabs = PrefabRegistry::new();
    let dart: PrefabData = serde_json::from_value(json!({ "tag": "dart", "components": {
        "linear_motion": { "velocity": [0, 0] },
        "hitbox": { "shape": { "circle": 2 }, "damage": 1, "filter": { "all": ["team.enemy"] } },
        "projectile": { "range": 2000 }
    } }))
    .unwrap();
    prefabs.insert("dart".to_string(), dart);
    world.insert_resource(prefabs);
    // Fletcher's 15 % on a volley at 600 that forks once.
    let fletcher = SkillLine::stat(Stats::PROJECTILE_SPEED, Line::new(Modifier::Pct(0.15)));
    let volley = Volley::new("dart")
        .with_speed(600.0)
        .with_fork(1)
        .with_fork_angle(20.0);
    let ability = aimed(volley).with_skill(
        Skill::new()
            .with_damage("damage.fire", 1.0, 1.0)
            .with_line(fletcher),
    );
    let user = shooter(&mut world, 0.0, 0.0, Vec2::X, ability);
    let at = Vec2::new(60.0, 0.0);
    world.spawn_with((
        Position(at),
        PrevPosition(at),
        Transform::from_position(at),
        Hurtbox::new(HitShape::circle(8.0)),
        crate::Tags::new(["team.enemy"]),
        Health::new(1000.0),
    ));
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    flush(&mut world);
    let speeds = |world: &World| {
        rounds_of(world, "dart")
            .iter()
            .map(|(.., velocity)| velocity.length())
            .collect::<Vec<f32>>()
    };
    let flying = speeds(&world);
    assert!(
        flying.len() == 1 && (flying[0] - 690.0).abs() < 1e-2,
        "{flying:?}"
    );
    // 11.5 px a step: it meets the foe at its fifth and forks there.
    for _ in 0..6 {
        world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
        schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
        world.resource_mut::<Time>().leave_fixed_steps();
        flush(&mut world);
        world.flush_events();
    }
    let children = speeds(&world);
    assert!(
        children.len() == 2 && children.iter().all(|speed| (speed - 690.0).abs() < 1e-2),
        "its two children at its speed: {children:?}"
    );
}

#[test]
fn isometric_volley_lands_its_round_on_the_users_ground_point() {
    use std::path::PathBuf;

    use tungsten_core::assets::{FilterMode, TextureHandle, UvRect};
    use tungsten_core::{AssetRegistry, Orientation, Sprite};

    let fired = |iso: bool| {
        let mut world = rig();
        if iso {
            world.insert_resource(Orientation::Isometric);
        }
        // A 32 × 32 user and an 8 × 4 dart, each drawn from its top-left.
        let mut assets = AssetRegistry::new();
        for (id, width, height) in [("hero", 32, 32), ("dart", 8, 4)] {
            assets.register_sprite(
                id.to_string(),
                FilterMode::Nearest,
                width,
                height,
                PathBuf::from(format!("{id}.png")),
                TextureHandle(0),
                UvRect::FULL,
                None,
                None,
                None,
            );
        }
        let hero = assets.sprite_id("hero").unwrap();
        world.insert_resource(assets);
        let dart: PrefabData =
            serde_json::from_value(json!({ "tag": "dart", "sprite": { "asset_id": "dart" } }))
                .unwrap();
        world
            .resource_mut::<PrefabRegistry>()
            .insert("dart".to_string(), dart);
        let user = shooter(&mut world, 100.0, 50.0, Vec2::X, aimed(Volley::new("dart")));
        world.insert(user, Sprite::new(hero));
        assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
        flush(&mut world);
        let (round, at, _) = rounds_of(&world, "dart")[0];
        (at, crate::centre_of(&world, round))
    };
    // The plain view: the dart's art centre (4, 2) on the user's, (116, 66),
    // as before.
    assert_eq!(
        fired(false),
        (Vec2::new(112.0, 64.0), Some(Vec2::new(116.0, 66.0)))
    );
    // Under the view: the dart's ground point on the user's, where
    // `centre_of` finds it again.
    assert_eq!(
        fired(true),
        (Vec2::new(100.0, 50.0), Some(Vec2::new(100.0, 50.0)))
    );
}

/// A `Floors` table: layer `world` (0) the base, `world_1` (1) floor 1's
/// copy of it.
fn floors_table(world: &mut World) {
    use tungsten_core::{Above, Floors, PhysicsLayers, insert_floors};
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    assert!(insert_floors(world, table));
}

#[test]
fn two_floors_a_volleys_rounds_take_their_shooters_floor() {
    use tungsten_core::{Floor, set_floor};
    // A shooter on floor 1 fires two bolts, each on floor 1 from the
    // flush; without a table, on no floor.
    for table in [false, true] {
        let mut world = rig();
        if table {
            floors_table(&mut world);
        }
        let user = shooter(
            &mut world,
            10.0,
            20.0,
            Vec2::X,
            aimed(Volley::new("bolt").with_speed(100.0).with_count(2)),
        );
        set_floor(&mut world, user, 1);
        assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
        flush(&mut world);
        let floors: Vec<Option<i8>> = rounds_of(&world, "bolt")
            .iter()
            .map(|&(round, ..)| world.get::<Floor>(round).map(|floor| floor.0))
            .collect();
        assert_eq!(floors, [table.then_some(1); 2], "table {table}");
    }
}
