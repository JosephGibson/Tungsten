//! The run's clock and the hour's light: every run starts at the parish
//! calendar's first dawn on the parish's seed, whatever world time the
//! title or the run before it reached, a continue at its save's time, and
//! the ambient and the six lamps follow the hour.

use example_04_sexton::features::parish::{self, LAMP};
use example_04_sexton::features::sexton;
use example_04_sexton::game;
use example_04_sexton::save;
use example_04_sexton::shell::title::{TITLE, TitleState};
use example_04_sexton::shell::{self as game_shell, RunStart};
use tungsten::core::{AmbientLight, Light};
use tungsten::kit::sim::SimClock;
use tungsten::kit::{KitRng, Tags};
use tungsten::testing::UiHarness;

use super::{harness, settle, sim_clock, skip_to, start, time_at, top};

/// Starts a run as the shell does and steps to its first frame: gameplay
/// on top with a new Sexton. The frame that swaps the runs steps the new
/// clock too, its first step, which the run before's entities, alive until
/// that frame's flush, meet with no sim state (gameplay's exit takes it).
/// The next draw of the kit's random stream there, drawn from a copy.
fn first_frame(harness: &mut UiHarness, start: RunStart) -> u32 {
    let before = sexton::entity(harness.world());
    game_shell::start_run(harness.world_mut(), start, None);
    for _ in 0..200 {
        harness.step(1);
        let world = harness.world();
        let entered = top(harness) == Some(game::GAMEPLAY)
            && sexton::entity(world).is_some_and(|sexton| Some(sexton) != before);
        if entered {
            assert!(sim_clock(harness).started(), "the swap's frame steps");
            assert!(before.is_none_or(|old| !world.is_alive(old)), "flushed");
            return world.resource::<KitRng>().clone().next_u32();
        }
    }
    panic!("the run never started");
}

/// World time since `from`, in the clock's steps.
fn steps_since(harness: &UiHarness, from: u64) -> u64 {
    let clock = sim_clock(harness);
    assert!(clock.now() >= from, "{} is before {from}", clock.now());
    (clock.now() - from) / clock.step_ms()
}

#[test]
fn a_run_starts_at_the_first_dawn_after_any_title_or_run() {
    let mut harness = harness();
    // The title's clock runs: 600 frames at 20 times are 16 world hours.
    SimClock::set_speed(harness.world_mut(), 20.0);
    harness.step(600);
    let title = sim_clock(&harness).calendar();
    assert!(
        (title.day, title.hour) > (1, 12.0),
        "the title's clock ran on: day {} at {}",
        title.day,
        title.hour
    );
    SimClock::set_speed(harness.world_mut(), 1.0);
    let seed = parish::data(harness.world()).expect("the parish").seed;

    // A New Game: the first day's dawn, on the parish's seed.
    let first_draw = first_frame(&mut harness, RunStart::default());
    let dawn = time_at(&harness, 1, 6.0);
    assert_eq!(dawn, sim_clock(&harness).calendar_in_use().start_ms());
    let steps = steps_since(&harness, dawn);
    assert!(steps <= 2, "{steps} steps past the first dawn");
    assert_eq!(sim_clock(&harness).calendar().day, 1);
    assert_eq!(sim_clock(&harness).seed(), seed);
    assert_eq!(harness.world().resource::<KitRng>().seed(), seed);

    // A Retry at 19:00, straight from gameplay: the first dawn again, the
    // kit's random stream where the first run's began.
    settle(&mut harness);
    skip_to(&mut harness, 1, 19.0);
    assert_eq!(sim_clock(&harness).calendar().whole_hour(), 19);
    let second_draw = first_frame(&mut harness, RunStart::default());
    let steps = steps_since(&harness, dawn);
    assert!(steps <= 2, "{steps} steps past the first dawn");
    assert_eq!(sim_clock(&harness).calendar().day, 1);
    assert_eq!(sim_clock(&harness).seed(), seed);
    assert_eq!(second_draw, first_draw, "the stream starts again");

    // A save at 14:00, the title for three more world hours, a Continue:
    // the save's time.
    settle(&mut harness);
    skip_to(&mut harness, 1, 14.0);
    let saved = save::capture(harness.world()).expect("the run saves");
    let saved_at = sim_clock(&harness).now();
    game_shell::goto(harness.world_mut(), TitleState::default());
    settle(&mut harness);
    assert_eq!(top(&harness), Some(TITLE));
    SimClock::set_speed(harness.world_mut(), 20.0);
    harness.step(120);
    SimClock::set_speed(harness.world_mut(), 1.0);
    assert!(sim_clock(&harness).calendar().hour > 16.0, "the title ran");
    first_frame(&mut harness, RunStart::from(saved));
    let steps = steps_since(&harness, saved_at);
    assert!(steps <= 2, "{steps} steps past the save's time");
    assert_eq!(sim_clock(&harness).calendar().whole_hour(), 14);
    assert_eq!(sim_clock(&harness).seed(), seed);
}

/// Each lamp's intensity.
fn lamps(harness: &UiHarness) -> Vec<f32> {
    harness
        .world()
        .query::<(&Tags, &Light)>()
        .filter(|(tags, _)| tags.has(LAMP))
        .map(|(_, light)| light.intensity)
        .collect()
}

/// The ambient written, by channel.
fn ambient(harness: &UiHarness) -> [f32; 3] {
    harness.world().resource::<AmbientLight>().0.to_array()
}

#[test]
fn the_ambient_and_the_lamps_follow_the_hour() {
    let mut harness = harness();
    start(&mut harness);
    let light = parish::data(harness.world()).expect("the parish").light;
    assert_eq!(lamps(&harness).len(), 6);
    let near = |a: [f32; 3], b: [f32; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-5);

    // Noon: the day's colour, every lamp out.
    skip_to(&mut harness, 1, 12.0);
    assert!(
        near(ambient(&harness), light.day),
        "{:?}",
        ambient(&harness)
    );
    assert_eq!(lamps(&harness), [0.0; 6]);

    // 19:00, half through dusk: between the two, each lamp part lit.
    skip_to(&mut harness, 1, 19.0);
    let dusk = ambient(&harness);
    for i in 0..3 {
        assert!(
            light.night[i] < dusk[i] && dusk[i] < light.day[i],
            "channel {i} between night and day: {dusk:?}"
        );
    }
    for lamp in lamps(&harness) {
        assert!(0.0 < lamp && lamp < light.lamp, "part lit: {lamp}");
    }

    // 23:00: the night's colour, each lamp at full.
    skip_to(&mut harness, 1, 23.0);
    assert!(
        near(ambient(&harness), light.night),
        "{:?}",
        ambient(&harness)
    );
    assert_eq!(lamps(&harness), [light.lamp; 6]);
}
