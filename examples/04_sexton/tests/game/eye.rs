//! The law's eye (SX35): the mark at the head of his column, by whether he
//! stands in the light, is seen, was seen at an offence or is sought, and the
//! eye over each one who looks at him; each as far as he can tell himself.

use example_04_sexton::features::hud::Hud;
use example_04_sexton::features::law::eye::EYE;
use example_04_sexton::features::law::{HERESY, POWERS, prior};
use example_04_sexton::features::parish;
use example_04_sexton::features::people::TEAM;
use example_04_sexton::features::stages::MUTTERING;
use example_04_sexton::game;
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use tungsten::core::assets::AssetRegistry;
use tungsten::core::physics::teleport;
use tungsten::core::save::Saved;
use tungsten::core::ui::Visibility;
use tungsten::core::{CameraState, Entity, ScaleFactor, Sprite, Vec2};
use tungsten::kit::{Counters, Perception, centre_of, tell};
use tungsten::testing::UiHarness;

use super::edicts::enact;
use super::hud::{look, picture, said};
use super::law::{act_seen, run, under};
use super::{
    foe, player_entity, saved_as, set_value, skip_to, start_with, stays, step_until, tagged,
    townspeople, warden, wardens,
};

/// Open ground out of every lamp's reach, and a corner nothing of the town's
/// is near to.
const OPEN: Vec2 = Vec2::new(880.0, 640.0);
const CORNER: Vec2 = Vec2::new(112.0, 1424.0);

/// A run in which `edict` is in force and he stands on open ground, everyone
/// else, the law's too, in the corner with nothing to do.
fn alone(edict: &str) -> UiHarness {
    let mut harness = under(edict);
    drawn(&mut harness);
    apart(&mut harness);
    harness
}

/// Has the harness know how large each picture is.
fn drawn(harness: &mut UiHarness) {
    let pictures = harness.harness_mut().note_sprite_sizes(game::MANIFEST);
    pictures.expect("the manifest's pictures");
}

/// Stands everyone else in the corner, and him on the open ground.
fn apart(harness: &mut UiHarness) {
    let town = townspeople(harness.world()).into_iter();
    let town: Vec<Entity> = town.map(|(_, person)| person).collect();
    for who in town.into_iter().chain(wardens(harness)) {
        stays(harness, who);
        teleport(harness.world_mut(), who, CORNER);
    }
    let sexton = player_entity(harness);
    teleport(harness.world_mut(), sexton, OPEN);
    harness.step(30);
}

/// [`alone`] at eleven at night, the engine fed, nothing wrong with him and
/// nothing else forbidden.
fn alone_at_night(edict: &str) -> UiHarness {
    let mut harness = run(None);
    drawn(&mut harness);
    let engine = parish::engine(harness.world()).expect("the engine");
    skip_to(&mut harness, 1, 23.0);
    set_value(&mut harness, engine, "tallow", 1.0);
    let sexton = player_entity(&harness);
    for need in ["food", "rest", "mood"] {
        set_value(&mut harness, sexton, need, 1.0);
    }
    enact(&mut harness, edict);
    apart(&mut harness);
    harness
}

/// Stands `who` `off` from him, and waits for everyone's next look.
fn beside(harness: &mut UiHarness, who: Entity, off: Vec2) {
    teleport(harness.world_mut(), who, OPEN + off);
    harness.step(40);
}

/// [`alone`], with one of the town beside him who looks on: who.
pub(super) fn watched(edict: &str) -> (UiHarness, Entity) {
    let mut harness = alone(edict);
    let (_, seer) = townspeople(harness.world())[0];
    beside(&mut harness, seer, Vec2::new(80.0, 0.0));
    (harness, seer)
}

/// The mark at the head of his column: its picture, its tile's look and its
/// words.
fn mark(harness: &UiHarness) -> Option<(String, String, String)> {
    let marks = &harness.world().resource::<Hud>().marks;
    let own = marks.first().filter(|mark| mark.stat == EYE)?;
    let tile = format!("marks/{EYE}/tile");
    Some((
        picture(harness, &tile),
        look(harness, &tile),
        own.words.clone(),
    ))
}

/// The mark whose picture is `sign`, on a tile of `grade`, that says `words`.
fn hangs(sign: &str, grade: &str, words: &str) -> Option<(String, String, String)> {
    let [sign, tile] = [format!("ui_sign_{sign}"), format!("mark_{grade}")];
    Some((sign, tile, words.to_owned()))
}

