use super::*;
use crate::ai::mind::rethink;
use crate::ai::mind::tests::{insert_behaviour, insert_mind, object, rig, step, steps, walker};
use crate::ai::smart::{Advert, SmartObject, reservation_of};
use crate::items::inventory::{count_of, give};
use crate::sim::spaces::{Space, SpaceShape};
use crate::story::condition::Condition;
use crate::{Inventory, ItemsPlugin};
use serde_json::json;
use tungsten_core::physics::Position;
use tungsten_core::save::{self as saves, capture_world, restore_world};
use tungsten_core::{PrefabRegistry, Transform};

/// What a restore's spawns take.
#[derive(Debug, Clone, Copy)]
struct Restored;

/// The minds' rig with items and hauling: the log (stacks of 5, laid on
/// `log_pile`) and the stone (on `stone_pile`), their prefabs, the `near`
/// mind (the nearest advert by a 1,000 px falloff) and the `haul`
/// behaviour.
pub(crate) fn haul_rig() -> (World, Schedule) {
    let (mut world, mut schedule) = rig();
    let mut prefabs = PrefabRegistry::new();
    for (id, item) in [("log_pile", "log"), ("stone_pile", "stone")] {
        let prefab = json!({ "tag": id, "components": { "ground_item": { "item": item } } });
        prefabs.insert(id.to_owned(), serde_json::from_value(prefab).unwrap());
    }
    world.insert_resource(prefabs);
    ItemsPlugin.build(&mut schedule, &mut world);
    HaulingPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    for (id, base) in [
        (
            "log",
            json!({ "name": "Log", "icon": "log", "tags": ["item.log"], "stack": 5, "ground": "log_pile" }),
        ),
        (
            "stone",
            json!({ "name": "Stone", "icon": "stone", "tags": ["item.stone"], "ground": "stone_pile" }),
        ),
    ] {
        let base: ItemBase = serde_json::from_value(base).unwrap();
        world.resource_mut::<DataRegistry>().insert(id, base);
    }
    insert_mind(
        &mut world,
        "near",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
    insert_behaviour(
        &mut world,
        "haul",
        json!({ "steps": [{ "go": "spot" }, { "pick_up": {} }, { "go": "drop" }, { "drop": {} }] }),
    );
    (world, schedule)
}

/// A stockpile over `rect` accepting the items tagged all of `accepts`.
pub(crate) fn stockpile(world: &mut World, rect: [f32; 4], accepts: &[&str]) -> Entity {
    world.spawn_with((
        Space::new(SpaceShape::Rect(rect)),
        Stockpile::new(TagFilter::new().all(accepts.iter().copied())),
    ))
}

/// The advert a haulable item offers: its haul while it is not stored,
/// tagged with its job.
pub(crate) fn haul_advert() -> Advert {
    let unstored: Condition =
        serde_json::from_value(json!({ "tags": { "none": ["hauling.stored"] } })).unwrap();
    Advert::new("haul", "haul")
        .with_tags(["job.haul"])
        .with_when(unstored)
}

/// `count` of `base` lying at `at`, offering its haul.
pub(crate) fn lying(world: &mut World, at: Vec2, base: &str, count: u32) -> Entity {
    world.spawn_with((
        Position(at),
        GroundItem::new(Item::new(base).with_count(count)),
        SmartObject::new([haul_advert()]),
    ))
}

fn stored(world: &World, entity: Entity) -> bool {
    world
        .get::<Tags>(entity)
        .is_some_and(|tags| tags.has(HAULING_STORED))
}

fn cells(world: &World, pile: Entity) -> Vec<(u32, Vec2)> {
    Pile::of(world, pile).unwrap().cells().collect()
}

/// The ground items lying, but those leaving: each one's base, count and
/// point.
fn ground(world: &World) -> Vec<(String, u32, Vec2)> {
    let mut lying: Vec<(String, u32, Vec2)> = world
        .query::<(Entity, &GroundItem)>()
        .filter(|&(entity, _)| !leaving(world, entity))
        .map(|(entity, ground)| {
            (
                ground.item().base().to_owned(),
                ground.item().count(),
                centre_of(world, entity).unwrap(),
            )
        })
        .collect();
    lying.sort_by(|a, b| a.2.x.total_cmp(&b.2.x).then(a.2.y.total_cmp(&b.2.y)));
    lying
}

fn held(world: &World) -> Vec<Haul> {
    world.resource::<Hauls>().held.clone()
}

#[test]
fn a_rectangles_cells_are_the_squares_whose_centres_it_holds() {
    let (mut world, _) = haul_rig();
    let yard = stockpile(&mut world, [0.0, 0.0, 96.0, 64.0], &["item.log"]);
    let centres = [(16.0, 16.0), (48.0, 16.0), (80.0, 16.0)]
        .into_iter()
        .chain([(16.0, 48.0), (48.0, 48.0), (80.0, 48.0)]);
    let expected: Vec<(u32, Vec2)> = (0..).zip(centres.map(|(x, y)| Vec2::new(x, y))).collect();
    assert_eq!(cells(&world, yard), expected);
    // A side past whole cells leaves the last square's centre outside.
    let narrow = stockpile(&mut world, [0.0, 0.0, 100.0, 32.0], &["item.log"]);
    assert_eq!(cells(&world, narrow).len(), 3);
    world.insert(
        yard,
        Stockpile::new(TagFilter::new().all(["item.log"])).with_cell(48.0),
    );
    assert_eq!(
        cells(&world, yard),
        [(0, Vec2::new(24.0, 24.0)), (1, Vec2::new(72.0, 24.0))],
        "48 px cells: the second row's centres lie below it"
    );
    let pile = Pile::of(&world, yard).unwrap();
    assert_eq!(pile.cell_at(Vec2::new(60.0, 10.0)), Some(1));
    assert_eq!(pile.cell_at(Vec2::new(60.0, 60.0)), None);
    assert_eq!(pile.cell_at(Vec2::new(-1.0, 10.0)), None);
    let bare = world.spawn_with((Stockpile::new(TagFilter::new()),));
    assert!(Pile::of(&world, bare).is_none(), "no space, no cells");
}

#[test]
fn a_polygons_cells_are_the_squares_whose_centres_it_holds() {
    let (mut world, _) = haul_rig();
    let wedge = world.spawn_with((
        Space::new(SpaceShape::Polygon(vec![
            [0.0, 0.0],
            [100.0, 0.0],
            [0.0, 100.0],
        ])),
        Stockpile::new(TagFilter::new()),
    ));
    let indices: Vec<u32> = cells(&world, wedge).into_iter().map(|(i, _)| i).collect();
    assert_eq!(indices, [0, 1, 2, 4, 5, 8], "four a side, under the slope");
    let pile = Pile::of(&world, wedge).unwrap();
    assert_eq!(pile.cell_at(Vec2::new(20.0, 90.0)), Some(8));
    assert_eq!(pile.cell_at(Vec2::new(90.0, 90.0)), None);
}

#[test]
fn an_item_in_an_accepting_cell_is_tagged_stored_and_cleared_elsewhere() {
    let (mut world, mut schedule) = haul_rig();
    let yard = stockpile(&mut world, [0.0, 0.0, 64.0, 32.0], &["item.log"]);
    let log = lying(&mut world, Vec2::new(16.0, 16.0), "log", 1);
    let stone = lying(&mut world, Vec2::new(48.0, 16.0), "stone", 1);
    let outside = lying(&mut world, Vec2::new(100.0, 16.0), "log", 1);
    step(&mut world, &mut schedule);
    assert!(stored(&world, log));
    assert!(!stored(&world, stone), "the yard takes logs");
    assert!(!stored(&world, outside));
    world.get_mut::<Position>(log).unwrap().0 = Vec2::new(100.0, 40.0);
    step(&mut world, &mut schedule);
    assert!(!stored(&world, log), "cleared where no cell takes it");
    world.get_mut::<Position>(log).unwrap().0 = Vec2::new(16.0, 16.0);
    step(&mut world, &mut schedule);
    assert!(stored(&world, log));
    world.despawn(yard);
    step(&mut world, &mut schedule);
    assert!(!stored(&world, log), "a stockpile gone, its tags go");
}

#[test]
fn a_pick_up_reserves_the_nearest_free_cell_that_accepts_its_item() {
    let (mut world, _) = haul_rig();
    // A nearer stockpile for stones, then one for logs.
    stockpile(&mut world, [40.0, 0.0, 32.0, 32.0], &["item.stone"]);
    let yard = stockpile(&mut world, [100.0, 0.0, 64.0, 32.0], &["item.log"]);
    let hauler = world.spawn_with((Position(Vec2::ZERO),));
    let log = lying(&mut world, Vec2::new(0.0, 16.0), "log", 1);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    assert_eq!(
        held(&world),
        [Haul {
            holder: hauler,
            stockpile: yard,
            cell: 0
        }]
    );
    assert_eq!(drop_point(&world, hauler), Some(Vec2::new(116.0, 16.0)));
    assert!(!world.has::<GroundItem>(log), "the item left the ground");
    assert!(leaving(&world, log), "its entity goes with the step");
    assert_eq!(
        pick_up(&mut world, hauler, log),
        Err("already carrying"),
        "one cargo at a time"
    );
}

#[test]
fn with_no_free_cell_a_pick_up_fails_and_its_item_stays() {
    let (mut world, _) = haul_rig();
    stockpile(&mut world, [0.0, 0.0, 32.0, 32.0], &["item.log"]);
    lying(&mut world, Vec2::new(16.0, 16.0), "log", 5);
    let hauler = world.spawn_with((Position(Vec2::ZERO),));
    let log = lying(&mut world, Vec2::new(80.0, 16.0), "log", 1);
    assert_eq!(
        pick_up(&mut world, hauler, log),
        Err("no free cell"),
        "the one cell's stack is full"
    );
    let stone = lying(&mut world, Vec2::new(80.0, 48.0), "stone", 1);
    assert_eq!(
        pick_up(&mut world, hauler, stone),
        Err("no free cell"),
        "no stockpile takes stones"
    );
    assert!(world.has::<GroundItem>(log) && !leaving(&world, log));
    assert!(!world.has::<Hauling>(hauler));
    assert!(held(&world).is_empty());
}

#[test]
fn an_item_lying_in_a_cell_that_accepts_it_stays() {
    let (mut world, _) = haul_rig();
    stockpile(&mut world, [0.0, 0.0, 64.0, 32.0], &["item.log"]);
    let hauler = world.spawn_with((Position(Vec2::new(16.0, 80.0)),));
    // Laid there this step, before a pass tags it.
    let log = lying(&mut world, Vec2::new(16.0, 16.0), "log", 1);
    assert!(!stored(&world, log));
    assert_eq!(pick_up(&mut world, hauler, log), Err("stored"));
    assert!(world.has::<GroundItem>(log) && !leaving(&world, log));
    assert!(!world.has::<Hauling>(hauler));
    assert!(held(&world).is_empty());
}

#[test]
fn two_haulers_reserve_two_cells() {
    let (mut world, _) = haul_rig();
    let yard = stockpile(&mut world, [0.0, 0.0, 64.0, 32.0], &["item.log"]);
    let [first, second] = [0.0, 1.0].map(|x| world.spawn_with((Position(Vec2::new(x, 80.0)),)));
    let logs = [0.0, 1.0].map(|x| lying(&mut world, Vec2::new(16.0 + x, 80.0), "log", 1));
    assert_eq!(pick_up(&mut world, first, logs[0]), Ok(()));
    assert_eq!(pick_up(&mut world, second, logs[1]), Ok(()));
    let cells: Vec<(Entity, Entity, u32)> = held(&world)
        .iter()
        .map(|haul| (haul.holder, haul.stockpile, haul.cell))
        .collect();
    assert_eq!(cells, [(first, yard, 0), (second, yard, 1)]);
    assert_eq!(drop_cargo(&mut world, second), Ok(()));
    assert_eq!(drop_cargo(&mut world, first), Ok(()));
    assert_eq!(
        ground(&world),
        [
            ("log".to_owned(), 1, Vec2::new(16.0, 16.0)),
            ("log".to_owned(), 1, Vec2::new(48.0, 16.0)),
        ]
    );
}

#[test]
fn the_cargo_rides_in_hauling_and_no_bag_changes() {
    let (mut world, _) = haul_rig();
    stockpile(&mut world, [0.0, 0.0, 32.0, 32.0], &["item.log"]);
    let hauler = world.spawn_with((Position(Vec2::new(0.0, 80.0)), Inventory::new(4)));
    give(&mut world, hauler, "log", 2);
    let bag = world.get::<Inventory>(hauler).unwrap().clone();
    let log = lying(&mut world, Vec2::new(40.0, 80.0), "log", 3);
    let item = world.get::<GroundItem>(log).unwrap().item().clone();
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    assert_eq!(world.get::<Hauling>(hauler).map(Hauling::item), Some(&item));
    assert_eq!(
        world.get::<Inventory>(hauler),
        Some(&bag),
        "the bag as it was"
    );
    assert_eq!(count_of(&world, hauler, "log"), 2);
    assert_eq!(drop_cargo(&mut world, hauler), Ok(()));
    assert_eq!(world.get::<Inventory>(hauler), Some(&bag));
    assert_eq!(
        ground(&world),
        [("log".to_owned(), 3, Vec2::new(16.0, 16.0))]
    );
}

#[test]
fn a_drop_lays_the_cargo_at_its_cells_centre_stored_at_once() {
    let (mut world, _) = haul_rig();
    let yard = stockpile(&mut world, [0.0, 0.0, 64.0, 64.0], &["item.log"]);
    let hauler = world.spawn_with((Position(Vec2::new(200.0, 200.0)),));
    let log = lying(&mut world, Vec2::new(100.0, 16.0), "log", 1);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    assert_eq!(held(&world)[0].cell, 1, "the cell nearest the item");
    assert_eq!(drop_cargo(&mut world, hauler), Ok(()));
    let laid: Vec<Entity> = world
        .query::<(Entity, &GroundItem)>()
        .map(|(entity, _)| entity)
        .collect();
    assert_eq!(laid.len(), 1);
    assert_eq!(
        world.get::<Transform>(laid[0]).unwrap().position,
        Vec2::new(48.0, 16.0),
        "its base's ground prefab, at the cell's centre"
    );
    assert!(stored(&world, laid[0]), "before any pass");
    assert!(!world.has::<Hauling>(hauler));
    assert!(held(&world).is_empty(), "the cell let go");
    assert_eq!(drop_cargo(&mut world, hauler), Err("no cargo"));
    let _ = yard;
}

#[test]
fn an_equal_stack_with_room_takes_the_cargo_and_a_taken_cell_refuses_it() {
    let (mut world, _) = haul_rig();
    stockpile(&mut world, [0.0, 0.0, 64.0, 32.0], &["item.log"]);
    let stack = lying(&mut world, Vec2::new(16.0, 16.0), "log", 2);
    let hauler = world.spawn_with((Position(Vec2::new(16.0, 80.0)),));
    let log = lying(&mut world, Vec2::new(16.0, 80.0), "log", 1);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    assert_eq!(held(&world)[0].cell, 0, "onto the stack");
    assert_eq!(drop_cargo(&mut world, hauler), Ok(()));
    assert_eq!(world.get::<GroundItem>(stack).unwrap().item().count(), 3);
    assert_eq!(ground(&world).len(), 1, "no second stack");
    // A stone dropped into the reserved cell takes it.
    let other = lying(&mut world, Vec2::new(48.0, 80.0), "log", 1);
    assert_eq!(pick_up(&mut world, hauler, other), Ok(()));
    let cell = held(&world)[0].cell;
    let centre = Pile::of(&world, held(&world)[0].stockpile)
        .unwrap()
        .centre(cell)
        .unwrap();
    lying(&mut world, centre, "stone", 1);
    assert_eq!(drop_cargo(&mut world, hauler), Err("cell taken"));
    assert!(world.has::<Hauling>(hauler), "unchanged");
}

#[test]
fn any_equal_stack_with_room_in_a_cell_takes_the_cargo() {
    let (mut world, _) = haul_rig();
    stockpile(&mut world, [0.0, 0.0, 32.0, 32.0], &["item.log"]);
    // A stone, the first by entity, beside a log stack with room.
    lying(&mut world, Vec2::new(10.0, 10.0), "stone", 1);
    let stack = lying(&mut world, Vec2::new(20.0, 20.0), "log", 2);
    let hauler = world.spawn_with((Position(Vec2::new(16.0, 80.0)),));
    let log = lying(&mut world, Vec2::new(16.0, 80.0), "log", 1);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()), "the cell is free");
    assert_eq!(drop_cargo(&mut world, hauler), Ok(()));
    assert_eq!(world.get::<GroundItem>(stack).unwrap().item().count(), 3);
}

