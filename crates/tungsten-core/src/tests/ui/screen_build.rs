use glam::Vec2;

use super::*;
use crate::display::ScaleFactor;
use crate::ecs::EventQueue;
use crate::input::{
    ActionMap, GamepadButton, GamepadId, InputState, KeyCode, MouseButton, RoutedInput,
};
use crate::time::Time;
use crate::ui::{
    ClipRect, FixedAdvanceMeasure, LayoutStats, PaintList, ScreenFile, Theme, UiDebug, UiEvent,
    WidgetKind, to_physical, ui_route_system,
};

const VIEWPORT: Vec2 = Vec2::new(800.0, 600.0);

/// What the test bindings read.
#[derive(Debug, Clone, Default)]
struct Values {
    text: String,
    on: bool,
    number: f32,
    tab: f32,
    shown: bool,
    enabled: bool,
    fill: f32,
    rows: Vec<UiRow>,
}

/// The nodes the `cards` mount was called with.
#[derive(Debug, Default)]
struct Mounted(Vec<WidgetId>);

fn values(world: &World) -> &Values {
    world.resource::<Values>()
}

fn text(world: &World) -> String {
    values(world).text.clone()
}

fn readout(world: &World) -> String {
    format!("{:.0}%", values(world).number * 100.0)
}

fn on(world: &World) -> UiValue {
    UiValue::Bool(values(world).on)
}

fn number(world: &World) -> UiValue {
    UiValue::Number(values(world).number)
}

fn tab(world: &World) -> UiValue {
    UiValue::Number(values(world).tab)
}

fn shown(world: &World) -> bool {
    values(world).shown
}

fn enabled(world: &World) -> bool {
    values(world).enabled
}

fn fill(world: &World) -> f32 {
    values(world).fill
}

fn rows(world: &World) -> Vec<UiRow> {
    values(world).rows.clone()
}

fn cards(world: &mut World, node: WidgetId) {
    world.resource_mut::<Mounted>().0.push(node);
    world.resource_mut::<UiTree>().label(node, "mounted");
}

/// A world holding `files` as `ui_screens`, a tree, and the test bindings.
fn world(files: &[(&str, &str)]) -> World {
    let mut world = World::new();
    world.insert_resource(UiTree::new());
    let mut registry = UiScreenRegistry::new();
    for (id, json) in files {
        let file = ScreenFile::from_json(json).unwrap_or_else(|e| panic!("{id}: {e}"));
        registry.insert(*id, file);
    }
    world.insert_resource(registry);
    world.insert_resource(Values {
        shown: true,
        enabled: true,
        ..Values::default()
    });
    world.insert_resource(Mounted::default());
    UiBindings::of(&mut world)
        .text("text", text)
        .text("readout", readout)
        .value("on", on)
        .value("number", number)
        .value("tab", tab)
        .visible("shown", shown)
        .enabled("enabled", enabled)
        .fill("fill", fill)
        .rows("rows", rows)
        .mount("cards", cards);
    world
}

/// A file whose screen card, 300 units wide, holds `children`.
fn screen(children: &str) -> String {
    format!(
        r#"{{"version": 1, "root": {{"kind": "screen", "width": 300, "children": [{children}]}}}}"#
    )
}

/// `world` with `children`'s screen built as `menu`.
fn built(children: &str) -> (World, BuiltScreen) {
    let mut world = world(&[("menu", &screen(children))]);
    let built = build(&mut world, "menu").expect("built");
    (world, built)
}

fn layout(world: &mut World) -> LayoutStats {
    let tree = world.resource_mut::<UiTree>();
    let stats = tree.layout(VIEWPORT, &mut FixedAdvanceMeasure::default());
    tree.clear_paint_dirty();
    stats
}

fn tree(world: &World) -> &UiTree {
    world.resource::<UiTree>()
}

fn keyed(world: &World, root: WidgetId, key: &str) -> WidgetId {
    node(world, root, key).unwrap_or_else(|| panic!("no node keyed {key}"))
}

fn warned(world: &World) -> &HashSet<String> {
    &world.resource::<UiScreens>().warned
}

#[test]
fn a_screen_builds_its_kinds_in_file_order() {
    let json = r#"{"version": 1, "root": {"kind": "screen", "width": 300, "children": [
          {"kind": "heading", "text": "Paused", "centred": true},
          {"kind": "label", "text": "one"},
          {"kind": "button", "key": "go", "text": "Go"},
          {"kind": "row", "children": [{"kind": "note", "text": "a"}, {"kind": "small", "text": "b"}]},
          {"kind": "toggle_row", "key": "t", "caption": "Toggle"}
        ], "over": [{"kind": "column", "key": "foot", "children": [{"kind": "small", "text": "v1"}]}]}}"#;
    let mut world = world(&[("menu", json)]);
    let built = build(&mut world, "menu").expect("built");
    let tree = tree(&world);
    assert!(tree.modal(built.root));
    assert_eq!(tree.layer(built.root), Some(UiLayer::GamePopup));
    assert_eq!(tree.parent(built.card), Some(built.root));
    let card = tree.children(built.card);
    assert_eq!(card.len(), 5);
    assert_eq!(tree.plain_text(card[0]), "Paused");
    assert_eq!(tree.text_style(card[0]), Some("heading"));
    assert_eq!(tree.plain_text(card[1]), "one");
    assert_eq!(tree.kind(card[2]), Some(WidgetKind::Button));
    assert_eq!(tree.plain_text(card[2]), "Go");
    let row = tree.children(card[3]);
    assert_eq!(
        (tree.plain_text(row[0]), tree.plain_text(row[1])),
        ("a".to_owned(), "b".to_owned())
    );
    assert_eq!(
        (tree.text_style(row[0]), tree.text_style(row[1])),
        (Some("note"), Some("small"))
    );
    let toggle = keyed(&world, built.root, "t");
    assert_eq!(tree.kind(toggle), Some(WidgetKind::Toggle));
    assert_eq!(
        tree.parent(toggle),
        Some(card[4]),
        "a row kind's node is its control, in its row"
    );
    assert_eq!(
        tree.children(built.root),
        [built.card, keyed(&world, built.root, "foot")],
        "over goes under the root, after the card"
    );

    let bare = r#"{"version": 1, "root": {"kind": "root", "layer": "game",
                   "children": [{"kind": "label", "text": "hud"}]}}"#;
    let mut world = self::world(&[("hud", bare)]);
    let built = build(&mut world, "hud").expect("built");
    let tree = self::tree(&world);
    assert_eq!(built.card, built.root, "a bare root holds its children");
    assert_eq!(tree.layer(built.root), Some(UiLayer::Game));
    assert!(!tree.modal(built.root));
    assert_eq!(tree.plain_text(tree.children(built.root)[0]), "hud");
}

#[test]
fn keys_styles_layouts_and_overrides_apply() {
    let json = r##"{"version": 1, "root": {"kind": "screen", "width": "menu_width",
          "card": {"layout": {"max_width": "none", "align_items": "center", "gap": 7},
                   "overrides": {"background": "#00000000"}},
          "children": [
            {"kind": "button", "key": "save", "text": "Save", "style": "note", "mono": true, "danger": true,
             "layout": {"width": "50%", "min_width": "control_width", "padding": {"x": 3, "top": "spacing.lg"},
                        "align_self": "end"},
             "overrides": {"background": "#ff0000", "border_width": 2, "text": {"letter_spacing": 0.25}}},
            {"kind": "column", "key": "foot",
             "layout": {"anchor": {"corner": "bottom_start", "offset": ["spacing.lg", 4]}, "direction": "row",
                        "justify_content": "space_between", "margin": 5}}
          ]}}"##;
    let mut world = world(&[("menu", json)]);
    let built = build(&mut world, "menu").expect("built");
    let tree = tree(&world);
    let theme = tree.theme();
    let spacing = theme.tokens.spacing;
    let card = tree.layout_style(built.card).unwrap();
    assert_eq!(
        (card.max_width, card.align_items, card.gap),
        (None, Align::Center, 7.0)
    );
    assert_eq!(tree.overrides(built.card).unwrap().background, Some([0; 4]));
    let save = keyed(&world, built.root, "save");
    assert_eq!(tree.key_name(save), Some("save"));
    assert_eq!(tree.text_style(save), Some("note"));
    let own = tree.overrides(save).unwrap();
    assert_eq!(own.background, Some([255, 0, 0, 255]));
    assert_eq!(own.border_width, Some(2.0));
    assert_eq!(own.text.letter_spacing, Some(0.25));
    assert_eq!(
        own.text.family.as_deref(),
        Some(theme.tokens.fonts.mono.as_str())
    );
    assert_eq!(own.text.color, Some(theme.tokens.colors.danger));
    let style = tree.layout_style(save).unwrap();
    assert_eq!(style.width, Sizing::Percent(50.0));
    assert_eq!(style.min_width, Some(170.0), "a size name's default");
    assert_eq!(
        style.padding,
        Edges {
            top: spacing.lg,
            end: 3.0,
            bottom: 5.0,
            start: 3.0
        },
        "the sides named over the button's own"
    );
    assert_eq!(style.align_self, Some(Align::End));
    let foot = tree
        .layout_style(keyed(&world, built.root, "foot"))
        .unwrap();
    assert_eq!(
        foot.placement,
        Placement::Anchored {
            anchor: Anchor::BottomStart,
            offset: Vec2::new(spacing.lg, 4.0)
        }
    );
    assert_eq!(foot.direction, Direction::Row);
    assert_eq!(foot.justify_content, Justify::SpaceBetween);
    assert_eq!(foot.margin, Edges::all(5.0));
}

