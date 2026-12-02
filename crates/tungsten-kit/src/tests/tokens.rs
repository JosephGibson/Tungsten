use super::*;
use crate::ai::mind::rethink;
use crate::ai::mind::tests::{insert_behaviour, insert_mind, mind, object, rig, step, steps};
use crate::ai::pattern::PatternPlugin;
use crate::ai::smart::{Advert, SmartObject};
use crate::foundation::stats::Stats;
use crate::foundation::tags::Tags;
use crate::foundation::trace::{KitTrace, TraceKind};
use crate::intent::ability::{AbilitiesPlugin, AbilityUsed, Payload};
use crate::intent::action_input::ActionInput;
use crate::intent::aim::AimPlugin;
use crate::intent::weapon::Weapon;
use crate::motion::linear::{LinearMotion, LinearMotionPlugin};
use crate::motion::top_down::TopDownMover;
use crate::present::facing::Facing;
use serde_json::json;
use tungsten_core::physics::Position;
use tungsten_core::{DataRef, EventQueue, PrefabData, PrefabRegistry, SystemWorkers, Tag};

/// The ox's point in most tests.
const OX: Vec2 = Vec2::new(200.0, 200.0);

/// The minds rig with patterns, aims, abilities, linear motion and the
/// tokens; the `patterns` entries `idle` (standing), `menace` (a ring 40 to
/// 56 px about the object) and `lunge` (straight at it), the prefab `bolt`,
/// the ability `strike` (a bolt at 300 px/s), the `brawler` mind and the
/// `brawl` behaviour: one `attack` step of kind `melee`, reach 24, recover
/// 0.5 and hold 3.
fn arena() -> (World, Schedule) {
    let (mut world, mut schedule) = rig();
    PatternPlugin.build(&mut schedule, &mut world);
    AimPlugin.build(&mut schedule, &mut world);
    AbilitiesPlugin.build(&mut schedule, &mut world);
    LinearMotionPlugin.build(&mut schedule, &mut world);
    TokensPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    world.insert_resource(KitTrace::default());
    let mut prefabs = PrefabRegistry::new();
    let prefab: PrefabData = serde_json::from_value(json!({
        "tag": "bolt",
        "components": { "linear_motion": { "velocity": [100, 0] } }
    }))
    .unwrap();
    prefabs.insert("bolt".to_string(), prefab);
    world.insert_resource(prefabs);
    pattern(
        &mut world,
        "idle",
        json!({ "contributors": [{ "walls": {} }] }),
    );
    pattern(
        &mut world,
        "menace",
        json!({ "contributors": [
            { "keep_range": { "of": { "object": {} }, "near": 40, "far": 56 } }
        ] }),
    );
    pattern(
        &mut world,
        "lunge",
        json!({ "contributors": [{ "seek": { "of": { "object": {} } } }] }),
    );
    strike(&mut world, Ability::new().with_payload(bolt()));
    insert_mind(
        &mut world,
        "brawler",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
    brawl(&mut world, &json!({}));
    (world, schedule)
}

fn pattern(world: &mut World, id: &str, value: serde_json::Value) {
    let entry: PatternEntry = serde_json::from_value(value).unwrap();
    world.resource_mut::<DataRegistry>().insert(id, entry);
}

/// A bolt at 300 px/s along the use's direction.
fn bolt() -> Payload {
    Payload::Spawn {
        prefab: "bolt".to_string(),
        speed: 300.0,
        offset: 0.0,
    }
}

/// `ability` as the `abilities` entry `strike`.
fn strike(world: &mut World, ability: Ability) {
    world
        .resource_mut::<DataRegistry>()
        .insert("strike", ability);
}

/// The `brawl` behaviour, its `attack` step's defaults changed by `with`.
fn brawl(world: &mut World, with: &serde_json::Value) {
    let mut attack = json!({
        "ability": "strike", "kind": "melee", "reach": 24,
        "pressure": "menace", "close": "lunge", "recover": 0.5, "hold": 3
    });
    for (key, value) in with.as_object().unwrap() {
        attack[key] = value.clone();
    }
    insert_behaviour(world, "brawl", json!({ "steps": [{ "attack": attack }] }));
}

/// A bodiless brawler at `at`: 120 px/s on the `idle` entry, with an intent
/// and the `strike` ability.
fn brawler(world: &mut World, at: Vec2) -> Entity {
    brawler_at(world, at, 120.0)
}

/// A brawler at `at` that all but stands, at 0.01 px/s.
fn post(world: &mut World, at: Vec2) -> Entity {
    brawler_at(world, at, 0.01)
}

fn brawler_at(world: &mut World, at: Vec2, speed: f32) -> Entity {
    world.spawn_with((
        Position(at),
        TopDownMover::new(speed),
        Pattern::new("idle"),
        Intent::default(),
        Mind::new("brawler"),
        Abilities::new().with(DataRef::by_id("strike")),
    ))
}

/// A target at `at` offering `fight` (`brawl`, capacity 8), with `tokens`.
fn target(world: &mut World, at: Vec2, tokens: Option<AttackTokens>) -> Entity {
    let entity = object(
        world,
        at,
        vec![Advert::new("fight", "brawl").with_capacity(8)],
    );
    if let Some(tokens) = tokens {
        world.insert(entity, tokens);
    }
    entity
}

fn melee(count: u8) -> AttackTokens {
    AttackTokens::new().with_kind("melee", count)
}

/// The tokens `target` holds: each holder and whether it has struck.
fn held(world: &World, target: Entity) -> Vec<(Entity, bool)> {
    world
        .get::<AttackTokens>(target)
        .map(|tokens| {
            tokens
                .held()
                .map(|(attacker, _, struck)| (attacker, struck))
                .collect()
        })
        .unwrap_or_default()
}

fn entry(world: &World, entity: Entity) -> &str {
    world.get::<Pattern>(entity).unwrap().entry()
}

fn at(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

/// `entity`'s uses so far.
fn strikes(world: &World, entity: Entity) -> usize {
    world
        .resource::<EventQueue<AbilityUsed>>()
        .iter()
        .filter(|used| used.entity == entity)
        .count()
}

/// The bolts' velocities, in spawn order.
fn bolts(world: &World) -> Vec<Vec2> {
    let mut bolts: Vec<(Entity, Vec2)> = world
        .query::<(Entity, &Tag, &LinearMotion)>()
        .filter(|(_, tag, _)| tag.name == "bolt")
        .map(|(entity, _, motion)| (entity, motion.velocity()))
        .collect();
    bolts.sort_by_key(|(entity, _)| entity.id());
    bolts.into_iter().map(|(_, velocity)| velocity).collect()
}

fn close_to(a: Vec2, b: Vec2) -> bool {
    a.distance(b) < 1e-2
}

/// `entity`'s traced behaviour failures: step and why.
fn failures(world: &World, entity: Entity) -> Vec<(&'static str, &'static str)> {
    world
        .resource::<KitTrace>()
        .about(entity)
        .filter_map(|entry| match entry.kind {
            TraceKind::Skipped {
                event: "behaviour",
                action,
                why,
            } => Some((action, why)),
            _ => None,
        })
        .collect()
}

#[test]
fn kinds_bound_the_strikers() {
    let (mut world, mut schedule) = arena();
    // A steal no ring member can lose, so the tokens go round in order.
    let tokens = AttackTokens::new().with_kind("melee", 2).with_steal(1000.0);
    let ox = target(&mut world, OX, Some(tokens));
    let ring: Vec<Entity> = (0..5)
        .map(|i| {
            let angle = i as f32 * std::f32::consts::TAU / 5.0;
            brawler(&mut world, OX + Vec2::from_angle(angle) * 100.0)
        })
        .collect();
    let mut most = 0;
    for _ in 0..600 {
        step(&mut world, &mut schedule);
        let holding = held(&world, ox).len();
        let closing = ring
            .iter()
            .filter(|&&b| entry(&world, b) == "lunge")
            .count();
        assert!(holding <= 2, "{holding} tokens held");
        assert!(closing <= 2, "{closing} closing");
        most = most.max(holding);
    }
    assert_eq!(most, 2, "two at a time");
    for &brawler in &ring {
        assert!(strikes(&world, brawler) > 0, "{brawler:?} struck in 10 s");
    }
}

#[test]
fn no_pool_or_none_of_the_kind_sets_no_limit() {
    for tokens in [None, Some(AttackTokens::new().with_kind("ranged", 1))] {
        let (mut world, mut schedule) = arena();
        let ox = target(&mut world, OX, tokens.clone());
        let pack: Vec<Entity> = (0..4)
            .map(|i| brawler(&mut world, Vec2::new(100.0, 140.0 + 40.0 * i as f32)))
            .collect();
        step(&mut world, &mut schedule);
        assert!(
            pack.iter().all(|&b| entry(&world, b) == "lunge"),
            "{tokens:?}: every one closes"
        );
        assert!(held(&world, ox).is_empty(), "{tokens:?}: nothing held");
    }
}

#[test]
fn a_waiter_presses_on_pressure_and_takes_a_token_given_back() {
    let (mut world, mut schedule) = arena();
    let ox = target(&mut world, OX, Some(melee(1)));
    let first = brawler(&mut world, OX - Vec2::new(0.0, 60.0));
    let second = brawler(&mut world, OX + Vec2::new(0.0, 80.0));
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, ox), vec![(first, false)]);
    let mut waited = 0;
    while held(&world, ox).first().map(|(holder, _)| *holder) == Some(first) {
        assert_eq!(entry(&world, second), "menace", "it presses while it waits");
        step(&mut world, &mut schedule);
        waited += 1;
        assert!(waited < 240, "the first gives its token back");
    }
    assert!(strikes(&world, first) > 0);
    assert_eq!(
        held(&world, ox),
        vec![(second, false)],
        "taken the step it went back"
    );
    assert_eq!(entry(&world, second), "lunge");
}

