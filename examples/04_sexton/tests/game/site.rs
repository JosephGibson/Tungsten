//! The generated site (SX45): one a day, its day and the region's state
//! in its seed, kept through the day with its dead and replaced the next;
//! and the generator at each of the sixteen states, which `tungsten
//! check` sweeps as the raw seeds 0 to 15.

use example_04_sexton::features::site::{
    BLOCK, CACHE, GENERATOR, KINDS, LOCAL, OBJECTS_FROM, RAIDERS_FROM, day_of, state_of,
};
use example_04_sexton::features::trip::YARD;
use tungsten::core::assets::room::{Room, RoomRegistry};
use tungsten::kit::sim::add_delta;
use tungsten::kit::{Hit, kill};
use tungsten::testing::UiHarness;

use super::{
    district, find_named, harness, home, mend, player_entity, set_value, skip_to, start,
    step_until, to_site,
};

/// Room `id`'s document.
fn room_of<'a>(harness: &'a UiHarness, id: &str) -> &'a Room {
    let rooms = harness.world().resource::<RoomRegistry>();
    rooms.room(id).unwrap_or_else(|| panic!("a room `{id}`"))
}

/// The seed [`YARD`] was generated on.
fn seed(harness: &UiHarness) -> u64 {
    let rooms = harness.world().resource::<RoomRegistry>();
    rooms.generation(YARD).expect("the site is generated").seed
}

/// How many objects of each of [`KINDS`] `room` holds, by their prefabs.
fn counts(room: &Room) -> [usize; 3] {
    KINDS.map(|kind| {
        let of = room.objects.iter().filter(|object| object.prefab == kind);
        of.count()
    })
}

/// An object as a room lays it: its ID, its prefab and its cell point.
type Laid = (String, String, [f32; 2]);

/// What `room` lays: each block's rect, and each object.
fn laid(room: &Room) -> (Vec<[u32; 4]>, Vec<Laid>) {
    let blocks = room
        .shapes
        .iter()
        .filter(|shape| shape.id.starts_with(BLOCK));
    let objects = room.objects.iter();
    (
        blocks.filter_map(|shape| shape.rect).collect(),
        objects
            .map(|object| (object.id.clone(), object.prefab.clone(), object.at))
            .collect(),
    )
}

#[test]
fn the_site_is_the_days_and_the_seeds() {
    let mut harness = harness();
    start(&mut harness);
    let sexton = player_entity(&harness);
    to_site(&mut harness);
    let first = seed(&harness);
    let day_one = laid(room_of(&harness, YARD));
    assert_eq!(day_of(first), 1);
    assert_eq!(state_of(first).threat, 0, "a parish at its first discord");
    assert_eq!(counts(room_of(&harness, YARD)), state_of(first).counts());
    for (id, ..) in &day_one.1 {
        let name = format!("{YARD}.{id}");
        assert!(
            find_named(harness.world(), &name).is_some(),
            "`{id}` stands"
        );
    }

    // A foe killed, home and out again the same day: the kept site.
    let starveling = format!("{YARD}.starveling");
    let foe = find_named(harness.world(), &starveling).expect("the site's starveling");
    assert_eq!(kill(harness.world_mut(), foe), Hit::Killed);
    step_until(&mut harness, 120, "the starveling's end", |harness| {
        !harness.world().is_alive(foe)
    });
    home(&mut harness);
    to_site(&mut harness);
    assert_eq!(seed(&harness), first);
    assert!(
        find_named(harness.world(), &starveling).is_none(),
        "still dead"
    );
    home(&mut harness);

    // The next day's is another, by its own state, its threat the
    // district's as he leaves: a discord of 0.6 gives 2.
    assert!(add_delta(harness.world_mut(), sexton, "food", 1.0));
    skip_to(&mut harness, 2, 8.0);
    assert!(add_delta(harness.world_mut(), sexton, "food", 1.0));
    mend(&mut harness);
    let district = district(&harness);
    set_value(&mut harness, district, "discord", 0.6);
    to_site(&mut harness);
    let second = seed(&harness);
    assert_eq!(day_of(second), 2);
    assert_eq!(state_of(second).threat, 2);
    assert_ne!(second >> 16, first >> 16, "another draw");
    assert_eq!(counts(room_of(&harness, YARD)), state_of(second).counts());
    assert!(
        find_named(harness.world(), &starveling).is_some(),
        "a new starveling"
    );

    // Another game on the parish's seed lays day 1 alike.
    let mut other = super::harness();
    start(&mut other);
    to_site(&mut other);
    assert_eq!(seed(&other), first);
    assert_eq!(laid(room_of(&other, YARD)), day_one);
}

#[test]
fn sixteen_states_lay_their_objects_clear_of_the_walls() {
    let mut harness = harness();
    let mut states = Vec::new();
    for seed in 0..16_u64 {
        let prefix = format!("sweep{seed}");
        harness
            .world_mut()
            .generate_rooms(GENERATOR, seed, &prefix)
            .unwrap_or_else(|err| panic!("seed {seed}: {err}"));
        let room = room_of(&harness, &format!("{prefix}_{LOCAL}"));
        let state = state_of(seed);
        assert_eq!(counts(room), state.counts(), "seed {seed}");
        let caches = room.objects.iter().filter(|object| object.prefab == CACHE);
        let caches = caches.count();
        assert!((1..=2).contains(&caches), "seed {seed}: {caches} caches");
        assert_eq!(
            room.objects.len(),
            state.counts().iter().sum::<usize>() + caches,
            "seed {seed}: no exemplar stays"
        );
        let solid = |layers: &[String]| layers.iter().any(|layer| layer == "solid");
        let walls: Vec<[u32; 4]> = room
            .shapes
            .iter()
            .filter(|shape| solid(&shape.layers))
            .filter_map(|shape| shape.rect)
            .collect();
        let (blocks, objects) = laid(room);
        assert!((3..=6).contains(&blocks.len()), "seed {seed}: {blocks:?}");
        assert!(room.shapes.iter().all(|shape| shape.id != BLOCK));
        let mut cells = Vec::new();
        for (id, prefab, [x, y]) in objects {
            let cell = [x.floor() as u32, y.floor() as u32];
            let from = if prefab == "raider" {
                RAIDERS_FROM
            } else {
                OBJECTS_FROM
            };
            assert!(cell[0] >= from, "seed {seed}: `{id}` at {cell:?}");
            let walled = walls.iter().any(|&[wx, wy, w, h]| {
                (wx..wx + w).contains(&cell[0]) && (wy..wy + h).contains(&cell[1])
            });
            assert!(!walled, "seed {seed}: `{id}` in a wall at {cell:?}");
            assert!(!cells.contains(&cell), "seed {seed}: two on {cell:?}");
            cells.push(cell);
        }
        states.push(state);
    }
    states.dedup();
    assert_eq!(states.len(), 16, "each state its own");
}