#[test]
fn each_binding_writes_its_node() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "label", "key": "label", "bind": {"text": "text", "visible": "shown", "enabled": "enabled"}},
               {"kind": "button", "key": "button", "bind": {"text": "text"}},
               {"kind": "choice_row", "key": "choice", "caption": "Mode", "bind": {"text": "text"}},
               {"kind": "toggle_row", "key": "toggle", "caption": "On", "bind": {"value": "on"}},
               {"kind": "slider_row", "key": "slider", "caption": "Level",
                "range": {"min": 0, "max": 1, "step": 0.25}, "readout": "readout", "bind": {"value": "number"}},
               {"kind": "meter", "key": "meter", "width": 100, "height": 8, "color": "danger", "bind": {"fill": "fill"}}"#,
        ),
    )]);
    *world.resource_mut::<Values>() = Values {
        text: "hello".into(),
        on: true,
        number: 0.75,
        fill: 0.5,
        shown: false,
        enabled: false,
        ..Values::default()
    };
    let built = build(&mut world, "menu").expect("built");
    let tree = tree(&world);
    let at = |key| keyed(&world, built.root, key);
    assert_eq!(tree.plain_text(at("label")), "hello");
    assert_eq!(tree.visibility(at("label")), Some(Visibility::Collapsed));
    assert!(!tree.enabled(at("label")));
    assert_eq!(tree.plain_text(at("button")), "hello");
    assert_eq!(tree.plain_text(at("choice")), "hello");
    assert_eq!(tree.toggled(at("toggle")), Some(true));
    assert_eq!(tree.slider_value(at("slider")), Some(0.75));
    let row = tree.parent(at("slider")).unwrap();
    assert_eq!(tree.plain_text(tree.children(row)[2]), "75%", "the readout");
    let fill = tree.children(at("meter"))[0];
    assert_eq!(
        tree.layout_style(fill).unwrap().width,
        Sizing::Percent(50.0)
    );
    assert_eq!(
        tree.overrides(fill).unwrap().background,
        Some(tree.theme().tokens.colors.danger)
    );
}

#[test]
fn an_equal_refresh_marks_nothing() {
    let (mut world, built) = built(
        r#"{"kind": "label", "bind": {"text": "text", "visible": "shown", "enabled": "enabled"}},
           {"kind": "toggle_row", "caption": "On", "bind": {"value": "on"}},
           {"kind": "slider_row", "caption": "Level", "range": {"min": 0, "max": 1, "step": 0.25},
            "readout": "readout", "bind": {"value": "number"}},
           {"kind": "meter", "width": 100, "height": 8, "bind": {"fill": "fill"}},
           {"kind": "tab_rail", "tabs": [{"key": "a", "caption": "A"}, {"key": "b", "caption": "B"}],
            "bind": {"value": "tab"}},
           {"kind": "repeat", "key": "slots", "rows": "rows", "row": {"kind": "label", "field": "name"}}"#,
    );
    world.resource_mut::<Values>().rows = vec![UiRow::new("a").with("name", "Alpha")];
    refresh(&mut world, built.root);
    layout(&mut world);
    for _ in 0..3 {
        refresh(&mut world, built.root);
        assert!(!tree(&world).is_paint_dirty());
        assert_eq!(layout(&mut world).roots_laid_out, 0);
    }
}

#[test]
fn a_changed_binding_marks_only_its_node() {
    let (mut world, built) = built(
        r#"{"kind": "label", "key": "bound", "bind": {"text": "text"}},
           {"kind": "label", "key": "plain", "text": "still"},
           {"kind": "toggle_row", "key": "toggle", "caption": "On", "bind": {"value": "on"}}"#,
    );
    layout(&mut world);
    world.resource_mut::<Values>().text = "changed".into();
    refresh(&mut world, built.root);
    let tree = tree(&world);
    let at = |key| keyed(&world, built.root, key);
    assert!(tree.widget_dirty(at("bound")).unwrap().text);
    for other in ["plain", "toggle"] {
        let dirty = tree.widget_dirty(at(other)).unwrap();
        assert!(!dirty.text && !dirty.style, "{other}: {dirty:?}");
    }
    assert_eq!(tree.plain_text(at("bound")), "changed");
    assert_eq!(layout(&mut world).roots_laid_out, 1);
}

#[test]
fn a_repeat_rebuilds_only_when_its_rows_change() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "repeat", "key": "slots", "rows": "rows", "row": {"kind": "button", "field": "name"}}"#,
        ),
    )]);
    world.resource_mut::<Values>().rows = vec![
        UiRow::new("a").with("name", "Alpha"),
        UiRow::new("b").with("name", "Beta"),
    ];
    let built = build(&mut world, "menu").expect("built");
    let container = keyed(&world, built.root, "slots");
    let first = tree(&world).children(container).to_vec();
    let texts = |world: &World| -> Vec<String> {
        let tree = self::tree(world);
        tree.children(container)
            .iter()
            .map(|row| tree.plain_text(*row))
            .collect()
    };
    assert_eq!(texts(&world), ["Alpha", "Beta"]);
    layout(&mut world);
    refresh(&mut world, built.root);
    assert_eq!(
        tree(&world).children(container),
        first,
        "equal rows keep their nodes"
    );
    assert!(!tree(&world).is_paint_dirty());

    world.resource_mut::<Values>().rows[1] = UiRow::new("b").with("name", "Bravo");
    refresh(&mut world, built.root);
    assert_eq!(texts(&world), ["Alpha", "Bravo"]);
    assert_eq!(
        tree(&world).children(container),
        first,
        "a changed field goes into the node it has"
    );
    // A row that moves, comes or goes builds them all anew.
    for keys in [&["b", "a"][..], &["b", "a", "c"], &["a", "c"]] {
        let before = tree(&world).children(container).to_vec();
        let rows = keys.iter().map(|key| UiRow::new(*key).with("name", *key));
        world.resource_mut::<Values>().rows = rows.collect();
        refresh(&mut world, built.root);
        assert_eq!(texts(&world), keys);
        assert!(
            before.iter().all(|row| !tree(&world).contains(*row)),
            "{keys:?}"
        );
    }
}

/// Rows of a button and a slider that take their state by field.
const STATE_ROWS: &str = r#"{"kind": "repeat", "key": "slots", "rows": "rows", "row": {"kind": "row", "children": [
    {"kind": "button", "key": "go", "field": "name",
     "enabled_field": "on", "visible_field": "seen", "name_field": "said"},
    {"kind": "slider_row", "key": "level", "caption": "Level", "range": {"min": 0, "max": 1, "step": 0.25},
     "enabled_field": "on", "visible_field": "seen", "name_field": "said"}]}}"#;

/// A row of [`STATE_ROWS`], enabled and shown.
fn state_row(key: &str, name: &str) -> UiRow {
    UiRow::new(key)
        .with("name", name)
        .with("said", format!("Slot {key}"))
        .flag("on", true)
        .flag("seen", true)
}

/// A routed screen of [`STATE_ROWS`] holding `rows`.
fn state_rows(rows: Vec<UiRow>) -> (World, BuiltScreen) {
    let mut world = world(&[("menu", &screen(STATE_ROWS))]);
    world.resource_mut::<Values>().rows = rows;
    let built = build(&mut world, "menu").expect("built");
    route(&mut world);
    (world, built)
}

/// What the last routing sent.
fn events(world: &World) -> Vec<UiEvent> {
    let queue = world.resource::<EventQueue<UiEvent>>();
    queue.iter_current().copied().collect()
}

#[test]
fn a_changed_field_keeps_the_nodes_the_focus_and_what_the_router_holds() {
    let (mut world, built) = state_rows(vec![state_row("a", "Alpha"), state_row("b", "Beta")]);
    let [slots, go, level] =
        ["slots", "slots/b/go", "slots/b/level"].map(|key| keyed(&world, built.root, key));
    let rows = tree(&world).children(slots).to_vec();
    let rename = |world: &mut World, name: &str| {
        world.resource_mut::<Values>().rows[1] = state_row("b", name);
        refresh(world, built.root);
        assert_eq!(tree(world).plain_text(go), name);
        assert_eq!(tree(world).children(slots), rows);
        assert_eq!(tree(world).focused(), Some(go));
    };
    // A capture waits through its countdown and takes the key.
    assert!(world.resource_mut::<UiTree>().focus(go));
    world.resource_mut::<UiRouter>().capture_next_input(go);
    for name in ["Press a key 5", "Press a key 4"] {
        frame(&mut world, |_| {});
        rename(&mut world, name);
        assert_eq!(world.resource::<UiRouter>().capturing(), Some(go));
    }
    frame(&mut world, |input| input.key_down(KeyCode::KeyK));
    let caught =
        |event: &UiEvent| matches!(event, UiEvent::InputCaptured { widget, .. } if *widget == go);
    assert!(events(&world).iter().any(caught));

    // A slider's drag goes on under it.
    let track = tree(&world).rect(level).expect("laid out");
    let y = f32::midpoint(track.min.y, track.max.y);
    frame(&mut world, |input| {
        input.update_cursor_position(track.min.x + 1.0, y);
        input.mouse_down(MouseButton::Left);
    });
    world.resource_mut::<UiTree>().focus(go);
    rename(&mut world, "Beta");
    frame(&mut world, |input| {
        input.update_cursor_position(track.max.x - 1.0, y);
    });
    assert_eq!(world.resource::<UiRouter>().captured(), Some(level));
    assert_eq!(tree(&world).slider_value(level), Some(1.0));
}

