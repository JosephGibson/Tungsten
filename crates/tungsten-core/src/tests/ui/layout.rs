use glam::Vec2;

use super::*;
use crate::assets::SpriteAssetId;
use crate::text::{EllipsisAt, TextMeasure, TextNodeStore, TextOverflow, TextWrap};
use crate::ui::theme::{StyleOverrides, TextOverrides, Theme};
use crate::ui::{
    Align, Anchor, Edges, FixedAdvanceMeasure, Grid, LayoutStyle, Sizing, Track, UiLayer, UiTree,
    Visibility, WidgetId,
};

/// 8 px per glyph at the theme's size 16; lines are 20 tall.
const VIEWPORT: Vec2 = Vec2::new(400.0, 300.0);
const FOX: &str = "The quick brown fox jumps over the lazy dog";
const EPS: f32 = 1e-3;

fn store() -> FixedAdvanceMeasure {
    FixedAdvanceMeasure::new(0.5)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() <= EPS
}

fn fill() -> LayoutStyle {
    LayoutStyle {
        width: Sizing::Fill,
        ..LayoutStyle::default()
    }
}

/// Every laid-out label holds a commit under the current epoch whose lines fit
/// its box: measurement, the committed width and the solved height agree.
fn assert_commits_fit(tree: &UiTree, store: &mut FixedAdvanceMeasure) {
    fn walk(tree: &UiTree, store: &mut FixedAdvanceMeasure, id: WidgetId) {
        if tree.kind(id) == Some(crate::ui::WidgetKind::Label)
            && let Some(rect) = tree.rect(id)
        {
            let node = tree
                .text_node(id)
                .expect("a laid-out label has a text node");
            let committed = store
                .committed(node)
                .expect("a laid-out label is committed");
            assert!(
                committed.size.y <= rect.height() + EPS,
                "{id:?}: {} px of lines in a {} px box",
                committed.size.y,
                rect.height()
            );
            let at_width = store.measure(
                node,
                Some(rect.width()),
                crate::text::MeasureWidth::MaxContent,
            );
            assert_eq!(
                committed.line_count, at_width.line_count,
                "{id:?}: the commit wraps as the solve did"
            );
        }
        for child in tree.children(id) {
            walk(tree, store, *child);
        }
    }
    for root in tree.roots() {
        walk(tree, store, *root);
    }
}

/// Case A: a 300-wide column (padding 10, gap 10) holding a row (gap 10) of a
/// 15-character `Auto` label and the fox sized `Fill`.
fn case_a() -> (UiTree, WidgetId, WidgetId, WidgetId, WidgetId) {
    let mut tree = UiTree::new();
    let column = tree.add_root(
        UiLayer::Game,
        LayoutStyle::column()
            .with_size(Sizing::Px(300.0), Sizing::Auto)
            .with_padding(10.0)
            .with_gap(10.0),
    );
    let row = tree.panel(column, LayoutStyle::row().with_gap(10.0));
    let short = tree.label(row, "Hello, world!!!");
    let long = tree.label(row, FOX);
    tree.set_layout_style(long, fill());
    (tree, column, row, short, long)
}

#[test]
fn case_a_a_wrapped_fill_label_beside_a_content_sized_one() {
    let (mut tree, _column, _row, short, long) = case_a();
    let mut store = store();
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats.roots_laid_out, 1);
    assert_eq!(stats.nodes_laid_out, 4);
    assert_eq!(stats.commits, 2);
    assert!(stats.measure_calls > 0);
    assert_eq!(
        tree.dump_layout(),
        "Panel None Visible (0.0, 0.0) 300.0×80.0\n\
         \x20 Panel None Visible (10.0, 10.0) 280.0×60.0\n\
         \x20   Label Label Visible (10.0, 10.0) 120.0×60.0\n\
         \x20   Label Label Visible (140.0, 10.0) 150.0×60.0\n"
    );
    let long_node = tree.text_node(long).unwrap();
    assert_eq!(store.committed(long_node).unwrap().line_count, 3);
    assert_eq!(
        store
            .committed(tree.text_node(short).unwrap())
            .unwrap()
            .line_count,
        1
    );
    assert_commits_fit(&tree, &mut store);
}

#[test]
fn case_b_hidden_keeps_its_box_and_collapsed_frees_it() {
    let mut tree = UiTree::new();
    let column = tree.add_root(
        UiLayer::Game,
        LayoutStyle::column().with_size(Sizing::Px(150.0), Sizing::Auto),
    );
    let top = tree.panel(
        column,
        LayoutStyle::default().with_size(Sizing::Auto, Sizing::Px(50.0)),
    );
    let label = tree.label(column, FOX);
    let bottom = tree.panel(
        column,
        LayoutStyle::default().with_size(Sizing::Auto, Sizing::Px(50.0)),
    );
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    let visible = tree.dump_layout();
    assert_eq!(
        visible,
        "Panel None Visible (0.0, 0.0) 150.0×160.0\n\
         \x20 Panel None Visible (0.0, 0.0) 150.0×50.0\n\
         \x20 Label Label Visible (0.0, 50.0) 150.0×60.0\n\
         \x20 Panel None Visible (0.0, 110.0) 150.0×50.0\n"
    );
    assert_commits_fit(&tree, &mut store);

    tree.set_visibility(label, Visibility::Hidden);
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats.commits, 1, "the hidden label commits too");
    assert_eq!(
        tree.dump_layout(),
        visible.replace("Label Label Visible", "Label Label Hidden"),
        "hidden keeps its box"
    );
    assert_eq!(tree.rect(bottom).unwrap().min.y, 110.0);
    assert_commits_fit(&tree, &mut store);

    tree.set_visibility(label, Visibility::Collapsed);
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats.commits, 0, "a collapsed label is not committed");
    assert_eq!(stats.nodes_laid_out, 3);
    assert_eq!(
        tree.dump_layout(),
        "Panel None Visible (0.0, 0.0) 150.0×100.0\n\
         \x20 Panel None Visible (0.0, 0.0) 150.0×50.0\n\
         \x20 Label Label Collapsed -\n\
         \x20 Panel None Visible (0.0, 50.0) 150.0×50.0\n"
    );
    assert_eq!(tree.rect(label), None);
    assert_eq!(tree.rect(top).unwrap().height(), 50.0);
    assert_commits_fit(&tree, &mut store);

    tree.set_visibility(label, Visibility::Visible);
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(tree.dump_layout(), visible);
}