#[test]
fn a_cell_its_stockpile_lost_fails_the_drop() {
    let (mut world, _) = haul_rig();
    let yard = stockpile(&mut world, [100.0, 0.0, 64.0, 32.0], &["item.log"]);
    let hauler = world.spawn_with((Position(Vec2::new(200.0, 16.0)),));
    let log = lying(&mut world, Vec2::new(200.0, 16.0), "log", 1);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    assert_eq!(held(&world)[0].cell, 1, "the nearer cell");
    // The space shrinks to its first cell, then to no width at all.
    for rect in [[100.0, 0.0, 32.0, 32.0], [100.0, 0.0, 0.0, 32.0]] {
        world.insert(yard, Space::new(SpaceShape::Rect(rect)));
        assert_eq!(drop_point(&world, hauler), None, "{rect:?}");
        assert_eq!(drop_cargo(&mut world, hauler), Err("no cell"), "{rect:?}");
    }
    assert!(world.has::<Hauling>(hauler), "unchanged");
}

#[test]
fn a_hauler_leaving_play_lays_its_cargo_before_it_goes() {
    let (mut world, mut schedule) = haul_rig();
    stockpile(&mut world, [100.0, 0.0, 32.0, 32.0], &["item.log"]);
    let hauler = world.spawn_with((Position(Vec2::new(10.0, 20.0)),));
    let log = lying(&mut world, Vec2::new(0.0, 16.0), "log", 2);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    step(&mut world, &mut schedule);
    assert!(world.has::<Hauling>(hauler), "it carries on");
    // Ended as a death ends it: the step's despawn takes it.
    end(&mut world, hauler, "test");
    step(&mut world, &mut schedule);
    assert!(!world.is_alive(hauler));
    assert!(held(&world).is_empty(), "its cell let go");
    assert_eq!(
        ground(&world),
        [("log".to_owned(), 2, Vec2::new(10.0, 20.0))]
    );
}