#[test]
fn rebuilt_rows_take_the_focus_back_by_key_in_view() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "scroll", "key": "list", "layout": {"height": 90}, "children": [
                 {"kind": "repeat", "key": "slots", "rows": "rows",
                  "row": {"kind": "button", "field": "name", "layout": {"height": 30}}}]}"#,
        ),
    )]);
    let rows = |keys: std::ops::Range<usize>| -> Vec<UiRow> {
        keys.map(|key| UiRow::new(key.to_string()).with("name", "a row"))
            .collect()
    };
    world.resource_mut::<Values>().rows = rows(0..8);
    let other = world
        .resource_mut::<UiTree>()
        .add_root(UiLayer::Game, LayoutStyle::default());
    let elsewhere = world.resource_mut::<UiTree>().button(other, "elsewhere");
    assert!(world.resource_mut::<UiTree>().focus(elsewhere));
    let built = build(&mut world, "menu").expect("built");
    route(&mut world);
    let (list, old) = (
        keyed(&world, built.root, "list"),
        keyed(&world, built.root, "slots/7"),
    );
    assert!(world.resource_mut::<UiTree>().focus(old));
    layout(&mut world);

    // Eight rows come over it.
    world.resource_mut::<Values>().rows = [rows(8..16), rows(0..8)].concat();
    refresh(&mut world, built.root);
    let new = keyed(&world, built.root, "slots/7");
    assert_ne!(new, old);
    assert_eq!(tree(&world).focused(), Some(new));
    layout(&mut world);
    let (view, own) = (
        tree(&world).rect(list).unwrap(),
        tree(&world).visual_rect(new).unwrap(),
    );
    assert!(
        own.min.y >= view.min.y && own.max.y <= view.max.y,
        "{own:?} in {view:?}"
    );

    // A row gone with its key leaves focus to the router: a modal's first.
    world.resource_mut::<Values>().rows = rows(0..3);
    refresh(&mut world, built.root);
    assert_eq!(tree(&world).focused(), None);
    frame(&mut world, |_| {});
    assert_eq!(
        tree(&world).focused(),
        Some(keyed(&world, built.root, "slots/0"))
    );
}

#[test]
fn rebuilt_rows_leave_the_way_back_out_of_their_screen() {
    let mut world = world(&[("menu", &screen(STATE_ROWS))]);
    world.resource_mut::<Values>().rows = vec![state_row("a", "Alpha")];
    let other = world
        .resource_mut::<UiTree>()
        .add_root(UiLayer::Game, LayoutStyle::default());
    let elsewhere = world.resource_mut::<UiTree>().button(other, "elsewhere");
    assert!(world.resource_mut::<UiTree>().focus(elsewhere));
    let built = build(&mut world, "menu").expect("built");
    let go = keyed(&world, built.root, "slots/a/go");
    assert!(world.resource_mut::<UiTree>().focus(go));
    world.resource_mut::<Values>().rows = vec![state_row("b", "Beta"), state_row("a", "Alpha")];
    refresh(&mut world, built.root);
    assert_eq!(
        tree(&world).focused(),
        Some(keyed(&world, built.root, "slots/a/go"))
    );
    world.resource_mut::<UiTree>().remove(built.root);
    assert_eq!(tree(&world).focused(), Some(elsewhere));
}

#[test]
fn a_rows_fields_write_at_build_and_in_place() {
    let (mut world, built) = state_rows(vec![
        state_row("a", "Alpha").flag("on", false),
        UiRow::new("b").with("name", "Beta"),
    ]);
    let nodes = ["slots/a/go", "slots/a/level", "slots/b/go", "slots/b/level"]
        .map(|key| keyed(&world, built.root, key));
    let check = |world: &World, expected: [(bool, bool, &str); 4]| {
        for (id, expected) in nodes.into_iter().zip(expected) {
            let tree = tree(world);
            // A setting's control goes with the row that holds its caption.
            let row = tree.children(id).is_empty().then(|| tree.parent(id));
            let shown = tree.visibility(row.flatten().unwrap_or(id));
            let shown = shown == Some(Visibility::Visible);
            assert_eq!(
                (tree.enabled(id), shown, tree.accessible_name(id).unwrap()),
                expected
            );
        }
    };
    // A row without a flag stands enabled and shown, named by its text or,
    // for a setting, its caption.
    check(
        &world,
        [
            (false, true, "Slot a"),
            (false, true, "Slot a"),
            (true, true, "Beta"),
            (true, true, "Level"),
        ],
    );
    world.resource_mut::<Values>().rows = vec![
        UiRow::new("a").flag("seen", false).with("said", ""),
        state_row("b", "Beta").flag("on", false).flag("seen", false),
    ];
    refresh(&mut world, built.root);
    check(
        &world,
        [
            (true, false, ""),
            (true, false, "Level"),
            (false, false, "Slot b"),
            (false, false, "Slot b"),
        ],
    );
    assert_eq!(
        tree(&world).visibility(nodes[0]),
        Some(Visibility::Collapsed)
    );
    assert_eq!(tree(&world).plain_text(nodes[0]), "", "a field gone");
    assert!(warned(&world).contains("field menu name"), "warned once");
    // Only what changed is written: a game's own word on another stands.
    world.resource_mut::<UiTree>().set_enabled(nodes[2], true);
    world.resource_mut::<Values>().rows[1] = state_row("b", "Beta").flag("on", false);
    refresh(&mut world, built.root);
    assert!(tree(&world).enabled(nodes[2]));
    assert_eq!(tree(&world).visibility(nodes[2]), Some(Visibility::Visible));
}

#[test]
fn a_button_is_named_by_the_text_its_field_or_binding_writes() {
    let (mut world, built) = built(
        r#"{"kind": "button", "key": "bound", "bind": {"text": "text"}},
           {"kind": "button", "key": "own", "text": "Back"},
           {"kind": "repeat", "key": "slots", "rows": "rows", "row": {"kind": "button", "field": "name"}}"#,
    );
    let check = |world: &World, named: [(&str, &str); 3]| {
        for (key, name) in named {
            let id = keyed(world, built.root, key);
            assert_eq!(tree(world).accessible_name(id), Some(name), "{key}");
        }
    };
    world.resource_mut::<Values>().text = "Save".into();
    world.resource_mut::<Values>().rows = vec![UiRow::new("a").with("name", "Alpha")];
    refresh(&mut world, built.root);
    check(
        &world,
        [("bound", "Save"), ("own", "Back"), ("slots/a", "Alpha")],
    );
    world.resource_mut::<Values>().text = "Saved".into();
    world.resource_mut::<Values>().rows = vec![UiRow::new("a").with("name", "Beta")];
    refresh(&mut world, built.root);
    check(
        &world,
        [("bound", "Saved"), ("own", "Back"), ("slots/a", "Beta")],
    );
}

#[test]
fn a_setting_rows_caption_goes_with_its_control() {
    let (mut world, built) = built(
        r#"{"kind": "slider_row", "key": "level", "caption": "Level", "range": {"min": 0, "max": 1, "step": 0.25},
            "bind": {"visible": "shown"}},
           {"kind": "repeat", "key": "slots", "rows": "rows", "row": {"kind": "group", "children": [
             {"kind": "toggle_row", "key": "sync", "caption": "Sync", "visible_field": "seen"}]}}"#,
    );
    let [level, sync] = [false, true].map(|seen| {
        world.resource_mut::<Values>().shown = seen;
        world.resource_mut::<Values>().rows = vec![UiRow::new("a").flag("seen", seen)];
        refresh(&mut world, built.root);
        ["level", "slots/a/sync"].map(|key| {
            let row = tree(&world).parent(keyed(&world, built.root, key)).unwrap();
            assert_eq!(
                tree(&world).children(row).len(),
                2 + usize::from(key == "level")
            );
            tree(&world).visibility(row)
        })
    });
    assert_eq!(level, [Some(Visibility::Collapsed); 2]);
    assert_eq!(sync, [Some(Visibility::Visible); 2]);
}

#[test]
fn a_changed_row_ends_the_drag_of_what_it_showed_and_no_other() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "repeat", "key": "slots", "rows": "rows",
                "row": {"kind": "button", "field": "name", "drag": true, "drop": true}}"#,
        ),
    )]);
    let row = |key: &str, name: &str| UiRow::new(key).with("name", name);
    world.resource_mut::<Values>().rows = vec![row("a", "sword"), row("b", "")];
    let built = build(&mut world, "menu").expect("built");
    route(&mut world);
    let source = keyed(&world, built.root, "slots/a");
    let rect = tree(&world).rect(source).expect("laid out");
    let from = rect.min + rect.size() * 0.5;
    frame(&mut world, |input| {
        input.update_cursor_position(from.x, from.y);
        input.mouse_down(MouseButton::Left);
    });
    frame(&mut world, |input| {
        input.update_cursor_position(from.x, from.y + 20.0);
    });
    let dragging = |world: &World| world.resource::<UiRouter>().dragging();
    assert_eq!(dragging(&world), Some(source));

    world.resource_mut::<Values>().rows[1] = row("b", "shield");
    refresh(&mut world, built.root);
    frame(&mut world, |_| {});
    assert_eq!(dragging(&world), Some(source), "another row's change");

    world.resource_mut::<Values>().rows[0] = row("a", "bread");
    refresh(&mut world, built.root);
    frame(&mut world, |input| input.mouse_up(MouseButton::Left));
    assert_eq!(dragging(&world), None);
    let ended = |event: &UiEvent| matches!(event, UiEvent::DragCancelled { widget, .. } if *widget == source);
    assert!(events(&world).iter().any(ended), "{:?}", events(&world));
}

