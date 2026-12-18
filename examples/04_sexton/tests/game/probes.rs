//! The roadmap's premises, probed on the game's own data (its §1,
//! "Unverified"): a mind choosing in the kept town while the site is live
//! (SX21), the driver's travel into a generated room (SX45), the carry
//! under the view and home from the site (SX13), and a townsperson taking
//! the meet advert the Sexton carries (SX28). A probe that fails on the
//! engine's behaviour stays here ignored, its fallback named, as the
//! roadmap's forced-change log records it.

use example_04_sexton::features::town::{TOWN, Town};
use example_04_sexton::features::trip::{SITE, live_place};
use tungsten::areas;
use tungsten::core::assets::room::PlaceShape;
use tungsten::core::assets::{Generate, RoomGenerator};
use tungsten::core::physics::teleport;
use tungsten::core::save::{SaveId, Saved};
use tungsten::core::{Entity, Position, Transform, UserFolder, Vec2, World};
use tungsten::kit::{Facing, Hold, Mind, SmartObject, carried_by, carry, meeting_of};

use super::{
    app, at, harness, harness_of, home, live, player_entity, room, start, step_until, to_site,
};

/// The hold the carry probes use: beside him and a little up the ground,
/// written for a carrier facing right.
const HOLD: Vec2 = Vec2::new(12.0, -6.0);

/// The live entity holding the save identity `id`.
fn named(world: &World, id: &str) -> Entity {
    let id = SaveId::authored(id);
    world
        .query::<(Entity, &Saved)>()
        .find(|(_, saved)| saved.id() == id)
        .map(|(entity, _)| entity)
        .unwrap_or_else(|| panic!("no live {id:?}"))
}

/// Where `entity` stands: its body's point, else its transform's.
fn point(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).map_or_else(
        || world.get::<Transform>(entity).expect("placed").position,
        |at| at.0,
    )
}

/// The ground point a bench's `sit` advert seats its user at.
fn seat(world: &World, bench: Entity) -> Vec2 {
    let sit = world
        .get::<SmartObject>(bench)
        .and_then(|bench| bench.advert("sit"))
        .expect("a bench's `sit` advert");
    point(world, bench) + sit.spot(0)
}

/// The room that owns `entity`'s save identity.
fn area(world: &World, entity: Entity) -> Option<String> {
    world
        .get::<Saved>(entity)
        .and_then(|saved| saved.area().map(str::to_owned))
}

/// The behaviour `entity`'s mind runs and the object it chose.
fn choice(world: &World, entity: Entity) -> (Option<String>, Option<Entity>) {
    let mind = world.get::<Mind>(entity).expect("a mind");
    (mind.behaviour().map(str::to_owned), mind.object())
}

/// [`HOLD`] as the kit faces it for a carrier facing `facing`: its x
/// mirrored while the facing's ground x points left.
fn faced(facing: Vec2) -> Vec2 {
    if facing.x < 0.0 {
        Vec2::new(-HOLD.x, HOLD.y)
    } else {
        HOLD
    }
}

/// SX21: with the Sexton in the site, a town-owned person put within a
/// bench's reach chooses its `sit` and walks toward it while the trip
/// names the site; after the leave it is still the town's entity.
#[test]
fn a_mind_chooses_in_the_kept_town_while_the_site_is_live() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    let world = harness.world();
    let person = named(world, &format!("{TOWN}.person_1"));
    let bench = named(world, &format!("{TOWN}.bench_1"));
    assert_eq!(choice(world, person), (None, None), "out of every reach");
    let seat = seat(world, bench);
    let from = seat - Vec2::new(120.0, 0.0);
    teleport(harness.world_mut(), person, from);
    step_until(&mut harness, 120, "the person's choice", |harness| {
        choice(harness.world(), person).0.is_some()
    });
    assert_eq!(
        choice(harness.world(), person),
        (Some("sit".to_owned()), Some(bench))
    );
    assert_eq!(room(&harness).as_deref(), Some(SITE), "chosen in the site");
    harness.step(30);
    let walked = from.distance(seat) - point(harness.world(), person).distance(seat);
    assert!(walked > 10.0, "it walks toward the bench: {walked} px");
    assert_eq!(room(&harness).as_deref(), Some(SITE), "walked in the site");
    home(&mut harness);
    let world = harness.world();
    assert!(world.is_alive(person), "the same entity");
    assert_eq!(
        area(world, person).as_deref(),
        Some(TOWN),
        "still the town's"
    );
}

/// One copy of the site, as the umbrella's rooms test copies its hall.
struct OneSite;

impl RoomGenerator for OneSite {
    fn version(&self) -> u32 {
        1
    }

    fn generate(&self, generation: &mut Generate<'_>) -> Result<(), String> {
        let site = generation.template(SITE)?;
        generation.add("one", site, [0.0, 0.0])
    }
}