#[test]
fn case_c_min_and_max_widths_clamp_a_fill_child() {
    let mut tree = UiTree::new();
    let root = tree.add_root(UiLayer::Game, LayoutStyle::default());
    let row1 = tree.panel(
        root,
        LayoutStyle::row().with_size(Sizing::Px(300.0), Sizing::Px(50.0)),
    );
    let capped = tree.panel(
        row1,
        LayoutStyle {
            max_width: Some(100.0),
            ..fill()
        },
    );
    let row2 = tree.panel(
        root,
        LayoutStyle::row().with_size(Sizing::Px(150.0), Sizing::Px(50.0)),
    );
    let floored = tree.panel(
        row2,
        LayoutStyle {
            min_width: Some(200.0),
            ..fill()
        },
    );
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(tree.rect(capped).unwrap().size(), Vec2::new(100.0, 50.0));
    assert_eq!(tree.rect(capped).unwrap().min, Vec2::ZERO);
    let floored = tree.rect(floored).unwrap();
    assert_eq!(floored.size(), Vec2::new(200.0, 50.0));
    assert!(
        floored.max.x > tree.rect(row2).unwrap().max.x,
        "the child overflows its row"
    );
    assert_eq!(
        tree.rect(root).unwrap().size(),
        Vec2::new(400.0, 100.0),
        "a root's Auto width stretches to the viewport"
    );
}

#[test]
fn case_d_anchors_place_against_the_viewport() {
    let mut tree = UiTree::new();
    let corner = tree.add_root(
        UiLayer::Game,
        LayoutStyle::default()
            .with_size(Sizing::Px(100.0), Sizing::Px(40.0))
            .anchored(Anchor::BottomEnd, Vec2::splat(10.0)),
    );
    let centre = tree.add_root(
        UiLayer::GamePopup,
        LayoutStyle::default()
            .with_size(Sizing::Px(100.0), Sizing::Px(40.0))
            .anchored(Anchor::Center, Vec2::new(0.0, 10.0)),
    );
    let top_centre = tree.add_root(
        UiLayer::Debug,
        LayoutStyle::default()
            .with_size(Sizing::Px(50.0), Sizing::Px(20.0))
            .anchored(Anchor::TopCenter, Vec2::new(5.0, 7.0)),
    );
    let mut store = store();
    tree.layout(Vec2::new(300.0, 200.0), &mut store);
    assert_eq!(
        tree.rect(corner).unwrap(),
        Rect::from_pos_size(Vec2::new(190.0, 150.0), Vec2::new(100.0, 40.0))
    );
    assert_eq!(
        tree.rect(centre).unwrap(),
        Rect::from_pos_size(Vec2::new(100.0, 90.0), Vec2::new(100.0, 40.0))
    );
    assert_eq!(
        tree.rect(top_centre).unwrap(),
        Rect::from_pos_size(Vec2::new(130.0, 7.0), Vec2::new(50.0, 20.0))
    );

    // An anchored child inside a padded panel positions against the panel's box.
    let mut tree = UiTree::new();
    let panel = tree.add_root(
        UiLayer::Game,
        LayoutStyle::default().with_size(Sizing::Px(200.0), Sizing::Px(100.0)),
    );
    let badge = tree.panel(
        panel,
        LayoutStyle::default()
            .with_size(Sizing::Px(20.0), Sizing::Px(10.0))
            .anchored(Anchor::TopEnd, Vec2::new(4.0, 6.0)),
    );
    let flow = tree.panel(
        panel,
        LayoutStyle::default().with_size(Sizing::Auto, Sizing::Px(30.0)),
    );
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(tree.rect(badge).unwrap().min, Vec2::new(176.0, 6.0));
    assert_eq!(
        tree.rect(flow).unwrap(),
        Rect::from_pos_size(Vec2::ZERO, Vec2::new(200.0, 30.0)),
        "the anchored child takes no flow space"
    );
}

#[test]
fn min_content_per_wrap_mode_in_a_row_narrower_than_the_text() {
    let mut store = store();
    for (wrap, expected_width) in [
        (TextWrap::Word, 40.0),        // the widest word, "quick"
        (TextWrap::WordOrGlyph, 40.0), // as the engine computes it
        (TextWrap::Glyph, 30.0),       // one glyph is the floor, so the label fills the row
        (TextWrap::None, 344.0),       // the unwrapped line
    ] {
        let mut tree = UiTree::new();
        let root = tree.add_root(
            UiLayer::Game,
            LayoutStyle::row().with_size(Sizing::Px(30.0), Sizing::Auto),
        );
        let label = tree.label(root, FOX);
        tree.set_layout_style(label, fill());
        tree.set_overrides(
            label,
            StyleOverrides {
                text: TextOverrides {
                    wrap: Some(wrap),
                    ..TextOverrides::default()
                },
                ..StyleOverrides::default()
            },
        );
        tree.layout(VIEWPORT, &mut store);
        assert!(
            near(tree.rect(label).unwrap().width(), expected_width),
            "{wrap:?}: {} wide",
            tree.rect(label).unwrap().width()
        );
        assert_commits_fit(&tree, &mut store);
    }
}

#[test]
fn a_second_layout_with_nothing_changed_does_nothing() {
    let (mut tree, _column, _row, _short, _long) = case_a();
    let mut store = store();
    let first = tree.layout(VIEWPORT, &mut store);
    assert_eq!(first.roots_laid_out, 1);
    let before = store.counts;
    let second = tree.layout(VIEWPORT, &mut store);
    assert_eq!(second, LayoutStats::default());
    assert_eq!(
        store.counts, before,
        "no measure, set or commit reached the store"
    );
    assert!(!tree.is_layout_dirty());
}

#[test]
fn a_change_under_one_root_lays_out_that_root_alone() {
    let mut tree = UiTree::new();
    let game = tree.add_root(UiLayer::Game, LayoutStyle::default());
    let game_label = tree.label(game, "score");
    let debug = tree.add_root(UiLayer::Debug, LayoutStyle::default());
    tree.label(debug, "fps");
    let mut store = store();
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats.roots_laid_out, 2);
    assert_eq!(stats.commits, 2);

    assert!(tree.set_text(game_label, "score: 10"));
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats.roots_laid_out, 1);
    assert_eq!(stats.nodes_laid_out, 2);
    assert_eq!(stats.commits, 1, "the text nodes of the laid-out root");
    assert_eq!(
        store
            .committed(tree.text_node(game_label).unwrap())
            .unwrap()
            .size
            .x,
        9.0 * 8.0
    );
    assert_commits_fit(&tree, &mut store);
}

