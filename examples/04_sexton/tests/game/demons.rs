//! The outside's kinds (SX12): four demons, each taking another of his
//! fuels, and raiders; the warning each gives out of the dark before its
//! first blow; a foe struck from afar that turns to him; and a fifth kind
//! from a file.

use std::path::PathBuf;

use example_04_sexton::features::skills;
use tungsten::core::assets::AssetRegistry;
use tungsten::core::components::{Light, Sprite};
use tungsten::core::physics::teleport;
use tungsten::core::{DataRef, Entity, EventCursor, EventQueue, StagedLoad, Vec2};
use tungsten::kit::{
    AbilityUsed, Damaged, EffectRequest, Health, Mind, Navigator, Pattern, Perception, Tags,
    make_noise, reservation_of,
};
use tungsten::testing::UiHarness;

use super::skills::{Watch, press};
use super::{
    at, foe, harness, keep, mend, player_entity, quiet_site, set_value, skip_to, start, stat,
    step_until, tagged, to_site, value,
};

/// Each kind by its prefab, with what its blow is.
const KINDS: [(&str, &str); 5] = [
    ("starveling", "claw"),
    ("gleaner", "pilfer"),
    ("hush", "hush"),
    ("gloam", "gloam"),
    ("raider", "shot"),
];

/// Him on the site with no foe but the test's, at `hour`.
fn out(hour: f64) -> UiHarness {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    skip_to(&mut harness, 1, hour);
    keep(&mut harness);
    harness.step(2);
    harness
}

/// The damage types of each new hit on him since the last look.
fn blows(harness: &UiHarness, cursor: &mut EventCursor<Damaged>) -> Vec<String> {
    let world = harness.world();
    let sexton = player_entity(harness);
    let hits = cursor.read(world.resource::<EventQueue<Damaged>>());
    let mut kinds = Vec::new();
    for hit in hits.filter(|hit| hit.entity == sexton && hit.amount > 0.0) {
        kinds.extend(hit.kinds.names(world).into_iter().map(str::to_owned));
    }
    kinds
}

/// Whether `foe` pressed an ability since the last look.
fn strikes(harness: &UiHarness, cursor: &mut EventCursor<AbilityUsed>, foe: Entity) -> bool {
    let queue = harness.world().resource::<EventQueue<AbilityUsed>>();
    cursor.read(queue).filter(|used| used.entity == foe).count() > 0
}

#[test]
fn each_demon_takes_a_fuel_of_its_own() {
    for (kind, blow) in KINDS.into_iter().take(4) {
        let mut harness = out(12.0);
        let sexton = player_entity(&harness);
        for (fuel, to) in [("supply", 6.0), ("faith", 0.8), ("corruption", 0.1)] {
            set_value(&mut harness, sexton, fuel, to);
        }
        harness.step(1);
        let read = |harness: &UiHarness| {
            let sim = ["supply", "faith", "corruption"].map(|fuel| value(harness, sexton, fuel));
            (f64::from(stat(harness, "max_stamina")), sim)
        };
        let (flesh, before) = read(&harness);
        foe(&mut harness, kind, Vec2::new(90.0, 0.0));
        let mut hits = EventCursor::new();
        let mut landed = Vec::new();
        for _ in 0..600 {
            mend(&mut harness);
            harness.step(1);
            landed.extend(blows(&harness, &mut hits));
            if landed.len() >= 2 {
                break;
            }
        }
        harness.step(3);
        assert_eq!(landed, [blow, blow], "{kind}");
        let (flesh_left, after) = read(&harness);
        let took = [0, 1, 2].map(|at| ((after[at] - before[at]) * 100.0).round() / 100.0);
        let want = match kind {
            "gleaner" => [-2.0, 0.0, 0.0],
            "hush" => [0.0, -0.3, 0.0],
            "gloam" => [0.0, 0.0, 0.1],
            _ => [0.0, 0.0, 0.0],
        };
        assert_eq!(took, want, "{kind}");
        assert!(kind == "starveling" || flesh_left == flesh, "{kind}");
    }
}

