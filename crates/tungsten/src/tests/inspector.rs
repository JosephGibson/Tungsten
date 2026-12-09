use super::*;
use std::path::PathBuf;

use crate::app::WindowSize;
use tungsten_core::assets::{FilterMode, TextureHandle, UvRect};
use tungsten_core::components::{ParallaxLayer, SpriteFlip};
use tungsten_core::input::MouseButton;
use tungsten_core::ui::UiTree;

fn make_world() -> World {
    let mut world = World::new();
    world.insert_resource(InspectorState::new());
    world.insert_resource(default_inspect_registry());
    world.insert_resource(CameraState::new());
    world.insert_resource(WindowSize {
        width: 800,
        height: 600,
    });
    world.insert_resource(AssetRegistry::new());
    world
}

/// Register square sprite and spawn at top-left position.
fn spawn_sprite(world: &mut World, id: &str, pos: Vec2, size: u32) -> Entity {
    let asset_id = world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry missing")
        .register_sprite(
            id.to_string(),
            FilterMode::Nearest,
            size,
            size,
            PathBuf::from(format!("test/{id}.png")),
            TextureHandle(0),
            UvRect::FULL,
            None,
            None,
            None,
        );
    let e = world.spawn();
    world.insert(e, Transform::from_position(pos));
    world.insert(e, Sprite::new(asset_id));
    world.insert(e, Visibility::default());
    e
}

fn press_mouse3_at(world: &mut World, x: f32, y: f32) {
    let mut input = InputState::new();
    input.update_cursor_position(x, y);
    input.mouse_down(MouseButton::Middle);
    world.insert_resource(input);
    world.insert_resource(ActionMap::default_map());
}

#[test]
fn default_inspect_registry_registers_canonical_components() {
    assert_eq!(default_inspect_registry().len(), 6);
}

#[test]
fn pick_selects_sprite_under_cursor_on_mouse3_edge() {
    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;

    let target = spawn_sprite(&mut world, "target", Vec2::new(100.0, 100.0), 16);
    let _decoy = spawn_sprite(&mut world, "decoy", Vec2::new(500.0, 500.0), 16);

    press_mouse3_at(&mut world, 108.0, 108.0);
    inspector_pick_system(&mut world);

    let selected = world.get_resource::<InspectorState>().unwrap().selected;
    assert_eq!(selected, Some(target));
}

#[test]
fn pick_finds_a_flipped_sprite_where_it_draws() {
    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;
    let flipped = spawn_sprite(&mut world, "flipped", Vec2::new(100.0, 100.0), 16);
    world.get_mut::<Transform>(flipped).unwrap().scale = Vec2::new(-1.0, 1.0);

    // Drawn over x 84..100, not 100..116.
    for (x, picked) in [(92.0, Some(flipped)), (108.0, None)] {
        press_mouse3_at(&mut world, x, 108.0);
        inspector_pick_system(&mut world);
        let selected = world.get_resource::<InspectorState>().unwrap().selected;
        assert_eq!(selected, picked, "x {x}");
    }
}

/// The entity a middle press at screen (`x`, `y`) picks.
fn picked_at(world: &mut World, x: f32, y: f32) -> Option<Entity> {
    press_mouse3_at(world, x, y);
    inspector_pick_system(world);
    world.get_resource::<InspectorState>().unwrap().selected
}

#[test]
fn pick_finds_a_parallax_sprite_where_it_draws() {
    // At scroll factor (0.5, 0.5) under a camera at (200, 0), the extract
    // draws a sprite whose Transform sits at (300, 100) at (400, 100): on
    // screen at (200, 100), its Transform's box at (100, 100).
    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;
    world.get_resource_mut::<CameraState>().unwrap().position = Vec2::new(200.0, 0.0);
    let far = spawn_sprite(&mut world, "far", Vec2::new(300.0, 100.0), 16);
    world.insert(far, ParallaxLayer::uniform(0.5));
    assert_eq!(
        picked_at(&mut world, 208.0, 108.0),
        Some(far),
        "where it draws"
    );
    assert_eq!(
        picked_at(&mut world, 108.0, 108.0),
        None,
        "inside its Transform's box only"
    );
}