/// Who an eye stands over, by save ID, and whether it is red: each at its own
/// place over them.
fn eyes(harness: &UiHarness) -> Vec<(Option<u64>, bool)> {
    let (tree, world) = (harness.tree(), harness.world());
    let mut eyes = Vec::new();
    for eye in &world.resource::<Hud>().eyes {
        if tree.visibility(eye.root) != Some(Visibility::Visible) {
            continue;
        }
        let who = eye.who.expect("somebody's");
        let (at, up) = tree.world_anchor(eye.root).expect("it stands somewhere");
        assert_eq!(Some(at), centre_of(world, who));
        assert!(up.y < -28.0 && up.x == -14.0, "over the head: {up}");
        let own = harness.rect(eye.root).expect("a box").size();
        assert_eq!(own, Vec2::splat(28.0), "no wider than its picture");
        let sign = tree.children(eye.root)[0];
        let sign = tree.image_sprite(sign).expect("a picture");
        let names = world.resource::<AssetRegistry>();
        let red = match names.sprite_name(sign) {
            Some("ui_sign_eye_mind") => false,
            Some("ui_sign_eye_red") => true,
            other => panic!("{other:?} is no eye"),
        };
        eyes.push((world.get::<Saved>(who).map(|saved| saved.id().0), red));
    }
    eyes.sort_unstable();
    eyes
}

/// How far over the ground under them the one eye that stands is, in the
/// world's pixels.
fn high(harness: &UiHarness) -> f32 {
    let (tree, world) = (harness.tree(), harness.world());
    let mut eyes = world.resource::<Hud>().eyes.iter();
    let eye = eyes.find(|eye| tree.visibility(eye.root) == Some(Visibility::Visible));
    let (_, up) = tree.world_anchor(eye.expect("one stands").root).unwrap();
    let zoom = world.resource::<CameraState>().zoom;
    -(up.y + 28.0) * world.resource::<ScaleFactor>().get() / zoom
}

/// Whether `seer`'s last look saw `seen`.
fn sees(harness: &UiHarness, seer: Entity, seen: Entity) -> bool {
    let sight = harness.world().get::<Perception>(seer);
    sight.is_some_and(|sight| sight.sees(seen))
}

#[test]
fn the_mark_says_light_then_seen_then_sought() {
    let mut harness = alone_at_night("pit");
    let sexton = player_entity(&harness);
    let (_, neighbour) = townspeople(harness.world())[0];
    assert_eq!(mark(&harness), None, "in the dark, and nobody there");
    foe(&mut harness, "lamp", Vec2::new(-40.0, 0.0));
    harness.step(20);
    let lit = hangs("eye_noted", "noted", "In the light");
    assert_eq!(mark(&harness), lit);
    beside(&mut harness, neighbour, Vec2::new(40.0, 0.0));
    assert_eq!(mark(&harness), hangs("eye_mind", "mind", "Seen"));
    // Neither says a word by itself, or it would all day.
    assert_eq!(said(&harness), None);

    let number = act_seen(&mut harness, POWERS, sexton, neighbour);
    harness.step(20);
    let saw = hangs("eye_once", "once", "Seen: the rite");
    assert_eq!(mark(&harness), saw);
    assert_eq!(said(&harness).as_deref(), Some("Seen: the rite"));

    // They walk off, and he knows no more of it than that he stands in the
    // light, which nothing says. Told, the law is after him, whoever is there.
    beside(&mut harness, neighbour, CORNER - OPEN);
    assert_eq!(mark(&harness), lit);
    assert_eq!(said(&harness), None, "it went with them");
    let warden = warden(&harness);
    assert!(tell(harness.world_mut(), neighbour, warden, number));
    harness.step(20);
    let sought = hangs("sought_once", "once", "Sought for the rite");
    assert_eq!(mark(&harness), sought);
    assert_eq!(said(&harness).as_deref(), Some("Sought for the rite"));
    assert_eq!(eyes(&harness), []);

    // Said once, and said again when it is for more.
    harness.step(300);
    assert_eq!(said(&harness), None);
    let counters = harness.world_mut().get_mut::<Counters>(sexton);
    counters.expect("his counters").set(HERESY, 3);
    harness.step(20);
    let stocks = hangs("sought_once", "once", "Sought for the stocks");
    assert_eq!(mark(&harness), stocks);
    assert_eq!(said(&harness).as_deref(), Some("Sought for the stocks"));
}

