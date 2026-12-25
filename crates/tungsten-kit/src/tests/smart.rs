use super::*;
use crate::foundation::tags::{TagFilter, Tags, TagsPlugin};
use crate::intent::action_input::Intent;
use crate::overlap::interact::{InteractPlugin, Interactable};
use crate::react::counters::Flags;
use crate::sim::spaces::{Space, SpaceShape};
use serde_json::json;
use tungsten_core::{CommandBuffer, Stage, Time, Transform};

const DT: f32 = 1.0 / 60.0;

fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(Flags::default());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["team.player", "advert.rest", "advert.sit"])
        .build(&mut schedule, &mut world);
    InteractPlugin.build(&mut schedule, &mut world);
    SmartObjectsPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

fn at(x: f32, y: f32) -> Transform {
    Transform::from_position(Vec2::new(x, y))
}

fn someone(world: &mut World) -> Entity {
    world.spawn_with((at(0.0, 0.0),))
}

fn bench(world: &mut World, capacity: u16) -> Entity {
    let advert = Advert::new("rest", "rest").with_capacity(capacity);
    world.spawn_with((at(64.0, 0.0), SmartObject::new([advert])))
}

#[test]
fn an_advert_takes_reservations_up_to_its_capacity() {
    let (mut world, _) = rig();
    let bench = bench(&mut world, 3);
    let users: Vec<Entity> = (0..4).map(|_| someone(&mut world)).collect();
    let places: Vec<Option<u16>> = users
        .iter()
        .map(|&user| reserve(&mut world, bench, "rest", user))
        .collect();
    assert_eq!(places, [Some(0), Some(1), Some(2), None]);
    assert_eq!(reserved(&world, bench, "rest"), 3);
    assert_eq!(reservation_of(&world, users[3]), None);
    assert_eq!(
        reserve(&mut world, bench, "nap", users[3]),
        None,
        "no such advert"
    );
    assert_eq!(reserved(&world, bench, "nap"), 0);
    let held = reservation_of(&world, users[1]).unwrap();
    assert_eq!(
        (held.object(), held.advert(), held.place()),
        (bench, "rest", 1)
    );
    assert_eq!(held.spot(), Vec2::new(64.0, 0.0), "one spot, shared");
}

#[test]
fn a_release_frees_its_place_and_the_lowest_place_is_taken_next() {
    let (mut world, _) = rig();
    let bench = bench(&mut world, 3);
    let users: Vec<Entity> = (0..4).map(|_| someone(&mut world)).collect();
    for &user in &users[..3] {
        reserve(&mut world, bench, "rest", user).unwrap();
    }
    assert!(release_place(&mut world, users[1]));
    assert!(!release_place(&mut world, users[1]), "held none");
    assert_eq!(reserved(&world, bench, "rest"), 2);
    assert_eq!(reserve(&mut world, bench, "rest", users[3]), Some(1));
    assert!(release_place(&mut world, users[0]));
    assert_eq!(reserve(&mut world, bench, "rest", users[1]), Some(0));
}

#[test]
fn a_holder_holds_one_reservation_at_a_time() {
    let (mut world, _) = rig();
    let first = bench(&mut world, 1);
    let second = bench(&mut world, 1);
    let tobin = someone(&mut world);
    let mira = someone(&mut world);
    assert_eq!(reserve(&mut world, first, "rest", tobin), Some(0));
    assert_eq!(reserve(&mut world, second, "rest", tobin), Some(0));
    assert_eq!(reserved(&world, first, "rest"), 0, "the old place released");
    assert_eq!(reservation_of(&world, tobin).unwrap().object(), second);
    assert_eq!(reserve(&mut world, first, "rest", mira), Some(0));
    assert_eq!(world.resource::<Reservations>().len(), 2);
    // Reserving its own advert again keeps it one place.
    assert_eq!(reserve(&mut world, second, "rest", tobin), Some(0));
    assert_eq!(world.resource::<Reservations>().len(), 2);
}

#[test]
fn a_spot_list_gives_each_place_its_own_point() {
    let (mut world, _) = rig();
    let ring = Advert::new("warm", "warm").with_capacity(3).with_spots([
        Vec2::new(-16.0, 0.0),
        Vec2::new(16.0, 0.0),
        Vec2::new(0.0, 16.0),
    ]);
    let pit = world.spawn_with((at(100.0, 50.0), SmartObject::new([ring])));
    let spots: Vec<Vec2> = (0..3)
        .map(|_| {
            let user = someone(&mut world);
            reserve(&mut world, pit, "warm", user).unwrap();
            reservation_of(&world, user).unwrap().spot()
        })
        .collect();
    assert_eq!(
        spots,
        [
            Vec2::new(84.0, 50.0),
            Vec2::new(116.0, 50.0),
            Vec2::new(100.0, 66.0)
        ]
    );
    let refused = serde_json::from_value::<Advert>(json!({
        "id": "warm", "behaviour": "warm", "capacity": 3, "spot": [[0, 0], [1, 1]]
    }));
    assert!(
        refused
            .unwrap_err()
            .to_string()
            .contains("2 spots for 3 places")
    );
}

#[test]
fn a_despawned_holder_or_object_frees_its_place_the_next_step() {
    let (mut world, mut schedule) = rig();
    let first = bench(&mut world, 1);
    let second = bench(&mut world, 1);
    let tobin = someone(&mut world);
    let mira = someone(&mut world);
    reserve(&mut world, first, "rest", tobin).unwrap();
    reserve(&mut world, second, "rest", mira).unwrap();
    world.despawn(tobin);
    world.despawn(second);
    step(&mut world, &mut schedule);
    assert!(world.resource::<Reservations>().is_empty());
    assert_eq!(reserved(&world, first, "rest"), 0);
    // Despawning, listed for the step's despawn: refused at once.
    let ada = someone(&mut world);
    world.insert(ada, Despawning);
    assert_eq!(reserve(&mut world, first, "rest", ada), None);
}

#[test]
fn a_dead_holder_frees_its_place() {
    let (mut world, mut schedule) = rig();
    let bench = bench(&mut world, 1);
    let tobin = someone(&mut world);
    world.insert(tobin, Health::new(10.0));
    reserve(&mut world, bench, "rest", tobin).unwrap();
    step(&mut world, &mut schedule);
    assert_eq!(reserved(&world, bench, "rest"), 1, "alive: held");
    let dead: Health = serde_json::from_value(json!({ "max": 10.0, "current": 0.0 })).unwrap();
    world.insert(tobin, dead);
    step(&mut world, &mut schedule);
    assert_eq!(reserved(&world, bench, "rest"), 0);
    assert_eq!(
        reserve(&mut world, bench, "rest", tobin),
        None,
        "the dead hold none"
    );
}