#[test]
fn a_holder_closes_on_close() {
    let (mut world, mut schedule) = arena();
    let ox = target(&mut world, OX, Some(melee(1)));
    let lone = brawler(&mut world, OX - Vec2::new(0.0, 100.0));
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, ox), vec![(lone, false)]);
    assert_eq!(entry(&world, lone), "lunge");
    assert_eq!(strikes(&world, lone), 0, "out of reach");
    let from = at(&world, lone).distance(OX);
    steps(&mut world, &mut schedule, 20);
    assert!(at(&world, lone).distance(OX) < from - 20.0, "it closes");
}

#[test]
fn within_reach_it_faces_aims_and_uses() {
    let (mut world, mut schedule) = arena();
    target(&mut world, OX, Some(melee(1)));
    let lone = brawler(&mut world, OX - Vec2::new(10.0, 0.0));
    world.insert(lone, Facing::new());
    step(&mut world, &mut schedule);
    assert_eq!(strikes(&world, lone), 1);
    assert!(world.get::<Facing>(lone).unwrap().direction().x > 0.99);
    assert_eq!(world.get::<Intent>(lone).unwrap().aim(), Some(Vec2::X));
    assert_eq!(bolts(&world), vec![Vec2::new(300.0, 0.0)]);
}

#[test]
fn a_strike_lands_on_its_target_past_a_nearer_decoy() {
    let (mut world, mut schedule) = arena();
    target(&mut world, OX + Vec2::new(0.0, 20.0), Some(melee(1)));
    let lone = brawler(&mut world, OX);
    world.spawn_with((Position(OX + Vec2::new(8.0, 0.0)),));
    // Its intent left aimed at the decoy.
    world
        .get_mut::<Intent>(lone)
        .unwrap()
        .set_aim(Some(Vec2::X));
    step(&mut world, &mut schedule);
    assert_eq!(bolts(&world), vec![Vec2::new(0.0, 300.0)]);
}

