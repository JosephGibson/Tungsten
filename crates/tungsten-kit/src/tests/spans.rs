use super::*;

/// World milliseconds in `hours`.
fn ms(hours: f64) -> u64 {
    (hours * MS_PER_HOUR).round() as u64
}

#[test]
fn a_rate_span_moves_linearly_and_holds_at_its_clamps() {
    // Falling at 0.125 an hour from 0.5 (exact in binary): 0 at 4 h.
    let falling = Span::new(0.5, 0, Motion::Rate(-0.125), 0.0, 1.0);
    assert_eq!(falling.value_at(ms(1.0)), 0.375);
    assert_eq!(falling.value_at(ms(2.0)), 0.25);
    assert_eq!(falling.limit(), Some((ms(4.0), 0.0)));
    assert_eq!(falling.value_at(ms(4.0)), 0.0);
    assert_eq!(falling.value_at(ms(40.0)), 0.0, "held at its floor");
    // Rising at 0.25 an hour: its ceiling at 2 h, held there.
    let rising = Span::new(0.5, ms(10.0), Motion::Rate(0.25), 0.0, 1.0);
    assert_eq!(rising.value_at(ms(11.0)), 0.75);
    assert_eq!(rising.limit(), Some((ms(12.0), 1.0)));
    assert_eq!(rising.value_at(ms(13.0)), 1.0);
    // Before its anchor it reads its anchor.
    assert_eq!(rising.value_at(0), 0.5);
    // At its bound, pushed outward, or toward an open bound: no limit.
    let held = Span::new(1.0, 0, Motion::Rate(0.25), 0.0, 1.0);
    assert_eq!((held.limit(), held.value_at(ms(5.0))), (None, 1.0));
    let open = Span::new(0.0, 0, Motion::Rate(2.0), f64::NEG_INFINITY, f64::INFINITY);
    assert_eq!((open.limit(), open.value_at(ms(3.0))), (None, 6.0));
    // An anchor outside its bounds starts clamped.
    assert_eq!(Span::new(1.5, 0, Motion::Rate(0.0), 0.0, 1.0).x0, 1.0);
}

#[test]
fn a_toward_span_moves_at_its_up_or_down_rate_and_holds_at_the_target() {
    let motion = Motion::Toward {
        target: 0.5,
        up: 0.125,
        down: 0.0625,
    };
    // Below the target: up at 0.125 an hour, there at 2 h.
    let up = Span::new(0.25, 0, motion, 0.0, 1.0);
    assert_eq!(up.value_at(ms(1.0)), 0.375);
    assert_eq!(up.limit(), Some((ms(2.0), 0.5)));
    assert_eq!(up.value_at(ms(9.0)), 0.5, "held at the target");
    // Above it: down at 0.0625 an hour, there at 4 h.
    let down = Span::new(0.75, 0, motion, 0.0, 1.0);
    assert_eq!(down.value_at(ms(2.0)), 0.625);
    assert_eq!(down.limit(), Some((ms(4.0), 0.5)));
    // A target past its ceiling stops at the ceiling.
    let past = Span::new(
        0.75,
        0,
        Motion::Toward {
            target: 3.0,
            up: 0.125,
            down: 0.0,
        },
        0.0,
        1.0,
    );
    assert_eq!(past.limit(), Some((ms(2.0), 1.0)));
    // At the target, or with no rate its way, it holds.
    assert_eq!(Span::new(0.5, 0, motion, 0.0, 1.0).limit(), None);
    let stuck = Motion::Toward {
        target: 0.5,
        up: 0.0,
        down: 1.0,
    };
    assert_eq!(Span::new(0.25, 0, stuck, 0.0, 1.0).value_at(ms(3.0)), 0.25);
}

