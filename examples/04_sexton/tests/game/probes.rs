//! The roadmap's premises, probed on the game's own data (its §1,
//! "Unverified"): a mind choosing in the kept town while the site is live
//! (SX21), the driver's travel into a generated room (SX45), the carry
//! under the view and home from the site (SX13), and a townsperson taking
//! the meet advert the Sexton carries (SX28). A probe that fails on the
//! engine's behaviour stays here ignored, its fallback named, as the
//! roadmap's forced-change log records it; the carry home holds on the
//! game's own way through the leave (`dead::bring_home`).

use example_04_sexton::features::dead;
use example_04_sexton::features::sexton::INTERACT;
use example_04_sexton::features::town::{TOWN, Town};
use example_04_sexton::features::trip::{SITE, YARD, live_place};
use tungsten::areas;
use tungsten::core::assets::room::PlaceShape;
use tungsten::core::assets::{Generate, RoomGenerator};
use tungsten::core::physics::teleport;
use tungsten::core::save::{SaveId, Saved};
use tungsten::core::{Entity, Position, Transform, UserFolder, Vec2, World};
use tungsten::kit::sim::add_delta;
use tungsten::kit::{Facing, Hold, Mind, Navigator, SmartObject, carried_by, carry, meeting_of};

use super::{
    app, at, centre, find_named, harness, harness_of, home, live, player_entity, quiet_site, room,
    start, step_until, time_at, to_site,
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

/// Every ground point a leisure advert but his `greet` puts its user at:
/// the benches' seats and the lamps' places.
fn leisure_spots(world: &World) -> Vec<Vec2> {
    world
        .query::<(Entity, &SmartObject)>()
        .flat_map(|(object, adverts)| {
            let at = point(world, object);
            ["sit", "linger"]
                .into_iter()
                .filter_map(|id| adverts.advert(id))
                .flat_map(move |advert| (0..advert.capacity()).map(move |n| at + advert.spot(n)))
        })
        .collect()
}

/// The step of its behaviour `entity`'s mind runs.
fn step_of(world: &World, entity: Entity) -> Option<usize> {
    world.get::<Mind>(entity).and_then(Mind::step)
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

/// SX21: with the Sexton in the site, a town-owned person, its dawn
/// choice run to its wait and put 120 px from it, chooses an advert when
/// the wait ends and walks toward its place while the trip names the site;
/// after the leave it is still the town's entity.
#[test]
fn a_mind_chooses_in_the_kept_town_while_the_site_is_live() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    let person = named(harness.world(), &format!("{TOWN}.person_1"));
    // Each behaviour ends on its wait, its third step; the road's hours
    // ended the dawn's, and the next may cross the town first.
    step_until(&mut harness, 1500, "the person's wait", |harness| {
        step_of(harness.world(), person) == Some(2)
    });
    let from = point(harness.world(), person) - Vec2::new(120.0, 0.0);
    teleport(harness.world_mut(), person, from);
    step_until(&mut harness, 900, "the person's next choice", |harness| {
        step_of(harness.world(), person) == Some(0)
    });
    assert_eq!(room(&harness).as_deref(), Some(YARD), "chosen in the site");
    let world = harness.world();
    let (behaviour, object) = choice(world, person);
    assert!(behaviour.is_some() && object.is_some(), "an advert's run");
    let place = world
        .get::<Navigator>(person)
        .and_then(Navigator::goal_point)
        .expect("the walk's goal");
    let from = point(world, person);
    assert!(from.distance(place) > 40.0, "a walk ahead of it");
    harness.step(30);
    let walked = from.distance(place) - point(harness.world(), person).distance(place);
    assert!(walked > 10.0, "it walks toward its place: {walked} px");
    assert_eq!(room(&harness).as_deref(), Some(YARD), "walked in the site");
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
    quiet_site(&mut harness);
    let sexton = player_entity(&harness);
    let remains = named(harness.world(), &format!("{YARD}.remains"));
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

/// SX13: a press lifts the site's remains, owned by the site; through its
/// exit's leave a remains of the town's is live in town, held beside him,
/// and back at the site that day the one he lifted is not there.
#[test]
fn the_dead_he_carries_from_the_site_reach_town() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    let sexton = player_entity(&harness);
    let name = format!("{YARD}.remains");
    let remains = named(harness.world(), &name);
    assert_eq!(area(harness.world(), remains).as_deref(), Some(YARD));
    let beside = point(harness.world(), remains) - Vec2::new(20.0, 0.0);
    teleport(harness.world_mut(), sexton, beside);
    harness.step(2);
    harness.tap_action(INTERACT);
    harness.step(3);
    assert_eq!(carried_by(harness.world(), sexton), Some(remains), "lifted");
    let Some(PlaceShape::Point(entry)) = live_place(harness.world(), YARD, "entry") else {
        panic!("the site is live, its entry a point");
    };
    teleport(harness.world_mut(), sexton, entry);
    harness.step(2);
    home(&mut harness);
    let world = harness.world();
    let held = carried_by(world, sexton).expect("a body in his hold");
    assert!(dead::is_remains(world, held), "the remains reach town");
    assert!(point(world, held).distance(point(world, sexton)) < 20.0);
    assert_eq!(area(world, held).as_deref(), Some(TOWN), "the town's");
    assert!(!world.is_alive(remains), "the site's own is gone");
    // Laid by the gate, and out again: the site holds it no more.
    harness.tap_action(INTERACT);
    harness.step(3);
    assert_eq!(carried_by(harness.world(), sexton), None, "laid down");
    assert!(harness.world().is_alive(held));
    to_site(&mut harness);
    assert!(find_named(harness.world(), &name).is_none());
}

/// SX28: at 20:30, the leisure hours, a person with its needs topped up
/// and the Sexton 48 px beside it, no seat or lamp nearer: the person's
/// mind takes his `greet`, a meeting he hosts and the person uses; he has
/// no mind.
#[test]
fn a_townsperson_chooses_the_sextons_meet_advert() {
    let mut harness = harness();
    start(&mut harness);
    // A skip ends every activity, so the person's next choice is a fresh
    // one, made where the probe stands the two.
    let until = time_at(&harness, 1, 20.5);
    tungsten::sim::skip(harness.world_mut(), until, &[]).expect("the skip runs");
    let sexton = player_entity(&harness);
    let person = named(harness.world(), &format!("{TOWN}.person_1"));
    assert_eq!(choice(harness.world(), person), (None, None));
    // Its needs full, so no board and no cot calls it.
    for need in ["food", "rest"] {
        assert!(add_delta(harness.world_mut(), person, need, 1.0));
    }
    let dormitory = live_place(harness.world(), TOWN, "dormitory").expect("the town is live");
    let stood = centre(&dormitory);
    for spot in leisure_spots(harness.world()) {
        assert!(spot.distance(stood) > 48.0, "{spot} is nearer than he is");
    }
    teleport(harness.world_mut(), person, stood);
    teleport(harness.world_mut(), sexton, stood + Vec2::new(48.0, 0.0));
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