#[test]
fn a_strike_lands_on_an_off_axis_target() {
    let (mut world, mut schedule) = arena();
    target(&mut world, OX + Vec2::new(12.0, 16.0), Some(melee(1)));
    brawler(&mut world, OX);
    step(&mut world, &mut schedule);
    let shot = bolts(&world);
    assert_eq!(shot.len(), 1);
    assert!(close_to(shot[0], Vec2::new(180.0, 240.0)), "{shot:?}");
}

#[test]
fn an_aim_on_its_object_strikes_once_it_resolves_to_the_target() {
    let (mut world, mut schedule) = arena();
    let ox = target(&mut world, OX + Vec2::new(12.0, 16.0), Some(melee(1)));
    let lone = brawler(&mut world, OX);
    world.insert(lone, Aim::at(Target::object()));
    world.spawn_with((Position(OX + Vec2::new(8.0, 0.0)),));
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, ox), vec![(lone, false)], "it holds a token");
    assert_eq!(
        strikes(&world, lone),
        0,
        "its aim resolves at the next step"
    );
    step(&mut world, &mut schedule);
    assert_eq!(world.get::<Aim>(lone).unwrap().target_entity(), Some(ox));
    assert_eq!(strikes(&world, lone), 1);
    let shot = bolts(&world);
    assert!(close_to(shot[0], Vec2::new(180.0, 240.0)), "{shot:?}");
    assert_eq!(
        world.get::<Intent>(lone).unwrap().aim(),
        None,
        "no intent aim written"
    );
}