#[test]
fn an_advert_whose_when_fails_drops_its_reservations() {
    let (mut world, mut schedule) = rig();
    let open = Advert::new("rest", "rest")
        .with_capacity(2)
        .with_when(Condition::flag("open").for_game());
    let bench = world.spawn_with((at(0.0, 0.0), SmartObject::new([open])));
    let (tobin, mira) = (someone(&mut world), someone(&mut world));
    assert_eq!(reserve(&mut world, bench, "rest", tobin), None, "shut");
    world.resource_mut::<Flags>().set("open", true);
    reserve(&mut world, bench, "rest", tobin).unwrap();
    reserve(&mut world, bench, "rest", mira).unwrap();
    step(&mut world, &mut schedule);
    assert_eq!(reserved(&world, bench, "rest"), 2);
    world.resource_mut::<Flags>().set("open", false);
    step(&mut world, &mut schedule);
    assert_eq!(reserved(&world, bench, "rest"), 0);
    // The user is the condition's other: a `who` by tags.
    let players = Advert::new("sit", "sit")
        .with_when(Condition::tags(TagFilter::new().all(["team.player"])).for_other());
    let seat = world.spawn_with((at(0.0, 0.0), SmartObject::new([players])));
    assert_eq!(reserve(&mut world, seat, "sit", tobin), None);
    world.insert(tobin, Tags::new(["team.player"]));
    assert_eq!(reserve(&mut world, seat, "sit", tobin), Some(0));
}

/// A player at `x` with an interactor pressing `interact` this step when
/// `press`.
fn player(world: &mut World, x: f32) -> Entity {
    world.spawn_with((at(x, 0.0), Interactor::new(), Intent::default()))
}

fn press(world: &mut World, who: Entity) {
    world
        .get_mut::<Intent>(who)
        .unwrap()
        .set_slot("interact", true, true);
}

fn usable_bench(world: &mut World, x: f32, capacity: u16) -> Entity {
    let advert = Advert::new("rest", "rest").with_capacity(capacity);
    world.spawn_with((
        at(x, 0.0),
        Interactable::new("Sit"),
        SmartObject::new([Advert::new("look", "look").with_capacity(1), advert]),
    ))
}

#[test]
fn a_players_use_holds_a_place_while_its_focus_stays() {
    let (mut world, mut schedule) = rig();
    let bench = usable_bench(&mut world, 40.0, 1);
    let hero = player(&mut world, 0.0);
    step(&mut world, &mut schedule);
    assert_eq!(
        world.resource::<Reservations>().len(),
        0,
        "no press, no place"
    );
    press(&mut world, hero);
    step(&mut world, &mut schedule);
    let held = reservation_of(&world, hero).unwrap();
    assert_eq!(
        (held.object(), held.advert()),
        (bench, "look"),
        "the first with room"
    );
    // Pressed again on the same object: still the one place.
    press(&mut world, hero);
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<Reservations>().len(), 1);
    // The focus stays while it stands in reach.
    world
        .get_mut::<Intent>(hero)
        .unwrap()
        .set_slot("interact", false, false);
    step(&mut world, &mut schedule);
    assert_eq!(reserved(&world, bench, "look"), 1);
    // It walks off: the focus leaves, the place with it.
    world.insert(hero, at(-400.0, 0.0));
    step(&mut world, &mut schedule);
    assert_eq!(reservation_of(&world, hero), None);
}

#[test]
fn a_players_use_of_a_full_advert_is_not_refused() {
    let (mut world, mut schedule) = rig();
    let bench = usable_bench(&mut world, 40.0, 1);
    let (tobin, mira) = (someone(&mut world), someone(&mut world));
    reserve(&mut world, bench, "look", tobin).unwrap();
    reserve(&mut world, bench, "rest", mira).unwrap();
    let hero = player(&mut world, 0.0);
    step(&mut world, &mut schedule);
    press(&mut world, hero);
    step(&mut world, &mut schedule);
    let sent: Vec<Interacted> = world
        .resource::<EventQueue<Interacted>>()
        .iter_current()
        .copied()
        .collect();
    assert_eq!(sent.len(), 1, "the use happens");
    assert_eq!((sent[0].interactable, sent[0].interactor), (bench, hero));
    assert_eq!(reservation_of(&world, hero), None, "unreserved");
    assert_eq!(world.resource::<Reservations>().len(), 2);
}

#[test]
fn a_space_advert_is_anchored_at_its_shape_centre() {
    let (mut world, _) = rig();
    let tavern = world.spawn_with((
        Space::new(SpaceShape::Rect([100.0, 40.0, 60.0, 20.0])),
        SmartObject::new([Advert::new("drink", "drink").with_spot(Vec2::new(0.0, 4.0))]),
    ));
    let tobin = someone(&mut world);
    assert_eq!(reserve(&mut world, tavern, "drink", tobin), Some(0));
    assert_eq!(
        reservation_of(&world, tobin).unwrap().spot(),
        Vec2::new(130.0, 54.0)
    );
    // No centre and no shape: no anchor, no advert.
    let nowhere = world.spawn_with((SmartObject::new([Advert::new("drink", "drink")]),));
    assert_eq!(reserve(&mut world, nowhere, "drink", tobin), None);
    assert_eq!(reservation_of(&world, tobin).unwrap().object(), tavern);
}

#[test]
fn the_load_refuses_a_bad_advert() {
    let refuse = |data: serde_json::Value, says: &str| {
        let error = serde_json::from_value::<SmartObject>(data.clone())
            .expect_err(&data.to_string())
            .to_string();
        assert!(error.contains(says), "{data}: {error}");
    };
    let advert = |extra: serde_json::Value| {
        let mut base = json!({ "id": "rest", "behaviour": "rest" });
        base.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        json!({ "adverts": [base] })
    };
    refuse(json!({ "adverts": [] }), "0 adverts");
    refuse(advert(json!({ "capacity": 0 })), "capacity: 0");
    refuse(advert(json!({ "capacity": 65 })), "capacity: 65");
    refuse(advert(json!({ "hours": -1 })), "hours: -1");
    refuse(
        advert(json!({ "satisfies": { "food": 1.5 } })),
        "`food` by 1.5",
    );
    refuse(advert(json!({ "behaviour": "" })), "behaviour");
    refuse(advert(json!({ "spot": [] })), "0 spots");
    refuse(advert(json!({ "seats": 2 })), "unknown field");
    let twice = json!({ "adverts": [
        { "id": "rest", "behaviour": "rest" },
        { "id": "rest", "behaviour": "nap" },
    ] });
    refuse(twice, "`rest` twice");
    let fine: SmartObject = serde_json::from_value(advert(json!({
        "tags": ["advert.rest"], "satisfies": { "rest": 0.8 }, "capacity": 2, "hours": 1.5,
        "spot": [[0, 8], [16, 8]]
    })))
    .unwrap();
    let advert = &fine.adverts()[0];
    assert_eq!(advert.capacity(), 2);
    assert_eq!(advert.spot(1), Vec2::new(16.0, 8.0));
    // The load checks the tags against the declared ones.
    let (world, _) = rig();
    let undeclared: SmartObject = serde_json::from_value(json!({
        "adverts": [{ "id": "rest", "behaviour": "rest", "tags": ["advert.nap"] }]
    }))
    .unwrap();
    let missing = check_object(&undeclared, &world).unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.id.as_str()),
        ("adverts[0].tags", "advert.nap")
    );
    assert!(check_object(&fine, &world).is_ok());
}

