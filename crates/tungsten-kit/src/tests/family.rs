use super::*;
use serde_json::json;
use tungsten_core::physics::{Position, PrevPosition};
use tungsten_core::save::{capture_world, restore_world};
use tungsten_core::{
    CommandBuffer, DataRef, DataRegistry, EventQueue, Plugin, PrefabData, PrefabRegistry, Schedule,
    Stage, Tag, Transform,
};

use crate::damage::health::{Damaged, HealthPlugin};
use crate::damage::kinds::DamageTypes;
use crate::foundation::lines::Line;
use crate::foundation::source::SourcePlugin;
use crate::foundation::stats::{Modifier, StatsPlugin};
use crate::foundation::tags::{TagFilter, TagsPlugin};
use crate::foundation::trace::KitTrace;
use crate::intent::ability::{
    Abilities, AbilitiesPlugin, Ability, AbilityTarget, Payload, Used, use_ability,
};
use crate::intent::action_input::Intent;
use crate::intent::sheet::{Skill, SkillLine};
use crate::motion::drive::point_of;
use crate::motion::linear::LinearMotionPlugin;
use crate::overlap::hit::{HitPlugin, HitShape, Hurtbox, Struck};
use crate::overlap::projectile::ProjectilePlugin;

/// A step of 1/60 s: a dart covers 10 px.
const DT: f32 = 1.0 / 60.0;
/// The darts' speed.
const SPEED: f32 = 600.0;

/// What a restored entity takes, as a state's marker.
#[derive(Debug, Clone, Copy)]
struct Restored;

/// A World and its schedule: a command buffer, a trace, the plugins a
/// family reads (hits among them), `damage.fire` as a tag and a damage type, and the prefabs
/// `dart` (a `linear_motion`, a hitbox of radius 2 striking `team.enemy`
/// and a projectile) and `lance` (the same, its projectile's pierce 2).
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["team.enemy", "damage.fire"])
        .build(&mut schedule, &mut world);
    SourcePlugin.build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    HealthPlugin.build(&mut schedule, &mut world);
    LinearMotionPlugin.build(&mut schedule, &mut world);
    HitPlugin.build(&mut schedule, &mut world);
    ProjectilePlugin.build(&mut schedule, &mut world);
    AbilitiesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: DamageTypes = serde_json::from_value(json!({ "damage.fire": {} })).unwrap();
    world.resource_mut::<DataRegistry>().insert("game", types);
    let mut prefabs = PrefabRegistry::new();
    for (id, pierce) in [("dart", 0), ("lance", 2)] {
        let data: PrefabData = serde_json::from_value(json!({ "tag": id, "components": {
            "linear_motion": { "velocity": [0, 0] },
            "hitbox": { "shape": { "circle": 2 }, "damage": 1, "filter": { "all": ["team.enemy"] } },
            "projectile": { "pierce": pierce, "range": 2000 }
        } }))
        .unwrap();
        prefabs.insert(id.to_string(), data);
    }
    world.insert_resource(prefabs);
    (world, schedule)
}