#[test]
fn nearest_random_movement_and_away_abilities_are_refused_at_load() {
    let (mut world, _) = arena();
    let attack: Attack = serde_json::from_value(json!({
        "ability": "odd", "kind": "melee", "pressure": "menace", "close": "lunge"
    }))
    .unwrap();
    let hitbox = json!([{ "hitbox": 0.1 }]);
    for (form, refused) in [
        (json!({ "payload": hitbox }), false),
        (json!({ "target": { "aim": {} }, "payload": hitbox }), false),
        (
            json!({ "target": { "nearest": { "any": ["team.player"], "range": 100 } }, "payload": hitbox }),
            true,
        ),
        (
            json!({ "target": { "random": { "any": ["team.player"], "range": 100 } }, "payload": hitbox }),
            true,
        ),
        (json!({ "direction": "movement", "payload": hitbox }), true),
        (
            json!({ "target": { "nearest": { "any": ["team.player"], "range": 100 } }, "direction": "away", "payload": hitbox }),
            true,
        ),
    ] {
        let ability: Ability = serde_json::from_value(form.clone()).unwrap();
        world.resource_mut::<DataRegistry>().insert("odd", ability);
        let checked = check_attack(&world, "steps.0.attack", &attack);
        assert_eq!(checked.is_err(), refused, "{form}");
        if let Err(missing) = checked {
            assert_eq!(
                (missing.field.as_str(), missing.id.as_str()),
                ("steps.0.attack.ability", "odd")
            );
            assert!(
                missing.kind.contains("where its holder aims"),
                "{}",
                missing.kind
            );
        }
    }
}

#[test]
fn its_entries_and_ability_must_be_named() {
    let (world, _) = arena();
    let attack = |ability: &str, pressure: &str, close: &str| -> Attack {
        serde_json::from_value(json!({
            "ability": ability, "kind": "melee", "pressure": pressure, "close": close
        }))
        .unwrap()
    };
    assert!(check_attack(&world, "f", &attack("strike", "menace", "lunge")).is_ok());
    for (attack, field, kind, id) in [
        (
            attack("strike", "gone", "lunge"),
            "f.pressure",
            "patterns entry",
            "gone",
        ),
        (
            attack("strike", "menace", "gone"),
            "f.close",
            "patterns entry",
            "gone",
        ),
        (
            attack("gone", "menace", "lunge"),
            "f.ability",
            "abilities entry",
            "gone",
        ),
    ] {
        let missing = check_attack(&world, "f", &attack).unwrap_err();
        assert_eq!(
            (missing.field.as_str(), missing.kind, missing.id.as_str()),
            (field, kind, id)
        );
    }
}

#[test]
fn a_refused_use_keeps_its_token_for_hold_then_gives_it_back() {
    let (mut world, mut schedule) = arena();
    strike(
        &mut world,
        Ability::new().with_cost("mana", 1.0).with_payload(bolt()),
    );
    brawl(&mut world, &json!({ "hold": 1.0 }));
    let ox = target(&mut world, OX, Some(melee(1)));
    let broke = brawler(&mut world, OX - Vec2::new(0.0, 10.0));
    let paid = brawler(&mut world, OX + Vec2::new(0.0, 50.0));
    world.insert(paid, Stats::new().with("mana", 100.0));
    let mut holding = 0;
    loop {
        step(&mut world, &mut schedule);
        if held(&world, ox) != vec![(broke, false)] {
            break;
        }
        holding += 1;
        assert!(holding <= 120, "it gives its token back");
    }
    assert_eq!(holding, 60, "a second's hold at 60 steps a second");
    assert_eq!(strikes(&world, broke), 0, "no use");
    assert_eq!(held(&world, ox), vec![(paid, false)], "the other takes it");
    assert_eq!(entry(&world, broke), "menace", "it waits again");
}

#[test]
fn a_strike_keeps_its_token_for_recover() {
    let (mut world, mut schedule) = arena();
    let ox = target(&mut world, OX, Some(melee(1)));
    let lone = post(&mut world, OX - Vec2::new(10.0, 0.0));
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, ox), vec![(lone, true)], "struck at once");
    let mut struck = 0;
    while held(&world, ox) == vec![(lone, true)] {
        struck += 1;
        step(&mut world, &mut schedule);
        assert!(struck < 120, "it recovers");
    }
    assert_eq!(struck, 30, "0.5 s at 60 steps a second");
    assert!(held(&world, ox).is_empty(), "given back at its end");
    assert_eq!(entry(&world, lone), "idle");
}