#[test]
fn a_row_disabled_or_hidden_ends_what_the_router_holds_on_it() {
    for flag in ["on", "seen"] {
        let (mut world, built) = state_rows(vec![state_row("a", "Alpha"), state_row("b", "Beta")]);
        let [go, level] = ["slots/a/go", "slots/a/level"].map(|key| keyed(&world, built.root, key));
        let set = |world: &mut World, on: bool| {
            world.resource_mut::<Values>().rows[0] = state_row("a", "Alpha").flag(flag, on);
            refresh(world, built.root);
        };
        let acted = |world: &World| {
            events(world).iter().any(|event| {
                matches!(event, UiEvent::Activated { widget, .. } | UiEvent::InputCaptured { widget, .. }
                    if [go, level].contains(widget))
            })
        };
        // A capture.
        assert!(world.resource_mut::<UiTree>().focus(go));
        world.resource_mut::<UiRouter>().capture_next_input(go);
        frame(&mut world, |_| {});
        set(&mut world, false);
        assert_eq!(tree(&world).focused(), None, "{flag}: its focus goes");
        frame(&mut world, |input| input.key_down(KeyCode::KeyK));
        assert!(events(&world).contains(&UiEvent::CaptureCancelled { widget: go }));
        assert!(!acted(&world), "{flag}: the capture");

        // A press on the button, and the slider's drag.
        for held in [go, level] {
            set(&mut world, true);
            frame(&mut world, |input| input.key_up(KeyCode::KeyK));
            let rect = tree(&world).rect(held).expect("laid out");
            let at = (rect.min.x + 1.0, f32::midpoint(rect.min.y, rect.max.y));
            frame(&mut world, |input| {
                input.update_cursor_position(at.0, at.1);
                input.mouse_down(MouseButton::Left);
            });
            assert_eq!(world.resource::<UiRouter>().captured(), Some(held));
            set(&mut world, false);
            frame(&mut world, |input| {
                input.update_cursor_position(rect.max.x - 1.0, at.1);
                input.mouse_up(MouseButton::Left);
            });
            assert!(events(&world).contains(&UiEvent::PressCancelled { widget: held }));
            assert_eq!(world.resource::<UiRouter>().captured(), None);
            assert!(!acted(&world), "{flag}: the press");
        }
        assert_eq!(
            tree(&world).slider_value(level),
            Some(0.0),
            "{flag}: the drag is over"
        );
    }
}

#[test]
fn an_image_whose_name_goes_empty_is_shown_by_no_binding() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "image", "key": "face", "bind": {"image": "text", "visible": "shown"},
                "layout": {"width": 20, "height": 20}},
               {"kind": "repeat", "key": "cells", "rows": "rows",
                "row": {"kind": "image", "field": "icon", "bind": {"visible": "shown"},
                        "layout": {"width": 20, "height": 20}}}"#,
        ),
    )]);
    with_sprites(&mut world);
    UiBindings::of(&mut world).image("text", text);
    let write = |world: &mut World, name: &str| {
        let values = world.resource_mut::<Values>();
        values.shown = true;
        values.text = name.to_owned();
        values.rows = vec![UiRow::new("a").with("icon", name)];
    };
    write(&mut world, "gem");
    let built = build(&mut world, "menu").expect("built");
    let ids = ["face", "cells/a"].map(|key| keyed(&world, built.root, key));
    for (name, expected) in [("gem", true), ("", false), ("heart", true)] {
        write(&mut world, name);
        refresh(&mut world, built.root);
        let shown = ids.map(|id| tree(&world).visibility(id) == Some(Visibility::Visible));
        assert_eq!(shown, [expected; 2], "'{name}'");
    }
}

#[test]
fn cells_lie_in_one_grid_under_a_head_built_once() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "repeat", "key": "keys", "rows": "rows", "cells": true,
                "layout": {"columns": ["auto", "auto", "1fr"], "gap": 4},
                "children": [{"kind": "label", "key": "head", "text": "Action"},
                             {"kind": "small", "text": "Keyboard"}, {"kind": "small", "text": "Pad"}],
                "row": {"kind": "group", "children": [
                  {"kind": "label", "field": "name"},
                  {"kind": "button", "key": "first", "field": "bound", "visible_field": "seen", "on": {"action": "bind"}},
                  {"kind": "image", "key": "pad", "field": "icon"}]}}"#,
        ),
    )]);
    with_sprites(&mut world);
    let row = |key: &str, name: &str, icon: &str| {
        UiRow::new(key)
            .with("name", name)
            .with("bound", "Space")
            .with("icon", icon)
    };
    world.resource_mut::<Values>().rows = vec![
        row("jump", "Jump", "gem"),
        row("attack", "A long attack", "").flag("seen", false),
    ];
    let built = build(&mut world, "menu").expect("built");
    let keys = keyed(&world, built.root, "keys");
    let cells = tree(&world).children(keys).to_vec();
    assert_eq!(cells.len(), 9, "a head, two rows of three and no row node");
    assert_eq!(node(&world, built.root, "keys/jump"), None);
    assert_eq!(keyed(&world, built.root, "head"), cells[0]);
    let first = keyed(&world, built.root, "keys/attack/first");
    assert_eq!(first, cells[7]);
    assert_eq!(
        action(&world, built.root, cells[4]),
        Some(KeyedAction {
            action: ScreenAction::Named("bind".into()),
            key: Some("first".into()),
            row: Some("jump".into()),
            on_commit: false,
            value_bound: false,
        })
    );

    // Each column starts at one x and each line at one y, a cell that is
    // not shown keeping its place.
    layout(&mut world);
    let at = |world: &World, line: usize, column: usize| {
        let rect = tree(world).rect(cells[line * 3 + column]);
        rect.expect("laid out").min
    };
    for line in 0..3 {
        for column in 0..3 {
            let own = at(&world, line, column);
            assert_eq!(own.x, at(&world, 0, column).x, "{line}, {column}");
            assert_eq!(own.y, at(&world, line, 0).y, "{line}, {column}");
        }
    }
    for hidden in [cells[7], cells[8]] {
        assert_eq!(tree(&world).visibility(hidden), Some(Visibility::Hidden));
    }
    let shows = |world: &World, id| tree(world).visibility(id) == Some(Visibility::Visible);
    world.resource_mut::<Values>().rows[1] = row("attack", "A long attack", "heart");
    refresh(&mut world, built.root);
    assert_eq!(tree(&world).children(keys), cells, "written in place");
    assert!(shows(&world, cells[7]) && shows(&world, cells[8]));

    // A row more builds the rows again, and not the head.
    let more = row("dash", "Dash", "gem");
    world.resource_mut::<Values>().rows.push(more);
    refresh(&mut world, built.root);
    let now = tree(&world).children(keys);
    assert_eq!(now.len(), 12);
    assert_eq!(now[..3], cells[..3]);
    assert!(cells[3..].iter().all(|cell| !tree(&world).contains(*cell)));
}

#[test]
fn rows_with_a_mount_are_built_again_for_a_changed_field() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "repeat", "key": "slots", "rows": "rows", "row": {"kind": "row", "children": [
                 {"kind": "label", "field": "name"}, {"kind": "mount", "key": "cards", "mount": "cards"}]}}"#,
        ),
    )]);
    world.resource_mut::<Values>().rows = vec![UiRow::new("a").with("name", "Alpha")];
    let built = build(&mut world, "menu").expect("built");
    let first = world.resource::<Mounted>().0.clone();
    assert_eq!(first, [keyed(&world, built.root, "slots/a/cards")]);
    refresh(&mut world, built.root);
    assert_eq!(world.resource::<Mounted>().0, first, "equal rows stand");
    world.resource_mut::<Values>().rows = vec![UiRow::new("a").with("name", "Alfa")];
    refresh(&mut world, built.root);
    let again = keyed(&world, built.root, "slots/a/cards");
    assert_eq!(world.resource::<Mounted>().0, [first[0], again]);
    assert_eq!(
        tree(&world).plain_text(tree(&world).children(again)[0]),
        "mounted"
    );
}

#[test]
fn a_mount_is_called_with_its_node() {
    let (mut world, built) = built(
        r#"{"kind": "mount", "key": "cards", "mount": "cards", "layout": {"direction": "row"}}"#,
    );
    let node = keyed(&world, built.root, "cards");
    assert_eq!(world.resource::<Mounted>().0, [node]);
    let tree = tree(&world);
    assert_eq!(tree.plain_text(tree.children(node)[0]), "mounted");
    assert_eq!(tree.layout_style(node).unwrap().direction, Direction::Row);
    refresh(&mut world, built.root);
    assert_eq!(
        world.resource::<Mounted>().0.len(),
        1,
        "a refresh calls no mount"
    );
}

#[test]
fn an_unknown_name_warns_and_is_skipped() {
    let (mut world, built) = built(
        r#"{"kind": "label", "key": "label", "bind": {"text": "nope", "visible": "shown"}},
           {"kind": "mount", "mount": "missing"},
           {"kind": "repeat", "key": "slots", "rows": "absent", "row": {"kind": "label", "field": "name"}}"#,
    );
    let tree = tree(&world);
    let label = keyed(&world, built.root, "label");
    assert_eq!(tree.plain_text(label), "", "built, its binding skipped");
    assert_eq!(tree.visibility(label), Some(Visibility::Visible));
    for once in [
        "text binding menu nope",
        "mount menu missing",
        "row provider menu absent",
    ] {
        assert!(
            warned(&world).contains(once),
            "{once}: {:?}",
            warned(&world)
        );
    }
    assert_eq!(world.resource::<Mounted>().0, []);
    assert_eq!(build(&mut world, "unknown"), None);
    assert!(warned(&world).contains("screen unknown"));
}

#[test]
fn a_token_colour_resolves_against_the_trees_theme() {
    let mut world = world(&[(
        "menu",
        &screen(
            r##"{"kind": "panel", "key": "panel",
                 "overrides": {"background": "accent", "border": "#102030", "text": {"color": "danger"}}},
                {"kind": "meter", "key": "meter", "width": 10, "height": 2, "color": "accent", "bind": {"fill": "fill"}}"##,
        ),
    )]);
    let mut theme = Theme::default();
    theme.tokens.colors.accent = [1, 2, 3, 255];
    theme.tokens.colors.danger = [4, 5, 6, 255];
    world.resource_mut::<UiTree>().set_theme(theme);
    let built = build(&mut world, "menu").expect("built");
    let tree = tree(&world);
    let own = tree.overrides(keyed(&world, built.root, "panel")).unwrap();
    assert_eq!(own.background, Some([1, 2, 3, 255]));
    assert_eq!(own.border, Some([0x10, 0x20, 0x30, 255]));
    assert_eq!(own.text.color, Some([4, 5, 6, 255]));
    let fill = tree.children(keyed(&world, built.root, "meter"))[0];
    assert_eq!(
        tree.overrides(fill).unwrap().background,
        Some([1, 2, 3, 255])
    );
}