#[test]
fn a_break_lays_the_cargo_where_its_hauler_stands() {
    let (mut world, mut schedule) = haul_rig();
    stockpile(&mut world, [300.0, -16.0, 32.0, 32.0], &["item.log"]);
    lying(&mut world, Vec2::new(40.0, 0.0), "log", 1);
    let tobin = walker(&mut world, Vec2::ZERO, "near");
    for _ in 0..300 {
        step(&mut world, &mut schedule);
        if world.has::<Hauling>(tobin) {
            break;
        }
    }
    assert!(world.has::<Hauling>(tobin), "it picked the log up");
    steps(&mut world, &mut schedule, 30);
    assert!(world.has::<Hauling>(tobin), "on its way to the yard");
    let at = centre_of(&world, tobin).unwrap();
    assert!(at.x > 50.0, "{at}");
    assert!(rethink(&mut world, tobin));
    step(&mut world, &mut schedule);
    assert!(!world.has::<Hauling>(tobin));
    assert!(held(&world).is_empty(), "its cell let go");
    assert_eq!(ground(&world), [("log".to_owned(), 1, at)]);
}

#[test]
fn a_restore_lays_every_cargo_at_its_holder() {
    let (mut world, _) = haul_rig();
    stockpile(&mut world, [100.0, 0.0, 32.0, 32.0], &["item.log"]);
    let hauler = world.spawn_with((Position(Vec2::new(10.0, 20.0)),));
    saves::name(&mut world, hauler, None, "hauler").unwrap();
    let log = lying(&mut world, Vec2::new(0.0, 16.0), "log", 2);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    let saved = capture_world(&world).unwrap();
    assert!(
        serde_json::to_string(&saved)
            .unwrap()
            .contains("\"hauling\""),
        "the cargo is saved"
    );
    restore_world(&mut world, &saved, &(Restored,)).unwrap();
    assert!(!world.has::<Hauling>(hauler));
    assert!(held(&world).is_empty());
    assert_eq!(
        ground(&world),
        [("log".to_owned(), 2, Vec2::new(10.0, 20.0))],
        "laid at its holder's feet"
    );
}