/// The arena with `strike` a three-round burst, 0.25 s apart, on a 5 s
/// cooldown and `brawl` recovering in 0.1 s; an ox holding one token and a
/// post 20 px to its left.
fn burst() -> (World, Schedule, Entity, Entity) {
    let (mut world, mut schedule) = arena();
    strike(
        &mut world,
        Ability::new()
            .with_cooldown(5.0)
            .with_weapon(Weapon::new().with_burst(3, 0.25))
            .with_payload(bolt()),
    );
    brawl(&mut world, &json!({ "recover": 0.1 }));
    let ox = target(&mut world, OX, Some(melee(1)));
    let lone = post(&mut world, OX - Vec2::new(20.0, 0.0));
    let _ = &mut schedule;
    (world, schedule, ox, lone)
}

#[test]
fn a_burst_keeps_its_token_to_its_last_round_each_round_on_the_target() {
    let (mut world, mut schedule, ox, lone) = burst();
    let mut rounds: Vec<(Vec2, Vec2)> = Vec::new();
    for _ in 0..60 {
        let before = bolts(&world).len();
        step(&mut world, &mut schedule);
        let toward = (at(&world, ox) - at(&world, lone)).normalize();
        rounds.extend(bolts(&world)[before..].iter().map(|&shot| (shot, toward)));
        if (1..3).contains(&rounds.len()) {
            assert_eq!(
                held(&world, ox),
                vec![(lone, true)],
                "held through the burst"
            );
        }
        if rounds.len() == 3 {
            break;
        }
        // The ox slides down a pixel a step.
        world.get_mut::<Position>(ox).unwrap().0.y += 1.0;
    }
    assert_eq!(rounds.len(), 3);
    for (shot, toward) in &rounds {
        assert!(
            shot.normalize().dot(*toward) > 0.995,
            "{shot} along {toward}"
        );
    }
    let (first, last) = (rounds[0].0.normalize(), rounds[2].0.normalize());
    assert!(
        first.dot(last) < 0.9,
        "the rounds follow it: {first} then {last}"
    );
    // Given back once the last round has run: at its step, or the next
    // where `behave` runs before `ability_tick`, as here.
    if !held(&world, ox).is_empty() {
        step(&mut world, &mut schedule);
    }
    assert!(
        held(&world, ox).is_empty(),
        "given back after the last round"
    );
}

#[test]
fn an_end_mid_burst_drops_the_rounds_left() {
    let (mut world, mut schedule, ox, lone) = burst();
    while bolts(&world).is_empty() {
        step(&mut world, &mut schedule);
    }
    steps(&mut world, &mut schedule, 5);
    world.remove_component::<SmartObject>(ox);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, lone).behaviour(), None, "its object lost");
    steps(&mut world, &mut schedule, 40);
    assert_eq!(bolts(&world).len(), 1, "no later round");
    assert!(held(&world, ox).is_empty());
    assert_eq!(entry(&world, lone), "idle");
}

#[test]
fn a_restore_mid_attack_holds_no_token_and_fires_no_later_round() {
    use tungsten_core::save::{self, capture_world, restore_world};

    #[derive(Debug, Clone, Copy)]
    struct Marker;

    let (mut world, mut schedule, ox, lone) = burst();
    world.insert(lone, Aim::at(Target::object()));
    save::name(&mut world, ox, None, "ox").unwrap();
    save::name(&mut world, lone, None, "lone").unwrap();
    while bolts(&world).is_empty() {
        step(&mut world, &mut schedule);
    }
    steps(&mut world, &mut schedule, 3);
    assert_eq!(held(&world, ox), vec![(lone, true)]);
    let saved = capture_world(&world).unwrap();
    restore_world(&mut world, &saved, &(Marker,)).unwrap();
    assert!(held(&world, ox).is_empty(), "no token held");
    assert_eq!(mind(&world, lone).behaviour(), None, "its behaviour ended");
    assert_eq!(
        world.get::<Aim>(lone).unwrap().target(),
        Some(&Target::object()),
        "its aim as configured"
    );
    assert_eq!(entry(&world, lone), "idle");
    let fired = bolts(&world).len();
    steps(&mut world, &mut schedule, 40);
    assert_eq!(bolts(&world).len(), fired, "no later round");
}

