//! The Skills page: every skill by the fuel it burns, with what each costs
//! and does and how long it waits; what he sets there stands in its window and
//! answers its key; and nothing is set with a foe in his sight.

use example_04_sexton::features::hud::Hud;
use example_04_sexton::features::parish;
use example_04_sexton::features::skills;
use example_04_sexton::features::skills::page::{ACTION, Page, SKILLS, listed};
use tungsten::core::ui::{UiKey, WidgetId};
use tungsten::core::{KeyCode, Vec2, World};
use tungsten::kit::{Abilities, Line, Modifier, Stats, TagFilter};
use tungsten::testing::UiHarness;

use super::skills::{Watch, press as fire, set as fill};
use super::{
    at, by_pad, foe, harness, player_entity, probe, quiet_site, reads, set_scales, settle, start,
    step_until, tap, to_site, top,
};

/// The node of the open page keyed `key`.
fn node(harness: &UiHarness, key: &str) -> WidgetId {
    let root = harness.front_modal().expect("the page");
    let node = harness.tree().find_key(root, UiKey::new(key));
    node.unwrap_or_else(|| panic!("`{key}` on the page"))
}

/// The keys of the rows in the page's `list`, in its order.
fn rows(harness: &UiHarness, list: &str) -> Vec<String> {
    let tree = harness.tree();
    let rows = tree.children(node(harness, list)).iter();
    let keys = rows.map(|row| tree.key_name(*row).expect("keyed").to_owned());
    keys.collect()
}

/// The words the page's node `key` holds.
fn says(harness: &UiHarness, key: &str) -> Vec<String> {
    reads(harness, node(harness, key))
}

/// The skill on the glass.
fn on(world: &World) -> &str {
    &world.resource::<Page>().at
}

/// What stands in his slots, as the `sexton` probe reads it.
fn his(harness: &UiHarness) -> Vec<String> {
    let probe = probe(harness, "sexton", tungsten::core::save::Value::Null);
    let skills = probe.get("skills").expect("his skills").clone();
    ["gun", "saw", "rite", "pit"]
        .map(|slot| {
            skills
                .get(slot)
                .and_then(|it| it.as_str())
                .expect("one")
                .to_owned()
        })
        .to_vec()
}

/// A press of `key`, and the page's turn on it.
fn go(harness: &mut UiHarness, key: KeyCode) {
    harness.tap_key(key);
    harness.step(1);
}

fn open(harness: &mut UiHarness) {
    tap(harness, ACTION);
    settle(harness);
    harness.step(6);
    assert_eq!(top(harness), Some(SKILLS));
}

#[test]
fn the_page_lists_every_skill_by_its_fuel_with_what_it_costs_and_does() {
    let mut harness = harness();
    start(&mut harness);
    open(&mut harness);
    assert_eq!(
        rows(&harness, "groups"),
        ["groups/gun", "groups/saw", "groups/rite", "groups/pit"]
    );
    let tree = harness.tree();
    let names = tree.children(node(&harness, "groups")).iter();
    let names: Vec<String> = names.map(|name| tree.plain_text(*name)).collect();
    assert_eq!(names, ["Supply", "Flesh", "Faith", "Forbidden"]);
    let slots = parish::data(harness.world())
        .expect("the parish")
        .skills
        .clone();
    let mut seen = 0;
    for (n, slot) in slots.iter().enumerate() {
        let names = listed(harness.world(), slot);
        assert_eq!(names.len(), 4, "{}", slot.slot);
        let want: Vec<String> = names.iter().map(|name| format!("entries/{name}")).collect();
        assert_eq!(rows(&harness, "entries"), want);
        // Down the list: each stands on the glass with its words and lines.
        for name in &names {
            assert_eq!(on(harness.world()), name);
            let title = says(&harness, "title").concat().to_lowercase();
            assert!(title.starts_with("the "), "{name}: {title}");
            assert!(says(&harness, "does").concat().len() > 12, "{name}");
            let lines = says(&harness, "rows");
            assert!(lines.contains(&"each use".to_owned()), "{name}: {lines:?}");
            assert!(
                lines.contains(&"between uses".to_owned()),
                "{name}: {lines:?}"
            );
            seen += 1;
            go(&mut harness, KeyCode::ArrowDown);
        }
        if n < 3 {
            // Up past the list's head to the names, and on to the next.
            for _ in 0..4 {
                go(&mut harness, KeyCode::ArrowUp);
            }
            go(&mut harness, KeyCode::ArrowRight);
            go(&mut harness, KeyCode::ArrowDown);
            go(&mut harness, KeyCode::ArrowUp);
            go(&mut harness, KeyCode::ArrowDown);
        }
    }
    assert_eq!(seen, 16);
}