/// The command flush that lands queued spawns.
fn flush(world: &mut World) {
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

/// What steps did: their strikes as (round, target) and their damage as
/// (target, amount), in order.
#[derive(Debug, Default)]
struct Did {
    struck: Vec<(Entity, Entity)>,
    hurt: Vec<(Entity, f32)>,
}

impl Did {
    /// The targets struck, in order.
    fn targets(&self) -> Vec<Entity> {
        self.struck.iter().map(|&(_, target)| target).collect()
    }
}

/// `count` frames of one fixed step of [`DT`] each, then the frame's
/// flushes; what they did.
fn steps(world: &mut World, schedule: &mut Schedule, count: usize) -> Did {
    let mut did = Did::default();
    for _ in 0..count {
        world.resource_mut::<Time>().advance_frame(DT);
        schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
        world.resource_mut::<Time>().leave_fixed_steps();
        did.struck.extend(
            world
                .resource::<EventQueue<Struck>>()
                .iter_current()
                .map(|struck| (struck.entity, struck.target)),
        );
        did.hurt.extend(
            world
                .resource::<EventQueue<Damaged>>()
                .iter_current()
                .map(|hit| (hit.entity, hit.amount)),
        );
        flush(world);
        world.flush_events();
    }
    did
}

/// A foe at `(x, y)`: a hurtbox of radius 8, `team.enemy`, plenty of
/// health.
fn foe(world: &mut World, x: f32, y: f32) -> Entity {
    let at = Vec2::new(x, y);
    world.spawn_with((
        Position(at),
        PrevPosition(at),
        Transform::from_position(at),
        Hurtbox::new(HitShape::circle(8.0)),
        Tags::new(["team.enemy"]),
        Health::new(1000.0),
    ))
}

/// A shooter at the origin aiming right, owning `ability` as `#0`.
fn shooter(world: &mut World, ability: Ability) -> Entity {
    let mut intent = Intent::default();
    intent.set_aim(Some(Vec2::X));
    world.spawn_with((
        Position(Vec2::ZERO),
        PrevPosition(Vec2::ZERO),
        Transform::from_position(Vec2::ZERO),
        intent,
        Abilities::new().with(DataRef::inline(ability)),
    ))
}

/// A volley of `prefab`s at [`SPEED`].
fn volley(prefab: &str) -> Volley {
    Volley::new(prefab).with_speed(SPEED)
}

/// An ability along its user's aim, firing `volley`.
fn aimed(volley: Volley) -> Ability {
    Ability::new()
        .with_target(AbilityTarget::Aim)
        .with_payload(Payload::Volley(Box::new(volley)))
}

/// `ability` as a skill dealing fire 10 to 10.
fn skilled(ability: Ability) -> Ability {
    ability.with_skill(Skill::new().with_damage("damage.fire", 10.0, 10.0))
}

/// Uses `user`'s `#0`, which must be used.
fn fire(world: &mut World, user: Entity) {
    assert_eq!(use_ability(world, user, "#0"), Used::Used);
}

/// The rounds tagged `tag`, by entity ID.
fn rounds(world: &World, tag: &str) -> Vec<Entity> {
    let mut found: Vec<Entity> = world
        .query::<(Entity, &Tag)>()
        .filter(|(_, named)| named.name == tag)
        .map(|(entity, _)| entity)
        .collect();
    found.sort_by_key(|entity| entity.id());
    found
}

/// `round`'s velocity.
fn velocity(world: &World, round: Entity) -> Vec2 {
    world.get::<LinearMotion>(round).unwrap().velocity()
}

/// The angle of `vector` in degrees, y down.
fn degrees(vector: Vec2) -> f32 {
    vector.y.atan2(vector.x).to_degrees()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// The families live.
fn families(world: &World) -> &Families {
    world.resource::<Families>()
}

/// The skipped actions traced, with their reasons.
fn skipped(world: &World) -> Vec<(&'static str, &'static str)> {
    world
        .resource::<KitTrace>()
        .iter()
        .filter_map(|entry| match entry.kind {
            TraceKind::Skipped { action, why, .. } => Some((action, why)),
            _ => None,
        })
        .collect()
}

#[test]
fn pierce_comes_first_and_tags_pierced() {
    let (mut world, mut schedule) = rig();
    let user = shooter(
        &mut world,
        skilled(aimed(volley("dart").with_pierce(1).with_fork(1))),
    );
    let near = foe(&mut world, 60.0, 0.0);
    let far = foe(&mut world, 120.0, 0.0);
    fire(&mut world, user);
    // The near foe at the sixth step: passed on its pierce, not forked.
    assert_eq!(steps(&mut world, &mut schedule, 8).targets(), [near]);
    let dart = rounds(&world, "dart")[0];
    assert!(!world.get::<Projectile>(dart).unwrap().is_spent());
    assert!(
        world
            .get::<Delivery>(dart)
            .unwrap()
            .state()
            .has("delivery.pierced")
    );
    // The far one past its pierce: it forks there.
    assert_eq!(steps(&mut world, &mut schedule, 5).targets(), [far]);
    let children = rounds(&world, "dart");
    assert_eq!(children.len(), 2, "its two children, it gone");
    assert!(!children.contains(&dart));
}

/// A level-20 lance down a line of four: its hits' explanations name the
/// `levels` curve that set their base, the sheet's `pierce` (the volley's
/// 1 and a skill line's 1) and the pierces before each (8.6's pass 4).
#[test]
fn a_levelled_lances_hits_name_its_curve_and_their_pierces() {
    use crate::build::explain_hit;
    use crate::foundation::curve::Curve;
    use crate::foundation::explain::{KitExplain, LineOutcome};

    let (mut world, mut schedule) = rig();
    let points = Curve::new([(1.0, 10.0), (10.0, 40.0), (20.0, 120.0)]);
    world
        .resource_mut::<DataRegistry>()
        .insert("hoarfrost_damage", points);
    world.insert_resource(KitExplain::new());
    let skill = Skill::new()
        .with_damage("damage.fire", 10.0, 10.0)
        .with_level_curve("damage", DataRef::by_id("hoarfrost_damage"))
        .with_line(SkillLine::stat(
            Stats::PIERCE,
            Line::new(Modifier::Add(1.0)),
        ));
    let lance = aimed(volley("lance").with_pierce(1)).with_skill(skill);
    let user = shooter(&mut world, lance);
    world
        .get_mut::<Abilities>(user)
        .unwrap()
        .set_level("#0", 20);
    let foes = [60.0, 120.0, 180.0, 240.0].map(|x| foe(&mut world, x, 0.0));
    fire(&mut world, user);
    let did = steps(&mut world, &mut schedule, 30);
    assert_eq!(did.targets(), foes[..3], "pierce 2: the fourth spared");
    assert!(
        did.hurt.iter().all(|&(_, amount)| amount == 120.0),
        "{:?}",
        did.hurt
    );
    let hit_on = |target| explain_hit(&world, target, 0).unwrap();
    let pierced: Vec<u32> = foes[..3].iter().map(|&foe| hit_on(foe).pierced).collect();
    assert_eq!(pierced, [0, 1, 2]);
    let second = format!("hit on {} from {user}: 120.00, after 1 pierce\n", foes[1]);
    assert!(hit_on(foes[1]).to_string().starts_with(&second));
    let hit = hit_on(foes[2]);
    let curve = Some(("hoarfrost_damage".to_owned(), 20.0));
    assert_eq!(hit.parts[0].origins[0].curve, curve);
    let sheet = hit.sheet.as_deref().unwrap();
    let pierce = sheet
        .stats
        .iter()
        .find(|stat| stat.stat == Stats::PIERCE)
        .unwrap();
    assert_eq!(
        (pierce.base, pierce.clamp, pierce.value),
        (1.0, [0.0, 16.0], 2.0)
    );
    let lines: Vec<(&str, &LineOutcome)> = (pierce.lines.iter())
        .map(|line| (line.source.as_str(), &line.outcome))
        .collect();
    assert_eq!(lines, [("skill:#0", &LineOutcome::Applied)]);
    let listing = format!("{hit}{sheet}");
    for line in [
        format!("hit on {} from {user}: 120.00, after 2 pierces", foes[2]),
        "  pierce 2.00 in [0, 16]: 2.00 × 1.00 × 1.00".to_owned(),
        "fire part  120–120   from fire 120–120 (curve hoarfrost_damage at level 20)".to_owned(),
    ] {
        assert!(listing.lines().any(|got| got == line), "{line}\n{listing}");
    }
    let at_hit = "120.00   from fire 120–120 (curve hoarfrost_damage at level 20) at u ";
    assert!(listing.contains(at_hit), "{listing}");
}

#[test]
fn a_family_lives_through_the_steps_before_its_first_rounds_land() {
    let (mut world, mut schedule) = rig();
    let user = shooter(
        &mut world,
        aimed(volley("dart").with_count(3).with_chain(1)),
    );
    fire(&mut world, user);
    assert_eq!(families(&world).counts(0), Some((0, 3)), "all queued");
    // A frame of two fixed steps before its one flush: the recounts find no
    // round in the World and keep the family for its queued ones.
    world.resource_mut::<Time>().advance_frame(DT);
    for _ in 0..2 {
        schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
        assert_eq!(families(&world).counts(0), Some((0, 3)));
    }
    world.resource_mut::<Time>().leave_fixed_steps();
    flush(&mut world);
    world.flush_events();
    steps(&mut world, &mut schedule, 1);
    assert_eq!(families(&world).counts(0), Some((3, 0)), "all landed");
}

#[test]
fn a_fork_ends_its_parent_and_flies_two_children_at_its_angle() {
    let (mut world, mut schedule) = rig();
    let user = shooter(
        &mut world,
        aimed(volley("dart").with_fork(1).with_fork_angle(20.0)),
    );
    let target = foe(&mut world, 60.0, 0.0);
    fire(&mut world, user);
    assert_eq!(steps(&mut world, &mut schedule, 6).targets(), [target]);
    // Its children at its contact, 20° either side of its heading at its
    // speed, a fork fewer.
    let children = rounds(&world, "dart");
    assert_eq!(children.len(), 2);
    let mut headings: Vec<f32> = children
        .iter()
        .map(|&child| {
            let at = world.get::<Transform>(child).unwrap().position;
            assert!(at.distance(Vec2::new(50.0, 0.0)) < 1e-2, "{at}");
            assert!(close(velocity(&world, child).length(), SPEED));
            assert_eq!(world.get::<Lineage>(child).unwrap().forks, 0);
            degrees(velocity(&world, child))
        })
        .collect();
    headings.sort_by(f32::total_cmp);
    assert!(
        close(headings[0], -20.0) && close(headings[1], 20.0),
        "{headings:?}"
    );
    // They fly on, the target struck once.
    assert!(steps(&mut world, &mut schedule, 4).struck.is_empty());
}

#[test]
fn children_carry_forked_and_spend_no_pierce() {
    let (mut world, mut schedule) = rig();
    let user = shooter(
        &mut world,
        skilled(aimed(volley("lance").with_pierce(2).with_fork(1))),
    );
    let foes = [60.0, 100.0, 140.0].map(|x| foe(&mut world, x, 0.0));
    fire(&mut world, user);
    // Two passes, then a fork at the third.
    assert_eq!(steps(&mut world, &mut schedule, 14).targets(), foes);
    let children = rounds(&world, "lance");
    assert_eq!(children.len(), 2);
    for child in children {
        assert_eq!(world.get::<Projectile>(child).unwrap().pierce(), 0);
        let state = world.get::<Delivery>(child).unwrap().state();
        assert!(state.has("delivery.forked") && state.has("delivery.pierced"));
    }
}

#[test]
fn a_chain_turns_to_the_nearest_unstruck_target_in_range() {
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, aimed(volley("dart").with_chain(1)));
    let first = foe(&mut world, 60.0, 0.0);
    let near = foe(&mut world, 60.0, 100.0);
    let far = foe(&mut world, 60.0, -150.0);
    fire(&mut world, user);
    assert_eq!(steps(&mut world, &mut schedule, 6).targets(), [first]);
    let dart = rounds(&world, "dart")[0];
    let lineage = *world.get::<Lineage>(dart).unwrap();
    assert_eq!((lineage.chains, lineage.claimed), (0, Some(near)));
    // Turned from its contact at (50, 0) to the near one's centre, at its
    // speed.
    let toward = (Vec2::new(60.0, 100.0) - Vec2::new(50.0, 0.0)).normalize();
    assert!(velocity(&world, dart).distance(toward * SPEED) < 1e-2);
    assert_eq!(steps(&mut world, &mut schedule, 12).targets(), [near]);
    assert!(rounds(&world, "dart").is_empty(), "no chain left: it ended");
    let _ = far;
}

#[test]
fn a_chain_with_nothing_in_range_ends_the_round() {
    let (mut world, mut schedule) = rig();
    let user = shooter(
        &mut world,
        aimed(volley("dart").with_chain(2).with_chain_range(80.0)),
    );
    let first = foe(&mut world, 60.0, 0.0);
    foe(&mut world, 60.0, 120.0);
    fire(&mut world, user);
    assert_eq!(steps(&mut world, &mut schedule, 10).targets(), [first]);
    assert!(rounds(&world, "dart").is_empty());
    // A chain on the step its seconds run out ends it at the strike, a
    // target in range or not.
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, aimed(volley("dart").with_chain(2)));
    let first = foe(&mut world, 55.0, 0.0);
    foe(&mut world, 55.0, 60.0);
    fire(&mut world, user);
    steps(&mut world, &mut schedule, 1);
    let dart = rounds(&world, "dart")[0];
    *world.get_mut::<Projectile>(dart).unwrap() =
        Projectile::new().with_range(2000.0).with_seconds(4.5 * DT);
    assert!(steps(&mut world, &mut schedule, 4).struck.is_empty());
    assert_eq!(steps(&mut world, &mut schedule, 1).targets(), [first]);
    assert!(rounds(&world, "dart").is_empty(), "ended at the strike");
}

