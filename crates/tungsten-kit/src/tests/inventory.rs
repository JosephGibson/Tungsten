use serde_json::{Value, json};
use tungsten_core::save::{self as saves, capture_world, restore_world};
use tungsten_core::{
    CommandBuffer, EventQueue, Plugin, PluginSet, PrefabRegistry, Schedule, Stage, Time,
};

use super::*;
use crate::damage::defense::Resist;
use crate::damage::effects::{EffectApplied, EffectExpired, Effects};
use crate::foundation::stats::Stats;
use crate::foundation::tags::Tags;
use crate::foundation::trace::KitTrace;
use crate::items::affix::Affix;
use crate::items::item::RolledAffix;
use crate::react::counters::Counters;
use crate::{KitPlugins, TagsPlugin};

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
    use crate::foundation::stats::Modifier;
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