#[test]
fn a_version_1_cargo_loads_and_version_3_is_refused() {
    let named = || {
        let (mut world, schedule) = haul_rig();
        stockpile(&mut world, [100.0, 0.0, 32.0, 32.0], &["item.log"]);
        let hauler = world.spawn_with((Position(Vec2::new(10.0, 20.0)),));
        saves::name(&mut world, hauler, None, "hauler").unwrap();
        (world, schedule, hauler)
    };
    let (mut world, _, hauler) = named();
    let log = lying(&mut world, Vec2::new(0.0, 16.0), "log", 2);
    assert_eq!(pick_up(&mut world, hauler, log), Ok(()));
    let written = serde_json::to_value(capture_world(&world).unwrap()).unwrap();
    assert_eq!(written["versions"]["components"][CARGO], json!(2));
    let at = |version: u32| -> saves::WorldSave {
        let mut edited = written.clone();
        edited["versions"]["components"][CARGO] = json!(version);
        serde_json::from_value(edited).unwrap()
    };
    let (mut loaded, ..) = named();
    restore_world(&mut loaded, &at(1), &(Restored,)).unwrap();
    assert_eq!(
        ground(&loaded),
        [("log".to_owned(), 2, Vec2::new(10.0, 20.0))],
        "version 1's cargo, laid at its holder's feet"
    );
    let (mut refused, ..) = named();
    assert!(
        restore_world(&mut refused, &at(3), &(Restored,)).is_err(),
        "a newer build's"
    );
}