/// One routed frame: raw input, the clock, the routing, the layout.
fn frame(world: &mut World, feed: impl FnOnce(&mut InputState)) {
    world.flush_events();
    let input = world.resource_mut::<InputState>();
    input.begin_frame();
    feed(input);
    world.resource_mut::<Time>().advance_frame(1.0 / 32.0);
    ui_route_system(world);
    layout(world);
}

/// What a routing reads, for [`frame`].
fn route(world: &mut World) {
    world.insert_resource(InputState::new());
    world.insert_resource(ActionMap::default_map());
    world.insert_resource(Time::new());
    world.insert_resource(ScaleFactor::default());
    world.insert_resource(UiRouter::default());
    world.insert_resource(RoutedInput::default());
    world.register_event::<UiEvent>();
    layout(world);
}

#[test]
fn a_scroll_node_clips_scrolls_by_each_input_and_follows_the_focus() {
    let rows: Vec<String> = (0..8)
        .map(|at| {
            format!(
                r#"{{"kind": "button", "key": "row{at}", "text": "{at}", "layout": {{"height": 30}}}}"#
            )
        })
        .collect();
    let (mut world, built) = built(&format!(
        r#"{{"kind": "scroll", "key": "list", "layout": {{"height": 100, "gap": 0}}, "children": [{}]}},
           {{"kind": "button", "key": "deed", "text": "Deed"}}"#,
        rows.join(", ")
    ));
    route(&mut world);
    let list = keyed(&world, built.root, "list");
    let rows: Vec<WidgetId> = (0..8)
        .map(|at| keyed(&world, built.root, &format!("row{at}")))
        .collect();
    let view = tree(&world).rect(list).expect("laid out");
    assert!(tree(&world).bare(list), "nothing of its own is painted");
    assert_eq!(tree(&world).scroll_max(list), Some(140.0), "240 in 100");

    // Clipped: the rows past its box paint in its clip and are not hit.
    let mut painted = PaintList::default();
    world.resource_mut::<UiTree>().paint(
        1.0,
        &UiDebug::default(),
        &AssetRegistry::new(),
        &mut painted,
    );
    let hidden = tree(&world).rect(rows[7]).expect("laid out");
    let clips: Vec<ClipRect> = painted
        .commands
        .iter()
        .filter(|command| command.rect() == hidden)
        .map(|command| painted.clip_of(command))
        .collect();
    assert_eq!(clips, [to_physical(view, 1.0)]);
    let under = Vec2::new(view.min.x + 20.0, hidden.min.y + 5.0);
    assert_ne!(tree(&world).hit_test(under), Some(rows[7]));

    let offset = |world: &World| tree(world).scroll(list).expect("a scroll");
    let shows = |world: &World, id: WidgetId| {
        let own = tree(world).visual_rect(id).expect("laid out");
        own.min.y >= view.min.y && own.max.y <= view.max.y
    };
    frame(&mut world, |input| {
        input.update_cursor_position(view.min.x + 20.0, view.min.y + 50.0);
        input.add_scroll_line_delta(0.0, -1.0);
    });
    assert_eq!(offset(&world), 40.0, "the wheel");

    // A thumb of 100 · 100 / 240 leaves 58.3 of track for 140 of content.
    let (x, y) = (view.max.x - 2.0, view.min.y + 40.0);
    frame(&mut world, |input| {
        input.update_cursor_position(x, y);
        input.mouse_down(MouseButton::Left);
    });
    frame(&mut world, |input| {
        input.update_cursor_position(x, y + 25.0);
        input.mouse_up(MouseButton::Left);
    });
    assert!(
        (offset(&world) - 100.0).abs() < 0.01,
        "a drag: {}",
        offset(&world)
    );
    assert_eq!(
        tree(&world).focused(),
        Some(rows[0]),
        "the drag moved no focus"
    );

    // By the keys, then by the pad, down the list and out of it.
    let pad = GamepadId::new(0);
    for (at, &row) in rows.iter().enumerate().skip(1) {
        frame(&mut world, |input| {
            if at % 2 == 0 {
                input.key_down(KeyCode::ArrowDown);
            } else {
                input.gamepad_button_down(pad, GamepadButton::DPadDown);
            }
        });
        frame(&mut world, |input| {
            input.key_up(KeyCode::ArrowDown);
            input.gamepad_button_up(pad, GamepadButton::DPadDown);
        });
        assert_eq!(tree(&world).focused(), Some(row), "row {at}");
        assert!(shows(&world, row), "row {at} is in view");
    }
    assert_eq!(offset(&world), 140.0);
    frame(&mut world, |input| input.key_down(KeyCode::ArrowDown));
    assert_eq!(
        tree(&world).focused(),
        Some(keyed(&world, built.root, "deed"))
    );
}

#[test]
fn a_refresh_leaves_the_captured_control_alone() {
    let (mut world, built) = built(
        r#"{"kind": "slider_row", "key": "slider", "caption": "Level",
            "range": {"min": 0, "max": 1, "step": 0.25}, "bind": {"value": "number"}}"#,
    );
    route(&mut world);
    let slider = keyed(&world, built.root, "slider");
    let rect = tree(&world).rect(slider).expect("laid out");
    let left = MouseButton::Left;
    let y = f32::midpoint(rect.min.y, rect.max.y);
    frame(&mut world, |input| {
        input.update_cursor_position(rect.max.x - 1.0, y);
        input.mouse_down(left);
    });
    assert_eq!(tree(&world).slider_value(slider), Some(1.0), "the press");
    // The drag leaves the slider: its pressed look drops, the capture holds.
    frame(&mut world, |input| {
        input.update_cursor_position(rect.max.x + 200.0, y + 200.0);
    });
    assert_eq!(world.resource::<UiRouter>().captured(), Some(slider));
    assert_ne!(tree(&world).pressed(), Some(slider));
    for _ in 0..2 {
        refresh(&mut world, built.root);
        assert_eq!(
            tree(&world).slider_value(slider),
            Some(1.0),
            "the binding's 0 is not written over the drag"
        );
        frame(&mut world, |_| {});
    }
    frame(&mut world, |input| input.mouse_up(left));
    assert_eq!(world.resource::<UiRouter>().captured(), None);
    refresh(&mut world, built.root);
    assert_eq!(
        tree(&world).slider_value(slider),
        Some(0.0),
        "released, the binding writes again"
    );
}

#[test]
fn repeat_rows_and_their_controls_take_qualified_keys() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "repeat", "key": "slots", "rows": "rows",
                "row": {"kind": "button", "key": "ignored", "field": "name", "on": {"action": "open"},
                        "children": [{"kind": "button", "key": "delete", "text": "x", "on": {"action": "delete"}}]}}"#,
        ),
    )]);
    world.resource_mut::<Values>().rows = vec![
        UiRow::new("a").with("name", "Alpha"),
        UiRow::new("b").with("name", "Beta"),
    ];
    let built = build(&mut world, "menu").expect("built");
    for row in ["a", "b"] {
        let node = keyed(&world, built.root, &format!("slots/{row}"));
        let delete = keyed(&world, built.root, &format!("slots/{row}/delete"));
        assert_eq!(tree(&world).parent(delete), Some(node));
        assert_eq!(
            action(&world, built.root, node),
            Some(KeyedAction {
                action: ScreenAction::Named("open".into()),
                key: Some("slots".into()),
                row: Some(row.into()),
                on_commit: false,
                value_bound: false,
            }),
            "a row's node acts under the repeat's key"
        );
        assert_eq!(
            action(&world, built.root, delete),
            Some(KeyedAction {
                action: ScreenAction::Named("delete".into()),
                key: Some("delete".into()),
                row: Some(row.into()),
                on_commit: false,
                value_bound: false,
            })
        );
    }
    assert_eq!(node(&world, built.root, "delete"), None);
    assert_eq!(node(&world, built.root, "ignored"), None);
    let listed = actions(&world, built.root);
    assert_eq!(listed.len(), 4, "two rows, two controls each");
    assert!(listed.iter().all(|(_, action)| action.row.is_some()));
}

#[test]
fn a_repeated_or_slashed_row_key_warns_and_builds_unkeyed() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "repeat", "key": "slots", "rows": "rows",
                "row": {"kind": "button", "field": "name", "on": {"action": "open"}}}"#,
        ),
    )]);
    world.resource_mut::<Values>().rows = vec![
        UiRow::new("a").with("name", "one"),
        UiRow::new("a").with("name", "two"),
        UiRow::new("b/c").with("name", "three"),
    ];
    let built = build(&mut world, "menu").expect("built");
    let container = keyed(&world, built.root, "slots");
    let rows = tree(&world).children(container).to_vec();
    assert_eq!(rows.len(), 3, "every row builds");
    assert_eq!(tree(&world).key_name(rows[0]), Some("slots/a"));
    for unkeyed in &rows[1..] {
        assert_eq!(tree(&world).key(*unkeyed), None);
        assert_eq!(action(&world, built.root, *unkeyed), None, "and actionless");
    }
    assert!(action(&world, built.root, rows[0]).is_some());
    for once in ["row menu slots a", "row menu slots b/c"] {
        assert!(warned(&world).contains(once), "{once}");
    }
}

#[test]
fn a_tab_rails_value_selects_its_bar() {
    let (mut world, built) = built(
        r#"{"kind": "tab_rail", "key": "rail", "bind": {"value": "tab"},
            "tabs": [{"key": "display", "caption": "Display"}, {"key": "audio", "caption": "Audio"},
                     {"key": "video", "caption": "Video"}]}"#,
    );
    let tabs = ["display", "audio", "video"].map(|key| keyed(&world, built.root, key));
    let rail = keyed(&world, built.root, "rail");
    assert!(
        tabs.iter()
            .all(|tab| tree(&world).parent(*tab) == Some(rail))
    );
    let bars = |world: &World| {
        let tree = self::tree(world);
        tabs.map(|tab| tree.visibility(*tree.children(tab).last().unwrap()))
    };
    let (shown, hidden) = (Some(Visibility::Visible), Some(Visibility::Hidden));
    assert_eq!(bars(&world), [shown, hidden, hidden], "tab 0 at first");
    world.resource_mut::<Values>().tab = 2.0;
    refresh(&mut world, built.root);
    assert_eq!(bars(&world), [hidden, hidden, shown]);
    assert_eq!(tree(&world).plain_text(tabs[1]), "Audio");
}

