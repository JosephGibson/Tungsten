use super::*;
use crate::ai::cover::threat_of;
use crate::ai::mind::MindEntry;
use crate::ai::perception::{Perception, PerceptionPlugin};
use crate::ai::squad::{Squad, SquadBoard, SquadPlugin, Squads};
use crate::foundation::tags::TagsPlugin;
use crate::motion::target::{Measure, Resolver, Target};
use crate::nav::search::tests::allocations;
use glam::Vec2;
use serde_json::json;
use tungsten_core::physics::{Collider, PhysicsPlugin, Position, RigidBodyBundle};
use tungsten_core::save::{self, capture_world, restore_world};
use tungsten_core::{Bundle, CommandBuffer, Stage, TilemapRegistry, Time};

const DT: f32 = 1.0 / 60.0;

/// The relations alone.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    RelationsPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

/// One fixed step, its commands flushed.
fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

/// The `factions` entry `id`.
pub(crate) fn faction(world: &mut World, id: &str, value: serde_json::Value) {
    let entry: FactionEntry = serde_json::from_value(value).unwrap();
    world.resource_mut::<DataRegistry>().insert(id, entry);
}

/// A character of faction `name`.
fn member(world: &mut World, name: &str) -> Entity {
    world.spawn_with((Relations::new(name),))
}

/// The watch, hostile to brigands, and the brigands, neutral to all.
pub(crate) fn watch_and_brigands(world: &mut World) {
    faction(
        world,
        "watch",
        json!({ "stance": { "brigands": "hostile" } }),
    );
    faction(world, "brigands", json!({}));
}

/// A built rig given the relations: the plugin, the schedule resolved
/// again, the watch and the brigands; the sites' tests share it.
pub(crate) fn add_relations(world: &mut World, schedule: &mut Schedule) {
    RelationsPlugin.build(schedule, world);
    schedule.resolve().unwrap();
    watch_and_brigands(world);
}

/// A bare World given the relations, for a site's test that runs no
/// schedule: the plugin's resources, the watch and the brigands.
pub(crate) fn bare_relations(world: &mut World) {
    RelationsPlugin.build(&mut Schedule::new(), world);
    watch_and_brigands(world);
}

/// The relations system once, as a step runs it: the table made and each
/// character placed.
pub(crate) fn place(world: &mut World) {
    run(world);
}

#[test]
fn the_matrix_is_one_sided() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let watchman = member(&mut world, "watch");
    let brigand = member(&mut world, "brigands");
    step(&mut world, &mut schedule);
    assert_eq!(stance(&world, watchman, brigand), Stance::Hostile);
    assert!(hostile(&world, watchman, brigand));
    assert_eq!(stance(&world, brigand, watchman), Stance::Neutral);
    let table = world.resource::<FactionTable>();
    assert_eq!(table.len(), 2);
    assert_eq!(table.between("watch", "brigands"), Some(Stance::Hostile));
    assert_eq!(table.between("brigands", "watch"), Some(Stance::Neutral));
    assert_eq!(table.id("brigands"), Some(0), "places go by ID order");
    assert_eq!(table.id("watch"), Some(1));
}

#[test]
fn its_own_members_are_friendly_unless_it_names_itself() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    faction(
        &mut world,
        "feud",
        json!({ "stance": { "feud": "hostile" } }),
    );
    let watchmen = [member(&mut world, "watch"), member(&mut world, "watch")];
    let feuding = [member(&mut world, "feud"), member(&mut world, "feud")];
    step(&mut world, &mut schedule);
    assert_eq!(stance(&world, watchmen[0], watchmen[1]), Stance::Friendly);
    assert_eq!(stance(&world, feuding[0], feuding[1]), Stance::Hostile);
    assert_eq!(
        stance(&world, feuding[0], feuding[0]),
        Stance::Friendly,
        "the same entity is friendly"
    );
}

#[test]
fn a_default_names_the_rest() {
    let (mut world, mut schedule) = rig();
    faction(
        &mut world,
        "wolves",
        json!({ "stance": { "pack": "friendly" }, "default": "hostile" }),
    );
    faction(&mut world, "pack", json!({}));
    faction(&mut world, "sheep", json!({}));
    let wolf = member(&mut world, "wolves");
    let packmate = member(&mut world, "pack");
    let sheep = member(&mut world, "sheep");
    step(&mut world, &mut schedule);
    assert_eq!(stance(&world, wolf, sheep), Stance::Hostile);
    assert_eq!(stance(&world, wolf, packmate), Stance::Friendly);
    assert_eq!(stance(&world, sheep, wolf), Stance::Neutral);
}

#[test]
fn an_unknown_faction_reads_as_none_and_is_logged_once() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let watchman = member(&mut world, "watch");
    let ghosts = [member(&mut world, "ghosts"), member(&mut world, "ghosts")];
    for _ in 0..3 {
        step(&mut world, &mut schedule);
    }
    assert_eq!(stance(&world, watchman, ghosts[0]), Stance::Neutral);
    assert_eq!(stance(&world, ghosts[0], watchman), Stance::Neutral);
    assert_eq!(stance(&world, ghosts[0], ghosts[1]), Stance::Neutral);
    assert_eq!(
        world.resource::<FactionTable>().warned,
        vec!["ghosts".to_owned()],
        "one line for the name, however many hold it"
    );
}