#[test]
fn pick_finds_an_anchored_sprite_where_it_draws() {
    // A 32 × 32 frame anchored at (8, 16) draws its anchor on the position
    // (100, 100): over x 92..124 and y 84..116, and flipped, mirrored about
    // the anchor, over x 76..108.
    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;
    let anchored = spawn_sprite(&mut world, "anchored", Vec2::new(100.0, 100.0), 32);
    world
        .get_resource_mut::<AssetRegistry>()
        .unwrap()
        .set_sprite_frame("anchored", None, Some([8.0, 16.0]));
    assert_eq!(picked_at(&mut world, 94.0, 86.0), Some(anchored), "drawn");
    assert_eq!(
        picked_at(&mut world, 128.0, 128.0),
        None,
        "inside its unanchored box only"
    );
    world.insert(anchored, SpriteFlip(true));
    assert_eq!(picked_at(&mut world, 80.0, 86.0), Some(anchored), "flipped");
    assert_eq!(
        picked_at(&mut world, 118.0, 90.0),
        None,
        "where it draws unflipped only"
    );
}

#[test]
fn pick_clears_selection_when_cursor_is_in_empty_space() {
    // Regression: empty-space click clears instead of nearest-picking.
    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;

    let player = spawn_sprite(&mut world, "player", Vec2::new(100.0, 100.0), 16);
    world.get_resource_mut::<InspectorState>().unwrap().selected = Some(player);

    press_mouse3_at(&mut world, 600.0, 400.0);
    inspector_pick_system(&mut world);

    assert_eq!(
        world.get_resource::<InspectorState>().unwrap().selected,
        None
    );
}

#[test]
fn pick_prefers_smaller_aabb_when_sprites_overlap() {
    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;

    let _bg = spawn_sprite(&mut world, "bg", Vec2::new(0.0, 0.0), 200);
    let fg = spawn_sprite(&mut world, "fg", Vec2::new(90.0, 90.0), 20);

    press_mouse3_at(&mut world, 100.0, 100.0);
    inspector_pick_system(&mut world);

    assert_eq!(
        world.get_resource::<InspectorState>().unwrap().selected,
        Some(fg)
    );
}

#[test]
fn pick_hits_physics_body_without_sprite_component() {
    // Regression: custom-extracted player still pickable via physics footprint.
    use tungsten_core::physics::{Collider, Position};

    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;

    let body = world.spawn();
    world.insert(body, Position(Vec2::new(200.0, 200.0)));
    world.insert(body, Collider::aabb(Vec2::splat(16.0)));

    let _decoy = spawn_sprite(&mut world, "decoy", Vec2::new(800.0, 800.0), 16);

    press_mouse3_at(&mut world, 205.0, 205.0);
    inspector_pick_system(&mut world);

    assert_eq!(
        world.get_resource::<InspectorState>().unwrap().selected,
        Some(body)
    );
}

#[test]
fn pick_hits_circle_collider_bounding_box() {
    use tungsten_core::physics::{Collider, Position};

    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;

    let ball = world.spawn();
    world.insert(ball, Position(Vec2::new(100.0, 100.0)));
    world.insert(ball, Collider::circle(8.0));

    press_mouse3_at(&mut world, 102.0, 98.0);
    inspector_pick_system(&mut world);

    assert_eq!(
        world.get_resource::<InspectorState>().unwrap().selected,
        Some(ball)
    );
}

#[test]
fn pick_tests_a_body_where_the_last_frame_drew_it() {
    // The world `pre_update` sees at an accumulator rollover: the clock has
    // set the new frame's alpha, the steps have not run, and the body's
    // `Transform` holds the point the last frame's `physics_sync` drew.
    use tungsten_core::Time;
    use tungsten_core::physics::{Collider, Position, PrevPosition};

    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;
    let mut time = Time::new();
    time.advance_frame(time.fixed_step() * 0.1);
    assert!((time.alpha() - 0.1).abs() < 1e-6, "{}", time.alpha());
    world.insert_resource(time);

    let body = world.spawn();
    world.insert(body, PrevPosition(Vec2::new(0.0, 50.0)));
    world.insert(body, Position(Vec2::new(100.0, 50.0)));
    world.insert(body, Transform::from_position(Vec2::new(90.0, 50.0)));
    world.insert(body, Collider::aabb(Vec2::splat(4.0)));

    for (x, picked) in [(90.0, Some(body)), (100.0, None), (10.0, None)] {
        press_mouse3_at(&mut world, x, 50.0);
        inspector_pick_system(&mut world);
        assert_eq!(
            world.get_resource::<InspectorState>().unwrap().selected,
            picked,
            "a click at x {x}"
        );
    }
}