#[test]
fn a_blow_reads_with_what_he_is_and_his_corruption_as_no_number() {
    let mut harness = harness();
    start(&mut harness);
    let sexton = player_entity(&harness);
    let with = TagFilter::new().all(["skill.saw"]);
    let line = Line::new(Modifier::Pct(0.5)).with(with);
    let stats = harness
        .world_mut()
        .get_mut::<Stats>(sexton)
        .expect("his stats");
    stats.add_line("damage_dealt", "test", line);
    harness.step(1);
    open(&mut harness);
    go(&mut harness, KeyCode::ArrowUp);
    go(&mut harness, KeyCode::ArrowRight);
    assert_eq!(on(harness.world()), "saw");
    let lines = says(&harness, "rows");
    let after = |what: &str, by: usize| {
        let at = lines.iter().position(|line| line == what).expect("a line");
        lines[at + by].clone()
    };
    assert_eq!(after("each use", 2), "3");
    assert_eq!(after("a blow", 1), "2 +50 % with what you are");
    assert_eq!(after("a blow", 2), "3");
    go(&mut harness, KeyCode::ArrowRight);
    go(&mut harness, KeyCode::ArrowRight);
    assert_eq!(on(harness.world()), "wrack");
    let page = says(&harness, "rows").concat() + &says(&harness, "entries").concat();
    assert!(!page.contains('%') && !page.contains("0.1"), "{page}");
}

/// The time between uses on the glass is the time he then waits, by a machine
/// that brings his skills sooner and by one that brings them later, for a
/// skill on a sheet and for one with none.
#[test]
fn the_wait_he_reads_is_the_wait_he_has() {
    for by in [0.25, -0.2] {
        let mut harness = harness();
        start(&mut harness);
        to_site(&mut harness);
        quiet_site(&mut harness);
        let sexton = player_entity(&harness);
        let stats = harness.world_mut().get_mut::<Stats>(sexton).expect("his");
        assert!(stats.add_modifier("cooldown_rate", "test", Modifier::Pct(by)));
        harness.step(1);
        for (slot, skill) in [("saw", "scythe"), ("rite", "litany")] {
            open(&mut harness);
            for key in [format!("groups/{slot}"), format!("entries/{skill}")] {
                let at = node(&harness, &key);
                harness.click(at);
                harness.step(8);
            }
            let lines = says(&harness, "rows");
            let at = lines.iter().position(|line| line == "between uses");
            let read = &lines[at.expect("its line") + 1];
            let read: f32 = read.trim_end_matches(" s").parse().expect(read);
            tap(&mut harness, ACTION);
            settle(&mut harness);
            assert!(skills::choose(harness.world_mut(), skill));
            fill(&mut harness, "stamina", 10.0);
            let mut watch = Watch::default();
            let east = super::at(&harness) + Vec2::new(60.0, 0.0);
            let used = fire(&mut harness, &mut watch, &format!("skill_{slot}"), east);
            assert_eq!(used, [skill]);
            // A tick of the wait is gone with the press.
            let waited = 1 + step_until(&mut harness, 240, "it is ready", |harness| {
                let his = harness.world().get::<Abilities>(sexton);
                his.expect("his").ready(skill)
            });
            let waited = waited as f32 / 60.0;
            assert!((waited - read).abs() < 0.04, "{skill}: {waited} of {read}");
        }
    }
}

#[test]
fn what_he_sets_stands_in_its_window_and_answers_its_key() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    assert_eq!(his(&harness), ["gun", "saw", "litany", "wrack"]);
    // A press refused as he opens it leaves no red on a window there.
    fill(&mut harness, "supply", 0.0);
    let east = at(&harness) + Vec2::new(60.0, 0.0);
    let mut watch = Watch::default();
    assert!(fire(&mut harness, &mut watch, "skill_gun", east).is_empty());
    open(&mut harness);
    let gun = harness.tree().look(node(&harness, "skills/gun/window"));
    assert_eq!(gun, Some("skill_none"));
    // By the keys: to the scythe, across to its window, and set.
    go(&mut harness, KeyCode::ArrowUp);
    go(&mut harness, KeyCode::ArrowRight);
    go(&mut harness, KeyCode::ArrowDown);
    for _ in 0..4 {
        if on(harness.world()) != "scythe" {
            go(&mut harness, KeyCode::ArrowDown);
        }
    }
    assert_eq!(on(harness.world()), "scythe");
    tap(&mut harness, "ui_accept");
    assert_eq!(
        harness.tree().focused(),
        Some(node(&harness, "skills/saw/window"))
    );
    assert_eq!(his(&harness)[1], "saw", "not yet");
    tap(&mut harness, "ui_accept");
    assert_eq!(his(&harness)[1], "scythe");
    assert_eq!(
        harness.tree().focused(),
        Some(node(&harness, "entries/scythe"))
    );
    // By the pointer: a window of another fuel shows what stands there.
    let window = node(&harness, "skills/pit/window");
    harness.click(window);
    harness.step(2);
    assert_eq!(on(harness.world()), "wrack");
    assert_eq!(
        harness.tree().focused(),
        Some(node(&harness, "entries/wrack"))
    );
    let maw = node(&harness, "entries/maw");
    harness.click(maw);
    harness.step(2);
    let window = node(&harness, "skills/pit/window");
    harness.click(window);
    harness.step(2);
    assert_eq!(his(&harness)[3], "maw");
    tap(&mut harness, ACTION);
    settle(&mut harness);
    assert_eq!(top(&harness), Some("gameplay"));
    fill(&mut harness, "stamina", 10.0);
    assert_eq!(
        fire(&mut harness, &mut watch, "skill_saw", east),
        ["scythe"]
    );
}

