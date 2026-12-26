use std::collections::BTreeSet;

use super::*;

fn read(json: &str) -> ScreenFile {
    ScreenFile::from_json(json).unwrap_or_else(|e| panic!("{json}: {e}"))
}

fn error(json: &str) -> ScreenError {
    match ScreenFile::from_json(json) {
        Ok(file) => panic!("{json} read as {file:?}"),
        Err(error) => error,
    }
}

/// A file whose screen card holds `children`.
fn screen(children: &str) -> String {
    format!(
        r#"{{"version": 1, "root": {{"kind": "screen", "width": 260, "children": [{children}]}}}}"#
    )
}

/// The names serde lists after "expected" in `message`.
fn expected(message: &str) -> BTreeSet<String> {
    let after = message
        .split_once("expected")
        .unwrap_or_else(|| panic!("no expected list in {message}"))
        .1;
    after
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_kind_reads_with_its_fields() {
    let file = read(
        r##"{
          "version": 1,
          "root": {
            "kind": "screen", "key": "menu", "width": "menu_width", "style": "body", "mono": true,
            "card": { "layout": { "max_width": "none", "align_items": "center", "gap": "spacing.lg" },
                      "overrides": { "background": "#00000000", "border_width": 0 } },
            "children": [
              { "kind": "group", "layout": { "direction": "row" }, "children": [
                { "kind": "label", "text": "A" } ] },
              { "kind": "row", "children": [ { "kind": "note", "text": "B" } ] },
              { "kind": "column", "children": [ { "kind": "small", "bind": { "text": "age" } } ] },
              { "kind": "panel", "overrides": { "border": "accent" }, "children": [] },
              { "kind": "scroll", "key": "list", "layout": { "height": 120 }, "children": [
                { "kind": "label", "text": "C" } ] },
              { "kind": "heading", "text": "Paused", "centred": true },
              { "kind": "display", "text": "YOU DIED", "style": "died",
                "overrides": { "text": { "color": "#a01818", "letter_spacing": 0.3 } } },
              { "kind": "prompt", "template": "{action:state_pause} Pause" },
              { "kind": "button", "key": "save", "text": "Save", "danger": true,
                "bind": { "enabled": "saving_on", "visible": "shown" }, "on": { "action": "save" },
                "layout": { "padding": { "x": "button_padding_x", "y": 6 }, "align_self": "end" },
                "children": [ { "kind": "small", "text": "now" } ] },
              { "kind": "choice_row", "key": "mode", "caption": "Window mode", "bind": { "text": "mode" },
                "on": "pop" },
              { "kind": "toggle_row", "key": "vsync", "caption": "VSync", "bind": { "value": "vsync" },
                "on": { "setting": "vsync" } },
              { "kind": "slider_row", "key": "master", "caption": "Master",
                "range": { "min": 0, "max": 1, "step": 0.05 }, "readout": "master_text",
                "on": { "setting": "master_volume" } },
              { "kind": "tab_rail", "tabs": [ { "key": "display", "caption": "Display" },
                                               { "key": "audio", "caption": "Audio" } ],
                "bind": { "value": "tab" } },
              { "kind": "meter", "width": 120, "height": "spacing.sm", "color": "danger",
                "bind": { "fill": "health" } },
              { "kind": "mount", "key": "cards", "mount": "difficulty_cards" },
              { "kind": "repeat", "key": "slots", "rows": "slots",
                "row": { "kind": "button", "field": "name", "on": { "push": "confirm" },
                         "children": [ { "kind": "note", "key": "age", "field": "age" } ] } },
              { "kind": "include", "screen": "rail", "layout": { "height": 60 } }
            ],
            "over": [
              { "kind": "column", "layout": { "anchor": { "corner": "bottom_start",
                                                          "offset": ["spacing.lg", 24] },
                                              "width": "50%", "min_height": 10 },
                "children": [ { "kind": "small", "text": "Version 1" } ] }
            ]
          }
        }"##,
    );
    assert_eq!(file.version, SCREEN_VERSION);
    assert_eq!(file.root.kind, Kind::Screen);
    assert_eq!(file.root.children.len(), 17);
    assert_eq!(file.root.over.len(), 1);
    assert_eq!(
        file.keys(),
        [
            "menu", "list", "save", "mode", "vsync", "master", "display", "audio", "cards", "slots"
        ]
    );
    let uses = file.uses();
    let set = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(uses.text, set(&["age", "mode", "master_text"]));
    assert_eq!(uses.value, set(&["vsync", "tab"]));
    assert_eq!(uses.fill, set(&["health"]));
    assert_eq!(uses.visible, set(&["shown"]));
    assert_eq!(uses.enabled, set(&["saving_on"]));
    assert_eq!(uses.rows, set(&["slots"]));
    assert_eq!(uses.mounts, set(&["difficulty_cards"]));
    assert_eq!(uses.actions, set(&["save"]));
    assert_eq!(uses.styles, set(&["body", "died"]));
    assert_eq!(uses.sizes, set(&["menu_width", "button_padding_x"]));
    assert_eq!(uses.screens, set(&["confirm", "rail"]));

    let bare = read(
        r#"{"version": 1, "root": {"kind": "root", "layer": "game_popup", "modal": true,
            "layout": {"width": "100%", "height": "100%", "justify_content": "center"},
            "children": [{"kind": "panel", "key": "band"}]}}"#,
    );
    assert_eq!(bare.root.kind, Kind::Root);
    assert_eq!(bare.root.layer, Some(LayerName::GamePopup));
    assert!(bare.root.modal);
    assert_eq!(bare.data_screen_refusal(), None);
    assert_eq!(file.data_screen_refusal(), None);
    let hud = read(r#"{"version": 1, "root": {"kind": "root", "layer": "game"}}"#);
    assert!(hud.data_screen_refusal().is_some());
}