#[test]
fn a_tab_rails_open_tab_wears_its_chosen_look() {
    let rail = |look: &str| {
        format!(
            r#"{{"kind": "tab_rail", "key": "rail", {look} "chosen": "open", "bind": {{"value": "tab"}},
                "tabs": [{{"key": "display", "caption": "Display"}}, {{"key": "audio", "caption": "Audio"}}]}}"#
        )
    };
    for (look, rest) in [(r#""look": "tab","#, Some("tab")), ("", None)] {
        let (mut world, built) = built(&rail(look));
        let tabs = ["display", "audio"].map(|key| keyed(&world, built.root, key));
        let worn = |world: &World| tabs.map(|tab| tree(world).look(tab).map(str::to_owned));
        let named = |looks: [Option<&str>; 2]| looks.map(|look| look.map(str::to_owned));
        assert_eq!(worn(&world), named([Some("open"), rest]));
        world.resource_mut::<Values>().tab = 1.0;
        refresh(&mut world, built.root);
        assert_eq!(worn(&world), named([rest, Some("open")]));
        for tab in tabs {
            let bar = *tree(&world).children(tab).last().unwrap();
            assert_eq!(
                tree(&world).visibility(bar),
                Some(Visibility::Collapsed),
                "its look tells it apart"
            );
        }
        layout(&mut world);
        refresh(&mut world, built.root);
        assert!(!tree(&world).is_paint_dirty(), "the same tab marks nothing");
    }
}

#[test]
fn a_tab_rails_text_style_is_each_tabs_under_what_the_rail_overrides() {
    let (mut world, built) = built(
        r#"{"kind": "tab_rail", "key": "rail", "style": "heading",
            "mono": true, "danger": true, "overrides": {"text": {"size": 9}},
            "tabs": [{"key": "display", "caption": "Display"}, {"key": "audio", "caption": "Audio"}]}"#,
    );
    let style = |key| tree(&world).text_style(keyed(&world, built.root, key));
    assert_eq!(["display", "audio"].map(style), [Some("heading"); 2]);
    assert_eq!(style("rail"), None, "a caption shrinks by its button's");
    layout(&mut world);
    let tree = tree(&world);
    let tokens = &tree.theme().tokens;
    for key in ["display", "audio"] {
        let caption = tree.children(keyed(&world, built.root, key))[0];
        let text = &tree.resolved_style(caption).expect("laid out").text;
        let heading = tree.theme().text_style("heading").expect("built in");
        assert_eq!(Some(text.line_height), heading.text.line_height);
        assert_eq!((text.size, text.color), (9.0, tokens.colors.danger));
        assert_eq!(text.family, tokens.fonts.mono);
    }
}

/// How far `id` lies from its place and how much of it shows.
fn came(world: &World, id: WidgetId) -> (Vec2, f32) {
    let tree = tree(world);
    (tree.translation(id).unwrap(), tree.opacity(id).unwrap())
}

const IN_PLACE: (Vec2, f32) = (Vec2::ZERO, 1.0);

/// Ticks the animations `secs` on the real clock.
fn tick(world: &mut World, secs: f32) {
    let tree = world.resource_mut::<UiTree>();
    tree.tick_animations(secs, 0.0, &mut Vec::new());
}

#[test]
fn an_enter_starts_at_its_offset_waits_its_delay_and_ends_in_place() {
    let (mut world, built) = built(
        r#"{"kind": "panel", "key": "slip", "enter": {"from": [-14, 2], "fade": true, "secs": 0.2, "delay": 0.1}},
           {"kind": "label", "key": "word", "text": "a", "enter": {"fade": true, "secs": 0.1}},
           {"kind": "slider_row", "key": "level", "caption": "Level", "range": {"min": 0, "max": 1, "step": 0.5},
            "enter": {"from": [0, 8], "secs": 0.1}},
           {"kind": "label", "key": "still", "text": "b"}"#,
    );
    assert!(has_enter(&world, built.root));
    let [slip, word, level, still] =
        ["slip", "word", "level", "still"].map(|key| keyed(&world, built.root, key));
    let start = (Vec2::new(-14.0, 2.0), 0.0);
    assert_eq!(came(&world, slip), start, "from its first frame");
    assert_eq!(
        came(&world, word),
        (Vec2::ZERO, 0.0),
        "in its place, unseen"
    );
    let row = tree(&world).parent(level).unwrap();
    assert_eq!(came(&world, row), (Vec2::new(0.0, 8.0), 1.0));
    assert_eq!(came(&world, level), IN_PLACE, "its caption comes with it");
    assert_eq!(came(&world, still), IN_PLACE);

    tick(&mut world, 0.09);
    assert_eq!(came(&world, slip), start, "it waits its delay");
    let shown = came(&world, word).1;
    assert!(shown > 0.95 && shown < 1.0, "eased out: {shown}");
    tick(&mut world, 0.11);
    let (at, shown) = came(&world, slip);
    assert!(at.x > -7.0 && at.x < 0.0 && at.y < 1.0, "{at}");
    assert!(shown > 0.5 && shown < 1.0, "{shown}");
    assert_eq!([word, row].map(|id| came(&world, id)), [IN_PLACE; 2]);
    tick(&mut world, 0.11);
    assert_eq!(came(&world, slip), IN_PLACE);
    assert!(!tree(&world).is_animating(slip));
}

/// Rows that come in one after another.
const COMING_ROWS: &str = r#"{"kind": "repeat", "key": "slots", "rows": "rows", "row": {"kind": "button",
    "field": "name", "enter": {"from": [-10, 0], "fade": true, "secs": 0.1, "delay": 0.05, "stagger": 0.02}}}"#;

fn coming(count: usize) -> Vec<UiRow> {
    let name = |at: usize| UiRow::new(at.to_string()).with("name", at.to_string());
    (0..count).map(name).collect()
}

#[test]
fn a_repeats_rows_come_in_one_after_another_up_to_the_tenth() {
    let mut world = world(&[("menu", &screen(COMING_ROWS))]);
    world.resource_mut::<Values>().rows = coming(12);
    let built = build(&mut world, "menu").expect("built");
    let slots = keyed(&world, built.root, "slots");
    let rows = tree(&world).children(slots).to_vec();
    let start = (Vec2::new(-10.0, 0.0), 0.0);
    assert!(rows.iter().all(|row| came(&world, *row) == start));
    // At 0.1 s the first three are past their waits, each behind the last.
    tick(&mut world, 0.1);
    let x: Vec<f32> = rows.iter().map(|row| came(&world, *row).0.x).collect();
    assert!(x[0] > x[1] && x[1] > x[2] && x[2] > -10.0, "{x:?}");
    assert!(x[3..].iter().all(|x| *x == -10.0), "{x:?}");
    // The tenth waits 0.23 s, and what follows it no longer.
    tick(&mut world, 0.15);
    let late = [9, 10, 11].map(|at| came(&world, rows[at]));
    assert!(late[0].0.x > -10.0 && late[0].1 < 1.0, "{late:?}");
    assert_eq!(late, [late[0]; 3]);
    tick(&mut world, 0.1);
    assert!(rows.iter().all(|row| came(&world, *row) == IN_PLACE));
}

#[test]
fn a_refresh_and_a_reload_start_no_opening() {
    let card = format!(
        r#"{COMING_ROWS}, {{"kind": "label", "key": "word", "text": "a", "enter": {{"fade": true, "secs": 0.1}}}}"#
    );
    let mut world = world(&[("menu", &screen(&card))]);
    world.resource_mut::<Values>().rows = coming(2);
    let built = build(&mut world, "menu").expect("built");
    let all = |world: &World| {
        let slots = keyed(world, built.root, "slots");
        let mut all = tree(world).children(slots).to_vec();
        all.push(keyed(world, built.root, "word"));
        all
    };
    let in_place = |world: &World| all(world).iter().all(|id| came(world, *id) == IN_PLACE);
    // A row changed under the opening stays in it.
    world.resource_mut::<Values>().rows[1] = UiRow::new("1").with("name", "one");
    refresh(&mut world, built.root);
    assert!(!in_place(&world));
    tick(&mut world, 1.0);
    assert!(in_place(&world));

    // Rows built anew are in place, and so is what a reload builds.
    world.resource_mut::<Values>().rows = coming(3);
    refresh(&mut world, built.root);
    assert_eq!(all(&world).len(), 4);
    assert!(in_place(&world));
    enter(&mut world, built.root);
    assert!(!in_place(&world), "played again");
    reload(&mut world, "menu");
    assert!(in_place(&world));
    assert!(has_enter(&world, built.root));

    replace(
        &mut world,
        "menu",
        &screen(r#"{"kind": "label", "text": "a"}"#),
    );
    reload(&mut world, "menu");
    assert!(!has_enter(&world, built.root), "the new file has none");
    let elsewhere = {
        let tree = world.resource_mut::<UiTree>();
        tree.add_root(UiLayer::Game, LayoutStyle::default())
    };
    assert!(!has_enter(&world, elsewhere), "no file's root");
    enter(&mut world, elsewhere);
}

#[test]
fn enter_plays_again_what_lies_under_a_node() {
    let (mut world, built) = built(
        r#"{"kind": "panel", "key": "glass", "children": [
             {"kind": "label", "key": "in", "text": "a", "enter": {"fade": true, "secs": 0.2}}]},
           {"kind": "button", "key": "out", "text": "b", "enter": {"from": [4, 0], "secs": 0.2}}"#,
    );
    let [glass, inside, out] = ["glass", "in", "out"].map(|key| keyed(&world, built.root, key));
    tick(&mut world, 1.0);
    enter(&mut world, glass);
    assert_eq!(came(&world, inside), (Vec2::ZERO, 0.0));
    assert_eq!(came(&world, out), IN_PLACE, "not under it");
    tick(&mut world, 1.0);
    enter(&mut world, out);
    assert_eq!(came(&world, inside), IN_PLACE);
    assert_eq!(came(&world, out), (Vec2::new(4.0, 0.0), 1.0), "itself");
}

