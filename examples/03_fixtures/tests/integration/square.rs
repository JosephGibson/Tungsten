//! The `square` scene on the headless harness (8.2's second plan): the
//! fixtures' manifest loads beside the kit and the sim, the scene's data
//! passes every kind's load check, and its dusk runs to its end states:
//! Tobin, claustrophobic, takes the fire pit while the hungry go in to the
//! hearth, the player's sitting holds the bench's one place so a tired
//! villager takes the stool, Tobin goes in once its trait is off, and at
//! 22:00 every villager walks home to bed.

use std::path::PathBuf;

use example_03_fixtures::square::{self, SquareScene};
use tungsten::App;
use tungsten::core::physics::{Position, PrevPosition};
use tungsten::core::{Config, Entity, TilemapInstance};
use tungsten::kit::sim::{SimClock, Space};
use tungsten::kit::{Mind, SmartObject, Tags, explain_choice, reservation_of, reserved};
use tungsten::testing::Harness;

/// The scene on the harness: configured as `run` does, the fixtures'
/// manifest loaded, the square set up.
fn rig() -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    square::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest loads beside the kit");
    square::setup(harness.world_mut());
    // The villagers arrive once the spaces' index stands.
    for _ in 0..4 {
        if !scene(&harness).villagers.is_empty() {
            break;
        }
        harness.step(1);
    }
    assert_eq!(scene(&harness).villagers.len(), 6, "the villagers arrived");
    harness
}

fn scene(harness: &Harness) -> SquareScene {
    harness.world().resource::<SquareScene>().clone()
}

/// The advert `entity` holds a place of.
fn advert(harness: &Harness, entity: Entity) -> Option<String> {
    reservation_of(harness.world(), entity).map(|held| held.advert().to_owned())
}

/// The villager holding `tag`.
fn villager(harness: &Harness, tag: &str) -> Entity {
    harness
        .world()
        .query::<(Entity, &Tags, &Mind)>()
        .find(|(_, tags, _)| tags.has(tag))
        .map(|(entity, ..)| entity)
        .expect("a villager")
}

/// Steps until `done` holds, at most `frames` frames.
fn until(harness: &mut Harness, frames: u32, mut done: impl FnMut(&Harness) -> bool) -> bool {
    for _ in 0..frames {
        if done(harness) {
            return true;
        }
        harness.step(1);
    }
    done(harness)
}

#[test]
fn the_scene_loads_and_its_data_checks() {
    let harness = rig();
    let world = harness.world();
    assert_eq!(world.query::<&Mind>().count(), 6, "six villagers");
    assert_eq!(world.query::<&SmartObject>().count(), 6, "six objects");
    assert_eq!(
        world.query::<&Space>().count(),
        3,
        "the tavern, the home and the outdoors"
    );
    assert_eq!(world.query::<&TilemapInstance>().count(), 1, "the room");
    assert!(scene(&harness).claustrophobic, "Tobin's trait on");
    let clock = world.resource::<SimClock>();
    assert!(!clock.started() || clock.calendar().whole_hour() == 19);
}

#[test]
fn dusk_choices_and_the_benchs_one_place() {
    let mut harness = rig();
    let tobin = scene(&harness).tobin;
    let mara = villager(&harness, "square.mara");
    assert!(until(&mut harness, 30, |harness| advert(harness, tobin).is_some()));
    assert_eq!(
        advert(&harness, tobin).as_deref(),
        Some("sit_by_fire"),
        "Tobin, outdoors"
    );
    assert_eq!(
        advert(&harness, mara).as_deref(),
        Some("drink"),
        "Mara, at the hearth"
    );
    let record = explain_choice(harness.world(), tobin).unwrap().to_string();
    assert!(record.contains("winner fire_pit sit_by_fire"), "{record}");
    assert!(
        record.contains("trait:claustrophobic  mul 0.40  with space.enclosed  applied"),
        "{record}"
    );
    // The player sits on the bench: its one place is the player's.
    let SquareScene { player, bench, .. } = scene(&harness);
    let seat = square::at([31, 20]) + glam::Vec2::new(4.0, -14.0);
    {
        let world = harness.world_mut();
        world.get_mut::<Position>(player).unwrap().0 = seat;
        if let Some(prev) = world.get_mut::<PrevPosition>(player) {
            prev.0 = seat;
        }
    }
    harness.step(1);
    harness.tap_action(square::INTERACT);
    assert_eq!(reserved(harness.world(), bench, "rest"), 1, "the player's");
    assert_eq!(advert(&harness, player).as_deref(), Some("rest"));
    // Wren tires: the bench is held, so it takes the stool.
    let wren = villager(&harness, "square.wren");
    tungsten::core::script::ScriptHooks::call_action(
        harness.world_mut(),
        square::TIRE,
        &serde_json::json!({ "tag": "square.wren" }),
    )
    .unwrap();
    harness.step(2);
    assert_eq!(advert(&harness, wren).as_deref(), Some("doze"), "the stool");
    assert_eq!(
        reserved(harness.world(), bench, "rest"),
        1,
        "still the player's"
    );
}

#[test]
fn the_trait_off_sends_tobin_in_and_the_night_sends_everyone_home() {
    let mut harness = rig();
    let tobin = scene(&harness).tobin;
    assert!(until(&mut harness, 30, |harness| advert(harness, tobin).is_some()));
    square::set_trait(harness.world_mut(), false);
    assert!(
        until(&mut harness, 120, |harness| advert(harness, tobin)
            .as_deref()
            == Some("drink")),
        "in to the hearth at its recheck"
    );
    square::night(harness.world_mut());
    let villagers = scene(&harness).villagers;
    assert!(
        until(&mut harness, 180, |harness| villagers.iter().all(
            |&villager| advert(harness, villager).as_deref() == Some("sleep")
        )),
        "every villager abed"
    );
}