#[test]
fn smart_objects_idle_without_holders() {
    let (mut world, mut schedule) = rig();
    // No object, no place: the uses of a plain interactable reserve nothing.
    world.spawn_with((at(40.0, 0.0), Interactable::new("Talk")));
    let hero = player(&mut world, 0.0);
    step(&mut world, &mut schedule);
    press(&mut world, hero);
    step(&mut world, &mut schedule);
    assert!(world.resource::<Reservations>().is_empty());
    // An object spawned later reads no use made before it.
    let bench = usable_bench(&mut world, 40.0, 1);
    world.insert(hero, at(400.0, 0.0));
    step(&mut world, &mut schedule);
    assert_eq!(reserved(&world, bench, "look"), 0);
}

#[test]
fn a_restore_drops_every_place() {
    use tungsten_core::save::{self, capture_world, restore_world};

    #[derive(Debug, Clone, Copy)]
    struct Marker;

    let (mut world, mut schedule) = rig();
    let bench = bench(&mut world, 2);
    save::name(&mut world, bench, None, "bench").unwrap();
    let tobin = someone(&mut world);
    save::name(&mut world, tobin, None, "tobin").unwrap();
    reserve(&mut world, bench, "rest", tobin).unwrap();
    let saved = capture_world(&world).unwrap();
    restore_world(&mut world, &saved, &(Marker,)).unwrap();
    assert!(world.resource::<Reservations>().is_empty());
    step(&mut world, &mut schedule);
    assert!(world.resource::<Reservations>().is_empty());
}

#[test]
fn using_and_stock_load_and_refuse() {
    use crate::damage::effects::EffectsPlugin;
    let refuse = |data: serde_json::Value, says: &str| {
        let error = serde_json::from_value::<SmartObject>(data.clone())
            .expect_err(&data.to_string())
            .to_string();
        assert!(error.contains(says), "{data}: {error}");
    };
    let advert = |extra: serde_json::Value| {
        let mut base = json!({ "id": "eat", "behaviour": "eat" });
        base.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        json!({ "adverts": [base] })
    };
    refuse(
        advert(json!({ "using": "eating" })),
        "using: a status held while used lasts the advert's hours",
    );
    refuse(
        advert(json!({ "stock": { "stat": "Meals" } })),
        "`Meals` is not a stat name",
    );
    refuse(
        advert(json!({ "stock": { "stat": "meals", "per": 0 } })),
        "per: must be finite and > 0",
    );
    refuse(
        advert(json!({ "stock": { "stat": "meals", "from": "larder" } })),
        "unknown field",
    );
    let fine: SmartObject = serde_json::from_value(advert(json!({
        "hours": 0.5, "using": "eating", "stock": { "stat": "meals" }
    })))
    .unwrap();
    let eat = &fine.adverts()[0];
    assert_eq!(eat.using().and_then(DataRef::id), Some("eating"));
    assert_eq!(
        eat.stock().map(|stock| (stock.stat(), stock.per())),
        Some(("meals", 1.0))
    );
    let written = serde_json::to_value(&fine).unwrap();
    assert_eq!(written["adverts"][0]["using"], json!("eating"));
    assert_eq!(
        written["adverts"][0]["stock"],
        json!({ "stat": "meals", "per": 1.0 })
    );
    let plain = serde_json::to_value(SmartObject::new([Advert::new("sit", "sit")])).unwrap();
    assert!(
        plain["adverts"][0].get("using").is_none() && plain["adverts"][0].get("stock").is_none()
    );
    // The load checks the status against the effects entries.
    let (mut world, mut schedule) = rig();
    EffectsPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let missing = check_object(&fine, &world).unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.id.as_str()),
        ("adverts[0].using", "eating")
    );
    let eating: Effect = serde_json::from_value(json!({})).unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("eating", eating);
    assert!(check_object(&fine, &world).is_ok());
}

