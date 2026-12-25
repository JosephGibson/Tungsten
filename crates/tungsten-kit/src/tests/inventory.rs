use serde_json::{Value, json};
use tungsten_core::save::{self as saves, capture_world, restore_world};
use tungsten_core::{
    CommandBuffer, EventQueue, Plugin, PluginSet, PrefabRegistry, Schedule, Stage, Time,
};

use super::*;
use crate::damage::defense::Resist;
use crate::damage::effects::{
    Applied, Effect, EffectApplied, EffectExpired, EffectInstance, EffectRequest, Effects,
};
use crate::foundation::lines::{Line, Per};
use crate::foundation::stats::{Modifier, Stats};
use crate::foundation::tags::{TagFilter, Tags};
use crate::foundation::trace::KitTrace;
use crate::items::affix::Affix;
use crate::items::item::RolledAffix;
use crate::lifecycle::ended::Despawning;
use crate::react::counters::Counters;
use crate::sim::{Body, BodyPlan};
use crate::{Health, KitPlugins, TagsPlugin};

/// What a restore's spawns take.
#[derive(Debug, Clone, Copy)]
struct Restored;

const TAGS: [&str; 8] = [
    "status.ringed",
    "status.hooded",
    "item.ring",
    "item.hood",
    "skill.spell",
    "damage.fire",
    "team.player",
    "team.ally",
];

fn rig() -> (World, Schedule) {
    rig_without(&[])
}

