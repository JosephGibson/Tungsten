//! `state_lines` and `state_digest`: every registered value of a World as
//! text, on saved entities and unsaved ones.

use serde::{Deserialize, Serialize};

use crate::ecs::{Entity, World};
use crate::save::{
    RefCodec, SaveOptions, StateLine, capture_world, name, state_digest, state_lines,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Health {
    current: f32,
    most: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Armour(u32);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Weather {
    wind: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Calendar {
    day: u32,
}

/// A component holding entities, saved through a form that leaves them out.
#[derive(Debug, Clone, PartialEq)]
struct Leash {
    to: Vec<Entity>,
    length: f32,
}

#[derive(Serialize, Deserialize)]
struct LeashForm {
    length: f32,
}

impl From<&Leash> for LeashForm {
    fn from(leash: &Leash) -> Self {
        Self {
            length: leash.length,
        }
    }
}

impl From<LeashForm> for Leash {
    fn from(form: LeashForm) -> Self {
        Self {
            to: Vec::new(),
            length: form.length,
        }
    }
}

/// What a holder's bar shows, saved as its armour and not as drawn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Meter {
    shown: u32,
}

fn meter_saved(world: &World, holder: Option<Entity>, _: &Meter) -> Option<Meter> {
    Some(Meter {
        shown: world.get::<Armour>(holder?)?.0,
    })
}

/// The wind as shown, saved as the weather's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Forecast {
    wind: f32,
}

fn forecast_saved(world: &World, holder: Option<Entity>, _: &Forecast) -> Option<Forecast> {
    assert_eq!(holder, None, "a resource has no holder");
    Some(Forecast {
        wind: world.get_resource::<Weather>()?.wind,
    })
}

fn world() -> World {
    let mut world = World::new();
    world.register_saved::<Health>("health");
    world.register_saved::<Armour>("armour");
    world.register_saved_resource::<Weather>("weather");
    world.register_saved_resource::<Calendar>("calendar");
    world
}

fn health(current: f32) -> Health {
    Health {
        current,
        most: 10.0,
    }
}

fn line(entity: Entity, name: &str, text: &str) -> StateLine {
    StateLine {
        entity: Some(entity),
        id: None,
        name: name.into(),
        text: text.into(),
    }
}

#[test]
fn an_unsaved_spawn_and_a_saved_one_both_give_lines() {
    let mut world = world();
    let loose = world.spawn();
    world.insert(loose, health(7.5));
    let kept = world.spawn();
    world.insert(kept, health(3.0));
    let id = name(&mut world, kept, None, "kept").unwrap();
    world.get_mut::<Health>(kept).unwrap().current = 3.25;

    // Each value whole: the named entity's is no change over its spawn.
    assert_eq!(
        state_lines(&world).unwrap(),
        [
            line(loose, "health", r#"{"current":7.5,"most":10.0}"#),
            StateLine {
                id: Some(id),
                ..line(kept, "health", r#"{"current":3.25,"most":10.0}"#)
            },
        ]
    );

    // A capture writes the saved one's change and nothing of the other.
    let save = serde_json::to_value(capture_world(&world).unwrap()).unwrap();
    assert_eq!(
        save["global"]["named"]["kept"]["components"],
        serde_json::json!({ "health": { "current": 3.25 } })
    );
    assert!(!save.to_string().contains("7.5"), "{save}");
}

#[test]
fn lines_come_by_entity_index_then_name_with_the_resources_last() {
    let mut world = world();
    world.insert_resource(Weather { wind: 2.0 });
    world.insert_resource(Calendar { day: 4 });
    let first = world.spawn();
    let second = world.spawn();
    // `second`'s archetype is made first, so a query walks it first, and
    // `first` takes its components in the other order than their names'.
    world.insert(second, health(1.0));
    world.insert(first, health(2.0));
    world.insert(first, Armour(3));
    assert!(first.id() < second.id());

    let lines = state_lines(&world).unwrap();
    let order: Vec<(Option<Entity>, &str, &str)> = lines
        .iter()
        .map(|line| (line.entity, line.name.as_str(), line.text.as_str()))
        .collect();
    assert_eq!(
        order,
        [
            (Some(first), "armour", "3"),
            (Some(first), "health", r#"{"current":2.0,"most":10.0}"#),
            (Some(second), "health", r#"{"current":1.0,"most":10.0}"#),
            (None, "calendar", r#"{"day":4}"#),
            (None, "weather", r#"{"wind":2.0}"#),
        ]
    );
}

#[test]
fn worlds_built_alike_digest_alike_and_an_ulp_apart_does_not() {
    fn built(current: f32, wind: f32, spare: bool) -> World {
        let mut world = world();
        world.insert_resource(Weather { wind });
        if spare {
            world.spawn();
        }
        let holder = world.spawn();
        world.insert(holder, health(current));
        world.insert(holder, Armour(2));
        world
    }
    let up = |value: f32| f32::from_bits(value.to_bits() + 1);
    let digest = |world: &World| state_digest(world).unwrap();

    let base = digest(&built(0.1, 2.0, false));
    assert_eq!(base, digest(&built(0.1, 2.0, false)));
    assert_ne!(base, digest(&built(up(0.1), 2.0, false)), "a component");
    assert_ne!(base, digest(&built(0.1, up(2.0), false)), "a resource");
    // The same values on another entity: the holder is hashed.
    assert_ne!(base, digest(&built(0.1, 2.0, true)), "an entity");
    // No registered value at all still digests, to FNV-1a's offset.
    assert_eq!(digest(&World::new()), 0xcbf2_9ce4_8422_2325);
}

#[test]
fn a_reference_is_written_by_its_targets_save_id_or_by_its_index() {
    let mut world = world();
    world.register_saved_with(
        "leash",
        SaveOptions::<Leash>::form::<LeashForm>().refs(RefCodec {
            save: |leash, out| {
                for &to in &leash.to {
                    out.put("to", to);
                }
            },
            load: |leash, refs| leash.to = refs.get("to").to_vec(),
            keys: |_| vec!["to".into()],
        }),
    );
    let post = world.spawn();
    let id = name(&mut world, post, None, "post").unwrap();
    let loose = world.spawn();
    let holder = world.spawn();
    world.insert(
        holder,
        Leash {
            to: vec![loose, post],
            length: 4.0,
        },
    );
    name(&mut world, holder, None, "holder").unwrap();
    let text = |world: &World| {
        let lines = state_lines(world).unwrap();
        let leash = lines.iter().find(|line| line.name == "leash").unwrap();
        assert_eq!(leash.entity, Some(holder));
        leash.text.clone()
    };

    // In the value's order: the unsaved target by its index, which a
    // capture drops, and the saved one by its save ID.
    assert_eq!(
        text(&world),
        format!(
            r#"{{"length":4.0}} refs {{"to":[{{"entity":{}}},{{"id":{}}}]}}"#,
            loose.id(),
            id.0
        )
    );
    assert_eq!(capture_world(&world).unwrap().dropped_refs(), 1);

    // A reference a despawn left reads apart from one to the entity that
    // took its slot.
    world.despawn(loose);
    let taker = world.spawn();
    assert_eq!(taker.id(), loose.id());
    assert_eq!(
        text(&world),
        format!(
            r#"{{"length":4.0}} refs {{"to":[{{"gone":{}}},{{"id":{}}}]}}"#,
            loose.id(),
            id.0
        )
    );

    // A value holding none is its form alone.
    world.get_mut::<Leash>(holder).unwrap().to.clear();
    assert_eq!(text(&world), r#"{"length":4.0}"#);
}

#[test]
fn a_capture_as_form_is_the_one_written() {
    let mut world = world();
    world.register_saved_with("meter", SaveOptions::<Meter>::new().capture_as(meter_saved));
    world.register_saved_resource_with(
        "forecast",
        SaveOptions::<Forecast>::new().capture_as(forecast_saved),
    );
    world.insert_resource(Weather { wind: 3.0 });
    world.insert_resource(Forecast { wind: -1.0 });
    let armoured = world.spawn();
    world.insert(armoured, Armour(6));
    world.insert(armoured, Meter { shown: 9 });
    // No armour to read: `capture_as` gives `None` and the live value saves.
    let bare = world.spawn();
    world.insert(bare, Meter { shown: 9 });

    let lines = state_lines(&world).unwrap();
    let texts: Vec<(Option<Entity>, &str, &str)> = lines
        .iter()
        .filter(|line| line.name == "meter" || line.name == "forecast")
        .map(|line| (line.entity, line.name.as_str(), line.text.as_str()))
        .collect();
    assert_eq!(
        texts,
        [
            (Some(armoured), "meter", r#"{"shown":6}"#),
            (Some(bare), "meter", r#"{"shown":9}"#),
            (None, "forecast", r#"{"wind":3.0}"#),
        ]
    );
}