#[test]
fn a_stance_naming_no_entry_is_ignored() {
    let (mut world, mut schedule) = rig();
    faction(
        &mut world,
        "watch",
        json!({ "stance": { "ghosts": "hostile" }, "default": "friendly" }),
    );
    faction(&mut world, "brigands", json!({}));
    let watchman = member(&mut world, "watch");
    let brigand = member(&mut world, "brigands");
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<FactionTable>().len(), 2);
    assert_eq!(stance(&world, watchman, brigand), Stance::Friendly);
}

#[test]
fn no_faction_reads_neutral() {
    let (mut world, mut schedule) = rig();
    faction(&mut world, "watch", json!({ "default": "hostile" }));
    let watchman = member(&mut world, "watch");
    let stray = world.spawn_with((Relations::default(),));
    let bare = world.spawn();
    step(&mut world, &mut schedule);
    for other in [stray, bare] {
        assert_eq!(stance(&world, watchman, other), Stance::Neutral);
        assert_eq!(stance(&world, other, watchman), Stance::Neutral);
    }
    assert_eq!(stance(&world, bare, bare), Stance::Friendly);
    assert_eq!(
        stance(&World::new(), watchman, stray),
        Stance::Neutral,
        "no table"
    );
}

#[test]
fn the_table_follows_its_entries_changed_added_and_gone() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let watchman = member(&mut world, "watch");
    let brigand = member(&mut world, "brigands");
    step(&mut world, &mut schedule);
    let first = world.resource::<FactionTable>().generation;
    step(&mut world, &mut schedule);
    assert_eq!(
        world.resource::<FactionTable>().generation,
        first,
        "unchanged entries keep the table"
    );
    // Changed: the watch makes peace.
    faction(
        &mut world,
        "watch",
        json!({ "stance": { "brigands": "friendly" } }),
    );
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<FactionTable>().generation, first + 1);
    assert_eq!(stance(&world, watchman, brigand), Stance::Friendly);
    // Added: `abbey` sorts first, so each place moves on by one.
    faction(&mut world, "abbey", json!({ "default": "friendly" }));
    let monk = member(&mut world, "abbey");
    step(&mut world, &mut schedule);
    let table = world.resource::<FactionTable>();
    assert_eq!((table.len(), table.id("watch")), (3, Some(2)));
    assert_eq!(stance(&world, watchman, brigand), Stance::Friendly);
    assert_eq!(stance(&world, monk, brigand), Stance::Friendly);
    assert_eq!(world.get::<Relations>(watchman).unwrap().id, 2);
    // Gone: the brigands' entry leaves, so a brigand has no faction.
    let mut data = DataRegistry::new();
    data.register::<FactionEntry>(FACTIONS);
    for (id, value) in [
        ("abbey", json!({ "default": "friendly" })),
        ("watch", json!({ "stance": { "brigands": "friendly" } })),
    ] {
        data.insert(id, serde_json::from_value::<FactionEntry>(value).unwrap());
    }
    world.insert_resource(data);
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<FactionTable>().len(), 2);
    assert_eq!(stance(&world, watchman, brigand), Stance::Neutral);
    assert_eq!(stance(&world, monk, watchman), Stance::Friendly);
}

#[test]
fn a_stale_place_is_found_by_name_before_the_system_runs() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let watchman = member(&mut world, "watch");
    step(&mut world, &mut schedule);
    // Spawned after the step: its place is not cached yet.
    let brigand = member(&mut world, "brigands");
    assert_eq!(world.get::<Relations>(brigand).unwrap().id, NO_FACTION);
    assert_eq!(stance(&world, watchman, brigand), Stance::Hostile);
}

#[test]
fn who_reads_its_tags_then_its_stance() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let watchman = member(&mut world, "watch");
    let brigand = world.spawn_with((Relations::new("brigands"), Tags::new(["character"])));
    let townsman = world.spawn_with((Tags::new(["character"]),));
    let crate_ = world.spawn_with((Relations::new("brigands"),));
    step(&mut world, &mut schedule);
    let characters = Who::new(TagFilter::new().any(["character"]));
    assert!(characters.matches(&world, watchman, brigand));
    assert!(characters.matches(&world, watchman, townsman));
    assert!(!characters.matches(&world, watchman, crate_), "untagged");
    let foes = characters.clone().with_stance(Stance::Hostile);
    assert!(foes.matches(&world, watchman, brigand));
    assert!(!foes.matches(&world, watchman, townsman), "neutral");
    assert!(!foes.matches(&world, watchman, crate_), "the tags first");
    let either = foes.clone().with_stance(Stance::Neutral);
    assert!(either.matches(&world, watchman, townsman));
    // Its data form: a name or a list, never an empty one.
    let parsed: Who =
        serde_json::from_value(json!({ "any": ["character"], "stance": "hostile" })).unwrap();
    assert_eq!(parsed, foes);
    let listed: Who =
        serde_json::from_value(json!({ "any": ["character"], "stance": ["neutral", "hostile"] }))
            .unwrap();
    assert_eq!(listed, either);
    assert_eq!(
        serde_json::to_value(&either).unwrap(),
        json!({ "any": ["character"], "stance": ["hostile", "neutral"] })
    );
    assert_eq!(
        serde_json::to_value(&characters).unwrap(),
        json!({ "any": ["character"] })
    );
    for refused in [
        json!({ "any": ["character"], "stance": [] }),
        json!({ "any": ["character"], "stance": "angry" }),
        json!({ "any": ["Character"] }),
        json!({ "any": ["character"], "stances": "hostile" }),
    ] {
        assert!(
            serde_json::from_value::<Who>(refused.clone()).is_err(),
            "{refused}"
        );
    }
}