#[test]
fn a_blueprint_takes_only_what_it_still_needs() {
    use crate::sim::construction::Blueprint;
    let (mut world, _) = haul_rig();
    let yard = stockpile(&mut world, [200.0, 0.0, 64.0, 32.0], &["item.log"]);
    let logs = TagFilter::new().all(["item.log"]);
    let wall = world.spawn_with((
        Position(Vec2::new(100.0, 0.0)),
        Blueprint::new("walls", "rock").with_need(logs, 2),
    ));
    let [ann, bo, cy] = [0.0, 40.0, 80.0].map(|y| world.spawn_with((Position(Vec2::new(0.0, y)),)));
    let three = lying(&mut world, Vec2::new(0.0, 16.0), "log", 3);
    let one = lying(&mut world, Vec2::new(0.0, 48.0), "log", 1);
    let stone = lying(&mut world, Vec2::new(0.0, 64.0), "stone", 1);
    // Before any cell: as much as the wall lacks, the rest left lying.
    assert_eq!(pick_up(&mut world, ann, three), Ok(()));
    assert_eq!(
        world.resource::<Hauls>().deliveries,
        [Delivery {
            holder: ann,
            blueprint: wall,
            need: 0,
            count: 2
        }],
        "two of its three"
    );
    assert_eq!(world.get::<Hauling>(ann).unwrap().item.count(), 2);
    assert_eq!(
        ground(&world),
        [
            ("log".to_owned(), 1, Vec2::new(0.0, 16.0)),
            ("log".to_owned(), 1, Vec2::new(0.0, 48.0)),
            ("stone".to_owned(), 1, Vec2::new(0.0, 64.0))
        ],
        "the rest where it lay"
    );
    // The wall's need on the way, the next log goes to the yard.
    assert_eq!(pick_up(&mut world, bo, one), Ok(()));
    assert_eq!(
        held(&world),
        [Haul {
            holder: bo,
            stockpile: yard,
            cell: 0
        }]
    );
    assert_eq!(
        pick_up(&mut world, cy, stone),
        Err("no free cell"),
        "it takes no stone"
    );
    assert_eq!(drop_point(&world, ann), Some(Vec2::new(100.0, 0.0)));
    assert_eq!(drop_cargo(&mut world, ann), Ok(()));
    assert_eq!(world.get::<Blueprint>(wall).unwrap().delivered(0), 2);
    assert_eq!(
        ground(&world),
        [
            ("log".to_owned(), 1, Vec2::new(0.0, 16.0)),
            ("stone".to_owned(), 1, Vec2::new(0.0, 64.0))
        ],
        "all it carried taken in"
    );
    assert!(world.resource::<Hauls>().deliveries.is_empty());
    // Met, it takes no more.
    let more = lying(&mut world, Vec2::new(0.0, 16.0), "log", 1);
    assert_eq!(pick_up(&mut world, cy, more), Ok(()));
    assert_eq!(held(&world)[1].stockpile, yard);
}