#[test]
fn an_unknown_field_names_its_path() {
    let error = error(&screen(
        r#"{"kind": "label", "text": "a"}, {"kind": "label", "text": "b"},
           {"kind": "button", "captoin": "Save"}"#,
    ));
    assert_eq!(error.field, "root.children[2].captoin");
    assert!(
        error.message.starts_with("unknown field `captoin`"),
        "{error}"
    );

    // A field another kind takes names its path too, set to its default
    // or not.
    let error = error_of(&screen(r#"{"kind": "label", "text": "a", "children": []}"#));
    assert_eq!(error.field, "root.children[0].children");
    assert_eq!(error.message, "a label takes no children");
    let error = error_of(&screen(
        r#"{"kind": "label", "text": "a", "centred": false}"#,
    ));
    assert_eq!(error.field, "root.children[0].centred");

    // A value of the wrong form names its field.
    let error = error_of(&screen(
        r#"{"kind": "group", "layout": {"gap": "spacing.xxl"}}"#,
    ));
    assert_eq!(error.field, "root.children[0].layout.gap");
    let error = error_of(&screen(
        r#"{"kind": "group", "layout": {"padding": {"lft": 4}}}"#,
    ));
    assert_eq!(error.field, "root.children[0].layout.padding.lft");
    let error = error_of(&screen(
        r#"{"kind": "button", "text": "a", "on": {"setting": "gamma"}}"#,
    ));
    assert_eq!(error.field, "root.children[0].on.setting");
}

fn error_of(json: &str) -> ScreenError {
    error(json)
}

#[test]
fn a_version_other_than_1_fails_before_the_rest() {
    let error = error(r#"{"version": 2, "root": {"kind": "screen", "widht": 1}}"#);
    assert_eq!(error.field, "version");
    assert_eq!(
        error.message,
        "version 2 is not supported; this engine reads version 1"
    );
    let missing = error_of(r#"{"root": {"kind": "screen", "width": 1}}"#);
    assert_eq!(missing.field, "version");
    assert_eq!(error_of("[1]").message, "a screen file is a JSON object");
    assert!(error_of("{").message.starts_with("not JSON"));
}

#[test]
fn a_node_with_two_text_sources_fails() {
    let error = error(&screen(
        r#"{"kind": "label", "text": "a", "bind": {"text": "b"}}"#,
    ));
    assert_eq!(error.field, "root.children[0].text");
    assert_eq!(
        error.message,
        "a label takes exactly one of text, bind.text and field"
    );
    let none = error_of(&screen(r#"{"kind": "button", "key": "go"}"#));
    assert_eq!(none.field, "root.children[0].text");
    // A choice row's value is optional, one source at most.
    read(&screen(r#"{"kind": "choice_row", "caption": "Mode"}"#));
    let two = error_of(&screen(
        r#"{"kind": "choice_row", "caption": "Mode", "text": "a", "bind": {"text": "b"}}"#,
    ));
    assert_eq!(
        two.message,
        "a choice_row takes at most one of text, bind.text and field"
    );
}

#[test]
fn a_key_twice_in_a_file_fails() {
    let error = error(&screen(
        r#"{"kind": "button", "key": "save", "text": "Save"},
           {"kind": "group", "children": [{"kind": "button", "key": "save", "text": "Again"}]}"#,
    ));
    assert_eq!(error.field, "root.children[1].children[0].key");
    assert_eq!(error.message, "key 'save' is used twice in this file");
    // A tab's key is a file key.
    let tab = error_of(&screen(
        r#"{"kind": "button", "key": "audio", "text": "a"},
           {"kind": "tab_rail", "tabs": [{"key": "audio", "caption": "Audio"}]}"#,
    ));
    assert_eq!(tab.field, "root.children[1].tabs[0].key");
}

#[test]
fn a_key_twice_in_a_repeat_row_fails() {
    let error = error(&screen(
        r#"{"kind": "repeat", "key": "slots", "rows": "slots", "row": {"kind": "row", "children": [
              {"kind": "button", "key": "load", "field": "name"},
              {"kind": "button", "key": "load", "text": "Load"}]}}"#,
    ));
    assert_eq!(error.field, "root.children[0].row.children[1].key");
    assert_eq!(
        error.message,
        "key 'load' is used twice in this repeat's row"
    );
    // A row's keys are its own: a file key may repeat one, and two repeats'
    // rows may share them.
    read(&screen(
        r#"{"kind": "button", "key": "load", "text": "Load"},
           {"kind": "repeat", "key": "a", "rows": "a", "row": {"kind": "button", "key": "load", "text": "x"}},
           {"kind": "repeat", "key": "b", "rows": "b", "row": {"kind": "button", "key": "load", "text": "y"}}"#,
    ));
    let nested = error_of(&screen(
        r#"{"kind": "repeat", "key": "a", "rows": "a", "row": {"kind": "column", "children": [
              {"kind": "repeat", "key": "b", "rows": "b", "row": {"kind": "label", "text": "x"}}]}}"#,
    ));
    assert_eq!(nested.field, "root.children[0].row.children[0].kind");
}

#[test]
fn a_key_with_a_slash_fails() {
    let error = error(&screen(
        r#"{"kind": "button", "key": "items/save", "text": "a"}"#,
    ));
    assert_eq!(error.field, "root.children[0].key");
    assert_eq!(
        error.message,
        "key 'items/save' holds a '/', which only the keys a repeat builds hold"
    );
    let empty = error_of(&screen(r#"{"kind": "button", "key": "", "text": "a"}"#));
    assert_eq!(empty.message, "a name is not empty");
}

#[test]
fn a_field_outside_a_repeat_row_fails() {
    let error = error(&screen(r#"{"kind": "label", "field": "name"}"#));
    assert_eq!(error.field, "root.children[0].field");
    assert_eq!(error.message, "a field is read only inside a repeat's row");
}

#[test]
fn a_repeats_row_takes_its_state_by_field() {
    let file = read(&screen(
        r#"{"kind": "repeat", "key": "slots", "rows": "slots", "row": {"kind": "button", "field": "name",
             "style_field": "style", "enabled_field": "on", "visible_field": "seen", "name_field": "said",
             "children": [{"kind": "image", "sprite": "gem", "visible_field": "new"}]}}"#,
    ));
    let canonical = file.to_canonical();
    assert_eq!(read(&canonical).to_canonical(), canonical, "it reads back");
    let row = |node: &str| {
        format!(r#"{{"kind": "repeat", "key": "slots", "rows": "slots", "row": {node}}}"#)
    };
    let outside = |field: &str| format!(r#"{{"kind": "label", "text": "A", "{field}": "x"}}"#);
    for (json, field, why) in [
        (
            outside("style_field"),
            "style_field",
            "style_field is read only inside a repeat's row",
        ),
        (
            outside("enabled_field"),
            "enabled_field",
            "enabled_field is read only inside a repeat's row",
        ),
        (
            outside("visible_field"),
            "visible_field",
            "visible_field is read only inside a repeat's row",
        ),
        (
            outside("name_field"),
            "name_field",
            "name_field is read only inside a repeat's row",
        ),
        (
            row(r#"{"kind": "label", "text": "A", "name_field": ""}"#),
            "row.name_field",
            "a name is not empty",
        ),
        (
            row(
                r#"{"kind": "label", "text": "A", "enabled_field": "on", "bind": {"enabled": "on"}}"#,
            ),
            "row.enabled_field",
            "a node takes enabled_field or bind.enabled, not both",
        ),
        (
            row(
                r#"{"kind": "label", "text": "A", "visible_field": "on", "bind": {"visible": "on"}}"#,
            ),
            "row.visible_field",
            "a node takes visible_field or bind.visible, not both",
        ),
        (
            row(r#"{"kind": "image", "field": "icon", "visible_field": "seen"}"#),
            "row.visible_field",
            "an empty name hides an image whose sprite is a field or a binding",
        ),
    ] {
        let error = error(&screen(&json));
        assert_eq!(error.field, format!("root.children[0].{field}"), "{json}");
        assert_eq!(error.message, why, "{json}");
    }
}

#[test]
fn a_node_names_its_look_and_a_rail_its_open_tabs() {
    let file = read(&screen(
        r#"{"kind": "button", "key": "go", "text": "Go", "look": "menu"},
           {"kind": "panel", "look": "glass", "bind": {"look": "glass_now"}},
           {"kind": "tab_rail", "look": "tab", "chosen": "tab_open", "bind": {"value": "tab"},
            "tabs": [{"key": "a", "caption": "A"}]},
           {"kind": "repeat", "key": "saves", "rows": "saves",
            "row": {"kind": "button", "field": "name", "look": "slip", "look_field": "look"}}"#,
    ));
    let canonical = file.to_canonical();
    assert_eq!(read(&canonical).to_canonical(), canonical, "it reads back");
    let set = |names: &[&str]| -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    };
    let uses = file.uses();
    assert_eq!(uses.look, set(&["glass_now"]));
    assert_eq!(
        uses.looks,
        set(&["glass", "menu", "slip", "tab", "tab_open"])
    );
    let known = ScreenNames {
        look: set(&[]),
        looks: set(&["glass", "menu", "tab"]),
        ..uses
    };
    let issues: Vec<(String, String)> = file
        .check(&known)
        .into_iter()
        .map(|issue| (issue.field, issue.message))
        .collect();
    let expected = [
        ("root.children[1].bind.look", "no look binding 'glass_now'"),
        ("root.children[2].chosen", "no look 'tab_open'"),
        ("root.children[3].row.look", "no look 'slip'"),
    ]
    .map(|(field, message)| (field.to_owned(), message.to_owned()));
    assert_eq!(issues, expected);

    let rail = |more: &str| {
        format!(r#"{{"kind": "tab_rail", "tabs": [{{"key": "a", "caption": "A"}}], {more}}}"#)
    };
    let row = |node: &str| {
        format!(r#"{{"kind": "repeat", "key": "saves", "rows": "saves", "row": {node}}}"#)
    };
    for (json, field, why) in [
        (
            r#"{"kind": "label", "text": "A", "look_field": "look"}"#.to_owned(),
            "look_field",
            "look_field is read only inside a repeat's row",
        ),
        (
            row(
                r#"{"kind": "label", "text": "A", "look_field": "look", "bind": {"look": "worn"}}"#,
            ),
            "row.look_field",
            "a node takes look_field or bind.look, not both",
        ),
        (
            row(&rail(r#""look_field": "look""#)),
            "row.look_field",
            "a tab_rail's look and chosen are its tabs'",
        ),
        (
            rail(r#""bind": {"look": "worn"}"#),
            "bind.look",
            "a tab_rail takes no look binding",
        ),
        (
            rail(r#""chosen": "tab_open""#),
            "chosen",
            "bind.value says which tab is open",
        ),
        (
            r#"{"kind": "button", "text": "A", "chosen": "open"}"#.to_owned(),
            "chosen",
            "a button takes no chosen",
        ),
        (
            r#"{"kind": "button", "text": "A", "look": ""}"#.to_owned(),
            "look",
            "a name is not empty",
        ),
    ] {
        let error = error(&screen(&json));
        assert_eq!(error.field, format!("root.children[0].{field}"), "{json}");
        assert_eq!(error.message, why, "{json}");
    }

    // A screen's root is its scrim; a bare root wears one.
    let root = |fields: &str| format!(r#"{{"version": 1, "root": {{{fields}}}}}"#);
    for (more, field, why) in [
        (r#""look": "glass""#, "root.look", "a screen takes no look"),
        (
            r#""bind": {"look": "worn"}"#,
            "root.bind.look",
            "a screen takes no look binding",
        ),
    ] {
        let error = error(&root(&format!(r#""kind": "screen", "width": 200, {more}"#)));
        assert_eq!((error.field.as_str(), error.message.as_str()), (field, why));
    }
    read(&root(
        r#""kind": "root", "layer": "game", "look": "glass", "bind": {"look": "worn"}"#,
    ));
}

#[test]
fn an_enter_is_held_to_a_move_that_can_run() {
    let file = read(&screen(
        r#"{"kind": "panel", "enter": {"from": [-14, 0], "fade": true, "secs": 0.2, "delay": 0.022}},
           {"kind": "label", "text": "A", "enter": {"fade": true, "secs": 1, "delay": 0}},
           {"kind": "repeat", "key": "slots", "rows": "slots", "row": {"kind": "button", "field": "name",
            "enter": {"from": [0, 8.5], "secs": 0.2, "stagger": 0.022}}}"#,
    ));
    assert!(file.has_enter());
    assert!(!read(&screen(r#"{"kind": "panel"}"#)).has_enter());
    let canonical = file.to_canonical();
    assert_eq!(read(&canonical), file, "it reads back");
    assert_eq!(canonical.matches("\"delay\"").count(), 1, "{canonical}");

    let label = |enter: &str| format!(r#"{{"kind": "label", "text": "A", "enter": {enter}}}"#);
    for (enter, field, why) in [
        (
            r#"{"secs": 0.2}"#,
            "enter",
            "an enter moves from an offset, fades or does both",
        ),
        (
            r#"{"from": [1e39, 0], "secs": 0.2}"#,
            "enter.from",
            "an offset is finite",
        ),
        (
            r#"{"fade": true, "secs": 0}"#,
            "enter.secs",
            "it takes a finite time above 0",
        ),
        (
            r#"{"fade": true, "secs": 0.2, "delay": -0.1}"#,
            "enter.delay",
            "it waits a finite time, at least 0",
        ),
        (
            r#"{"fade": true, "secs": 0.2, "stagger": 0.022}"#,
            "enter.stagger",
            "only the rows of a repeat are staggered",
        ),
        (r#"{"fade": true}"#, "enter", "missing field `secs`"),
    ] {
        let error = error(&screen(&label(enter)));
        assert_eq!(error.field, format!("root.children[0].{field}"), "{enter}");
        assert_eq!(error.message, why, "{enter}");
    }
    let error = error(
        r#"{"version": 1, "root": {"kind": "screen", "width": 1, "enter": {"fade": true, "secs": 1}}}"#,
    );
    assert_eq!(error.field, "root.enter");
    assert_eq!(error.message, "a screen takes no enter");
}

#[test]
fn a_question_is_asked_on_a_file_with_its_four_parts() {
    let parts = [
        r#"{"kind": "heading", "key": "question", "text": "?"}"#,
        r#"{"kind": "note", "key": "count", "text": "0"}"#,
        r#"{"kind": "button", "key": "yes", "text": "Yes"}"#,
        r#"{"kind": "group", "children": [{"kind": "button", "key": "no", "text": "No"}]}"#,
    ];
    assert_eq!(read(&screen(&parts.join(", "))).question_refusal(), None);
    for (at, needs) in [
        "text keyed 'question'",
        "text keyed 'count'",
        "button keyed 'yes'",
        "button keyed 'no'",
    ]
    .into_iter()
    .enumerate()
    {
        let mut short = parts.to_vec();
        short.remove(at);
        let why = read(&screen(&short.join(", "))).question_refusal();
        let want = format!("a question's file needs a {needs}");
        assert_eq!(why, Some(want.clone()), "missing");
        // One of the wrong kind, or in a repeat's row, is none.
        let key = needs.split('\'').nth(1).unwrap();
        let odd = format!(r#"{{"kind": "panel", "key": "{key}"}}"#);
        short.push(&odd);
        let why = read(&screen(&short.join(", "))).question_refusal();
        assert_eq!(why, Some(want.clone()), "a panel");
        let row = format!(
            r#"{{"kind": "repeat", "key": "rows", "rows": "rows", "row": {{"kind": "group", "children": [{}]}}}}"#,
            parts[at]
        );
        *short.last_mut().unwrap() = &row;
        let why = read(&screen(&short.join(", "))).question_refusal();
        assert_eq!(why, Some(want), "in a row");
    }
    // An action of its own would never run, on an answer or beside them.
    for (at, acts) in [
        (
            4,
            r#"{"kind": "toggle_row", "key": "again", "caption": "Again", "on": {"action": "again"}}"#,
        ),
        (
            2,
            r#"{"kind": "button", "key": "yes", "text": "Yes", "on": "pop"}"#,
        ),
    ] {
        let mut more = parts.to_vec();
        more.truncate(at);
        more.push(acts);
        more.extend(parts.iter().skip(at + 1).copied());
        let why = read(&screen(&more.join(", "))).question_refusal();
        let want = format!("root.children[{at}].on: a question runs its two answers alone");
        assert_eq!(why, Some(want));
    }
    let hud = read(r#"{"version": 1, "root": {"kind": "root", "layer": "game"}}"#);
    assert_eq!(hud.question_refusal().as_deref(), hud.data_screen_refusal());
}

#[test]
fn a_repeat_of_cells_fills_whole_lines_of_its_grid() {
    let grid = |layout: &str, head: &str, row: &str| {
        format!(
            r#"{{"kind": "repeat", "key": "keys", "rows": "keys", "cells": true, "layout": {layout},
                 "children": [{head}], "row": {row}}}"#
        )
    };
    let two = r#"{"columns": ["auto", "1fr"]}"#;
    let label = r#"{"kind": "label", "text": "A"}"#;
    let cells = |count: usize| vec![label; count].join(", ");
    let group = |count: usize| format!(r#"{{"kind": "group", "children": [{}]}}"#, cells(count));
    // A row may take several lines, and a head none.
    for (head, row) in [(2, 2), (0, 4)] {
        let file = read(&screen(&grid(two, &cells(head), &group(row))));
        let canonical = file.to_canonical();
        assert!(canonical.contains(r#""cells": true"#), "{canonical}");
        assert_eq!(read(&canonical).to_canonical(), canonical, "it reads back");
    }
    let more = |field: &str| {
        format!(
            r#"{{"kind": "group", {field}, "children": [{}]}}"#,
            cells(2)
        )
    };
    for (json, field, why) in [
        (
            grid(r#"{"gap": 4}"#, "", &group(2)),
            "layout.columns",
            "a repeat of cells needs its grid's columns",
        ),
        (grid(two, "", label), "row.text", CELLS_ROW),
        (
            grid(two, "", r#"{"kind": "row", "children": []}"#),
            "row.kind",
            CELLS_ROW,
        ),
        (grid(two, "", &group(0)), "row.children", CELLS_ROW),
        (grid(two, "", &more(r#""key": "k""#)), "row.key", CELLS_ROW),
        (
            grid(two, "", &more(r#""drag": false"#)),
            "row.drag",
            CELLS_ROW,
        ),
        (
            grid(two, "", &more(r#""layout": {"gap": 1}"#)),
            "row.layout",
            CELLS_ROW,
        ),
        (
            grid(two, "", &group(3)),
            "row.children",
            "3 cells do not fill lines of 2 columns",
        ),
        (
            grid(two, label, &group(2)),
            "children",
            "1 cells do not fill lines of 2 columns",
        ),
        (
            grid(
                two,
                "",
                r#"{"kind": "group", "children": [{"kind": "label", "text": "A"},
                    {"kind": "small", "text": "new", "layout": {"anchor": {"corner": "top_end"}}}]}"#,
            ),
            "row.children[1].layout.anchor",
            "a cell lies in its grid; anchor what it holds",
        ),
    ] {
        let error = error(&screen(&json));
        assert_eq!(error.field, format!("root.children[0].{field}"), "{json}");
        assert_eq!(error.message, why, "{json}");
    }
}

#[test]
fn each_kind_needs_its_fields_and_sits_in_its_place() {
    for (children, field, message) in [
        (
            r#"{"kind": "display", "text": "a"}"#,
            "root.children[0].style",
            "a display needs its style",
        ),
        (
            r#"{"kind": "slider_row", "caption": "a"}"#,
            "root.children[0].range",
            "a slider_row needs its range",
        ),
        (
            r#"{"kind": "tab_rail", "tabs": []}"#,
            "root.children[0].tabs",
            "a tab_rail needs its tabs",
        ),
        (
            r#"{"kind": "meter", "width": 1}"#,
            "root.children[0].height",
            "a meter needs its height",
        ),
        (
            r#"{"kind": "repeat", "rows": "a", "row": {"kind": "label", "text": "a"}}"#,
            "root.children[0].key",
            "a repeat needs its key",
        ),
        (
            r#"{"kind": "screen", "width": 1}"#,
            "root.children[0].kind",
            "a screen is only a file's root",
        ),
        (
            r#"{"kind": "toggle_row", "caption": "a", "on": {"setting": "ui_scale"}}"#,
            "root.children[0].on.setting",
            "setting 'ui_scale' is written by a slider_row",
        ),
        (
            r#"{"kind": "label", "text": "a", "bind": {"value": "v"}}"#,
            "root.children[0].bind.value",
            "a label takes no value binding",
        ),
        (
            r#"{"kind": "slider_row", "caption": "a", "range": {"min": 1, "max": 1, "step": 1}}"#,
            "root.children[0].range",
            "min 1 is not below max 1",
        ),
        (
            r#"{"kind": "panel", "overrides": {"background": "accentt"}}"#,
            "root.children[0].overrides.background",
            "",
        ),
        (
            r#"{"kind": "label", "text": "a", "overrides": {"text": {"shrink": 0.5}}}"#,
            "root.children[0].overrides.text.shrink",
            "only a theme's named styles take shrink",
        ),
    ] {
        let error = error(&screen(children));
        assert_eq!(error.field, field, "{children}");
        if !message.is_empty() {
            assert_eq!(error.message, message, "{children}");
        }
    }
    let root = error_of(r#"{"version": 1, "root": {"kind": "label", "text": "a"}}"#);
    assert_eq!(
        (root.field.as_str(), root.message.as_str()),
        ("root.kind", "a file's root is a screen or a root")
    );
    let layer = error_of(r#"{"version": 1, "root": {"kind": "root"}}"#);
    assert_eq!(layer.field, "root.layer");
    let card = error_of(r#"{"version": 1, "root": {"kind": "root", "layer": "game", "card": {}}}"#);
    assert_eq!(card.field, "root.card");
}

#[test]
fn the_canonical_form_round_trips_and_is_idempotent() {
    let file = read(
        r##"{"root": {"children": [
              {"kind": "display", "text": "Ünïcode \"quoted\"", "style": "died",
               "overrides": {"text": {"letter_spacing": 0.3, "color": "#A01818FF", "size": 14.0,
                                      "overflow": {"ellipsis": {"at": "end"}}}}},
              {"kind": "slider_row", "caption": "Scale", "range": {"step": 0.25, "min": 0.5, "max": 2},
               "on": {"setting": "ui_scale"}, "readout": "scale"},
              {"kind": "group", "layout": {"width": "33.5%", "max_width": "none", "padding": 7.25,
                                           "margin": {"top": "title_space"}}},
              {"kind": "button", "text": "Back", "on": "pop", "mono": false}],
             "kind": "screen", "width": 1e3}, "version": 1}"##,
    );
    let canonical = file.to_canonical();
    assert_eq!(read(&canonical), file);
    assert_eq!(read(&canonical).to_canonical(), canonical);
    assert!(canonical.ends_with("}\n"));
    assert!(
        canonical.contains("\"letter_spacing\": 0.3,"),
        "{canonical}"
    );
    assert!(canonical.contains("\"color\": \"#a01818\""), "{canonical}");
    assert!(canonical.contains("\"width\": \"33.5%\""), "{canonical}");
    assert!(canonical.contains("\"width\": 1000"), "{canonical}");
    assert!(
        !canonical.contains("mono"),
        "defaults are left out: {canonical}"
    );
}

#[test]
fn the_canonical_form_sorts_keys_and_writes_whole_numbers_bare() {
    let file = read(
        r#"{"version": 1, "root": {"width": 260.0, "kind": "screen", "children": [
              {"text": "Paused", "kind": "heading", "centred": true},
              {"on": {"action": "save"}, "text": "Save", "key": "save", "kind": "button",
               "layout": {"gap": 2.5, "padding": 14}}]}}"#,
    );
    let expected = r#"{
  "root": {
    "children": [
      {
        "centred": true,
        "kind": "heading",
        "text": "Paused"
      },
      {
        "key": "save",
        "kind": "button",
        "layout": {
          "gap": 2.5,
          "padding": 14
        },
        "on": {
          "action": "save"
        },
        "text": "Save"
      }
    ],
    "kind": "screen",
    "width": 260
  },
  "version": 1
}
"#;
    assert_eq!(file.to_canonical(), expected);
}

#[test]
fn check_names_each_unknown_name_with_its_path() {
    let file = read(
        r#"{"version": 1, "root": {"kind": "screen", "width": "menu_width", "children": [
              {"kind": "display", "bind": {"text": "game_tile"}, "style": "title"},
              {"kind": "button", "text": "a", "style": "loud", "bind": {"enabled": "saving_on"},
               "layout": {"padding": {"y": "title_button_pad"}}, "on": {"push": "options"}},
              {"kind": "button", "text": "b", "on": {"push": "hud"}},
              {"kind": "button", "text": "c", "on": {"action": "sav"}},
              {"kind": "toggle_row", "caption": "a", "bind": {"value": "vsync"}},
              {"kind": "slider_row", "caption": "b", "range": {"min": 0, "max": 1, "step": 1},
               "readout": "volume_text"},
              {"kind": "meter", "width": 1, "height": 1, "bind": {"fill": "hp", "visible": "alive"}},
              {"kind": "mount", "mount": "cards"},
              {"kind": "repeat", "key": "slots", "rows": "slot_rows", "row": {"kind": "label", "field": "name"}}
            ]}}"#,
    );
    let names = |list: &[&str]| list.iter().map(|name| (*name).to_owned()).collect();
    let known = ScreenNames {
        text: names(&["game_title"]),
        enabled: names(&["saving_on"]),
        value: names(&["vsync"]),
        styles: names(&["title"]),
        sizes: names(&["menu_width"]),
        screens: names(&["settings", "hud"]),
        refused: names(&["hud"]),
        ..ScreenNames::default()
    };
    let issues: Vec<(String, String)> = file
        .check(&known)
        .into_iter()
        .map(|issue| (issue.field, issue.message))
        .collect();
    let expected = [
        ("root.children[0].bind.text", "no text binding 'game_tile'"),
        ("root.children[1].style", "no text style 'loud'"),
        ("root.children[1].on.push", "no screen to push 'options'"),
        ("root.children[1].layout.padding.y", "no size 'title_button_pad'"),
        (
            "root.children[2].on.push",
            "screen 'hud' is a file a data screen refuses: its root is not modal on the popup layer",
        ),
        ("root.children[3].on.action", "no action 'sav'"),
        ("root.children[5].readout", "no text binding 'volume_text'"),
        ("root.children[6].bind.fill", "no fill binding 'hp'"),
        ("root.children[6].bind.visible", "no visible binding 'alive'"),
        ("root.children[7].mount", "no mount 'cards'"),
        ("root.children[8].rows", "no row provider 'slot_rows'"),
    ]
    .map(|(field, message)| (field.to_owned(), message.to_owned()));
    assert_eq!(issues, expected);
    assert!(
        file.check(&file.uses()).is_empty(),
        "a file's own names pass"
    );
}

/// A bare root holding `children`, for another file to take in.
fn part(children: &str) -> String {
    format!(
        r#"{{"version": 1, "root": {{"kind": "root", "layer": "game_popup", "children": [{children}]}}}}"#
    )
}

/// A registry of `files`, not linked.
fn registry(files: &[(&str, String)]) -> UiScreenRegistry {
    let mut registry = UiScreenRegistry::new();
    for (id, json) in files {
        registry.insert(*id, read(json));
    }
    registry
}

/// What `link` says of each file that does not link, one line each.
fn unlinked(registry: &mut UiScreenRegistry) -> Vec<String> {
    let issues = registry.link().into_iter();
    issues.map(|(id, issue)| format!("{id}: {issue}")).collect()
}

const RAIL: &str = r#"{"kind": "include", "screen": "rail"}"#;

#[test]
fn an_include_takes_in_what_the_named_files_root_holds() {
    let page = screen(&format!(
        r#"{RAIL}, {{"kind": "label", "key": "list", "text": "List"}}"#
    ));
    let mut registry = registry(&[
        ("page", page.clone()),
        (
            "rail",
            part(
                r#"{"kind": "button", "key": "tab", "bind": {"text": "tbab"}},
                   {"kind": "include", "screen": "hour"}"#,
            ),
        ),
        (
            "hour",
            part(r#"{"kind": "image", "key": "time", "sprite": "tile"}"#),
        ),
    ]);
    assert_eq!(registry.link(), [], "one inside another too");
    let file = registry.get("page").unwrap();
    assert_eq!(file.keys(), ["tab", "time", "list"]);
    let uses = file.uses();
    assert!(uses.text.contains("tbab") && uses.screens.contains("hour"));
    assert_eq!(
        (file.check(&ScreenNames::default()), file.sprites()),
        (Vec::new(), Vec::new()),
        "the rail's own file answers for its names and the hour's for its sprite"
    );
    assert_eq!(
        file.to_canonical(),
        read(&page).to_canonical(),
        "as written"
    );
    assert_eq!(registry.includers("hour"), ["page", "rail"]);
    assert_eq!(registry.includers("rail"), ["page"]);

    registry.insert(
        "hour",
        read(&part(r#"{"kind": "label", "key": "day", "text": "1"}"#)),
    );
    assert_eq!(registry.link(), []);
    let file = registry.get("page").unwrap();
    assert_eq!(file.keys(), ["tab", "day", "list"], "filled anew");
}

#[test]
fn a_file_that_does_not_link_says_why_at_its_path() {
    let tab = r#"{"kind": "label", "key": "tab", "text": "Body"}"#;
    let mut registry = registry(&[
        ("rail", part(tab)),
        (
            "none",
            screen(r#"{"kind": "row", "children": [{"kind": "include", "screen": "rial"}]}"#),
        ),
        ("menu", screen(tab)),
        ("whole", part(r#"{"kind": "include", "screen": "menu"}"#)),
        ("twice", screen(&format!("{tab}, {RAIL}"))),
        ("loop", part(r#"{"kind": "include", "screen": "back"}"#)),
        ("back", part(r#"{"kind": "include", "screen": "loop"}"#)),
        ("good", screen(RAIL)),
    ]);
    assert_eq!(
        unlinked(&mut registry),
        [
            "back: root.children[0].included[0].screen: 'back' is included in itself: back > loop > back",
            "loop: root.children[0].included[0].screen: 'loop' is included in itself: loop > back > loop",
            "none: root.children[0].children[0].screen: no ui screen 'rial' to include; did you mean `rail`?",
            "twice: root.children[1].included[0].key: key 'tab' is used twice in this file",
            "whole: root.children[0].screen: screen 'menu' is no bare `root` to include",
        ]
    );
    assert_eq!(
        registry.get("good").unwrap().keys(),
        ["tab"],
        "the rest link"
    );
    assert_eq!(registry.get("twice").unwrap().keys(), ["tab"], "left empty");
    registry.insert("rial", read(&part(tab)));
    assert_eq!(unlinked(&mut registry).len(), 4, "one mended");
    assert!(registry.remove("rial").is_some());

    // Neither over sixteen files deep nor over 4096 nodes, twice over alike.
    let mut registry = UiScreenRegistry::new();
    let next = |name: &str, at: usize| {
        let at = at + 1;
        format!(r#"{{"kind": "include", "screen": "{name}{at}"}}"#)
    };
    let last = r#"{"kind": "label", "text": "x"}"#;
    for at in 0..=17 {
        let holds = if at < 17 { &next("deep", at) } else { last };
        registry.insert(format!("deep{at}"), read(&part(holds)));
    }
    let many = |holds: &str, times: usize| vec![holds; times].join(", ");
    registry.insert("line", read(&part(&many(last, 64))));
    let lines = many(r#"{"kind": "include", "screen": "line"}"#, 64);
    registry.insert("full", read(&part(&lines)));
    registry.insert("one", read(&part(last)));
    let over = format!(r#"{lines}, {{"kind": "include", "screen": "one"}}"#);
    registry.insert("over", read(&part(&over)));
    let issues = unlinked(&mut registry);
    let within = ".included[0]".repeat(16);
    let deep = format!("root.children[0]{within}.screen: 'deep17' is over 16 files deep");
    let over = "root.children[64].screen: its includes take in over 4096 nodes";
    assert_eq!(issues, [format!("deep0: {deep}"), format!("over: {over}")]);
    let full = registry.get("full").cloned();
    assert_eq!(unlinked(&mut registry), issues);
    assert_eq!(registry.get("full").cloned(), full);
}

#[test]
fn an_include_names_its_file_and_holds_nothing_of_its_own() {
    let nameless = error(&screen(r#"{"kind": "include"}"#));
    assert_eq!(
        nameless.to_string(),
        "root.children[0].screen: an include needs its screen"
    );
    let holds = error(&screen(
        r#"{"kind": "include", "screen": "rail", "children": []}"#,
    ));
    assert_eq!(
        holds.to_string(),
        "root.children[0].children: an include takes no children"
    );
    let empty = error(&screen(r#"{"kind": "include", "screen": ""}"#));
    assert_eq!(empty.field, "root.children[0].screen");
}

#[test]
fn the_registry_holds_files_by_id_and_interns_their_ids_once() {
    let mut registry = UiScreenRegistry::new();
    assert!(registry.is_empty());
    assert_eq!(registry.intern("pause"), None, "only loaded IDs intern");
    let file = read(&screen(""));
    assert!(registry.insert("pause", file.clone()).is_none());
    registry.insert("over", file.clone());
    assert_eq!(registry.ids(), ["over", "pause"]);
    assert_eq!(registry.get("pause"), Some(&file));
    let first = registry.intern("pause").unwrap();
    assert_eq!(first, "pause");
    assert!(std::ptr::eq(first, registry.intern("pause").unwrap()));
    assert!(registry.insert("pause", file).is_some());
    assert!(std::ptr::eq(first, registry.intern("pause").unwrap()));
    assert_eq!(registry.len(), 2);
}

#[test]
fn the_screen_schema_lists_every_field_the_model_reads() {
    let schema = json_schema();
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    let defs = schema["$defs"].as_object().unwrap();
    let properties = |def: &Value| -> BTreeSet<String> {
        def["properties"]
            .as_object()
            .unwrap_or_else(|| panic!("{def} has no properties"))
            .keys()
            .cloned()
            .collect()
    };
    let kinds: Vec<&Value> = Kind::ALL.iter().map(|kind| &defs[kind.name()]).collect();
    let probes: [(&str, BTreeSet<String>); 15] = [
        (
            r#"{"version": 1, "root": {"kind": "screen", "width": 1}, "zz": 1}"#,
            properties(&schema),
        ),
        (
            r#"{"version": 1, "root": {"kind": "screen", "width": 1, "zz": 1}}"#,
            kinds.iter().flat_map(|def| properties(def)).collect(),
        ),
        (
            r#"{"version": 1, "root": {"kind": "screen", "width": 1, "layout": {"zz": 1}}}"#,
            properties(&defs["layout"]),
        ),
        (
            r#"{"version": 1, "root": {"kind": "screen", "width": 1, "layout": {"anchor": {"corner": "center", "zz": 1}}}}"#,
            properties(&defs["anchor"]),
        ),
        (
            r#"{"version": 1, "root": {"kind": "screen", "width": 1, "layout": {"padding": {"zz": 1}}}}"#,
            properties(&defs["edges"]["anyOf"][1]),
        ),
        (
            r#"{"version": 1, "root": {"kind": "screen", "width": 1, "bind": {"zz": "a"}}}"#,
            properties(&defs["bind"]),
        ),
        (
            r#"{"version": 1, "root": {"kind": "screen", "width": 1, "card": {"zz": 1}}}"#,
            properties(&defs["card"]),
        ),
        (
            r#"{"version": 1, "root": {"kind": "screen", "width": 1, "overrides": {"zz": 1}}}"#,
            properties(&defs["overrides"]),
        ),
        (
            r#"{"version": 1, "root": {"kind": "screen", "width": 1, "overrides": {"text": {"zz": 1}}}}"#,
            properties(&defs["text"]),
        ),
        (
            r##"{"version": 1, "root": {"kind": "screen", "width": 1, "overrides": {"text": {"outline": {"color": "#000000", "width": 1, "zz": 1}}}}}"##,
            properties(&defs["outline"]),
        ),
        (
            r##"{"version": 1, "root": {"kind": "screen", "width": 1, "overrides": {"text": {"shadow": {"color": "#000000", "offset": [1, 1], "zz": 1}}}}}"##,
            properties(&defs["shadow"]),
        ),
        (
            r#"{"version": 1, "root": {"kind": "screen", "width": 1, "overrides": {"text": {"overflow": {"ellipsis": {"at": "end", "zz": 1}}}}}}"#,
            properties(&defs["ellipsis"]),
        ),
        (
            &screen(
                r#"{"kind": "slider_row", "caption": "a", "range": {"min": 0, "max": 1, "step": 1, "zz": 1}}"#,
            ),
            properties(&defs["range"]),
        ),
        (
            &screen(r#"{"kind": "tab_rail", "tabs": [{"key": "a", "caption": "A", "zz": 1}]}"#),
            properties(&defs["tab"]),
        ),
        (
            &screen(r#"{"kind": "label", "text": "a", "enter": {"secs": 1, "zz": 1}}"#),
            properties(&defs["enter"]),
        ),
    ];
    for (json, schema_fields) in probes {
        let error = error(json);
        assert!(
            error.message.contains("unknown field `zz`"),
            "{json}: {error}"
        );
        assert_eq!(expected(&error.message), schema_fields, "{json}");
    }

    // The kinds, the actions and the settings are the schema's.
    let error = error(r#"{"version": 1, "root": {"kind": "zz"}}"#);
    let consts: BTreeSet<String> = kinds
        .iter()
        .map(|def| {
            def["properties"]["kind"]["const"]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(expected(&error.message), consts);
    let action = &defs["action"]["oneOf"];
    let error = error_of(&screen(
        r#"{"kind": "button", "text": "a", "on": {"zz": "a"}}"#,
    ));
    let mut actions: BTreeSet<String> = BTreeSet::from(["pop".to_owned()]);
    for each in action.as_array().unwrap().iter().skip(1) {
        actions.extend(properties(each));
    }
    assert_eq!(expected(&error.message), actions);
    let error = error_of(&screen(
        r#"{"kind": "toggle_row", "caption": "a", "on": {"setting": "zz"}}"#,
    ));
    let settings = &action[3]["properties"]["setting"]["enum"];
    let settings: BTreeSet<String> = settings
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(expected(&error.message), settings);
    for kind in Kind::ALL {
        let required = defs[kind.name()]["required"].as_array().unwrap();
        assert_eq!(required.len(), 1 + kind.required().len(), "{}", kind.name());
    }
}

#[test]
fn a_text_field_node_parses_and_refuses_an_unknown_field() {
    let file = read(&screen(
        r#"{"kind": "text_field", "key": "name", "text": "Ada", "placeholder": "Your name", "max": 12, "on": {"action": "named"}},
           {"kind": "text_field", "key": "note", "bind": {"text": "note"}}"#,
    ));
    let names = ScreenNames::default();
    assert!(
        file.check(&names)
            .iter()
            .any(|error| error.message.contains("note")),
        "names checked"
    );
    for (json, field) in [
        (
            r#"{"kind": "text_field", "caption": "Name"}"#,
            "root.children[0].caption",
        ),
        (
            r#"{"kind": "text_field", "text": "a", "bind": {"text": "b"}}"#,
            "root.children[0].text",
        ),
        (
            r#"{"kind": "text_field", "max": 0}"#,
            "root.children[0].max",
        ),
        (
            r#"{"kind": "text_field", "bind": {"value": "v"}}"#,
            "root.children[0].bind.value",
        ),
        (
            r#"{"kind": "text_field", "max": -1}"#,
            "root.children[0].max",
        ),
    ] {
        let error = error(&screen(json));
        assert!(
            error.field.starts_with(field),
            "{json}: {} {}",
            error.field,
            error.message
        );
    }
}

#[test]
fn columns_and_rows_parse_and_refuse_a_bad_track() {
    let json = screen(
        r#"{"kind": "group", "layout": {"columns": ["auto", "1fr", 24, "spacing.sm", "cell_w", "2.5fr"], "rows": ["auto", 30]}}"#,
    );
    let file = read(&json);
    let canonical = file.to_canonical();
    assert_eq!(
        read(&canonical).to_canonical(),
        canonical,
        "it reads back as itself"
    );
    assert!(canonical.contains(r#""columns": ["#), "{canonical}");
    assert!(
        canonical.contains(r#""2.5fr""#) && canonical.contains(r#""cell_w""#),
        "{canonical}"
    );
    for (layout, why) in [
        (r#"{"columns": []}"#, "1 to 32 columns, not 0"),
        (r#"{"columns": ["0fr"]}"#, "'0fr' is not a share above 0"),
        (r#"{"columns": ["-1fr"]}"#, "'-1fr' is not a share above 0"),
        (r#"{"columns": ["fr"]}"#, "'fr' is not a share above 0"),
        (r#"{"columns": [-5]}"#, "-5 is not a size at least 0"),
        (
            r#"{"columns": ["auto"], "rows": ["1fr"]}"#,
            "row 0: a row takes `auto` or a length, not a share",
        ),
        (r#"{"columns": [true]}"#, "a length, auto or a share"),
    ] {
        let message = error(&screen(&format!(
            r#"{{"kind": "group", "layout": {layout}}}"#
        )))
        .to_string();
        assert!(message.contains(why), "{layout}: {message}");
    }
    let many = vec!["\"auto\""; 33].join(", ");
    let message = error(&screen(&format!(
        r#"{{"kind": "group", "layout": {{"columns": [{many}]}}}}"#
    )))
    .to_string();
    assert!(message.contains("1 to 32 columns, not 33"), "{message}");
}

#[test]
fn drag_and_drop_flags_parse_on_every_kind() {
    // Each kind's least fields beside the flags.
    let least = |kind: Kind| match kind {
        Kind::Label | Kind::Heading | Kind::Note | Kind::Small | Kind::Button => r#""text": "A""#,
        Kind::Display => r#""text": "A", "style": "died""#,
        Kind::Prompt => r#""template": "{action:state_pause} Pause""#,
        Kind::ChoiceRow => r#""caption": "Mode", "bind": { "text": "mode" }"#,
        Kind::ToggleRow => r#""caption": "VSync", "bind": { "value": "vsync" }"#,
        Kind::SliderRow => r#""caption": "Master", "range": { "min": 0, "max": 1, "step": 0.1 }"#,
        Kind::TabRail => r#""tabs": [{ "key": "a", "caption": "A" }]"#,
        Kind::Meter => r#""width": 120, "height": 8"#,
        Kind::Mount => r#""mount": "cards""#,
        Kind::Repeat => {
            r#""key": "slots", "rows": "slots", "row": { "kind": "button", "field": "name", "drag": true }"#
        }
        Kind::TextField => r#""text": """#,
        Kind::Image => r#""sprite": "gem""#,
        Kind::Include => r#""screen": "rail""#,
        _ => r#""children": []"#,
    };
    let mut kinds = 0;
    for kind in Kind::ALL.into_iter().filter(|kind| !kind.is_root()) {
        let node = format!(
            r#"{{"kind": "{}", {}, "drag": true, "drop": true}}"#,
            kind.name(),
            least(kind)
        );
        let file = ScreenFile::from_json(&screen(&node))
            .unwrap_or_else(|e| panic!("{}: {e}", kind.name()));
        let canonical = file.to_canonical();
        assert!(
            canonical.contains(r#""drag": true"#) && canonical.contains(r#""drop": true"#),
            "{}: {canonical}",
            kind.name()
        );
        kinds += 1;
    }
    assert_eq!(kinds, 22, "every kind a card holds");
    // The root kinds take them too.
    let root = r#"{"version": 1, "root": {"kind": "screen", "width": 260, "drop": true}}"#;
    assert!(read(root).to_canonical().contains(r#""drop": true"#));
    let message = error(&screen(r#"{"kind": "label", "drag": "yes"}"#)).to_string();
    assert!(message.contains("drag"), "{message}");
}

#[test]
fn an_image_takes_a_sprite_a_field_or_a_binding() {
    let file = read(&screen(
        r##"{"kind": "image", "sprite": "gem", "tint": "#ff000080", "layout": {"width": 32, "height": 32}},
           {"kind": "image", "key": "face", "bind": {"image": "portrait"}, "tint": "accent"},
           {"kind": "repeat", "key": "cells", "rows": "cells",
            "row": {"kind": "image", "field": "icon"}}"##,
    ));
    let canonical = file.to_canonical();
    assert_eq!(read(&canonical).to_canonical(), canonical, "it reads back");
    assert_eq!(
        file.sprites(),
        [("root.children[0].sprite".to_owned(), "gem".to_owned())],
        "only a literal sprite is the check's"
    );
    let uses = file.uses();
    assert!(uses.image.contains("portrait"), "{uses:?}");
    assert!(file.check(&uses).is_empty());
    for (json, field, why) in [
        (
            r#"{"kind": "image"}"#,
            "root.children[0].sprite",
            "an image takes exactly one of sprite, field and bind.image",
        ),
        (
            r#"{"kind": "image", "sprite": "gem", "bind": {"image": "portrait"}}"#,
            "root.children[0].sprite",
            "an image takes exactly one of sprite, field and bind.image",
        ),
        (
            r#"{"kind": "image", "field": "icon"}"#,
            "root.children[0].field",
            "a field is read only inside a repeat's row",
        ),
        (
            r#"{"kind": "image", "sprite": "gem", "tint": "glow"}"#,
            "root.children[0].tint",
            "colour 'glow' is not",
        ),
        (
            r#"{"kind": "image", "sprite": "gem", "text": "A"}"#,
            "root.children[0].text",
            "an image takes no text",
        ),
        (
            r#"{"kind": "label", "text": "A", "bind": {"image": "portrait"}}"#,
            "root.children[0].bind.image",
            "a label takes no image binding",
        ),
    ] {
        let error = error(&screen(json));
        assert_eq!(error.field, field, "{json}: {error}");
        assert!(error.message.contains(why), "{json}: {error}");
    }
}

#[test]
fn a_tooltip_and_a_popup_action_parse() {
    let file = read(&screen(
        r#"{"kind": "button", "key": "use", "text": "Use", "tooltip": "Drink it", "on": {"popup": "cell_menu"}},
           {"kind": "label", "text": "Gem", "tooltip": {"screen": "item_tooltip"}}"#,
    ));
    let canonical = file.to_canonical();
    assert_eq!(read(&canonical).to_canonical(), canonical, "it reads back");
    let (button, label) = (&file.root.children[0], &file.root.children[1]);
    assert_eq!(button.on, Some(ScreenAction::Popup("cell_menu".to_owned())));
    assert_eq!(
        button.tooltip,
        Some(TooltipFile::Text("Drink it".to_owned()))
    );
    assert_eq!(
        label.tooltip,
        Some(TooltipFile::Screen {
            screen: "item_tooltip".to_owned()
        })
    );
    let uses = file.uses();
    let set = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(uses.screens, set(&["cell_menu", "item_tooltip"]));
    assert_eq!(uses.popups, set(&["cell_menu"]));
    assert_eq!(uses.tooltips, set(&["item_tooltip"]));
    assert!(file.check(&uses).is_empty());

    // A file that does not fit fails at its field; an unknown one too.
    let mut known = uses.clone();
    known.popups.clear();
    let issues = file.check(&known);
    assert_eq!(issues.len(), 1, "{issues:?}");
    assert_eq!(issues[0].field, "root.children[0].on.popup");
    assert!(
        issues[0].message.contains("does not show as a popup"),
        "{}",
        issues[0]
    );
    let issues = file.check(&ScreenNames::default());
    let fields: Vec<_> = issues.iter().map(|issue| issue.field.as_str()).collect();
    assert_eq!(
        fields,
        [
            "root.children[0].on.popup",
            "root.children[1].tooltip.screen"
        ]
    );
    assert!(
        issues[0].message.contains("no screen file 'cell_menu'"),
        "{}",
        issues[0]
    );

    // Which roots fit: a popup's a modal bare root, a tooltip's not.
    let popup =
        read(r#"{"version": 1, "root": {"kind": "root", "layer": "game_popup", "modal": true}}"#);
    assert_eq!(popup.popup_refusal(), None);
    assert!(popup.tooltip_refusal().is_some());
    let tip = read(r#"{"version": 1, "root": {"kind": "root", "layer": "game_popup"}}"#);
    assert_eq!(tip.tooltip_refusal(), None);
    assert!(tip.popup_refusal().is_some());
    let card = read(&screen(""));
    assert!(card.popup_refusal().is_some() && card.tooltip_refusal().is_some());
    let hud = read(r#"{"version": 1, "root": {"kind": "root", "layer": "game", "modal": true}}"#);
    assert!(hud.popup_refusal().is_some());

    for (json, field) in [
        (
            r#"{"kind": "label", "text": "A", "tooltip": ""}"#,
            "root.children[0].tooltip",
        ),
        (
            r#"{"kind": "label", "text": "A", "tooltip": {"screen": ""}}"#,
            "root.children[0].tooltip.screen",
        ),
        (
            r#"{"kind": "label", "text": "A", "tooltip": {"scren": "tip"}}"#,
            "root.children[0].tooltip",
        ),
        (
            r#"{"kind": "label", "text": "A", "tooltip": {"screen": "tip", "delay": 1}}"#,
            "root.children[0].tooltip",
        ),
        (
            r#"{"kind": "button", "text": "A", "on": {"popup": 3}}"#,
            "root.children[0].on",
        ),
    ] {
        let error = error(&screen(json));
        assert!(error.field.starts_with(field), "{json}: {error}");
    }
}