#[test]
fn an_empty_label_keeps_one_line_height() {
    let mut tree = UiTree::new();
    let root = tree.add_root(UiLayer::Game, LayoutStyle::default());
    let empty = tree.label(root, "");
    let below = tree.label(root, "x");
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(tree.rect(empty).unwrap().size(), Vec2::new(400.0, 20.0));
    assert_eq!(tree.rect(below).unwrap().min.y, 20.0);
    assert_commits_fit(&tree, &mut store);
}

#[test]
fn an_initially_hidden_label_reserves_its_twins_box() {
    let mut store = store();
    let build = |hidden: bool| {
        let mut tree = UiTree::new();
        let column = tree.add_root(
            UiLayer::Game,
            LayoutStyle::column().with_size(Sizing::Px(150.0), Sizing::Auto),
        );
        let label = tree.label(column, FOX);
        if hidden {
            tree.set_visibility(label, Visibility::Hidden);
        }
        let after = tree.label(column, "end");
        (tree, label, after)
    };
    let (mut visible, v_label, v_after) = build(false);
    let (mut hidden, h_label, h_after) = build(true);
    visible.layout(VIEWPORT, &mut store);
    hidden.layout(VIEWPORT, &mut store);
    assert_eq!(hidden.rect(h_label), visible.rect(v_label));
    assert_eq!(hidden.rect(h_after), visible.rect(v_after));
    assert_eq!(hidden.rect(h_after).unwrap().min.y, 60.0);

    // Still after a text change while hidden, and after a viewport change.
    for tree in [&mut visible, &mut hidden] {
        let label = tree.children(tree.roots()[0])[0];
        assert!(tree.set_text(label, "The quick brown fox"));
    }
    visible.layout(VIEWPORT, &mut store);
    hidden.layout(VIEWPORT, &mut store);
    assert_eq!(hidden.rect(h_label), visible.rect(v_label));
    assert_eq!(hidden.rect(h_after).unwrap().min.y, 40.0, "two lines now");

    let narrow = Vec2::new(100.0, 300.0);
    for tree in [&mut visible, &mut hidden] {
        let root = tree.roots()[0];
        tree.set_layout_style(
            root,
            LayoutStyle::column().with_size(Sizing::Px(80.0), Sizing::Auto),
        );
        tree.layout(narrow, &mut store);
    }
    assert_eq!(hidden.rect(h_label), visible.rect(v_label));
    assert_eq!(
        hidden.rect(h_after).unwrap().min.y,
        40.0,
        "two lines at 80 px: \"The quick\" / \"brown fox\""
    );
    assert_commits_fit(&visible, &mut store);
    assert_commits_fit(&hidden, &mut store);
}

#[test]
fn a_font_epoch_bump_relayouts_every_root_with_text() {
    let mut tree = UiTree::new();
    let game = tree.add_root(UiLayer::Game, LayoutStyle::default());
    tree.label(game, "a");
    let popup = tree.add_root(UiLayer::GamePopup, LayoutStyle::default());
    tree.button(popup, "b");
    let bare = tree.add_root(UiLayer::Debug, LayoutStyle::default());
    tree.panel(bare, LayoutStyle::default());
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(tree.layout(VIEWPORT, &mut store), LayoutStats::default());

    store.bump_font_epoch();
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(
        stats.roots_laid_out, 2,
        "the roots with text; the bare one stays put"
    );
    assert_eq!(stats.commits, 2);
    assert_commits_fit(&tree, &mut store);
    assert_eq!(tree.layout(VIEWPORT, &mut store), LayoutStats::default());
}

fn themed_button(
    disabled_text: TextOverrides,
    background: Option<[u8; 4]>,
) -> (UiTree, WidgetId, WidgetId, FixedAdvanceMeasure) {
    let mut tree = UiTree::new();
    let mut theme = Theme::default();
    theme.kinds.button.disabled = StyleOverrides {
        background,
        text: disabled_text,
        ..StyleOverrides::default()
    };
    tree.set_theme(theme);
    let root = tree.add_root(UiLayer::Game, LayoutStyle::default());
    let button = tree.button(root, "Start");
    let label = tree.children(button)[0];
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(tree.layout(VIEWPORT, &mut store), LayoutStats::default());
    (tree, button, label, store)
}

#[test]
fn a_state_change_relayouts_only_when_the_resolved_text_changed() {
    // A larger disabled text size: the root relayouts and the label grows.
    let (mut tree, button, label, mut store) = themed_button(
        TextOverrides {
            size: Some(32.0),
            line_height: Some(40.0),
            ..TextOverrides::default()
        },
        None,
    );
    assert_eq!(tree.rect(label).unwrap().height(), 20.0);
    tree.set_enabled(button, false);
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats.roots_laid_out, 1);
    assert_eq!(stats.commits, 1);
    assert_eq!(tree.rect(label).unwrap().height(), 40.0);
    assert_commits_fit(&tree, &mut store);

    // The background only: nothing relayouts.
    let (mut tree, button, label, mut store) =
        themed_button(TextOverrides::default(), Some([5, 5, 5, 255]));
    tree.set_enabled(button, false);
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats, LayoutStats::default());
    assert!(store.committed(tree.text_node(label).unwrap()).is_some());

    // The text colour: paint only (M56); no relayout, no `set_text`, and
    // the label keeps its commit.
    let (mut tree, button, label, mut store) = themed_button(
        TextOverrides {
            color: Some([6, 6, 6, 255]),
            ..TextOverrides::default()
        },
        None,
    );
    let before = store.counts;
    tree.clear_paint_dirty();
    tree.set_enabled(button, false);
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats, LayoutStats::default());
    assert!(tree.is_paint_dirty());
    assert_eq!(
        store.counts.set_text_calls, before.set_text_calls,
        "the colour reaches paint, not the node"
    );
    assert_eq!(
        tree.resolved_style(label).unwrap().text.color,
        [6, 6, 6, 255]
    );
    let node = tree.text_node(label).unwrap();
    assert!(
        store.committed(node).is_some(),
        "the commit survives the colour change"
    );
    assert_commits_fit(&tree, &mut store);
}

