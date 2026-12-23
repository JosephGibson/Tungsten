use std::path::PathBuf;

use glam::Vec2;

use super::*;
use crate::assets::{AssetRegistry, FilterMode, TextureHandle, UvRect};
use crate::ui::theme_file::ThemeFile;
use crate::ui::tree::Warned;
use crate::ui::{
    Anchor, FixedAdvanceMeasure, LayoutStyle, PaintCommand, PaintList, Rect, Sizing, Theme,
    UiDebug, UiLayer,
};

const VIEWPORT: Vec2 = Vec2::new(400.0, 300.0);
const PAPER: [u8; 4] = [0x12, 0x0c, 0x06, 255];
const GLASS: [u8; 4] = [0xdc, 0xf2, 0xd2, 255];

/// A menu's slip in its states, its name's inks among them, a page's frame
/// inside its box and a list's track.
const LOOKS: &str = r##"{
  "text_styles": {"menu_name": {"size": 30, "line_height": 34, "color": "#ff0000"},
                  "menu_word": {"color": "#808080"}},
  "looks": {
    "menu": {
      "picture": "menu", "background": "#010203", "border_width": 3,
      "inks": {"menu_name": "#120c06"},
      "focused": {"picture": "menu_on", "frame": "corners", "outset": 6, "inks": {"menu_name": "#dcf2d2"}},
      "hovered": {"picture": "menu_lit"},
      "pressed": {"picture": "menu_low"},
      "disabled": {"picture": "menu_dark"}
    },
    "plain": {"background": "#102030", "border": "#405060", "border_width": 2, "corner_radius": 0,
              "text": {"color": "#708090"}},
    "inner": {"frame": "corners", "outset": -2},
    "list": {"corner_radius": 1, "track": {"width": 20, "color": "#111111", "thumb": "#22222280"}}
  }
}"##;

fn theme(json: &str) -> Theme {
    ThemeFile::from_json(json).expect("a theme").into_theme()
}

/// A registry whose sprite `at` of `names` lies on page `at`, the corners
/// cut at 4.
fn sprites(names: &[&str]) -> AssetRegistry {
    let mut registry = AssetRegistry::new();
    for (at, name) in names.iter().enumerate() {
        let uv = UvRect {
            min: [0.0, 0.0],
            max: [1.0, 1.0],
        };
        registry.register_sprite(
            (*name).to_owned(),
            FilterMode::Nearest,
            16,
            16,
            PathBuf::from(format!("{name}.png")),
            TextureHandle(at as u32),
            uv,
            None,
            None,
            None,
        );
    }
    registry.set_sprite_nine_slice("corners", Some([4, 4, 4, 4]));
    registry
}

const PICTURES: [&str; 6] = [
    "menu",
    "menu_on",
    "menu_lit",
    "menu_low",
    "menu_dark",
    "corners",
];

/// A bare root of the viewport in the theme of [`LOOKS`].
fn root() -> (UiTree, WidgetId) {
    let mut tree = UiTree::new();
    tree.set_theme(theme(LOOKS));
    let style = LayoutStyle::default().with_size(Sizing::Px(VIEWPORT.x), Sizing::Px(VIEWPORT.y));
    let root = tree.add_root(UiLayer::Game, style);
    tree.set_bare(root, true);
    (tree, root)
}

fn at(x: f32, y: f32, width: f32, height: f32) -> LayoutStyle {
    LayoutStyle::default()
        .with_size(Sizing::Px(width), Sizing::Px(height))
        .anchored(Anchor::TopStart, Vec2::new(x, y))
}

/// A slip at (40, 40) that wears `menu`, over a name, small words and a
/// line no style names.
fn slip() -> (UiTree, WidgetId, [WidgetId; 3]) {
    let (mut tree, root) = root();
    let slip = tree.button(root, "");
    tree.set_layout_style(slip, at(40.0, 40.0, 100.0, 60.0));
    tree.set_look(slip, Some("menu"));
    let labels = ["New Game", "from the start", "plain"].map(|text| tree.label(slip, text));
    tree.set_text_style(labels[0], Some("menu_name"));
    tree.set_text_style(labels[1], Some("menu_word"));
    (tree, slip, labels)
}