#[test]
fn a_delivery_whose_need_shrank_on_the_way_lays_its_rest_at_its_holder() {
    use crate::sim::construction::Blueprint;
    let (mut world, _) = haul_rig();
    let logs = TagFilter::new().all(["item.log"]);
    let wall = world.spawn_with((
        Position(Vec2::new(100.0, 0.0)),
        Blueprint::new("walls", "rock").with_need(logs, 2),
    ));
    let ann = world.spawn_with((Position(Vec2::new(90.0, 4.0)),));
    let two = lying(&mut world, Vec2::new(0.0, 16.0), "log", 2);
    assert_eq!(pick_up(&mut world, ann, two), Ok(()));
    // A log from elsewhere: the wall lacks one now.
    world.get_mut::<Blueprint>(wall).unwrap().deliver(0, 1);
    assert_eq!(drop_cargo(&mut world, ann), Ok(()));
    assert_eq!(world.get::<Blueprint>(wall).unwrap().delivered(0), 2);
    assert_eq!(
        ground(&world),
        [("log".to_owned(), 1, Vec2::new(90.0, 4.0))],
        "laid at its holder's feet"
    );
}

#[test]
fn a_delivery_of_a_hauler_gone_with_no_stockpile_is_let_go() {
    use crate::sim::construction::Blueprint;
    // One wall needing 2 logs and no stockpile; a hauler picks both up and
    // is despawned by the game, not by the kit's despawn.
    let (mut world, mut schedule) = haul_rig();
    let logs = TagFilter::new().all(["item.log"]);
    let wall = world.spawn_with((
        Position(Vec2::new(100.0, 0.0)),
        Blueprint::new("walls", "rock").with_need(logs, 2),
    ));
    let ann = world.spawn_with((Position(Vec2::ZERO),));
    let two = lying(&mut world, Vec2::new(0.0, 16.0), "log", 2);
    assert_eq!(pick_up(&mut world, ann, two), Ok(()));
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<Hauls>().on_the_way(wall, 0, None), 2);
    world.despawn(ann);
    steps(&mut world, &mut schedule, 3);
    // The wall still lacks both: the next logs are its.
    let bo = world.spawn_with((Position(Vec2::new(0.0, 40.0)),));
    let more = lying(&mut world, Vec2::new(0.0, 16.0), "log", 2);
    assert_eq!(
        pick_up(&mut world, bo, more),
        Ok(()),
        "its hauler gone, the wall's need is offered again: {} still counted on the way",
        world.resource::<Hauls>().on_the_way(wall, 0, None)
    );
}