#[test]
fn relations_take_their_defaults_and_refuse_past_their_bounds() {
    let def: RelationsDef = serde_json::from_value(json!({})).unwrap();
    let relations = Relations::from(def);
    assert_eq!((relations.faction(), relations.most()), (None, 16));
    let def: RelationsDef =
        serde_json::from_value(json!({ "faction": "watch", "most": 64 })).unwrap();
    assert_eq!(Relations::from(def), Relations::new("watch").with_most(64));
    for refused in [
        json!({ "most": 0 }),
        json!({ "most": 65 }),
        json!({ "faction": "watch", "kin": "x" }),
    ] {
        assert!(
            serde_json::from_value::<RelationsDef>(refused.clone()).is_err(),
            "{refused}"
        );
    }
    for refused in [
        json!({ "default": "angry" }),
        json!({ "stance": { "a": "x" } }),
    ] {
        assert!(
            serde_json::from_value::<FactionEntry>(refused.clone()).is_err(),
            "{refused}"
        );
    }
}

#[test]
fn the_saved_faction_round_trips() {
    #[derive(Debug, Clone, Copy)]
    struct Restored;

    let named = |world: &mut World, name: &str, relations: Relations| {
        let entity = world.spawn_with((relations,));
        save::name(world, entity, None, name).unwrap();
        entity
    };
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let watchman = named(&mut world, "watchman", Relations::default());
    named(&mut world, "brigand", Relations::new("brigands"));
    // Play makes the stray a watchman keeping 8 opinions.
    *world.get_mut::<Relations>(watchman).unwrap() = Relations::new("watch").with_most(8);
    step(&mut world, &mut schedule);
    let saved = capture_world(&world).unwrap();

    let (mut loaded, mut loaded_schedule) = rig();
    watch_and_brigands(&mut loaded);
    let watchman = named(&mut loaded, "watchman", Relations::default());
    let brigand = named(&mut loaded, "brigand", Relations::new("brigands"));
    step(&mut loaded, &mut loaded_schedule);
    restore_world(&mut loaded, &saved, &(Restored,)).unwrap();
    let back = loaded.get::<Relations>(watchman).unwrap();
    assert_eq!((back.faction(), back.most()), (Some("watch"), 8));
    assert_eq!(
        stance(&loaded, watchman, brigand),
        Stance::Hostile,
        "found by name before the next step"
    );
    step(&mut loaded, &mut loaded_schedule);
    assert_eq!(stance(&loaded, watchman, brigand), Stance::Hostile);
    let form = serde_json::to_value(RelationsSave::from(&Relations::new("watch"))).unwrap();
    assert_eq!(form, json!({ "faction": "watch", "most": 16 }));
}

#[test]
fn stance_allocates_nothing_in_a_steady_step() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let members: Vec<Entity> = (0..32)
        .map(|i| member(&mut world, if i % 2 == 0 { "watch" } else { "brigands" }))
        .collect();
    for _ in 0..3 {
        step(&mut world, &mut schedule);
    }
    let before = allocations();
    let mut hostiles = 0;
    for &viewer in &members {
        for &other in &members {
            hostiles += usize::from(hostile(&world, viewer, other));
        }
    }
    assert_eq!(allocations() - before, 0, "stance allocates nothing");
    assert_eq!(hostiles, 16 * 16);
}

#[test]
fn the_sites_keep_their_sizes() {
    // At `feff11f5`: a stance sits in spare bytes, so none grows.
    assert_eq!(std::mem::size_of::<Target>(), 80);
    assert_eq!(std::mem::size_of::<Perception>(), 480);
    assert_eq!(std::mem::size_of::<SquadBoard>(), 224);
}

/// The watch, regarding a rated wayfarer by the game counter `rep_watch`;
/// the brigands; the wayfarers, rated; the traders, whose `trust` is a
/// member's opinion of a rated character.
fn rated_factions(world: &mut World) {
    faction(
        world,
        "watch",
        json!({
            "stance": { "brigands": "hostile" },
            "reputation": { "counter": "rep_watch", "hostile_below": -20, "friendly_from": 20 }
        }),
    );
    faction(world, "brigands", json!({}));
    faction(world, "wayfarers", json!({ "rated": true }));
    faction(
        world,
        "traders",
        json!({ "opinion": { "counter": "trust", "hostile_below": -25, "friendly_from": 25 } }),
    );
}

