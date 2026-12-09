use super::*;
use serde_json::json;

/// A World with a clock, the live labels and the frame's labels.
fn world() -> World {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(LiveLabels::default());
    world.insert_resource(WorldLabels::default());
    world
}

/// One frame of `dt`: the tick, then the frame's labels drained.
fn frame(world: &mut World, dt: f32) -> Vec<WorldLabel> {
    world.resource_mut::<Time>().advance_frame(dt);
    label_tick(world);
    world.resource_mut::<WorldLabels>().drain().collect()
}

#[test]
fn an_amount_shows_whole_or_to_one_decimal() {
    assert_eq!(amount_text(3.0), "3");
    assert_eq!(amount_text(1.5), "1.5");
    assert_eq!(amount_text(12.34), "12.3");
    assert_eq!(amount_text(0.0), "0");
    assert_eq!(amount_text(-2.0), "-2");
}

#[test]
fn a_linear_channel_encodes_to_srgb() {
    assert_eq!(srgb_byte(0.0), 0);
    assert_eq!(srgb_byte(1.0), 255);
    assert_eq!(srgb_byte(0.5), 188);
    assert_eq!(srgb_byte(0.2), 124);
    assert_eq!((srgb_byte(-1.0), srgb_byte(2.0)), (0, 255), "clamped");
}

#[test]
fn a_label_pops_over_its_first_fifth_rises_and_fades_over_its_second_half() {
    let style = LabelStyle::new("sans").with_rise(40.0).with_pop(2.0);
    let at = |t| shape_at(&style, t);
    assert_eq!(at(0.0), (Vec2::ZERO, 2.0, 1.0));
    let (offset, scale, alpha) = at(0.1);
    assert!((scale - 1.5).abs() < 1e-6 && alpha == 1.0 && (offset.y + 4.0).abs() < 1e-5);
    assert_eq!(at(0.2).1, 1.0);
    assert_eq!(at(0.5).2, 1.0);
    assert!((at(0.75).2 - 0.5).abs() < 1e-6);
    assert_eq!(at(1.0), (Vec2::new(0.0, -40.0), 1.0, 0.0));
}

#[test]
fn a_label_draws_each_frame_ages_on_the_game_clock_and_holds_while_paused() {
    let mut world = world();
    let style = LabelStyle::new("sans")
        .with_seconds(0.5)
        .with_color([1.0, 0.5, 0.0, 1.0])
        .with_size(20.0);
    float_label(&mut world, &style, Vec2::new(10.0, 20.0), 3.0);
    let first = frame(&mut world, 0.1);
    assert_eq!(first.len(), 1);
    let label = &first[0];
    assert_eq!(
        (label.text.as_str(), label.font_id.as_str(), label.font_size),
        ("3", "sans", 20.0)
    );
    assert_eq!(
        (label.anchor, label.offset, label.scale),
        (Vec2::new(10.0, 20.0), Vec2::ZERO, 1.5)
    );
    assert_eq!(label.color, [255, 188, 0, 255]);

    let second = frame(&mut world, 0.1);
    assert!(
        (second[0].offset.y + 6.4).abs() < 1e-4,
        "a fifth of the way up"
    );

    world.resource_mut::<Time>().pause();
    for _ in 0..10 {
        let held = frame(&mut world, 0.1);
        assert!((held[0].offset.y + 6.4).abs() < 1e-4, "paused, still drawn");
    }
    world.resource_mut::<Time>().resume();
    let third = frame(&mut world, 0.2);
    assert!(third[0].color[3] < 255, "fading past half its seconds");
    assert!(frame(&mut world, 0.2).is_empty(), "gone after its seconds");
    assert_eq!(world.resource::<LiveLabels>().len(), 0);
}