#[test]
fn an_include_builds_what_it_took_in_under_a_group() {
    let rail = r#"{"version": 1, "root": {"kind": "root", "layer": "game_popup", "children": [
        {"kind": "button", "key": "tab", "text": "Body", "on": {"action": "turn"}},
        {"kind": "label", "key": "hour", "bind": {"text": "text"}}]}}"#;
    let page = screen(
        r#"{"kind": "include", "key": "strip", "screen": "rail", "layout": {"height": 60}},
           {"kind": "label", "key": "list", "text": "List"}"#,
    );
    let mut world = world(&[("rail", rail), ("page", &page)]);
    assert_eq!(world.resource_mut::<UiScreenRegistry>().link(), []);
    world.resource_mut::<Values>().text = "21:00".into();
    let built = build(&mut world, "page").expect("built");
    layout(&mut world);
    let [strip, tab, hour] = ["strip", "tab", "hour"].map(|key| keyed(&world, built.root, key));
    let view = tree(&world);
    assert_eq!(view.children(strip), [tab, hour]);
    assert_eq!(view.plain_text(hour), "21:00", "its bindings are read");
    assert_eq!(view.rect(strip).map(|rect| rect.height()), Some(60.0));
    assert!(warned(&world).is_empty());
}

/// Replaces `id`'s file in the world's registry, as a reload's load does.
fn replace(world: &mut World, id: &str, json: &str) {
    let file = ScreenFile::from_json(json).unwrap_or_else(|e| panic!("{json}: {e}"));
    world.resource_mut::<UiScreenRegistry>().insert(id, file);
}

#[test]
fn a_reload_keeps_the_root_and_focus_by_key() {
    let (mut world, built) = built(
        r#"{"kind": "button", "key": "a", "text": "A"}, {"kind": "button", "key": "b", "text": "B"}"#,
    );
    let b = keyed(&world, built.root, "b");
    assert!(world.resource_mut::<UiTree>().focus(b));
    replace(
        &mut world,
        "menu",
        &screen(
            r#"{"kind": "label", "text": "new"}, {"kind": "button", "key": "b", "text": "Bee"},
               {"kind": "button", "key": "a", "text": "A"}"#,
        ),
    );
    reload(&mut world, "menu");
    let view = tree(&world);
    assert!(
        view.contains(built.root) && view.contains(built.card),
        "kept"
    );
    assert!(!view.contains(b), "its nodes rebuilt");
    assert_eq!(view.children(built.card).len(), 3);
    let new_b = keyed(&world, built.root, "b");
    assert_eq!(view.focused(), Some(new_b), "focus on the old key");
    assert_eq!(view.plain_text(new_b), "Bee");

    // A key the new file drops: the root's first that can take focus.
    replace(
        &mut world,
        "menu",
        &screen(r#"{"kind": "label", "text": "x"}, {"kind": "button", "key": "c", "text": "C"}"#),
    );
    reload(&mut world, "menu");
    let c = keyed(&world, built.root, "c");
    assert_eq!(tree(&world).focused(), Some(c));

    // Focus under another root stays there.
    let other = world
        .resource_mut::<UiTree>()
        .add_root(UiLayer::Game, LayoutStyle::default());
    let elsewhere = world.resource_mut::<UiTree>().button(other, "elsewhere");
    assert!(world.resource_mut::<UiTree>().focus(elsewhere));
    reload(&mut world, "menu");
    assert_eq!(tree(&world).focused(), Some(elsewhere));
}

#[test]
fn a_reload_gives_the_kept_root_its_files_look_and_style() {
    let root = |more: &str| {
        format!(r#"{{"version": 1, "root": {{"kind": "root", "layer": "game", {more}}}}}"#)
    };
    let first = root(r#""look": "glass", "style": "note""#);
    let mut world = world(&[("hud", &first)]);
    UiBindings::of(&mut world).look("text", text);
    let built = build(&mut world, "hud").expect("built");
    let worn = |world: &World| {
        let tree = tree(world);
        let names = [tree.look(built.root), tree.text_style(built.root)];
        names.map(|name| name.unwrap_or("none").to_owned())
    };
    assert_eq!(worn(&world), ["glass", "note"]);
    world.resource_mut::<Values>().text = "alert".into();
    replace(&mut world, "hud", &root(r#""bind": {"look": "text"}"#));
    reload(&mut world, "hud");
    assert_eq!(worn(&world), ["alert", "none"], "what the file names alone");
    // An empty name restores the file's own, not what the binding wrote.
    reload(&mut world, "hud");
    world.resource_mut::<Values>().text = String::new();
    refresh(&mut world, built.root);
    assert_eq!(worn(&world), ["none", "none"]);
}

#[test]
fn a_reload_calls_mounts_again_and_raises_the_revision() {
    let (mut world, built) = built(
        r#"{"kind": "mount", "key": "cards", "mount": "cards"},
           {"kind": "label", "key": "label", "bind": {"text": "text"}}"#,
    );
    assert_eq!(revision(&world, built.root), Some(0));
    let first = world.resource::<Mounted>().0.clone();
    world.resource_mut::<Values>().text = "bound".into();
    replace(
        &mut world,
        "menu",
        &screen(
            r#"{"kind": "label", "text": "before"},
               {"kind": "mount", "key": "cards", "mount": "cards"},
               {"kind": "label", "key": "label", "bind": {"text": "text"}}"#,
        ),
    );
    reload(&mut world, "menu");
    assert_eq!(revision(&world, built.root), Some(1));
    let mounted = &world.resource::<Mounted>().0;
    assert_eq!(mounted.len(), 2, "called again");
    assert_eq!(mounted[1], keyed(&world, built.root, "cards"));
    assert_ne!(mounted[1], first[0]);
    assert_eq!(
        tree(&world).plain_text(keyed(&world, built.root, "label")),
        "bound",
        "the bindings refreshed"
    );
    reload(&mut world, "menu");
    assert_eq!(revision(&world, built.root), Some(2));
    assert_eq!(revision(&world, WidgetId::new(999, 0)), None);
}

#[test]
fn a_changed_layer_waits_for_the_next_build() {
    let popup = r#"{"version": 1, "root": {"kind": "root", "layer": "game_popup", "modal": true,
                    "children": [{"kind": "label", "key": "label", "text": "x"}]}}"#;
    let mut world = world(&[("menu", popup)]);
    let built = build(&mut world, "menu").expect("built");
    let label = keyed(&world, built.root, "label");
    replace(
        &mut world,
        "menu",
        r#"{"version": 1, "root": {"kind": "root", "layer": "game", "modal": true,
            "children": [{"kind": "label", "key": "label", "text": "y"}]}}"#,
    );
    reload(&mut world, "menu");
    assert_eq!(revision(&world, built.root), Some(0), "not rebuilt");
    assert!(tree(&world).contains(label));
    assert!(warned(&world).contains("shape menu"));
    let again = build(&mut world, "menu").expect("built");
    assert_eq!(tree(&world).layer(again.root), Some(UiLayer::Game));
    assert_eq!(
        tree(&world).plain_text(keyed(&world, again.root, "label")),
        "y"
    );
}

#[test]
fn a_repeat_with_columns_lays_its_rows_out_as_cells() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "repeat", "key": "slots", "rows": "rows", "layout": {"columns": ["auto", "1fr"], "gap": 4},
                "row": {"kind": "label", "field": "name"}}"#,
        ),
    )]);
    world.resource_mut::<Values>().rows = vec![
        UiRow::new("a").with("name", "Alpha"),
        UiRow::new("b").with("name", "B"),
        UiRow::new("c").with("name", "Gamma"),
    ];
    let built = build(&mut world, "menu").expect("built");
    let container = keyed(&world, built.root, "slots");
    assert!(
        tree(&world).grid(container).is_some(),
        "the repeat's container holds the grid"
    );
    layout(&mut world);
    let tree = tree(&world);
    let rects: Vec<_> = tree
        .children(container)
        .iter()
        .map(|row| tree.rect(*row).unwrap())
        .collect();
    let at = tree.rect(container).unwrap().min;
    let (alpha, b, gamma) = (rects[0], rects[1], rects[2]);
    assert_eq!(alpha.min, at, "the first row the first cell");
    assert_eq!(b.min.y, alpha.min.y, "the second beside it");
    assert_eq!(
        b.min.x,
        alpha.max.x + 4.0,
        "after the auto column and the gap"
    );
    assert_eq!(gamma.min.x, at.x, "the third starts the next row");
    assert_eq!(gamma.min.y, alpha.max.y + 4.0);
    assert_eq!(
        gamma.width(),
        alpha.width(),
        "one auto column, as wide as its widest"
    );
    assert_eq!(
        b.max.x,
        tree.rect(container).unwrap().max.x,
        "the 1fr column takes the rest"
    );
}

/// Gives `world` the 16×16 sprite `gem` and the 32×24 sprite `heart`.
fn with_sprites(world: &mut World) {
    let mut assets = AssetRegistry::new();
    for (name, width, height) in [("gem", 16, 16), ("heart", 32, 24)] {
        assets.register_sprite(
            name.to_owned(),
            crate::assets::FilterMode::Nearest,
            width,
            height,
            std::path::PathBuf::from(format!("{name}.png")),
            crate::assets::registry::TextureHandle(1),
            crate::assets::UvRect {
                min: [0.0, 0.0],
                max: [1.0, 1.0],
            },
            None,
            None,
            None,
        );
    }
    world.insert_resource(assets);
}