#[test]
fn a_chained_strike_carries_chained_and_its_lines_apply() {
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, skilled(aimed(volley("dart").with_chain(1))));
    // A line only a chained hit's state reaches: half its damage.
    world.get_mut::<Abilities>(user).unwrap().add_skill_lines(
        "#0",
        "support:ricochet",
        vec![SkillLine::stat(
            Stats::DAMAGE,
            Line::new(Modifier::Mul(0.5)).with(TagFilter::new().all(["delivery.chained"])),
        )],
    );
    let first = foe(&mut world, 60.0, 0.0);
    let next = foe(&mut world, 60.0, 100.0);
    fire(&mut world, user);
    let did = steps(&mut world, &mut schedule, 18);
    assert_eq!(did.hurt, [(first, 10.0), (next, 5.0)]);
}

#[test]
fn each_volley_payload_is_its_own_family_and_the_load_refuses_one_past_64() {
    let (mut world, mut schedule) = rig();
    let ability = aimed(volley("dart").with_chain(1))
        .with_payload(Payload::Volley(Box::new(volley("dart").with_fork(1))));
    let user = shooter(&mut world, ability);
    fire(&mut world, user);
    assert_eq!(families(&world).len(), 2);
    steps(&mut world, &mut schedule, 1);
    let mut ids: Vec<u64> = rounds(&world, "dart")
        .iter()
        .map(|&dart| world.get::<Lineage>(dart).unwrap().family)
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, [0, 1]);
    // A chaining or forking volley holds at most 64 rounds; a plain one may
    // hold more.
    let load = |volley: serde_json::Value| {
        serde_json::from_value::<Ability>(json!({
            "target": { "aim": {} },
            "payload": [{ "volley": volley }]
        }))
    };
    for good in [
        json!({ "prefab": "dart", "count": 64, "chain": 1 }),
        json!({ "prefab": "dart", "count": 65 }),
    ] {
        assert!(load(good.clone()).is_ok(), "{good}");
    }
    for bad in [
        json!({ "prefab": "dart", "count": 65, "chain": 1 }),
        json!({ "prefab": "dart", "count": 65, "fork": 1 }),
    ] {
        let error = load(bad.clone()).unwrap_err().to_string();
        assert!(error.contains("at most 64 rounds"), "{bad}: {error}");
    }
}