fn paint(tree: &mut UiTree, sprites: &AssetRegistry) -> PaintList {
    tree.layout(VIEWPORT, &mut FixedAdvanceMeasure::default());
    let mut list = PaintList::default();
    tree.paint(1.0, &UiDebug::default(), sprites, &mut list);
    list
}

/// The pages the list's images show, a run of one page once.
fn pages(list: &PaintList) -> Vec<u32> {
    let mut pages: Vec<u32> = list
        .commands
        .iter()
        .filter_map(|command| match command {
            PaintCommand::Image { texture, .. } => Some(texture.0),
            _ => None,
        })
        .collect();
    pages.dedup();
    pages
}

/// The box the images of `page` cover.
fn covered(list: &PaintList, page: u32) -> Option<Rect> {
    list.commands
        .iter()
        .filter_map(|command| match command {
            PaintCommand::Image { texture, rect, .. } if texture.0 == page => Some(*rect),
            _ => None,
        })
        .reduce(|a, b| Rect::new(a.min.min(b.min), a.max.max(b.max)))
}

fn color(tree: &UiTree, label: WidgetId) -> [u8; 4] {
    tree.resolved_style(label).expect("resolved").text.color
}

#[test]
fn a_picture_replaces_the_fill_and_changes_with_each_state() {
    let sprites = sprites(&PICTURES);
    let (mut tree, slip, _) = slip();
    let own = Rect::from_pos_size(Vec2::splat(40.0), Vec2::new(100.0, 60.0));
    let expect = |tree: &mut UiTree, page: u32, frame: bool, why: &str| {
        let list = paint(tree, &sprites);
        assert_eq!(covered(&list, page), Some(own), "{why}: in its box");
        let mut shown = vec![page];
        shown.extend(frame.then_some(5));
        assert_eq!(pages(&list), shown, "{why}");
        let boxes = |command: &&PaintCommand| matches!(command, PaintCommand::Rect { .. });
        assert_eq!(list.commands.iter().find(boxes), None, "{why}: no fill");
    };
    expect(&mut tree, 0, false, "at rest");
    tree.set_hovered(Some(slip));
    expect(&mut tree, 2, false, "hovered");
    tree.set_pressed(Some(slip));
    expect(&mut tree, 3, false, "pressed");
    tree.set_pressed(None);
    tree.set_hovered(None);
    assert!(tree.focus(slip));
    expect(&mut tree, 1, true, "focused");
    // The states layer: the pointer's picture, the focus's frame.
    tree.set_hovered(Some(slip));
    expect(&mut tree, 2, true, "focused and hovered");
    tree.set_focus_visible(false);
    expect(&mut tree, 2, false, "hovered, its focus hidden");
    tree.set_enabled(slip, false);
    expect(&mut tree, 4, false, "disabled");
}

#[test]
fn a_frame_lies_outset_from_the_box_only_while_focus_shows() {
    let sprites = sprites(&PICTURES);
    let (mut tree, slip, _) = slip();
    assert_eq!(covered(&paint(&mut tree, &sprites), 5), None);
    tree.focus(slip);
    let list = paint(&mut tree, &sprites);
    let around = Rect::from_pos_size(Vec2::splat(34.0), Vec2::new(112.0, 72.0));
    assert_eq!(covered(&list, 5), Some(around));
    let kinds: Vec<bool> = list.commands.iter().map(PaintCommand::is_text).collect();
    // The picture, nine cuts of the frame, then what the slip holds: its own
    // empty label and three.
    assert_eq!(kinds, [vec![false; 10], vec![true; 4]].concat());
    tree.set_focus_visible(false);
    assert_eq!(covered(&paint(&mut tree, &sprites), 5), None);

    // Inside the box at a negative outset, and at rest.
    let root = tree.root_of(slip).unwrap();
    let page = tree.panel(root, at(200.0, 0.0, 50.0, 50.0));
    tree.set_look(page, Some("inner"));
    let inside = Rect::from_pos_size(Vec2::new(202.0, 2.0), Vec2::splat(46.0));
    assert_eq!(covered(&paint(&mut tree, &sprites), 5), Some(inside));
}

