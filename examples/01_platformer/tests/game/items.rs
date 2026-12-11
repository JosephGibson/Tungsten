//! The satchel: the kit's inventory screen over the player's `inventory`,
//! which starts with one health draught. It opens on [`SATCHEL`] and closes
//! on Cancel; a draught drags between cells, a used one heals as a health
//! orb does, and the bag keeps through a save.

use example_01_platformer::features::player::SATCHEL;
use example_01_platformer::shell::{self as game_shell, RunStart};
use example_01_platformer::{game, save};
use tungsten::core::Time;
use tungsten::core::ui::{UiKey, WidgetId};
use tungsten::items::INVENTORY_SCREEN;
use tungsten::kit::{Health, Inventory, damage};
use tungsten::testing::UiHarness;

use crate::{calm, json, number, player_entity, run, settle, tap, top};

/// The player's cells, each its base and count.
fn cells(harness: &UiHarness) -> Vec<Option<(String, u32)>> {
    harness
        .world()
        .get::<Inventory>(player_entity(harness))
        .expect("the player's satchel")
        .cells()
        .map(|item| item.map(|item| (item.base().to_owned(), item.count())))
        .collect()
}

/// A bag of `len` cells, one health draught in cell `at`.
fn one_draught(len: usize, at: usize) -> Vec<Option<(String, u32)>> {
    let mut bag = vec![None; len];
    bag[at] = Some(("health_draught".to_owned(), 1));
    bag
}

fn open(harness: &mut UiHarness) {
    tap(harness, SATCHEL);
    assert_eq!(top(harness), Some(INVENTORY_SCREEN), "the satchel opened");
}

fn close(harness: &mut UiHarness) {
    tap(harness, "ui_cancel");
    assert_eq!(top(harness), Some(game::GAMEPLAY), "the satchel closed");
}

fn keyed(harness: &UiHarness, key: &str) -> WidgetId {
    harness
        .find_key(UiKey::new(key))
        .unwrap_or_else(|| panic!("no shown widget keyed {key}"))
}

fn health(harness: &UiHarness) -> f32 {
    let player = player_entity(harness);
    harness.world().get::<Health>(player).unwrap().current()
}

#[test]
fn the_satchel_opens_on_its_action_over_one_health_draught_and_closes_on_cancel() {
    let (mut harness, _) = run();
    assert_eq!(cells(&harness), one_draught(8, 0));
    open(&mut harness);
    keyed(&harness, "cells/7");
    close(&mut harness);
}

#[test]
fn a_draught_drags_between_cells() {
    let (mut harness, _) = run();
    open(&mut harness);
    let (from, to) = (keyed(&harness, "cells/0"), keyed(&harness, "cells/3"));
    harness.drag(from, to);
    harness.step(2);
    assert_eq!(cells(&harness), one_draught(8, 3));
}

#[test]
fn a_used_draught_heals_as_a_health_orb_does() {
    let (mut harness, player) = run();
    // No foe, geyser or stone to touch the health but the draught.
    calm(&mut harness);
    damage(harness.world_mut(), player, 50.0);
    let hurt = health(&harness);
    open(&mut harness);
    // Each click's popup and action settle over the kit's 12 frames.
    harness.click(keyed(&harness, "cells/0"));
    harness.step(12);
    assert_eq!(top(&harness), Some("cell_menu"), "a click opens its menu");
    harness.click(keyed(&harness, "use"));
    harness.step(12);
    assert_eq!(top(&harness), Some(INVENTORY_SCREEN), "the use closes it");
    assert_eq!(cells(&harness), vec![None; 8], "the draught spent");
    close(&mut harness);
    harness.step(2);
    let heal = number(&json("data/effects/orb_heal.json"), "/heal");
    assert_eq!(health(&harness), hurt + heal);
}

#[test]
fn the_satchel_keeps_its_cells_through_a_save() {
    let (mut harness, _) = run();
    open(&mut harness);
    let (from, to) = (keyed(&harness, "cells/0"), keyed(&harness, "cells/5"));
    harness.drag(from, to);
    harness.step(2);
    close(&mut harness);
    let saved = save::capture(harness.world()).expect("a live run captures");
    let mut fresh = crate::harness();
    fresh.world_mut().resource_mut::<Time>().pause();
    game_shell::start_run(fresh.world_mut(), RunStart::from(saved), None);
    settle(&mut fresh);
    assert_eq!(top(&fresh), Some(game::GAMEPLAY));
    assert_eq!(cells(&fresh), one_draught(8, 5));
}