#[test]
fn a_family_strikes_a_target_once() {
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, skilled(aimed(volley("dart").with_count(3))));
    let target = foe(&mut world, 60.0, 0.0);
    fire(&mut world, user);
    assert_eq!(steps(&mut world, &mut schedule, 8).targets(), [target]);
    // The others passed it by and fly on.
    let darts = rounds(&world, "dart");
    assert_eq!(darts.len(), 2);
    assert!(
        darts
            .iter()
            .all(|&dart| point_of(&world, dart).is_some_and(|at| at.x > 60.0))
    );
}

#[test]
fn two_rounds_of_a_family_never_claim_one_target() {
    let (mut world, mut schedule) = rig();
    // One round right, one left, each chaining once.
    let user = shooter(
        &mut world,
        aimed(volley("dart").with_count(2).with_arc(360.0).with_chain(1)),
    );
    let right = foe(&mut world, 60.0, 0.0);
    let left = foe(&mut world, -60.0, 0.0);
    // Below both contacts alike, nearer than the one above, and both
    // nearer than the far side's foe.
    let below = foe(&mut world, 0.0, 60.0);
    let above = foe(&mut world, 0.0, -90.0);
    fire(&mut world, user);
    let mut struck = steps(&mut world, &mut schedule, 6).targets();
    struck.sort_by_key(|entity| entity.id());
    assert_eq!(struck, [right, left]);
    let mut claims: Vec<Entity> = rounds(&world, "dart")
        .iter()
        .filter_map(|&dart| world.get::<Lineage>(dart).unwrap().claimed)
        .collect();
    claims.sort_by_key(|entity| entity.id());
    assert_eq!(claims, [below, above], "one each");
    let mut struck = steps(&mut world, &mut schedule, 16).targets();
    struck.sort_by_key(|entity| entity.id());
    assert_eq!(struck, [below, above]);
}