#[test]
fn a_disabled_look_applies_alone() {
    let (mut tree, slip, labels) = slip();
    tree.focus(slip);
    tree.set_hovered(Some(slip));
    tree.set_enabled(slip, false);
    let list = paint(&mut tree, &sprites(&PICTURES));
    assert_eq!(pages(&list), [4]);
    // What the state leaves unset is the look's at rest.
    assert_eq!(color(&tree, labels[0]), PAPER);
}

#[test]
fn an_ink_follows_the_state_of_the_look_over_it_and_a_labels_own_colour_wins() {
    let sprites = sprites(&PICTURES);
    let (mut tree, slip, [name, word, plain]) = slip();
    let bound = tree.panel(slip, LayoutStyle::default());
    let deep = tree.label(bound, "deep");
    tree.set_text_style(deep, Some("menu_name"));
    let own = tree.label(slip, "own");
    tree.set_text_style(own, Some("menu_name"));
    tree.edit_overrides(own, |own| own.text.color = Some([1, 2, 3, 255]));
    paint(&mut tree, &sprites);
    let others = [word, plain].map(|label| color(&tree, label));
    assert_eq!(others[0], [128, 128, 128, 255], "a style without an ink");
    for (on, ink) in [(false, PAPER), (true, GLASS), (false, PAPER)] {
        if on {
            tree.focus(slip);
        } else {
            tree.set_focused(None);
        }
        let list = paint(&mut tree, &sprites);
        assert_eq!([name, deep].map(|label| color(&tree, label)), [ink; 2]);
        assert_eq!(color(&tree, own), [1, 2, 3, 255], "its own override");
        assert_eq!([word, plain].map(|label| color(&tree, label)), others);
        let painted = |command: &&PaintCommand| matches!(command, PaintCommand::Text { color, .. } if *color == ink);
        assert_eq!(list.commands.iter().filter(painted).count(), 2, "{on}");
    }
}

#[test]
fn the_nearest_look_with_inks_gives_them() {
    let (mut tree, slip, [name, ..]) = slip();
    let inner = tree.panel(slip, LayoutStyle::default());
    let label = tree.label(inner, "inner");
    tree.set_text_style(label, Some("menu_name"));
    tree.set_look(inner, Some("plain"));
    tree.resolve_styles();
    assert_eq!(color(&tree, label), PAPER, "a look without inks lets it by");
    tree.set_look(inner, Some("menu"));
    tree.focus(slip);
    tree.resolve_styles();
    assert_eq!(color(&tree, name), GLASS);
    assert_eq!(color(&tree, label), PAPER, "its own look is at rest");
    tree.set_look(slip, None);
    tree.resolve_styles();
    assert_eq!(color(&tree, name), [255, 0, 0, 255], "the style's own");
}

