//! The HUD (SX52's share): his health, his needs and his fuels, each row
//! labelled from the parish, its meter at his level, a need's line what
//! the sim's record of the rate gives, no node the pointer can hit, and
//! gone with the run.

use example_04_sexton::features::hud::Hud;
use example_04_sexton::features::parish::{self, HudRow};
use example_04_sexton::shell as game_shell;
use example_04_sexton::shell::title::{TITLE, TitleState};
use tungsten::core::Entity;
use tungsten::core::ui::WidgetId;
use tungsten::kit::SmartObject;
use tungsten::kit::sim::{add_delta, explain_rate};
use tungsten::testing::UiHarness;

use super::{harness, player_entity, press_at, settle, sim_clock, start, top, using, value};

/// `id` and every node under it.
fn nodes(harness: &UiHarness, id: WidgetId, into: &mut Vec<WidgetId>) {
    into.push(id);
    for &child in harness.tree().children(id) {
        nodes(harness, child, into);
    }
}

/// A row's line as it reads.
fn line(harness: &UiHarness, row: usize) -> String {
    let hud = harness.world().resource::<Hud>();
    harness.tree().plain_text(hud.rows[row].line)
}

#[test]
fn the_hud_shows_his_needs_and_what_moves_each() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let hud = harness.world().resource::<Hud>().clone();
    let sexton = player_entity(&harness);
    let words = parish::data(harness.world())
        .expect("the parish")
        .hud
        .clone();

    // His three needs' rows from the parish, each meter at his level.
    assert_eq!(hud.rows.len(), words.rows.len());
    let needs = ["food", "rest", "mood"];
    for (i, row) in hud.rows.iter().enumerate() {
        let HudRow::Sim { stat, label, max } = &words.rows[i] else {
            continue;
        };
        assert_eq!(&harness.tree().plain_text(row.label), label);
        let track = harness
            .rect(row.meter.track)
            .expect("the meter is laid out");
        let fill = harness.rect(row.meter.fill).expect("its fill too");
        let shown = f64::from(fill.width() / track.width());
        let level = value(&harness, sexton, stat) / max;
        assert!((shown - level).abs() < 0.01, "{stat}: {shown} of {level}");
    }
    let [food, rest, mood] = needs.map(|need| {
        let at = words.rows.iter().position(|row| row.stat() == need);
        at.unwrap_or_else(|| panic!("a row for `{need}`"))
    });

    // The food line: falling, hungry at the time the record's band gives.
    let record = explain_rate(harness.world(), sexton, "food").expect("his food's rate");
    let at = record.bands[0].at.expect("as he fasts, he goes hungry");
    let time = sim_clock(&harness).calendar_in_use().read(at);
    assert_eq!((time.whole_hour(), time.minute()), (14, 20));
    assert_eq!(line(&harness, food), "-0.06/h  hungry at 14:20");
    assert_eq!(line(&harness, rest), "-0.04/h  tired at 00:34 +1d");
    assert_eq!(line(&harness, mood), "steady");

    // At a board's meal, half a game second on: rising, and why.
    let board = harness
        .world()
        .query::<(Entity, &SmartObject)>()
        .find(|(_, smart)| smart.advert("eat").is_some())
        .map(|(board, _)| board)
        .expect("a board");
    press_at(&mut harness, board, "eat");
    assert_eq!(using(&harness).as_deref(), Some("eat"));
    harness.step(30);
    assert_eq!(words.word("eating"), "eating");
    assert_eq!(line(&harness, food), "+0.84/h  eating");
    // Full, his food rises no more, whatever its rate.
    assert!(add_delta(harness.world_mut(), sexton, "food", 1.0));
    harness.step(31);
    assert_eq!(line(&harness, food), "steady");

    // No node takes the pointer: a click over the HUD reaches the ground.
    let mut all = Vec::new();
    nodes(&harness, hud.root, &mut all);
    assert!(
        all.len() >= 34,
        "the root, its grid, eight rows of four: {}",
        all.len()
    );
    for id in all {
        let rect = harness.rect(id).expect("laid out");
        let centre = (rect.min + rect.max) * 0.5;
        assert_eq!(harness.hit(centre.x, centre.y), None, "{id:?} at {centre}");
    }

    // At the title its root and its resource are gone.
    game_shell::goto(harness.world_mut(), TitleState::default());
    settle(&mut harness);
    assert_eq!(top(&harness), Some(TITLE));
    assert!(!harness.tree().contains(hud.root));
    assert!(harness.world().get_resource::<Hud>().is_none());
}
