use std::collections::BTreeSet;

use super::*;
use serde_json::{Value, json};
use tungsten_core::{ComponentRegistry, DataRegistry, Schedule};

use crate::KitPlugins;

/// A World with every kit, sim and build plugin built.
fn world() -> World {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    KitPlugins::set().build(&mut schedule, &mut world);
    crate::sim::SimPlugins::set().build(&mut schedule, &mut world);
    crate::build::BuildPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    world
}

/// Every component description, then every shape: what the description
/// tests hold to their DTOs.
fn described(descriptions: &KitDescriptions) -> impl Iterator<Item = &ComponentDescription> {
    descriptions.iter().chain(descriptions.shapes())
}

/// Numbers by value, the rest structurally.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        // The DTOs hold `f32`s, which serialize through `f64`.
        (Value::Number(a), Value::Number(b)) => {
            a.as_f64().map(|v| v as f32) == b.as_f64().map(|v| v as f32)
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

fn sample_of(description: &ComponentDescription) -> Value {
    let json = description
        .sample_json()
        .unwrap_or_else(|| panic!("{}: no sample", description.name()));
    serde_json::from_str(json).unwrap_or_else(|e| panic!("{}: sample: {e}", description.name()))
}

fn round_trip_of(description: &ComponentDescription, value: Value) -> Result<Value, String> {
    description
        .round_trip(value)
        .unwrap_or_else(|| panic!("{}: no round-trip hook", description.name()))
}

/// The value that sets `field` to `value`: the sample with it set, or, for
/// a shape that holds exactly one field, that field alone. `None` when the
/// sample is not an object.
fn with_field(description: &ComponentDescription, field: &str, value: Value) -> Option<Value> {
    // An act action's victim is the side its actor is not: an actor alone,
    // and a victim beside the other side.
    if description.name() == "act_action" {
        let mut object = sample_of(description).as_object()?.clone();
        object.remove("victim");
        if field == "victim" {
            let actor = if value == json!("self") {
                "other"
            } else {
                "self"
            };
            object.insert("actor".to_owned(), json!(actor));
        }
        object.insert(field.to_string(), value);
        return Some(Value::Object(object));
    }
    // `despawn_outside` takes exactly one of its bounds, so each alone, as
    // a stat band does its `below` and `above`.
    let level = description.name() == "stat_band" && matches!(field, "below" | "above");
    let mut object = if description.is_one_of() || description.name() == "despawn_outside" || level
    {
        serde_json::Map::new()
    } else {
        sample_of(description).as_object()?.clone()
    };
    object.insert(field.to_string(), value);
    Some(Value::Object(object))
}

/// The sample without the fields that have defaults, with `field` set to
/// `value`: a whole-number probe, which may not sit beside an exclusive
/// sibling such as a counter's `add` and `set`.
fn required_with(description: &ComponentDescription, field: &str, value: Value) -> Value {
    let mut object = sample_of(description).as_object().unwrap().clone();
    for other in description.fields() {
        if other.default_json().is_some() {
            object.remove(other.name());
        }
    }
    object.insert(field.to_string(), value);
    Value::Object(object)
}

/// Every shape a field type names, through lists.
fn shapes_named(ty: &FieldType, out: &mut Vec<&'static str>) {
    match ty {
        FieldType::Shape(name) => out.push(name),
        FieldType::List(inner) => shapes_named(inner, out),
        _ => {}
    }
}

/// A value of `ty` the DTOs take, for the one-of probe.
fn valid_value(descriptions: &KitDescriptions, ty: &FieldType) -> Value {
    match ty {
        FieldType::Bool => json!(true),
        FieldType::F32 { min, .. } => match min {
            Bound::Inclusive(v) => json!(v),
            Bound::Exclusive(v) => json!(v + 1.0),
            Bound::Open => json!(1.0),
        },
        FieldType::Enum(names) => json!(names[0]),
        // A data field takes an entry's ID.
        FieldType::Prefab | FieldType::Text | FieldType::Tag | FieldType::Data(_) => {
            json!("puff")
        }
        FieldType::Vec2 => json!([1.0, 2.0]),
        // A clip takes an animation ID; a target's `source` the empty
        // object.
        FieldType::Object(form) if *form == crate::present::character::CLIPS_FORM => {
            json!("puff")
        }
        // A space's rect and polygon are arrays of numbers.
        FieldType::Object(form) if *form == crate::sim::spaces::RECT_FORM => {
            json!([0.0, 0.0, 8.0, 8.0])
        }
        FieldType::Object(form) if *form == crate::sim::spaces::POLYGON_FORM => {
            json!([[0.0, 0.0], [8.0, 0.0], [0.0, 8.0]])
        }
        // A cutscene's talk names its conversation, a bark is its text, a
        // clock step skips by hours and a wait is seconds.
        FieldType::Object(form) if *form == crate::story::cutscene::TALK_FORM => {
            json!({ "dialogue": "puff" })
        }
        FieldType::Object(form) if *form == crate::story::cutscene::SAY_FORM => json!("puff"),
        FieldType::Object(form) if *form == crate::story::cutscene::CLOCK_FORM => {
            json!({ "by": 1.0 })
        }
        FieldType::Object(form) if *form == crate::story::cutscene::WAIT_FORM => json!(1.0),
        // A behaviour's `go` walks to its spot, its `wait` is seconds.
        FieldType::Object(form) if *form == crate::ai::behaviour::GO_FORM => json!("spot"),
        FieldType::Object(form) if *form == crate::ai::behaviour::WAIT_FORM => json!(1.0),
        FieldType::Object(_) => json!({}),
        FieldType::Shape(name) => sample_of(descriptions.get_shape(name).unwrap()),
        FieldType::Damage => json!(1.0),
        FieldType::List(inner) => json!([valid_value(descriptions, inner)]),
        other => panic!("no probe value for {other:?}"),
    }
}

#[test]
fn every_registered_scene_name_and_kind_is_described_and_nothing_else() {
    let world = world();
    let descriptions = world.resource::<KitDescriptions>();
    let described: BTreeSet<&str> = descriptions
        .iter()
        .map(ComponentDescription::name)
        .collect();
    let registered: BTreeSet<&str> = world.resource::<ComponentRegistry>().names().collect();
    assert_eq!(described, registered);
    let kinds: BTreeSet<&str> = descriptions.kinds().map(|(kind, _)| kind).collect();
    let registered_kinds: BTreeSet<&str> = world.resource::<DataRegistry>().kinds().collect();
    assert_eq!(kinds, registered_kinds);
    assert_eq!(described.len(), 82);
    assert_eq!(kinds.len(), 38);
    assert_eq!(
        descriptions.shapes().count(),
        242,
        "7.10c's lob, the prefab and roll actions' object forms, the cone, the conduction, \
         the projectile's end and the place; 7.10g's clip rule, blink, path rider and tag look; \
         7.18's camera box, lead, follow and fixed, and the camera action; 7.13c's impact extra \
         and push; 7.13c's foes and cues' burst action; 7.13c's foes' overlay bob; 8.1's condition and its \
         flag, counter, stat and tags forms, the speaker, the conversation and its node, line, \
         choice and branch, the say action, and the quest, its stage and objective and the quest \
         action and condition; 8.1's item base, weapon block, item line, rolled value, affix, its \
         tier and weight, the item and its rolled affix, the item action and condition, and the \
         shop, its entry and its price scale; 8.9's dynamic stat's toward and approach, a sim \
         status band's drawn level, and the delta and cue outputs; 8.9's derived stat's source, a \
         declared line, its modifier and amount, and a stat band; 8.9's space shape and \
         contribution, the calendar, its start, season and ambient, the weather and its state, \
         and the body plan and its site; 8.1's travel action, a calendar's phase, a schedule, its \
         block and a resident; 8.1's cutscene, its step, and its camera, move, fade, music \
         and light steps; 8.2's navigator goal and the walker's hop and leap, perception's sight, dark and memory, and the remembered goal; 8.2's hearing, sharing and the noise action; 8.2's advert; 8.2's mind entry, consideration and recheck, and the behaviour and its step; 8.2's mind cover; 8.2's squad morale; 8.2's volley; 8.2's weapon, its bloom, its burst and a charge level; 8.2's hit-stop action; 8.2's spawn wave and wave group; 8.14's pattern entry, its contributor and the contributor's eighteen forms, a surround's ring, and an influence layer; 8.14's second plan's who, faction and stance condition, the reputation and opinion bands, and the opinion action and condition, the meet block, the attack step and the taunt action, and the act and the act action; 8.9's second part's advert stock, a base's spoiling and its stage, an advert's work, a blueprint's tile and need, and the storyteller, its phases, points and wealth, and its event, and the population and its group; 8.7's line `per` and the support; 8.7's passive tree and its node; 8.7's second plan's rarity and roll_item action, the unique, and the monster rarity; \
         Sexton's grey-box kit's day, hour, world and space conditions; \
         Sexton's piece of a body, its loop and its poses, and the orders of two hands, with \
         a picture's place while another shows"
    );
}

#[test]
fn every_shape_a_field_names_is_described() {
    let world = world();
    let descriptions = world.resource::<KitDescriptions>();
    let mut named = Vec::new();
    for description in described(descriptions) {
        for field in description.fields() {
            shapes_named(field.ty(), &mut named);
        }
    }
    for name in &named {
        assert!(
            descriptions.get_shape(name).is_some(),
            "a field names the shape `{name}`, which nothing describes"
        );
    }
    let used: BTreeSet<&str> = named.into_iter().collect();
    for shape in descriptions.shapes() {
        // A kind's entry, which a field names through its kind.
        assert!(
            used.contains(shape.name())
                || [
                    "ability",
                    "affix",
                    // A `behaviours` entry and a `minds` entry.
                    "behaviour",
                    "mind_entry",
                    // A `patterns` entry and an `influence` entry.
                    "pattern_entry",
                    "influence_layer",
                    // A `factions` entry and an `acts` entry.
                    "faction",
                    "act",
                    "body_plan",
                    "calendar",
                    "conversation",
                    "cue_rule",
                    "cutscene",
                    "curve",
                    "damage_type",
                    "dialogue_node",
                    "effect",
                    "interaction",
                    "item_base",
                    "offers",
                    "quest",
                    "quest_stage",
                    // A `residents` entry's values and a `schedules` entry.
                    "resident",
                    "schedule",
                    "shop",
                    // A number's stand-in in an affix's line, which no
                    // field names by its type.
                    "rolled_value",
                    // A number's stand-in in a sim status band's `at`.
                    "drawn_at",
                    // A `passive_trees` entry, and a node, which its
                    // `nodes` field names by its form.
                    "passive_node",
                    "passive_tree",
                    // A map's values, which an `Object` field names by its
                    // form: a body plan's sites and a weather's states.
                    // And a `piece_orders` entry's rows of places.
                    "body_site",
                    "weather_state",
                    "piece_place",
                    "speaker",
                    "stat_bounds",
                    // A `storytellers` entry.
                    "storyteller",
                    // A `populations` entry.
                    "population",
                    // A `supports` entry.
                    "support",
                    // A `rarities` entry, a `uniques` entry and a
                    // `monster_rarities` entry.
                    "rarity",
                    "unique",
                    "monster_rarity_entry",
                    // A `pieces` and a `piece_orders` entry.
                    "piece",
                    "piece_orders",
                    "weather",
                    "weighted_table",
                ]
                .contains(&shape.name()),
            "the shape `{}` is described but no field names it",
            shape.name()
        );
    }
}

#[test]
fn each_sample_round_trips_to_its_described_defaults() {
    let world = world();
    for description in described(world.resource::<KitDescriptions>()) {
        let name = description.name();
        let sample = sample_of(description);
        let out = round_trip_of(description, sample.clone())
            .unwrap_or_else(|e| panic!("{name}: the sample does not round-trip: {e}"));
        for field in description.fields() {
            let Some(default) = field.default_json() else {
                if let Some(object) = sample.as_object()
                    && !description.is_one_of()
                {
                    // `despawn_outside` takes one of its bounds and
                    // `camera_rig` one of its kinds; an `Object` field is
                    // the value itself.
                    assert!(
                        object.contains_key(field.name())
                            || matches!(name, "despawn_outside" | "camera_rig")
                            || matches!(field.ty(), FieldType::Object(_)),
                        "{name}: the sample leaves out the required `{}`",
                        field.name()
                    );
                }
                continue;
            };
            // A field the sample gives is no default's to check: a
            // counter action names one of `add` and `set`.
            if sample.get(field.name()).is_some() {
                continue;
            }
            let expected: Value = serde_json::from_str(default)
                .unwrap_or_else(|e| panic!("{name}.{}: default: {e}", field.name()));
            let got = out.get(field.name()).cloned().unwrap_or(Value::Null);
            assert!(
                same(&got, &expected),
                "{name}.{}: the DTO's default {got} differs from the described {expected}",
                field.name()
            );
        }
    }
}

#[test]
fn a_one_of_shape_takes_each_field_alone_and_refuses_two() {
    let world = world();
    let descriptions = world.resource::<KitDescriptions>();
    let mut probed = 0;
    for shape in descriptions.shapes().filter(|shape| shape.is_one_of()) {
        let fields = shape.fields();
        for field in fields {
            let value = json!({ field.name(): valid_value(descriptions, field.ty()) });
            round_trip_of(shape, value.clone())
                .unwrap_or_else(|e| panic!("{}: {value} alone: {e}", shape.name()));
            probed += 1;
        }
        for pair in fields.windows(2) {
            let value = json!({
                pair[0].name(): valid_value(descriptions, pair[0].ty()),
                pair[1].name(): valid_value(descriptions, pair[1].ty()),
            });
            assert!(
                round_trip_of(shape, value.clone()).is_err(),
                "{}: took two fields: {value}",
                shape.name()
            );
        }
        assert!(
            round_trip_of(shape, json!({})).is_err(),
            "{}: took none",
            shape.name()
        );
    }
    assert_eq!(
        probed, 147,
        "the cue action's thirty-three forms, the target's four, the hit shape's two, the modifier's \
         four, the ability trigger's five, its target's four, its payload's eight, the offer's two, \
         a chemistry output's thirteen, a projectile end's one, a fixed camera's three, a camera \
         action's two, a condition's sixteen, a declared line's modifier's three, a space shape's \
         three, a cutscene step's ten and a navigator goal's four; a behaviour's two and a behaviour step's ten; a pattern contributor's eighteen"
    );
}

#[test]
fn each_described_enum_variant_deserializes() {
    let world = world();
    let mut variants = 0;
    for description in described(world.resource::<KitDescriptions>()) {
        for field in description.fields() {
            let FieldType::Enum(names) = field.ty() else {
                continue;
            };
            for variant in *names {
                let value = with_field(description, field.name(), json!(variant)).unwrap();
                round_trip_of(description, value).unwrap_or_else(|e| {
                    panic!("{}.{}: `{variant}`: {e}", description.name(), field.name())
                });
                variants += 1;
            }
            let value = with_field(description, field.name(), json!("no_such_variant")).unwrap();
            assert!(round_trip_of(description, value).is_err());
        }
    }
    assert_eq!(
        variants,
        3 + EASING_NAMES.len()
            + 4
            + 3
            + 3
            + 2
            + 3
            + 4
            + 3
            + 4
            + 3
            + 2
            + 3
            + 2
            + 2
            + 2
            + 2
            + 2
            + 2
            + 4
            + 2
            + 2
            + 1
            + 1
            + 2
            + 2
            + 2
            + 3 * 4
            + 3
            + 3
            + 2
            + 2
            + 2
            + 3
            + 3
            + 4
            + 3
            + 2
            + 2
            + 2
            + 2
            + 3
            + 2
            + 2
            + 3 * EASING_NAMES.len()
            + 2
            + 4
            + 3
            + 1
            + 1
            + 2
            + 2
            + 1
            + 3 * 4
            + 2
            + 2 * 2
            + 2 * 2
            + 3
            + 2,
        "the path follower's modes and easings, the squash triggers, the action targets, the \
         steering's modes, the aim's and the facing's sources, the facing's snaps, the wrap's \
         axes, the effect action's targets, the stack's refresh and expire policies, and the \
         ability action's ops and targets, the level's counter targets, the ability's \
         directions, a cap's past, a clip rule's motions, a hitbox's facings and credits, \
         a camera lead's sources, a blast's spare, point and land and an impact's land and four \
         actions' `at`, each with `aim`; a cue rule's reasons are a name or a list; the flag, \
         counter, stat and tags conditions' targets and the say action's; the quest action's ops \
         and targets and the quest condition's states and targets; an affix's kinds; the item action's \
         and the item condition's targets; a shop's payers and a price scale's targets; a stat \
         band's interrupts; a travel action's traveller; a cutscene's pan, move and light \
         easings; 8.2's navigator's modes, the walker's headings and ends and a remembered goal's senses; 8.2's third plan's `away` direction and the ability action's `reload` op, and the hit-stop action's targets; the waves' starts and the waves action's op; 8.14's second plan's stances of a who, a nearest, a faction's default and a stance condition, and the stance condition's sides; the opinion action's holders and the opinion condition's sides; an act action's actor and victim; 8.7's second plan's roll_item action's `at`; \
         a space condition's targets"
    );
}

#[test]
fn numeric_fields_take_their_extremes_and_refuse_beyond() {
    let world = world();
    let mut checked = 0;
    for description in described(world.resource::<KitDescriptions>()) {
        let name = description.name();
        for field in description.fields() {
            let accept = |value: Value| {
                let value = with_field(description, field.name(), value).unwrap();
                round_trip_of(description, value.clone())
                    .unwrap_or_else(|e| panic!("{name}.{}: refused {value}: {e}", field.name()));
            };
            let refuse = |value: Value| {
                let value = with_field(description, field.name(), value).unwrap();
                assert!(
                    round_trip_of(description, value.clone()).is_err(),
                    "{name}.{}: took {value}",
                    field.name()
                );
            };
            match *field.ty() {
                FieldType::F32 { min, max } => {
                    match min {
                        Bound::Open => accept(json!(-1e6)),
                        Bound::Inclusive(v) => {
                            accept(json!(v));
                            refuse(json!(v - 1.0));
                        }
                        Bound::Exclusive(v) => {
                            refuse(json!(v));
                            accept(json!(v + 1.0));
                        }
                    }
                    match max {
                        Bound::Open => accept(json!(1e6)),
                        Bound::Inclusive(v) => {
                            accept(json!(v));
                            refuse(json!(v + 1.0));
                        }
                        Bound::Exclusive(v) => {
                            refuse(json!(v));
                            accept(json!(v - 0.5));
                        }
                    }
                    refuse(json!("text"));
                    checked += 1;
                }
                FieldType::U32 { min, max } => {
                    match min {
                        None => accept(json!(0)),
                        Some(v) => {
                            accept(json!(v));
                            if v > 0 {
                                refuse(json!(v - 1));
                            }
                        }
                    }
                    match max {
                        None => accept(json!(u32::MAX)),
                        Some(v) => {
                            accept(json!(v));
                            refuse(json!(u64::from(v) + 1));
                        }
                    }
                    refuse(json!(-1));
                    checked += 1;
                }
                FieldType::I64 { min, max } => {
                    // A band's bounds keep their order: the probe sets both.
                    let paired = matches!(name, "opinion_band" | "reputation_band");
                    let probe = |value: Value| {
                        let mut probed = required_with(description, field.name(), value.clone());
                        if paired {
                            for bound in ["hostile_below", "friendly_from"] {
                                probed[bound] = value.clone();
                            }
                        }
                        probed
                    };
                    let accepts = |value: Value| {
                        let value = probe(value);
                        round_trip_of(description, value.clone()).unwrap_or_else(|e| {
                            panic!("{name}.{}: refused {value}: {e}", field.name())
                        });
                    };
                    let refuses = |value: Value| {
                        let value = probe(value);
                        assert!(
                            round_trip_of(description, value.clone()).is_err(),
                            "{name}.{}: took {value}",
                            field.name()
                        );
                    };
                    accepts(json!(min.unwrap_or(i64::MIN)));
                    accepts(json!(max.unwrap_or(i64::MAX)));
                    if max.is_none() {
                        refuses(json!(u64::MAX));
                    }
                    refuses(json!(0.5));
                    refuses(json!("text"));
                    checked += 1;
                }
                FieldType::Damage => {
                    accept(json!(0.0));
                    refuse(json!(-1.0));
                    accept(json!(1e6));
                    refuse(json!("text"));
                    accept(json!({ "damage": 1.0, "damage.fire": 0.0 }));
                    accept(json!({ "damage.fire": 1e6 }));
                    refuse(json!({ "damage.fire": -1.0 }));
                    refuse(json!({}));
                    refuse(json!({ "damage.fire": 0.0 }));
                    checked += 1;
                }
                _ => {}
            }
        }
    }
    assert_eq!(
        checked, 447,
        "the kit's numeric fields, five of them a number-or-map damage, six a skill's bases, \
         four a cue rule's amount, interval and cap, six a shake's, a loop's and a stop's, the \
         hit flash's interval, a look's overlay speed and depth and glow radius, its light's \
         radius and intensity and sound's volume, a lob's speed, a cone's reach, half angle, \
         rays, damage, knockback, sweep, push and far share, a conduction's damage, \
         reach, keep and jumps, a cap's max and a place's range, a blink's last seconds, a spawner's alive and first, a world rule's margin, a path's wait, a lift's board and back, a tag look's growth, an overlay bob's height and seconds, a health bar's rise and inset, and a camera rig's view height, zoom and priority and its lead's max, time and smoothing, a blast's far share, an impact's speed, per mass, most, floor, mass, amount, margin and scale, its extra's damage and its push's away, most and along, a pickup's fall, a steering's pace and a projectile's seconds, a counter condition's and a stat condition's bounds, an interactor's reach and size, an interactable's radius, a speaker's pace and a bark's seconds and size, an item base's stack and price, a weapon block's use time and crit chance, a rolled value's index and factor, an affix tier's level, weight and step, an affix weight's, an item's uid, level, count and condition, a rolled affix's tier, an inventory's cells, an item action's count and an item condition's bounds, a ground item's count, a shop's sale share, a shop entry's count and price, and a price scale's per, min and max; 8.9's sim status's hours and rate, a drawn level's min and max, and the delta's and cue's amounts, a band's `at` a number or a drawn level now; a stat band's below, above and gap; a sim status's impair and an effect action's amount; the sim's phase, a calendar's ratio, hours and seed, its start's season, day and hour, a season's days, mean and swing, a weather's period and a body site's cover; a calendar phase's hour; a schedule block's from and to; a cutscene camera's time, view height and blend, a move's time, a fade's progress and time, music's fade, and a light's intensity and time; 8.2's navigator's pace, arrive and repath, and the walker's pace and drop, its hop's rise and clear and its leap's across, lift and lock, a sight's range, cone and interval, the dark's below and range, a memory's forget and slots, and a remembered goal's within; a hearing's scale, a share's radius and a noise action's radius; an advert's capacity and hours; a mind entry's inertia and search, a recheck's near and far, and a schedule block's factor; a mind cover's radius and max; a squad morale's loss and below; a volley's speed, offset, count, arc, spread, spin, fixed angle, pierce, chain, fork, chain range and fork angle; a weapon's bloom add, max and recover, burst count and interval, spin-up and a charge level's after; a hit-stop action's seconds; the waves' rest, a spawn wave's after and a wave group's count, interval and delay; 8.14's pattern's radius, a pattern entry's directions, tolerance and inertia, and its contributors' weights, leads, arrivals, ranges, periods, spreads, bands, switches, distances, radii, reaches, waits and aboves; 8.14's alignment's and cohesion's radii, the queue's gap, the pass's reach and the four weights; a surround ring's slots, radius and turn; an influence layer's radius, strength, most, half-life and every; 8.14's second plan's relations' most, the reputation and opinion bands' bounds, the opinion action's add and set and the opinion condition's bounds, a meet block's distance and within, an attack pool's steal, an attack step's reach, recover and hold, a threat table's damage, near, radius, half-life and most, a taunt action's radius, and an act's opinion, victim, reputation, told and forget; 8.9's second part's advert stock's per, a stockpile's cell, an item's made, a base's spoiling hours, a spoil stage's below, an advert work's rate, a blueprint need's count, a storyteller's every, its phases' on and off, its points' per day and an event's cost, weight, after and cooldown, and a population group's count; 8.7's `per` step; 8.7's second plan's base drop level and weight, and a rarity's weight, prefixes and suffixes; a roll_item action's level and rolls; a unique's level, weight and step; a level's `level`; a monster rarity's weight; 8.13's space's floor; \
         a day, an hour, a world and a space condition's two bounds each; a piece's place, its \
         loop's frames and seconds, where two hands' orders begin, and a picture's place while \
         another shows"
    );
}

#[test]
fn the_snapshot_renders_one_line_per_component_shape_and_field() {
    let world = world();
    let text = world.resource::<KitDescriptions>().render();
    let count = |prefix: &str| text.lines().filter(|l| l.starts_with(prefix)).count();
    assert_eq!(count("component "), 82);
    assert_eq!(count("shape "), 242);
    assert_eq!(count("kind "), 38);
    assert!(count("  field ") >= 40, "{}", count("  field "));
    assert!(text.contains("component health: "));
    assert!(text.contains("  field invulnerability: f32 (>= 0) = 0.0 "));
    assert!(text.contains("  field jump_cut: f32 (>= 0, <= 1) = 0.5 "));
    assert!(text.contains("  field damaged: list of shape cue_action = [] "));
    assert!(text.contains("  field add: i64 = null "));
    assert!(
        text.contains("shape cue_action: One reaction to an event.\n  exactly one of its fields\n")
    );
    assert!(text.contains("kind tags: "));
    assert!(text.contains("  field roll: shape roll_action "));
    assert!(text.contains("  field table: loot_tables ID or entry "));
    assert!(text.contains("shape hit_shape: "));
    let first_shape = text.find("\nshape ").unwrap();
    assert!(text.rfind("\ncomponent ").unwrap() < first_shape);
    assert!(first_shape < text.find("\nkind ").unwrap());
    assert!(text.lines().all(|l| !l.ends_with(' ')));
}

#[test]
fn a_description_added_twice_panics_and_lookups_find_it() {
    let mut descriptions = KitDescriptions::new();
    descriptions.add(ComponentDescription::new("torch", "A light."));
    descriptions.add_shape(ComponentDescription::new("flame", "A flame.").one_of());
    descriptions.add_kind("torches", "Lights.");
    assert_eq!(descriptions.get("torch").unwrap().summary(), "A light.");
    assert!(descriptions.get("lamp").is_none());
    assert!(descriptions.get_shape("flame").unwrap().is_one_of());
    assert!(
        descriptions.get("flame").is_none(),
        "a shape is no component"
    );
    assert_eq!(descriptions.kinds().count(), 1);
    let twice = std::panic::catch_unwind(move || {
        descriptions.add_shape(ComponentDescription::new("flame", "Again."));
    });
    assert!(twice.is_err());
    let mut descriptions = KitDescriptions::new();
    descriptions.add(ComponentDescription::new("torch", "A light."));
    let twice = std::panic::catch_unwind(move || {
        descriptions.add(ComponentDescription::new("torch", "Again."));
    });
    assert!(twice.is_err());
}

// The kit debug pass, slice B: a description against the code it describes.

#[test]
fn the_item_bases_weapon_field_says_an_attack_reads_its_block() {
    let world = world();
    let descriptions = world.resource::<KitDescriptions>();
    let doc = |shape: &str, field: &str| {
        descriptions
            .get_shape(shape)
            .unwrap_or_else(|| panic!("no shape {shape}"))
            .fields()
            .iter()
            .find(|described| described.name() == field)
            .unwrap_or_else(|| panic!("{shape}: no field {field}"))
            .doc()
    };
    // A skill's `weapon_share` reads the block its holder wears (`D-332`).
    let share = described(descriptions)
        .flat_map(ComponentDescription::fields)
        .find(|described| described.name() == "weapon_share")
        .expect("a described `weapon_share`")
        .doc();
    assert!(share.contains("weapon block"), "{share}");
    let weapon = doc("item_base", "weapon");
    assert!(
        !weapon.contains("no attack"),
        "an attack with a `weapon_share` reads the block, and `item_base.weapon` says: {weapon}"
    );
}