#[test]
fn letter_spacing_widens_a_label_by_its_em_per_glyph_and_ignores_a_non_finite_value() {
    let label_width = |letter_spacing: Option<f32>| {
        let mut tree = UiTree::new();
        let root = tree.add_root(UiLayer::Game, LayoutStyle::row());
        let label = tree.label(root, "SPACED");
        tree.set_overrides(
            label,
            StyleOverrides {
                text: TextOverrides {
                    letter_spacing,
                    ..TextOverrides::default()
                },
                ..StyleOverrides::default()
            },
        );
        let mut store = store();
        tree.layout(VIEWPORT, &mut store);
        tree.rect(label).unwrap().width()
    };
    let size = Theme::default().tokens.text.size;
    let plain = label_width(None);
    assert!(near(plain, 6.0 * 8.0), "{plain}");
    let spaced = label_width(Some(0.2));
    assert!(
        near(spaced - plain, 6.0 * 0.2 * size),
        "{spaced} against {plain}"
    );
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(near(label_width(Some(bad)), plain), "{bad}");
    }
}

#[test]
fn case_g_a_fractional_wrap_boundary() {
    let mut store = store();
    let mut run = |width: f32| {
        let mut tree = UiTree::new();
        let column = tree.add_root(
            UiLayer::Game,
            LayoutStyle::column().with_size(Sizing::Px(width), Sizing::Auto),
        );
        let label = tree.label(column, "ab");
        tree.set_overrides(
            label,
            StyleOverrides {
                text: TextOverrides {
                    size: Some(32.4),
                    line_height: Some(40.0),
                    ..TextOverrides::default()
                },
                ..StyleOverrides::default()
            },
        );
        tree.layout(VIEWPORT, &mut store);
        let rect = tree.rect(label).unwrap();
        let lines = store
            .committed(tree.text_node(label).unwrap())
            .unwrap()
            .line_count;
        assert_commits_fit(&tree, &mut store);
        (rect, lines)
    };
    let (wide, wide_lines) = run(32.4);
    assert_eq!(wide_lines, 1);
    assert!(
        near(wide.width(), 32.4) && near(wide.height(), 40.0),
        "{wide:?}"
    );
    let (narrow, narrow_lines) = run(32.3);
    assert_eq!(narrow_lines, 2);
    assert!(
        near(narrow.width(), 32.3) && near(narrow.height(), 80.0),
        "{narrow:?}"
    );
}

#[test]
fn a_removed_labels_text_node_is_released_at_the_next_layout() {
    let mut tree = UiTree::new();
    let root = tree.add_root(UiLayer::Game, LayoutStyle::default());
    let keep = tree.label(root, "keep");
    let gone = tree.button(root, "gone");
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(store.live_nodes(), 2);
    let gone_node = tree.text_node(tree.children(gone)[0]).unwrap();
    tree.remove(gone);
    assert_eq!(
        store.live_nodes(),
        2,
        "released at the next layout, not before"
    );
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(store.live_nodes(), 1);
    assert_eq!(store.committed(gone_node), None);
    assert_eq!(stats.commits, 1);
    assert!(store.committed(tree.text_node(keep).unwrap()).is_some());
    assert_commits_fit(&tree, &mut store);
}

#[test]
fn stretch_is_the_default_and_start_keeps_content_height() {
    let mut tree = UiTree::new();
    let row = tree.add_root(
        UiLayer::Game,
        LayoutStyle::row().with_size(Sizing::Px(300.0), Sizing::Px(60.0)),
    );
    let stretched = tree.label(row, "a");
    let topped = tree.label(row, "b");
    tree.set_layout_style(
        topped,
        LayoutStyle {
            align_self: Some(Align::Start),
            ..LayoutStyle::default()
        },
    );
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(tree.rect(stretched).unwrap().size(), Vec2::new(8.0, 60.0));
    assert_eq!(tree.rect(topped).unwrap().size(), Vec2::new(8.0, 20.0));
    assert_commits_fit(&tree, &mut store);
}

#[test]
fn a_fractional_percent_width_stays_fractional() {
    let mut tree = UiTree::new();
    let row = tree.add_root(
        UiLayer::Game,
        LayoutStyle::row().with_size(Sizing::Px(300.0), Sizing::Px(50.0)),
    );
    let third = tree.panel(
        row,
        LayoutStyle::default().with_size(Sizing::Percent(33.3), Sizing::Auto),
    );
    let label = tree.label(row, FOX);
    tree.set_layout_style(label, fill());
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    assert!(near(tree.rect(third).unwrap().width(), 99.9));
    assert!(near(tree.rect(label).unwrap().width(), 200.1));
    assert_eq!(
        store
            .committed(tree.text_node(label).unwrap())
            .unwrap()
            .line_count,
        2
    );
    assert_commits_fit(&tree, &mut store);
}

#[test]
fn a_clean_tree_relayouts_when_the_viewport_changes() {
    let mut tree = UiTree::new();
    let root = tree.add_root(
        UiLayer::Game,
        LayoutStyle::default()
            .with_size(Sizing::Px(50.0), Sizing::Px(50.0))
            .anchored(Anchor::BottomEnd, Vec2::new(10.0, 10.0)),
    );
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    tree.clear_paint_dirty();
    assert_eq!(
        tree.rect(root),
        Some(Rect::from_pos_size(
            Vec2::new(340.0, 240.0),
            Vec2::new(50.0, 50.0)
        ))
    );
    assert!(!tree.is_layout_dirty());

    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats.roots_laid_out, 0, "the same viewport costs nothing");
    assert!(!tree.is_paint_dirty());

    let stats = tree.layout(Vec2::new(800.0, 600.0), &mut store);
    assert_eq!(stats.roots_laid_out, 1);
    assert_eq!(
        tree.rect(root),
        Some(Rect::from_pos_size(
            Vec2::new(740.0, 540.0),
            Vec2::new(50.0, 50.0)
        ))
    );
    assert!(tree.is_paint_dirty(), "the paint list follows the resize");
    assert!(!tree.is_layout_dirty());
}

#[test]
fn an_image_measures_its_natural_size_on_an_auto_axis() {
    let mut tree = UiTree::new();
    let root = tree.add_root(UiLayer::Game, LayoutStyle::row());
    let icon = SpriteAssetId::new(0);
    let natural = tree.image(root, icon, Vec2::new(32.0, 16.0), LayoutStyle::default());
    let wide = tree.image(
        root,
        icon,
        Vec2::new(32.0, 16.0),
        LayoutStyle::default().with_size(Sizing::Px(100.0), Sizing::Auto),
    );
    let fixed = tree.image(root, icon, Vec2::new(32.0, 16.0), fill());
    let mut store = store();
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats.measure_calls, 0, "images never measure text");
    assert_eq!(stats.commits, 0);
    assert_eq!(
        tree.rect(natural),
        Some(Rect::from_pos_size(Vec2::ZERO, Vec2::new(32.0, 16.0)))
    );
    assert_eq!(
        tree.rect(wide),
        Some(Rect::from_pos_size(
            Vec2::new(32.0, 0.0),
            Vec2::new(100.0, 16.0)
        ))
    );
    assert_eq!(
        tree.rect(fixed),
        Some(Rect::from_pos_size(
            Vec2::new(132.0, 0.0),
            Vec2::new(268.0, 16.0)
        )),
        "Fill takes the rest of the row"
    );
    assert_eq!(tree.text_node(natural), None);
}

