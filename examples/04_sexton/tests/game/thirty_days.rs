//! Thirty days on the parish's seed, the whole of the spiral. Idle in the
//! square with every hour of it skipped, the law does nothing and a purge
//! called never comes, and his own corruption ends the run. With the engine fed
//! by his own hand each dawn he lives them: the hymn and the lamps hold the
//! dark off him, the Censers burn back what it puts in the town, and a part of
//! the town is left.

use example_04_sexton::features::annals::{Annals, Kind};
use example_04_sexton::features::harm::LastHarm;
use example_04_sexton::features::people::people;
use example_04_sexton::features::purge::{self, Purge};
use example_04_sexton::features::spiral;
use example_04_sexton::game::GAMEPLAY;
use example_04_sexton::shell::game_over::GAME_OVER;
use tungsten::core::Entity;
use tungsten::core::save::Saved;
use tungsten::kit::Health;
use tungsten::testing::UiHarness;

use super::ten_days::{act, feed};
use super::{
    discord, harness, player_entity, put, sim_clock, start, step_until, time_at, top, value,
};

const DAYS: u32 = 30;

/// A fresh run, him in the square.
fn begun() -> (UiHarness, Entity) {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    let sexton = player_entity(&harness);
    put(&mut harness, sexton, "square");
    (harness, sexton)
}

/// Whether he is alive; the screen that ends the run comes up some frames
/// after he is not.
fn lives(harness: &UiHarness) -> bool {
    let health = harness.world().get::<Health>(player_entity(harness));
    health.is_some_and(|health| !health.is_dead())
}

/// Passes the run to 20:00 on `day` as the game's skips do; with `kept`, no
/// further than the seven a purge is due at, and ticked while it burns.
fn pass_day(harness: &mut UiHarness, day: u32, kept: bool) {
    let until = time_at(harness, day, 20.0);
    while lives(harness) && sim_clock(harness).now() < until {
        let now = sim_clock(harness).now();
        let purge = harness.world().resource::<Purge>();
        let due = purge.called.map(|call| call.due).filter(|_| kept);
        let waits = kept && purge.burning.is_some() || due.is_some_and(|due| due <= now);
        if !waits {
            let to = due.map_or(until, |due| due.min(until));
            spiral::pass(harness.world_mut(), to, &[]).expect("the skip runs");
        }
        harness.step(1);
    }
}

/// The night from there, slept where he stands, his needs met on either side.
fn pass_night(harness: &mut UiHarness) {
    if lives(harness) {
        act(harness, "keep");
        act(harness, "night");
        harness.step(2);
    }
}

#[test]
fn idle_the_spiral_ends_the_run() {
    let (mut harness, sexton) = begun();
    let ended = (1..=DAYS).find(|&day| {
        act(&mut harness, "keep");
        pass_day(&mut harness, day, false);
        pass_night(&mut harness);
        !lives(&harness)
    });
    let ended = ended.expect("the run ends");
    println!("idle, the run ends on day {ended}");
    step_until(&mut harness, 120, "the game over", |harness| {
        top(harness) == Some(GAME_OVER)
    });
    // By his own corruption, and by nothing the law did.
    assert_eq!(harness.world().resource::<LastHarm>().kinds, ["corruption"]);
    let annals = harness.world().resource::<Annals>();
    let him = harness.world().get::<Saved>(sexton).expect("saved").id().0;
    let last = annals.of(Kind::Stage).last().expect("his turn");
    assert_eq!(
        (last.subject.id, last.detail.as_str()),
        (Some(him), "corruption.2")
    );
    assert_eq!(annals.of(Kind::Confrontation).count(), 0);
    let ends = annals
        .of(Kind::Purge)
        .filter(|it| it.detail != purge::CALLED);
    assert_eq!(ends.count(), 0);
}

#[test]
fn with_the_lamps_kept_he_lives() {
    let (mut harness, sexton) = begun();
    let (mut his, mut most) = (0.0_f64, 0.0_f64);
    for day in 1..=DAYS {
        act(&mut harness, "keep");
        feed(&mut harness, day);
        pass_day(&mut harness, day, true);
        assert!(lives(&harness), "day {day}: the run ended");
        his = his.max(value(&harness, sexton, "corruption"));
        most = most.max(discord(&harness));
        assert!(his < 0.75, "day {day}: {his}");
        assert!(most < 0.6, "day {day}: {most}");
        pass_night(&mut harness);
        assert!(lives(&harness), "the night of day {day}: the run ended");
    }
    assert_eq!(top(&harness), Some(GAMEPLAY));
    let left = people(harness.world()).len();
    let annals = harness.world().resource::<Annals>();
    let ends = annals
        .of(Kind::Purge)
        .filter(|it| it.detail == purge::ENDED);
    println!(
        "kept, thirty days: his corruption {his:.2} and discord {most:.2} at most, {} purges, {left} of the town",
        ends.count()
    );
    assert!(left >= 5, "{left} of fifteen");
}