/// [`rig`] with the bases `skip` names left out of the data.
fn rig_without(skip: &[&str]) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    let mut schedule = Schedule::new();
    let plugins: PluginSet = KitPlugins::set()
        .without::<TagsPlugin>()
        .with(TagsPlugin::new().with_tags(TAGS));
    plugins.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "damage.fire": {} })).unwrap();
    world.resource_mut::<DataRegistry>().insert("types", types);
    for (id, base) in [
        (
            "oil_flask",
            json!({ "name": "Oil Flask", "icon": "flask", "stack": 5,
            "use": [{ "counter": { "name": "oil", "add": 10 } }] }),
        ),
        (
            "ring",
            json!({ "name": "Ring", "icon": "ring", "tags": ["item.ring"], "slot": "ring",
            "grant": ["status.ringed"],
            "implicit": [{ "stat": "damage", "modifier": { "add": 2 } }] }),
        ),
        (
            "hood",
            json!({ "name": "Hood", "icon": "hood", "tags": ["item.hood"], "slot": "hood",
            "requires": { "counter": { "name": "trust", "min": 3 } },
            "grant": ["status.hooded"],
            "implicit": [{ "resist": "damage.fire", "modifier": { "add": -0.1 } }] }),
        ),
        (
            "wand",
            json!({ "name": "Wand", "icon": "wand", "slot": "hand",
            "implicit": [
                { "added": { "damage.fire": [1, 3] }, "with": { "all": ["skill.spell"] } },
                { "stat": "damage", "modifier": { "pct": 0.5 }, "with": { "all": ["skill.spell"] } }
            ],
            "weapon": { "damage": { "damage.fire": [2, 4] }, "use_time": 1 } }),
        ),
        (
            "potion",
            json!({ "name": "Potion", "icon": "potion", "stack": 5,
            "use": [{ "counter": { "name": "healed", "add": 1 } }] }),
        ),
        (
            "shard",
            json!({ "name": "Shard", "icon": "shard", "stack": 10 }),
        ),
        (
            "gift",
            json!({ "name": "Gift", "icon": "gift",
            "use": [{ "give": { "item": "shard" } }] }),
        ),
    ] {
        if skip.contains(&id) {
            continue;
        }
        let base: ItemBase = serde_json::from_value(base).unwrap_or_else(|e| panic!("{id}: {e}"));
        world.resource_mut::<DataRegistry>().insert(id, base);
    }
    let bright: Affix = serde_json::from_value(json!({
        "kind": "prefix", "group": "bright",
        "tiers": [{ "level": 1, "weight": 1, "values": [[1, 10]] }],
        "lines": [{ "stat": "damage", "modifier": { "add": { "value": 0 } } }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("bright", bright);
    (world, schedule)
}

fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

/// A bag of `cells` with two ring slots, a head and a hand, on a holder
/// with stats, resistances, tags, counters and abilities.
fn bag(cells: u32) -> Inventory {
    Inventory::new(cells)
        .with_slot("ring_1", "ring")
        .with_slot("ring_2", "ring")
        .with_slot("head", "hood")
        .with_slot("hand", "hand")
}

fn holder(world: &mut World, inventory: Inventory) -> Entity {
    world.spawn_with((
        inventory,
        Stats::new().with(Stats::DAMAGE, 10.0),
        Resist::new(),
        Tags::new(["team.player"]),
        Counters::new(),
        crate::Abilities::new(),
    ))
}

/// Each cell as (base, count), `-` for an empty one.
fn cells(world: &World, holder: Entity) -> Vec<(String, u32)> {
    inventory(world, holder)
        .unwrap()
        .cells()
        .map(|cell| {
            cell.map_or(("-".to_owned(), 0), |item| {
                (item.base().to_owned(), item.count())
            })
        })
        .collect()
}

fn row(base: &str, count: u32) -> (String, u32) {
    (base.to_owned(), count)
}

fn empty() -> (String, u32) {
    row("-", 0)
}

fn damage_of(world: &World, holder: Entity) -> f32 {
    world
        .get::<Stats>(holder)
        .unwrap()
        .get(Stats::DAMAGE)
        .unwrap()
}

fn statuses(world: &World, holder: Entity) -> usize {
    world
        .get::<Effects>(holder)
        .map_or(0, |effects| effects.instances().count())
}

#[test]
fn give_stacks_then_fills_the_first_empty_cells() {
    let (mut world, _) = rig();
    let warden = holder(
        &mut world,
        bag(4).with_item(Item::new("oil_flask").with_count(3)),
    );
    assert_eq!(give(&mut world, warden, "oil_flask", 4), 4);
    assert_eq!(
        cells(&world, warden),
        [row("oil_flask", 5), row("oil_flask", 2), empty(), empty()]
    );
    // A stack of another level or rarity is no stack of a plain one.
    let magic = Item::new("oil_flask").with_rarity("magic");
    give_item(&mut world, warden, magic).unwrap();
    assert_eq!(give(&mut world, warden, "oil_flask", 3), 3);
    assert_eq!(
        cells(&world, warden),
        [
            row("oil_flask", 5),
            row("oil_flask", 5),
            row("oil_flask", 1),
            empty()
        ],
        "the plain stack took three, the magic flask none"
    );
    let uids: Vec<u32> = inventory(&world, warden)
        .unwrap()
        .cells()
        .flatten()
        .map(Item::uid)
        .collect();
    assert_eq!(
        uids,
        [0, 1, 2],
        "a spawn's item has none; each new one the next"
    );
    assert_eq!(world.resource::<ItemLedger>().next_uid(), 3);
    assert_eq!(give(&mut world, warden, "no_such_base", 1), 0);
}

#[test]
fn a_full_bag_gives_what_fits_and_give_item_hands_it_back() {
    let (mut world, _) = rig();
    let warden = holder(&mut world, bag(2).with_item(Item::new("ring")));
    assert_eq!(
        give(&mut world, warden, "oil_flask", 7),
        5,
        "one empty cell, a stack of 5"
    );
    assert_eq!(cells(&world, warden), [row("ring", 1), row("oil_flask", 5)]);
    let charmed = Item::new("ring").with_affix(RolledAffix::new("bright", 1, [4.0]));
    let back = give_item(&mut world, warden, charmed.clone()).unwrap_err();
    assert_eq!(back, charmed, "handed back whole");
    assert_eq!(
        cells(&world, warden),
        [row("ring", 1), row("oil_flask", 5)],
        "unchanged"
    );
    // Three flasks onto a full stack do not fit either.
    let flasks = Item::new("oil_flask").with_count(3);
    assert!(give_item(&mut world, warden, flasks).is_err());
    take(&mut world, warden, "oil_flask", 4);
    give_item(&mut world, warden, Item::new("oil_flask").with_count(3)).unwrap();
    assert_eq!(cells(&world, warden), [row("ring", 1), row("oil_flask", 4)]);
}

#[test]
fn take_counts_from_the_bag_alone() {
    let (mut world, _) = rig();
    let warden = holder(
        &mut world,
        bag(4)
            .with_item(Item::new("ring"))
            .with_item(Item::new("oil_flask").with_count(2))
            .with_item(Item::new("ring"))
            .with_item(Item::new("oil_flask").with_count(4)),
    );
    move_item(
        &mut world,
        warden,
        ItemPlace::Cell(0),
        ItemPlace::worn("ring_1"),
    )
    .unwrap();
    assert_eq!(count_of(&world, warden, "ring"), 2, "bag and worn");
    assert_eq!(take(&mut world, warden, "oil_flask", 3), 3);
    assert_eq!(
        cells(&world, warden),
        [empty(), empty(), row("ring", 1), row("oil_flask", 3)]
    );
    assert_eq!(take(&mut world, warden, "ring", 2), 1, "never a worn one");
    assert_eq!(count_of(&world, warden, "ring"), 1);
    assert!(inventory(&world, warden).unwrap().worn("ring_1").is_some());
}

#[test]
fn a_stack_laid_over_cells_keeps_its_data_in_each() {
    let (mut world, _) = rig();
    let warden = holder(&mut world, bag(5));
    let night = Item::new("oil_flask").with_data("label", "night");
    give(&mut world, warden, "oil_flask", 2);
    give_item(&mut world, warden, night.clone().with_count(12)).unwrap();
    assert_eq!(
        cells(&world, warden),
        [
            row("oil_flask", 2),
            row("oil_flask", 5),
            row("oil_flask", 5),
            row("oil_flask", 2),
            empty()
        ],
        "past the bare stack, five to a cell"
    );
    let labels = |world: &World| -> Vec<Option<Value>> {
        inventory(world, warden)
            .unwrap()
            .cells()
            .map(|cell| cell?.data("label").cloned())
            .collect()
    };
    let named = Some(json!("night"));
    assert_eq!(
        labels(&world),
        [None, named.clone(), named.clone(), named.clone(), None]
    );
    // More of each go to their own stack, and a move merges neither.
    give(&mut world, warden, "oil_flask", 1);
    give_item(&mut world, warden, night.with_count(1)).unwrap();
    move_item(&mut world, warden, ItemPlace::Cell(3), ItemPlace::Cell(0)).unwrap();
    assert_eq!(
        cells(&world, warden),
        [
            row("oil_flask", 3),
            row("oil_flask", 5),
            row("oil_flask", 5),
            row("oil_flask", 3),
            empty()
        ],
        "three and three swapped"
    );
    assert_eq!(
        labels(&world),
        [named.clone(), named.clone(), named, None, None]
    );
}

#[test]
fn set_item_data_writes_or_removes_a_held_items_value() {
    let (mut world, _) = rig();
    let warden = holder(&mut world, bag(4).with_item(Item::new("ring")));
    give(&mut world, warden, "oil_flask", 2);
    let worn = ItemPlace::worn("ring_1");
    move_item(&mut world, warden, ItemPlace::Cell(0), worn.clone()).unwrap();
    let flasks = ItemPlace::Cell(1);
    let status = inventory(&world, warden)
        .unwrap()
        .slot("ring_1")
        .unwrap()
        .status();
    assert!(status.is_some());

    assert!(set_item_data(
        &mut world,
        warden,
        &worn,
        "donor",
        Some(json!("Ann"))
    ));
    assert!(set_item_data(
        &mut world,
        warden,
        &flasks,
        "label",
        Some(json!("night"))
    ));
    let bag_of = |world: &World| inventory(world, warden).unwrap().clone();
    let held = bag_of(&world);
    assert_eq!(
        held.worn("ring_1").unwrap().data("donor"),
        Some(&json!("Ann"))
    );
    assert_eq!(held.slot("ring_1").unwrap().status(), status, "as it was");
    let labelled = held.cell(1).unwrap();
    assert_eq!(
        (labelled.data("label"), labelled.count()),
        (Some(&json!("night")), 2),
        "the stack is one item"
    );

    // Refused, and nothing changed.
    let many: Vec<String> = (0..15).map(|i| format!("n{i}")).collect();
    for name in &many {
        assert!(set_item_data(
            &mut world,
            warden,
            &flasks,
            name,
            Some(json!(1))
        ));
    }
    let full = bag_of(&world);
    let nobody = world.spawn_with((Tags::default(),));
    for (who, place, name, value, why) in [
        (nobody, &flasks, "label", json!(1), "no bag"),
        (
            warden,
            &ItemPlace::Cell(0),
            "label",
            json!(1),
            "an empty cell",
        ),
        (
            warden,
            &ItemPlace::Cell(9),
            "label",
            json!(1),
            "no such cell",
        ),
        (
            warden,
            &ItemPlace::worn("ring_2"),
            "label",
            json!(1),
            "an empty slot",
        ),
        (
            warden,
            &ItemPlace::worn("tail"),
            "label",
            json!(1),
            "no such slot",
        ),
        (warden, &flasks, "Label", json!(1), "a bad name"),
        (warden, &flasks, "label", Value::Null, "a null"),
        (warden, &flasks, "label", json!({ "a": 1 }), "an object"),
        (warden, &flasks, "seventeenth", json!(1), "past 16 names"),
    ] {
        assert!(
            !set_item_data(&mut world, who, place, name, Some(value)),
            "{why}"
        );
        assert_eq!(bag_of(&world), full, "{why}");
    }
    assert!(
        !set_item_data(&mut world, warden, &flasks, "Label", None),
        "a bad name removes nothing"
    );

    // At 16 names one is still written over, and one removed is gone: the
    // last leaves the item as it was made.
    assert!(set_item_data(
        &mut world,
        warden,
        &flasks,
        "label",
        Some(json!("day"))
    ));
    for name in many.iter().map(String::as_str).chain(["label", "label"]) {
        assert!(
            set_item_data(&mut world, warden, &flasks, name, None),
            "{name}: removed, or never there"
        );
    }
    assert_eq!(give(&mut world, warden, "oil_flask", 3), 3);
    assert_eq!(
        cells(&world, warden),
        [empty(), row("oil_flask", 5), empty(), empty()],
        "with no data left it stacks again"
    );
}

#[test]
fn moving_merges_swaps_and_wears_by_slot_kind() {
    let (mut world, _) = rig();
    let warden = holder(
        &mut world,
        bag(4)
            .with_item(Item::new("oil_flask").with_count(4))
            .with_item(Item::new("oil_flask").with_count(3))
            .with_item(Item::new("ring"))
            .with_item(Item::new("wand")),
    );
    move_item(&mut world, warden, ItemPlace::Cell(1), ItemPlace::Cell(0)).unwrap();
    assert_eq!(
        cells(&world, warden),
        [
            row("oil_flask", 5),
            row("oil_flask", 2),
            row("ring", 1),
            row("wand", 1)
        ],
        "merged up to the stack, the rest left"
    );
    move_item(&mut world, warden, ItemPlace::Cell(2), ItemPlace::Cell(0)).unwrap();
    assert_eq!(
        cells(&world, warden)[..3],
        [row("ring", 1), row("oil_flask", 2), row("oil_flask", 5)],
        "swapped"
    );
    assert_eq!(
        move_item(
            &mut world,
            warden,
            ItemPlace::Cell(0),
            ItemPlace::worn("head")
        ),
        Err(ItemRefusal::WrongSlot)
    );
    assert_eq!(
        move_item(
            &mut world,
            warden,
            ItemPlace::Cell(1),
            ItemPlace::worn("ring_1")
        ),
        Err(ItemRefusal::WrongSlot),
        "a flask is worn nowhere"
    );
    move_item(
        &mut world,
        warden,
        ItemPlace::Cell(0),
        ItemPlace::worn("ring_1"),
    )
    .unwrap();
    move_item(
        &mut world,
        warden,
        ItemPlace::worn("ring_1"),
        ItemPlace::worn("ring_2"),
    )
    .unwrap();
    let bag = inventory(&world, warden).unwrap();
    assert!(
        bag.worn("ring_1").is_none() && bag.worn("ring_2").is_some(),
        "slot to slot of one kind"
    );
    assert_eq!(
        move_item(
            &mut world,
            warden,
            ItemPlace::worn("ring_2"),
            ItemPlace::worn("hand")
        ),
        Err(ItemRefusal::WrongSlot)
    );
    // Slot to an occupied cell swaps with an item that fits, else refuses.
    assert_eq!(
        move_item(
            &mut world,
            warden,
            ItemPlace::worn("ring_2"),
            ItemPlace::Cell(1)
        ),
        Err(ItemRefusal::WrongSlot)
    );
    move_item(
        &mut world,
        warden,
        ItemPlace::worn("ring_2"),
        ItemPlace::Cell(0),
    )
    .unwrap();
    assert!(inventory(&world, warden).unwrap().worn("ring_2").is_none());
    assert_eq!(cells(&world, warden)[0], row("ring", 1));
    assert_eq!(
        move_item(&mut world, warden, ItemPlace::Cell(5), ItemPlace::Cell(0)),
        Err(ItemRefusal::NoItem)
    );
    assert_eq!(
        move_item(&mut world, warden, ItemPlace::Cell(0), ItemPlace::Cell(9)),
        Err(ItemRefusal::NoPlace)
    );
    assert_eq!(
        move_item(
            &mut world,
            warden,
            ItemPlace::Cell(0),
            ItemPlace::worn("tail")
        ),
        Err(ItemRefusal::NoPlace)
    );
    // A saved stack of a wearable base, as data that changed leaves one.
    let stacked = holder(
        &mut world,
        Inventory::new(2)
            .with_slot("a", "ring")
            .with_item(Item::new("ring").with_count(2)),
    );
    assert_eq!(
        move_item(
            &mut world,
            stacked,
            ItemPlace::Cell(0),
            ItemPlace::worn("a")
        ),
        Err(ItemRefusal::Stacked)
    );
}

#[test]
fn requires_refuses_a_wear_the_holder_fails() {
    let (mut world, _) = rig();
    let warden = holder(&mut world, bag(2).with_item(Item::new("hood")));
    assert_eq!(
        move_item(
            &mut world,
            warden,
            ItemPlace::Cell(0),
            ItemPlace::worn("head")
        ),
        Err(ItemRefusal::Requires)
    );
    assert!(inventory(&world, warden).unwrap().worn("head").is_none());
    world.get_mut::<Counters>(warden).unwrap().set("trust", 3);
    move_item(
        &mut world,
        warden,
        ItemPlace::Cell(0),
        ItemPlace::worn("head"),
    )
    .unwrap();
    assert!(world.get::<Tags>(warden).unwrap().has("status.hooded"));
}

#[test]
fn wearing_applies_one_status_per_item_and_taking_off_ends_it() {
    let (mut world, _) = rig();
    let warden = holder(
        &mut world,
        bag(3)
            .with_item(Item::new("ring"))
            .with_item(Item::new("ring")),
    );
    move_item(
        &mut world,
        warden,
        ItemPlace::Cell(0),
        ItemPlace::worn("ring_1"),
    )
    .unwrap();
    move_item(
        &mut world,
        warden,
        ItemPlace::Cell(1),
        ItemPlace::worn("ring_2"),
    )
    .unwrap();
    assert_eq!(
        statuses(&world, warden),
        2,
        "two equal rings, two instances"
    );
    assert_eq!(damage_of(&world, warden), 14.0, "10 + 2 + 2");
    let bag = inventory(&world, warden).unwrap();
    let (one, two) = (
        bag.slot("ring_1").unwrap().status(),
        bag.slot("ring_2").unwrap().status(),
    );
    assert!(one.is_some() && two.is_some() && one != two);
    move_item(
        &mut world,
        warden,
        ItemPlace::worn("ring_1"),
        ItemPlace::Cell(2),
    )
    .unwrap();
    assert_eq!(statuses(&world, warden), 1);
    assert_eq!(damage_of(&world, warden), 12.0, "the other's line stays");
    assert!(
        world.get::<Tags>(warden).unwrap().has("status.ringed"),
        "the other still grants it"
    );
    move_item(
        &mut world,
        warden,
        ItemPlace::worn("ring_2"),
        ItemPlace::Cell(0),
    )
    .unwrap();
    assert_eq!(
        (statuses(&world, warden), damage_of(&world, warden)),
        (0, 10.0)
    );
    assert!(!world.get::<Tags>(warden).unwrap().has("status.ringed"));
}

#[test]
fn a_worn_items_lines_reach_the_holder_and_leave_with_it() {
    let (mut world, _) = rig();
    let warden = holder(
        &mut world,
        bag(2)
            .with_item(Item::new("wand"))
            .with_item(Item::new("hood")),
    );
    world.get_mut::<Counters>(warden).unwrap().set("trust", 5);
    move_item(
        &mut world,
        warden,
        ItemPlace::Cell(0),
        ItemPlace::worn("hand"),
    )
    .unwrap();
    move_item(
        &mut world,
        warden,
        ItemPlace::Cell(1),
        ItemPlace::worn("head"),
    )
    .unwrap();
    let uid = inventory(&world, warden)
        .unwrap()
        .worn("hand")
        .unwrap()
        .uid();
    assert_ne!(uid, 0, "worn: given a uid");
    let source = item_source(uid);
    type Held = (String, Option<(String, [f32; 2])>);
    let held: Vec<Held> = world
        .get::<crate::Abilities>(warden)
        .unwrap()
        .holder_lines()
        .map(|(from, line)| {
            (
                from.to_owned(),
                line.as_added()
                    .map(|(kind, range)| (kind.to_owned(), range)),
            )
        })
        .collect();
    assert_eq!(
        held,
        [(source.clone(), Some(("damage.fire".to_owned(), [1.0, 3.0])))]
    );
    let spell = [crate::foundation::lines::TagSet::Name("skill.spell")];
    let read = crate::foundation::lines::Read::new(&spell);
    let stats = world.get::<Stats>(warden).unwrap();
    assert_eq!(
        stats.read(Stats::DAMAGE, &read),
        Some(15.0),
        "the scoped line in a spell's context"
    );
    assert_eq!(stats.get(Stats::DAMAGE), Some(10.0), "and not outside it");
    let fire = Tags::new(["damage.fire"]);
    assert!((world.get::<Resist>(warden).unwrap().factor(&fire) - 0.9).abs() < 1e-6);
    move_item(
        &mut world,
        warden,
        ItemPlace::worn("hand"),
        ItemPlace::Cell(0),
    )
    .unwrap();
    move_item(
        &mut world,
        warden,
        ItemPlace::worn("head"),
        ItemPlace::Cell(1),
    )
    .unwrap();
    assert_eq!(
        world
            .get::<crate::Abilities>(warden)
            .unwrap()
            .holder_lines()
            .count(),
        0
    );
    let stats = world.get::<Stats>(warden).unwrap();
    assert_eq!(stats.read(Stats::DAMAGE, &read), Some(10.0));
    assert!((world.get::<Resist>(warden).unwrap().factor(&fire) - 1.0).abs() < 1e-6);
    assert!(!world.get::<Tags>(warden).unwrap().has("status.hooded"));
}

#[test]
fn a_worn_extra_line_adds_its_part_to_the_wearers_skill() {
    use crate::intent::sheet::resolve;
    use crate::{Ability, Payload, Skill};

    let (mut world, _) = rig();
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "damage.cold": {} })).unwrap();
    let rime: Affix = serde_json::from_value(json!({
        "kind": "suffix", "group": "rime",
        "tiers": [{ "level": 1, "weight": 1, "values": [[15, 20]] }],
        "lines": [{ "extra": { "from": "damage.cold", "to": "damage.fire", "pct": { "value": 0, "times": 0.01 } } }]
    }))
    .unwrap();
    let frost = Ability::new()
        .with_tags(["skill.spell"])
        .with_payload(Payload::Hitbox(0.1))
        .with_skill(Skill::new().with_damage("damage.cold", 10.0, 20.0));
    let data = world.resource_mut::<DataRegistry>();
    data.insert("cold_types", types);
    data.insert("rime", rime);
    data.insert("frost", frost.clone());
    let ring = Item::new("ring").with_affix(RolledAffix::new("rime", 1, [18.0]));
    let wearer = world.spawn_with((
        bag(1).with_item(ring),
        Stats::new(),
        Resist::new(),
        Tags::new(["team.player"]),
        Counters::new(),
        crate::Abilities::new().with(tungsten_core::DataRef::by_id("frost")),
    ));
    let parts = |world: &World| -> Vec<(String, Vec<String>, [f32; 2])> {
        resolve(world, wearer, "frost", &frost, frost.skill().unwrap())
            .delivery
            .parts
            .iter()
            .map(|part| (part.kind.clone(), part.history.clone(), part.range))
            .collect()
    };
    let cold = |range: [f32; 2]| ("damage.cold".to_owned(), Vec::new(), range);
    assert_eq!(parts(&world), [cold([10.0, 20.0])], "unworn: cold alone");
    move_item(
        &mut world,
        wearer,
        ItemPlace::Cell(0),
        ItemPlace::worn("ring_1"),
    )
    .unwrap();
    let worn = parts(&world);
    assert_eq!(worn.len(), 2, "{worn:?}");
    assert_eq!(worn[0], cold([10.0, 20.0]));
    let (kind, history, [min, max]) = &worn[1];
    assert_eq!(
        (kind.as_str(), history.as_slice()),
        ("damage.fire", ["damage.cold".to_owned()].as_slice())
    );
    assert!(
        (min - 1.8).abs() < 1e-4 && (max - 3.6).abs() < 1e-4,
        "{min}, {max}"
    );
    move_item(
        &mut world,
        wearer,
        ItemPlace::worn("ring_1"),
        ItemPlace::Cell(0),
    )
    .unwrap();
    assert_eq!(parts(&world), [cold([10.0, 20.0])], "taken off: cold alone");
}