/// `holder`'s sparse opinions' values, in their order.
fn held_values(world: &World, holder: Entity) -> Vec<i8> {
    let relations = world.get::<Relations>(holder).unwrap();
    relations
        .opinions
        .iter()
        .map(|opinion| opinion.value)
        .collect()
}

#[test]
fn opinions_are_bounded_one_an_entity() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let watchman = world.spawn_with((Relations::new("watch").with_most(2),));
    let [a, b, c] = std::array::from_fn(|_| member(&mut world, "brigands"));
    step(&mut world, &mut schedule);
    assert!(set_opinion(&mut world, watchman, a, 250));
    assert_eq!(opinion(&world, watchman, a), 100, "clamped high");
    for _ in 0..2 {
        assert!(add_opinion(&mut world, watchman, b, -90));
    }
    assert_eq!(opinion(&world, watchman, b), -100, "clamped low");
    assert_eq!(held_values(&world, watchman), [100, -100], "one an entity");
    assert_eq!(opinion(&world, watchman, c), 0, "none held reads 0");
    assert!(
        !set_opinion(&mut world, watchman, c, -10),
        "weaker, so dropped"
    );
    assert_eq!(held_values(&world, watchman), [100, -100], "at most `most`");
    assert!(
        !set_opinion(&mut world, watchman, watchman, 50),
        "none of itself"
    );
    let bare = world.spawn();
    assert!(
        !add_opinion(&mut world, bare, watchman, 50),
        "none without relations"
    );
    assert_eq!(opinion(&world, bare, watchman), 0);
}

#[test]
fn a_full_holder_replaces_its_weakest_when_as_strong() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let watchman = world.spawn_with((Relations::new("watch").with_most(3),));
    let [ally, rogue, guide, rival, stray] =
        std::array::from_fn(|_| member(&mut world, "brigands"));
    step(&mut world, &mut schedule);
    for (of, value) in [(ally, 50), (rogue, -10), (guide, 30)] {
        set_opinion(&mut world, watchman, of, value);
    }
    let read = |world: &World, of: [Entity; 2]| of.map(|of| opinion(world, watchman, of));
    // -20 is stronger than the rogue's -10, the weakest: it takes its place.
    set_opinion(&mut world, watchman, rival, -20);
    assert_eq!(read(&world, [rogue, rival]), [0, -20]);
    // 15 is weaker than the weakest, the rival's -20: dropped.
    set_opinion(&mut world, watchman, stray, 15);
    assert_eq!(
        opinion(&world, watchman, stray),
        0,
        "a weaker one is dropped"
    );
    // 20 is as strong: it takes the rival's place.
    set_opinion(&mut world, watchman, stray, 20);
    assert_eq!(read(&world, [rival, stray]), [0, 20]);
    // One held moves in place, however weak.
    set_opinion(&mut world, watchman, ally, 1);
    assert_eq!(held_values(&world, watchman), [1, 20, 30]);
}

#[test]
fn a_full_holder_replaces_one_of_the_gone_first() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let watchman = world.spawn_with((Relations::new("watch").with_most(2),));
    let [slain, rival, stray] = std::array::from_fn(|_| member(&mut world, "brigands"));
    step(&mut world, &mut schedule);
    set_opinion(&mut world, watchman, slain, -100);
    set_opinion(&mut world, watchman, rival, 90);
    world.despawn(slain);
    // 10 is weaker than both, but the slain brigand's -100 holds no one.
    assert!(set_opinion(&mut world, watchman, stray, 10));
    assert_eq!(held_values(&world, watchman), [10, 90]);
    assert_eq!(opinion(&world, watchman, stray), 10);
}

#[test]
fn a_tie_replaces_the_lowest_order_key() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let watchman = world.spawn_with((Relations::new("watch").with_most(2),));
    let [a, b, c, d] = std::array::from_fn(|_| member(&mut world, "brigands"));
    step(&mut world, &mut schedule);
    set_opinion(&mut world, watchman, b, 40);
    set_opinion(&mut world, watchman, a, -40);
    // Not saving: the lowest entity index, a, though b came first.
    set_opinion(&mut world, watchman, c, 40);
    let read = |world: &World, of: [Entity; 3]| of.map(|of| opinion(world, watchman, of));
    assert_eq!(read(&world, [a, b, c]), [0, 40, 40]);
    // Saving: saved entities first, by save ID, so the named c before b.
    save::name(&mut world, c, None, "c").unwrap();
    set_opinion(&mut world, watchman, d, -40);
    assert_eq!(read(&world, [b, c, d]), [40, 0, -40]);
}

#[test]
fn zero_removes_an_opinion() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let watchman = member(&mut world, "watch");
    let [a, b] = std::array::from_fn(|_| member(&mut world, "brigands"));
    step(&mut world, &mut schedule);
    set_opinion(&mut world, watchman, a, 30);
    set_opinion(&mut world, watchman, b, -30);
    assert!(add_opinion(&mut world, watchman, a, -30), "added to zero");
    assert_eq!(held_values(&world, watchman), [-30]);
    assert!(set_opinion(&mut world, watchman, b, 0), "set to zero");
    assert!(held_values(&world, watchman).is_empty());
    assert!(set_opinion(&mut world, watchman, a, 0), "a zero not held");
    assert!(held_values(&world, watchman).is_empty());
}