#[test]
fn an_empty_stock_is_unavailable() {
    use crate::ai::mind::tests::{declare, holder, insert_mind, mind, object, rig, step};
    use crate::ai::mind::{Mind, MindEntry, Scorer, candidates, objects_in_order};
    use tungsten_core::physics::Position;
    let (mut world, mut schedule) = rig();
    declare(&mut world, json!({ "meals": { "min": 0, "max": 10 } }));
    let eat = || Advert::new("eat", "loiter").with_stock(Stock::new("meals", 1.0));
    let larder = |world: &mut World, x: f32, meals: Option<f32>| {
        let larder = object(world, Vec2::new(x, 0.0), vec![eat()]);
        if let Some(meals) = meals {
            world.insert(larder, Stats::new().with("meals", meals));
        }
        larder
    };
    // Half a meal less one is under the floor; the last meal is not.
    let bare = larder(&mut world, 10.0, Some(0.5));
    let last = larder(&mut world, 20.0, Some(1.0));
    let full = larder(&mut world, 30.0, Some(4.0));
    let unstocked = larder(&mut world, 40.0, None);
    assert_eq!(
        [bare, last, full, unstocked].map(|larder| advert_stocked(&world, larder, 0)),
        [false, true, true, false]
    );
    // Unbounded below, a stock's floor is 0.
    let pantry = object(
        &mut world,
        Vec2::new(50.0, 0.0),
        vec![Advert::new("eat", "loiter").with_stock(Stock::new("loaves", 2.0))],
    );
    world.insert(pantry, Stats::new().with("loaves", 1.5));
    assert!(!advert_stocked(&world, pantry, 0));
    world.insert(pantry, Stats::new().with("loaves", 2.0));
    assert!(advert_stocked(&world, pantry, 0));
    // The empty larder is no candidate, or a disqualified one when listed.
    let tobin = world.spawn_with((Position(Vec2::ZERO),));
    let near: MindEntry = serde_json::from_value(json!({
        "considerations": [{ "input": "distance", "curve": "falloff" }]
    }))
    .unwrap();
    let listing: MindEntry = serde_json::from_value(json!({ "considerations": [
        { "input": "available" },
        { "input": "distance", "curve": "falloff" }
    ] }))
    .unwrap();
    let mut objects = Vec::new();
    objects_in_order(&world, &mut objects);
    let list = |rule: &MindEntry| {
        let mind = Mind::new("x");
        let mut out = Vec::new();
        let scorer = Scorer::new(&world, tobin, &mind, rule, Vec2::ZERO).unwrap();
        candidates(&scorer, &objects, None, &[], &mut out);
        out.iter()
            .map(|candidate| {
                (
                    candidate.choice.object,
                    candidate.free,
                    candidate.score > 0.0,
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        list(&near),
        [(last, true, true), (full, true, true), (pantry, true, true)]
    );
    assert_eq!(list(&listing)[0], (bare, false, false));
    // A mind passes the empty larder for the last meal.
    insert_mind(
        &mut world,
        "near",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
    let ida = holder(&mut world, Vec2::ZERO, "near");
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, ida).object(), Some(last));
}

#[test]
fn a_restore_ends_every_using_status() {
    use crate::damage::effects::{EffectRequest, EffectsPlugin};
    use crate::foundation::stats::StatsPlugin;
    use crate::sim::{SimPlugin, SimState};
    use tungsten_core::save::{self, capture_world, restore_world};

    #[derive(Debug, Clone, Copy)]
    struct Marker;

    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(Flags::default());
    let mut schedule = Schedule::new();
    TagsPlugin::new().build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    InteractPlugin.build(&mut schedule, &mut world);
    SmartObjectsPlugin.build(&mut schedule, &mut world);
    SimPlugin::new().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    // A sim status, a plain one, and one no advert names.
    for (id, effect) in [
        ("eating", json!({ "intensity": { "max": 1, "rate": 0 } })),
        ("dining", json!({})),
        ("blessed", json!({})),
    ] {
        let effect: Effect = serde_json::from_value(effect).unwrap();
        world.resource_mut::<DataRegistry>().insert(id, effect);
    }
    let advert = |id: &str, using: &str| {
        Advert::new(id, id)
            .with_hours(1.0)
            .with_using(DataRef::by_id(using))
    };
    let table = world.spawn_with((
        at(10.0, 0.0),
        SmartObject::new([advert("eat", "eating"), advert("dine", "dining")]),
    ));
    save::name(&mut world, table, None, "table").unwrap();
    let tobin = world.spawn_with((at(0.0, 0.0), Stats::new(), SimState::new()));
    save::name(&mut world, tobin, None, "tobin").unwrap();
    step(&mut world, &mut schedule);
    for index in 0..2 {
        assert!(
            begin_use(&mut world, tobin, table, index)
                .unwrap()
                .is_some()
        );
    }
    EffectRequest::new(tobin, DataRef::by_id("blessed")).apply(&mut world);
    // The same status applied another way is no use's.
    let ida = world.spawn_with((at(0.0, 40.0), Stats::new()));
    save::name(&mut world, ida, None, "ida").unwrap();
    EffectRequest::new(ida, DataRef::by_id("dining")).apply(&mut world);
    step(&mut world, &mut schedule);
    let held_by = |world: &World, holder: Entity| {
        let mut ids: Vec<String> = world
            .get::<Effects>(holder)
            .unwrap()
            .instances()
            .filter_map(|instance| instance.effect().id().map(str::to_owned))
            .collect();
        ids.sort();
        ids
    };
    let held = |world: &World| {
        [
            held_by(world, tobin).join(" "),
            held_by(world, ida).join(" "),
        ]
    };
    assert_eq!(held(&world), ["blessed dining eating", "dining"]);
    let saved = capture_world(&world).unwrap();
    restore_world(&mut world, &saved, &(Marker,)).unwrap();
    assert_eq!(
        held(&world),
        ["blessed", "dining"],
        "no run left to end the uses'"
    );
    assert!(world.get::<SimState>(tobin).unwrap().statuses.is_empty());
    step(&mut world, &mut schedule);
    assert_eq!(held(&world), ["blessed", "dining"]);
}

/// [`rig`]'s plugins with stats, effects and the sim, for a player's uses:
/// the plain status `dining`; `meals`, 0 to 10; and `progress`, moved by
/// `build_rate`.
fn use_rig() -> (World, Schedule) {
    use crate::damage::effects::EffectsPlugin;
    use crate::foundation::stats::{StatBoundsList, StatsPlugin};
    use crate::sim::SimPlugin;

    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(Flags::default());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["team.player"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    InteractPlugin.build(&mut schedule, &mut world);
    SmartObjectsPlugin.build(&mut schedule, &mut world);
    SimPlugin::new().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let dining: Effect = serde_json::from_value(json!({})).unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("dining", dining);
    let declared: StatBoundsList = serde_json::from_value(json!({
        "meals": { "min": 0, "max": 10 },
        "progress": { "min": 0, "max": 1, "rate": "build_rate" },
        "build_rate": { "min": 0, "max": 100 }
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("needs", declared);
    (world, schedule)
}

/// A mill at `x` holding `meals` meals, in a press's reach from 40 px:
/// `feed` draws a meal, puts `dining` on its user and works the mill's
/// `progress` at 0.5 an hour; `look` holds a place and no more.
fn mill(world: &mut World, x: f32, meals: f32) -> Entity {
    let feed = Advert::new("feed", "feed")
        .with_hours(1.0)
        .with_using(DataRef::by_id("dining"))
        .with_stock(Stock::new("meals", 1.0))
        .with_work(Work::new("progress", 0.5));
    world.spawn_with((
        at(x, 0.0),
        Interactable::new("Feed"),
        Stats::new()
            .with("meals", meals)
            .with("progress", 0.0)
            .with("build_rate", 0.0),
        SmartObject::new([feed, Advert::new("look", "look")]),
    ))
}

/// A player at `x`, as [`player`], with stats.
fn user(world: &mut World, x: f32) -> Entity {
    let user = player(world, x);
    world.insert(user, Stats::new());
    user
}

fn let_go(world: &mut World, who: Entity) {
    world
        .get_mut::<Intent>(who)
        .unwrap()
        .set_slot("interact", false, false);
}

/// What a use of `object` by `holder` shows: the meals the object holds,
/// the statuses it put on the holder, the amounts of the work lines on it,
/// and the holder's advert on it.
fn used(
    world: &World,
    holder: Entity,
    object: Entity,
) -> (f32, Vec<String>, Vec<f32>, Option<String>) {
    let stats = world.get::<Stats>(object).unwrap();
    let statuses = world
        .get::<Effects>(holder)
        .map(|effects| {
            effects
                .instances()
                .filter(|instance| instance.source() == Some(object))
                .filter_map(|instance| instance.effect().id().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    let works = stats
        .lines_on("build_rate")
        .filter_map(|line| match line {
            StatLine::Modifier(source, Modifier::Add(amount))
                if source.starts_with(WORK_SOURCE) =>
            {
                Some(amount)
            }
            _ => None,
        })
        .collect();
    let advert = reservation_of(world, holder)
        .filter(|held| held.object() == object)
        .map(|held| held.advert().to_owned());
    (stats.base("meals").unwrap(), statuses, works, advert)
}

/// [`used`] for a use of `feed` that runs with `meals` left.
fn feeding(meals: f32) -> (f32, Vec<String>, Vec<f32>, Option<String>) {
    (
        meals,
        vec!["dining".to_owned()],
        vec![0.5],
        Some("feed".to_owned()),
    )
}

/// [`used`] with no use: `meals` left and `advert` held.
fn unused(meals: f32, advert: Option<&str>) -> (f32, Vec<String>, Vec<f32>, Option<String>) {
    (meals, Vec::new(), Vec::new(), advert.map(str::to_owned))
}

#[test]
fn a_players_press_runs_its_adverts_stock_using_and_work() {
    let (mut world, mut schedule) = use_rig();
    let mill = mill(&mut world, 40.0, 3.0);
    let hero = user(&mut world, 0.0);
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, hero, mill), unused(3.0, None), "no press");
    press(&mut world, hero);
    step(&mut world, &mut schedule);
    assert_eq!(
        used(&world, hero, mill),
        feeding(2.0),
        "a meal drawn, the mill's status on its user and its work's line"
    );
    assert!(work_source_of(&world, hero).is_some());
    // Pressed again on the object it uses: no second draw, status or line.
    press(&mut world, hero);
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, hero, mill), feeding(2.0));
    // The use runs while the focus stays.
    let_go(&mut world, hero);
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, hero, mill), feeding(2.0));
    assert_eq!(world.resource::<Reservations>().len(), 1);
}

#[test]
fn a_players_use_ends_its_status_and_work_when_its_focus_leaves() {
    let (mut world, mut schedule) = use_rig();
    let mill = mill(&mut world, 40.0, 3.0);
    let hero = user(&mut world, 0.0);
    step(&mut world, &mut schedule);
    press(&mut world, hero);
    step(&mut world, &mut schedule);
    let_go(&mut world, hero);
    assert_eq!(used(&world, hero, mill), feeding(2.0));
    // It walks off: the focus leaves, and the place, the status and the
    // work with it. The meal stays drawn.
    world.insert(hero, at(-400.0, 0.0));
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, hero, mill), unused(2.0, None));
    assert_eq!(work_source_of(&world, hero), None);
    assert!(world.resource::<Reservations>().is_empty());
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, hero, mill), unused(2.0, None));
}