#[test]
fn float_label_floats_a_games_number_in_its_style() {
    let mut world = world();
    let gold = LabelStyle::new("serif")
        .with_size(24.0)
        .with_color([1.0, 0.8, 0.0, 1.0]);
    crate::float_label(&mut world, &gold, Vec2::new(-8.0, 30.0), 12.5);
    crate::float_label(&mut world, &gold, Vec2::ZERO, f32::NAN);
    crate::float_label(&mut world, &gold, Vec2::new(f32::INFINITY, 0.0), 1.0);
    let drawn = frame(&mut world, 0.0);
    assert_eq!(
        drawn.len(),
        1,
        "a NaN amount and a non-finite anchor float nothing"
    );
    let label = &drawn[0];
    assert_eq!(
        (
            label.text.as_str(),
            label.font_id.as_str(),
            label.font_size,
            label.anchor
        ),
        ("12.5", "serif", 24.0, Vec2::new(-8.0, 30.0))
    );
    assert_eq!(label.color, [255, 231, 0, 255]);
    // Past the cap the oldest, the game's first, goes.
    for i in 0..MAX_LABELS {
        crate::float_label(&mut world, &gold, Vec2::ZERO, i as f32);
    }
    let drawn = frame(&mut world, 0.0);
    assert_eq!(drawn.len(), MAX_LABELS);
    assert_eq!(drawn[0].text, "0", "12.5 dropped");
    // A World without the cues' labels takes none.
    let mut bare = World::new();
    crate::float_label(&mut bare, &gold, Vec2::ZERO, 1.0);
    assert!(!bare.has_resource::<LiveLabels>());
}

#[test]
fn without_frame_labels_they_still_age() {
    let mut world = world();
    world.remove_resource::<WorldLabels>();
    float_label(
        &mut world,
        &LabelStyle::new("sans").with_seconds(0.1),
        Vec2::ZERO,
        1.0,
    );
    world.resource_mut::<Time>().advance_frame(0.0);
    label_tick(&mut world);
    world.resource_mut::<Time>().advance_frame(0.2);
    label_tick(&mut world);
    assert_eq!(world.resource::<LiveLabels>().len(), 0);
}