#[test]
fn pick_skips_invisible_sprites() {
    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;

    let hidden = spawn_sprite(&mut world, "hidden", Vec2::new(100.0, 100.0), 16);
    world.get_mut::<Visibility>(hidden).unwrap().visible = false;

    press_mouse3_at(&mut world, 108.0, 108.0);
    inspector_pick_system(&mut world);

    assert_eq!(
        world.get_resource::<InspectorState>().unwrap().selected,
        None
    );
}

#[test]
fn pick_ignores_hover_without_mouse3_edge() {
    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;
    world.insert_resource(ActionMap::default_map());

    let _e = spawn_sprite(&mut world, "e", Vec2::new(100.0, 100.0), 16);

    let mut input = InputState::new();
    input.update_cursor_position(108.0, 108.0);
    world.insert_resource(input);

    inspector_pick_system(&mut world);

    assert!(
        world
            .get_resource::<InspectorState>()
            .unwrap()
            .selected
            .is_none()
    );
}

#[test]
fn pick_noop_when_disabled() {
    let mut world = make_world();
    let _e = spawn_sprite(&mut world, "e", Vec2::ZERO, 16);
    press_mouse3_at(&mut world, 0.0, 0.0);

    inspector_pick_system(&mut world);

    assert!(
        world
            .get_resource::<InspectorState>()
            .unwrap()
            .selected
            .is_none()
    );
}

#[test]
fn pick_skips_when_cursor_is_outside_window() {
    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;
    world.insert_resource(ActionMap::default_map());
    let _e = spawn_sprite(&mut world, "e", Vec2::ZERO, 16);

    let mut input = InputState::new();
    input.mouse_down(MouseButton::Middle);
    world.insert_resource(input);

    inspector_pick_system(&mut world);

    assert!(
        world
            .get_resource::<InspectorState>()
            .unwrap()
            .selected
            .is_none()
    );
}

#[test]
fn stale_selection_is_cleared_before_picking() {
    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;
    world.insert_resource(ActionMap::default_map());

    let doomed = spawn_sprite(&mut world, "doomed", Vec2::ZERO, 16);
    world.get_resource_mut::<InspectorState>().unwrap().selected = Some(doomed);
    world.despawn(doomed);

    let input = InputState::new();
    world.insert_resource(input);

    inspector_pick_system(&mut world);

    assert!(
        world
            .get_resource::<InspectorState>()
            .unwrap()
            .selected
            .is_none()
    );
}

/// The views' frame after a frame `interval` ms apart from the one before.
fn views_frame(world: &mut World, interval: Option<f32>) {
    if !world.has_resource::<UiTree>() {
        world.insert_resource(UiTree::new());
    }
    let mut timings = crate::telemetry::FrameTimings::new();
    timings.interval_ms = interval;
    world.insert_resource(timings);
    crate::debug_views::update(world);
}

/// The window's header and its rows' cells.
fn window_texts(world: &World) -> (String, Vec<Vec<String>>) {
    let window = world
        .resource::<InspectorState>()
        .window
        .as_ref()
        .expect("open");
    let tree = world.resource::<UiTree>();
    let text = |id: WidgetId| -> String {
        tree.text(id)
            .map(|text| text.spans.iter().map(|span| span.text.as_str()).collect())
            .unwrap_or_default()
    };
    let columns: Vec<&[WidgetId]> = window
        .columns
        .iter()
        .map(|column| tree.children(*column))
        .collect();
    let rows = (0..columns[0].len())
        .map(|i| columns.iter().map(|column| text(column[i])).collect())
        .collect();
    (text(window.header.unwrap()), rows)
}

#[test]
fn the_window_says_middle_click_to_pick_with_nothing_selected() {
    let mut world = make_world();
    world.resource_mut::<InspectorState>().enabled = true;
    views_frame(&mut world, None);
    let (header, rows) = window_texts(&world);
    assert_eq!(header, "middle-click an entity to pick");
    assert!(rows.is_empty());
}

#[test]
fn the_window_lists_the_entity_then_section_row_and_value_columns() {
    let mut world = make_world();
    let e = world.spawn();
    world.insert(e, Tag::new("hero"));
    world.insert(e, Transform::from_position(Vec2::new(3.0, 5.0)));
    let mut state = InspectorState::new();
    state.enabled = true;
    state.selected = Some(e);
    world.insert_resource(state);
    views_frame(&mut world, None);
    let (header, rows) = window_texts(&world);
    assert_eq!(header, format!("entity {e}"));
    assert_eq!(header, format!("entity Entity({})", e.id()));
    assert_eq!(rows[0], ["Tag", ""], "the component's header row");
    assert_eq!(rows[1], ["name", "hero"], "its field below it");
    let transform = rows.iter().position(|row| row[0] == "Transform").unwrap();
    assert_eq!(rows[transform + 1][0], "pos");

    let bare = world.spawn();
    world.resource_mut::<InspectorState>().selected = Some(bare);
    views_frame(&mut world, None);
    let (header, rows) = window_texts(&world);
    assert_eq!(header, format!("entity {bare}"));
    assert_eq!(rows, [["(no registered components)", ""]]);
}