#[test]
fn a_linked_counter_is_the_opinion_of_a_rated_other() {
    let (mut world, mut schedule) = rig();
    rated_factions(&mut world);
    let trader = world.spawn_with((Relations::new("traders"), Counters::new().with("trust", 0)));
    let unlinked = member(&mut world, "traders");
    let wayfarer = member(&mut world, "wayfarers");
    let brigand = member(&mut world, "brigands");
    step(&mut world, &mut schedule);
    let trust = |world: &World| world.get::<Counters>(trader).unwrap().get("trust");
    assert!(add_opinion(&mut world, trader, wayfarer, -30));
    assert_eq!(trust(&world), -30, "the counter moved");
    assert!(held_values(&world, trader).is_empty(), "no sparse entry");
    assert_eq!(opinion(&world, trader, wayfarer), -30);
    assert_eq!(stance(&world, trader, wayfarer), Stance::Hostile);
    // The counter moved by anything else is the same opinion, clamped.
    world.get_mut::<Counters>(trader).unwrap().set("trust", 400);
    assert_eq!(opinion(&world, trader, wayfarer), 100);
    assert_eq!(stance(&world, trader, wayfarer), Stance::Friendly);
    // An other not rated keeps a sparse entry.
    assert!(add_opinion(&mut world, trader, brigand, -30));
    assert_eq!(
        (trust(&world), opinion(&world, trader, brigand)),
        (400, -30)
    );
    // So does a holder without the counter, for a rated other too.
    assert!(add_opinion(&mut world, unlinked, wayfarer, 40));
    assert_eq!(opinion(&world, unlinked, wayfarer), 40);
    assert!(world.get::<Counters>(unlinked).is_none());
}

#[test]
fn reputation_bands_read_the_game_counter() {
    let (mut world, mut schedule) = rig();
    rated_factions(&mut world);
    let watchman = member(&mut world, "watch");
    let wayfarer = member(&mut world, "wayfarers");
    let brigand = member(&mut world, "brigands");
    step(&mut world, &mut schedule);
    assert_eq!(
        stance(&world, watchman, wayfarer),
        Stance::Neutral,
        "no game counters read 0"
    );
    world.insert_resource(Counters::new());
    let read = |world: &mut World, value: i64| {
        world.resource_mut::<Counters>().set("rep_watch", value);
        stance(world, watchman, wayfarer)
    };
    assert_eq!(
        [-21, -20, 19, 20].map(|value| read(&mut world, value)),
        [
            Stance::Hostile,
            Stance::Neutral,
            Stance::Neutral,
            Stance::Friendly
        ]
    );
    assert_eq!(
        stance(&world, watchman, brigand),
        Stance::Hostile,
        "only a rated other"
    );
    assert_eq!(
        stance(&world, wayfarer, watchman),
        Stance::Neutral,
        "a rated character's own view is its faction's"
    );
}

#[test]
fn stance_takes_the_first_decisive_reading() {
    let (mut world, mut schedule) = rig();
    rated_factions(&mut world);
    faction(
        &mut world,
        "patrol",
        json!({
            "stance": { "brigands": "hostile", "wayfarers": "hostile" },
            "reputation": { "counter": "rep_watch" }
        }),
    );
    world.insert_resource(Counters::new().with("rep_watch", 50));
    let patrol = member(&mut world, "patrol");
    let drifter = world.spawn_with((Relations::default(),));
    let wayfarer = member(&mut world, "wayfarers");
    let brigand = member(&mut world, "brigands");
    step(&mut world, &mut schedule);
    // (1) The same entity.
    assert_eq!(stance(&world, patrol, patrol), Stance::Friendly);
    // (2) A viewer without a faction, whatever it holds.
    assert!(set_opinion(&mut world, drifter, brigand, -100));
    assert_eq!(stance(&world, drifter, brigand), Stance::Neutral);
    // (4) The reputation over the matrix's hostile.
    assert_eq!(stance(&world, patrol, wayfarer), Stance::Friendly);
    // (3) The opinion over the reputation.
    set_opinion(&mut world, patrol, wayfarer, -60);
    assert_eq!(stance(&world, patrol, wayfarer), Stance::Hostile);
    // (3) Over the matrix too: a friend among the brigands.
    set_opinion(&mut world, patrol, brigand, 60);
    assert_eq!(stance(&world, patrol, brigand), Stance::Friendly);
    // (5) The matrix, read last.
    set_opinion(&mut world, patrol, brigand, 0);
    assert_eq!(stance(&world, patrol, brigand), Stance::Hostile);
}