#[test]
fn an_image_binding_sets_its_sprite_and_collapses_when_unknown() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "image", "key": "face", "bind": {"image": "text"}},
               {"kind": "image", "key": "gem", "sprite": "gem", "layout": {"width": 40, "height": 40}},
               {"kind": "image", "key": "lost", "sprite": "nope"},
               {"kind": "repeat", "key": "cells", "rows": "rows",
                "row": {"kind": "image", "field": "icon"}},
               {"kind": "repeat", "key": "marks", "rows": "rows", "row": {"kind": "group", "children": [
                 {"kind": "image", "key": "gem", "sprite": "gem", "visible_field": "new"},
                 {"kind": "image", "key": "lost", "sprite": "nope", "visible_field": "new"}]}}"#,
        ),
    )]);
    with_sprites(&mut world);
    UiBindings::of(&mut world).image("text", text);
    let values = world.resource_mut::<Values>();
    values.text = "heart".to_owned();
    values.rows = vec![
        UiRow::new("a").with("icon", "gem"),
        UiRow::new("b").with("icon", ""),
    ];
    let built = build(&mut world, "menu").expect("built");
    let assets = world.resource::<AssetRegistry>();
    let (gem, heart) = (
        assets.sprite_id("gem").unwrap(),
        assets.sprite_id("heart").unwrap(),
    );
    let [face, lit, lost, cells] =
        ["face", "gem", "lost", "cells"].map(|key| keyed(&world, built.root, key));
    let shown = |world: &World, id| tree(world).visibility(id) == Some(Visibility::Visible);
    assert_eq!(tree(&world).image_sprite(face), Some(heart));
    assert!(shown(&world, face) && shown(&world, lit));
    layout(&mut world);
    let size = |world: &World, id| tree(world).rect(id).unwrap().size();
    assert_eq!(
        size(&world, face),
        Vec2::new(32.0, 24.0),
        "the sprite's own"
    );
    assert_eq!(size(&world, lit), Vec2::splat(40.0), "its layout's");
    assert_eq!(
        tree(&world).visibility(lost),
        Some(Visibility::Collapsed),
        "an unknown sprite collapses"
    );
    assert!(warned(&world).contains("sprite menu nope"), "warned once");
    let rows = tree(&world).children(cells).to_vec();
    assert_eq!(
        tree(&world).image_sprite(rows[0]),
        Some(gem),
        "a row's field"
    );
    assert_eq!(
        tree(&world).visibility(rows[1]),
        Some(Visibility::Collapsed),
        "an empty name collapses"
    );
    assert!(!warned(&world).iter().any(|once| once == "sprite menu "));
    // A row's flag shows an image that has its sprite, and no other.
    let marks = ["marks/a/gem", "marks/a/lost"].map(|key| keyed(&world, built.root, key));
    for (new, expected) in [
        (true, [true, false]),
        (false, [false, false]),
        (true, [true, false]),
    ] {
        world.resource_mut::<Values>().rows[0] =
            UiRow::new("a").with("icon", "gem").flag("new", new);
        refresh(&mut world, built.root);
        assert_eq!(marks.map(|id| shown(&world, id)), expected, "{new}");
    }

    // The binding writes on change: another sprite, an unknown one, back.
    world.resource_mut::<Values>().text = "gem".to_owned();
    refresh(&mut world, built.root);
    assert_eq!(tree(&world).image_sprite(face), Some(gem));
    world.resource_mut::<Values>().text = "ghost".to_owned();
    refresh(&mut world, built.root);
    assert_eq!(tree(&world).visibility(face), Some(Visibility::Collapsed));
    assert!(warned(&world).contains("sprite menu ghost"));
    world.resource_mut::<Values>().text = "heart".to_owned();
    refresh(&mut world, built.root);
    assert!(shown(&world, face));
    assert_eq!(tree(&world).image_sprite(face), Some(heart));
    layout(&mut world);
    world.resource_mut::<UiTree>().clear_paint_dirty();
    refresh(&mut world, built.root);
    assert_eq!(
        layout(&mut world),
        LayoutStats::default(),
        "an unchanged sprite marks nothing"
    );
}

#[test]
fn a_style_binding_or_row_field_names_the_text_style() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "small", "key": "name", "text": "Sword", "bind": {"style": "text"}},
               {"kind": "repeat", "key": "items", "rows": "rows",
                "row": {"kind": "label", "field": "name", "style_field": "rarity"}}"#,
        ),
    )]);
    UiBindings::of(&mut world).style("text", text);
    let values = world.resource_mut::<Values>();
    values.text = "heading".to_owned();
    values.rows = vec![
        UiRow::new("a").with("name", "Axe").with("rarity", "note"),
        UiRow::new("b").with("name", "Bow").with("rarity", ""),
    ];
    let built = build(&mut world, "menu").expect("built");
    let name = keyed(&world, built.root, "name");
    let items = keyed(&world, built.root, "items");
    assert_eq!(tree(&world).text_style(name), Some("heading"));
    let rows = tree(&world).children(items).to_vec();
    assert_eq!(tree(&world).text_style(rows[0]), Some("note"), "its field");
    assert_eq!(
        tree(&world).text_style(rows[1]),
        None,
        "an empty field: none"
    );

    // An empty name gives the node back its own style.
    world.resource_mut::<Values>().text = String::new();
    refresh(&mut world, built.root);
    assert_eq!(tree(&world).text_style(name), Some("small"));
    world.resource_mut::<Values>().text = "note".to_owned();
    refresh(&mut world, built.root);
    assert_eq!(tree(&world).text_style(name), Some("note"));
    layout(&mut world);
    refresh(&mut world, built.root);
    assert_eq!(
        layout(&mut world),
        LayoutStats::default(),
        "an unchanged style marks nothing"
    );
}

#[test]
fn a_look_binding_or_row_field_names_the_look() {
    let mut world = world(&[(
        "menu",
        &screen(
            r#"{"kind": "panel", "key": "glass", "look": "glass", "bind": {"look": "text"}},
               {"kind": "repeat", "key": "saves", "rows": "rows",
                "row": {"kind": "button", "field": "name", "look": "slip", "look_field": "worn"}}"#,
        ),
    )]);
    UiBindings::of(&mut world).look("text", text);
    let row = |key: &str, worn: &str| UiRow::new(key).with("name", key).with("worn", worn);
    world.resource_mut::<Values>().rows = vec![row("a", "slip_read"), row("b", "")];
    let built = build(&mut world, "menu").expect("built");
    let [glass, saves] = ["glass", "saves"].map(|key| keyed(&world, built.root, key));
    let rows = tree(&world).children(saves).to_vec();
    let worn = |world: &World| {
        let looks = [glass, rows[0], rows[1]].map(|id| tree(world).look(id));
        looks.map(|look| look.unwrap_or("none").to_owned())
    };
    assert_eq!(
        worn(&world),
        ["glass", "slip_read", "slip"],
        "an empty name leaves the node its own"
    );

    // In place: the nodes stay, and only what changed is written.
    let values = world.resource_mut::<Values>();
    values.text = "glass_failing".to_owned();
    values.rows = vec![UiRow::new("a").with("name", "a"), row("b", "slip_read")];
    refresh(&mut world, built.root);
    assert_eq!(worn(&world), ["glass_failing", "slip", "slip_read"]);
    assert_eq!(tree(&world).children(saves), rows, "the same nodes");
    layout(&mut world);
    refresh(&mut world, built.root);
    assert!(!tree(&world).is_paint_dirty(), "equal looks mark nothing");
    world.resource_mut::<Values>().text = String::new();
    refresh(&mut world, built.root);
    assert_eq!(worn(&world)[0], "glass");
}

#[test]
fn the_build_records_each_nodes_tooltip() {
    let json = screen(
        r#"{"kind": "button", "key": "use", "text": "Use", "tooltip": "Drink it"},
           {"kind": "label", "key": "gem", "text": "Gem", "tooltip": {"screen": "item_tooltip"}},
           {"kind": "label", "key": "plain", "text": "Plain"},
           {"kind": "repeat", "key": "slots", "rows": "rows",
            "row": {"kind": "button", "field": "name", "tooltip": "A slot"}}"#,
    );
    let mut world = world(&[("menu", &json)]);
    world.resource_mut::<Values>().rows = vec![
        UiRow::new("a").with("name", "A"),
        UiRow::new("b").with("name", "B"),
    ];
    let built = build(&mut world, "menu").expect("built");
    let [used, gem, plain, slots] =
        ["use", "gem", "plain", "slots"].map(|key| keyed(&world, built.root, key));
    let text = |line: &str| Some(Tooltip::Text(line.to_owned()));
    assert_eq!(tooltip(&world, used).cloned(), text("Drink it"));
    assert_eq!(
        tooltip(&world, gem).cloned(),
        Some(Tooltip::Screen("item_tooltip".to_owned()))
    );
    assert_eq!(tooltip(&world, plain), None);
    assert_eq!(tooltip(&world, built.root), None);
    let rows = tree(&world).children(slots).to_vec();
    for row in &rows {
        assert_eq!(tooltip(&world, *row).cloned(), text("A slot"));
    }

    // Rebuilt rows carry theirs; a reload records the file's new ones.
    world.resource_mut::<Values>().rows = vec![UiRow::new("c").with("name", "C")];
    refresh(&mut world, built.root);
    let row = tree(&world).children(slots)[0];
    assert_eq!(tooltip(&world, row).cloned(), text("A slot"));
    assert_eq!(tooltip(&world, rows[0]), None, "the old rows' are gone");
    replace(
        &mut world,
        "menu",
        &json.replace(r#""tooltip": "Drink it""#, r#""tooltip": "Sip it""#),
    );
    reload(&mut world, "menu");
    let used = keyed(&world, built.root, "use");
    assert_eq!(tooltip(&world, used).cloned(), text("Sip it"));
}
