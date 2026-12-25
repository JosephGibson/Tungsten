use std::collections::HashMap;
use std::path::Path;

use glyphon::fontdb;
use tungsten_core::assets::ResolvedFontFamily;
use tungsten_core::text::{EllipsisAt, TextLayout, TextOverflow, TextSpan};

use super::super::{FontSource, TextSection, text_areas};
use super::*;

const LINE_HEIGHT: f32 = 18.0;
const LONG_LINE: &str = "a long line of words that runs far wider than its box";

fn font_bytes(relative: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/fonts")
        .join(relative);
    std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The shared manifest's faces, families and chain, with packaged fonts only.
fn engine() -> TextEngine {
    let mut engine = TextEngine::new(FontSource::Packaged);
    for (id, path) in [
        ("mono", "JetBrainsMono/static/JetBrainsMono-Regular.ttf"),
        ("sans", "Inter/static/Inter-Regular.ttf"),
        ("sans_bold", "Inter/static/Inter-Bold.ttf"),
    ] {
        engine.load_font(id, font_bytes(path));
    }
    let families: HashMap<String, ResolvedFontFamily> = [
        ("sans", vec!["sans".to_string(), "sans_bold".to_string()]),
        ("mono", vec!["mono".to_string()]),
    ]
    .into_iter()
    .map(|(id, faces)| (id.to_string(), ResolvedFontFamily::new(faces)))
    .collect();
    engine.set_font_families(&families, &["sans".to_string(), "mono".to_string()]);
    engine
}

fn mono() -> TextStyle {
    TextStyle::new("mono", 14.0, LINE_HEIGHT)
}

fn node_with(engine: &mut TextEngine, text: &str, style: &TextStyle) -> TextNodeId {
    let node = engine.create_node();
    engine.set_text(node, &StyledText::from(text), style);
    node
}

fn max_width(engine: &mut TextEngine, text: &str, style: &TextStyle) -> f32 {
    let node = node_with(engine, text, style);
    engine.measure(node, None, MeasureWidth::MaxContent).size.x
}

/// Glyph, face, x, y and advance of every glyph in a node's buffer.
fn node_glyphs(engine: &TextEngine, node: TextNodeId) -> Vec<(u16, fontdb::ID, f32, f32, f32)> {
    let current = engine.nodes.slot(node).unwrap().node.as_ref().unwrap();
    current
        .buffer
        .layout_runs()
        .flat_map(|run| {
            run.glyphs
                .iter()
                .map(|g| (g.glyph_id, g.font_id, g.x, run.line_y, g.w))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn ellipsis_glyph(engine: &mut TextEngine) -> u16 {
    let node = node_with(engine, "\u{2026}", &mono());
    engine.commit_layout(node, Vec2::new(100.0, 100.0));
    node_glyphs(engine, node)[0].0
}

fn assert_close(actual: f32, expected: f32, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-3,
        "{what}: {actual} != {expected}"
    );
}

#[test]
fn min_content_follows_the_wrap_mode() {
    let mut engine = engine();
    let bbbb = max_width(&mut engine, "bbbb", &mono());
    let glyph = max_width(&mut engine, "b", &mono());
    let whole = max_width(&mut engine, "aa bbbb c", &mono());
    for (wrap, expected) in [
        (TextWrap::Word, bbbb),
        (TextWrap::WordOrGlyph, bbbb),
        (TextWrap::Glyph, glyph),
        (TextWrap::None, whole),
    ] {
        let style = mono().with_layout(TextLayout::default().with_wrap(wrap));
        let node = node_with(&mut engine, "aa bbbb c", &style);
        let min = engine.measure(node, None, MeasureWidth::MinContent);
        assert_close(min.size.x, expected, &format!("{wrap:?}"));
    }
}

#[test]
fn max_content_is_the_unwrapped_width_in_every_mode() {
    let mut engine = engine();
    let whole = max_width(&mut engine, "aa bbbb c", &mono());
    for wrap in [
        TextWrap::Word,
        TextWrap::WordOrGlyph,
        TextWrap::Glyph,
        TextWrap::None,
    ] {
        let style = mono().with_layout(TextLayout::default().with_wrap(wrap));
        let node = node_with(&mut engine, "aa bbbb c", &style);
        let max = engine.measure(node, None, MeasureWidth::MaxContent);
        assert_close(max.size.x, whole, &format!("{wrap:?}"));
        assert_eq!(max.line_count, 1, "{wrap:?}");
    }
}

#[test]
fn a_definite_width_wraps_and_counts_lines() {
    let mut engine = engine();
    let node = node_with(&mut engine, LONG_LINE, &mono());
    let max = engine.measure(node, None, MeasureWidth::MaxContent);
    let width = max.size.x / 3.0;
    let wrapped = engine.measure(node, None, MeasureWidth::Definite(width));
    assert!(wrapped.line_count >= 3, "{} lines", wrapped.line_count);
    assert!(wrapped.size.x <= width);
    assert_close(
        wrapped.size.y,
        LINE_HEIGHT * wrapped.line_count as f32,
        "height",
    );
}

#[test]
fn known_width_wins_over_available() {
    let mut engine = engine();
    let node = node_with(&mut engine, LONG_LINE, &mono());
    let known = engine.measure(node, Some(120.0), MeasureWidth::MaxContent);
    let definite = engine.measure(node, None, MeasureWidth::Definite(120.0));
    assert_eq!(known, definite);
    assert!(known.line_count > 1);
}

#[test]
fn empty_text_measures_one_line_height() {
    let mut engine = engine();
    let node = node_with(&mut engine, "", &mono());
    for width in [
        MeasureWidth::MinContent,
        MeasureWidth::MaxContent,
        MeasureWidth::Definite(50.0),
    ] {
        let metrics = engine.measure(node, None, width);
        assert_eq!(metrics.size.x, 0.0, "{width:?}");
        assert_close(metrics.size.y, LINE_HEIGHT, &format!("{width:?}"));
        assert_eq!(metrics.line_count, 1, "{width:?}");
    }
}

#[test]
fn a_line_height_that_is_not_positive_lays_out_at_the_default_ratio() {
    // cosmic-text's buffers assert a non-zero line height; a style can still
    // carry one, from code or an override: on a node's first text and on a
    // restyle.
    let default = 14.0 * 1.25;
    for line_height in [0.0, -4.0, f32::NAN] {
        let mut engine = engine();
        let odd = TextStyle::new("mono", 14.0, line_height);
        let fresh = node_with(&mut engine, "fresh", &odd);
        let restyled = node_with(&mut engine, "restyled", &mono());
        engine.commit_layout(restyled, Vec2::new(200.0, 100.0));
        engine.set_text(restyled, &StyledText::from("restyled"), &odd);
        for node in [fresh, restyled] {
            let metrics = engine.commit_layout(node, Vec2::new(200.0, 100.0));
            assert_eq!(metrics.line_count, 1, "{line_height}");
            assert_close(metrics.size.y, default, &format!("{line_height}"));
        }
        let empty = node_with(&mut engine, "", &odd);
        let metrics = engine.measure(empty, None, MeasureWidth::MaxContent);
        assert_close(metrics.size.y, default, &format!("empty {line_height}"));
    }
}

#[test]
fn repeated_measures_and_equal_text_do_no_work() {
    let mut engine = engine();
    let node = node_with(&mut engine, LONG_LINE, &mono());
    let first = engine.measure(node, None, MeasureWidth::Definite(100.0));
    let (shapes, layouts) = (engine.nodes.shapes, engine.nodes.layouts);
    assert_eq!(
        engine.measure(node, None, MeasureWidth::Definite(100.0)),
        first
    );
    assert_eq!(engine.nodes.layouts, layouts, "same width");

    engine.set_text(node, &StyledText::from(LONG_LINE), &mono());
    assert_eq!(
        engine.measure(node, None, MeasureWidth::Definite(100.0)),
        first
    );
    assert_eq!(engine.nodes.shapes, shapes, "equal set_text");
    assert_eq!(engine.nodes.layouts, layouts, "equal set_text");

    // Min- and max-content are cached too, and probing never reshapes.
    engine.measure(node, None, MeasureWidth::MinContent);
    engine.measure(node, None, MeasureWidth::MaxContent);
    let layouts = engine.nodes.layouts;
    engine.measure(node, None, MeasureWidth::MinContent);
    engine.measure(node, None, MeasureWidth::MaxContent);
    assert_eq!(engine.nodes.layouts, layouts, "cached probes");
    assert_eq!(engine.nodes.shapes, shapes, "probes");
}

#[test]
fn font_reload_reshapes_at_the_next_measure() {
    let mut engine = engine();
    let node = node_with(&mut engine, LONG_LINE, &mono());
    engine.measure(node, None, MeasureWidth::MaxContent);
    let shapes = engine.nodes.shapes;
    let before = engine.font_epoch();

    engine.reload_font(
        "mono",
        font_bytes("JetBrainsMono/static/JetBrainsMono-Regular.ttf"),
    );
    let after = engine.font_epoch();
    assert!(after > before);
    let metrics = engine.measure(node, None, MeasureWidth::MaxContent);
    assert_eq!(engine.nodes.shapes, shapes + 1);
    assert!(metrics.size.x > 0.0);
    let current = engine.nodes.slot(node).unwrap().node.as_ref().unwrap();
    assert_eq!(current.shaped, Some(after));
}

#[test]
fn commit_after_probes_leaves_the_committed_width() {
    let mut engine = engine();
    let node = node_with(&mut engine, LONG_LINE, &mono());
    engine.measure(node, None, MeasureWidth::MinContent);
    engine.measure(node, None, MeasureWidth::MaxContent);
    let committed = engine.commit_layout(node, Vec2::new(150.0, 200.0));
    let current = engine.nodes.slot(node).unwrap().node.as_ref().unwrap();
    assert_eq!(current.buffer.size(), (Some(150.0), Some(200.0)));
    assert_eq!(engine.committed(node), Some(committed));
    assert!(committed.size.x <= 150.0);

    // A cached probe leaves the buffer alone; a new width moves it off the
    // committed layout.
    engine.measure(node, None, MeasureWidth::MaxContent);
    assert_eq!(engine.committed(node), Some(committed));
    engine.measure(node, None, MeasureWidth::Definite(90.0));
    assert_eq!(engine.committed(node), None);
}

#[test]
fn a_removed_node_measures_zero_and_its_slot_gets_a_new_generation() {
    let mut engine = engine();
    let removed = node_with(&mut engine, "gone", &mono());
    assert!(
        engine
            .measure(removed, None, MeasureWidth::MaxContent)
            .size
            .x
            > 0.0
    );
    let spare = engine.spare.len();
    engine.remove_node(removed);
    assert_eq!(engine.spare.len(), spare + 1, "the buffer is spare");

    assert_eq!(
        engine.measure(removed, None, MeasureWidth::MaxContent),
        TextMetrics::default()
    );
    assert_eq!(
        engine.commit_layout(removed, Vec2::new(10.0, 10.0)),
        TextMetrics::default()
    );
    let reused = engine.create_node();
    assert_eq!(reused.index(), removed.index());
    assert_ne!(reused, removed);
    // A node without text measures zero too.
    assert_eq!(
        engine.measure(reused, None, MeasureWidth::MaxContent),
        TextMetrics::default()
    );
}

#[test]
fn a_node_lays_out_like_a_section() {
    let mut engine = engine();
    let text = "0042 f000150 deadbeef 0badc0de wraps here";
    let node = node_with(&mut engine, text, &mono());
    engine.commit_layout(node, Vec2::new(200.0, 400.0));
    let from_node = node_glyphs(&engine, node);

    let section = TextSection {
        content: text.to_string(),
        font_id: "mono".to_string(),
        font_size: 14.0,
        line_height: LINE_HEIGHT,
        bounds: Some([200.0, 400.0]),
        ..Default::default()
    };
    assert!(engine.update(&[section], 1920, 1080));
    let from_section: Vec<_> = text_areas(&engine.prepared, &engine.buffers)
        .flat_map(|area| {
            area.buffer
                .layout_runs()
                .flat_map(|run| {
                    run.glyphs
                        .iter()
                        .map(|g| (g.glyph_id, g.font_id, g.x, run.line_y, g.w))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(from_node.len() > 10);
    assert_eq!(from_node, from_section);
}

#[test]
fn a_bold_span_shapes_from_the_bold_face() {
    let mut engine = engine();
    let regular = engine.font_attrs["sans"].face_ids[0];
    let bold = engine.font_attrs["sans_bold"].face_ids[0];
    let node = engine.create_node();
    let text = StyledText {
        spans: vec![
            TextSpan::new("light "),
            TextSpan::new("bold").with_weight(700),
        ],
    };
    engine.set_text(node, &text, &TextStyle::new("sans", 16.0, 20.0));
    engine.commit_layout(node, Vec2::new(400.0, 40.0));
    let faces: Vec<fontdb::ID> = node_glyphs(&engine, node)
        .into_iter()
        .map(|g| g.1)
        .collect();
    assert_eq!(faces.len(), "light bold".len());
    assert!(faces[..6].iter().all(|&face| face == regular), "{faces:?}");
    assert!(faces[6..].iter().all(|&face| face == bold), "{faces:?}");
}

#[test]
fn an_ellipsis_without_a_line_limit_measures_every_line_and_commits_to_the_box() {
    let mut engine = engine();
    let ellipsis = ellipsis_glyph(&mut engine);
    let style = mono().with_layout(TextLayout::default().with_overflow(TextOverflow::Ellipsis {
        at: EllipsisAt::End,
        lines: None,
    }));
    let node = node_with(&mut engine, LONG_LINE, &style);
    let measured = engine.measure(node, None, MeasureWidth::Definite(120.0));
    assert!(measured.line_count > 1, "{} lines", measured.line_count);

    let committed = engine.commit_layout(node, Vec2::new(120.0, LINE_HEIGHT));
    assert_eq!(committed.line_count, 1);
    assert_eq!(
        node_glyphs(&engine, node).last().map(|g| g.0),
        Some(ellipsis)
    );
}

#[test]
fn the_engine_and_the_facade_are_node_stores() {
    let mut engine = engine();
    let style = mono();

    // Through the engine itself.
    let direct = {
        let store: &mut dyn TextNodeStore = &mut engine;
        let node = store.create_node();
        store.set_text(node, &StyledText::from("abc"), &style);
        let metrics = store.commit_layout(node, Vec2::new(200.0, LINE_HEIGHT));
        assert_eq!(metrics.line_count, 1);
        assert_eq!(store.committed(node), Some(metrics));
        node
    };
    assert_eq!(engine.committed(direct).map(|m| m.line_count), Some(1));

    // Through the lent facade: every call reaches the engine.
    let epoch = engine.font_epoch();
    let (node, metrics) = {
        let mut facade = TextNodes::new(&mut engine);
        let store: &mut dyn TextNodeStore = &mut facade;
        assert_eq!(store.font_epoch(), epoch);
        let node = store.create_node();
        store.set_text(node, &StyledText::from(LONG_LINE), &style);
        let measured = store.measure(node, None, MeasureWidth::Definite(120.0));
        assert!(measured.line_count > 1);
        let metrics = store.commit_layout(node, Vec2::new(120.0, 400.0));
        assert_eq!(metrics.line_count, measured.line_count);
        assert_eq!(store.committed(node), Some(metrics));
        (node, metrics)
    };
    assert_eq!(engine.committed(node), Some(metrics));
    assert_ne!(node, direct);

    {
        let mut facade = TextNodes::new(&mut engine);
        let store: &mut dyn TextNodeStore = &mut facade;
        store.remove_node(node);
        assert_eq!(store.committed(node), None);
    }
    assert_eq!(
        engine.measure(node, None, MeasureWidth::MaxContent),
        TextMetrics::default()
    );
    assert_eq!(engine.committed(direct).map(|m| m.line_count), Some(1));
}

#[test]
fn a_nodes_revision_moves_on_changed_text_and_on_commits_only() {
    let mut engine = engine();
    let node = engine.create_node();
    assert_eq!(engine.node_revision(node), None, "no text yet");
    let style = TextStyle::new("sans", 16.0, LINE_HEIGHT);
    engine.set_text(node, &StyledText::from("one"), &style);
    assert_eq!(engine.node_revision(node), Some(0));
    engine.set_text(node, &StyledText::from("one"), &style);
    assert_eq!(
        engine.node_revision(node),
        Some(0),
        "equal text is not a change"
    );
    engine.set_text(node, &StyledText::from("two"), &style);
    assert_eq!(engine.node_revision(node), Some(1));
    engine.commit_layout(node, Vec2::new(100.0, LINE_HEIGHT));
    assert_eq!(engine.node_revision(node), Some(2));
    engine.measure(node, None, MeasureWidth::MaxContent);
    assert_eq!(
        engine.node_revision(node),
        Some(2),
        "a measure moves nothing"
    );
    engine.commit_layout(node, Vec2::new(100.0, LINE_HEIGHT));
    assert_eq!(engine.node_revision(node), Some(3), "every commit counts");
    engine.remove_node(node);
    assert_eq!(engine.node_revision(node), None);
}

#[test]
fn the_style_colour_is_not_baked_into_glyphs_and_a_span_colour_is() {
    let mut engine = engine();
    let mut style = mono();
    style.color = [10, 20, 30, 255];
    let node = node_with(&mut engine, "plain", &style);
    engine.measure(node, None, MeasureWidth::MaxContent);
    let colours = |engine: &TextEngine, node| -> Vec<Option<glyphon::Color>> {
        let current = engine.nodes.slot(node).unwrap().node.as_ref().unwrap();
        current
            .buffer
            .layout_runs()
            .flat_map(|run| run.glyphs.iter().map(|g| g.color_opt).collect::<Vec<_>>())
            .collect()
    };
    let plain = colours(&engine, node);
    assert!(!plain.is_empty());
    assert!(
        plain.iter().all(Option::is_none),
        "glyphs take the area's default colour (M56)"
    );

    let mut red = TextSpan::new("red");
    red.color = Some([255, 0, 0, 255]);
    let text = StyledText {
        spans: vec![red, TextSpan::new("rest")],
    };
    let mixed = engine.create_node();
    engine.set_text(mixed, &text, &style);
    engine.measure(mixed, None, MeasureWidth::MaxContent);
    let colours = colours(&engine, mixed);
    assert_eq!(colours.len(), 7);
    assert!(
        colours[..3]
            .iter()
            .all(|c| *c == Some(glyphon::Color::rgba(255, 0, 0, 255)))
    );
    assert!(colours[3..].iter().all(Option::is_none));
}

#[test]
fn a_coloured_span_outlines_in_the_outline_colour() {
    let mut engine = engine();
    let style = mono();
    let mut red = TextSpan::new("red");
    red.color = Some([255, 0, 0, 255]);
    let text = StyledText {
        spans: vec![red, TextSpan::new("rest")],
    };
    let node = engine.create_node();
    engine.set_text(node, &text, &style);
    engine.commit_layout(node, Vec2::new(200.0, LINE_HEIGHT));
    let colours = |buffer: &glyphon::Buffer| -> Vec<Option<glyphon::Color>> {
        buffer
            .layout_runs()
            .flat_map(|run| run.glyphs.iter().map(|g| g.color_opt).collect::<Vec<_>>())
            .collect()
    };

    // Before a pass readies it, the plain view draws nothing.
    let nodes = NodeAreas::new(&engine.nodes, engine.epoch);
    assert!(nodes.area(node.plain()).is_none());
    engine.prepare_plain([node.plain()]);
    let nodes = NodeAreas::new(&engine.nodes, engine.epoch);
    let (own, revision) = nodes.area(node).expect("committed");
    let (plain, plain_revision) = nodes.area(node.plain()).expect("readied");
    assert_eq!(revision, plain_revision, "one node, one revision");
    assert!(colours(own).contains(&Some(glyphon::Color::rgba(255, 0, 0, 255))));
    let plain_colours = colours(plain);
    assert_eq!(plain_colours.len(), colours(own).len(), "the same glyphs");
    assert!(
        plain_colours.iter().all(Option::is_none),
        "every glyph takes the copy's colour"
    );

    // A node with no coloured span draws its own buffer as its plain view,
    // and a pass that names no plain view drops the buffers.
    let uncoloured = node_with(&mut engine, "plain", &style);
    engine.commit_layout(uncoloured, Vec2::new(200.0, LINE_HEIGHT));
    engine.prepare_plain([uncoloured.plain()]);
    let nodes = NodeAreas::new(&engine.nodes, engine.epoch);
    let (own, _) = nodes.area(uncoloured).expect("committed");
    let (plain, _) = nodes.area(uncoloured.plain()).expect("its own buffer");
    assert!(std::ptr::eq(own, plain));
    assert!(nodes.area(node.plain()).is_none(), "dropped once unnamed");
    assert!(!engine.nodes.plain_held, "nothing held after the sweep");
}

// Sexton's step 8f: how far a face reaches under its last line.

#[test]
fn a_low_lines_overhang_is_its_faces_reach() {
    let mut engine = engine();
    let mut commit = |text: &str, line_height: f32, height: f32| {
        let style = TextStyle::new("sans", 16.0, line_height);
        let node = node_with(&mut engine, text, &style);
        // As layout does: measured with no height first.
        let measured = engine.measure(node, None, MeasureWidth::MaxContent);
        let laid = engine.commit_layout(node, Vec2::new(200.0, height));
        (measured, laid)
    };
    // Inter's ascent and descent at 16 are 19.36: 2.68 past a line of 14
    // each way, and inside one of 20.
    let (measured, laid) = commit("gypsy", 14.0, 14.0);
    assert_close(laid.overhang, 2.6797, "a low line");
    assert_eq!((measured.overhang, measured.size.y), (laid.overhang, 14.0));
    assert_eq!(commit("gypsy", 20.0, 20.0).1.overhang, 0.0, "a high one");
    assert_close(
        commit("a\ngypsy", 14.0, 28.0).1.overhang,
        2.6797,
        "the last",
    );
    assert_eq!(commit("", 14.0, 14.0).1.overhang, 0.0, "no glyph");
    // A dash the sans face lacks is the mono's, 21.12 high: low on 20.
    assert_close(
        commit("\u{2500}", 20.0, 20.0).1.overhang,
        0.56,
        "its fallback's",
    );
    // Lines the box cuts off: the size that is left fits it, but the last
    // line drawn is not the text's last, whichever of them is low.
    for (text, lines, last) in [("\u{2500}\ntwo", 2, 0.0), ("one\ntwo\n\u{2500}", 3, 0.56)] {
        let (measured, laid) = commit(text, 20.0, 20.0);
        assert_eq!(measured.line_count, lines);
        assert_close(measured.overhang, last, text);
        assert_eq!((laid.line_count, laid.size.y), (1, 20.0), "{text}");
        assert_eq!(laid.overhang, 0.0, "{text}");
    }
}