#[test]
fn an_approach_span_follows_its_exponential_and_never_crosses_its_target() {
    let motion = Motion::Approach {
        target: 35.4,
        k: 0.8,
    };
    let body = Span::new(36.8, 0, motion, 25.0, 45.0);
    let expected = 35.4 + (36.8 - 35.4) * (-0.8_f64).exp();
    assert_eq!(body.value_at(ms(1.0)).to_bits(), expected.to_bits());
    assert_eq!(
        body.limit(),
        None,
        "a target inside its bounds is never reached"
    );
    for hours in [10.0, 100.0, 1000.0] {
        assert!(body.value_at(ms(hours)) >= 35.4, "{hours} h");
    }
    // Crossing 36 on the way down, at -ln((36 − T)/(x₀ − T))/k.
    let exact = -((36.0 - 35.4) / (36.8 - 35.4_f64)).ln() / 0.8;
    let at = body.crossing(36.0, false, false).unwrap();
    assert_eq!(at, (exact * MS_PER_HOUR).ceil() as u64);
    assert!(body.value_at(at) <= 36.0 && body.value_at(at - 1) > 36.0);
    assert_eq!(body.crossing(35.4, false, false), None, "its target");
    assert_eq!(body.crossing(35.0, false, false), None, "past its target");
    assert_eq!(body.crossing(37.0, true, false), None, "the other way");
    // A target past a bound reaches the bound and holds there.
    let hot = Span::new(
        44.0,
        0,
        Motion::Approach {
            target: 50.0,
            k: 1.0,
        },
        25.0,
        45.0,
    );
    let (at, stop) = hot.limit().unwrap();
    assert_eq!(stop, 45.0);
    let exact = -((45.0 - 50.0) / (44.0 - 50.0_f64)).ln();
    assert_eq!(at, (exact * MS_PER_HOUR).ceil() as u64);
    assert_eq!(hot.value_at(at), 45.0);
    assert_eq!(hot.value_at(at + ms(5.0)), 45.0);
}

#[test]
fn crossings_round_up_to_the_next_millisecond_and_keep_one_on_a_fixed_events_time() {
    // A crossing on a millisecond: there, or one later when strict.
    let falling = Span::new(0.5, 0, Motion::Rate(-0.125), 0.0, 1.0);
    assert_eq!(falling.crossing(0.25, false, false), Some(ms(2.0)));
    assert_eq!(falling.crossing(0.25, false, true), Some(ms(2.0) + 1));
    // A crossing between two: the next one, never before it.
    let rising = Span::new(0.0, 1_000, Motion::Rate(1.0), 0.0, 1.0);
    let at = rising.crossing(1.0 / 7.0, true, false).unwrap();
    assert_eq!(at, 1_000 + (MS_PER_HOUR / 7.0).ceil() as u64);
    assert!(rising.value_at(at) >= 1.0 / 7.0 && rising.value_at(at - 1) < 1.0 / 7.0);
    // Past already: its anchor's millisecond plus one; never there: none.
    assert_eq!(falling.crossing(0.75, false, false), Some(1));
    assert_eq!(falling.crossing(0.75, true, false), None);
    // At its bound: reached, never passed.
    assert_eq!(falling.crossing(0.0, false, false), Some(ms(4.0)));
    assert_eq!(falling.crossing(0.0, false, true), None);
    assert_eq!(falling.crossing(-0.5, false, false), None);
    // A stop that falls on a fixed event's time (the hour) is that event's:
    // read there, the value is the stop, not a hair short of it.
    let hour = ms(4.0);
    assert_eq!(falling.limit().map(|(at, _)| at), Some(hour));
    assert_eq!(falling.value_at(hour), 0.0);
    let level = falling.crossing(0.125, false, false).unwrap();
    assert_eq!(level, ms(3.0));
    assert!(falling.value_at(level) <= 0.125);
}

#[test]
fn a_residue_at_a_zero_crossing_snaps_to_zero() {
    // 0.1 falling at 0.19 an hour: the exact hours leave a residue above 0
    // in `f64`, which looped the design's reference engine.
    let span = Span::new(0.1, 0, Motion::Rate(-0.19), 0.0, 1.0);
    let hours = (0.0 - 0.1) / -0.19;
    let residue = 0.1 + -0.19 * hours;
    assert!(residue > 0.0, "{residue}");
    let (at, stop) = span.limit().unwrap();
    assert_eq!(stop, 0.0);
    assert_eq!(span.value_at(at).to_bits(), 0.0_f64.to_bits());
    // Anchored there, it holds: no event comes again.
    let held = Span::new(span.value_at(at), at, Motion::Rate(-0.19), 0.0, 1.0);
    assert_eq!(held.limit(), None);
    assert_eq!(held.crossing(0.0, false, true), None);
}