// ---- M56: the text scale and allocation-free text ----

#[test]
fn the_text_scale_grows_labels_and_controls_and_leaves_styles_unscaled() {
    let mut tree = UiTree::new();
    let root = tree.add_root(UiLayer::Game, LayoutStyle::default());
    let label = tree.label(root, "abcd");
    let toggle = tree.toggle(root, false);
    let slider = tree.slider(root, crate::ui::SliderRange::new(0.0, 1.0), 0.5);
    // Content-sized: anchored, so no axis stretches.
    for (id, y) in [(label, 0.0), (toggle, 100.0), (slider, 200.0)] {
        tree.set_layout_style(
            id,
            LayoutStyle::default().anchored(Anchor::TopStart, Vec2::new(0.0, y)),
        );
    }
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    let before = |tree: &UiTree, id| tree.rect(id).unwrap().size();
    let (label_size, toggle_size, slider_size) = (
        before(&tree, label),
        before(&tree, toggle),
        before(&tree, slider),
    );
    let style = tree.resolved_style(label).unwrap().text.clone();
    let sets = store.counts.set_text_calls;

    tree.set_text_scale(1.5);
    assert!(tree.is_layout_dirty());
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats.roots_laid_out, 1);
    assert_eq!(store.counts.set_text_calls, sets + 1, "each label set once");
    assert_eq!(tree.rect(label).unwrap().size(), label_size * 1.5);
    assert_eq!(tree.rect(toggle).unwrap().size(), toggle_size * 1.5);
    assert_eq!(tree.rect(slider).unwrap().size(), slider_size * 1.5);
    assert_eq!(
        tree.resolved_style(label).unwrap().text,
        style,
        "resolved styles stay unscaled"
    );
    assert_commits_fit(&tree, &mut store);
    assert_eq!(tree.layout(VIEWPORT, &mut store), LayoutStats::default());

    tree.set_text_scale(1.5);
    assert!(!tree.is_layout_dirty(), "an equal scale marks nothing");
    for (input, expected) in [
        (f32::NAN, 1.5),
        (f32::INFINITY, 1.5),
        (0.0, 1.5),
        (-2.0, 1.5),
        (1e30, 4.0),
        (0.01, 0.25),
    ] {
        tree.set_text_scale(input);
        assert_eq!(tree.text_scale(), expected, "{input}");
    }
}

#[test]
fn set_plain_text_compares_without_setting_and_sets_a_new_value_once() {
    let mut tree = UiTree::new();
    let root = tree.add_root(UiLayer::Game, LayoutStyle::default());
    let label = tree.label(root, "12");
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    tree.clear_paint_dirty();
    let sets = store.counts.set_text_calls;
    let mut value = String::with_capacity(8);
    use std::fmt::Write as _;
    write!(value, "{}", 12).unwrap();
    assert!(!tree.set_plain_text(label, &value));
    assert!(!tree.is_layout_dirty() && !tree.is_paint_dirty());
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(store.counts.set_text_calls, sets);

    value.clear();
    write!(value, "{}", 13).unwrap();
    assert!(tree.set_plain_text(label, &value));
    assert!(tree.is_layout_dirty());
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(store.counts.set_text_calls, sets + 1);
    assert_eq!(tree.accessible_name(label), Some("13"));
}

// ---- M58: the debug layers' scale ----

#[test]
fn a_debug_root_lays_out_in_the_viewport_over_the_debug_scale_without_the_text_scale() {
    let mut tree = UiTree::new();
    let full = || {
        LayoutStyle::default()
            .with_size(Sizing::Percent(100.0), Sizing::Percent(100.0))
            .anchored(Anchor::TopStart, Vec2::ZERO)
    };
    let game = tree.add_root(UiLayer::Game, full());
    let debug = tree.add_root(UiLayer::Debug, full());
    let content = || LayoutStyle::default().anchored(Anchor::TopStart, Vec2::ZERO);
    let game_label = tree.label(game, "abcd");
    let debug_label = tree.label(debug, "abcd");
    let debug_toggle = tree.toggle(debug, false);
    for id in [game_label, debug_label] {
        tree.set_layout_style(id, content());
    }
    tree.set_layout_style(
        debug_toggle,
        LayoutStyle::default().anchored(Anchor::TopStart, Vec2::new(0.0, 100.0)),
    );
    let mut store = store();
    assert_eq!(tree.layer_viewport(UiLayer::Debug), None, "before a layout");
    tree.layout(VIEWPORT, &mut store);
    let label_size = tree.rect(debug_label).unwrap().size();
    let toggle_size = tree.rect(debug_toggle).unwrap().size();

    tree.set_debug_scale(0.75);
    tree.set_text_scale(2.0);
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats.roots_laid_out, 2);
    let debug_viewport = VIEWPORT / 0.75;
    assert_eq!(tree.rect(debug).unwrap().size(), debug_viewport);
    assert_eq!(tree.rect(game).unwrap().size(), VIEWPORT);
    assert_eq!(tree.layer_viewport(UiLayer::Debug), Some(debug_viewport));
    assert_eq!(
        tree.layer_viewport(UiLayer::DebugPopup),
        Some(debug_viewport)
    );
    assert_eq!(tree.layer_viewport(UiLayer::Game), Some(VIEWPORT));
    assert_eq!(tree.layer_viewport(UiLayer::GamePopup), Some(VIEWPORT));
    assert_eq!(
        tree.rect(debug_label).unwrap().size(),
        label_size,
        "a debug label skips the text scale"
    );
    assert_eq!(tree.rect(debug_toggle).unwrap().size(), toggle_size);
    assert_eq!(
        tree.rect(game_label).unwrap().size(),
        label_size * 2.0,
        "a game label takes it"
    );
    assert_commits_fit(&tree, &mut store);

    tree.set_debug_scale(0.5);
    assert_eq!(
        tree.layer_viewport(UiLayer::Debug),
        Some(debug_viewport),
        "the last layout's until the next"
    );
    let stats = tree.layout(VIEWPORT, &mut store);
    assert_eq!(stats.roots_laid_out, 1, "the debug root alone");
    assert_eq!(tree.layer_viewport(UiLayer::Debug), Some(VIEWPORT * 2.0));
}

