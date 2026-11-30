//! The `harbour` scene on the headless harness (8.1's third plan): the
//! fixtures' manifest loads beside the kit, the sim and the areas driver,
//! the scene's data passes every kind's load check, and its cutscene, its
//! skip on Cancel and its door's travel run to their end states.

use std::path::PathBuf;

use example_03_fixtures::harbour::{
    self, DOOR_AT, HarbourScene, LAMP_FAILS, OFFICE, QUAY, ZONE_AT,
};
use tungsten::App;
use tungsten::areas::Areas;
use tungsten::core::physics::{Position, PrevPosition};
use tungsten::core::{
    Config, DataRegistry, Light, SoundData, SoundRegistry, Tag, Transform, World,
};
use tungsten::kit::sim::{Calendar, Resident, SimClock};
use tungsten::kit::{Cutscene, Dialogue, Flags, cutscene};
use tungsten::testing::Harness;

/// The scene on the harness: configured as `run` does, the fixtures'
/// manifest loaded, the root manifest's `sfx_blip`, which the window run
/// composes, registered silent, the rooms and the warden set up.
fn rig() -> Harness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    harbour::configure(&mut app);
    let mut harness = Harness::new(app);
    harness
        .load_manifest(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest loads beside the kit, the sim and the driver");
    let world = harness.world_mut();
    if !world.has_resource::<SoundRegistry>() {
        world.insert_resource(SoundRegistry::new());
    }
    let silence = SoundData {
        samples: vec![0.0; 4],
        sample_rate: 44_100,
        channels: 1,
    };
    world
        .resource_mut::<SoundRegistry>()
        .register("sfx_blip".to_owned(), silence, 1.0, false);
    harbour::setup(harness.world_mut());
    harness
}

fn warden(harness: &Harness) -> tungsten::core::Entity {
    harness.world().resource::<HarbourScene>().warden
}

/// Sets the warden at rest at `at`.
fn place(harness: &mut Harness, at: glam::Vec2) {
    let warden = warden(harness);
    let world = harness.world_mut();
    world.get_mut::<Position>(warden).unwrap().0 = at;
    if let Some(prev) = world.get_mut::<PrevPosition>(warden) {
        prev.0 = at;
    }
}

fn tagged(world: &World, name: &str) -> Option<tungsten::core::Entity> {
    world
        .query::<(tungsten::core::Entity, &Tag)>()
        .find(|(_, tag)| tag.name == name)
        .map(|(entity, _)| entity)
}

fn hour(harness: &Harness) -> f64 {
    harness.world().resource::<SimClock>().calendar().hour
}

fn room(harness: &Harness) -> Option<String> {
    harness
        .world()
        .resource::<Areas>()
        .current()
        .map(str::to_owned)
}

/// Steps until `done` holds, at most `frames` frames.
fn until(harness: &mut Harness, frames: u32, done: impl Fn(&Harness) -> bool) -> bool {
    for _ in 0..frames {
        if done(harness) {
            return true;
        }
        harness.step(1);
    }
    done(harness)
}

fn talking(harness: &Harness) -> bool {
    harness
        .world()
        .get_resource::<Dialogue>()
        .is_some_and(|dialogue| dialogue.current().is_some())
}

#[test]
fn the_harbour_scene_loads_and_its_data_checks() {
    let mut harness = rig();
    {
        let data = harness.world().resource::<DataRegistry>();
        assert_eq!(data.get::<Cutscene>(LAMP_FAILS).map(Cutscene::len), Some(8));
        assert!(data.get::<Calendar>("harbour").is_some());
    }
    harness.step(2);
    assert_eq!(room(&harness).as_deref(), Some(QUAY));
    let world = harness.world();
    let lamp = tagged(world, "lamp").expect("the lamp tower");
    assert!(matches!(
        world.get::<Light>(lamp).unwrap().kind,
        tungsten::core::LightKind::Cone { .. }
    ));
    assert!(
        world.get::<Light>(warden(&harness)).is_some(),
        "the lantern"
    );
    let master = world
        .query::<(tungsten::core::Entity, &Resident)>()
        .map(|(entity, _)| entity)
        .next()
        .expect("the harbourmaster on the quay by day");
    assert_eq!(
        world.get::<Transform>(master).unwrap().position,
        glam::Vec2::new(26.0, 14.0) * harbour::CELL,
        "at the pier"
    );
    assert!(hour(&harness) >= 17.75 && hour(&harness) < 17.8);
}

#[test]
fn the_lamp_fails_plays_skips_and_the_door_travels() {
    let mut harness = rig();
    harness.step(2);
    place(&mut harness, ZONE_AT);
    assert!(
        until(&mut harness, 10, |h| cutscene::running(h.world())
            == Some(LAMP_FAILS)),
        "the zone started the cutscene"
    );
    assert!(
        until(&mut harness, 240, talking),
        "the keeper speaks after the pan"
    );
    let talk = harness
        .world()
        .resource::<Dialogue>()
        .current()
        .map(|talk| (talk.speaker(), talk.listener()))
        .unwrap();
    assert_eq!(talk.1, warden(&harness), "to the warden");
    assert!(Dialogue::advance(harness.world_mut()));
    assert!(Dialogue::advance(harness.world_mut()));
    assert!(
        until(&mut harness, 600, |h| cutscene::running(h.world())
            .is_none()),
        "the cutscene ends"
    );
    let lamp = tagged(harness.world(), "lamp").unwrap();
    let ended = |harness: &Harness| {
        let world = harness.world();
        let time = world.resource::<SimClock>().calendar();
        (
            world.get::<Light>(lamp).unwrap().intensity,
            world.resource::<Flags>().has("night"),
            time.whole_hour(),
        )
    };
    assert_eq!(
        ended(&harness),
        (0.0, true, 20),
        "the lamp out, the bell rung, 20:00"
    );

    // A replay, skipped on Cancel a moment in.
    world_light(&mut harness, lamp, 1.8);
    place(&mut harness, ZONE_AT + glam::Vec2::new(0.0, 80.0));
    harness.step(2);
    place(&mut harness, ZONE_AT);
    assert!(
        until(&mut harness, 10, |h| cutscene::running(h.world())
            == Some(LAMP_FAILS)),
        "the zone started it again"
    );
    harness.step(10);
    harness.tap_action("ui_cancel");
    assert_eq!(
        cutscene::running(harness.world()),
        None,
        "Cancel skipped it"
    );
    assert!(!talking(&harness));
    assert_eq!(ended(&harness), (0.0, true, 20), "the same end");

    // The door to the office, where the harbourmaster sits at his desk,
    // placed there while the office was unloaded.
    place(&mut harness, DOOR_AT + glam::Vec2::new(16.0, 0.0));
    harness.step(2);
    harness.tap_action(harbour::INTERACT);
    assert!(
        until(&mut harness, 240, |h| room(h).as_deref() == Some(OFFICE)
            && !tungsten::areas::changing(h.world())),
        "the travel into the office"
    );
    let world = harness.world();
    let master = world
        .query::<(tungsten::core::Entity, &Resident)>()
        .map(|(entity, _)| entity)
        .next()
        .expect("the harbourmaster in the office");
    assert_eq!(
        world.get::<Transform>(master).unwrap().position,
        glam::Vec2::new(14.0, 4.0) * harbour::CELL,
        "at his desk"
    );
}

/// The lamp's light back at `intensity`, for the replay.
fn world_light(harness: &mut Harness, lamp: tungsten::core::Entity, intensity: f32) {
    harness
        .world_mut()
        .get_mut::<Light>(lamp)
        .unwrap()
        .intensity = intensity;
}