#[test]
fn a_neutral_band_falls_through() {
    let (mut world, mut schedule) = rig();
    rated_factions(&mut world);
    world.insert_resource(Counters::new().with("rep_watch", 0));
    let watchman = member(&mut world, "watch");
    let wayfarer = member(&mut world, "wayfarers");
    let brigand = member(&mut world, "brigands");
    faction(
        &mut world,
        "wayfarers",
        json!({ "rated": true, "stance": { "watch": "hostile" } }),
    );
    step(&mut world, &mut schedule);
    // A neutral opinion leaves the matrix: never merely neutral.
    set_opinion(&mut world, watchman, brigand, 10);
    assert_eq!(stance(&world, watchman, brigand), Stance::Hostile);
    // A neutral opinion and a neutral reputation leave the matrix's.
    set_opinion(&mut world, watchman, wayfarer, -10);
    assert_eq!(stance(&world, watchman, wayfarer), Stance::Neutral);
    assert_eq!(stance(&world, wayfarer, watchman), Stance::Hostile);
    set_opinion(&mut world, wayfarer, watchman, 24);
    assert_eq!(stance(&world, wayfarer, watchman), Stance::Hostile);
    set_opinion(&mut world, wayfarer, watchman, 25);
    assert_eq!(stance(&world, wayfarer, watchman), Stance::Friendly);
}

#[test]
fn a_faction_without_bands_reads_at_25() {
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    faction(
        &mut world,
        "wary",
        json!({ "opinion": { "hostile_below": -5, "friendly_from": 60 } }),
    );
    faction(&mut world, "townsfolk", json!({}));
    let watchman = member(&mut world, "watch");
    let wary = member(&mut world, "wary");
    let townsman = member(&mut world, "townsfolk");
    step(&mut world, &mut schedule);
    let read = |world: &mut World, holder: Entity, value: i64| {
        set_opinion(world, holder, townsman, value);
        stance(world, holder, townsman)
    };
    let bands = [
        Stance::Hostile,
        Stance::Neutral,
        Stance::Neutral,
        Stance::Friendly,
    ];
    assert_eq!(
        [-26, -25, 24, 25].map(|value| read(&mut world, watchman, value)),
        bands
    );
    assert_eq!(
        [-6, -5, 59, 60].map(|value| read(&mut world, wary, value)),
        bands
    );
    let entry: FactionEntry = serde_json::from_value(json!({ "opinion": {} })).unwrap();
    assert_eq!(entry.opinion, Some(DEFAULT_OPINION));
    for refused in [
        json!({ "opinion": { "hostile_below": 30, "friendly_from": 20 } }),
        json!({ "opinion": { "hostile_below": -101 } }),
        json!({ "opinion": { "counter": "Trust" } }),
        json!({ "reputation": {} }),
        json!({ "reputation": { "counter": "rep", "friendly_from": -30 } }),
        json!({ "rated": "yes" }),
    ] {
        assert!(
            serde_json::from_value::<FactionEntry>(refused.clone()).is_err(),
            "{refused}"
        );
    }
}

#[test]
fn opinions_round_trip_and_an_unsaved_object_drops() {
    #[derive(Debug, Clone, Copy)]
    struct Restored;

    let named = |world: &mut World, name: &str, relations: Relations| {
        let entity = world.spawn_with((relations,));
        save::name(world, entity, None, name).unwrap();
        entity
    };
    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let watchman = named(&mut world, "watchman", Relations::new("watch"));
    let brigand = named(&mut world, "brigand", Relations::new("brigands"));
    let stranger = member(&mut world, "brigands");
    step(&mut world, &mut schedule);
    set_opinion(&mut world, watchman, stranger, -50);
    set_opinion(&mut world, watchman, brigand, 70);
    let saved = capture_world(&world).unwrap();
    assert_eq!(saved.dropped_refs(), 1, "the stranger's reference, counted");

    let (mut loaded, mut loaded_schedule) = rig();
    watch_and_brigands(&mut loaded);
    let watchman = named(&mut loaded, "watchman", Relations::new("watch"));
    let brigand = named(&mut loaded, "brigand", Relations::new("brigands"));
    step(&mut loaded, &mut loaded_schedule);
    restore_world(&mut loaded, &saved, &(Restored,)).unwrap();
    assert_eq!(opinion(&loaded, watchman, brigand), 70);
    assert_eq!(
        held_values(&loaded, watchman),
        [70],
        "the stranger's dropped"
    );
    assert_eq!(
        stance(&loaded, watchman, brigand),
        Stance::Friendly,
        "the opinion over the matrix"
    );
    let form = serde_json::to_value(RelationsSave::from(
        loaded.get::<Relations>(watchman).unwrap(),
    ))
    .unwrap();
    assert_eq!(
        form,
        json!({ "faction": "watch", "most": 16, "opinions": [70] })
    );
}