#[test]
fn using_spends_one_then_runs_the_bases_list_at_the_call() {
    let (mut world, _) = rig();
    let warden = holder(
        &mut world,
        bag(3)
            .with_item(Item::new("oil_flask").with_count(2))
            .with_item(Item::new("gift")),
    );
    assert!(use_item(&mut world, warden, 0));
    assert_eq!(
        world.get::<Counters>(warden).unwrap().get("oil"),
        10,
        "the list ran at the call"
    );
    assert_eq!(cells(&world, warden)[0], row("oil_flask", 1));
    // The gift's list gives a shard into the cell the spend emptied: the
    // spend came first.
    assert!(use_item(&mut world, warden, 1));
    assert_eq!(
        cells(&world, warden),
        [row("oil_flask", 1), row("shard", 1), empty()]
    );
    assert!(!use_item(&mut world, warden, 1), "a shard has no `use`");
    assert!(!use_item(&mut world, warden, 2), "an empty cell");
    assert!(use_item(&mut world, warden, 0));
    assert_eq!(cells(&world, warden)[0], empty(), "the last flask spent");
    assert_eq!(world.get::<Counters>(warden).unwrap().get("oil"), 20);
}

#[test]
fn a_potion_used_on_an_ally_runs_its_list_with_the_ally_as_the_subject() {
    let (mut world, _) = rig();
    let warden = holder(
        &mut world,
        bag(2).with_item(Item::new("potion").with_count(2)),
    );
    let ally = world.spawn_with((Tags::new(["team.ally"]), Counters::new()));
    assert!(use_item_on(&mut world, warden, 0, ally));
    assert_eq!(
        world.get::<Counters>(ally).unwrap().get("healed"),
        1,
        "the ally is the subject"
    );
    assert_eq!(
        world.get::<Counters>(warden).unwrap().get("healed"),
        0,
        "not its holder"
    );
    assert_eq!(cells(&world, warden)[0], row("potion", 1), "one spent");
    world.despawn(ally);
    assert!(
        !use_item_on(&mut world, warden, 0, ally),
        "a target not alive"
    );
    assert_eq!(cells(&world, warden)[0], row("potion", 1), "none spent");
    // Used on its holder, it is `use_item`.
    assert!(use_item_on(&mut world, warden, 0, warden));
    assert_eq!(world.get::<Counters>(warden).unwrap().get("healed"), 1);
}