#[test]
fn use_advert_runs_the_named_advert_until_release_place() {
    let (mut world, mut schedule) = use_rig();
    let mill = mill(&mut world, 40.0, 3.0);
    // No interactor, and far off: a use by name needs no focus.
    let hero = world.spawn_with((at(-400.0, 0.0), Stats::new()));
    // The second advert, though the first has room.
    assert_eq!(use_advert(&mut world, mill, "look", hero), Ok(0));
    assert_eq!(used(&world, hero, mill), unused(3.0, Some("look")));
    assert_eq!(use_advert(&mut world, mill, "feed", hero), Ok(0));
    assert_eq!(used(&world, hero, mill), feeding(2.0));
    for _ in 0..3 {
        step(&mut world, &mut schedule);
    }
    assert_eq!(used(&world, hero, mill), feeding(2.0), "held as a reserve");
    // The release ends it at once, before any step.
    assert!(release_place(&mut world, hero));
    assert_eq!(used(&world, hero, mill), unused(2.0, None));
    assert_eq!(work_source_of(&world, hero), None);
    assert!(!release_place(&mut world, hero), "held none");
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, hero, mill), unused(2.0, None));
}

#[test]
fn use_advert_refuses_with_its_reason_and_spends_nothing() {
    let (mut world, mut schedule) = use_rig();
    let mill = mill(&mut world, 40.0, 3.0);
    let table = self::mill(&mut world, 80.0, 5.0);
    let hero = world.spawn_with((at(0.0, 0.0), Stats::new()));
    let other = world.spawn_with((at(0.0, 0.0), Stats::new()));
    // The use a refusal must leave running.
    assert_eq!(use_advert(&mut world, table, "feed", hero), Ok(0));
    let untouched = |world: &World, meals: f32| {
        assert_eq!(used(world, hero, table), feeding(4.0), "the use it runs");
        assert_eq!(used(world, hero, mill), unused(meals, None), "the mill");
    };
    assert_eq!(
        use_advert(&mut world, mill, "nap", hero),
        Err(UseRefused::NoAdvert)
    );
    assert_eq!(
        use_advert(&mut world, other, "feed", hero),
        Err(UseRefused::NoAdvert),
        "no smart object"
    );
    untouched(&world, 3.0);
    // Its one place held by another.
    assert_eq!(reserve(&mut world, mill, "feed", other), Some(0));
    assert_eq!(
        use_advert(&mut world, mill, "feed", hero),
        Err(UseRefused::Full)
    );
    untouched(&world, 3.0);
    assert!(release_place(&mut world, other));
    // Half a meal is short of the one a use draws.
    world.get_mut::<Stats>(mill).unwrap().set_base("meals", 0.5);
    assert_eq!(
        use_advert(&mut world, mill, "feed", hero),
        Err(UseRefused::OutOfStock)
    );
    untouched(&world, 0.5);
    // A mind's uses are its behaviour's.
    world.get_mut::<Stats>(mill).unwrap().set_base("meals", 3.0);
    let minded = world.spawn_with((at(0.0, 0.0), Stats::new(), Mind::new("near")));
    assert_eq!(
        use_advert(&mut world, mill, "feed", minded),
        Err(UseRefused::Minded)
    );
    assert_eq!(used(&world, minded, mill), unused(3.0, None));
    untouched(&world, 3.0);
    step(&mut world, &mut schedule);
    untouched(&world, 3.0);
    assert_eq!(world.resource::<Reservations>().len(), 1);
}

#[test]
fn a_press_passes_an_unstocked_advert_for_the_next_with_room() {
    let (mut world, mut schedule) = use_rig();
    // Half a meal: `feed` has room and no stock.
    let mill = mill(&mut world, 40.0, 0.5);
    let hero = user(&mut world, 0.0);
    step(&mut world, &mut schedule);
    press(&mut world, hero);
    step(&mut world, &mut schedule);
    assert_eq!(
        used(&world, hero, mill),
        unused(0.5, Some("look")),
        "the next advert with room, nothing drawn"
    );
    assert_eq!(reserved(&world, mill, "feed"), 0, "its place released");
    // Stocked, a press takes it first.
    let_go(&mut world, hero);
    world.insert(hero, at(-400.0, 0.0));
    step(&mut world, &mut schedule);
    world.get_mut::<Stats>(mill).unwrap().set_base("meals", 1.0);
    world.insert(hero, at(0.0, 0.0));
    step(&mut world, &mut schedule);
    press(&mut world, hero);
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, hero, mill), feeding(0.0));
}

/// What [`press_use`] says of `presser`'s press on `object`: the outcome,
/// the advert it names and a refusal's reason.
fn says(
    world: &World,
    object: Entity,
    presser: Entity,
) -> Option<(&'static str, &str, Option<UseRefused>)> {
    press_use(world, object, presser).map(|pressed| match pressed {
        PressUse::Runs(advert) => ("runs", advert.id(), None),
        PressUse::Holds(advert) => ("holds", advert.id(), None),
        PressUse::Refused(advert, why) => ("refused", advert.id(), Some(why)),
    })
}