#[test]
fn a_nearer_waiter_takes_the_farthest_unstruck_holders_token() {
    let (mut world, mut schedule) = arena();
    let ox = target(
        &mut world,
        OX,
        Some(AttackTokens::new().with_kind("melee", 1).with_steal(48.0)),
    );
    let far = brawler(&mut world, OX + Vec2::new(0.0, 200.0));
    let short = brawler(&mut world, OX - Vec2::new(0.0, 170.0));
    let near = brawler(&mut world, OX + Vec2::new(100.0, 0.0));
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, ox), vec![(near, false)], "100 + 48 < 200");
    assert_eq!(entry(&world, near), "lunge");
    assert_eq!(entry(&world, far), "menace", "robbed, it waits");
    assert_eq!(entry(&world, short), "menace", "170 + 48 is not < 200");
}

#[test]
fn a_struck_holder_is_not_robbed() {
    let (mut world, mut schedule) = arena();
    brawl(&mut world, &json!({ "reach": 300, "recover": 2.0 }));
    let ox = target(&mut world, OX, Some(melee(1)));
    let far = brawler(&mut world, OX + Vec2::new(0.0, 200.0));
    let near = brawler(&mut world, OX + Vec2::new(100.0, 0.0));
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, ox), vec![(far, true)], "it struck from afar");
    steps(&mut world, &mut schedule, 10);
    assert_eq!(held(&world, ox), vec![(far, true)]);
    assert_eq!(entry(&world, near), "menace");
}

#[test]
fn a_gone_or_idle_holders_token_is_free_at_the_next_take() {
    let (mut world, mut schedule) = arena();
    let ox = target(&mut world, OX, Some(melee(1)));
    let first = brawler(&mut world, OX - Vec2::new(0.0, 100.0));
    let second = brawler(&mut world, OX + Vec2::new(0.0, 100.0));
    let third = brawler(&mut world, OX + Vec2::new(100.0, 0.0));
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, ox), vec![(first, false)]);
    world.despawn(first);
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, ox), vec![(second, false)], "gone: freed");
    world.remove_component::<Mind>(second);
    step(&mut world, &mut schedule);
    assert_eq!(
        held(&world, ox),
        vec![(third, false)],
        "no longer attacking: freed"
    );
}

#[test]
fn a_held_or_refused_holders_token_is_free_at_the_next_take() {
    for refuse in [false, true] {
        let (mut world, mut schedule) = arena();
        insert_mind(
            &mut world,
            "brawler",
            json!({ "considerations": [{ "input": "distance", "curve": "falloff" }],
                    "hold": { "any": ["status.jammed"] } }),
        );
        let ox = target(&mut world, OX, Some(melee(1)));
        let first = brawler(&mut world, OX - Vec2::new(0.0, 100.0));
        let second = brawler(&mut world, OX + Vec2::new(0.0, 100.0));
        step(&mut world, &mut schedule);
        assert_eq!(held(&world, ox), vec![(first, false)]);
        if refuse {
            world.insert(first, ActionInput::new("move_left", "move_right"));
        } else {
            world.insert(first, Tags::new(["status.jammed"]));
        }
        steps(&mut world, &mut schedule, 2);
        assert_eq!(
            held(&world, ox),
            vec![(second, false)],
            "refused {refuse}: freed"
        );
        if refuse {
            world.remove_component::<ActionInput>(first);
        } else {
            world.remove_component::<Tags>(first);
        }
        step(&mut world, &mut schedule);
        assert_eq!(held(&world, ox), vec![(second, false)]);
        assert_eq!(
            entry(&world, first),
            "menace",
            "refused {refuse}: its token gone, it waits"
        );
    }
}

#[test]
fn a_replaced_pool_sends_its_holders_back_to_waiting() {
    let (mut world, mut schedule) = arena();
    let ox = target(&mut world, OX, Some(melee(1)));
    let lone = brawler(&mut world, OX - Vec2::new(0.0, 100.0));
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, ox), vec![(lone, false)]);
    assert_eq!(entry(&world, lone), "lunge");
    world.insert(ox, melee(0));
    step(&mut world, &mut schedule);
    assert!(held(&world, ox).is_empty());
    assert_eq!(entry(&world, lone), "menace", "none to take: it waits");
    world.insert(ox, melee(1));
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, ox), vec![(lone, false)]);
    assert_eq!(entry(&world, lone), "lunge");
}