#[test]
fn a_look_lies_between_its_kind_and_the_nodes_own_style() {
    let (mut tree, root) = root();
    let button = tree.button(root, "Back");
    tree.set_look(button, Some("plain"));
    tree.focus(button);
    tree.resolve_styles();
    let resolved = tree.resolved_style(button).unwrap().clone();
    assert_eq!(
        (resolved.background, resolved.border, resolved.border_width),
        ([0x10, 0x20, 0x30, 255], [0x40, 0x50, 0x60, 255], 2.0),
        "over the kind's focused border"
    );
    assert_eq!(resolved.text.color, [0x70, 0x80, 0x90, 255]);
    let label = tree.children(button)[0];
    assert_eq!(color(&tree, label), [0x70, 0x80, 0x90, 255], "passed down");

    tree.set_text_style(button, Some("menu_word"));
    tree.edit_overrides(button, |own| own.background = Some([9, 9, 9, 255]));
    tree.resolve_styles();
    let resolved = tree.resolved_style(button).unwrap();
    assert_eq!(resolved.text.color, [128, 128, 128, 255], "its text style");
    assert_eq!(resolved.background, [9, 9, 9, 255], "its own fill");
    assert_eq!(resolved.border, [0x40, 0x50, 0x60, 255]);

    // A bare panel takes what its look gives and nothing of its kind's.
    let bare = tree.panel(root, LayoutStyle::default());
    tree.set_bare(bare, true);
    tree.set_look(bare, Some("list"));
    tree.resolve_styles();
    let resolved = tree.resolved_style(bare).unwrap();
    assert_eq!((resolved.background[3], resolved.border_width), (0, 0.0));
    assert_eq!(resolved.corner_radius, 1.0);
    tree.set_look(bare, Some("plain"));
    tree.resolve_styles();
    let resolved = tree.resolved_style(bare).unwrap();
    assert_eq!(resolved.background, [0x10, 0x20, 0x30, 255]);
    assert_eq!(resolved.border_width, 2.0);
}

#[test]
fn a_look_the_theme_lacks_leaves_the_node_its_own_style() {
    let build = |look: Option<&str>| {
        let mut tree = UiTree::new();
        let root = tree.add_root(UiLayer::Game, LayoutStyle::column().with_padding(10.0));
        for text in ["one", "two"] {
            let button = tree.button(root, text);
            tree.set_look(button, look);
        }
        let list = tree.scroll_panel(
            root,
            LayoutStyle::default().with_size(Sizing::Px(80.0), Sizing::Px(20.0)),
        );
        tree.set_look(list, look);
        let row = tree.panel(
            list,
            LayoutStyle::default().with_size(Sizing::Px(10.0), Sizing::Px(90.0)),
        );
        tree.focus(tree.children(root)[1]);
        (tree, row)
    };
    let sprites = sprites(&PICTURES);
    let (mut plain, _) = build(None);
    let (mut named, row) = build(Some("menu"));
    assert_eq!(
        paint(&mut named, &sprites).commands,
        paint(&mut plain, &sprites).commands,
        "a theme without looks paints what it did"
    );
    assert_eq!(named.look(row), None);
    let missing = |tree: &UiTree| tree.warned.contains(&Warned::Look("menu".into()));
    assert!(missing(&named) && !missing(&plain), "warned once");

    // The theme that has it takes effect with no word from the game.
    named.set_theme(theme(LOOKS));
    assert_eq!(pages(&paint(&mut named, &sprites))[..2], [0, 1]);
}

#[test]
fn a_look_whose_sprite_is_not_registered_paints_its_own_box() {
    let (mut tree, slip, _) = slip();
    tree.focus(slip);
    let list = paint(&mut tree, &sprites(&["menu"]));
    let PaintCommand::Rect {
        fill, border_width, ..
    } = list.commands[0]
    else {
        panic!("{:?}", list.commands[0]);
    };
    assert_eq!((fill, border_width), ([1, 2, 3, 255], 3.0));
    assert_eq!(pages(&list), [0; 0]);
    for name in ["menu_on", "corners"] {
        assert!(tree.warned.contains(&Warned::LookSprite(name.into())));
    }
    assert!(!tree.warned.contains(&Warned::LookSprite("menu".into())));
}