#[test]
fn a_new_selection_refreshes_at_once_and_otherwise_the_interval_does() {
    let mut world = make_world();
    let hero = world.spawn();
    world.insert(hero, Tag::new("hero"));
    let villain = world.spawn();
    world.insert(villain, Tag::new("villain"));
    {
        let state = world.resource_mut::<InspectorState>();
        state.enabled = true;
        state.selected = Some(hero);
        state.refresh_interval_ms = 100.0;
    }
    views_frame(&mut world, None);
    assert_eq!(window_texts(&world).1[1][1], "hero");

    world.get_mut::<Tag>(hero).unwrap().name = "renamed".into();
    views_frame(&mut world, Some(60.0));
    assert_eq!(window_texts(&world).1[1][1], "hero", "inside the interval");
    views_frame(&mut world, Some(60.0));
    assert_eq!(window_texts(&world).1[1][1], "renamed", "past it");

    world.resource_mut::<InspectorState>().selected = Some(villain);
    views_frame(&mut world, Some(1.0));
    let (header, rows) = window_texts(&world);
    assert_eq!(header, format!("entity {villain}"), "at once");
    assert_eq!(rows[1][1], "villain");
}

#[test]
fn sprite_rows_print_the_asset_name() {
    let mut world = make_world();
    let e = spawn_sprite(&mut world, "hero", Vec2::ZERO, 16);
    let registry = default_inspect_registry();
    let (_, read) = registry
        .iter()
        .find(|(label, _)| *label == "Sprite")
        .expect("Sprite is registered by default");
    let rows = read(&world, e);
    assert_eq!(rows[0], ("asset", "hero".to_string()));
    assert_eq!(rows.len(), 3);
}

#[test]
fn pick_follows_a_rotated_camera() {
    // The pick turned the cursor by the inverse of the camera's rotation:
    // at position (100, 50), zoom 2 and rotation 0.5 rad, the pixel where
    // (130, 70) draws mapped to (133.04, 35.56).
    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;
    {
        let camera = world.get_resource_mut::<CameraState>().unwrap();
        camera.position = Vec2::new(100.0, 50.0);
        camera.zoom = 2.0;
        camera.rotation = 0.5;
    }
    let target = spawn_sprite(&mut world, "target", Vec2::new(126.0, 66.0), 8);
    // (130, 70) relative to the camera, turned back by the rotation and
    // scaled by the zoom: the pixel it draws at.
    let (sin, cos) = 0.5_f32.sin_cos();
    let local = Vec2::new(30.0, 20.0);
    let screen = Vec2::new(
        local.x * cos + local.y * sin,
        -local.x * sin + local.y * cos,
    ) * 2.0;
    press_mouse3_at(&mut world, screen.x, screen.y);
    inspector_pick_system(&mut world);
    let selected = world.get_resource::<InspectorState>().unwrap().selected;
    assert_eq!(selected, Some(target));
}

// ---- M58 step 6: component headers and value hues ----

#[test]
fn each_value_takes_its_kinds_hue() {
    use crate::debug_views::{AMBER, CYAN, GREEN, VIOLET};
    for (value, hue) in [
        ("true", VIOLET),
        ("false", VIOLET),
        ("12", CYAN),
        ("-0.5", CYAN),
        ("(1.00, 2.00)", CYAN),
        ("[255, 0, 0, 255]", CYAN),
        ("Entity(3)", AMBER),
        ("lab_hero", GREEN),
        ("", GREEN),
        ("(a, 2)", GREEN),
        ("()", GREEN),
        ("Entity()", GREEN),
    ] {
        assert_eq!(value_hue(value), hue, "{value:?}");
    }
}

/// A custom component whose rows hold one value of each kind.
struct Kinds;

impl Inspectable for Kinds {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        [
            ("on", "true"),
            ("off", "false"),
            ("count", "12"),
            ("bias", "-0.5"),
            ("at", "(1.00, 2.00)"),
            ("tint", "[255, 0, 0, 255]"),
            ("target", "Entity(3)"),
            ("name", "lab_hero"),
            ("note", ""),
        ]
        .into_iter()
        .map(|(field, value)| (field, value.to_string()))
        .collect()
    }
}