#[test]
fn set_priority_replaces_its_line_and_never_disqualifies() {
    let (mut world, mut schedule) = haul_rig();
    insert_behaviour(
        &mut world,
        "idle",
        json!({ "steps": [{ "wait": "rethink" }] }),
    );
    let log = lying(&mut world, Vec2::new(40.0, 0.0), "log", 1);
    let bench = object(
        &mut world,
        Vec2::new(-120.0, 0.0),
        vec![Advert::new("work", "idle").with_tags(["job.work"])],
    );
    let tobin = walker(&mut world, Vec2::ZERO, "near");
    world.insert(tobin, Stats::new());
    assert!(set_priority(&mut world, tobin, "haul", Priority::High));
    assert!(set_priority(&mut world, tobin, "haul", Priority::Top));
    let lines: Vec<(String, String, Modifier)> = world
        .get::<Stats>(tobin)
        .unwrap()
        .lines()
        .map(|(stat, source, line)| (stat.to_owned(), source.to_owned(), line.modifier()))
        .collect();
    assert_eq!(
        lines,
        [(
            "weight".to_owned(),
            "priority.haul".to_owned(),
            Modifier::Mul(8.0)
        )],
        "the earlier line replaced"
    );
    step(&mut world, &mut schedule);
    assert_eq!(reservation_of(&world, tobin).unwrap().object(), log);
    assert!(set_priority(&mut world, tobin, "haul", Priority::Never));
    rethink(&mut world, tobin);
    step(&mut world, &mut schedule);
    assert_eq!(
        reservation_of(&world, tobin).unwrap().object(),
        bench,
        "never the haul, nearer as it is"
    );
    assert!(!set_priority(&mut world, tobin, "Haul", Priority::Top));
    let bare = world.spawn();
    assert!(!set_priority(&mut world, bare, "haul", Priority::Top));
    let lost = world.spawn_with((Stats::new(), Mind::new("unknown")));
    assert!(
        !set_priority(&mut world, lost, "haul", Priority::Top),
        "a mind the data lacks"
    );
    assert_eq!(world.get::<Stats>(lost).unwrap().lines().count(), 0);
    assert_eq!(Priority::Normal.factor(), 2.0);
    assert_eq!(Priority::Low.factor(), 1.0);
}