/// How much of its sign a skill has still to cool: by its own wait, whatever
/// stood in the window before, in the HUD and on the page alike.
#[test]
fn a_skill_cools_by_its_own_wait_on_the_page_as_in_the_hud() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    let dark = |harness: &UiHarness, root: WidgetId| {
        let tree = harness.tree();
        let sign = tree.find_key(root, UiKey::new("skills/rite/lit"));
        tree.translation(sign.expect("its sign")).expect("a node").y / 42.0
    };
    let hud = harness.world().resource::<Hud>().root;
    let mut watch = Watch::default();
    let east = at(&harness) + Vec2::new(60.0, 0.0);
    for (skill, wait) in [("vigil", 240), ("litany", 60)] {
        assert!(skills::choose(harness.world_mut(), skill));
        fill(&mut harness, "faith", 1.0);
        let used = fire(&mut harness, &mut watch, "skill_rite", east);
        assert_eq!(used, [skill]);
        harness.step(wait);
        let there = dark(&harness, hud);
        assert!((there - 0.5).abs() < 0.06, "{skill}: {there}");
        open(&mut harness);
        let page = dark(&harness, harness.front_modal().expect("the page"));
        assert!((page - there).abs() < 0.06, "{skill}: {page}");
        tap(&mut harness, ACTION);
        settle(&mut harness);
    }
}

#[test]
fn the_keys_reach_each_skills_window_and_its_lines_while_they_scroll() {
    let mut scrolled = 0;
    for words in [1.0, 2.0] {
        let mut harness = harness();
        start(&mut harness);
        set_scales(&mut harness, [1280, 720], [1.0, 1.0, words]);
        open(&mut harness);
        for slot in parish::data(harness.world()).expect("it").skills.clone() {
            let group = node(&harness, &format!("groups/{}", slot.slot));
            harness.click(group);
            harness.step(8);
            for skill in listed(harness.world(), &slot) {
                let entry = node(&harness, &format!("entries/{skill}"));
                harness.click(entry);
                harness.step(8);
                go(&mut harness, KeyCode::ArrowRight);
                let mut seen = Vec::new();
                for _ in 0..8 {
                    let on = harness.tree().focused().expect("the focus");
                    if !seen.contains(&on) {
                        seen.push(on);
                    }
                    go(&mut harness, KeyCode::ArrowDown);
                }
                let lines = node(&harness, "lines");
                let scrolls = harness
                    .tree()
                    .scroll_max(lines)
                    .is_some_and(|most| most > 0.5);
                let window = node(&harness, &format!("skills/{}/window", slot.slot));
                let mut want = harness.tree().children(node(&harness, "rows")).to_vec();
                want.retain(|_| scrolls);
                want.push(window);
                assert_eq!(seen, want, "{skill} at {words}");
                scrolled += usize::from(scrolls);
                go(&mut harness, KeyCode::ArrowLeft);
                assert_eq!(harness.tree().focused(), Some(entry), "{skill} at {words}");
            }
        }
    }
    assert!(scrolled > 0, "no skill's lines scroll at words of 200 %");
}

#[test]
fn nothing_is_set_with_a_foe_in_his_sight_and_the_page_says_so() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    foe(&mut harness, "starveling", Vec2::new(180.0, 0.0));
    harness.step(30);
    open(&mut harness);
    go(&mut harness, KeyCode::ArrowDown);
    assert_ne!(on(harness.world()), "gun");
    assert_eq!(says(&harness, "no"), ["Not with a foe in sight"]);
    tap(&mut harness, "ui_accept");
    tap(&mut harness, "ui_accept");
    assert_eq!(his(&harness)[0], "gun");
}

#[test]
fn the_rail_turns_through_his_three_pages_by_keys_and_pad() {
    let mut harness = harness();
    start(&mut harness);
    tap(&mut harness, "body");
    settle(&mut harness);
    for page in ["skills", "notebook", "body"] {
        tap(&mut harness, "page_next");
        settle(&mut harness);
        assert_eq!(top(&harness), Some(page));
    }
    by_pad(&mut harness, |harness| {
        harness.tap_action("page_next");
    });
    settle(&mut harness);
    assert_eq!(top(&harness), Some(SKILLS));
    // Back from a window goes to the list, and from there closes.
    go(&mut harness, KeyCode::ArrowRight);
    tap(&mut harness, "ui_cancel");
    settle(&mut harness);
    assert_eq!(top(&harness), Some(SKILLS));
    tap(&mut harness, "ui_cancel");
    settle(&mut harness);
    assert_eq!(top(&harness), Some("gameplay"));
}