#[test]
fn a_state_resolves_what_takes_its_inks_and_no_more() {
    let (mut tree, slip, labels) = slip();
    let root = tree.root_of(slip).unwrap();
    let plain = tree.button(root, "Back");
    tree.set_look(plain, Some("plain"));
    let all = tree.resolve_styles().resolved;
    assert_eq!(
        all as usize,
        2 + 1 + labels.len() + 2,
        "the empty label too"
    );
    assert_eq!(tree.resolve_styles().resolved, 0);
    tree.paint_dirty = false;
    tree.set_hovered(Some(slip));
    let stats = tree.resolve_styles();
    assert_eq!((stats.resolved, stats.measurement_changed), (5, 0));
    assert!(tree.paint_dirty, "the picture changed, and no colour");
    tree.set_hovered(Some(plain));
    let stats = tree.resolve_styles();
    assert_eq!(stats.resolved, 5 + 1, "one look with inks, one without");

    // An equal name marks nothing, and another marks no layout.
    tree.layout(VIEWPORT, &mut FixedAdvanceMeasure::default());
    tree.paint_dirty = false;
    tree.set_look(slip, Some("menu"));
    assert_eq!(tree.resolve_styles().resolved, 0);
    assert!(!tree.paint_dirty);
    tree.set_look(slip, Some("plain"));
    assert_eq!(tree.look(slip), Some("plain"));
    assert!(tree.paint_dirty);
    assert_eq!(tree.resolve_styles().resolved, 5);
    assert_eq!(
        tree.layout(VIEWPORT, &mut FixedAdvanceMeasure::default())
            .roots_laid_out,
        0
    );
}

#[test]
fn a_track_lies_under_its_thumb_while_the_panel_scrolls() {
    let (mut tree, root) = root();
    let list = tree.scroll_panel(root, at(100.0, 50.0, 80.0, 100.0));
    tree.set_bare(list, true);
    tree.set_look(list, Some("list"));
    let row = LayoutStyle::default().with_size(Sizing::Px(80.0), Sizing::Px(50.0));
    let rows: Vec<WidgetId> = (0..2).map(|_| tree.panel(list, row.clone())).collect();
    let bars = |list: &PaintList, from: usize| -> Vec<(Rect, [u8; 4], f32)> {
        let bars = list.commands[from..].iter().map(|command| match command {
            PaintCommand::Rect {
                rect,
                fill,
                corner_radius,
                ..
            } => (*rect, *fill, *corner_radius),
            other => panic!("{other:?}"),
        });
        bars.collect()
    };
    let sprites = AssetRegistry::new();
    assert_eq!(paint(&mut tree, &sprites).commands.len(), 2, "it fits");

    tree.set_layout_style(rows[0], row.with_size(Sizing::Px(80.0), Sizing::Px(150.0)));
    paint(&mut tree, &sprites);
    tree.set_scroll(list, 50.0);
    let painted = paint(&mut tree, &sprites);
    let along =
        |top: f32, height: f32| Rect::from_pos_size(Vec2::new(160.0, top), Vec2::new(20.0, height));
    assert_eq!(
        bars(&painted, 2),
        [
            (along(50.0, 100.0), [0x11, 0x11, 0x11, 255], 1.0),
            (along(75.0, 50.0), [0x22, 0x22, 0x22, 0x80], 1.0),
        ],
        "the track down the panel, the thumb on it"
    );

    // A press takes a thumb as wide as it is drawn.
    let taken = |x: f32, y: f32| tree.take_thumb(list, Vec2::new(x, y)).is_some();
    assert!(taken(161.0, 80.0));
    assert!(!taken(159.0, 80.0) && !taken(161.0, 74.0));
}

#[test]
fn a_look_lists_its_sprites_by_field() {
    let theme = theme(LOOKS);
    let look = theme.look("menu").unwrap();
    assert_eq!(
        look.sprites(),
        [
            ("picture", "menu"),
            ("focused.picture", "menu_on"),
            ("focused.frame", "corners"),
            ("hovered.picture", "menu_lit"),
            ("pressed.picture", "menu_low"),
            ("disabled.picture", "menu_dark"),
        ]
        .map(|(field, name)| (field.to_owned(), name))
    );
    assert_eq!(theme.look("plain").unwrap().sprites(), []);
    assert_eq!(theme.look("nope"), None);
}