#[test]
fn an_empty_label_takes_no_style_and_a_partial_one_needs_a_font() {
    let empty: LabelDef = serde_json::from_value(json!({})).unwrap();
    assert!(empty.0.is_none());
    assert_eq!(
        serde_json::to_value(LabelDef(None, None)).unwrap(),
        json!({})
    );
    let named: LabelDef = serde_json::from_value(json!({ "font": "sans", "size": 20 })).unwrap();
    assert_eq!(named.0, Some(LabelStyle::new("sans").with_size(20.0)));
    let written = serde_json::to_value(named).unwrap();
    assert_eq!(written["font"], "sans");
    assert_eq!(written["rise"], 32.0, "every field, as a style writes it");
    let partial = serde_json::from_value::<LabelDef>(json!({ "size": 20 }))
        .err()
        .unwrap()
        .to_string();
    assert!(partial.contains("names its font"), "{partial}");
    for bad in [
        json!({ "font": "" }),
        json!({ "font": "sans", "size": 0 }),
        json!({ "color": [1, 1, 1, 1] }),
        json!({ "font": "sans", "glow": 1 }),
        json!({ "font": "sans", "rise": "up" }),
    ] {
        assert!(
            serde_json::from_value::<LabelDef>(bad.clone()).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn a_type_label_takes_merge_ticks_and_crit_and_a_named_style_none() {
    let grouped = json!({
        "merge": 0.25,
        "ticks": { "size": 10.0, "kind": { "any": ["elemental"] } },
        "crit": { "size": 24.0, "color": [1.0, 0.75, 0.0, 1.0] }
    });
    let def: LabelDef = serde_json::from_value(grouped.clone()).unwrap();
    let part = def.1.as_deref().unwrap();
    assert_eq!(def.0, None);
    assert_eq!(part.merge, Some(0.25));
    assert_eq!(part.ticks.as_ref().map(|ticks| ticks.size), Some(10.0));
    assert_eq!(
        part.crit,
        Some(CritLabel {
            size: 24.0,
            color: [1.0, 0.75, 0.0, 1.0]
        })
    );
    assert_eq!(serde_json::to_value(def).unwrap(), grouped);
    let ticks_only: LabelDef = serde_json::from_value(json!({ "ticks": { "size": 8 } })).unwrap();
    assert!(ticks_only.1.unwrap().ticks.unwrap().kind.is_everything());
    for bad in [
        json!({ "font": "sans", "merge": 0.25 }),
        json!({ "merge": 0 }),
        json!({ "ticks": {} }),
        json!({ "ticks": { "size": 10, "kind": { "any": ["Fire"] } } }),
        json!({ "crit": { "size": 24 } }),
        json!({ "crit": { "size": 24, "color": [1, 1, 1, 1], "glow": 1 } }),
    ] {
        assert!(
            serde_json::from_value::<LabelDef>(bad.clone()).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn upstairs_float_label_on_keeps_its_floor_and_float_label_floor_0() {
    let mut world = world();
    let style = LabelStyle::new("sans");
    float_label_on(&mut world, &style, Vec2::new(4.0, 8.0), 2.0, 1);
    float_label(&mut world, &style, Vec2::new(4.0, 8.0), 3.0);
    float_label_on(&mut world, &style, Vec2::new(4.0, 8.0), f32::NAN, 1);
    let drawn: Vec<(String, Option<i8>)> = frame(&mut world, 0.0)
        .into_iter()
        .map(|label| (label.text, label.floor))
        .collect();
    assert_eq!(
        drawn,
        [("2".to_string(), Some(1)), ("3".to_string(), Some(0))]
    );
}

#[test]
fn upstairs_a_cues_label_floats_on_its_subjects_floor() {
    use tungsten_core::{
        Above, CommandBuffer, DataRegistry, Floor, Floors, PhysicsLayers, Plugin, Schedule, Stage,
    };

    use crate::{CueAction, Cues, DamagePart, DamageRequest, Health, Tags};
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(WorldLabels::default());
    let mut schedule = Schedule::new();
    crate::TagsPlugin::new()
        .with_tags(["fire"])
        .build(&mut schedule, &mut world);
    crate::HealthPlugin.build(&mut schedule, &mut world);
    crate::CuesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "fire": { "label_style": { "font": "sans" } } })).unwrap();
    world.resource_mut::<DataRegistry>().insert("game", types);
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    world.insert_resource(table);
    // A named style's label, a type's label, a crit's part label and a text
    // part label, which floats among the step's own parts.
    let crit = json!({ "label": { "crit": { "size": 24.0, "color": [1.0, 1.0, 1.0, 1.0] } } });
    let text = json!({ "label": { "text": "Hot" } });
    let part =
        |label: &serde_json::Value| -> CueAction { serde_json::from_value(label.clone()).unwrap() };
    let cues = || {
        Cues::new()
            .on("damaged", [CueAction::label(LabelStyle::new("mono"))])
            .on("damaged_part", [CueAction::type_label()])
            .on("damaged_part", [part(&crit)])
            .on("damaged_part", [part(&text)])
    };
    let upstairs = world.spawn_with((Health::new(100.0), cues(), Floor(1)));
    let downstairs = world.spawn_with((Health::new(100.0), cues()));
    for target in [upstairs, downstairs] {
        let fire = DamagePart::new(2.0).with_tags(Tags::new(["fire"]));
        DamageRequest::from_parts(target, [fire])
            .with_crit(true)
            .apply(&mut world);
    }
    // A step of the cues, then a frame of no time drawn.
    world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
    world.resource_mut::<Time>().enter_fixed_step();
    schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
    world.resource_mut::<Time>().leave_fixed_steps();
    world.resource_mut::<Time>().advance_frame(0.0);
    schedule.run_stage(Stage::PostUpdate, &mut world, |_, _| {});
    let mut floated: Vec<(String, String, f32, Option<i8>)> = world
        .resource_mut::<WorldLabels>()
        .drain()
        .map(|label| (label.text, label.font_id, label.font_size, label.floor))
        .collect();
    floated.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let expected = |text: &str, font: &str, size: f32| {
        [0, 1].map(|floor| (text.to_string(), font.to_string(), size, Some(floor)))
    };
    let expected: Vec<(String, String, f32, Option<i8>)> = [
        expected("2", "mono", 16.0),
        expected("2", "sans", 16.0),
        expected("2", "sans", 24.0),
        expected("Hot", "sans", 16.0),
    ]
    .concat();
    assert_eq!(floated, expected, "each on its subject's floor");
}
