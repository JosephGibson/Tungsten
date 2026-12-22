use super::*;
use glam::Vec2;
use serde_json::{Value, json};
use tungsten_core::save::{capture_world, restore_world};
use tungsten_core::{CommandBuffer, DataRef, EventQueue, Schedule, Stage, Time};

use crate::chemistry::queue::{Entry, Receiver, Settings, Stimulus, keyed};
use crate::chemistry::{Chemistry, ChemistryPlugin, Interaction};
use crate::damage::defense::Resist;
use crate::damage::effects::{
    Applied, Effect, EffectRequest, Effects, EffectsPlugin, FactorAt, end_effect_at,
    holder_factor_at, impairment,
};
use crate::damage::health::{DamagedPart, Health, HealthPlugin};
use crate::damage::kinds::DamageTypes;
use crate::damage::pipeline::{DamagePart, DamageRequest, Resolver};
use crate::foundation::curve::Curve;
use crate::foundation::explain::{HitRecord, KitExplain};
use crate::foundation::lines::Read;
use crate::foundation::stats::{StatBoundsList, StatId, Stats, StatsPlugin};
use crate::foundation::tags::{Tags, TagsPlugin};
use crate::overlap::grid::{Blow, strike};
use crate::sim::{SimPlugin, SimState};

const STEP: f32 = 1.0 / 60.0;

/// What a restored spawn takes, as a state's marker.
#[derive(Debug, Clone, Copy)]
struct Restored;

/// §4.5's humanoid: by name, `arm.left` 1, `foot.left` 2, `head` 3,
/// `leg.left` 4 and `torso` 5.
fn humanoid() -> Value {
    json!({ "sites": {
        "head": { "cover": 0.08, "tags": ["site.head"], "capacity": { "consciousness": 0.6 } },
        "torso": { "cover": 0.32, "capacity": { "consciousness": 0.4 } },
        "arm.left": { "cover": 0.1, "capacity": { "manipulation": 0.5 } },
        "leg.left": { "cover": 0.11, "capacity": { "moving": 0.25 } },
        "foot.left": { "cover": 0.03, "capacity": { "moving": 0.25 } }
    } })
}

fn plan_of_value(value: Value) -> BodyPlan {
    serde_json::from_value(value).unwrap()
}

/// A World with tags, stats, health, effects, chemistry, the sim and the
/// body, the damage type `cut`, the curve `identity` and `plan` as the
/// `body_plans` entry `humanoid`.
fn rig_with(plan: Value) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["site.head", "body.flesh", "status.bruise"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    HealthPlugin.build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    ChemistryPlugin::new().build(&mut schedule, &mut world);
    SimPlugin::new().build(&mut schedule, &mut world);
    BodyPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: DamageTypes = serde_json::from_value(json!({ "cut": {} })).unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("fantasy", types);
    data.insert("identity", Curve::new([(0.0, 0.0), (1.0, 1.0)]));
    data.insert("humanoid", plan_of_value(plan));
    (world, schedule)
}

fn rig() -> (World, Schedule) {
    rig_with(humanoid())
}

fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(STEP);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

fn effect(world: &mut World, id: &str, effect: Value) -> DataRef<Effect> {
    let effect: Effect = serde_json::from_value(effect).unwrap();
    world.resource_mut::<DataRegistry>().insert(id, effect);
    DataRef::by_id(id)
}

/// A body of the plan `humanoid` with health, flesh's tag and `stats`.
fn body_holder(world: &mut World, stats: Stats) -> Entity {
    world.spawn_with((
        Health::new(1000.0),
        Tags::new(["body.flesh"]),
        stats,
        Body::new("humanoid"),
    ))
}