#[test]
fn a_box_as_wide_as_its_line_is_one_line_high() {
    // A box takes its line's width and its padding, and gives the line the
    // rest back, which rounding can leave an ulp short of it.
    let mut store = FixedAdvanceMeasure::new(0.6);
    for length in 1..40 {
        for padding in [0.0, 3.3, 13.1, 24.7] {
            let mut tree = UiTree::new();
            let words = ["a".repeat(length), "b".to_owned()].join(" ");
            let menu = tree.add_root(
                UiLayer::Game,
                LayoutStyle::column().anchored(Anchor::TopStart, Vec2::new(64.1, 16.0)),
            );
            let tab = tree.panel(menu, LayoutStyle::column());
            tree.edit_layout(tab, |style| style.padding = Edges::all(padding));
            let label = tree.label(tab, words.as_str());
            tree.layout(VIEWPORT * 4.0, &mut store);
            let height = tree.rect(label).expect("laid out").height();
            assert!(near(height, 20.0), "{length} in {padding}: {height}");
        }
    }
}

#[test]
fn a_line_cut_short_where_it_was_narrow_is_whole_where_it_is_wide() {
    // Before the row gives a `Fill` column its share, the solve asks for the
    // column's height at no width.
    let mut tree = UiTree::new();
    let row = tree.add_root(UiLayer::Game, LayoutStyle::row());
    let mut style = LayoutStyle::column();
    style.width = Sizing::Fill;
    style.align_items = Align::Start;
    let column = tree.panel(row, style);
    let label = tree.label(column, "Hello, world");
    let mut cut = StyleOverrides::default();
    cut.text.overflow = Some(TextOverflow::Ellipsis {
        at: EllipsisAt::End,
        lines: Some(1),
    });
    tree.set_overrides(label, cut);
    tree.layout(VIEWPORT, &mut store());
    let width = tree.rect(label).expect("laid out").width();
    assert!(near(width, 96.0), "its twelve glyphs: {width}");
}

/// A tree whose theme names `fit`, 20 on 25 shrinking to `least` of that,
/// holding a label of `text` in it in a column `width` wide; the double
/// advances 10 a glyph at size 20, so ten glyphs are 100 wide.
fn shrinking(least: f32, text: &str, width: f32) -> (UiTree, WidgetId) {
    let mut theme = Theme::default();
    let fit = crate::ui::NamedStyle {
        text: TextOverrides {
            size: Some(20.0),
            line_height: Some(25.0),
            ..TextOverrides::default()
        },
        shrink: Some(least),
        ..crate::ui::NamedStyle::default()
    };
    theme.names.text_styles.insert("fit".to_owned(), fit);
    let mut tree = UiTree::new();
    tree.set_theme(theme);
    let root = tree.add_root(
        UiLayer::Game,
        LayoutStyle::column().with_size(Sizing::Px(width), Sizing::Auto),
    );
    let label = tree.label(root, text);
    tree.set_text_style(label, Some("fit"));
    (tree, label)
}

/// The label's committed metrics after a layout through `store`.
fn committed_of(
    tree: &UiTree,
    label: WidgetId,
    store: &FixedAdvanceMeasure,
) -> crate::text::TextMetrics {
    let node = tree.text_node(label).expect("laid out");
    store.committed(node).expect("committed")
}

#[test]
fn a_shrinking_label_keeps_one_line_in_a_narrow_box() {
    let (mut tree, label) = shrinking(0.25, "ABCDEFGHIJ", 50.0);
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    let committed = committed_of(&tree, label, &store);
    assert_eq!(committed.line_count, 1, "one line");
    assert!(near(committed.size.x, 50.0), "half its size: {committed:?}");
    assert!(
        near(committed.size.y, 12.5),
        "its line height in proportion"
    );
    let rect = tree.rect(label).expect("laid out");
    assert!(
        near(rect.width(), 50.0) && near(rect.height(), 12.5),
        "{rect:?}"
    );

    // A wider box grows it back to its size, no further.
    let root = tree.root_of(label).expect("in the tree");
    tree.edit_layout(root, |style| style.width = Sizing::Px(80.0));
    tree.layout(VIEWPORT, &mut store);
    let committed = committed_of(&tree, label, &store);
    assert!(
        near(committed.size.x, 80.0) && committed.line_count == 1,
        "{committed:?}"
    );
    tree.edit_layout(root, |style| style.width = Sizing::Px(300.0));
    tree.layout(VIEWPORT, &mut store);
    let committed = committed_of(&tree, label, &store);
    assert!(
        near(committed.size.y, 25.0),
        "its whole size: {committed:?}"
    );
}

#[test]
fn a_shrinking_label_stops_at_its_least_share() {
    let (mut tree, label) = shrinking(0.5, "ABCDEFGHIJ", 20.0);
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    let committed = committed_of(&tree, label, &store);
    assert_eq!(committed.line_count, 1, "still one line");
    assert!(
        near(committed.size.x, 50.0),
        "half, past its box: {committed:?}"
    );
    assert!(near(committed.size.y, 12.5));
    let rect = tree.rect(label).expect("laid out");
    assert!(
        near(rect.width(), 20.0),
        "its box keeps the column's width: {rect:?}"
    );
}

