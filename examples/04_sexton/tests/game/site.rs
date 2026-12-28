//! The generated site (SX45): one a day, its day and the region's state
//! in its seed, kept through the day with its dead and replaced the next;
//! and the generator at each of the sixteen states, which `tungsten
//! check` sweeps as the raw seeds 0 to 15.

use example_04_sexton::features::site::{
    BLOCK, CACHE, GENERATOR, LOCAL, OBJECTS_FROM, RAIDER, RAIDERS_FROM, REMAINS, day_of, state_of,
};
use example_04_sexton::features::trip::YARD;
use tungsten::core::assets::room::{Room, RoomObject, RoomRegistry};
use tungsten::kit::sim::add_delta;
use tungsten::kit::{Hit, kill};
use tungsten::testing::UiHarness;

use super::{
    district, find_named, harness, home, mend, player_entity, set_value, skip_to, start,
    step_until, to_site,
};

/// Room `id`'s document.
pub fn room_of<'a>(harness: &'a UiHarness, id: &str) -> &'a Room {
    let rooms = harness.world().resource::<RoomRegistry>();
    rooms.room(id).unwrap_or_else(|| panic!("a room `{id}`"))
}

/// The seed [`YARD`] was generated on.
pub fn seed(harness: &UiHarness) -> u64 {
    let rooms = harness.world().resource::<RoomRegistry>();
    rooms.generation(YARD).expect("the site is generated").seed
}

/// Whether `object` is a demon.
fn is_demon(object: &RoomObject) -> bool {
    ![RAIDER, REMAINS, CACHE].contains(&object.prefab.as_str())
}

/// How many demons, raiders and bodies `room` holds, by their prefabs.
fn counts(room: &Room) -> [usize; 3] {
    let of = |is: &dyn Fn(&RoomObject) -> bool| room.objects.iter().filter(|it| is(it)).count();
    [
        of(&is_demon),
        of(&|object| object.prefab == RAIDER),
        of(&|object| object.prefab == REMAINS),
    ]
}

/// The World's name of the first demon of the site.
pub fn first_demon(harness: &UiHarness) -> String {
    let room = room_of(harness, YARD);
    let demon = room.objects.iter().find(|object| is_demon(object));
    format!("{YARD}.{}", demon.expect("a demon").id)
}

/// An object as a room lays it: its ID, its prefab and its cell point.
pub type Laid = (String, String, [f32; 2]);

/// What `room` lays: each block's rect, and each object.
pub fn laid(room: &Room) -> (Vec<[u32; 4]>, Vec<Laid>) {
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
    let demon = first_demon(&harness);
    let foe = find_named(harness.world(), &demon).expect("the site's demon");
    assert_eq!(kill(harness.world_mut(), foe), Hit::Killed);
    step_until(&mut harness, 120, "the demon's end", |harness| {
        !harness.world().is_alive(foe)
    });
    home(&mut harness);
    to_site(&mut harness);
    assert_eq!(seed(&harness), first);
    assert!(find_named(harness.world(), &demon).is_none(), "still dead");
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
    let demon = first_demon(&harness);
    assert!(find_named(harness.world(), &demon).is_some(), "a new demon");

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
        // Each pack is one kind, close together, at the level of the day.
        for (n, size) in state.packs().into_iter().enumerate() {
            let squad = |object: &&RoomObject| {
                object.set.get("squad.id").and_then(|id| id.as_str()) == Some(&format!("pack_{n}"))
            };
            let pack: Vec<&RoomObject> = room.objects.iter().filter(squad).collect();
            assert_eq!(pack.len(), size, "seed {seed}: pack {n}");
            for one in &pack {
                assert_eq!(one.prefab, pack[0].prefab, "seed {seed}");
                let [x, y] = [0, 1].map(|axis| (one.at[axis] - pack[0].at[axis]).abs());
                assert!(x.max(y) <= 4.0, "seed {seed}: {x}, {y} off its first");
                let level = one.set.get("level.level").and_then(|level| level.as_u64());
                assert_eq!(level, Some(u64::from(state.level(0))), "seed {seed}");
            }
        }
        // A raider's loss is its band's share, one demon's nobody's.
        let [_, band, _] = state.counts();
        for object in &room.objects {
            let loss = object.set.get("squad.morale.loss");
            let want = (object.prefab == RAIDER).then(|| 1.2 / band as f64);
            assert_eq!(loss.and_then(|loss| loss.as_f64()), want, "seed {seed}");
        }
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

/// Every foe a site lays is of the day's level: one a threat over the first,
/// and one each three days, 10 at most.
#[test]
fn the_day_and_its_threat_set_the_level_of_all_its_foes() {
    let mut harness = harness();
    let days = [
        (1, [1, 3]),
        (3, [1, 3]),
        (4, [2, 4]),
        (7, [3, 5]),
        (40, [10, 10]),
    ];
    for (day, levels) in days {
        for (threat, level) in [0, 2].into_iter().zip(levels) {
            // Raiders out.
            let seed = day << 4 | 4 | threat;
            let prefix = format!("day{day}_{threat}");
            harness
                .world_mut()
                .generate_rooms(GENERATOR, seed, &prefix)
                .unwrap_or_else(|err| panic!("day {day}: {err}"));
            let room = room_of(&harness, &format!("{prefix}_{LOCAL}"));
            let of = |object: &&RoomObject| object.set.contains_key("squad.id");
            let foes: Vec<&RoomObject> = room.objects.iter().filter(of).collect();
            let [demons, raiders, _] = state_of(seed).counts();
            assert_eq!(foes.len(), demons + raiders);
            for one in foes {
                let own = one.set.get("level.level").and_then(|own| own.as_u64());
                assert_eq!(own, Some(level), "day {day}, threat {threat}: {}", one.id);
            }
        }
    }
}