#[test]
fn a_use_on_a_target_at_a_site_puts_its_statuses_there() {
    let (mut world, mut schedule) = rig();
    let mut spare = Schedule::new();
    crate::sim::BodyPlugin.build(&mut spare, &mut world);
    let plan: crate::sim::BodyPlan = serde_json::from_value(json!({ "sites": {
        "arm.left": { "cover": 1 }, "foot.left": { "cover": 1 }
    } }))
    .unwrap();
    let bandage: crate::Effect =
        serde_json::from_value(json!({ "intensity": { "max": 1, "decay": 0 } })).unwrap();
    let wrap: ItemBase = serde_json::from_value(json!({
        "name": "Linen Wrap", "icon": "wrap", "stack": 5,
        "use": [{ "effect": { "id": "bandage", "amount": 0.25 } }]
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("humanoid", plan);
    data.insert("bandage", bandage);
    data.insert("linen_wrap", wrap);
    let warden = holder(
        &mut world,
        bag(2).with_item(Item::new("linen_wrap").with_count(4)),
    );
    let pell = world.spawn_with((Stats::new(), crate::sim::Body::new("humanoid")));
    let sites = |world: &World| -> Vec<(Option<String>, Option<f32>)> {
        let body = world.get::<crate::sim::Body>(pell).unwrap();
        world
            .get::<Effects>(pell)
            .map(|effects| {
                effects
                    .instances()
                    .map(|i| (body.site_of(i.serial()).map(str::to_owned), i.intensity()))
                    .collect()
            })
            .unwrap_or_default()
    };
    // The wrap's list lands on the foot, built by its amount; again, the
    // same instance; on the arm, another; at no site, a third.
    assert!(use_item_at(&mut world, warden, 0, pell, "foot.left"));
    step(&mut world, &mut schedule);
    assert_eq!(sites(&world), [(Some("foot.left".to_owned()), Some(0.25))]);
    assert!(use_item_at(&mut world, warden, 0, pell, "foot.left"));
    assert!(use_item_at(&mut world, warden, 0, pell, "arm.left"));
    assert!(use_item_on(&mut world, warden, 0, pell));
    step(&mut world, &mut schedule);
    assert_eq!(
        sites(&world),
        [
            (Some("foot.left".to_owned()), Some(0.5)),
            (Some("arm.left".to_owned()), Some(0.25)),
            (None, Some(0.25)),
        ]
    );
    assert_eq!(cells(&world, warden)[0], empty(), "four wraps spent");
    // A site the plan lacks, or a target without a body, lands unsited.
    let golem = world.spawn_with((Stats::new(),));
    let more = holder(
        &mut world,
        bag(1).with_item(Item::new("linen_wrap").with_count(2)),
    );
    assert!(use_item_at(&mut world, more, 0, golem, "foot.left"));
    assert!(use_item_at(&mut world, more, 0, pell, "tail"));
    step(&mut world, &mut schedule);
    assert_eq!(sites(&world)[2], (None, Some(0.5)));
    let golem_effects = world.get::<Effects>(golem).unwrap();
    assert_eq!(golem_effects.instances().count(), 1);
    // A target not alive spends nothing.
    world.despawn(golem);
    assert!(!use_item_at(&mut world, more, 0, golem, "foot.left"));
    // The amount is the data's: refused at 0.
    assert!(
        serde_json::from_value::<ItemBase>(json!({
            "name": "Bad", "icon": "bad", "use": [{ "effect": { "id": "bandage", "amount": 0 } }]
        }))
        .is_err()
    );
}

/// A rig with the prefab `holder`, its inventory from `inventory`, and a
/// named source to spawn it from, so a save holds the holder.
fn saved_rig(inventory: &Value) -> (World, Schedule, Entity) {
    saved_rig_without(inventory, &[])
}

/// [`saved_rig`] with the bases `skip` names left out of the data.
fn saved_rig_without(inventory: &Value, skip: &[&str]) -> (World, Schedule, Entity) {
    let (mut world, schedule) = rig_without(skip);
    let mut prefabs = PrefabRegistry::new();
    prefabs.insert(
        "holder".to_owned(),
        serde_json::from_value(json!({ "components": {
            "inventory": inventory,
            "stats": { "damage": 10 },
            "resist": {},
            "tags": ["team.player"],
            "counters": { "trust": 5 }
        } }))
        .unwrap(),
    );
    world.insert_resource(prefabs);
    let source = world.spawn_with((tungsten_core::Transform::default(),));
    saves::name(&mut world, source, None, "source").unwrap();
    (world, schedule, source)
}

fn spawn_holder(world: &mut World, source: Entity) -> Entity {
    let prepared = world.prepare_prefab("holder", [8.0, 8.0]).unwrap();
    world
        .resource_mut::<CommandBuffer>()
        .spawn_prefab_from(source, prepared);
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world
        .query::<(Entity, &Inventory)>()
        .map(|(entity, _)| entity)
        .next()
        .unwrap()
}

fn restored_holder(world: &World) -> Entity {
    let held: Vec<Entity> = world
        .query::<(Entity, &Inventory)>()
        .map(|(entity, _)| entity)
        .collect();
    assert_eq!(held.len(), 1, "the holder spawned again");
    held[0]
}

const BAG: &str = r#"{ "cells": 4, "slots": { "ring_1": "ring", "ring_2": "ring", "head": "hood" },
                       "items": ["ring", { "base": "ring", "affixes": [{ "id": "bright", "tier": 1, "values": [3] }] }, "oil_flask"] }"#;

#[test]
fn the_inventory_saves_its_slots_empty_or_worn_and_restores() {
    let bag: Value = serde_json::from_str(BAG).unwrap();
    let (mut world, _, source) = saved_rig(&bag);
    let warden = spawn_holder(&mut world, source);
    move_item(
        &mut world,
        warden,
        ItemPlace::Cell(1),
        ItemPlace::worn("ring_2"),
    )
    .unwrap();
    give(&mut world, warden, "oil_flask", 2);
    let saved = capture_world(&world).unwrap();
    let before = inventory(&world, warden).unwrap().clone();
    let form = serde_json::to_value(&before).unwrap();
    assert_eq!(form["cells"].as_array().unwrap().len(), 4);
    assert_eq!(
        form["slots"]["ring_1"],
        json!({ "kind": "ring", "item": null, "status": null }),
        "an empty slot kept"
    );
    assert_eq!(form["slots"]["head"]["kind"], "hood");
    assert!(form["slots"]["ring_2"]["status"].is_u64());

    let (mut fresh, ..) = saved_rig(&bag);
    restore_world(&mut fresh, &saved, &(Restored,)).unwrap();
    let warden = restored_holder(&fresh);
    let after = inventory(&fresh, warden).unwrap();
    assert_eq!(
        after.cells().collect::<Vec<_>>(),
        before.cells().collect::<Vec<_>>()
    );
    assert_eq!(after.worn("ring_2"), before.worn("ring_2"));
    assert_eq!(after.slot("ring_1").unwrap().kind(), "ring");
    assert_eq!(
        damage_of(&fresh, warden),
        15.0,
        "10 + the ring's 2 + bright's 3"
    );
    assert_eq!(
        fresh.resource::<ItemLedger>(),
        world.resource::<ItemLedger>(),
        "the ledger saved"
    );
}

#[test]
fn set_item_condition_wears_the_item_again_in_its_place_unheard() {
    use crate::build::{BuildPlugins, Hook, Unique, add_handler};

    let (mut world, mut schedule) = rig();
    BuildPlugins::set().build(&mut Schedule::new(), &mut world);
    // A ring whose equip handler each wear calls.
    add_handler(&mut world, "chime", Hook::Equip, |_, _| {});
    let chime: Unique = serde_json::from_value(json!({
        "base": "ring", "name": "Chime", "level": 1, "weight": 1, "handler": { "name": "chime" }
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("chime", chime);
    let warden = holder(
        &mut world,
        bag(3)
            .with_item(Item::new("ring").with_unique("chime", Vec::new()))
            .with_item(Item::new("ring"))
            .with_item(Item::new("ring")),
    );
    let (first, second) = (ItemPlace::worn("ring_1"), ItemPlace::worn("ring_2"));
    moved(&mut world, warden, &ItemPlace::Cell(0), &first);
    let one_more = Effect::new().with_modifier(Stats::DAMAGE, Modifier::Add(1.0));
    assert_eq!(afflict(&mut world, warden, one_more), 1);
    moved(&mut world, warden, &ItemPlace::Cell(1), &second);
    assert_eq!(serials(&world, warden), [0, 1, 2]);
    assert_eq!(damage_of(&world, warden), 15.0, "10, two rings' 2 and 1");
    let before = heard(&world);
    assert_eq!(before[2], 1, "the wear itself called it");

    let condition = |world: &mut World, place: &ItemPlace, c: f32| {
        assert!(set_item_condition(world, warden, place, c), "{place:?} {c}");
        let bag = inventory(world, warden).unwrap();
        match place {
            ItemPlace::Cell(cell) => bag.cell(*cell).unwrap().condition(),
            ItemPlace::Worn(name) => bag.worn(name).unwrap().condition(),
        }
    };
    assert_eq!(condition(&mut world, &first, 0.5), 0.5);
    assert_eq!(damage_of(&world, warden), 14.0, "its own 2 at half");
    assert_eq!(serials(&world, warden), [0, 1, 2], "its number and place");
    let slot = inventory(&world, warden).unwrap().slot("ring_1").unwrap();
    assert_eq!(slot.status(), Some(0));
    assert!(world.get::<Tags>(warden).unwrap().has(RINGED));
    assert_eq!(heard(&world), before, "no event, cue, handler or trace");

    // In a cell it takes the number and no more; past the range it clamps.
    let cell = ItemPlace::Cell(2);
    assert_eq!(condition(&mut world, &cell, -3.0), 0.0);
    assert_eq!(condition(&mut world, &cell, f32::INFINITY), 1.0);
    assert_eq!(condition(&mut world, &cell, 0.25), 0.25);
    assert_eq!(damage_of(&world, warden), 14.0);

    // An equal condition wears nothing again: a ring reloaded under it
    // keeps the line it was worn with, until the next change.
    insert_ring(&mut world, "ring", &[RINGED], &adding(8));
    assert_eq!(condition(&mut world, &first, 0.5), 0.5);
    assert_eq!(damage_of(&world, warden), 14.0);
    assert_eq!(condition(&mut world, &first, 0.25), 0.25);
    assert_eq!(damage_of(&world, warden), 15.0, "8 at a quarter");
    // At 0 the status stands with its grant alone, and mends from there.
    assert_eq!(condition(&mut world, &first, 0.0), 0.0);
    assert_eq!(damage_of(&world, warden), 13.0);
    assert_eq!(serials(&world, warden), [0, 1, 2]);
    assert!(world.get::<Tags>(warden).unwrap().has(RINGED));
    assert_eq!(condition(&mut world, &first, 1.0), 1.0);
    assert_eq!(damage_of(&world, warden), 21.0);
    assert_eq!(heard(&world), before);

    // The next status takes the next number. A status the game ends stays
    // ended through a change, as through a move, and the ring wears the new
    // condition when it is next put on.
    assert_eq!(afflict(&mut world, warden, Effect::new()), 3);
    step(&mut world, &mut schedule);
    assert!(crate::damage::effects::end_effect_serial(
        &mut world, warden, 0
    ));
    assert_eq!(condition(&mut world, &first, 0.5), 0.5);
    assert_eq!(serials(&world, warden), [1, 2, 3]);
    assert_eq!(damage_of(&world, warden), 13.0);
    moved(&mut world, warden, &first, &ItemPlace::Cell(0));
    moved(&mut world, warden, &ItemPlace::Cell(0), &first);
    assert_eq!(serials(&world, warden), [1, 2, 3, 4]);
    assert_eq!(damage_of(&world, warden), 17.0);
}

#[test]
fn an_ended_items_skill_lines_follow_its_condition() {
    let (mut world, _) = rig();
    let warden = holder(&mut world, bag(1).with_item(Item::new("wand")));
    let hand = ItemPlace::worn("hand");
    moved(&mut world, warden, &ItemPlace::Cell(0), &hand);
    let oath = [SkillLine::added("damage.fire", 1.0, 1.0)];
    let abilities = world.get_mut::<Abilities>(warden).unwrap();
    abilities.add_lines("oath", oath);
    let status = |world: &World| {
        let bag = inventory(world, warden).unwrap();
        bag.slot("hand").unwrap().status()
    };
    // The game ends the wand's status, which leaves its skill lines.
    let worn = status(&world).expect("worn");
    assert!(end_effect_serial(&mut world, warden, worn));
    let adds = |world: &World| -> Vec<[f32; 2]> {
        let lines = world.get::<Abilities>(warden).unwrap().holder_lines();
        lines.map(|(_, line)| line.as_added().unwrap().1).collect()
    };
    assert_eq!(adds(&world), [[1.0, 3.0], [1.0, 1.0]]);
    for (condition, lines) in [
        (0.5, vec![[0.5, 1.5], [1.0, 1.0]]),
        (0.0, vec![[1.0, 1.0]]),
        // Back from none, they go last.
        (1.0, vec![[1.0, 1.0], [1.0, 3.0]]),
    ] {
        assert!(set_item_condition(&mut world, warden, &hand, condition));
        assert_eq!(adds(&world), lines, "at {condition}");
        assert_eq!(statuses(&world, warden), 0, "it stays ended");
        assert_eq!(status(&world), Some(worn));
    }
}

#[test]
fn set_item_condition_refuses_an_empty_place_and_a_nan() {
    let (mut world, _) = rig();
    let warden = holder(&mut world, bag(3).with_item(Item::new("ring")));
    give(&mut world, warden, "oil_flask", 1);
    let worn = ItemPlace::worn("ring_1");
    moved(&mut world, warden, &ItemPlace::Cell(0), &worn);
    let nobody = world.spawn_with((Tags::default(),));
    let bag_of = |world: &World| inventory(world, warden).unwrap().clone();
    let before = bag_of(&world);
    for (who, place, c, why) in [
        (nobody, &worn, 0.5, "no bag"),
        (warden, &ItemPlace::Cell(0), 0.5, "an empty cell"),
        (warden, &ItemPlace::Cell(9), 0.5, "no such cell"),
        (warden, &ItemPlace::worn("ring_2"), 0.5, "an empty slot"),
        (warden, &ItemPlace::worn("tail"), 0.5, "no such slot"),
        (warden, &worn, f32::NAN, "no number, worn"),
        (
            warden,
            &ItemPlace::Cell(1),
            f32::NAN,
            "no number, in a cell",
        ),
    ] {
        assert!(!set_item_condition(&mut world, who, place, c), "{why}");
        assert_eq!(bag_of(&world), before, "{why}");
        assert_eq!(damage_of(&world, warden), 12.0, "{why}");
    }
}

#[test]
fn a_worn_rate_line_settles_at_the_change_of_condition() {
    use crate::foundation::stats::StatBoundsList;
    use crate::sim::{SimClock, SimPlugin, SimState};

    let (mut world, mut schedule) = rig();
    SimPlugin::new().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let declared: StatBoundsList = serde_json::from_value(json!({
        "food": { "min": 0, "max": 1, "rate": "food_rate" },
        "food_rate": { "min": -10, "max": 10 }
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("needs", declared);
    let hungry = json!([{ "stat": "food_rate", "modifier": { "add": -0.5 } }]);
    insert_ring(&mut world, "ring", &[], &hungry);
    let eater = holder(&mut world, bag(1).with_item(Item::new("ring")));
    let stats = world.get_mut::<Stats>(eater).unwrap();
    stats.set_base("food", 1.0);
    stats.set_base("food_rate", 0.0);
    world.insert(eater, SimState::new());
    let worn = ItemPlace::worn("ring_1");
    moved(&mut world, eater, &ItemPlace::Cell(0), &worn);
    step(&mut world, &mut schedule);
    assert!(world.get::<SimState>(eater).unwrap().started());
    // The clock moved on with no holder processed, as a deferred one is.
    let start = world.resource::<SimClock>().now();
    let jump = |world: &mut World, hours: u64| {
        let mut saved = serde_json::to_value(world.resource::<SimClock>()).unwrap();
        saved["now"] = json!(start + hours * HOUR);
        *world.resource_mut::<SimClock>() = serde_json::from_value(saved).unwrap();
    };
    let food = |world: &World| {
        let now = world.resource::<SimClock>().now();
        world.get::<SimState>(eater).unwrap().value("food", now)
    };
    let near = |food: Option<f64>, want: f64| food.is_some_and(|food| (food - want).abs() < 1e-4);
    jump(&mut world, 1);
    assert!(set_item_condition(&mut world, eater, &worn, 0.5));
    assert!(near(food(&world), 0.5), "an hour at the whole 0.5");
    jump(&mut world, 2);
    crate::sim::settle(&mut world, eater);
    assert!(near(food(&world), 0.25), "and one at the half of it");
}

#[test]
fn a_version_1_bag_and_ground_item_load_and_version_3_is_refused() {
    let bag: Value = serde_json::from_str(BAG).unwrap();
    let named = || {
        let (mut world, _) = rig();
        let warden = holder(
            &mut world,
            serde_json::from_value::<InventoryDef>(bag.clone())
                .unwrap()
                .into(),
        );
        saves::name(&mut world, warden, None, "warden").unwrap();
        let lying = world.spawn_with((crate::GroundItem::new(Item::new("oil_flask")),));
        saves::name(&mut world, lying, None, "lying").unwrap();
        (world, warden, lying)
    };
    let (mut world, warden, lying) = named();
    move_item(
        &mut world,
        warden,
        ItemPlace::Cell(1),
        ItemPlace::worn("ring_2"),
    )
    .unwrap();
    world.insert(
        lying,
        crate::GroundItem::new(Item::new("oil_flask").with_count(3)),
    );
    let written = serde_json::to_value(capture_world(&world).unwrap()).unwrap();
    let names = [INVENTORY, crate::items::ground::GROUND_ITEM];
    for name in names {
        assert_eq!(written["versions"]["components"][name], json!(2), "{name}");
    }
    let at = |version: u32| -> saves::WorldSave {
        let mut edited = written.clone();
        for name in names {
            edited["versions"]["components"][name] = json!(version);
        }
        serde_json::from_value(edited).unwrap()
    };
    let (mut loaded, warden_again, lying_again) = named();
    restore_world(&mut loaded, &at(1), &(Restored,)).unwrap();
    assert_eq!(
        inventory(&loaded, warden_again),
        inventory(&world, warden),
        "version 1's bag, a ring worn, as it was"
    );
    assert_eq!(
        loaded.get::<crate::GroundItem>(lying_again).unwrap().item(),
        world.get::<crate::GroundItem>(lying).unwrap().item()
    );
    for name in names {
        let mut newer = written.clone();
        newer["versions"]["components"][name] = json!(3);
        let newer: saves::WorldSave = serde_json::from_value(newer).unwrap();
        let (mut refused, ..) = named();
        assert!(
            restore_world(&mut refused, &newer, &(Restored,)).is_err(),
            "{name}: a newer build's"
        );
    }
}

/// A save the build before an item had data of its own wrote, its
/// `inventory`, `ground_item` and `hauling` at version 1: the warden wears
/// [`BAG`]'s bright ring and holds three flasks, three more lie on the
/// ground, and the hauler holds two logs.
const BEFORE_ITEM_DATA: &str = r#"{"format":2,"next_id":0,"versions":{"components":{"abilities":1,"aim":1,"became":1,"cap_admitted":1,
"carried":1,"contact_damage":1,"cooldown":1,"counters":1,"delivery":1,"effects":1,"facing":1,
"flags":1,"follow":1,"ground_item":1,"hauling":1,"health":1,"hitbox":1,"impact_damage":1,
"inventory":1,"knockback":1,"level":1,"lifetime":1,"linear_motion":1,"navigator":1,"orbit":1,
"oscillator":1,"path_follower":1,"pickup":1,"platformer_controller":1,"projectile":1,
"quests":1,"relations":1,"resist":1,"shield":1,"source":1,"spawned":1,"spawner":1,"stats":1,
"steering":1,"stockpile":1,"tags":1,"top_down_mover":1,"walker":1},"resources":{"chemistry_queue":1,
"conductions":1,"counters":1,"damage_requests":1,"effect_requests":1,"flags":1,"item_ledger":1,
"kit_rng":1,"quests":1,"tile_statuses":2}},"global":{"named":{"hauler":{"components":{"hauling":{"item":{"affixes":[],
"base":"log","count":2,"level":1,"rarity":"normal","seed":"0x0","uid":0}}}},"lying":{"components":{"ground_item":{"item":{"count":3}}}},
"warden":{"components":{"effects":{"granted":[{"owners":1,"prior":false,"tag":"status.ringed"}],
"instances":[{"effect":{"blocked_by":[],"damage":0.0,"duration":null,"grant":["status.ringed"],
"heal":0.0,"modifiers":[{"modifier":{"add":2.0},"stat":"damage"},{"modifier":{"add":3.0},
"stat":"damage"}],"on_expire":null,"period":null,"resist":[],"restore":null,"scale":null,
"stack":{"expire":"clear","limit":1,"refresh":"refresh"},"suppressed_by":[]},"factor":1.0,
"granted":["status.ringed"],"left":null,"period_left":null,"serial":0,"stacks":1}],"next_serial":1,
"pending":[]},"inventory":{"cells":[{"affixes":[],"base":"ring","level":1,"rarity":"normal",
"seed":"0x0","uid":0},null,{"affixes":[],"base":"oil_flask","count":3,"level":1,"rarity":"normal",
"seed":"0x0","uid":0},null],"slots":{"ring_2":{"item":{"affixes":[{"id":"bright","tier":1,
"values":[3.0]}],"base":"ring","level":1,"rarity":"normal","seed":"0x0","uid":1},"status":0}}},
"stats":{"damage":{"modifiers":[["effect#0",{"add":2.0}],["effect#0",{"add":3.0}]]}},
"tags":["status.ringed","team.player"]}}},"gone":[],"spawns":[]},"areas":{},"resources":{"chemistry_queue":{"cut":0,
"dropped":0,"entries":[],"ran":0,"run":0},"counters":{},"damage_requests":{"damage":[],
"heals":[]},"effect_requests":{"expiries":[],"requests":[]},"flags":[],"item_ledger":{"next_uid":2,
"sold":{}},"kit_rng":{"draws":0,"rng":{"inc":17142672548756564293,"state":4293549164649142860},
"seed":7739845387903461153},"tile_statuses":{"cells":[],"reverts":[]}}}"#;

#[test]
fn a_save_from_before_item_data_loads_one_worn_one_laid_and_one_hauled() {
    use crate::GroundItem;
    use crate::sim::HaulingPlugin;
    use tungsten_core::physics::Position;

    // The World as its run starts: the ring in the bag, one flask on the
    // ground and the hauler's hands empty.
    let (mut world, mut schedule) = rig();
    HaulingPlugin.build(&mut schedule, &mut world);
    let log = json!({ "name": "Log", "icon": "log", "stack": 5, "ground": "log_pile" });
    let log: ItemBase = serde_json::from_value(log).unwrap();
    world.resource_mut::<DataRegistry>().insert("log", log);
    let pile = json!({ "components": { "ground_item": { "item": "log" } } });
    let mut prefabs = PrefabRegistry::new();
    prefabs.insert("log_pile".to_owned(), serde_json::from_value(pile).unwrap());
    world.insert_resource(prefabs);
    let bag: InventoryDef = serde_json::from_str(BAG).unwrap();
    let warden = holder(&mut world, bag.into());
    let lying = world.spawn_with((GroundItem::new(Item::new("oil_flask")),));
    let hauler = world.spawn_with((Position(Vec2::new(10.0, 20.0)),));
    for (entity, name) in [(warden, "warden"), (lying, "lying"), (hauler, "hauler")] {
        saves::name(&mut world, entity, None, name).unwrap();
    }

    let save: saves::WorldSave = serde_json::from_str(BEFORE_ITEM_DATA).unwrap();
    let report = restore_world(&mut world, &save, &(Restored,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    let bag = inventory(&world, warden).unwrap();
    let worn = bag.worn("ring_2").expect("the ring still worn");
    let affixes: Vec<&str> = worn.affixes().iter().map(RolledAffix::id).collect();
    assert_eq!((worn.base(), affixes), ("ring", vec!["bright"]));
    assert_eq!(
        damage_of(&world, warden),
        15.0,
        "10 + the ring's 2 + bright's 3"
    );
    let held = |item: &Item| (item.base().to_owned(), item.count());
    let cells: Vec<_> = bag.cells().map(|cell| cell.map(held)).collect();
    let flasks = ("oil_flask".to_owned(), 3);
    assert_eq!(
        cells,
        [
            Some(("ring".to_owned(), 1)),
            None,
            Some(flasks.clone()),
            None
        ]
    );
    let mut ground: Vec<_> = world
        .query::<(Entity, &GroundItem)>()
        .map(|(entity, lies)| (held(lies.item()), centre_of(&world, entity)))
        .collect();
    ground.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        ground,
        [
            (("log".to_owned(), 2), Some(Vec2::new(10.0, 20.0))),
            (flasks, None)
        ],
        "the cargo at its hauler's feet, the flasks where they lay"
    );
    let lies = world
        .query::<&GroundItem>()
        .map(GroundItem::item)
        .collect::<Vec<_>>();
    for item in bag.cells().flatten().chain([worn]).chain(lies) {
        assert_eq!(item.data_entries().count(), 0, "{item:?}");
        assert_eq!(item.condition(), 1.0, "{item:?}");
    }
}

#[test]
fn a_restore_rebuilds_worn_statuses_quietly_from_the_data_of_the_day() {
    let bag: Value = serde_json::from_str(BAG).unwrap();
    let (mut world, mut schedule, source) = saved_rig(&bag);
    let warden = spawn_holder(&mut world, source);
    move_item(
        &mut world,
        warden,
        ItemPlace::Cell(1),
        ItemPlace::worn("ring_2"),
    )
    .unwrap();
    assert_eq!(damage_of(&world, warden), 15.0);
    let saved = capture_world(&world).unwrap();

    let (mut fresh, ..) = saved_rig(&bag);
    // The data of the day doubles bright's line.
    let doubled: Affix = serde_json::from_value(json!({
        "kind": "prefix", "group": "bright",
        "tiers": [{ "level": 1, "weight": 1, "values": [[1, 10]] }],
        "lines": [{ "stat": "damage", "modifier": { "add": { "value": 0, "times": 2 } } }]
    }))
    .unwrap();
    fresh
        .resource_mut::<DataRegistry>()
        .insert("bright", doubled);
    step(&mut fresh, &mut schedule);
    restore_world(&mut fresh, &saved, &(Restored,)).unwrap();
    let warden = restored_holder(&fresh);
    assert_eq!(
        damage_of(&fresh, warden),
        18.0,
        "10 + 2 + bright's 3 doubled: applied as shown"
    );
    let worn = inventory(&fresh, warden)
        .unwrap()
        .worn("ring_2")
        .unwrap()
        .clone();
    let texts: Vec<String> = built(&fresh, &worn)
        .unwrap()
        .lines()
        .iter()
        .map(|line| line.text().to_owned())
        .collect();
    assert_eq!(texts, ["+2 damage", "+6 damage"], "shown doubled");
    assert_eq!(
        statuses(&fresh, warden),
        1,
        "the saved instance ended, one rebuilt"
    );
    assert_eq!(
        fresh.resource::<EventQueue<EffectApplied>>().iter().count(),
        0,
        "no cue hears the rebuild"
    );
    assert_eq!(
        fresh.resource::<EventQueue<EffectExpired>>().iter().count(),
        0
    );
    let status = inventory(&fresh, warden)
        .unwrap()
        .slot("ring_2")
        .unwrap()
        .status();
    let serials: Vec<u64> = fresh
        .get::<Effects>(warden)
        .unwrap()
        .instances()
        .map(crate::damage::effects::EffectInstance::serial)
        .collect();
    assert_eq!(
        serials,
        [status.unwrap()],
        "the slot names the rebuilt instance"
    );
}

#[test]
fn a_worn_item_whose_base_is_gone_stays_worn_and_applies_nothing() {
    let bag: Value = serde_json::from_str(BAG).unwrap();
    let (mut world, _, source) = saved_rig(&bag);
    let warden = spawn_holder(&mut world, source);
    move_item(
        &mut world,
        warden,
        ItemPlace::Cell(0),
        ItemPlace::worn("ring_1"),
    )
    .unwrap();
    assert!(world.get::<Tags>(warden).unwrap().has("status.ringed"));
    let saved = capture_world(&world).unwrap();

    // The data of the day has no `ring`; the prefab the restore spawns again
    // names none, as a load that checks it would hold.
    let plain = json!({ "cells": 4, "slots": { "ring_1": "ring" } });
    let (mut fresh, ..) = saved_rig_without(&plain, &["ring"]);
    restore_world(&mut fresh, &saved, &(Restored,)).unwrap();
    let warden = restored_holder(&fresh);
    let bag = inventory(&fresh, warden).unwrap();
    assert_eq!(
        bag.worn("ring_1").map(Item::base),
        Some("ring"),
        "still worn"
    );
    assert_eq!(
        bag.slot("ring_1").unwrap().status(),
        None,
        "applying nothing"
    );
    assert_eq!(statuses(&fresh, warden), 0);
    assert_eq!(damage_of(&fresh, warden), 10.0);
    assert!(!fresh.get::<Tags>(warden).unwrap().has("status.ringed"));
}

#[test]
fn a_world_without_an_inventory_queries_nothing() {
    let (mut world, mut schedule) = rig();
    let walker = world.spawn_with((Stats::new(), Counters::new()));
    for _ in 0..3 {
        step(&mut world, &mut schedule);
    }
    let saved = capture_world(&world).unwrap();
    restore_world(&mut world, &saved, &(Restored,)).unwrap();
    assert!(!world.has_any::<Inventory>());
    assert!(!world.has_resource::<ItemLedger>(), "nothing took a uid");
    assert_eq!(give(&mut world, walker, "oil_flask", 1), 0, "no bag");
    assert!(!use_item(&mut world, walker, 0));
    assert_eq!(
        move_item(&mut world, walker, ItemPlace::Cell(0), ItemPlace::Cell(1)),
        Err(ItemRefusal::NoItem)
    );
}

/// A world hour in world milliseconds.
const HOUR: u64 = 3_600_000;

/// The bread: stacks of 5 spoiling over 72 world hours, its `use` counting
/// `fresh`, a stage under 0.5 counting `stale` and one under 0.2 `bad`.
fn with_bread(world: &mut World) {
    let bread: ItemBase = serde_json::from_value(json!({
        "name": "Bread", "icon": "bread", "stack": 5,
        "use": [{ "counter": { "name": "fresh", "add": 1 } }],
        "spoils": { "hours": 72, "stages": [
            { "below": 0.5, "use": [{ "counter": { "name": "stale", "add": 1 } }] },
            { "below": 0.2, "use": [{ "counter": { "name": "bad", "add": 1 } }] }
        ] }
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("bread", bread);
}

/// A clock at world time `ms`, started or not.
fn clock_at(world: &mut World, ms: u64, started: bool) {
    let clock: crate::sim::SimClock =
        serde_json::from_value(json!({ "now": ms, "started": started })).unwrap();
    world.insert_resource(clock);
}

/// Each cell's `made`, 0 for an empty cell.
fn made(world: &World, holder: Entity) -> Vec<u32> {
    inventory(world, holder)
        .unwrap()
        .cells()
        .map(|cell| cell.map_or(0, Item::made))
        .collect()
}

#[test]
fn a_spoiling_item_is_stamped_at_its_first_uid() {
    let (mut world, _) = rig();
    with_bread(&mut world);
    // 10:00:30, world minute 600.
    clock_at(&mut world, 10 * HOUR + 30_000, true);
    let pell = holder(&mut world, bag(4));
    assert_eq!(give(&mut world, pell, "bread", 7), 7);
    assert_eq!(made(&world, pell), [601, 601, 0, 0], "each new cell");
    assert_eq!(give(&mut world, pell, "shard", 1), 1);
    assert_eq!(made(&world, pell)[2], 0, "a shard never spoils");
    // An item with a uid took its first already: it keeps what it has.
    let tam = holder(&mut world, bag(1));
    let mut kept = Item::new("bread").with_count(2);
    kept.set_uid(77);
    assert!(give_item(&mut world, tam, kept).is_ok());
    let held = inventory(&world, tam).unwrap().cell(0).unwrap();
    assert_eq!((held.uid(), held.made()), (77, 0));
}

/// The `made` of an item stamped before the clock's first step, with no
/// calendar entry: the default calendar's start minute plus one.
fn start_made() -> u32 {
    u32::try_from(crate::sim::Calendar::default().start_ms() / 60_000).unwrap() + 1
}

#[test]
fn none_is_stamped_without_a_clock_and_one_not_started_stamps_its_start() {
    let (mut world, _) = rig();
    with_bread(&mut world);
    let pell = holder(&mut world, bag(3));
    assert_eq!(give(&mut world, pell, "bread", 1), 1);
    assert_eq!(made(&world, pell), [0, 0, 0], "no clock");
    let first = inventory(&world, pell).unwrap().cell(0).unwrap();
    assert_eq!(crate::freshness(&world, first), Some(1.0));
    // Before its first step the clock stamps the start that step sets; the
    // unstamped stack takes its gift's time.
    clock_at(&mut world, 10 * HOUR, false);
    assert!(give_item(&mut world, pell, Item::new("bread").with_count(5)).is_ok());
    assert_eq!(made(&world, pell), [start_made(), start_made(), 0]);
}

#[test]
fn three_stages_give_three_outcomes_at_use_the_lowest_winning() {
    let (mut world, _) = rig();
    with_bread(&mut world);
    clock_at(&mut world, 0, true);
    let pell = holder(&mut world, bag(3));
    assert_eq!(give(&mut world, pell, "bread", 3), 3);
    let counts = |world: &World| {
        let counters = world.get::<Counters>(pell).unwrap();
        [
            counters.get("fresh"),
            counters.get("stale"),
            counters.get("bad"),
        ]
    };
    assert!(use_item(&mut world, pell, 0));
    assert_eq!(counts(&world), [1, 0, 0], "fresh: the base's list");
    // 40 world hours on: freshness 1 − 40/72, under 0.5 alone.
    clock_at(&mut world, 40 * HOUR, true);
    assert!(use_item(&mut world, pell, 0));
    assert_eq!(counts(&world), [1, 1, 0], "stale");
    // 60 hours on: under both, the lowest stage wins.
    clock_at(&mut world, 60 * HOUR, true);
    assert!(use_item(&mut world, pell, 0));
    assert_eq!(counts(&world), [1, 1, 1], "bad, not stale");
    assert_eq!(cells(&world, pell)[0], empty(), "each use spent one");
}

#[test]
fn a_merge_keeps_the_older_made() {
    let (mut world, _) = rig();
    with_bread(&mut world);
    let pell = holder(&mut world, bag(3));
    assert!(give_item(&mut world, pell, Item::new("bread").with_made(500)).is_ok());
    assert!(give_item(&mut world, pell, Item::new("bread").with_made(300)).is_ok());
    assert_eq!(made(&world, pell), [300, 0, 0], "an older part");
    assert!(give_item(&mut world, pell, Item::new("bread").with_made(900)).is_ok());
    assert!(give_item(&mut world, pell, Item::new("bread")).is_ok());
    assert_eq!(
        made(&world, pell),
        [300, 0, 0],
        "a younger part and one never stamped"
    );
    // A move onto a stack merges as a gift does, whichever side is older.
    let mut fresh = Item::new("bread").with_made(100);
    fresh.set_uid(9);
    world.get_mut::<Inventory>(pell).unwrap().cells[1] = Some(fresh);
    assert_eq!(
        move_item(&mut world, pell, ItemPlace::Cell(1), ItemPlace::Cell(0)),
        Ok(())
    );
    assert_eq!(cells(&world, pell)[0], row("bread", 5));
    assert_eq!(made(&world, pell), [100, 0, 0]);
    // An unstamped stack takes a stamped part's time: a gift made now, then
    // an older item.
    let (mut world, _) = rig();
    with_bread(&mut world);
    let tam = holder(&mut world, bag(2));
    assert_eq!(give(&mut world, tam, "bread", 1), 1);
    assert_eq!(made(&world, tam), [0, 0], "no clock");
    clock_at(&mut world, 10 * HOUR + 30_000, true);
    assert_eq!(give(&mut world, tam, "bread", 1), 1);
    assert_eq!(made(&world, tam), [601, 0], "the gift, made now");
    assert!(give_item(&mut world, tam, Item::new("bread").with_made(42)).is_ok());
    assert_eq!(made(&world, tam), [42, 0]);
}

#[test]
fn a_scenes_bag_stamps_its_spoiling_items_at_spawn() {
    let (mut world, _) = rig();
    with_bread(&mut world);
    let mut prefabs = PrefabRegistry::new();
    let larder = json!({ "components": { "inventory": {
        "cells": 3,
        "items": ["bread", { "base": "bread", "count": 2, "made": 5 }, "shard"]
    } } });
    prefabs.insert("larder".to_owned(), serde_json::from_value(larder).unwrap());
    world.insert_resource(prefabs);
    // The opening scene's, before the clock's first step: its start.
    clock_at(&mut world, 0, false);
    let opening = world.spawn_prefab("larder", Vec2::ZERO).unwrap();
    assert_eq!(made(&world, opening), [start_made(), 5, 0]);
    // 02:00, world minute 120.
    clock_at(&mut world, 2 * HOUR, true);
    let later = world.spawn_prefab("larder", Vec2::ZERO).unwrap();
    assert_eq!(
        made(&world, later),
        [121, 5, 0],
        "made now, kept, never spoils"
    );
}

// The kit debug pass, slice B: a worn item's status through a restore.

#[test]
#[ignore = "known issue: a worn item's line is scaled by status_strength as read at its wear"]
fn a_restore_leaves_a_worn_items_line_as_its_text_shows_it_under_a_status_strength() {
    let bag = json!({ "cells": 2, "slots": { "ring_1": "ring" }, "items": ["ring"] });
    let (mut world, _, source) = saved_rig(&bag);
    let warden = spawn_holder(&mut world, source);
    world.insert(
        warden,
        Stats::new()
            .with(Stats::DAMAGE, 10.0)
            .with(Stats::STATUS_STRENGTH, 1.0),
    );
    move_item(
        &mut world,
        warden,
        ItemPlace::Cell(0),
        ItemPlace::worn("ring_1"),
    )
    .unwrap();
    assert_eq!(damage_of(&world, warden), 12.0, "10 + the ring's 2");
    // The wearer's statuses act at half strength from here on.
    assert!(world.get_mut::<Stats>(warden).unwrap().add_modifier(
        Stats::STATUS_STRENGTH,
        "weakness",
        Modifier::Mul(0.5)
    ));
    let before = damage_of(&world, warden);
    let saved = capture_world(&world).unwrap();

    let (mut fresh, ..) = saved_rig(&bag);
    restore_world(&mut fresh, &saved, &(Restored,)).unwrap();
    let warden = restored_holder(&fresh);
    let strength = fresh
        .get::<Stats>(warden)
        .unwrap()
        .get(Stats::STATUS_STRENGTH);
    assert_eq!(strength, Some(0.5), "the modifier saved");
    let worn = inventory(&fresh, warden)
        .unwrap()
        .worn("ring_1")
        .unwrap()
        .clone();
    let texts: Vec<String> = built(&fresh, &worn)
        .unwrap()
        .lines()
        .iter()
        .map(|line| line.text().to_owned())
        .collect();
    assert_eq!(texts, ["+2 damage"]);
    assert_eq!(
        (before, damage_of(&fresh, warden)),
        (12.0, 12.0),
        "the ring shows +2 damage and gave it before the save; the restore's rebuild gives what it shows"
    );
}

// Sexton's step 8: a slot's site, and what an item worn again keeps.

const RINGED: &str = "status.ringed";
const HOODED: &str = "status.hooded";

/// What a rule reads the whole of a `trunk` by: at no site, and at each.
static WHOLE: [&str; 4] = ["-", "arm.left", "arm.right", "torso"];

/// [`rig`] with bodies, the plan `trunk` and the ring `band`, which grants
/// `status.hooded` and has no line.
fn bodied_rig() -> (World, Schedule) {
    let (mut world, schedule) = rig();
    crate::sim::BodyPlugin.build(&mut Schedule::new(), &mut world);
    insert_plan(&mut world, &WHOLE[1..]);
    insert_ring(&mut world, "band", &[HOODED], &json!([]));
    (world, schedule)
}

/// Gives the body plan `trunk` the sites `sites`.
fn insert_plan(world: &mut World, sites: &[&str]) {
    let sites: serde_json::Map<String, Value> = sites
        .iter()
        .map(|site| ((*site).to_owned(), json!({ "cover": 1 })))
        .collect();
    let plan: BodyPlan = serde_json::from_value(json!({ "sites": sites })).unwrap();
    world.resource_mut::<DataRegistry>().insert("trunk", plan);
}

/// The base `id`: a ring that grants `grant`, of the lines `implicit`.
fn insert_ring(world: &mut World, id: &str, grant: &[&str], implicit: &Value) {
    let ring: ItemBase = serde_json::from_value(json!({
        "name": id, "icon": "ring", "slot": "ring", "grant": grant, "implicit": implicit
    }))
    .unwrap_or_else(|e| panic!("{id}: {e}"));
    world.resource_mut::<DataRegistry>().insert(id, ring);
}

/// The ring's implicit line, at `add` damage.
fn adding(add: u32) -> Value {
    json!([{ "stat": "damage", "modifier": { "add": add } }])
}

/// A bag of `cells` with four slots for a ring: `whole` at no site, `left`
/// and `right` at a trunk's arms, and `tail` at a site it lacks.
fn sited_bag(cells: u32) -> Inventory {
    Inventory::new(cells)
        .with_slot("whole", "ring")
        .with_slot_at("left", "ring", "arm.left")
        .with_slot_at("right", "ring", "arm.right")
        .with_slot_at("tail", "ring", "tail.tip")
}

/// [`holder`] with a `trunk`.
fn bodied(world: &mut World, inventory: Inventory) -> Entity {
    let wearer = holder(world, inventory);
    world.insert(wearer, Body::new("trunk"));
    wearer
}

/// Moves `wearer`'s item from `from` to `to`, which must take it.
fn moved(world: &mut World, wearer: Entity, from: &ItemPlace, to: &ItemPlace) {
    move_item(world, wearer, from.clone(), to.clone())
        .unwrap_or_else(|e| panic!("{from:?} to {to:?}: {e:?}"));
}

/// Where a rule finds `tag` on `wearer`, as chemistry reads it: `-` for a
/// stimulus at no site, then each site of its plan.
fn found(world: &World, wearer: Entity, tag: &str) -> Vec<String> {
    (0..=9)
        .filter_map(|at| {
            let name = match at {
                0 => "-",
                _ => site_name(world, wearer, at)?,
            };
            let joined = tags_at(world, wearer, at);
            let tags = joined.as_ref().or_else(|| world.get::<Tags>(wearer))?;
            tags.has(tag).then(|| name.to_owned())
        })
        .collect()
}

/// `wearer`'s tags when nothing worn grants it one.
fn bare(world: &World, wearer: Entity) -> bool {
    world.get::<Tags>(wearer) == Some(&Tags::new(["team.player"]))
}

/// The serials of `holder`'s statuses, in their order.
fn serials(world: &World, holder: Entity) -> Vec<u64> {
    world
        .get::<Effects>(holder)
        .map(|effects| effects.instances().map(EffectInstance::serial).collect())
        .unwrap_or_default()
}

/// Puts `inline` on `holder` as a status of its own; its serial.
fn afflict(world: &mut World, holder: Entity, inline: Effect) -> u64 {
    EffectRequest::new(holder, DataRef::inline(inline))
        .apply_apart(world)
        .1
        .expect("applied")
}

/// How many events, equip handlers and traces a wear has to be heard by.
fn heard(world: &World) -> [usize; 4] {
    [
        world.resource::<EventQueue<EffectApplied>>().iter().count(),
        world.resource::<EventQueue<EffectExpired>>().iter().count(),
        world
            .resource::<crate::build::handlers::Handlers>()
            .queued(),
        world.resource::<KitTrace>().iter().count(),
    ]
}

/// `holder`'s stats, resistances and abilities as a save writes them.
fn forms(world: &World, holder: Entity) -> [Value; 3] {
    [
        serde_json::to_value(world.get::<Stats>(holder)).unwrap(),
        serde_json::to_value(world.get::<Resist>(holder)).unwrap(),
        serde_json::to_value(world.get::<Abilities>(holder)).unwrap(),
    ]
}

/// Each list in `forms` that keeps its lines by source, as (its place, its
/// sources in order): a stat's modifiers and scoped lines, a resistance's
/// and its floor's, and the skills'.
fn sources(forms: &[Value; 3]) -> Vec<(String, Vec<String>)> {
    fn walk(at: &str, value: &Value, out: &mut Vec<(String, Vec<String>)>) {
        let from = |line: &Value| line.get(0).and_then(Value::as_str).map(str::to_owned);
        match value {
            Value::Object(map) => {
                for (name, value) in map {
                    walk(&format!("{at}.{name}"), value, out);
                }
            }
            Value::Array(list) => {
                if let Some(sources) = list.iter().map(from).collect::<Option<Vec<_>>>()
                    && !sources.is_empty()
                {
                    out.push((at.to_owned(), sources));
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for (name, form) in ["stats", "resist", "abilities"].into_iter().zip(forms) {
        walk(name, form, &mut out);
    }
    out
}

/// A line in every list a worn item writes: an `override` of `whole` on a
/// stat, of a share of it on a factor and its floor, scoped lines on two
/// stats and two tags, and two skill lines.
fn every_list(whole: f32) -> Value {
    let spell = json!({ "all": ["skill.spell"] });
    json!([
        { "stat": "damage", "modifier": { "override": whole } },
        { "stat": "damage", "modifier": { "pct": 0.5 }, "with": spell },
        { "stat": "max_health", "modifier": { "add": 4 }, "with": spell },
        { "resist": "damage.fire", "modifier": { "override": whole / 64.0 },
          "floor": { "override": whole / 128.0 } },
        { "resist": "damage.fire", "modifier": { "mul": 0.5 }, "with": spell },
        { "resist": "damage.cold", "modifier": { "mul": 0.5 }, "with": spell },
        { "added": { "damage.fire": [2, 4] }, "with": spell },
        { "pen": { "damage.fire": 0.5 } }
    ])
}

/// A status with a line in each list [`every_list`] writes but the skills'.
fn in_every_list(whole: f32) -> Effect {
    let spell =
        |modifier: Modifier| Line::new(modifier).with(TagFilter::new().all(["skill.spell"]));
    Effect::new()
        .with_modifier(Stats::DAMAGE, Modifier::Override(whole))
        .with_line(Stats::DAMAGE, spell(Modifier::Pct(0.25)))
        .with_line(Stats::MAX_HEALTH, spell(Modifier::Add(1.0)))
        .with_resist("damage.fire", Modifier::Override(whole / 64.0))
        .with_resist_floor("damage.fire", Modifier::Override(whole / 128.0))
        .with_resist_line("damage.fire", spell(Modifier::Mul(0.75)))
        .with_resist_line("damage.cold", spell(Modifier::Mul(0.75)))
}

#[test]
fn a_sited_slots_grant_stays_off_its_wearer() {
    let (mut world, _) = bodied_rig();
    let wearer = bodied(
        &mut world,
        sited_bag(2)
            .with_slot_at("cuff", "ring", "arm.left")
            .with_item(Item::new("ring"))
            .with_item(Item::new("band")),
    );
    let (left, cuff) = (ItemPlace::worn("left"), ItemPlace::worn("cuff"));
    // What a rule reads at each site past the wearer's own tags: `None`,
    // nothing built, where nothing worn grants one.
    let joined = |world: &World| [0, 1, 2, 3, 4].map(|at| tags_at(world, wearer, at));
    let at_left = |tags: &[&str]| {
        let own = ["team.player"].into_iter().chain(tags.iter().copied());
        [None, Some(Tags::new(own)), None, None, None]
    };
    assert_eq!(joined(&world), [const { None }; 5]);
    moved(&mut world, wearer, &ItemPlace::Cell(0), &left);
    assert!(bare(&world, wearer), "the grant is off it");
    assert_eq!(joined(&world), at_left(&[RINGED]));
    assert_eq!(damage_of(&world, wearer), 12.0, "its line is the wearer's");
    // A second item at the site joins the first.
    moved(&mut world, wearer, &ItemPlace::Cell(1), &cuff);
    assert_eq!(joined(&world), at_left(&[RINGED, HOODED]));
    moved(&mut world, wearer, &left, &ItemPlace::Cell(0));
    assert_eq!(joined(&world), at_left(&[HOODED]));
    // Swapped from the slot for the ring in the bag, then taken off.
    moved(&mut world, wearer, &cuff, &ItemPlace::Cell(0));
    assert_eq!(joined(&world), at_left(&[RINGED]));
    moved(&mut world, wearer, &cuff, &ItemPlace::Cell(1));
    assert_eq!(joined(&world), [const { None }; 5]);
    assert!(bare(&world, wearer));
    assert_eq!(statuses(&world, wearer), 0);
    // A status the game ends takes the grant with the line, as an unsited
    // slot's does.
    moved(&mut world, wearer, &ItemPlace::Cell(1), &left);
    assert_eq!(joined(&world), at_left(&[RINGED]));
    let worn = inventory(&world, wearer).unwrap().slot("left").unwrap();
    let status = worn.status().expect("worn");
    assert!(crate::damage::effects::end_effect_serial(
        &mut world, wearer, status
    ));
    assert_eq!(joined(&world), [const { None }; 5]);
    assert_eq!(damage_of(&world, wearer), 10.0);
}

#[test]
fn a_status_the_game_ended_stays_ended_in_another_worn_slot() {
    let (mut world, _) = bodied_rig();
    let wearer = bodied(
        &mut world,
        sited_bag(2)
            .with_item(Item::new("ring"))
            .with_item(Item::new("band")),
    );
    let (left, right) = (ItemPlace::worn("left"), ItemPlace::worn("right"));
    moved(&mut world, wearer, &ItemPlace::Cell(0), &left);
    moved(&mut world, wearer, &ItemPlace::Cell(1), &right);
    let worn = inventory(&world, wearer).unwrap().slot("left").unwrap();
    let ring = worn.status().expect("worn");
    assert!(crate::damage::effects::end_effect_serial(
        &mut world, wearer, ring
    ));
    // Swapped, the ring gives nothing still, as between two slots at no
    // site, and the band's grant goes where its new slot says.
    moved(&mut world, wearer, &left, &right);
    assert_eq!(damage_of(&world, wearer), 10.0);
    assert_eq!(statuses(&world, wearer), 1);
    assert!(found(&world, wearer, RINGED).is_empty());
    assert_eq!(found(&world, wearer, HOODED), ["arm.left"]);
    // Taken off and put on, it is worn anew.
    moved(&mut world, wearer, &right, &ItemPlace::Cell(0));
    moved(&mut world, wearer, &ItemPlace::Cell(0), &right);
    assert_eq!(damage_of(&world, wearer), 12.0);
    assert_eq!(found(&world, wearer, RINGED), ["arm.right"]);
}

#[test]
fn a_wearer_without_the_site_takes_the_grant_whole() {
    let (mut world, _) = bodied_rig();
    for (plan, slot, finds) in [
        (None, "left", &WHOLE[..1]),
        (Some("ghost"), "left", &WHOLE[..1]),
        (Some("trunk"), "tail", &WHOLE[..]),
    ] {
        let wearer = holder(&mut world, sited_bag(1).with_item(Item::new("ring")));
        if let Some(plan) = plan {
            world.insert(wearer, Body::new(plan));
        }
        let (cell, slot) = (ItemPlace::Cell(0), ItemPlace::worn(slot));
        moved(&mut world, wearer, &cell, &slot);
        assert!(world.get::<Tags>(wearer).unwrap().has(RINGED), "{plan:?}");
        assert_eq!(found(&world, wearer, RINGED), finds, "{plan:?}");
        assert!(
            (0..=9).all(|at| tags_at(&world, wearer, at).is_none()),
            "{plan:?}"
        );
        moved(&mut world, wearer, &slot, &cell);
        assert!(bare(&world, wearer), "{plan:?}");
    }
}

#[test]
fn a_move_between_worn_slots_puts_each_grant_where_its_slot_says() {
    use crate::build::{BuildPlugins, Hook, Unique, add_handler};

    let says = |slot: &str| match slot {
        "left" => &WHOLE[1..2],
        "right" => &WHOLE[2..3],
        _ => &WHOLE[..],
    };
    let slots = ["whole", "left", "right", "tail"];
    let pairs = slots
        .into_iter()
        .flat_map(|from| slots.into_iter().map(move |to| (from, to)))
        .filter(|(from, to)| from != to);
    for ((from, to), held) in pairs.flat_map(|pair| [(pair, false), (pair, true)]) {
        let why = format!("{from} to {to}, held {held}");
        let (mut world, _) = bodied_rig();
        BuildPlugins::set().build(&mut Schedule::new(), &mut world);
        // A ring whose equip handler each wear calls.
        add_handler(&mut world, "chime", Hook::Equip, |_, _| {});
        let chime: Unique = serde_json::from_value(json!({
            "base": "ring", "name": "Chime", "level": 1, "weight": 1,
            "handler": { "name": "chime" }
        }))
        .unwrap();
        world.resource_mut::<DataRegistry>().insert("chime", chime);
        let wearer = bodied(
            &mut world,
            sited_bag(2)
                .with_item(Item::new("ring").with_unique("chime", Vec::new()))
                .with_item(Item::new("band")),
        );
        let (a, b) = (ItemPlace::worn(from), ItemPlace::worn(to));
        // The ring, a status, the band when the slot is held, a status.
        moved(&mut world, wearer, &ItemPlace::Cell(0), &a);
        afflict(&mut world, wearer, Effect::new());
        if held {
            moved(&mut world, wearer, &ItemPlace::Cell(1), &b);
        }
        let last = afflict(&mut world, wearer, Effect::new());
        assert_eq!(found(&world, wearer, RINGED), says(from), "{why}");
        let kept = |world: &World| {
            (
                heard(world),
                serials(world, wearer),
                damage_of(world, wearer),
            )
        };
        let before = kept(&world);
        assert_eq!(before.0[2], 1, "{why}: the wear called it");
        assert_eq!(before.1.len(), if held { 4 } else { 3 }, "{why}");

        moved(&mut world, wearer, &a, &b);
        assert_eq!(found(&world, wearer, RINGED), says(to), "{why}");
        let bands = if held { says(from) } else { &[] };
        assert_eq!(found(&world, wearer, HOODED), bands, "{why}");
        assert_eq!(
            kept(&world),
            before,
            "{why}: unheard, in its place, its line kept"
        );
        let status = |slot: &str| {
            let bag = inventory(&world, wearer).unwrap();
            bag.slot(slot).unwrap().status()
        };
        assert_eq!((status(to), status(from)), (Some(0), held.then_some(2)));

        // Taken off, each gives back what its new slot granted.
        moved(&mut world, wearer, &b, &ItemPlace::Cell(0));
        if held {
            moved(&mut world, wearer, &a, &ItemPlace::Cell(1));
        }
        assert!(bare(&world, wearer), "{why}");
        assert_eq!(serials(&world, wearer), [1, last], "{why}");
    }

    // Between two slots at no site nothing is worn again: a ring reloaded
    // under it keeps the line and the grant it was worn with.
    let (mut world, _) = rig();
    let warden = holder(&mut world, bag(1).with_item(Item::new("ring")));
    let (first, second) = (ItemPlace::worn("ring_1"), ItemPlace::worn("ring_2"));
    moved(&mut world, warden, &ItemPlace::Cell(0), &first);
    insert_ring(&mut world, "ring", &[], &adding(8));
    moved(&mut world, warden, &first, &second);
    assert_eq!(damage_of(&world, warden), 12.0);
    assert!(world.get::<Tags>(warden).unwrap().has(RINGED));
}

#[test]
fn a_dead_wearers_worn_swap_moves_its_grants_too() {
    let (left, whole) = (ItemPlace::worn("left"), ItemPlace::worn("whole"));
    for despawning in [false, true] {
        let (mut world, _) = bodied_rig();
        insert_ring(&mut world, "garnet", &[RINGED], &every_list(16.0));
        let wearer = bodied(
            &mut world,
            sited_bag(2)
                .with_item(Item::new("garnet"))
                .with_item(Item::new("band")),
        );
        world.insert(wearer, Health::new(5.0));
        moved(&mut world, wearer, &ItemPlace::Cell(0), &left);
        moved(&mut world, wearer, &ItemPlace::Cell(1), &whole);
        if despawning {
            world.insert(wearer, Despawning);
        } else {
            crate::damage::health::damage(&mut world, wearer, 9.0);
            assert!(world.get::<Health>(wearer).unwrap().is_dead());
        }
        let kept = |world: &World| (serials(world, wearer), forms(world, wearer));
        let before = kept(&world);
        assert_eq!(before.0, [0, 1]);
        assert!(before.1[2].to_string().contains("item:"), "{}", before.1[2]);
        moved(&mut world, wearer, &left, &whole);
        assert_eq!(found(&world, wearer, RINGED), WHOLE);
        assert_eq!(found(&world, wearer, HOODED), ["arm.left"]);
        assert_eq!(kept(&world), before, "its statuses and every line");
    }
}

#[test]
fn a_plan_reloaded_under_a_worn_item_moves_its_grant_at_the_next_wear() {
    const NONE: [&str; 0] = [];
    let (mut world, _) = bodied_rig();
    let wearer = bodied(&mut world, sited_bag(1).with_item(Item::new("ring")));
    let cell = ItemPlace::Cell(0);
    let (tail, right) = (ItemPlace::worn("tail"), ItemPlace::worn("right"));
    moved(&mut world, wearer, &cell, &tail);
    assert_eq!(found(&world, wearer, RINGED), WHOLE);
    // Its plan gains the site: the grant stays whole until the next wear,
    // and leaves whole.
    let tailed = ["arm.left", "arm.right", "tail.tip", "torso"];
    insert_plan(&mut world, &tailed);
    assert_eq!(
        found(&world, wearer, RINGED),
        ["-", "arm.left", "arm.right", "tail.tip", "torso"]
    );
    moved(&mut world, wearer, &tail, &cell);
    assert!(bare(&world, wearer), "nothing left behind");
    assert_eq!(found(&world, wearer, RINGED), NONE);
    moved(&mut world, wearer, &cell, &tail);
    assert_eq!(found(&world, wearer, RINGED), ["tail.tip"]);
    assert!(bare(&world, wearer));
    // And loses it: no rule finds the grant until the next wear puts it on
    // the whole wearer.
    insert_plan(&mut world, &WHOLE[1..]);
    assert_eq!(found(&world, wearer, RINGED), NONE);
    moved(&mut world, wearer, &tail, &right);
    assert_eq!(found(&world, wearer, RINGED), ["arm.right"]);
    moved(&mut world, wearer, &right, &tail);
    assert_eq!(found(&world, wearer, RINGED), WHOLE);
    moved(&mut world, wearer, &tail, &right);
    // The same for a body taken from under it.
    world.remove_component::<Body>(wearer);
    assert_eq!(found(&world, wearer, RINGED), NONE);
    moved(&mut world, wearer, &right, &tail);
    assert_eq!(found(&world, wearer, RINGED), ["-"]);
    world.insert(wearer, Body::new("trunk"));
    moved(&mut world, wearer, &tail, &cell);
    assert!(bare(&world, wearer), "nothing left behind");
}

#[test]
fn a_restore_keeps_a_sited_grant_at_its_site() {
    let named = || {
        let (mut world, _) = bodied_rig();
        let wearer = bodied(&mut world, sited_bag(1).with_item(Item::new("ring")));
        saves::name(&mut world, wearer, None, "wearer").unwrap();
        (world, wearer)
    };
    let (mut world, wearer) = named();
    moved(
        &mut world,
        wearer,
        &ItemPlace::Cell(0),
        &ItemPlace::worn("left"),
    );
    let saved = capture_world(&world).unwrap();
    let (mut loaded, again) = named();
    restore_world(&mut loaded, &saved, &(Restored,)).unwrap();
    assert_eq!(found(&loaded, again, RINGED), ["arm.left"]);
    assert!(bare(&loaded, again), "off its wearer still");
    assert_eq!(serials(&loaded, again), [0]);
    assert_eq!(damage_of(&loaded, again), 12.0);
    assert_eq!(
        inventory(&loaded, again).unwrap(),
        inventory(&world, wearer).unwrap()
    );
    // It goes where the day's plan says: with no such site, whole.
    let (mut loaded, again) = named();
    insert_plan(&mut loaded, &["torso"]);
    restore_world(&mut loaded, &saved, &(Restored,)).unwrap();
    assert_eq!(found(&loaded, again, RINGED), ["-", "torso"]);
}

#[test]
fn a_slot_round_trips_as_its_kind_or_with_its_site() {
    let form = json!({ "cells": 2, "items": [], "slots": {
        "arm_left": { "kind": "graft_arm", "site": "arm.left" },
        "head": "hood"
    } });
    assert_eq!(inventory_round_trip(form.clone()).unwrap(), form);
    let def: InventoryDef = serde_json::from_value(form).unwrap();
    let bag = Inventory::from(def);
    let built = Inventory::new(2).with_slot("head", "hood").with_slot_at(
        "arm_left",
        "graft_arm",
        "arm.left",
    );
    assert_eq!(bag, built);
    let slots: Vec<_> = bag
        .slots()
        .map(|(name, slot)| (name, slot.kind(), slot.site()))
        .collect();
    assert_eq!(
        slots,
        [
            ("arm_left", "graft_arm", Some("arm.left")),
            ("head", "hood", None)
        ]
    );
    // A save writes a site only where there is one.
    let saved = serde_json::to_value(&bag).unwrap();
    assert_eq!(
        saved["slots"],
        json!({
            "arm_left": { "kind": "graft_arm", "site": "arm.left", "item": null, "status": null },
            "head": { "kind": "hood", "item": null, "status": null }
        })
    );
    assert_eq!(serde_json::from_value::<Inventory>(saved).unwrap(), bag);
}

#[test]
fn a_slot_refuses_a_bad_site_and_one_no_plan_has() {
    let def = |slot: &Value| {
        let bag = json!({ "cells": 1, "slots": { "arm": slot } });
        serde_json::from_value::<InventoryDef>(bag).map_err(|e| e.to_string())
    };
    for (slot, why) in [
        (
            json!({ "kind": "ring", "site": "Arm.Left" }),
            "slots.arm.site: `Arm.Left` is not a site name",
        ),
        (
            json!({ "kind": "ring", "site": "" }),
            "slots.arm.site: `` is not a site name",
        ),
        (
            json!({ "kind": "Ring", "site": "arm.left" }),
            "slots.arm: a slot's name and its kind `Ring`",
        ),
        (
            json!({ "kind": "ring" }),
            "a slot at a site: missing field `site`",
        ),
        (json!({ "site": "arm.left" }), "missing field `kind`"),
        (
            json!({ "kind": "ring", "site": "arm.left", "cover": 1 }),
            "unknown field `cover`",
        ),
        (
            json!(5),
            "a slot is its kind, or its `kind` and `site` (got 5)",
        ),
    ] {
        let error = def(&slot).err().unwrap_or_else(|| panic!("{slot} loads"));
        assert!(error.contains(why), "{slot}: {error}");
    }
    // The load's check: some plan has the site.
    let check = |world: &World, site: &str| {
        let def = def(&json!({ "kind": "ring", "site": site })).unwrap();
        check_inventory(&def, world).map_err(|e| (e.field, e.id))
    };
    let (world, _) = bodied_rig();
    assert_eq!(check(&world, "arm.left"), Ok(()));
    let missing = |site: &str| Err(("slots.arm.site".to_owned(), site.to_owned()));
    assert_eq!(check(&world, "tail.tip"), missing("tail.tip"));
    let (bodiless, _) = rig();
    assert_eq!(check(&bodiless, "arm.left"), missing("arm.left"));
    let bad = std::panic::catch_unwind(|| Inventory::new(1).with_slot_at("arm", "ring", "Arm"));
    assert!(bad.is_err(), "Rust's builder refuses it too");
}

#[test]
fn a_worn_items_lines_keep_their_places_through_a_change_and_a_restore() {
    let named = |garnet: f32| {
        let (mut world, _) = bodied_rig();
        insert_ring(&mut world, "garnet", &[], &every_list(garnet));
        insert_ring(&mut world, "sapphire", &[], &every_list(32.0));
        let warden = bodied(
            &mut world,
            sited_bag(2)
                .with_item(Item::new("garnet"))
                .with_item(Item::new("sapphire")),
        );
        let stats = world.get_mut::<Stats>(warden).unwrap();
        stats.set_base(Stats::MAX_HEALTH, 50.0);
        stats.set_base("vigour", 20.0);
        saves::name(&mut world, warden, None, "warden").unwrap();
        (world, warden)
    };
    let (mut world, warden) = named(16.0);
    let (left, right) = (ItemPlace::worn("left"), ItemPlace::worn("right"));
    // One status before the garnet, a line counted per vigour after it,
    // then the sapphire and a last status.
    afflict(&mut world, warden, in_every_list(4.0));
    moved(&mut world, warden, &ItemPlace::Cell(0), &left);
    world.get_mut::<Stats>(warden).unwrap().add_line_per(
        Stats::DAMAGE,
        "base",
        Line::new(Modifier::Add(1.0)),
        Per::new("vigour", 10.0),
    );
    moved(
        &mut world,
        warden,
        &ItemPlace::Cell(1),
        &ItemPlace::worn("whole"),
    );
    let last = afflict(&mut world, warden, in_every_list(8.0));

    let worn = forms(&world, warden);
    let order = sources(&worn);
    let garnet = inventory(&world, warden).unwrap().worn("left").unwrap();
    let garnet = item_source(garnet.uid());
    // The garnet's place in each list: after the first status's lines in
    // the stats' and the resistances' seven, first in the skills'.
    let garnets = |forms: &[Value; 3]| -> Vec<Option<usize>> {
        sources(forms)
            .iter()
            .map(|(_, sources)| {
                sources
                    .iter()
                    .position(|from| from == "effect#1" || *from == garnet)
            })
            .collect()
    };
    let mut places = [Some(1); 8];
    places[7] = Some(0);
    assert_eq!(garnets(&worn), places, "{order:#?}");
    // The last status's `override`s win: 8, an eighth, and a floor of a
    // sixteenth.
    let reads = |world: &World| {
        let resist = world.get::<Resist>(warden).unwrap();
        (
            damage_of(world, warden),
            resist.factor(&Tags::new(["damage.fire"])),
            resist.floor("damage.fire"),
        )
    };
    let won = (8.0, 0.125, Some(0.0625));
    assert_eq!(reads(&world), won);

    // Its base reloaded, the garnet moves to the other arm, which wears it
    // again: new numbers in the old places.
    insert_ring(&mut world, "garnet", &[], &every_list(12.0));
    moved(&mut world, warden, &left, &right);
    let changed = forms(&world, warden);
    assert_eq!(sources(&changed), order, "each line where it stood");
    assert_ne!(changed, worn, "the day's numbers");
    assert_eq!(
        reads(&world),
        won,
        "no `override` of its passed a later one"
    );

    // A restore leaves each list as the save has it.
    let saved = capture_world(&world).unwrap();
    let (mut loaded, again) = named(12.0);
    restore_world(&mut loaded, &saved, &(Restored,)).unwrap();
    assert_eq!(forms(&loaded, again), changed, "to the number");
    assert_eq!(serials(&loaded, again), serials(&world, warden));

    // Its old numbers back, each list is as it was.
    insert_ring(&mut world, "garnet", &[], &every_list(16.0));
    moved(&mut world, warden, &right, &left);
    assert_eq!(forms(&world, warden), worn);

    // A change of condition is one of numbers alone too (Sexton's step 8f),
    // through a restore as well, and undone it leaves nothing.
    assert!(set_item_condition(&mut world, warden, &left, 0.5));
    let half = forms(&world, warden);
    assert_eq!(sources(&half), order, "each line where it stood at half");
    assert_ne!(half, worn, "at half");
    assert_eq!(reads(&world), won, "its `override`s whole, still passed");
    let saved = capture_world(&world).unwrap();
    let (mut loaded, again) = named(16.0);
    restore_world(&mut loaded, &saved, &(Restored,)).unwrap();
    assert_eq!(forms(&loaded, again), half, "to the number");
    assert_eq!(serials(&loaded, again), serials(&world, warden));
    assert!(set_item_condition(&mut world, warden, &left, 1.0));
    assert_eq!(forms(&world, warden), worn);

    // Then the last status ends, and the sapphire's `override`s stand over
    // the garnet's.
    crate::damage::effects::end_effect_serial(&mut world, warden, last);
    assert_eq!(reads(&world), (32.0, 0.5, Some(0.25)));
    // Worn again with no line it leaves no place, so its next go last.
    insert_ring(&mut world, "garnet", &[], &json!([]));
    moved(&mut world, warden, &left, &right);
    assert!(garnets(&forms(&world, warden)).iter().all(Option::is_none));
    insert_ring(&mut world, "garnet", &[], &every_list(16.0));
    moved(&mut world, warden, &right, &left);
    assert_eq!(reads(&world), (16.0, 0.25, Some(0.125)));
    // So from a condition of 0, where it gave none: past the sapphire's,
    // put on again after it.
    let whole = ItemPlace::worn("whole");
    moved(&mut world, warden, &whole, &ItemPlace::Cell(1));
    moved(&mut world, warden, &ItemPlace::Cell(1), &whole);
    assert_eq!(reads(&world), (32.0, 0.5, Some(0.25)));
    assert!(set_item_condition(&mut world, warden, &left, 0.0));
    assert!(garnets(&forms(&world, warden)).iter().all(Option::is_none));
    assert!(set_item_condition(&mut world, warden, &left, 1.0));
    assert_eq!(reads(&world), (16.0, 0.25, Some(0.125)));
}

#[test]
fn a_worn_item_worn_again_crosses_no_band() {
    use crate::foundation::stats::StatBoundsList;
    use crate::sim::{BandCrossed, SimPlugin, SimState};

    let (mut world, mut schedule) = bodied_rig();
    SimPlugin::new().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    world.register_event::<BandCrossed>();
    // Comfort reads pace, which the ring alone takes past its band.
    let declared: StatBoundsList = serde_json::from_value(json!({
        "pace": {},
        "comfort": { "from": { "stat": "pace" }, "bands": [
            { "above": 0.5, "grant": [HOODED] }
        ] }
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("eased", declared);
    let paced = json!([{ "stat": "pace", "modifier": { "add": 1 } }]);
    insert_ring(&mut world, "ring", &[], &paced);
    let wearer = bodied(&mut world, sited_bag(1).with_item(Item::new("ring")));
    let stats = world.get_mut::<Stats>(wearer).unwrap();
    stats.set_base("pace", 0.0);
    stats.set_base("comfort", 0.0);
    world.insert(wearer, SimState::new());
    step(&mut world, &mut schedule);
    // The crossings a move makes, entered or left, and whether the band
    // holds after.
    let mut crossed = |world: &mut World, from: &ItemPlace, to: &ItemPlace| {
        moved(world, wearer, from, to);
        let mut entered = Vec::new();
        for _ in 0..2 {
            step(world, &mut schedule);
            let queue = world.resource::<EventQueue<BandCrossed>>();
            entered.extend(queue.iter().map(|crossing| crossing.entered));
        }
        (entered, world.get::<Tags>(wearer).unwrap().has(HOODED))
    };
    let cell = ItemPlace::Cell(0);
    let (left, right) = (ItemPlace::worn("left"), ItemPlace::worn("right"));
    assert_eq!(crossed(&mut world, &cell, &left), (vec![true], true));
    assert_eq!(
        crossed(&mut world, &left, &right),
        (Vec::new(), true),
        "worn again, it is never read as off"
    );
    assert_eq!(crossed(&mut world, &right, &cell), (vec![false], false));
}

#[test]
fn a_dead_wearers_item_is_worn_again_and_kept_through_a_restore() {
    let named = || {
        let (mut world, _) = bodied_rig();
        let warden = bodied(&mut world, sited_bag(1).with_item(Item::new("ring")));
        world.insert(warden, Health::new(5.0));
        saves::name(&mut world, warden, None, "warden").unwrap();
        (world, warden)
    };
    // The ring's line, its grant at the arm it is worn on and its status.
    let wears = |world: &World, warden: Entity, slot: &str, site: &str, damage: f32| {
        assert_eq!(damage_of(world, warden), damage, "{slot}");
        assert_eq!(found(world, warden, RINGED), [site]);
        let held = inventory(world, warden).unwrap().slot(slot).unwrap();
        assert_eq!((held.status(), serials(world, warden)), (Some(0), vec![0]));
    };
    let (left, right) = (ItemPlace::worn("left"), ItemPlace::worn("right"));
    for despawning in [false, true] {
        let (mut world, warden) = named();
        moved(&mut world, warden, &ItemPlace::Cell(0), &left);
        wears(&world, warden, "left", "arm.left", 12.0);
        if despawning {
            world.insert(warden, Despawning);
        } else {
            crate::damage::health::damage(&mut world, warden, 9.0);
            assert!(world.get::<Health>(warden).unwrap().is_dead());
        }
        // Reloaded under it, the ring is worn again by a move.
        insert_ring(&mut world, "ring", &[RINGED], &adding(1));
        moved(&mut world, warden, &left, &right);
        wears(&world, warden, "right", "arm.right", 11.0);
        // And by a change of its condition.
        assert!(set_item_condition(&mut world, warden, &right, 0.5));
        wears(&world, warden, "right", "arm.right", 10.5);
        // What it did not carry is refused it, as ever.
        let late = EffectRequest::new(warden, DataRef::inline(Effect::new()));
        assert_eq!(late.apply(&mut world), Applied::Ignored);
        if despawning {
            continue;
        }
        let saved = capture_world(&world).unwrap();
        let (mut loaded, again) = named();
        restore_world(&mut loaded, &saved, &(Restored,)).unwrap();
        assert!(loaded.get::<Health>(again).unwrap().is_dead());
        // The day's ring adds 2: half of it.
        wears(&loaded, again, "right", "arm.right", 11.0);
    }
}