#[test]
fn a_header_row_per_component_holds_its_fields_indented_each_in_its_hue() {
    use crate::debug_views::{AMBER, CYAN, GREEN, LABEL, VALUE, VIOLET};
    let mut world = make_world();
    world
        .resource_mut::<InspectRegistry>()
        .register::<Kinds>("Kinds");
    let e = world.spawn();
    world.insert(e, Tag::new("hero"));
    world.insert(e, Kinds);
    {
        let state = world.resource_mut::<InspectorState>();
        state.enabled = true;
        state.selected = Some(e);
    }
    views_frame(&mut world, None);
    world.resource_mut::<UiTree>().layout(
        Vec2::new(800.0, 600.0),
        &mut tungsten_core::ui::FixedAdvanceMeasure::default(),
    );
    let window = world.resource::<InspectorState>().window.as_ref().unwrap();
    let tree = world.resource::<UiTree>();
    let names = tree.children(window.columns[0]);
    let values = tree.children(window.columns[1]);
    let text = |id: WidgetId| -> String {
        tree.text(id)
            .map(|text| text.spans.iter().map(|span| span.text.as_str()).collect())
            .unwrap_or_default()
    };
    let style = |id: WidgetId| tree.resolved_style(id).unwrap().text.clone();
    let start = |id: WidgetId| tree.layout_style(id).unwrap().padding.start;
    let at = (0..names.len())
        .find(|i| text(names[*i]) == "Kinds")
        .unwrap();
    assert_eq!(
        (style(names[at]).weight, style(names[at]).color),
        (600, VALUE)
    );
    assert_eq!(start(names[at]), 6.0, "the header row");
    let hues = [VIOLET, VIOLET, CYAN, CYAN, CYAN, CYAN, AMBER, GREEN, GREEN];
    for (k, hue) in hues.into_iter().enumerate() {
        let row = at + 1 + k;
        assert_eq!(start(names[row]), 18.0, "{}: indented", text(names[row]));
        assert_eq!(style(names[row]).color, LABEL);
        assert_eq!(style(values[row]).color, hue, "{}", text(values[row]));
        assert_eq!(style(values[row]).weight, 400);
    }
    let header = window.header.unwrap();
    assert_eq!(text(header), format!("entity {e}"));
    assert_eq!(style(header).weight, 600, "the header line");
    assert_eq!(start(names[0]), 6.0, "Tag's header row first");
}

#[test]
fn pick_finds_a_sprite_where_the_isometric_view_and_its_floor_draw_it() {
    use tungsten_core::components::DrawHeight;
    use tungsten_core::physics::PhysicsLayers;
    use tungsten_core::{Above, Floor, Floors, Orientation};

    // Under the isometric view the extract draws a sprite whose Transform
    // sits at ground (100, 60) from view (40, 80): its box 40..56 by
    // 80..96, where its Transform's box, 100..116 by 60..76, picks nothing.
    let mut world = make_world();
    world.get_resource_mut::<InspectorState>().unwrap().enabled = true;
    world.insert_resource(Orientation::Isometric);
    let keg = spawn_sprite(&mut world, "keg", Vec2::new(100.0, 60.0), 16);
    assert_eq!(picked_at(&mut world, 48.0, 88.0), Some(keg));
    assert_eq!(picked_at(&mut world, 108.0, 68.0), None);

    // On floor 1 of a table a 32 px storey apart, lifted 32 px, and a
    // `DrawHeight` of 8 lifts it 8 more: its box 40..56 by 40..56.
    let layers = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(32.0, Above::Hide, &["world"], &levels, &layers).unwrap();
    world.insert_resource(table);
    world.insert(keg, Floor(1));
    world.insert(keg, DrawHeight(8.0));
    assert_eq!(picked_at(&mut world, 48.0, 44.0), Some(keg));
    assert_eq!(picked_at(&mut world, 48.0, 88.0), None);
    assert_eq!(
        drawn_box(&world, keg, Vec2::ZERO, None),
        Some((Vec2::new(40.0, 40.0), Vec2::splat(16.0)))
    );

    // A focus on floor 0 hides floor 1 under `above: hide`: the extract
    // draws no keg there, and the pick takes none.
    world.spawn_with((
        Transform::from_position(Vec2::new(20.0, 20.0)),
        tungsten_core::components::ViewFocus::default(),
    ));
    assert_eq!(picked_at(&mut world, 48.0, 44.0), None);
}