#[test]
fn a_shrinking_label_keeps_to_a_height_that_holds_it() {
    let mut store = store();
    // Its own, both sides fixed or one.
    for width in [Sizing::Auto, Sizing::Px(200.0)] {
        let (mut tree, label) = shrinking(0.25, "ABCDEFGHIJ", 300.0);
        tree.edit_layout(label, |style| {
            style.width = width;
            style.height = Sizing::Px(10.0);
        });
        tree.layout(VIEWPORT, &mut store);
        let committed = committed_of(&tree, label, &store);
        assert!(
            near(committed.size.x, 40.0) && near(committed.size.y, 10.0),
            "ten of its 25, its width in proportion: {committed:?}"
        );
        // Back to its size once nothing holds it, its width still a limit.
        tree.edit_layout(label, |style| style.height = Sizing::Auto);
        tree.layout(VIEWPORT, &mut store);
        assert!(near(committed_of(&tree, label, &store).size.y, 25.0));
        let root = tree.root_of(label).expect("in the tree");
        tree.edit_layout(root, |style| style.width = Sizing::Px(20.0));
        tree.edit_layout(label, |style| {
            style.width = Sizing::Auto;
            style.height = Sizing::Px(10.0);
        });
        tree.layout(VIEWPORT, &mut store);
        let committed = committed_of(&tree, label, &store);
        assert!(
            near(committed.size.x, 25.0),
            "the tighter of the two, down to its least share: {committed:?}"
        );
    }

    // Its button's, less the padding, in a row that would hold it to more;
    // then the row's, a sibling beside it.
    let (mut tree, label) = shrinking(0.25, "x", 300.0);
    let root = tree.root_of(label).expect("in the tree");
    let row = tree.panel(
        root,
        LayoutStyle::row().with_size(Sizing::Auto, Sizing::Px(20.0)),
    );
    let button = tree.button(row, "ABCDEFGHIJ");
    tree.set_text_style(button, Some("fit"));
    tree.button(row, "x");
    let name = tree.node(button).expect("a button").children[0];
    tree.edit_layout(button, |style| {
        style.padding = Edges::all(2.5);
        style.height = Sizing::Px(15.0);
    });
    tree.layout(VIEWPORT, &mut store);
    assert!(near(committed_of(&tree, name, &store).size.y, 10.0));
    // Its limits hold the height as they hold the box, the least one last.
    for (least, most, line) in [(None, Some(12.5), 7.5), (Some(17.5), Some(12.5), 12.5)] {
        tree.edit_layout(button, |style| {
            (style.min_height, style.max_height) = (least, most);
        });
        tree.layout(VIEWPORT, &mut store);
        let height = committed_of(&tree, name, &store).size.y;
        assert!(near(height, line), "{height} for {line}");
    }
    tree.edit_layout(button, |style| {
        style.height = Sizing::Auto;
        (style.min_height, style.max_height) = (None, None);
    });
    tree.layout(VIEWPORT, &mut store);
    assert!(near(committed_of(&tree, name, &store).size.y, 15.0));

    // One line of a grid's cells is a row; two share the height, which
    // then says nothing of a line's.
    tree.set_grid(row, Some(Grid::new([Track::Fr(1.0), Track::Fr(1.0)])));
    tree.layout(VIEWPORT, &mut store);
    assert!(near(committed_of(&tree, name, &store).size.y, 15.0));
    tree.button(row, "x");
    tree.layout(VIEWPORT, &mut store);
    assert!(near(committed_of(&tree, name, &store).size.y, 25.0));
}

#[test]
fn a_label_with_a_style_of_its_own_takes_no_shrink_from_its_button() {
    let (mut tree, label) = shrinking(0.25, "x", 60.0);
    let mut theme = tree.theme().clone();
    let plain = crate::ui::NamedStyle::default();
    theme.names.text_styles.insert("plain".to_owned(), plain);
    tree.set_theme(theme);
    let root = tree.root_of(label).expect("in the tree");
    let button = tree.button(root, "ABCDEFGHIJ");
    tree.set_text_style(button, Some("fit"));
    let caption = tree.node(button).expect("a button").children[0];
    let more = tree.label(button, "ABCDE FGHIJ");
    tree.set_text_style(more, Some("plain"));
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    let committed = committed_of(&tree, caption, &store);
    assert!(near(committed.size.x, 60.0), "it shrinks: {committed:?}");
    assert_eq!(committed_of(&tree, more, &store).line_count, 2, "it wraps");
}

#[test]
fn a_shrinking_label_that_fits_keeps_its_size() {
    let (mut tree, label) = shrinking(0.25, "ABCDEFGHIJ", 300.0);
    let mut store = store();
    let stats = tree.layout(VIEWPORT, &mut store);
    let committed = committed_of(&tree, label, &store);
    assert_eq!(committed.line_count, 1);
    assert!(near(committed.size.y, 25.0), "{committed:?}");
    assert!(stats.commits >= 1);
    // Laid out again with nothing changed, nothing is set again.
    let before = store.counts;
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(store.counts, before, "a clean root is not laid out");

    // A plain label in the same box wraps as before.
    let (mut tree, plain) = shrinking(0.25, "ABCDE FGHIJ", 60.0);
    tree.set_text_style(plain, None);
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(committed_of(&tree, plain, &store).line_count, 2);
}

#[test]
fn a_label_sized_to_its_text_commits_one_line_at_an_inexact_advance() {
    // The case a box sized to its text came up an ulp short in: at 0.6 em
    // a glyph is 9.6 wide, so `frame 111` is 86.4, which a box from x 64
    // holds only within rounding.
    let mut store = FixedAdvanceMeasure::new(0.6);
    let mut tree = UiTree::new();
    let row = tree.add_root(
        UiLayer::Game,
        LayoutStyle::row().anchored(Anchor::TopStart, Vec2::new(64.0, 16.0)),
    );
    let label = tree.label(row, "frame 111");
    tree.layout(VIEWPORT, &mut store);
    let committed = committed_of(&tree, label, &store);
    assert_eq!(committed.line_count, 1, "one line: {committed:?}");
    assert!(near(committed.size.x, 86.4), "{committed:?}");
    let rect = tree.rect(label).expect("laid out");
    assert!(
        near(rect.min.x, 64.0) && near(rect.width(), 86.4),
        "{rect:?}"
    );
}

/// A grid root of `columns`, `width` wide with `gap`, holding a label of
/// each text.
fn grid_root(
    columns: Vec<crate::ui::Track>,
    width: f32,
    gap: f32,
    texts: &[&str],
) -> (UiTree, WidgetId) {
    let mut tree = UiTree::new();
    let root = tree.add_root(
        UiLayer::Game,
        LayoutStyle::column()
            .with_size(Sizing::Px(width), Sizing::Auto)
            .with_gap(gap),
    );
    assert!(tree.set_grid(root, Some(crate::ui::Grid::new(columns))));
    for text in texts {
        tree.label(root, *text);
    }
    (tree, root)
}