#[test]
fn an_eye_stands_over_who_sees_him_and_goes_when_they_do_not() {
    let (mut harness, seer) = watched("pit");
    let sexton = player_entity(&harness);
    let town = townspeople(harness.world());
    let [(saw, _), (late, other)] = [town[0], town[1]];
    assert_eq!(eyes(&harness), [(Some(saw), false)]);
    // Over the mark of a mutter too, which reaches 39 over the middle of who
    // mutters: 30 to its own, half its 14 and its bob.
    let head = high(&harness);
    set_value(&mut harness, seer, "corruption", 0.3);
    let mutters = |harness: &UiHarness| tagged(harness, seer, MUTTERING);
    step_until(&mut harness, 900, "a mutter", mutters);
    assert_eq!(eyes(&harness), [(Some(saw), false)]);
    let drawn = harness.world().get::<Sprite>(seer).expect("drawn").asset_id;
    let sprites = harness.world().resource::<AssetRegistry>();
    let (_, tall) = sprites.sprite_size(drawn).expect("a size");
    let over = high(&harness) - head;
    assert!(over >= 39.0 - 0.5 * tall as f32, "{over} over the head");

    // The rite before one of them, and then another comes: red over the first
    // alone, whom he saw see it.
    let number = act_seen(&mut harness, POWERS, sexton, seer);
    beside(&mut harness, other, Vec2::new(0.0, 80.0));
    assert_eq!(eyes(&harness), [(Some(saw), true), (Some(late), false)]);

    // Through a save, who saw it still did.
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved));
    apart(&mut harness);
    assert_eq!(eyes(&harness), [], "nobody there");
    let [seer, other] = [saw, late].map(|id| saved_as(&harness, id, TEAM).expect("alive"));
    beside(&mut harness, seer, Vec2::new(80.0, 0.0));
    beside(&mut harness, other, Vec2::new(0.0, 80.0));
    assert_eq!(eyes(&harness), [(Some(saw), true), (Some(late), false)]);

    // One goes, and the eye over them: out of the window first, where he still
    // sees them look, and then out of sight.
    let sexton = player_entity(&harness);
    beside(&mut harness, other, Vec2::new(-160.0, -160.0));
    assert!(sees(&harness, other, sexton) && sees(&harness, sexton, other));
    assert_eq!(eyes(&harness), [(Some(saw), true)]);
    beside(&mut harness, other, Vec2::new(0.0, 80.0));
    assert_eq!(eyes(&harness), [(Some(saw), true), (Some(late), false)]);
    beside(&mut harness, other, CORNER - OPEN);
    assert_eq!(eyes(&harness), [(Some(saw), true)]);

    // Told, the law is after him: the mark says so, as red as it was, and no
    // eye does, though they still look at him.
    let warden = warden(&harness);
    harness.step(600);
    assert_eq!(said(&harness), None, "it said what they saw");
    assert!(tell(harness.world_mut(), seer, warden, number));
    harness.step(40);
    assert!(sees(&harness, seer, sexton) && sees(&harness, sexton, seer));
    assert_eq!(eyes(&harness), []);
    assert_eq!(said(&harness).as_deref(), Some("Sought for the rite"));
}

#[test]
fn an_eye_stands_over_the_prior_who_sees_him() {
    let mut harness = alone("pit");
    let sexton = player_entity(&harness);
    let prior = prior::entity(harness.world()).expect("the run's Prior");
    let id = harness
        .world()
        .get::<Saved>(prior)
        .map(|saved| saved.id().0);
    skip_to(&mut harness, 1, 19.7);
    let beside = centre_of(harness.world(), prior).expect("he stands there");
    teleport(harness.world_mut(), sexton, beside + Vec2::new(0.0, 40.0));
    harness.step(40);
    assert_eq!(eyes(&harness), [(id, false)]);
    assert_eq!(mark(&harness), hangs("eye_mind", "mind", "Seen"));

    // He sees the rite, and at eight takes the eye away with him.
    act_seen(&mut harness, POWERS, sexton, prior);
    harness.step(20);
    assert_eq!(eyes(&harness), [(id, true)]);
    let saw = hangs("eye_once", "once", "Seen: the rite");
    assert_eq!(mark(&harness), saw);
    let gone = |harness: &UiHarness| centre_of(harness.world(), prior) == Some(prior::AWAY);
    step_until(&mut harness, 240, "eight o'clock", gone);
    harness.step(40);
    assert_eq!(eyes(&harness), []);
    assert_ne!(mark(&harness), saw);
}

#[test]
fn a_look_he_cannot_see_is_not_shown() {
    let mut harness = alone_at_night("pit");
    let sexton = player_entity(&harness);
    foe(&mut harness, "lamp", Vec2::new(-40.0, 0.0));
    let town = townspeople(harness.world());
    let [(id, neighbour), (late, other)] = [town[0], town[1]];
    let warden = warden(&harness);
    // A Warden in the dark sees him under the lamp, and he does not see him.
    let dark = Vec2::new(200.0, 0.0);
    beside(&mut harness, warden, dark);
    assert!(sees(&harness, warden, sexton) && !sees(&harness, sexton, warden));
    assert_eq!(eyes(&harness), []);
    let lit = hangs("eye_noted", "noted", "In the light");
    assert_eq!(mark(&harness), lit);
    beside(&mut harness, warden, CORNER - OPEN);

    // Nor does he know that a neighbour there saw the rite: in the light they
    // look at him as anyone does.
    beside(&mut harness, neighbour, dark);
    act_seen(&mut harness, POWERS, sexton, neighbour);
    harness.step(20);
    assert_eq!(mark(&harness), lit);
    beside(&mut harness, neighbour, Vec2::new(40.0, 0.0));
    assert_eq!(eyes(&harness), [(Some(id), false)]);
    assert_eq!(mark(&harness), hangs("eye_mind", "mind", "Seen"));
    beside(&mut harness, neighbour, CORNER - OPEN);

    // One who comes upon him at it is there before he has looked round, and at
    // his next look he knows what they saw.
    teleport(harness.world_mut(), other, OPEN + Vec2::new(40.0, 0.0));
    act_seen(&mut harness, POWERS, sexton, other);
    assert!(!sees(&harness, sexton, other), "not yet");
    harness.step(40);
    assert_eq!(eyes(&harness), [(Some(late), true)]);
}