#[test]
fn no_demon_carries_him_past_the_marks() {
    let mut harness = out(12.0);
    let sexton = player_entity(&harness);
    let cap = f64::from(stat(&harness, "corruption_cap"));
    set_value(&mut harness, sexton, "corruption", cap - 0.02);
    foe(&mut harness, "gloam", Vec2::new(60.0, 0.0));
    let mut hits = EventCursor::new();
    let mut landed = 0;
    for _ in 0..600 {
        mend(&mut harness);
        harness.step(1);
        landed += blows(&harness, &mut hits).len();
    }
    assert!(landed >= 2, "{landed}");
    assert!((value(&harness, sexton, "corruption") - cap).abs() < 1e-6);
}

/// The frames a player has from a warning to the blow: half a second.
const NOTICE: u32 = 30;

/// What a kind warns by: its sound, and the picture it shows, a demon's eyes
/// or the glint of a raider's gun.
fn warning(kind: &str) -> (&'static str, String) {
    match kind {
        "raider" => ("click", "raider_glint".to_owned()),
        _ => ("growl", format!("{kind}_eyes")),
    }
}

/// How often `sound` has played since the log was cleared.
fn heard(harness: &UiHarness, sound: &str) -> usize {
    harness.harness().plays(sound).len()
}

/// How many entities show the picture `sprite`.
fn shown(harness: &UiHarness, sprite: &str) -> usize {
    let world = harness.world();
    let pictures = world.resource::<AssetRegistry>();
    let id = pictures.sprite_id(sprite).expect("its picture");
    let all = world.query::<(&Sprite,)>();
    all.filter(|(it,)| it.asset_id == id).count()
}

/// How one comes to notice him in the dark: by a noise of his, by a step of
/// his inside what it sees, or by a lamp lit beside him.
#[derive(Debug, Clone, Copy, PartialEq)]
enum How {
    Noise,
    Step(f32),
    Lamp,
}

#[test]
fn each_kind_warns_him_out_of_the_dark_before_its_first_blow() {
    for (kind, blow) in KINDS {
        // A raider with its lantern out, which would show it, and then lit.
        let mut ways = vec![
            (false, 150.0, How::Noise),
            (false, 52.0, How::Step(8.0)),
            (false, 200.0, How::Lamp),
        ];
        if kind == "raider" {
            ways.extend([(true, 200.0, How::Noise), (true, 160.0, How::Step(30.0))]);
        }
        for (lit, off, how) in ways {
            let mut harness = out(23.0);
            let sexton = player_entity(&harness);
            let foe_of = |harness: &mut UiHarness, prefab: &str, off: f32| {
                foe(harness, prefab, Vec2::new(off, 0.0))
            };
            let foe = foe_of(&mut harness, kind, off);
            if !lit {
                harness.world_mut().remove_component::<Light>(foe);
            }
            harness.step(30);
            assert!(!tagged(&harness, foe, "state.roused"), "{kind}: at rest");
            harness.harness_mut().clear_audio_log();
            let here = at(&harness);
            match how {
                How::Noise => make_noise(harness.world_mut(), here, 400.0, Some(sexton)),
                How::Step(by) => {
                    teleport(harness.world_mut(), sexton, here + Vec2::new(by, 0.0));
                }
                How::Lamp => _ = foe_of(&mut harness, "lamp", -20.0),
            }
            let (sound, picture) = warning(kind);
            let (mut hits, mut warned, mut roused) = (EventCursor::new(), None, None);
            let (mut sign, mut first) = (None, None);
            for frame in 0..900_u32 {
                mend(&mut harness);
                harness.step(1);
                if warned.is_none() && heard(&harness, sound) > 0 {
                    let sight = harness.world().get::<Perception>(sexton);
                    warned = Some((frame, sight.expect("his sight").sees(foe)));
                }
                if roused.is_none() && tagged(&harness, foe, "state.roused") {
                    roused = Some(frame);
                }
                if sign.is_none() && shown(&harness, &picture) > 0 {
                    sign = Some(frame);
                }
                if blows(&harness, &mut hits).iter().any(|it| it == blow) {
                    first = Some(frame);
                    break;
                }
            }
            let case = format!("{kind} from {off} by {how:?}, lit {lit}");
            let ((warned, seen), first) = (warned.expect(&case), first.expect(&case));
            let (roused, sign) = (roused.expect(&case), sign.expect(&case));
            println!("{case}: warned at {warned}, seen {seen}, shows {sign}, struck at {first}");
            // Its sound as it notices him, a demon's eyes with it; and from
            // afar the dark hides it still.
            let case = format!("{case}: {warned}, {roused}, {sign}, {first}");
            assert!(roused.abs_diff(warned) <= 1, "{case}");
            assert!(kind == "raider" || sign.abs_diff(warned) <= 2, "{case}");
            assert!(!seen || lit || off < 100.0, "{case}");
            assert!(first >= warned.max(sign) + NOTICE, "{case}");
        }
    }
}