#[test]
fn a_grid_places_its_children_in_rows_of_its_columns() {
    use crate::ui::Track;
    let (mut tree, _) = grid_root(
        vec![Track::Px(50.0), Track::Px(30.0)],
        200.0,
        4.0,
        &["a", "b", "c", "d", "e"],
    );
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(
        tree.dump_layout(),
        "Panel None Visible (0.0, 0.0) 200.0×68.0\n\
         \x20 Label Label Visible (0.0, 0.0) 50.0×20.0\n\
         \x20 Label Label Visible (54.0, 0.0) 30.0×20.0\n\
         \x20 Label Label Visible (0.0, 24.0) 50.0×20.0\n\
         \x20 Label Label Visible (54.0, 24.0) 30.0×20.0\n\
         \x20 Label Label Visible (0.0, 48.0) 50.0×20.0\n"
    );
    assert_commits_fit(&tree, &mut store);
}

#[test]
fn auto_and_fr_columns_line_up_across_rows() {
    use crate::ui::Track;
    let (mut tree, _) = grid_root(
        vec![Track::Auto, Track::Fr(1.0), Track::Fr(2.0)],
        300.0,
        0.0,
        &["ab", "x", "y", "abcd", "z", "w"],
    );
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(
        tree.dump_layout(),
        "Panel None Visible (0.0, 0.0) 300.0×40.0\n\
         \x20 Label Label Visible (0.0, 0.0) 32.0×20.0\n\
         \x20 Label Label Visible (32.0, 0.0) 89.3×20.0\n\
         \x20 Label Label Visible (121.3, 0.0) 178.7×20.0\n\
         \x20 Label Label Visible (0.0, 20.0) 32.0×20.0\n\
         \x20 Label Label Visible (32.0, 20.0) 89.3×20.0\n\
         \x20 Label Label Visible (121.3, 20.0) 178.7×20.0\n",
        "the auto column as wide as its widest cell in every row"
    );
    assert_commits_fit(&tree, &mut store);
}

#[test]
fn a_grid_cell_fills_or_keeps_its_own_size() {
    use crate::ui::{Grid, Track};
    let mut tree = UiTree::new();
    let root = tree.add_root(
        UiLayer::Game,
        LayoutStyle::column().with_size(Sizing::Px(120.0), Sizing::Auto),
    );
    tree.set_grid(
        root,
        Some(Grid::new([Track::Px(60.0), Track::Px(60.0)]).with_rows([Track::Px(50.0)])),
    );
    tree.panel(
        root,
        LayoutStyle::default().with_size(Sizing::Auto, Sizing::Px(40.0)),
    );
    tree.panel(
        root,
        LayoutStyle::default().with_size(Sizing::Auto, Sizing::Fill),
    );
    tree.label(root, "ab");
    tree.panel(
        root,
        LayoutStyle::default().with_size(Sizing::Auto, Sizing::Fill),
    );
    let mut store = store();
    tree.layout(VIEWPORT, &mut store);
    assert_eq!(
        tree.dump_layout(),
        "Panel None Visible (0.0, 0.0) 120.0×70.0\n\
         \x20 Panel None Visible (0.0, 0.0) 60.0×40.0\n\
         \x20 Panel None Visible (60.0, 0.0) 60.0×50.0\n\
         \x20 Label Label Visible (0.0, 50.0) 60.0×20.0\n\
         \x20 Panel None Visible (60.0, 50.0) 60.0×20.0\n",
        "a fill stretches to its row, the first fixed at 50; a fixed cell keeps its own"
    );
}

#[test]
fn a_grids_second_layout_does_nothing() {
    use crate::ui::Track;
    let (mut tree, root) = grid_root(
        vec![Track::Auto, Track::Fr(1.0)],
        200.0,
        2.0,
        &["ab", "c", "abcd", "e"],
    );
    let mut store = store();
    let first = tree.layout(VIEWPORT, &mut store);
    assert_eq!(first.roots_laid_out, 1);
    let laid = tree.dump_layout();
    let second = tree.layout(VIEWPORT, &mut store);
    assert_eq!(
        (
            second.roots_laid_out,
            second.nodes_laid_out,
            second.measure_calls
        ),
        (0, 0, 0)
    );
    assert_eq!(tree.dump_layout(), laid);
    // A changed cell relays the grid out to the same columns.
    let cell = tree.children(root)[1];
    tree.set_text(cell, "cc");
    assert_eq!(tree.layout(VIEWPORT, &mut store).roots_laid_out, 1);
    assert_eq!(
        tree.rect(cell).map(|rect| rect.min.x),
        Some(34.0),
        "after the auto column's 32 and the gap"
    );
}

#[test]
fn a_root_without_a_grid_builds_the_tree_it_built() {
    use crate::ui::Track;
    let (mut tree, column, ..) = case_a();
    let mut store = store();
    tree.resolve_styles();
    tree.prepare_text(column, 1.0, &mut store);
    let plain =
        crate::ui::layout::taffy::lay_out_root(&mut tree, column, VIEWPORT, 1.0, &mut store);
    assert_eq!(
        (plain.nodes, plain.taffy_nodes),
        (4, 5),
        "its widgets and the viewport, no more"
    );
    let (mut tree, root) = grid_root(
        vec![Track::Px(20.0), Track::Px(20.0)],
        100.0,
        0.0,
        &["a", "b", "c"],
    );
    tree.resolve_styles();
    tree.prepare_text(root, 1.0, &mut store);
    let gridded =
        crate::ui::layout::taffy::lay_out_root(&mut tree, root, VIEWPORT, 1.0, &mut store);
    assert_eq!(
        (gridded.nodes, gridded.taffy_nodes),
        (4, 7),
        "and a grid's two synthetic rows"
    );
}

#[test]
fn a_node_with_a_control_takes_no_grid() {
    use crate::ui::{Grid, SliderRange, Track};
    let mut tree = UiTree::new();
    let root = tree.add_root(UiLayer::Game, LayoutStyle::column());
    let grid = || Some(Grid::new([Track::Auto]));
    let toggle = tree.toggle(root, false);
    let slider = tree.slider(root, SliderRange::new(0.0, 1.0), 0.5);
    let field = tree.text_field(root, "");
    let label = tree.label(root, "x");
    for refused in [toggle, slider, field, label] {
        assert!(!tree.set_grid(refused, grid()), "{:?}", tree.kind(refused));
        assert!(tree.grid(refused).is_none());
    }
    assert_eq!(tree.toggled(toggle), Some(false), "its control kept");
    let panel = tree.panel(root, LayoutStyle::column());
    assert!(tree.set_grid(panel, grid()));
    assert_eq!(
        tree.grid(panel).map(Grid::columns),
        Some(&[Track::Auto][..])
    );
    assert!(tree.set_grid(panel, None));
    assert!(tree.grid(panel).is_none());
}