/// Each instance of `id` on `entity`: its site's name and intensity, by
/// serial.
fn sited(world: &World, entity: Entity, id: &str) -> Vec<(Option<String>, Option<f32>)> {
    let body = world.get::<Body>(entity);
    world
        .get::<Effects>(entity)
        .map(|effects| {
            effects
                .instances()
                .filter(|instance| instance.effect().id() == Some(id))
                .map(|instance| {
                    (
                        body.and_then(|body| body.site_of(instance.serial()))
                            .map(str::to_owned),
                        instance.intensity(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_body_plans_kind_checks_its_sites_covers_and_capacities() {
    let plan = plan_of_value(humanoid());
    assert_eq!(
        plan.sites().collect::<Vec<_>>(),
        ["arm.left", "foot.left", "head", "leg.left", "torso"],
        "a plan's sites sort by name"
    );
    assert_eq!(
        (
            plan.index("arm.left"),
            plan.index("foot.left"),
            plan.index("tail")
        ),
        (Some(1), Some(2), None)
    );
    assert_eq!(plan.site(3).unwrap().tags, ["site.head"]);
    assert_eq!(
        plan.shares("moving")
            .map(|(site, share)| (site.name.as_str(), share))
            .collect::<Vec<_>>(),
        [("foot.left", 0.25), ("leg.left", 0.25)]
    );
    let back: BodyPlan = serde_json::from_value(serde_json::to_value(&plan).unwrap()).unwrap();
    assert_eq!(back, plan, "a plan round-trips");
    for (bad, why) in [
        (json!({ "sites": {} }), "at least one site"),
        (
            json!({ "sites": { "Head": { "cover": 1 } } }),
            "not a site name",
        ),
        (
            json!({ "sites": { "head": { "cover": -1 } } }),
            "cover: must be finite and >= 0",
        ),
        (
            json!({ "sites": { "head": { "cover": 0 } } }),
            "covers sum above 0",
        ),
        (
            json!({ "sites": { "head": { "cover": 1, "capacity": { "moving": 1.5 } } } }),
            "a share in [0, 1]",
        ),
        (
            json!({ "sites": {
                "a": { "cover": 1, "capacity": { "moving": 0.6 } },
                "b": { "cover": 1, "capacity": { "moving": 0.6 } }
            } }),
            "past 1",
        ),
        (
            json!({ "sites": { "head": { "cover": 1, "capacity": { "Moving": 0.5 } } } }),
            "not a capacity name",
        ),
        (
            json!({ "sites": { "head": { "cover": 1, "tags": ["Bad"] } } }),
            "not a tag name",
        ),
        (
            json!({ "sites": { "head": { "cover": 1, "size": 2 } } }),
            "unknown field",
        ),
        (
            json!({ "sites": { "head": { "cover": 1 } }, "extra": 1 }),
            "unknown field",
        ),
    ] {
        let error = serde_json::from_value::<BodyPlan>(bad.clone())
            .unwrap_err()
            .to_string();
        assert!(error.contains(why), "{bad}: {error}");
    }
    // The kind's load check: each site's tags declared.
    let (world, _) = rig();
    assert!(DataRef::inline(plan).check(&world, "plan").is_ok());
    let undeclared =
        plan_of_value(json!({ "sites": { "head": { "cover": 1, "tags": ["site.tail"] } } }));
    let error = DataRef::inline(undeclared)
        .check(&world, "plan")
        .unwrap_err();
    assert_eq!(error.id, "site.tail", "{error:?}");
}

#[test]
fn a_sited_status_keeps_one_instance_per_site() {
    let (mut world, _) = rig();
    let bruise = effect(
        &mut world,
        "bruise",
        json!({ "intensity": { "max": 5, "decay": 0 } }),
    );
    let pell = body_holder(&mut world, Stats::new());
    let (foot, arm) = (
        site_index(&world, pell, "foot.left"),
        site_index(&world, pell, "arm.left"),
    );
    assert_eq!((foot, arm, site_index(&world, pell, "tail")), (2, 1, 0));
    let at = |site: u8| EffectRequest::new(pell, bruise.clone()).at_site_index(site);
    assert_eq!(at(foot).apply(&mut world), Applied::Applied);
    assert_eq!(
        at(foot).apply(&mut world),
        Applied::Stacked,
        "the foot's again"
    );
    assert_eq!(
        at(arm).apply(&mut world),
        Applied::Applied,
        "another site, another instance"
    );
    assert_eq!(
        at(0).apply(&mut world),
        Applied::Applied,
        "unsited, apart from both"
    );
    assert_eq!(
        sited(&world, pell, "bruise"),
        [
            (Some("foot.left".to_owned()), Some(2.0)),
            (Some("arm.left".to_owned()), Some(1.0)),
            (None, Some(1.0)),
        ]
    );
    // A site the plan lacks lands unsited, on the unsited instance.
    assert_eq!(at(9).apply(&mut world), Applied::Stacked);
    assert_eq!(sited(&world, pell, "bruise")[2], (None, Some(2.0)));
    // An end at a site takes the instance sited there alone.
    assert!(end_effect_at(&mut world, pell, &bruise, arm, 0));
    assert_eq!(
        sited(&world, pell, "bruise"),
        [(Some("foot.left".to_owned()), Some(2.0)), (None, Some(2.0))]
    );
    // A holder without a body takes a sited request unsited: one instance.
    let golem = world.spawn_with((Health::new(10.0),));
    assert_eq!(
        EffectRequest::new(golem, bruise.clone())
            .at_site_index(foot)
            .apply(&mut world),
        Applied::Applied
    );
    assert_eq!(
        EffectRequest::new(golem, bruise.clone()).apply(&mut world),
        Applied::Stacked
    );
    assert_eq!(sited(&world, golem, "bruise"), [(None, Some(2.0))]);
}

#[test]
fn a_sited_line_reaches_its_site_and_siteless_reads_and_never_another_site() {
    let (mut world, _) = rig();
    let numb = effect(
        &mut world,
        "numb",
        json!({ "modifiers": [
            { "stat": "grip", "modifier": { "add": -0.5 } },
            { "stat": "status_rate", "modifier": { "mul": 3 }, "with": { "all": ["status.bruise"] } }
        ] }),
    );
    let pell = body_holder(&mut world, Stats::new().with("grip", 1.0));
    let arm = site_index(&world, pell, "arm.left");
    EffectRequest::new(pell, numb)
        .at_site_index(arm)
        .apply(&mut world);
    let serial = world
        .get::<Effects>(pell)
        .unwrap()
        .instances()
        .next()
        .unwrap()
        .serial();
    let stats = world.get::<Stats>(pell).unwrap();
    let sources: Vec<String> = stats
        .lines_on("grip")
        .chain(stats.lines_on("status_rate"))
        .map(|line| line.source().to_owned())
        .collect();
    assert_eq!(
        sources,
        [
            format!("effect#{serial}@arm.left"),
            format!("effect#{serial}@arm.left")
        ],
        "a sited instance's lines sit under its site"
    );
    let grip = |read: Read<'_>| {
        stats
            .sums("grip", &read)
            .value(f32::NEG_INFINITY, f32::INFINITY)
    };
    assert_eq!(
        grip(Read::new(&[]).at_site("arm.left")),
        0.5,
        "its own site"
    );
    assert_eq!(
        grip(Read::new(&[])),
        0.5,
        "a read with no site takes every site's"
    );
    assert_eq!(
        grip(Read::new(&[]).at_site("foot.left")),
        1.0,
        "never another site"
    );
    assert_eq!(stats.get("grip"), Some(0.5));
    // A holder-side factor read for a status at a site: the scoped line
    // reaches the arm and a read with no site, never the foot.
    let rate = |at: FactorAt<'_>| {
        holder_factor_at(&world, pell, StatId::STATUS_RATE, Some("bruise"), &[], at)
    };
    assert_eq!(rate(FactorAt::Site("arm.left")), Some(3.0));
    assert_eq!(rate(FactorAt::Holder), Some(3.0));
    assert_eq!(rate(FactorAt::Site("foot.left")), Some(1.0));
    assert_eq!(rate(FactorAt::Instance(serial)), Some(3.0));
    // The end takes its sited lines off.
    assert!(end_effect_at(
        &mut world,
        pell,
        &DataRef::by_id("numb"),
        0,
        0
    ));
    let stats = world.get::<Stats>(pell).unwrap();
    assert_eq!(stats.get("grip"), Some(1.0));
    assert_eq!(stats.lines_on("status_rate").count(), 0);
}

/// A blow of 12 `cut` from `hitter` on `target`, as an overlap lands it.
fn blow(world: &mut World, hitter: Entity, target: Entity) {
    let tags = Tags::new(["cut"]);
    strike(
        world,
        &Blow {
            hitter,
            target,
            hitter_at: Vec2::ZERO,
            target_at: Vec2::ZERO,
            relative: Vec2::ZERO,
            damage: 12.0,
            tags: &tags,
            typed: None,
            knockback: 0.0,
        },
    );
}

/// The damaged parts the queue holds, each its entity and site.
fn part_sites(world: &World) -> Vec<(Entity, u8)> {
    world
        .resource::<EventQueue<DamagedPart>>()
        .iter()
        .map(|part| (part.entity, part.site))
        .collect()
}

#[test]
fn a_hit_lands_at_its_hitters_site_or_one_drawn_by_cover() {
    let (mut world, _) = rig();
    let pell = body_holder(&mut world, Stats::new());
    let glass = world.spawn_with((HitSite::new("foot.left"),));
    blow(&mut world, glass, pell);
    Resolver::default().run(&mut world);
    assert_eq!(part_sites(&world), [(pell, 2)], "the hitter's site");
    // No site of its own: one the plan's covers draw from the kit's stream,
    // after the hit's own draws.
    world.flush_events();
    world.flush_events();
    let stick = world.spawn();
    let mut rng = world.get_resource::<KitRng>().cloned().unwrap_or_default();
    let plan = plan_of_value(humanoid());
    let mut expected = Vec::new();
    for _ in 0..8 {
        blow(&mut world, stick, pell);
        expected.push((pell, plan.drawn(f64::from(rng.unit()))));
    }
    Resolver::default().run(&mut world);
    let drawn = part_sites(&world);
    assert_eq!(drawn, expected);
    assert!(drawn.iter().all(|&(_, site)| site != 0));
    // A site the target's plan lacks draws one too; a target without a
    // body takes the hit unsited, drawing nothing.
    world.flush_events();
    world.flush_events();
    let tail = world.spawn_with((HitSite::new("tail"),));
    let golem = world.spawn_with((Health::new(100.0),));
    let draws = world.resource::<KitRng>().draws();
    blow(&mut world, glass, golem);
    Resolver::default().run(&mut world);
    assert_eq!(part_sites(&world), [(golem, 0)]);
    assert_eq!(world.resource::<KitRng>().draws(), draws);
    world.flush_events();
    world.flush_events();
    blow(&mut world, tail, pell);
    Resolver::default().run(&mut world);
    assert_eq!(world.resource::<KitRng>().draws(), draws + 1);
    // A plan whose whole cover is one site always draws it.
    let (mut world, _) =
        rig_with(json!({ "sites": { "head": { "cover": 0 }, "torso": { "cover": 2 } } }));
    let target = body_holder(&mut world, Stats::new());
    let stick = world.spawn();
    for _ in 0..4 {
        blow(&mut world, stick, target);
    }
    Resolver::default().run(&mut world);
    assert_eq!(part_sites(&world), [(target, 2); 4]);
}

/// The last hit's record and the last part's event, after `request` has
/// resolved.
fn resolved(world: &mut World, request: DamageRequest) -> (HitRecord, DamagedPart) {
    request.apply(world);
    (
        world.resource::<KitExplain>().last_hit().unwrap(),
        *world
            .resource::<EventQueue<DamagedPart>>()
            .iter()
            .last()
            .unwrap(),
    )
}

#[test]
fn a_struck_part_names_its_site_given_or_drawn() {
    let (mut world, _) = rig();
    let pell = body_holder(&mut world, Stats::new());
    let golem = world.spawn_with((Health::new(100.0),));
    let glass = world.spawn_with((HitSite::new("foot.left"),));
    let stick = world.spawn();
    let names = |world: &World| -> Vec<Option<String>> {
        world
            .resource::<EventQueue<DamagedPart>>()
            .iter()
            .map(|part| part.site(world).map(str::to_owned))
            .collect()
    };
    blow(&mut world, glass, pell);
    Resolver::default().run(&mut world);
    assert_eq!(
        names(&world),
        [Some("foot.left".to_owned())],
        "the hitter's"
    );
    let given = *world
        .resource::<EventQueue<DamagedPart>>()
        .iter()
        .next()
        .unwrap();
    // With none given, the one its plan's covers draw.
    world.flush_events();
    world.flush_events();
    let mut rng = world.get_resource::<KitRng>().cloned().unwrap_or_default();
    let plan = plan_of_value(humanoid());
    let mut expected = Vec::new();
    for _ in 0..8 {
        blow(&mut world, stick, pell);
        let at = plan.drawn(f64::from(rng.unit()));
        expected.push(Some(plan.site(at).unwrap().name.clone()));
    }
    Resolver::default().run(&mut world);
    assert_eq!(names(&world), expected);
    // On a target with no body, or one gone, none.
    world.flush_events();
    world.flush_events();
    blow(&mut world, glass, golem);
    Resolver::default().run(&mut world);
    assert_eq!(names(&world), [None]);
    world.despawn(pell);
    assert_eq!(given.site(&world), None);
}

#[test]
fn a_hits_record_names_the_site_its_parts_carry() {
    let (mut world, _) = rig();
    world.insert_resource(KitExplain::new());
    let pell = body_holder(&mut world, Stats::new());
    let stick = world.spawn();
    let hit = |target: Entity| DamageRequest::new(target, 5.0).with_source(stick);
    let mut seen = std::collections::BTreeSet::new();
    for site in [2, 0, 0, 0, 0, 0, 0, 0, 0] {
        let (record, part) = resolved(&mut world, hit(pell).at_site_index(site));
        let name = record.site.clone().expect("a hit on a body has a site");
        assert_eq!(part.site(&world), Some(name.as_str()));
        if site == 2 {
            assert_eq!(name, "foot.left", "its request's");
        }
        assert!(
            record
                .to_string()
                .starts_with(&format!("hit on {pell} at {name} from {stick}: 5.00")),
            "{record}"
        );
        seen.insert(name);
    }
    assert!(seen.len() > 2, "drawn among the plan's sites: {seen:?}");
    // A record is read long after its hit: it keeps the name when its plan
    // gains a site sorting before the one struck.
    let (record, _) = resolved(&mut world, hit(pell).at_site_index(2));
    let mut wider = humanoid();
    wider["sites"]["antenna"] = json!({ "cover": 0.1 });
    world
        .resource_mut::<DataRegistry>()
        .insert("humanoid", plan_of_value(wider));
    assert_eq!(
        world.resource::<KitExplain>().last_hit(),
        Some(record.clone())
    );
    assert_eq!(record.site.as_deref(), Some("foot.left"));
    // A hit on no body reads as it did.
    let golem = world.spawn_with((Health::new(100.0),));
    let (record, _) = resolved(&mut world, hit(golem));
    assert_eq!(record.site, None);
    assert!(
        record
            .to_string()
            .starts_with(&format!("hit on {golem} from {stick}: 5.00")),
        "{record}"
    );
}

#[test]
fn a_hit_on_no_body_periodic_or_all_immune_names_no_site_of_its_own() {
    let (mut world, _) = rig();
    world.insert_resource(KitExplain::new());
    let pell = body_holder(&mut world, Stats::new());
    let golem = world.spawn_with((Health::new(100.0),));
    let warded = body_holder(&mut world, Stats::new());
    world.insert(warded, Resist::new().with_factor("cut", 0.0));
    let cut = |target: Entity| DamageRequest::new(target, 5.0).with_tags(Tags::new(["cut"]));
    // No body: none, whatever its request gave.
    for site in [0, 2] {
        let (record, part) = resolved(&mut world, cut(golem).at_site_index(site));
        assert_eq!((record.site.as_deref(), part.site(&world)), (None, None));
    }
    // Periodic: its request's, an effect's at its own site, or none.
    for (site, name) in [(0, None), (2, Some("foot.left"))] {
        let (record, part) = resolved(
            &mut world,
            cut(pell).with_periodic(true).at_site_index(site),
        );
        assert!(record.periodic);
        assert_eq!((record.site.as_deref(), part.site(&world)), (name, name));
    }
    // Every part immune: the record alone, no part and no draw.
    let sent = world.resource::<EventQueue<DamagedPart>>().iter().count();
    let draws = world.get_resource::<KitRng>().map_or(0, KitRng::draws);
    for (site, name) in [(0, None), (2, Some("foot.left"))] {
        let (record, _) = resolved(&mut world, cut(warded).at_site_index(site));
        assert_eq!((record.target, record.amount), (warded, 0.0));
        assert_eq!(record.site.as_deref(), name);
    }
    assert_eq!(
        world.resource::<EventQueue<DamagedPart>>().iter().count(),
        sent
    );
    assert_eq!(
        world.get_resource::<KitRng>().map_or(0, KitRng::draws),
        draws
    );
}

#[test]
fn naming_the_site_moves_no_draw() {
    // A hit whose crit is drawn, on a body or not, its record kept or not,
    // in a World with the parts' queue or none: the stream after it.
    let after = |body: bool, explained: bool, queue: bool| {
        let mut world = if queue {
            rig().0
        } else {
            let mut world = World::new();
            let mut data = DataRegistry::new();
            data.register::<BodyPlan>(BODY_PLANS);
            data.insert("humanoid", plan_of_value(humanoid()));
            world.insert_resource(data);
            world
        };
        world.insert_resource(KitRng::seeded(7));
        if explained {
            world.insert_resource(KitExplain::new());
        }
        let brand = world.spawn_with((Stats::new().with(Stats::CRIT_CHANCE, 0.5),));
        let target = world.spawn_with((Health::new(100.0),));
        if body {
            world.insert(target, Body::new("humanoid"));
        }
        DamageRequest::new(target, 5.0)
            .with_source(brand)
            .apply(&mut world);
        assert_eq!(world.has_event::<DamagedPart>(), queue);
        world.resource::<KitRng>().clone()
    };
    for (body, queue) in [(true, true), (false, true), (true, false)] {
        assert_eq!(
            after(body, true, queue),
            after(body, false, queue),
            "body {body}, queue {queue}: the record draws nothing"
        );
    }
    let bare = after(false, true, true);
    assert_eq!(bare.draws(), 1, "the crit's own");
    assert_eq!(after(true, true, true).draws(), 2, "and the site's, last");
    assert_eq!(after(true, true, false), bare, "no queue, no site drawn");
}

#[test]
fn chemistry_builds_at_the_entrys_site_and_keeps_sites_apart() {
    let (mut world, mut schedule) = rig();
    effect(
        &mut world,
        "bruise",
        json!({
            "intensity": { "max": 10, "decay": 0 },
            "on_end": [{ "build": { "status": "scab", "amount": 1 } }]
        }),
    );
    effect(
        &mut world,
        "scab",
        json!({ "intensity": { "max": 10, "decay": 0 } }),
    );
    let rule: Interaction = serde_json::from_value(json!({
        "stimulus": "cut",
        "on": { "all": ["body.flesh"] },
        "outputs": [{ "build": { "status": "bruise", "scale": 0.1 } }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("cut_flesh", rule);
    let pell = body_holder(&mut world, Stats::new());
    let (foot, arm) = (
        site_index(&world, pell, "foot.left"),
        site_index(&world, pell, "arm.left"),
    );
    // Two hits at the foot merge into its entry; the arm's is its own.
    for (site, amount) in [(foot, 4.0), (arm, 5.0), (foot, 6.0)] {
        DamageRequest::from_parts(
            pell,
            [DamagePart::new(amount).with_tags(Tags::new(["cut"]))],
        )
        .at_site_index(site)
        .queue(&mut world);
    }
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<Chemistry>().ran(), 2, "one entry a site");
    assert_eq!(
        sited(&world, pell, "bruise"),
        [
            (Some("foot.left".to_owned()), Some(1.0)),
            (Some("arm.left".to_owned()), Some(0.5)),
        ]
    );
    // A sited status's own list runs at its site.
    let bruise = DataRef::by_id("bruise");
    assert!(end_effect_at(&mut world, pell, &bruise, arm, 0));
    step(&mut world, &mut schedule);
    assert_eq!(
        sited(&world, pell, "scab"),
        [(Some("arm.left".to_owned()), Some(1.0))]
    );
    // An unsited hit on a body draws its site; one on a cell or an entity
    // without a body keeps today's single entry.
    let mut chemistry = world.remove_resource::<Chemistry>().unwrap();
    let settings = Settings::default();
    let stimulus = Stimulus {
        amount: 1.0,
        status_effect: 1.0,
        dot_base: 1.0,
        depth: 0,
        credit: None,
    };
    let other = Entity::PLACEHOLDER;
    let before = chemistry.pending();
    for site in [0, 0, 3, 3, 4] {
        chemistry.stimulate_at(&settings, Receiver::Entity(other), site, "cut", stimulus, 9);
    }
    assert_eq!(chemistry.pending(), before + 3, "unsited, at 3 and at 4");
    let mut sites: Vec<u8> = chemistry
        .slotted()
        .into_iter()
        .map(|(_, entry): (usize, Entry)| entry)
        .filter(|entry| entry.receiver == Receiver::Entity(other))
        .map(|entry| entry.site)
        .collect();
    sites.sort_unstable();
    assert_eq!(sites, [0, 3, 4]);
    world.insert_resource(chemistry);
}

#[test]
fn impairment_lowers_its_sites_capacities() {
    let (mut world, mut schedule) = rig();
    let list: StatBoundsList = serde_json::from_value(json!({
        "moving": { "min": 0, "max": 1, "from": { "capacity": "moving" } },
        "manipulation": { "min": 0, "max": 1, "from": { "capacity": "manipulation" } }
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("capacities", list);
    let laceration = effect(
        &mut world,
        "laceration",
        json!({
            "intensity": { "max": 1, "rate": -0.04 },
            "impair": 0.5,
            "scale": { "curve": "identity", "into": ["modifiers"] }
        }),
    );
    let crush = effect(
        &mut world,
        "crush",
        json!({ "intensity": { "max": 1, "rate": 0 }, "impair": 1 }),
    );
    let stats = || Stats::new().with("moving", 1.0).with("manipulation", 1.0);
    let pell = world.spawn_with((
        Health::new(1000.0),
        stats(),
        SimState::new(),
        Body::new("humanoid"),
    ));
    let golem = world.spawn_with((Health::new(1000.0), stats(), SimState::new()));
    step(&mut world, &mut schedule);
    let capacities = |world: &World, entity: Entity| {
        let stats = world.get::<Stats>(entity).unwrap();
        let near = |stat: &str| (f64::from(stats.base(stat).unwrap()) * 1e6).round() / 1e6;
        (near("moving"), near("manipulation"))
    };
    assert_eq!(capacities(&world, pell), (1.0, 1.0), "unimpaired");
    let site = |world: &World, name: &str| site_index(world, pell, name);
    let (foot, leg) = (site(&world, "foot.left"), site(&world, "leg.left"));
    EffectRequest::new(pell, laceration.clone())
        .with_amount(0.6)
        .at_site_index(foot)
        .apply(&mut world);
    step(&mut world, &mut schedule);
    // 0.5 × its factor 0.6 at the foot: 1 − 0.25 × 0.3.
    assert_eq!(capacities(&world, pell), (0.925, 1.0));
    // Read now, a step of healing on: the mirror holds the event's.
    let now = capacity(&world, pell, "moving", |serial| {
        impairment(&world, pell, serial)
    });
    assert!(now > 0.925 && now - 0.925 < 1e-4, "{now}");
    // A second impairment at the foot passes its whole: its share alone.
    EffectRequest::new(pell, crush.clone())
        .at_site_index(foot)
        .apply(&mut world);
    step(&mut world, &mut schedule);
    assert_eq!(capacities(&world, pell), (0.75, 1.0));
    // Another site takes its own share.
    EffectRequest::new(pell, crush.clone())
        .at_site_index(leg)
        .apply(&mut world);
    step(&mut world, &mut schedule);
    assert_eq!(capacities(&world, pell), (0.5, 1.0));
    // An unsited impairment, and a holder without a body, impair nothing.
    EffectRequest::new(golem, crush).apply(&mut world);
    step(&mut world, &mut schedule);
    assert_eq!(capacities(&world, golem), (1.0, 1.0));
}

/// [`rig_with`] with `plan`, its holder `pell` named for saves.
fn saved_rig(plan: Value) -> (World, Schedule, Entity) {
    let (mut world, schedule) = rig_with(plan);
    effect(
        &mut world,
        "bruise",
        json!({ "intensity": { "max": 10, "decay": 0 } }),
    );
    let rule: Interaction = serde_json::from_value(json!({
        "stimulus": "cut",
        "on": { "all": ["body.flesh"] },
        "outputs": [{ "build": { "status": "bruise", "amount": 1 } }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("cut_flesh", rule);
    let pell = body_holder(&mut world, Stats::new());
    tungsten_core::save::name(&mut world, pell, None, "pell").unwrap();
    (world, schedule, pell)
}

#[test]
fn a_saved_site_keeps_its_name_when_the_plan_gains_a_site_before_it() {
    let (mut world, _, pell) = saved_rig(humanoid());
    let foot = site_index(&world, pell, "foot.left");
    // A capture without sites writes today's bytes: no `site` anywhere.
    let bruise = DataRef::by_id("bruise");
    EffectRequest::new(pell, bruise.clone()).queue(&mut world);
    let plain = serde_json::to_string(&capture_world(&world).unwrap()).unwrap();
    assert!(!plain.contains("\"site\""), "{plain}");
    // A queued damage request, a chemistry entry and an effect request at
    // the foot, each saved by the site's name.
    DamageRequest::from_parts(pell, [DamagePart::new(3.0).with_tags(Tags::new(["cut"]))])
        .at_site_index(foot)
        .queue(&mut world);
    let settings = Settings::default();
    let stimulus = Stimulus {
        amount: 2.0,
        status_effect: 1.0,
        dot_base: 2.0,
        depth: 0,
        credit: None,
    };
    world.resource_mut::<Chemistry>().stimulate_at(
        &settings,
        Receiver::Entity(pell),
        foot,
        "cut",
        stimulus,
        0,
    );
    EffectRequest::new(pell, bruise.clone())
        .at_site_index(foot)
        .with_amount(5.0)
        .queue(&mut world);
    let saved = capture_world(&world).unwrap();
    let text = serde_json::to_string(&saved).unwrap();
    assert_eq!(text.matches("\"site\":\"foot.left\"").count(), 3, "{text}");
    // The plan of the day gains `ankle.left`, which sorts before every
    // site, so the foot is 3 now: each loads at the foot.
    let mut grown = humanoid();
    grown["sites"]["ankle.left"] = json!({ "cover": 0.02 });
    let (mut loaded, mut schedule, pell) = saved_rig(grown);
    assert_eq!(site_index(&loaded, pell, "foot.left"), 3);
    restore_world(&mut loaded, &saved, &(Restored,)).unwrap();
    step(&mut loaded, &mut schedule);
    // The damage request's hit and the entry reach chemistry at the foot,
    // a build each, with the effect request's own 5.
    assert_eq!(
        sited(&loaded, pell, "bruise"),
        [(None, Some(1.0)), (Some("foot.left".to_owned()), Some(6.0))]
    );
    // A plan that lacks the site loads each unsited: the effect request and
    // the entry beside the queued unsited request, and the hit at a site
    // its covers draw.
    let mut shrunk = humanoid();
    shrunk["sites"].as_object_mut().unwrap().remove("foot.left");
    let (mut lacking, mut schedule, pell) = saved_rig(shrunk);
    restore_world(&mut lacking, &saved, &(Restored,)).unwrap();
    step(&mut lacking, &mut schedule);
    let bruises = sited(&lacking, pell, "bruise");
    assert_eq!(bruises[0], (None, Some(7.0)), "{bruises:?}");
    assert!(
        bruises[1..].iter().all(|(site, x)| site.is_some()
            && site.as_deref() != Some("foot.left")
            && *x == Some(1.0)),
        "{bruises:?}"
    );
}

#[test]
fn the_site_rides_in_padding() {
    assert_eq!(std::mem::size_of::<DamagedPart>(), 56);
    assert_eq!(std::mem::size_of::<Entry>(), 104);
    assert_eq!(std::mem::size_of::<EffectRequest>(), 96);
    assert_eq!(std::mem::size_of::<DamageRequest>(), 152);
    assert_eq!(
        std::mem::size_of::<crate::damage::effects::EffectInstance>(),
        168
    );
    // The queue's index keeps its 16-byte buckets: the site sits in the
    // stimulus word's top byte.
    assert_eq!(std::mem::size_of::<((Entity, u32), u32)>(), 16);
    assert_eq!(keyed(7, 0), 7);
    assert_eq!(keyed(7, 2), 7 | 2 << 24);
    // The `effect` action's amount fits beside its target.
    assert_eq!(std::mem::size_of::<crate::react::cues::CueAction>(), 56);
}