#[test]
#[ignore = "known issue: an area's entry keeps an opinion of an entity that did not come back"]
fn an_areas_entry_drops_an_opinion_whose_entity_did_not_come_back() {
    use tungsten_core::assets::{Room, RoomRegistry};
    use tungsten_core::{PrefabData, PrefabRegistry};

    #[derive(Debug, Clone, Copy)]
    struct Restored;

    /// The post spawned and entered: its guard.
    fn enter(world: &mut World) -> Entity {
        world.spawn_room("post", Vec2::ZERO, &(Restored,)).unwrap();
        save::enter_area(world, "post", &(Restored,)).unwrap();
        let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
        world.flush_reusing(&mut commands);
        world.insert_resource(commands);
        world
            .query::<(Entity, &Relations)>()
            .find(|(_, relations)| relations.faction() == Some("watch"))
            .map(|(entity, _)| entity)
            .expect("the post's guard")
    }

    let (mut world, mut schedule) = rig();
    watch_and_brigands(&mut world);
    let mut prefabs = PrefabRegistry::new();
    let guard: PrefabData = serde_json::from_value(json!({
        "tag": "guard", "components": { "relations": { "faction": "watch" } }
    }))
    .unwrap();
    prefabs.insert("guard".to_owned(), guard);
    world.insert_resource(prefabs);
    world.insert_resource(RoomRegistry::new());
    let post = json!({ "version": 1, "cell": [16, 16], "size": [8, 8],
        "objects": [{ "id": "guard", "prefab": "guard", "at": [2, 2] }] });
    world
        .insert_room("post", Room::from_json(&post.to_string()).unwrap())
        .unwrap();
    let guard = enter(&mut world);
    // The player, saved outside the post; the thief, a body that goes.
    let player = member(&mut world, "brigands");
    save::name(&mut world, player, None, "player").unwrap();
    let thief = member(&mut world, "brigands");
    step(&mut world, &mut schedule);
    assert!(set_opinion(&mut world, guard, thief, -60));
    assert!(set_opinion(&mut world, guard, player, 30));
    world.despawn(thief);
    world.unload_room("post").unwrap();
    assert!(!world.is_alive(guard), "the guard left with its area");
    let guard = enter(&mut world);
    assert_eq!(opinion(&world, guard, player), 30, "the player's came back");
    assert_eq!(
        held_values(&world, guard),
        [30],
        "the thief's dropped with its reference"
    );
}

#[test]
fn opinions_allocate_nothing_once_placed() {
    let (mut world, mut schedule) = rig();
    rated_factions(&mut world);
    world.insert_resource(Counters::new().with("rep_watch", -30));
    let watchmen: Vec<Entity> = (0..8)
        .map(|_| world.spawn_with((Relations::new("watch").with_most(4),)))
        .collect();
    let traders: Vec<Entity> = (0..8)
        .map(|_| world.spawn_with((Relations::new("traders"), Counters::new().with("trust", 0))))
        .collect();
    let others: Vec<Entity> = (0..8)
        .map(|i| {
            member(
                &mut world,
                if i % 2 == 0 { "wayfarers" } else { "brigands" },
            )
        })
        .collect();
    for _ in 0..3 {
        step(&mut world, &mut schedule);
    }
    let before = allocations();
    let mut hostiles = 0;
    for round in 0..6_i64 {
        for &holder in watchmen.iter().chain(&traders) {
            for (at, &other) in (0_i64..).zip(&others) {
                // -40 to 40 by 20, zero among them: pushes, replaces, removes.
                set_opinion(&mut world, holder, other, (round + at) % 5 * 20 - 40);
                add_opinion(&mut world, holder, other, 5);
                hostiles += usize::from(hostile(&world, holder, other));
            }
        }
    }
    assert_eq!(allocations() - before, 0, "opinions allocate nothing");
    assert!(hostiles > 0);
    for &watchman in &watchmen {
        assert!(held_values(&world, watchman).len() <= 4);
    }
}

/// A deterministic stream for the seeded worlds.
struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A value in `[-1, 1)`.
    fn unit(&mut self) -> f32 {
        (self.next() % 2000) as f32 / 1000.0 - 1.0
    }
}

/// A world of `count` characters in three teams and three factions whose
/// matrix is not all neutral, with every site's filter written without a
/// stance; `tags_only` makes it the reference.
fn seeded_world(seed: u64, count: usize, tags_only: bool) -> (World, Schedule, Vec<Entity>) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    if tags_only {
        world.insert_resource(TagsOnly);
    }
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    TagsPlugin::new()
        .with_tags(["team.a", "team.b", "team.c"])
        .build(&mut schedule, &mut world);
    PerceptionPlugin.build(&mut schedule, &mut world);
    SquadPlugin.build(&mut schedule, &mut world);
    RelationsPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    faction(&mut world, "a", json!({ "stance": { "b": "hostile" } }));
    faction(&mut world, "b", json!({ "default": "hostile" }));
    faction(
        &mut world,
        "c",
        json!({ "stance": { "a": "friendly", "c": "hostile" } }),
    );
    let mut rng = Seeded(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut characters = Vec::with_capacity(count);
    for i in 0..count {
        let team = ["a", "b", "c"][i % 3];
        let (see, with) = match team {
            "a" => (
                TagFilter::new().any(["team.b", "team.c"]),
                TagFilter::new().any(["team.a"]),
            ),
            "b" => (
                TagFilter::new().any(["team.a"]),
                TagFilter::new().any(["team.b", "team.c"]),
            ),
            _ => (
                TagFilter::new().any(["team.a", "team.b"]).none(["team.c"]),
                TagFilter::new().any(["team.c"]),
            ),
        };
        let perception = Perception::new()
            .with_sight(180.0, see)
            .with_look_every(0.1)
            .with_share(140.0, with)
            .with_memory(1.5, 4);
        let squad: Squad = serde_json::from_value(json!({
            "id": format!("squad_{team}"),
            "hostile": { "any": ["team.a", "team.b", "team.c"] }
        }))
        .unwrap();
        let at = Vec2::new(rng.unit() * 300.0 + 320.0, rng.unit() * 300.0 + 320.0);
        characters.push(world.spawn_with(
            RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(5.0))).with((
                Tags::new([format!("team.{team}")]),
                perception,
                squad,
                Relations::new(team),
            )),
        ));
    }
    (world, schedule, characters)
}