#[test]
fn one_warning_hides_no_other() {
    for (kind, _) in KINDS {
        let mut harness = out(23.0);
        let sexton = player_entity(&harness);
        // Two lanterns together would show him to a raider at once.
        let two = [-150.0, 150.0].map(|side| {
            let one = foe(&mut harness, kind, Vec2::new(side, 0.0));
            harness.world_mut().remove_component::<Light>(one);
            one
        });
        harness.step(30);
        let roused = |foe: &Entity| tagged(&harness, *foe, "state.roused");
        assert!(!two.iter().any(roused), "{kind}: at rest");
        harness.harness_mut().clear_audio_log();
        // A noise that one of them hears, and a fifth of a second later one
        // for the other.
        let (here, (sound, picture)) = (at(&harness), warning(kind));
        for (side, count) in [(-60.0, 1), (60.0, 2)] {
            let near = here + Vec2::new(side, 0.0);
            make_noise(harness.world_mut(), near, 200.0, Some(sexton));
            harness.step(12);
            assert_eq!(heard(&harness, sound), count, "{kind}");
            let eyes = shown(&harness, &picture);
            assert!(kind == "raider" || eyes == count, "{kind}: {eyes}");
        }
    }
}

#[test]
fn a_blow_can_be_walked_out_of() {
    for (kind, blow) in KINDS.into_iter().take(3) {
        let mut harness = out(12.0);
        let foe = foe(&mut harness, kind, Vec2::new(60.0, 0.0));
        let mut pressed = EventCursor::new();
        let mut hits = EventCursor::new();
        for _ in 0..600 {
            harness.step(1);
            if strikes(&harness, &mut pressed, foe) {
                break;
            }
        }
        let _ = blows(&harness, &mut hits);
        // Away from it at his own pace for as long as it winds up.
        harness.harness_mut().press_action("move_left");
        for _ in 0..60 {
            harness.step(1);
            let landed = blows(&harness, &mut hits);
            assert!(!landed.iter().any(|it| it == blow), "{kind}");
        }
        harness.harness_mut().release_action("move_left");
    }
}

#[test]
fn one_stilled_as_it_winds_up_strikes_nobody() {
    for (kind, _) in KINDS {
        let mut harness = out(12.0);
        let foe = foe(&mut harness, kind, Vec2::new(40.0, 0.0));
        let (mut pressed, mut hits) = (EventCursor::new(), EventCursor::new());
        for _ in 0..600 {
            harness.step(1);
            if strikes(&harness, &mut pressed, foe) {
                break;
            }
        }
        let _ = blows(&harness, &mut hits);
        let fuels = |harness: &UiHarness| {
            let sexton = player_entity(harness);
            ["supply", "faith", "corruption"].map(|fuel| value(harness, sexton, fuel))
        };
        let before = fuels(&harness);
        let still = EffectRequest::new(foe, DataRef::by_id("stilled"));
        still.apply(harness.world_mut());
        for _ in 0..85 {
            harness.step(1);
            assert_eq!(blows(&harness, &mut hits), [""; 0], "{kind}");
        }
        assert_eq!(fuels(&harness), before, "{kind}");
    }
}

/// Each skill that hurts, by how far off it may strike a body.
const STRIKES: [(&str, f32); 11] = [
    ("saw", 41.0),
    ("scythe", 47.0),
    ("spade", 61.0),
    ("mallet", 45.0),
    ("gun", 340.0),
    ("nails", 258.0),
    ("scatter", 138.0),
    ("hallow", 47.0),
    ("toll", 103.0),
    ("wrack", 147.0),
    ("maw", 128.0),
];

