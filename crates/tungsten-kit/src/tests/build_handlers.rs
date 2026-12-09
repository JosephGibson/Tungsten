use glam::Vec2;
use serde_json::{Value, json};
use tungsten_core::physics::{Position, PrevPosition};
use tungsten_core::save::{capture_world, name, restore_world};
use tungsten_core::{
    CommandBuffer, DataRef, PrefabData, PrefabRegistry, Schedule, Stage, Tag, Time, Transform,
};

use super::*;
use crate::build::{BuildPlugins, Support};
use crate::damage::kinds::DamageTypes;
use crate::foundation::stats::Stats;
use crate::foundation::tags::{Tags, TagsPlugin};
use crate::intent::ability::{AbilityTarget, Payload, Used, use_ability};
use crate::intent::action_input::Intent;
use crate::intent::sheet::Skill;
use crate::intent::volley::Volley;
use crate::intent::weapon::Weapon;
use crate::items::base::ItemBase;
use crate::items::inventory::{ItemPlace, give_item, inventory, move_item};
use crate::overlap::hit::{HitShape, Hurtbox, Struck};
use crate::{Health, KitPlugins};

/// A step of 1/60 s: a dart covers 10 px.
const DT: f32 = 1.0 / 60.0;

/// The tags the rig declares.
const TAGS: [&str; 6] = [
    "team.enemy",
    "damage.fire",
    "item",
    "item.ring",
    "skill.projectile",
    "skill.melee",
];

/// What the test handlers recorded, in call order.
#[derive(Debug, Default)]
pub(crate) struct Calls(pub(crate) Vec<HandlerCall>);

/// A handler that records its call.
pub(crate) fn record(world: &mut World, call: &HandlerCall) {
    if !world.has_resource::<Calls>() {
        world.insert_resource(Calls::default());
    }
    world.resource_mut::<Calls>().0.push(call.clone());
}

/// The calls recorded so far.
pub(crate) fn calls(world: &World) -> Vec<HandlerCall> {
    world
        .get_resource::<Calls>()
        .map(|calls| calls.0.clone())
        .unwrap_or_default()
}

/// Each recorded call's hook and source.
pub(crate) fn hooks(world: &World) -> Vec<(Hook, String)> {
    calls(world)
        .into_iter()
        .map(|call| (call.hook, call.source))
        .collect()
}

/// An item's handler source.
pub(crate) fn item(uid: u32) -> String {
    format!("item:{uid}")
}

/// A World and its schedule: the kit's and the build's sets, the tags,
/// `damage.fire`, the prefab `dart` (a hitbox of radius 2 striking
/// `team.enemy`, a projectile), the base `iron_band` (a ring) and a unique
/// of it for each hook: `vow` on `on_equip`, `bell` on `on_use`, `edge`
/// and `edge_two` on `on_hit`, `reaper` on `on_kill` and `wake` on
/// `on_chain`, each handler's parameter `unique` its own ID. When
/// `registered`, those five names record their calls on their hooks.
pub(crate) fn rig(registered: bool) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut prefabs = PrefabRegistry::new();
    let dart: PrefabData = serde_json::from_value(json!({ "tag": "dart", "components": {
        "linear_motion": { "velocity": [0, 0] },
        "hitbox": { "shape": { "circle": 2 }, "damage": 1, "filter": { "all": ["team.enemy"] } },
        "projectile": { "pierce": 0, "range": 2000 }
    } }))
    .unwrap();
    prefabs.insert("dart".to_owned(), dart);
    world.insert_resource(prefabs);
    if registered {
        for (name, hook) in [
            ("on_equip", Hook::Equip),
            ("on_use", Hook::Use),
            ("on_hit", Hook::Hit),
            ("on_kill", Hook::Kill),
            ("on_chain", Hook::Chain),
        ] {
            add_handler(&mut world, name, hook, record);
        }
    }
    let mut schedule = Schedule::new();
    KitPlugins::set()
        .without::<TagsPlugin>()
        .with(TagsPlugin::new().with_tags(TAGS))
        .build(&mut schedule, &mut world);
    BuildPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: DamageTypes = serde_json::from_value(json!({ "damage.fire": {} })).unwrap();
    let band: ItemBase = serde_json::from_value(
        json!({ "name": "Iron Band", "icon": "band", "tags": ["item", "item.ring"], "slot": "ring" }),
    )
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("types", types);
    data.insert("iron_band", band);
    for (id, handler) in [
        ("vow", "on_equip"),
        ("bell", "on_use"),
        ("edge", "on_hit"),
        ("edge_two", "on_hit"),
        ("reaper", "on_kill"),
        ("wake", "on_chain"),
    ] {
        let unique: Unique = serde_json::from_value(json!({
            "base": "iron_band", "name": id, "level": 1, "weight": 1,
            "handler": { "name": handler, "unique": id }
        }))
        .unwrap();
        data.insert(id, unique);
    }
    (world, schedule)
}