/// Every site's result in `world` for `characters`: each one's memory and
/// threat by a mind's `hostile`, each board's threat and each one's
/// nearest by a tag-only target, by both resolver doors.
#[derive(Debug, PartialEq)]
struct Results {
    memories: Vec<Vec<crate::ai::perception::Recall>>,
    threats: Vec<Option<crate::ai::cover::Threat>>,
    boards: Vec<(String, Option<crate::ai::squad::SquadThreat>)>,
    nearest: Vec<Option<(Option<Entity>, Vec2)>>,
}

fn results(world: &World, characters: &[Entity], entry: &MindEntry) -> Results {
    let target = Target::nearest(TagFilter::new().any(["team.a", "team.c"])).with_range(260.0);
    // A run uses one door, so each door has its own.
    let (mut now, mut by) = (Resolver::default(), Resolver::default());
    now.begin();
    by.begin();
    let lookup = |entity: Entity| world.get::<Position>(entity).map(|at| at.0);
    let mut nearest = Vec::new();
    for &seeker in characters {
        let from = world.get::<Position>(seeker).unwrap().0;
        nearest.push(now.resolve(world, &target, seeker, from, Measure::Now));
        nearest.push(by.resolve_by(world, &target, seeker, from, &lookup));
    }
    let mut boards: Vec<(String, Option<crate::ai::squad::SquadThreat>)> = world
        .resource::<Squads>()
        .boards()
        .map(|board| (board.id().to_owned(), board.threat()))
        .collect();
    boards.sort_by(|a, b| a.0.cmp(&b.0));
    Results {
        memories: characters
            .iter()
            .map(|&entity| world.get::<Perception>(entity).unwrap().memory().to_vec())
            .collect(),
        threats: characters
            .iter()
            .map(|&entity| threat_of(world, entity, entry))
            .collect(),
        boards,
        nearest,
    }
}

#[test]
fn filters_without_a_stance_read_as_before() {
    let entry: MindEntry = serde_json::from_value(json!({
        "considerations": [{ "input": "threat", "curve": "fresh" }],
        "hostile": { "any": ["team.a", "team.b"] }
    }))
    .unwrap();
    for (seed, count) in [(1_u64, 2_usize), (2, 7), (3, 16), (4, 29), (5, 45), (6, 64)] {
        let (mut world, mut schedule, characters) = seeded_world(seed, count, false);
        let (mut reference, mut reference_schedule, _) = seeded_world(seed, count, true);
        let mut walk = Seeded(seed | 2);
        let (mut seen, mut boarded) = (0, 0);
        for at in 0..200 {
            for &entity in &characters {
                let by = Vec2::new(walk.unit(), walk.unit()) * 3.0;
                for world in [&mut world, &mut reference] {
                    let position = &mut world.get_mut::<Position>(entity).unwrap().0;
                    *position = (*position + by).clamp(Vec2::ZERO, Vec2::splat(640.0));
                }
            }
            step(&mut world, &mut schedule);
            step(&mut reference, &mut reference_schedule);
            let got = results(&world, &characters, &entry);
            assert_eq!(
                got,
                results(&reference, &characters, &entry),
                "seed {seed}, {count} characters, step {at}"
            );
            seen += got.memories.iter().map(Vec::len).sum::<usize>();
            boarded += got
                .boards
                .iter()
                .filter(|(_, threat)| threat.is_some())
                .count();
        }
        if count > 2 {
            assert!(
                seen > 0,
                "seed {seed}: nothing was seen, so nothing compared"
            );
            assert!(boarded > 0, "seed {seed}: no board held a threat");
        }
    }
}

#[test]
#[ignore = "known issue: an opinion band bound of -128 overflows at its load"]
fn a_band_bound_of_minus_128_is_refused_at_load() {
    let loaded = std::panic::catch_unwind(|| {
        serde_json::from_value::<FactionEntry>(json!({ "opinion": { "hostile_below": -128 } }))
            .map(|_| ())
            .map_err(|err| err.to_string())
    });
    assert!(
        matches!(&loaded, Ok(Err(message)) if message.contains("hostile_below")),
        "a bound of -128 is a load error naming it, neither a panic nor accepted: {loaded:?}"
    );
}