#[test]
fn a_fork_past_the_bound_ends_its_parent_unforked_and_traces_it() {
    // A stack of rounds forking at one foe: the first strikes it, the rest
    // pass it by. Its end and two children make 64 from 63 rounds, 65 from
    // 64.
    for (count, forks) in [(63, true), (64, false)] {
        let (mut world, mut schedule) = rig();
        let user = shooter(
            &mut world,
            aimed(volley("dart").with_count(count).with_fork(1)),
        );
        let target = foe(&mut world, 60.0, 0.0);
        fire(&mut world, user);
        assert_eq!(steps(&mut world, &mut schedule, 6).targets(), [target]);
        let alive = rounds(&world, "dart").len();
        let bound = ("fork", "its family is at its bound of 64 rounds");
        if forks {
            assert_eq!(alive, 64, "62 passing and 2 children");
            assert!(!skipped(&world).contains(&bound));
        } else {
            assert_eq!(alive, 63, "63 passing, no children");
            assert!(skipped(&world).contains(&bound));
        }
    }
}

#[test]
fn rounds_without_a_lineage_hit_as_before() {
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, aimed(volley("dart").with_count(3)));
    let target = foe(&mut world, 60.0, 0.0);
    fire(&mut world, user);
    assert!(families(&world).is_empty());
    steps(&mut world, &mut schedule, 1);
    assert!(
        rounds(&world, "dart")
            .iter()
            .all(|&dart| !world.has::<Lineage>(dart))
    );
    // A plain volley's pellets each strike.
    assert_eq!(
        steps(&mut world, &mut schedule, 7).targets(),
        [target, target, target]
    );
}