#[test]
fn its_entry_comes_back_at_its_end_whatever_ends_it() {
    // Done: struck and recovered.
    let (mut world, mut schedule) = arena();
    let ox = target(&mut world, OX, Some(melee(1)));
    let lone = post(&mut world, OX - Vec2::new(10.0, 0.0));
    step(&mut world, &mut schedule);
    assert_eq!(entry(&world, lone), "lunge");
    steps(&mut world, &mut schedule, 30);
    assert_eq!(entry(&world, lone), "idle", "done");
    // Aborted: its object lost.
    step(&mut world, &mut schedule);
    assert_eq!(entry(&world, lone), "lunge", "it attacks again");
    world.remove_component::<SmartObject>(ox);
    step(&mut world, &mut schedule);
    assert_eq!(entry(&world, lone), "idle", "aborted");
    // A choice started over it, without an end.
    let (mut world, mut schedule) = arena();
    let ox = target(&mut world, OX, Some(melee(1)));
    let lone = brawler(&mut world, OX - Vec2::new(0.0, 300.0));
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, ox), vec![(lone, false)]);
    let beside = at(&world, lone) + Vec2::new(0.0, -4.0);
    let bench = object(&mut world, beside, vec![Advert::new("sit", "loiter")]);
    assert!(rethink(&mut world, lone));
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, lone).object(), Some(bench));
    assert_eq!(entry(&world, lone), "idle", "switched");
    assert!(held(&world, ox).is_empty(), "its token given back");
}

#[test]
fn without_a_pattern_it_fails_warned_once() {
    let (mut world, mut schedule) = arena();
    let ox = target(&mut world, OX, Some(melee(1)));
    let bare = world.spawn_with((
        Position(OX - Vec2::new(10.0, 0.0)),
        Intent::default(),
        Mind::new("brawler"),
        Abilities::new().with(DataRef::by_id("strike")),
    ));
    steps(&mut world, &mut schedule, 600);
    let failed = failures(&world, bare);
    assert!(failed.len() >= 2, "{failed:?}");
    assert!(
        failed
            .iter()
            .all(|&failure| failure == ("attack", "no pattern"))
    );
    assert_eq!(
        world.resource::<Attacks>().warned,
        vec![bare],
        "warned once"
    );
    assert!(held(&world, ox).is_empty());
    assert_eq!(strikes(&world, bare), 0);
}

#[test]
fn with_neither_intent_nor_aim_it_fails() {
    let (mut world, mut schedule) = arena();
    target(&mut world, OX, Some(melee(1)));
    let mute = brawler(&mut world, OX - Vec2::new(10.0, 0.0));
    world.remove_component::<Intent>(mute);
    step(&mut world, &mut schedule);
    assert_eq!(
        failures(&world, mute),
        vec![("attack", "neither intent nor aim")]
    );
    assert_eq!(strikes(&world, mute), 0);
}

#[test]
fn with_an_aim_on_another_target_it_fails() {
    let (mut world, mut schedule) = arena();
    target(&mut world, OX, Some(melee(1)));
    let astray = brawler(&mut world, OX - Vec2::new(10.0, 0.0));
    world.insert(astray, Aim::at(Target::point(Vec2::ZERO)));
    step(&mut world, &mut schedule);
    assert_eq!(
        failures(&world, astray),
        vec![("attack", "aim on another target")]
    );
    assert_eq!(strikes(&world, astray), 0);
}