/// One fixed step, then the frame's flushes; its strikes as (round,
/// target).
pub(crate) fn step(world: &mut World, schedule: &mut Schedule) -> Vec<(Entity, Entity)> {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    world.resource_mut::<Time>().leave_fixed_steps();
    let struck = world
        .resource::<EventQueue<Struck>>()
        .iter_current()
        .map(|struck| (struck.entity, struck.target))
        .collect();
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
    struck
}

/// `count` steps; their strikes' targets, in order.
pub(crate) fn steps(world: &mut World, schedule: &mut Schedule, count: usize) -> Vec<Entity> {
    (0..count)
        .flat_map(|_| step(world, schedule))
        .map(|(_, target)| target)
        .collect()
}

/// A wearer at the origin aiming right, with stats, a bag of 8 cells and
/// the ring slots `a` to `f`, owning `ability` as `#0`.
pub(crate) fn shooter(world: &mut World, ability: Ability) -> Entity {
    let mut intent = Intent::default();
    intent.set_aim(Some(Vec2::X));
    let bag = ["a", "b", "c", "d", "e", "f"]
        .into_iter()
        .fold(Inventory::new(8), |bag, slot| bag.with_slot(slot, "ring"));
    world.spawn_with((
        Position(Vec2::ZERO),
        PrevPosition(Vec2::ZERO),
        Transform::from_position(Vec2::ZERO),
        intent,
        Stats::new(),
        Abilities::new().with(DataRef::inline(ability)),
        bag,
    ))
}

/// Gives `holder` a new `unique` and wears it in `slot`; its uid.
pub(crate) fn wear(world: &mut World, holder: Entity, unique: &str, slot: &str) -> u32 {
    give_item(
        world,
        holder,
        Item::new("iron_band").with_unique(unique, Vec::new()),
    )
    .unwrap();
    let cell = inventory(world, holder)
        .unwrap()
        .cells()
        .position(|cell| {
            cell.and_then(Item::unique)
                .is_some_and(|(id, _)| id == unique)
        })
        .unwrap();
    move_item(world, holder, ItemPlace::Cell(cell), ItemPlace::worn(slot)).unwrap();
    inventory(world, holder)
        .unwrap()
        .worn(slot)
        .map(Item::uid)
        .unwrap()
}

/// A skill along its user's aim, tagged `skill.projectile`, firing one
/// dart at 600 px/s that chains `chain` times, dealing fire 10.
pub(crate) fn darts(chain: u32) -> Ability {
    let volley = Volley::new("dart").with_speed(600.0).with_chain(chain);
    Ability::new()
        .with_target(AbilityTarget::Aim)
        .with_tags(["skill.projectile"])
        .with_payload(Payload::Volley(Box::new(volley)))
        .with_skill(Skill::new().with_damage("damage.fire", 10.0, 10.0))
}

/// A still foe at `at`: a hurtbox of radius 8, `team.enemy`, `health`.
pub(crate) fn foe(world: &mut World, at: Vec2, health: f32) -> Entity {
    world.spawn_with((
        Position(at),
        PrevPosition(at),
        Transform::from_position(at),
        Hurtbox::new(HitShape::circle(8.0)),
        Tags::new(["team.enemy"]),
        Health::new(health),
    ))
}

/// The parameters `{ "unique": id }`.
fn unique_param(id: &str) -> Map<String, Value> {
    json!({ "unique": id }).as_object().unwrap().clone()
}