#[test]
fn a_family_with_no_rounds_left_is_freed() {
    let (mut world, mut schedule) = rig();
    let user = shooter(
        &mut world,
        aimed(volley("dart").with_chain(1).with_chain_range(1.0)),
    );
    let target = foe(&mut world, 60.0, 0.0);
    fire(&mut world, user);
    assert_eq!(families(&world).len(), 1);
    assert_eq!(steps(&mut world, &mut schedule, 6).targets(), [target]);
    assert!(
        rounds(&world, "dart").is_empty(),
        "nothing in range: it ended"
    );
    assert_eq!(families(&world).len(), 1, "until the next recount");
    steps(&mut world, &mut schedule, 1);
    assert!(families(&world).is_empty());
    // A round that lands already ending leaves its family's queue at the
    // recount that sees it, so the family goes there.
    let (mut world, _) = rig();
    let user = shooter(&mut world, aimed(volley("dart").with_chain(1)));
    fire(&mut world, user);
    flush(&mut world);
    let dart = rounds(&world, "dart")[0];
    world.insert(dart, Despawning);
    let mut live = world.remove_resource::<Families>().unwrap();
    assert_eq!(live.len(), 1);
    recount(&mut world, &mut live, &mut Vec::new());
    assert!(live.is_empty(), "{live:?}");
}

#[test]
fn a_restore_drops_every_family() {
    let (mut world, mut schedule) = rig();
    let user = shooter(
        &mut world,
        aimed(
            volley("dart")
                .with_count(2)
                .with_chain(1)
                .with_chain_range(1.0),
        ),
    );
    let target = foe(&mut world, 60.0, 0.0);
    fire(&mut world, user);
    steps(&mut world, &mut schedule, 1);
    assert_eq!(families(&world).len(), 1);
    let saved = capture_world(&world).unwrap();
    restore_world(&mut world, &saved, &(Restored,)).unwrap();
    assert!(families(&world).is_empty());
    // Its rounds hit as plain ones: each strikes.
    assert_eq!(
        steps(&mut world, &mut schedule, 6).targets(),
        [target, target]
    );
}