/// 24 brawlers on three oxen of two melee tokens each, 600 steps on
/// `workers`: every brawler's position bits each step, the strikes and the
/// entry switches.
fn melee_run(workers: Option<SystemWorkers>) -> (Vec<[u32; 2]>, usize, usize) {
    let (mut world, mut schedule) = arena();
    if let Some(workers) = workers {
        world.insert_resource(workers);
    }
    pattern(
        &mut world,
        "menace",
        json!({ "contributors": [
            { "keep_range": { "of": { "object": {} }, "near": 40, "far": 56 } },
            { "strafe": { "of": { "object": {} }, "switch": 1.5, "weight": 0.5 } },
            { "separation": { "radius": 14 } }
        ] }),
    );
    let oxen = [
        Vec2::new(150.0, 150.0),
        Vec2::new(450.0, 150.0),
        Vec2::new(300.0, 420.0),
    ];
    for ox in oxen {
        target(&mut world, ox, Some(melee(2)));
    }
    let pack: Vec<Entity> = (0..24)
        .map(|i| {
            let (col, row) = (i % 6, i / 6);
            brawler(
                &mut world,
                Vec2::new(60.0 + 96.0 * col as f32, 60.0 + 110.0 * row as f32),
            )
        })
        .collect();
    let mut bits = Vec::with_capacity(600 * pack.len());
    let mut entries: Vec<String> = pack.iter().map(|&b| entry(&world, b).to_owned()).collect();
    let mut switches = 0;
    for _ in 0..600 {
        step(&mut world, &mut schedule);
        for (i, &brawler) in pack.iter().enumerate() {
            let point = at(&world, brawler);
            bits.push([point.x.to_bits(), point.y.to_bits()]);
            if entry(&world, brawler) != entries[i] {
                switches += 1;
                entries[i] = entry(&world, brawler).to_owned();
            }
        }
    }
    let strikes = world.resource::<EventQueue<AbilityUsed>>().iter().count();
    (bits, strikes, switches)
}

#[test]
fn a_run_on_the_workers_equals_the_serial_one() {
    let serial = melee_run(None);
    assert!(serial.1 > 24, "strikes: {}", serial.1);
    assert!(serial.2 > 48, "entry switches: {}", serial.2);
    for participants in [2, 3] {
        for chunk in [1, 7] {
            let forked = melee_run(Some(SystemWorkers::forced(participants, chunk)));
            let first = serial.0.iter().zip(&forked.0).position(|(a, b)| a != b);
            assert_eq!(
                first, None,
                "{participants} participants, chunks of {chunk}: first difference"
            );
            assert_eq!((forked.1, forked.2), (serial.1, serial.2));
        }
    }
}

#[test]
fn the_pool_and_the_step_round_trip_and_refuse_bad_values() {
    let pool: AttackTokens =
        serde_json::from_value(json!({ "kinds": { "ranged": 3, "melee": 2 } })).unwrap();
    assert_eq!(
        (pool.limit("melee"), pool.limit("ranged"), pool.steal()),
        (Some(2), Some(3), 48.0)
    );
    assert_eq!(
        serde_json::to_value(&pool).unwrap(),
        json!({ "kinds": { "melee": 2, "ranged": 3 }, "steal": 48.0 })
    );
    assert_eq!(
        pool.inspect_rows(),
        vec![
            (
                "held",
                "melee 0/2 (0 struck), ranged 0/3 (0 struck)".to_string()
            ),
            ("steal", "48.0".to_string()),
        ]
    );
    for (bad, why) in [
        (json!({ "steal": -1 }), "steal"),
        (json!({ "kinds": { "": 1 } }), "empty"),
        (json!({ "kinds": { "melee": 256 } }), "256"),
        (json!({ "pool": 1 }), "unknown field"),
    ] {
        let err = serde_json::from_value::<AttackTokens>(bad.clone())
            .unwrap_err()
            .to_string();
        assert!(err.contains(why), "{bad}: {err}");
    }
    let mut world = World::new();
    let holder = world.spawn();
    let mut pool = AttackTokens::new().with_kind("ranged", 1);
    pool.held.push(Token {
        attacker: holder,
        kind: 0,
        struck: false,
    });
    let pool = pool.with_kind("melee", 1);
    assert_eq!(
        pool.held().collect::<Vec<_>>(),
        vec![(holder, "ranged", false)],
        "a kind named before a held token's keeps it on its own"
    );
    let attack: Attack = serde_json::from_value(json!({
        "ability": "bite", "kind": "melee", "pressure": "menace", "close": "lunge"
    }))
    .unwrap();
    assert_eq!(
        (attack.reach, attack.recover, attack.hold),
        (REACH, RECOVER, HOLD)
    );
    for (bad, why) in [
        (json!({ "reach": 0 }), "reach"),
        (json!({ "hold": 0 }), "hold"),
        (json!({ "recover": -1 }), "recover"),
        (json!({ "ability": "" }), "ability"),
        (json!({ "pool": 1 }), "unknown field"),
    ] {
        let mut form = json!({
            "ability": "bite", "kind": "melee", "pressure": "menace", "close": "lunge"
        });
        for (key, value) in bad.as_object().unwrap() {
            form[key] = value.clone();
        }
        let err = serde_json::from_value::<Attack>(form)
            .unwrap_err()
            .to_string();
        assert!(err.contains(why), "{bad}: {err}");
    }
}