/// A press-table's row: the object's adverts, the meals it holds, the
/// adverts whose one place another holds, what [`press_use`] says and what
/// [`used`] shows once the press ran.
type Pressed = (
    &'static [&'static str],
    f32,
    &'static [&'static str],
    Option<(&'static str, &'static str, Option<UseRefused>)>,
    (f32, Vec<String>, Vec<f32>, Option<String>),
);

#[test]
fn press_use_says_what_the_press_then_does() {
    use UseRefused::{Full, Minded, OutOfStock};

    // `feed` draws a meal, `look` nothing, and `nap` waits on a flag.
    let advert = |id: &str| match id {
        "feed" => Advert::new("feed", "feed")
            .with_hours(1.0)
            .with_using(DataRef::by_id("dining"))
            .with_stock(Stock::new("meals", 1.0))
            .with_work(Work::new("progress", 0.5)),
        "nap" => Advert::new("nap", "nap").with_when(Condition::flag("night").for_game()),
        _ => Advert::new(id, id),
    };
    let object = |world: &mut World, adverts: &[&str], meals: f32| {
        world.spawn_with((
            at(40.0, 0.0),
            Interactable::new("Feed"),
            Stats::new()
                .with("meals", meals)
                .with("progress", 0.0)
                .with("build_rate", 0.0),
            SmartObject::new(adverts.iter().map(|&id| advert(id))),
        ))
    };
    let refused = |id, why| Some(("refused", id, Some(why)));
    let rows: [Pressed; 11] = [
        (
            &["feed", "look"],
            3.0,
            &[],
            Some(("runs", "feed", None)),
            feeding(2.0),
        ),
        // The first short, and the first taken: the next runs.
        (
            &["feed", "look"],
            0.5,
            &[],
            Some(("runs", "look", None)),
            unused(0.5, Some("look")),
        ),
        (
            &["feed", "look"],
            3.0,
            &["feed"],
            Some(("runs", "look", None)),
            unused(3.0, Some("look")),
        ),
        (
            &["feed"],
            0.5,
            &[],
            refused("feed", OutOfStock),
            unused(0.5, None),
        ),
        (
            &["feed"],
            3.0,
            &["feed"],
            refused("feed", Full),
            unused(3.0, None),
        ),
        // Two refused: the first is named, by its own reason.
        (
            &["feed", "look"],
            0.5,
            &["look"],
            refused("feed", OutOfStock),
            unused(0.5, None),
        ),
        (
            &["look", "feed"],
            0.5,
            &["look"],
            refused("look", Full),
            unused(0.5, None),
        ),
        // Short and full at once: short.
        (
            &["feed"],
            0.5,
            &["feed"],
            refused("feed", OutOfStock),
            unused(0.5, None),
        ),
        // One not offered is passed, and nothing is said of none.
        (
            &["nap", "look"],
            3.0,
            &[],
            Some(("runs", "look", None)),
            unused(3.0, Some("look")),
        ),
        (
            &["nap", "look"],
            3.0,
            &["look"],
            refused("look", Full),
            unused(3.0, None),
        ),
        (&["nap"], 3.0, &[], None, unused(3.0, None)),
    ];
    for (row, (adverts, meals, taken, said, then)) in rows.into_iter().enumerate() {
        let (mut world, mut schedule) = use_rig();
        let object = object(&mut world, adverts, meals);
        for id in taken {
            let other = someone(&mut world);
            assert_eq!(reserve(&mut world, object, id, other), Some(0), "row {row}");
        }
        let hero = user(&mut world, 0.0);
        step(&mut world, &mut schedule);
        let places = world.resource::<Reservations>().len();
        assert_eq!(says(&world, object, hero), said, "row {row}");
        assert_eq!(
            used(&world, hero, object),
            unused(meals, None),
            "row {row}: told alone"
        );
        assert_eq!(world.resource::<Reservations>().len(), places, "row {row}");
        press(&mut world, hero);
        step(&mut world, &mut schedule);
        assert_eq!(used(&world, hero, object), then, "row {row}");
        // At it, a press does no more.
        if let Some(("runs", id, _)) = said {
            assert_eq!(
                says(&world, object, hero),
                Some(("holds", id, None)),
                "row {row}"
            );
            press(&mut world, hero);
            step(&mut world, &mut schedule);
            assert_eq!(used(&world, hero, object), then, "row {row}: once");
        }
    }

    // A mind's press is its behaviour's to run.
    let (mut world, mut schedule) = use_rig();
    let mill = mill(&mut world, 40.0, 3.0);
    let minded = user(&mut world, 0.0);
    world.insert(minded, Mind::new("near"));
    step(&mut world, &mut schedule);
    assert_eq!(
        says(&world, mill, minded),
        Some(("refused", "feed", Some(Minded)))
    );
    press(&mut world, minded);
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, minded, mill), unused(3.0, None));
    // Nothing offered: no smart object, and the object to itself.
    assert_eq!(says(&world, minded, mill), None);
    assert_eq!(says(&world, mill, mill), None);
    world.despawn(minded);

    // A place whose holder has just left reads as taken until the step that
    // frees it, before the step's own press.
    let other = someone(&mut world);
    let hero = user(&mut world, 0.0);
    assert_eq!(reserve(&mut world, mill, "feed", other), Some(0));
    step(&mut world, &mut schedule);
    assert_eq!(says(&world, mill, hero), Some(("runs", "look", None)));
    world.despawn(other);
    assert_eq!(
        says(&world, mill, hero),
        Some(("runs", "look", None)),
        "taken yet"
    );
    press(&mut world, hero);
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, hero, mill), feeding(2.0), "freed first");
}

#[test]
fn a_use_replaced_by_another_advert_or_dropped_with_its_object_ends() {
    let (mut world, mut schedule) = use_rig();
    let mill = mill(&mut world, 40.0, 3.0);
    let table = self::mill(&mut world, 80.0, 5.0);
    let hero = world.spawn_with((at(0.0, 0.0), Stats::new()));
    assert_eq!(use_advert(&mut world, mill, "feed", hero), Ok(0));
    assert_eq!(used(&world, hero, mill), feeding(2.0));
    // Another object's advert by name: the old use ends before the new
    // one begins, at once.
    assert_eq!(use_advert(&mut world, table, "feed", hero), Ok(0));
    assert_eq!(used(&world, hero, mill), unused(2.0, None));
    assert_eq!(used(&world, hero, table), feeding(4.0));
    // The table's places dropped from Rust, as a built blueprint's are,
    // its work's entry with them: the status ends at the next step.
    release_object(&mut world, table);
    assert_eq!(reservation_of(&world, hero), None);
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, hero, table).1, Vec::<String>::new());
    // Its object gone: its status ends at the next step.
    assert_eq!(use_advert(&mut world, mill, "feed", hero), Ok(0));
    assert_eq!(used(&world, hero, mill), feeding(1.0));
    let dining = |world: &World| {
        world
            .get::<Effects>(hero)
            .map_or(0, |effects| effects.instances().count())
    };
    assert_eq!(dining(&world), 1);
    world.despawn(mill);
    step(&mut world, &mut schedule);
    assert_eq!(dining(&world), 0);
    assert_eq!(work_source_of(&world, hero), None);
    assert!(world.resource::<Reservations>().is_empty());
}