#[test]
fn whatever_strikes_a_foe_from_the_dark_turns_it_on_him() {
    for (skill, away) in STRIKES {
        let mut harness = out(23.0);
        let sexton = player_entity(&harness);
        for (fuel, to) in [("supply", 9.0), ("faith", 1.0)] {
            set_value(&mut harness, sexton, fuel, to);
        }
        let foe = foe(&mut harness, "starveling", Vec2::new(0.0, away));
        let world = harness.world_mut();
        world.remove_component::<Mind>(foe);
        world.remove_component::<Navigator>(foe);
        world.remove_component::<Pattern>(foe);
        harness.step(30);
        assert_eq!(sense(&harness, foe).is_some(), away < 48.0, "{skill}");
        let toward = at(&harness) + Vec2::new(0.0, 90.0);
        skills::systems::put(harness.world_mut(), skill).expect("it is his");
        let slot = skills::slot_of(harness.world(), skill)
            .expect("a slot")
            .slot
            .clone();
        let used = press(
            &mut harness,
            &mut Watch::default(),
            &format!("skill_{slot}"),
            toward,
        );
        assert_eq!(used, [skill]);
        let struck = |harness: &UiHarness| {
            let health = harness.world().get::<Health>(foe);
            health.is_none_or(|health| health.current() < health.max())
        };
        step_until(&mut harness, 120, skill, struck);
        assert!(sense(&harness, foe).is_some(), "{skill} at {away}");
    }
}

/// The sense by which `foe` last sensed anyone.
fn sense(harness: &UiHarness, foe: Entity) -> Option<&'static str> {
    let sight = harness.world().get::<Perception>(foe)?;
    sight.freshest().map(|last| last.sense().name())
}

#[test]
fn the_risen_draw_his_foes() {
    let mut harness = out(12.0);
    let here = at(&harness);
    let sexton = player_entity(&harness);
    let thrall = foe(&mut harness, "thrall", Vec2::new(150.0, 0.0));
    let mut near = Vec::new();
    for off in [Vec2::new(200.0, 10.0), Vec2::new(200.0, -30.0)] {
        near.push(foe(&mut harness, "starveling", off));
    }
    let full = harness
        .world()
        .get::<Health>(sexton)
        .expect("his")
        .current();
    step_until(&mut harness, 400, "a claw in the thrall", |harness| {
        let health = harness.world().get::<Health>(thrall);
        health.is_none_or(|health| health.current() < health.max())
    });
    assert_eq!(
        harness
            .world()
            .get::<Health>(sexton)
            .expect("his")
            .current(),
        full
    );
    assert!(at(&harness).distance(here) < 1.0);
    // Nor does the sight of one lead a foe to him while he is veiled, though
    // he is the nearer.
    for foe in near {
        if harness.world().is_alive(foe) {
            harness.world_mut().despawn(foe);
        }
    }
    let tags = harness.world_mut().get_mut::<Tags>(sexton).expect("his");
    let _ = tags.insert("state.veiled");
    let _ = foe(&mut harness, "thrall", Vec2::new(150.0, 40.0));
    let hunter = foe(&mut harness, "starveling", Vec2::new(60.0, 20.0));
    let mut hits = EventCursor::new();
    for _ in 0..240 {
        harness.step(1);
        assert_eq!(blows(&harness, &mut hits), Vec::<String>::new());
        let held = reservation_of(harness.world(), hunter);
        assert!(
            held.is_none_or(|held| held.object() != sexton),
            "it is after him"
        );
    }
}

#[test]
fn a_fifth_kind_loads_from_a_file() {
    let mut harness = out(12.0);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/foe.json");
    let mut staged = StagedLoad::new();
    staged.add_prefab("husk", path).expect("it loads");
    staged.commit(harness.world_mut()).expect("it commits");
    let husk = foe(&mut harness, "husk", Vec2::new(80.0, 0.0));
    let mut hits = EventCursor::new();
    let (mut landed, mut warned) = (Vec::new(), false);
    for _ in 0..400 {
        mend(&mut harness);
        harness.step(1);
        let blows = blows(&harness, &mut hits);
        assert!(warned || blows.is_empty(), "a blow with no warning");
        warned |= tagged(&harness, husk, "state.roused");
        landed.extend(blows);
    }
    assert!(landed.iter().any(|kind| kind == "claw"), "{landed:?}");
}