/// SX45: a room generated from the site's template, entered at its
/// `entry` by the driver's travel and left for the gate's return.
#[test]
fn travel_enters_a_generated_room_and_leaves_it() {
    let mut app = app(UserFolder::Off);
    app.register_generator("one_site", OneSite);
    let mut harness = harness_of(app);
    start(&mut harness);
    let generated = harness
        .world_mut()
        .generate_rooms("one_site", 7, "dig")
        .expect("the copy generates");
    let ids: Vec<&str> = generated.rooms().map(|(id, _)| id).collect();
    assert_eq!(ids, ["dig_one"]);
    let sexton = player_entity(&harness);
    areas::travel(harness.world_mut(), sexton, "dig_one.entry").expect("the travel starts");
    step_until(&mut harness, 300, "the travel", |harness| {
        room(harness).as_deref() == Some("dig_one") && !areas::changing(harness.world())
    });
    let Some(PlaceShape::Point(entry)) = live_place(harness.world(), "dig_one", "entry") else {
        panic!("the generated room is live, its entry a point");
    };
    assert!(at(&harness).distance(entry) < 0.5, "at its entry");
    let back = harness.world().resource::<Town>().gate_return;
    areas::leave(harness.world_mut(), sexton, back).expect("the leave starts");
    step_until(&mut harness, 300, "the leave", |harness| {
        room(harness).is_none() && !areas::changing(harness.world())
    });
    assert!(at(&harness).distance(back) < 0.5, "at the gate's return");
    assert!(!live(harness.world(), "dig_one"), "the room put away");
}

/// SX13: in the site, the Sexton carries its remains; at each of the
/// eight moves the held body sits at his point plus the hold's offset as
/// the kit faces it, still his.
#[test]
fn the_sexton_carries_the_dead_under_the_view() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    let sexton = player_entity(&harness);
    let remains = named(harness.world(), &format!("{SITE}.remains"));
    assert!(carry(harness.world_mut(), sexton, remains, Hold::new(HOLD)));
    let moves: [&[&str]; 8] = [
        &["move_up"],
        &["move_up", "move_right"],
        &["move_right"],
        &["move_right", "move_down"],
        &["move_down"],
        &["move_down", "move_left"],
        &["move_left"],
        &["move_left", "move_up"],
    ];
    for keys in moves {
        let from = at(&harness);
        for key in keys {
            harness.harness_mut().press_action(key);
        }
        harness.step(12);
        let world = harness.world();
        let facing = world.get::<Facing>(sexton).expect("he faces").direction();
        let held = point(world, sexton) + faced(facing);
        assert!(at(&harness).distance(from) > 10.0, "{keys:?}: he moves");
        assert!(
            point(world, remains).distance(held) < 0.5,
            "{keys:?}: held at {held}, not {}",
            point(world, remains)
        );
        assert_eq!(carried_by(world, sexton), Some(remains), "{keys:?}");
        for key in keys {
            harness.harness_mut().release_action(key);
        }
        harness.step(2);
    }
}

/// SX13: the site's remains, owned by the site, carried through its exit's
/// leave, is live in town after the change, held beside him.
#[test]
#[ignore = "probe: the leave unloads the site, and with it the remains the site owns, held or not; game Rust takes the carried body out of the site before the leave and holds it in town, Step 4"]
fn the_dead_he_carries_from_the_site_reach_town() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    let sexton = player_entity(&harness);
    let remains = named(harness.world(), &format!("{SITE}.remains"));
    assert_eq!(area(harness.world(), remains).as_deref(), Some(SITE));
    assert!(carry(harness.world_mut(), sexton, remains, Hold::new(HOLD)));
    home(&mut harness);
    let world = harness.world();
    assert!(world.is_alive(remains), "the remains reach town");
    assert_eq!(carried_by(world, sexton), Some(remains), "still held");
    assert!(point(world, remains).distance(point(world, sexton)) < 20.0);
}

/// SX28: beside a person, with no bench nearer, the person's mind takes
/// the Sexton's `greet`, a meeting he hosts and the person uses; he has
/// no mind.
#[test]
fn a_townsperson_chooses_the_sextons_meet_advert() {
    let mut harness = harness();
    start(&mut harness);
    let sexton = player_entity(&harness);
    let world = harness.world();
    let person = named(world, &format!("{TOWN}.person_1"));
    let beside = point(world, person) + Vec2::new(48.0, 0.0);
    for bench in ["bench_1", "bench_2"] {
        let bench = named(world, &format!("{TOWN}.{bench}"));
        assert!(seat(world, bench).distance(point(world, person)) > 48.0);
    }
    teleport(harness.world_mut(), sexton, beside);
    step_until(&mut harness, 120, "the person's choice", |harness| {
        choice(harness.world(), person).0.is_some()
    });
    assert_eq!(
        choice(harness.world(), person),
        (Some("greet".to_owned()), Some(sexton))
    );
    step_until(&mut harness, 300, "the meeting", |harness| {
        meeting_of(harness.world(), sexton).is_some_and(|meeting| meeting.started())
    });
    let world = harness.world();
    let meeting = meeting_of(world, sexton).expect("a meeting");
    assert_eq!((meeting.host(), meeting.user()), (sexton, person));
    assert!(!world.has::<Mind>(sexton), "he runs no mind");
}