#[test]
fn a_use_replaced_on_its_own_object_ends_its_work() {
    let (mut world, mut schedule) = use_rig();
    let mill = mill(&mut world, 40.0, 3.0);
    let hero = world.spawn_with((at(0.0, 0.0), Stats::new()));
    assert_eq!(use_advert(&mut world, mill, "feed", hero), Ok(0));
    assert_eq!(used(&world, hero, mill), feeding(2.0));
    // Another advert of the mill by name: the user still holds a place on
    // it, and the work it did for `feed` ends all the same, at once.
    assert_eq!(use_advert(&mut world, mill, "look", hero), Ok(0));
    assert_eq!(used(&world, hero, mill), unused(2.0, Some("look")));
    assert_eq!(work_source_of(&world, hero), None);
    // Replaced from Rust by a plain reserve: at the next step.
    assert_eq!(use_advert(&mut world, mill, "feed", hero), Ok(0));
    assert_eq!(used(&world, hero, mill), feeding(1.0));
    assert_eq!(reserve(&mut world, mill, "look", hero), Some(0));
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, hero, mill), unused(1.0, Some("look")));
    assert_eq!(work_source_of(&world, hero), None);
}

#[test]
fn a_place_taken_again_by_reserve_ends_the_use_it_replaced() {
    let (mut world, mut schedule) = use_rig();
    let mill = mill(&mut world, 40.0, 3.0);
    let hero = world.spawn_with((at(0.0, 0.0), Stats::new()));
    assert_eq!(use_advert(&mut world, mill, "feed", hero), Ok(0));
    assert_eq!(used(&world, hero, mill), feeding(2.0));
    // The same place of the same advert, held anew: a place, not a use.
    assert_eq!(reserve(&mut world, mill, "feed", hero), Some(0));
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, hero, mill), unused(2.0, Some("feed")));
    assert_eq!(work_source_of(&world, hero), None);
    assert_eq!(world.resource::<Reservations>().len(), 1);
    step(&mut world, &mut schedule);
    assert_eq!(used(&world, hero, mill), unused(2.0, Some("feed")));
}

/// Cover squares the index tests hold and ask about: two that share a
/// cell, one beside them and one apart.
const SQUARES: [Square; 4] = [
    Square {
        col: 0,
        row: 0,
        k: 1,
    },
    Square {
        col: 0,
        row: 0,
        k: 2,
    },
    Square {
        col: 1,
        row: 1,
        k: 1,
    },
    Square {
        col: 4,
        row: 4,
        k: 2,
    },
];

/// An advert's place.
fn place(holder: Entity, object: Entity, advert: u16, place: u16) -> Held {
    Held {
        holder,
        object,
        advert,
        place,
        by_use: false,
        cover: None,
    }
}

/// A cover point's place.
fn cover(holder: Entity, placement: Entity, square: Square) -> Held {
    Held {
        holder,
        object: placement,
        advert: COVER,
        place: 0,
        by_use: false,
        cover: Some((square, Vec2::ZERO)),
    }
}

/// Every read over `holders` and `objects`, each with adverts 0 and 1 and
/// cover, against its scan; each read also checks itself.
fn reads_match(reservations: &Reservations, holders: &[Entity], objects: &[Entity]) {
    for &holder in holders {
        assert_eq!(reservations.of(holder), reservations.scan_of(holder));
    }
    for &object in objects {
        for advert in [0, 1, COVER] {
            for except in holders.iter().copied().map(Some).chain([None]) {
                assert_eq!(
                    reservations.count(object, advert, except),
                    reservations.scan_count(object, advert, except)
                );
            }
            for &holder in holders {
                for capacity in [0, 1, 3] {
                    assert_eq!(
                        reservations.free_place(object, advert, capacity, holder),
                        reservations.scan_free_place(object, advert, capacity, holder)
                    );
                }
            }
        }
        for &holder in holders {
            for square in SQUARES {
                assert_eq!(
                    reservations.cover_taken(object, square, holder),
                    reservations.scan_cover_taken(object, square, holder)
                );
            }
        }
    }
}

/// `count` entities with a transform.
fn entities(world: &mut World, count: usize) -> Vec<Entity> {
    (0..count).map(|_| someone(world)).collect()
}

#[test]
fn reservation_index_reads_equal_their_scans_after_each_writer() {
    let mut world = World::new();
    let holders = entities(&mut world, 6);
    let objects = entities(&mut world, 3);
    let mut reservations = Reservations::default();
    reads_match(&reservations, &holders, &objects);
    reservations.hold(place(holders[0], objects[0], 0, 0));
    reads_match(&reservations, &holders, &objects);
    reservations.hold(place(holders[1], objects[0], 0, 1));
    reservations.hold(place(holders[2], objects[0], 1, 0));
    reservations.hold(cover(holders[3], objects[1], SQUARES[0]));
    reservations.hold(cover(holders[4], objects[1], SQUARES[3]));
    reads_match(&reservations, &holders, &objects);
    assert_eq!(reservations.count(objects[0], 0, None), 2);
    assert_eq!(
        reservations.free_place(objects[0], 0, 3, holders[5]),
        Some(2)
    );
    assert!(reservations.cover_taken(objects[1], SQUARES[1], holders[5]));
    assert!(!reservations.cover_taken(objects[1], SQUARES[0], holders[3]));
    // A second hold replaces the holder's place.
    reservations.hold(place(holders[0], objects[2], 0, 0));
    reads_match(&reservations, &holders, &objects);
    assert_eq!(
        reservations.free_place(objects[0], 0, 3, holders[5]),
        Some(0)
    );
    assert!(reservations.drop_holder(holders[1]));
    assert!(!reservations.drop_holder(holders[1]));
    reads_match(&reservations, &holders, &objects);
    reservations.drop_object(objects[1]);
    reads_match(&reservations, &holders, &objects);
    assert_eq!(reservations.len(), 2);
    reservations.hold(place(holders[5], objects[0], 0, 0));
    let keep: Vec<bool> = (0..reservations.len()).map(|at| at % 2 == 0).collect();
    reservations.drop_unkept(&keep);
    reads_match(&reservations, &holders, &objects);
    assert_eq!(reservations.len(), 2);
    reservations.drop_every();
    reads_match(&reservations, &holders, &objects);
    assert!(reservations.is_empty());
}