#[test]
fn each_hook_calls_its_handlers_once_in_order() {
    let (mut world, mut schedule) = rig(true);
    let user = shooter(&mut world, darts(0));
    // Off the dart's path: only the hits the test sends land.
    let [one, two, three] =
        [50.0, 60.0, 70.0].map(|y| foe(&mut world, Vec2::new(300.0, y), 1000.0));
    // Worn out of slot order: `edge` in b before `edge_two` in a.
    let edge = wear(&mut world, user, "edge", "b");
    let edge_two = wear(&mut world, user, "edge_two", "a");
    let reaper = wear(&mut world, user, "reaper", "c");
    let bell = wear(&mut world, user, "bell", "d");
    let wake = wear(&mut world, user, "wake", "f");
    // One step's worth of each hook: an equip, a use, two hits by the
    // wearer (the first a kill), a periodic one and one with no source,
    // and a chained strike, read by the step's `HANDLERS`.
    let vow = wear(&mut world, user, "vow", "e");
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    let hit = |target: Entity, killed: bool, y: f32| {
        let mut hit = Damaged::new(target, 5.0, killed);
        hit.source = Some(user);
        hit.position = Some(Vec2::new(300.0, y));
        hit
    };
    let queue = world.resource_mut::<EventQueue<Damaged>>();
    queue.send(hit(one, true, 50.0));
    queue.send(hit(two, false, 60.0));
    queue.send(hit(two, true, 60.0).with_periodic(true));
    queue.send(Damaged::new(three, 5.0, true));
    queue_chain(&mut world, user, three, Vec2::new(300.0, 70.0));
    step(&mut world, &mut schedule);
    let at = |y: f32| Vec2::new(300.0, y);
    let got: Vec<(Hook, String, Option<Entity>, Vec2)> = calls(&world)
        .into_iter()
        .map(|call| (call.hook, call.source, call.other, call.at))
        .collect();
    assert_eq!(
        got,
        [
            (Hook::Equip, item(vow), None, Vec2::ZERO),
            (Hook::Use, item(bell), None, Vec2::ZERO),
            (Hook::Hit, item(edge_two), Some(one), at(50.0)),
            (Hook::Hit, item(edge), Some(one), at(50.0)),
            (Hook::Hit, item(edge_two), Some(two), at(60.0)),
            (Hook::Hit, item(edge), Some(two), at(60.0)),
            (Hook::Kill, item(reaper), Some(one), at(50.0)),
            (Hook::Chain, item(wake), Some(three), at(70.0)),
        ]
    );
    // Each carries its handler's name, its data's parameters and its
    // holder.
    for call in calls(&world) {
        let unique = call.params["unique"].as_str().unwrap().to_owned();
        assert_eq!(call.params, unique_param(&unique));
        assert_eq!(call.holder, user);
        let expect = match call.hook {
            Hook::Equip => "on_equip",
            Hook::Use => "on_use",
            Hook::Hit => "on_hit",
            Hook::Kill => "on_kill",
            Hook::Chain => "on_chain",
        };
        assert_eq!(call.name, expect);
    }
    // Once: a quiet step calls nothing more, and the queue is empty.
    step(&mut world, &mut schedule);
    assert_eq!(calls(&world).len(), 8);
    assert_eq!(world.resource::<Handlers>().queued(), 0);
}

#[test]
fn a_chain_handler_runs_at_each_chained_hit_only() {
    for chain in [1, 0] {
        let (mut world, mut schedule) = rig(true);
        let user = shooter(&mut world, darts(chain));
        let first = foe(&mut world, Vec2::new(60.0, 0.0), 1000.0);
        let next = foe(&mut world, Vec2::new(60.0, 100.0), 1000.0);
        let wake = wear(&mut world, user, "wake", "a");
        assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
        let struck = steps(&mut world, &mut schedule, 30);
        if chain == 0 {
            assert_eq!(struck, [first], "no chain: one strike");
            assert!(calls(&world).is_empty(), "an unchained strike calls none");
            continue;
        }
        // The first impact calls nothing; the chained strike calls it once,
        // with the second target and its place.
        assert_eq!(struck, [first, next]);
        let got = calls(&world);
        assert_eq!(got.len(), 1, "{got:?}");
        let call = &got[0];
        assert_eq!(
            (
                call.hook,
                call.holder,
                call.other,
                call.at,
                call.source.as_str()
            ),
            (
                Hook::Chain,
                user,
                Some(next),
                Vec2::new(60.0, 100.0),
                item(wake).as_str()
            )
        );
        assert_eq!(
            (call.name.as_str(), &call.params),
            ("on_chain", &unique_param("wake"))
        );
    }
}