#[test]
fn reservation_index_follows_the_writers_a_world_runs() {
    let (mut world, mut schedule) = rig();
    let benches = [bench(&mut world, 3), bench(&mut world, 2)];
    let users = entities(&mut world, 5);
    let check = |world: &World| reads_match(world.resource::<Reservations>(), &users, &benches);
    for (at, &user) in users.iter().enumerate() {
        reserve(&mut world, benches[at % 2], "rest", user).unwrap();
    }
    check(&world);
    // The stale pass: a holder gone.
    world.despawn(users[0]);
    step(&mut world, &mut schedule);
    check(&world);
    assert_eq!(world.resource::<Reservations>().len(), 4);
    release_object(&mut world, benches[1]);
    check(&world);
    assert_eq!(world.resource::<Reservations>().len(), 2);
    drop_every_place(&mut world);
    check(&world);
    assert!(world.resource::<Reservations>().is_empty());
}

#[test]
fn reservation_index_holds_over_a_seeded_run_of_holds_drops_and_stale_passes() {
    let mut world = World::new();
    let holders = entities(&mut world, 8);
    let objects = entities(&mut world, 4);
    let mut rng = crate::foundation::rng::KitRng::seeded(0x5eed);
    let mut pick = |len: usize| ((rng.unit() * len as f32) as usize).min(len - 1);
    let mut reservations = Reservations::default();
    let mut held = 0;
    for _ in 0..400 {
        let holder = holders[pick(holders.len())];
        let object = objects[pick(objects.len())];
        match pick(10) {
            // An advert's place, as `reserve_at` takes one.
            0..=3 => {
                let advert = u16::from(pick(2) == 1);
                let capacity = [1, 2, 3][pick(3)];
                if let Some(at) = reservations.free_place(object, advert, capacity, holder) {
                    reservations.hold(place(holder, object, advert, at));
                }
            }
            // A cover square, as `reserve_cover` takes one.
            4 | 5 => {
                let square = SQUARES[pick(SQUARES.len())];
                if !reservations.cover_taken(object, square, holder) {
                    reservations.hold(cover(holder, object, square));
                }
            }
            6 => {
                reservations.drop_holder(holder);
            }
            7 => {
                let keep: Vec<bool> = (0..reservations.len()).map(|_| pick(5) > 0).collect();
                reservations.drop_unkept(&keep);
            }
            8 => reservations.drop_object(object),
            _ => {
                if pick(10) == 0 {
                    reservations.drop_every();
                }
            }
        }
        held = held.max(reservations.len());
        reads_match(&reservations, &holders, &objects);
    }
    assert!(held >= 6, "the run held {held} places at most");
}

#[test]
fn reservation_index_keeps_a_gone_holders_place_beside_its_slots_new_holder() {
    let mut world = World::new();
    let holders = entities(&mut world, 3);
    let objects = entities(&mut world, 2);
    let mut reservations = Reservations::default();
    reservations.hold(place(holders[0], objects[0], 0, 0));
    reservations.hold(place(holders[1], objects[0], 0, 1));
    // The holder goes and its slot is reused before the stale pass.
    world.despawn(holders[0]);
    let reborn = someone(&mut world);
    assert_eq!(reborn.id(), holders[0].id(), "the slot is reused");
    assert_ne!(reborn, holders[0]);
    let all = [holders[0], holders[1], holders[2], reborn];
    reads_match(&reservations, &all, &objects);
    assert_eq!(reservations.of(reborn), None);
    let at = reservations.free_place(objects[0], 0, 3, reborn).unwrap();
    assert_eq!(at, 2);
    reservations.hold(place(reborn, objects[0], 0, at));
    reads_match(&reservations, &all, &objects);
    assert_eq!(reservations.of(holders[0]).map(|held| held.place), Some(0));
    assert_eq!(reservations.of(reborn).map(|held| held.place), Some(2));
    // The new holder moves, then the gone one's place drops.
    reservations.hold(place(reborn, objects[1], 0, 0));
    reads_match(&reservations, &all, &objects);
    assert!(reservations.drop_holder(holders[0]));
    reads_match(&reservations, &all, &objects);
    assert_eq!(
        reservations.of(reborn).map(|held| held.object),
        Some(objects[1])
    );
    // Both again, the gone one dropped first by the stale pass's writer.
    reservations.hold(place(holders[0], objects[0], 1, 0));
    reservations.hold(place(reborn, objects[0], 1, 1));
    reads_match(&reservations, &all, &objects);
    let keep: Vec<bool> = reservations
        .held
        .iter()
        .map(|held| held.holder != holders[0])
        .collect();
    reservations.drop_unkept(&keep);
    reads_match(&reservations, &all, &objects);
    assert!(reservations.drop_holder(reborn));
    assert!(!reservations.drop_holder(reborn));
    reads_match(&reservations, &all, &objects);
}

#[test]
fn reservation_index_finds_free_places_past_the_first_word() {
    let mut world = World::new();
    let holders = entities(&mut world, 140);
    let object = someone(&mut world);
    let mut reservations = Reservations::default();
    let check = |reservations: &Reservations| {
        for &holder in &holders[..4] {
            for capacity in [0, 1, 3, 63, 64, 65, 127, 128, 129, 130, 200] {
                assert_eq!(
                    reservations.free_place(object, 0, capacity, holder),
                    reservations.scan_free_place(object, 0, capacity, holder)
                );
            }
        }
        reads_match(reservations, &holders[..4], &[object]);
    };
    for &holder in &holders[..130] {
        let at = reservations.free_place(object, 0, 130, holder).unwrap();
        reservations.hold(place(holder, object, 0, at));
    }
    check(&reservations);
    assert_eq!(reservations.free_place(object, 0, 130, holders[135]), None);
    assert_eq!(
        reservations.free_place(object, 0, 131, holders[135]),
        Some(130)
    );
    assert_eq!(
        reservations.free_place(object, 0, 130, holders[70]),
        Some(70)
    );
    // Places freed in the second and the first word.
    assert!(reservations.drop_holder(holders[100]));
    check(&reservations);
    assert_eq!(
        reservations.free_place(object, 0, 130, holders[135]),
        Some(100)
    );
    assert_eq!(
        reservations.free_place(object, 0, 130, holders[70]),
        Some(70)
    );
    assert!(reservations.drop_holder(holders[5]));
    check(&reservations);
    assert_eq!(
        reservations.free_place(object, 0, 130, holders[135]),
        Some(5)
    );
    assert_eq!(reservations.free_place(object, 0, 130, holders[2]), Some(2));
    // A holder moved within the advert.
    reservations.hold(place(holders[2], object, 0, 100));
    check(&reservations);
    assert_eq!(
        reservations.free_place(object, 0, 130, holders[135]),
        Some(2)
    );
    reservations.drop_object(object);
    check(&reservations);
    assert!(reservations.is_empty());
}

/// The negative control: a holder taken out of the list alone, the index
/// left as it was, fails the reads' comparison.
#[test]
#[should_panic(expected = "reservation index")]
fn reservation_index_a_holder_dropped_from_the_list_alone_fails_the_comparison() {
    let mut world = World::new();
    let holders = entities(&mut world, 2);
    let mut reservations = Reservations::default();
    reservations.hold(place(holders[0], holders[1], 0, 0));
    reservations.held.retain(|held| held.holder != holders[0]);
    let _ = reservations.of(holders[0]);
}