/// What a restored entity takes, as a state's marker.
#[derive(Debug, Clone, Copy)]
struct Loaded;

#[test]
fn a_restore_calls_no_equip_handler() {
    let (mut world, mut schedule) = rig(true);
    let bag = Inventory::new(2).with_slot("a", "ring");
    let wearer = world.spawn_with((
        Position(Vec2::ZERO),
        Transform::from_position(Vec2::ZERO),
        Stats::new(),
        bag,
    ));
    name(&mut world, wearer, None, "wearer").unwrap();
    let vow = wear(&mut world, wearer, "vow", "a");
    step(&mut world, &mut schedule);
    assert_eq!(hooks(&world), [(Hook::Equip, item(vow))]);
    let saved = capture_world(&world).unwrap();
    let report = restore_world(&mut world, &saved, &(Loaded,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    // The rebuild wears it again quietly: nothing queued, nothing called.
    assert_eq!(world.resource::<Handlers>().queued(), 0);
    let restored = |world: &World| {
        world
            .query::<(Entity, &Inventory)>()
            .map(|(entity, _)| entity)
            .next()
            .unwrap()
    };
    assert_eq!(
        inventory(&world, restored(&world))
            .unwrap()
            .worn("a")
            .map(Item::uid),
        Some(vow)
    );
    step(&mut world, &mut schedule);
    assert_eq!(calls(&world).len(), 1);
    // Taken off and worn again: one call queued.
    let rewear = |world: &mut World| {
        let wearer = restored(world);
        move_item(world, wearer, ItemPlace::worn("a"), ItemPlace::Cell(0)).unwrap();
        move_item(world, wearer, ItemPlace::Cell(0), ItemPlace::worn("a")).unwrap();
    };
    rewear(&mut world);
    assert_eq!(world.resource::<Handlers>().queued(), 1);
    // A restore before `HANDLERS` runs drops it: its entities are gone.
    restore_world(&mut world, &saved, &(Loaded,)).unwrap();
    assert_eq!(world.resource::<Handlers>().queued(), 0);
    step(&mut world, &mut schedule);
    assert_eq!(calls(&world).len(), 1);
    // A wear after it calls again.
    rewear(&mut world);
    step(&mut world, &mut schedule);
    assert_eq!(
        hooks(&world),
        [(Hook::Equip, item(vow)), (Hook::Equip, item(vow))]
    );
}

#[test]
fn nothing_registered_reads_nothing() {
    let (mut world, mut schedule) = rig(false);
    let user = shooter(&mut world, darts(1));
    let first = foe(&mut world, Vec2::new(30.0, 0.0), 10.0);
    let next = foe(&mut world, Vec2::new(30.0, 100.0), 1000.0);
    // Every hook's event happens: an equip, a use, a hit that kills and a
    // chained strike; none queues, and no handler runs.
    for (unique, slot) in [
        ("vow", "a"),
        ("bell", "b"),
        ("edge", "c"),
        ("reaper", "d"),
        ("wake", "e"),
    ] {
        wear(&mut world, user, unique, slot);
    }
    assert!(!chains_queue(&world));
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    let mut struck = Vec::new();
    for _ in 0..30 {
        assert_eq!(world.resource::<Handlers>().queued(), 0);
        struck.extend(step(&mut world, &mut schedule));
    }
    let targets: Vec<Entity> = struck.iter().map(|&(_, target)| target).collect();
    assert_eq!(targets, [first, next]);
    assert!(
        world
            .get::<Health>(first)
            .is_none_or(|health| health.current() <= 0.0),
        "killed"
    );
    assert!(!world.has_resource::<Calls>(), "no handler ran");
}

#[test]
fn an_unregistered_handler_fails_the_load() {
    let (mut world, _) = rig(true);
    let band = |handler: Value| {
        serde_json::from_value::<Unique>(
            json!({ "base": "iron_band", "name": "Band", "level": 1, "weight": 1, "handler": handler }),
        )
        .unwrap()
    };
    let support =
        |handler: Value| serde_json::from_value::<Support>(json!({ "handler": handler })).unwrap();
    let check_unique =
        |world: &World, handler: Value| DataRef::inline(band(handler)).check(world, "unique");
    let check_support =
        |world: &World, handler: Value| DataRef::inline(support(handler)).check(world, "support");
    // A unique's on any hook, a support's on use.
    for name in ["on_equip", "on_use", "on_hit", "on_kill", "on_chain"] {
        assert_eq!(
            check_unique(&world, json!({ "name": name })),
            Ok(()),
            "{name}"
        );
    }
    assert_eq!(
        check_support(&world, json!({ "name": "on_use", "times": 2 })),
        Ok(())
    );
    // A name no handler holds, by its field.
    for missing in [
        check_unique(&world, json!({ "name": "burning_wake" })).unwrap_err(),
        check_support(&world, json!({ "name": "burning_wake" })).unwrap_err(),
    ] {
        assert_eq!(
            (missing.field.as_str(), missing.kind, missing.id.as_str()),
            (
                if missing.field.starts_with("unique") {
                    "unique.handler"
                } else {
                    "support.handler"
                },
                "handler",
                "burning_wake"
            )
        );
    }
    // A support's on another hook (Q6).
    for name in ["on_equip", "on_hit", "on_kill", "on_chain"] {
        let refused = check_support(&world, json!({ "name": name })).unwrap_err();
        assert_eq!(
            (refused.field.as_str(), refused.kind, refused.id.as_str()),
            ("support.handler", "handler on the `use` hook", name)
        );
    }
    // The form: a handler name in an object, its other fields its
    // parameters.
    let refused = |value: Value| {
        serde_json::from_value::<HandlerRef>(value)
            .unwrap_err()
            .to_string()
    };
    assert!(refused(json!({ "name": "Burning Wake" })).contains("is not a handler name"));
    assert!(refused(json!({ "seconds": 1 })).contains("missing field `name`"));
    assert!(refused(json!("burning_wake")).contains("invalid type"));
    let wake = HandlerRef::new("burning_wake")
        .with_param("seconds", 1)
        .with_param("radius", 32);
    let written = json!({ "name": "burning_wake", "seconds": 1, "radius": 32 });
    assert_eq!(serde_json::to_value(&wake).unwrap(), written);
    assert_eq!(serde_json::from_value::<HandlerRef>(written).unwrap(), wake);
    let named = std::panic::catch_unwind(|| HandlerRef::new("wake").with_param("name", "x"));
    assert!(named.is_err(), "`name` is the handler's own field");
    // Registering a name again replaces it, its hook with it.
    add_handler(&mut world, "on_hit", Hook::Use, record);
    assert_eq!(check_support(&world, json!({ "name": "on_hit" })), Ok(()));
}

#[test]
fn a_use_calls_once_with_the_links_it_used() {
    let (mut world, mut schedule) = rig(true);
    world.resource_mut::<DataRegistry>().insert(
        "tolling",
        Support::new().with_handler(HandlerRef::new("on_use").with_param("unique", "tolling")),
    );
    // A burst of three runs.
    let user = shooter(
        &mut world,
        darts(0).with_weapon(Weapon::new().with_burst(3, 0.05)),
    );
    world
        .get_mut::<Abilities>(user)
        .unwrap()
        .link("#0", "tolling");
    let bell = wear(&mut world, user, "bell", "a");
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    // Unlinked before `HANDLERS` runs: the use applied it, so it is called.
    assert!(
        world
            .get_mut::<Abilities>(user)
            .unwrap()
            .unlink("#0", "tolling")
    );
    // The darts alive at once: each run spawns one, and the first ends
    // before 30 steps.
    let mut most = 0;
    for _ in 0..30 {
        step(&mut world, &mut schedule);
        let darts = world
            .query::<&Tag>()
            .filter(|tag| tag.name == "dart")
            .count();
        most = most.max(darts);
    }
    assert_eq!(most, 3, "three runs");
    assert_eq!(
        hooks(&world),
        [
            (Hook::Use, item(bell)),
            (Hook::Use, "support:tolling".to_owned())
        ]
    );
    assert!(
        calls(&world)
            .iter()
            .all(|call| call.at == Vec2::ZERO && call.other.is_none())
    );
}
