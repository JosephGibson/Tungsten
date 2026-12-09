use super::*;
use glam::Vec2;

const EPS: f32 = 1.0e-4;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < EPS
}

/// A map over `n` directions holding `interest` and `danger` from index 0.
fn map_of(n: usize, interest: &[f32], danger: &[f32]) -> ContextMap {
    let mut map = ContextMap::new(n);
    map.interest[..interest.len()].copy_from_slice(interest);
    map.danger[..danger.len()].copy_from_slice(danger);
    map
}

/// The writes of one lobe toward `toward` at `strength`.
fn lobe_of(units: &[Vec2], toward: Vec2, strength: f32) -> Writes {
    let mut writes = Writes::default();
    writes.lobe(units, toward.normalize(), strength);
    writes
}

fn same(a: &Writes, b: &Writes) -> bool {
    a.interest
        .iter()
        .zip(&b.interest)
        .chain(a.danger.iter().zip(&b.danger))
        .all(|(x, y)| close(*x, *y))
}

/// The heading's angle in directions of `n` from east.
fn turned(heading: Vec2, n: usize) -> f32 {
    heading.y.atan2(heading.x) / (TAU / n as f32)
}

#[test]
fn directions_start_east_and_turn_toward_y() {
    let units = directions(16);
    assert_eq!(units[0], Vec2::X);
    assert!(units[4].abs_diff_eq(Vec2::Y, EPS));
    assert!(units[8].abs_diff_eq(-Vec2::X, EPS));
    assert!(units[16..].iter().all(|unit| *unit == Vec2::ZERO));
    assert_eq!(ContextMap::new(2).n, LEAST_DIRECTIONS);
    assert_eq!(ContextMap::new(64).n, MOST_DIRECTIONS);
}

#[test]
fn a_lobe_keeps_half_its_interest_to_the_side_and_none_behind() {
    let units = directions(8);
    let writes = lobe_of(&units[..8], Vec2::X, 0.8);
    assert!(close(writes.interest[0], 0.8));
    assert!(close(writes.interest[2], 0.4), "a side step keeps half");
    assert!(close(writes.interest[4], 0.0), "the way back none");
    assert!(writes.interest[1] > writes.interest[2]);
    let mut none = Writes::default();
    none.lobe(&units[..8], Vec2::ZERO, 1.0);
    none.lobe(&units[..8], Vec2::X, 0.0);
    none.lobe(&units[..8], Vec2::X, f32::NAN);
    assert!(none.interest.iter().all(|interest| *interest == 0.0));
}

#[test]
fn danger_from_a_point_reads_its_front_half_alone() {
    let units = directions(8);
    let mut writes = Writes::default();
    writes.toward(&units[..8], Vec2::X, 0.5);
    assert!(close(writes.danger[0], 0.5));
    assert!(close(
        writes.danger[1],
        0.5 * std::f32::consts::FRAC_1_SQRT_2
    ));
    assert!(close(writes.danger[2], 0.0));
    assert_eq!(writes.danger[4], 0.0);
    assert!(writes.interest.iter().all(|interest| *interest == 0.0));
}

#[test]
fn danger_stops_at_one_after_its_weight_and_an_overlap() {
    let units = directions(8);
    let mut writes = Writes::default();
    writes.toward(&units[..8], Vec2::X, 0.8);
    writes.toward(&units[..8], Vec2::X, 0.8);
    assert!(close(writes.danger[0], 1.6), "an overlap adds");
    let mut map = ContextMap::new(8);
    map.add(0, 0.5, &writes);
    assert!(close(map.danger[0], 0.8), "under 1 after its weight");
    map.add(1, 2.0, &writes);
    assert_eq!(map.danger[0], 1.0, "stopped at 1 after its weight");
    assert_eq!(map.danger_by[0].map(|(by, _)| by), Some(1));
    let mut small = Writes::default();
    small.toward(&units[..8], Vec2::X, 0.1);
    map.add(2, 1.0, &small);
    assert_eq!(map.danger[0], 1.0, "the largest, not the sum");
    assert_eq!(map.danger_by[0].map(|(by, _)| by), Some(1));
    assert!(
        map.danger[..8]
            .iter()
            .all(|danger| (0.0..=1.0).contains(danger))
    );
}

#[test]
fn interest_sums_over_contributors_and_names_the_largest() {
    let units = directions(8);
    let mut map = ContextMap::new(8);
    map.add(0, 1.0, &lobe_of(&units[..8], Vec2::X, 0.25));
    map.add(1, 1.0, &lobe_of(&units[..8], Vec2::X, 0.5));
    assert!(close(map.interest[0], 0.75));
    assert_eq!(map.interest_by[0].map(|(by, _)| by), Some(1));
    map.add(2, 0.0, &lobe_of(&units[..8], Vec2::X, 1.0));
    assert!(close(map.interest[0], 0.75), "a zero weight adds nothing");
    map.add(3, 2.0, &lobe_of(&units[..8], Vec2::Y, 1.0));
    assert!(close(map.interest[2], 2.0 + 0.375));
    assert_eq!(map.interest_by[2].map(|(by, _)| by), Some(3));
}

#[test]
fn the_mask_keeps_directions_within_its_tolerance_of_the_lowest() {
    let units = directions(4);
    let map = map_of(4, &[1.0; 4], &[0.1, 0.14, 0.2, 0.1]);
    let choice = choose(&map, &units[..4], 0.05, 0.0, None);
    assert_eq!(choice.masked, 0b0100);
    let tight = choose(&map, &units[..4], 0.0, 0.0, None);
    assert_eq!(tight.masked, 0b0110);
}

#[test]
fn a_masked_direction_never_wins_whatever_its_interest() {
    let units = directions(4);
    let map = map_of(4, &[0.2, 5.0, 0.3, 0.0], &[0.0, 0.9, 0.0, 0.0]);
    let choice = choose(&map, &units[..4], 0.05, 0.0, None);
    assert_eq!(choice.masked, 0b0010);
    assert_eq!(choice.winner, Some(2));
}

#[test]
fn inertia_chooses_but_never_speeds() {
    let units = directions(8);
    let map = map_of(8, &[0.5, 0.0, 0.0, 0.0, 0.52], &[]);
    assert_eq!(choose(&map, &units[..8], 0.05, 0.1, None).winner, Some(4));
    let kept = choose(&map, &units[..8], 0.05, 0.1, Some(Vec2::new(3.0, 0.2)));
    assert_eq!(kept.winner, Some(0), "the last heading's direction kept");
    assert!(
        close(kept.speed, 0.5),
        "its own interest, not the inertia's"
    );
    assert!(kept.heading.abs_diff_eq(Vec2::X, EPS));
}

#[test]
fn inertia_never_revives_a_direction_without_interest() {
    let units = directions(8);
    let map = map_of(8, &[0.0, 0.0, 0.3], &[]);
    let choice = choose(&map, &units[..8], 0.05, 10.0, Some(Vec2::X));
    assert_eq!(choice.winner, Some(2));
}

#[test]
fn a_holder_stands_once_interest_is_gone_with_a_last_heading_set() {
    let units = directions(8);
    let gone = map_of(8, &[], &[0.3; 8]);
    let choice = choose(&gone, &units[..8], 0.05, 1.0, Some(Vec2::Y));
    assert_eq!(
        choice,
        Choice {
            winner: None,
            masked: 0,
            heading: Vec2::ZERO,
            speed: 0.0,
        }
    );
    assert_eq!(choice.movement(), Vec2::ZERO);
    let walled = map_of(8, &[0.0, 0.0, 1.0], &[0.0, 0.0, 1.0]);
    let choice = choose(&walled, &units[..8], 0.05, 1.0, Some(Vec2::Y));
    assert_eq!(
        choice.winner, None,
        "interest only where the danger is 1: the fallback moves nothing"
    );
    assert_eq!(choice.masked, 0b100);
    let crowded = map_of(8, &[0.0, 0.0, 1.0], &[0.0, 0.0, 0.6]);
    let choice = choose(&crowded, &units[..8], 0.05, 1.0, Some(Vec2::Y));
    assert_eq!(choice.winner, Some(2), "under 1 the fallback takes it");
    assert!(close(choice.speed, 0.4), "{}", choice.speed);
}

#[test]
fn with_no_open_direction_of_interest_the_least_dangerous_of_interest_wins() {
    // East's lobe over four directions; west alone open, with no interest.
    let units = directions(4);
    let map = map_of(4, &[1.0, 0.5, 0.0, 0.5], &[0.6, 0.3, 0.0, 0.4]);
    let choice = choose(&map, &units[..4], 0.05, 0.0, None);
    assert_eq!(choice.masked, 0b1011);
    assert_eq!(choice.winner, Some(1), "south: interest, the least danger");
    assert!(
        choice.heading.abs_diff_eq(Vec2::Y, EPS),
        "{}",
        choice.heading
    );
    assert!(close(choice.speed, 0.5 * (1.0 - 0.3)), "{}", choice.speed);
    let tied = map_of(4, &[1.0, 0.5, 0.0, 0.6], &[0.6, 0.3, 0.0, 0.3]);
    assert_eq!(
        choose(&tied, &units[..4], 0.05, 0.0, None).winner,
        Some(3),
        "equal danger: the greater interest"
    );
    let level = map_of(4, &[1.0, 0.5, 0.0, 0.5], &[0.6, 0.3, 0.0, 0.3]);
    assert_eq!(
        choose(&level, &units[..4], 0.05, 0.0, None).winner,
        Some(1),
        "equal both: the lower index"
    );
    let kept = choose(&map, &units[..4], 0.05, 1.0, Some(-Vec2::X));
    assert_eq!(kept.winner, Some(1), "inertia never revives the open west");
    let gone = map_of(4, &[], &[0.9, 0.2, 0.0, 0.5]);
    assert_eq!(
        choose(&gone, &units[..4], 0.05, 1.0, Some(Vec2::X)).winner,
        None,
        "no interest anywhere: a stand"
    );
}

#[test]
fn ties_go_to_the_lower_index() {
    let units = directions(8);
    let map = map_of(8, &[0.0, 0.0, 0.0, 0.6, 0.0, 0.6], &[]);
    assert_eq!(choose(&map, &units[..8], 0.05, 0.0, None).winner, Some(3));
}

#[test]
fn the_parabola_turns_the_heading_at_most_half_a_direction() {
    let units = directions(8);
    let leaning = map_of(8, &[0.0, 1.0, 0.9], &[]);
    let choice = choose(&leaning, &units[..8], 0.05, 0.0, None);
    assert_eq!(choice.winner, Some(1));
    assert!(close(turned(choice.heading, 8) - 1.0, 0.9 / 2.2));
    // Inertia keeps a winner its neighbour beats: the turn stops at half.
    let beaten = map_of(8, &[0.0, 0.5, 0.55], &[]);
    let last = direction(1, 8);
    let choice = choose(&beaten, &units[..8], 0.05, 0.1, Some(last));
    assert_eq!(choice.winner, Some(1));
    assert!(close(turned(choice.heading, 8), 1.5));
    // A masked neighbour counts as none, and a flat map turns nothing.
    let masked = map_of(8, &[0.0, 1.0, 0.9], &[0.0, 0.0, 0.9]);
    let choice = choose(&masked, &units[..8], 0.05, 0.0, None);
    assert!(choice.heading.abs_diff_eq(last, EPS));
    let flat = map_of(8, &[0.5; 8], &[]);
    let choice = choose(&flat, &units[..8], 0.05, 0.0, None);
    assert_eq!((choice.winner, choice.heading), (Some(0), Vec2::X));
}

#[test]
fn a_speed_is_never_negative_and_never_past_one() {
    let units = directions(4);
    let map = map_of(4, &[3.0], &[0.4; 4]);
    let fast = choose(&map, &units[..4], 0.05, 0.0, None).queued(2.0);
    assert!(close(fast.speed, 0.6), "min(3, 1) × (1 − 0.4) × min(2, 1)");
    let queued = choose(&map, &units[..4], 0.05, 0.0, None).queued(-1.0);
    assert_eq!(queued.speed, 0.0);
    let deadly = map_of(4, &[1.0], &[1.0; 4]);
    let choice = choose(&deadly, &units[..4], 0.05, 0.0, None);
    assert_eq!((choice.winner, choice.speed), (Some(0), 0.0));
    assert!(!choice.speed.is_sign_negative());
}

#[test]
fn path_writes_its_heading_at_its_pace_and_nothing_standing() {
    let units = directions(8);
    let mut writes = Writes::default();
    path(&mut writes, &units[..8], Some((Vec2::new(0.0, 3.0), 0.5)));
    assert!(same(&writes, &lobe_of(&units[..8], Vec2::Y, 0.5)));
    let mut full = Writes::default();
    path(&mut full, &units[..8], Some((Vec2::Y, 2.0)));
    assert!(close(full.interest[2], 1.0), "its pace at most 1");
    let mut standing = Writes::default();
    path(&mut standing, &units[..8], None);
    assert!(same(&standing, &Writes::default()));
}

#[test]
fn seek_leads_by_the_lesser_of_its_lead_and_the_time_to_reach() {
    let units = directions(16);
    let (point, velocity) = (Vec2::new(100.0, 0.0), Vec2::new(0.0, 100.0));
    let mut standing = Writes::default();
    seek(
        &mut standing,
        &units[..16],
        Vec2::ZERO,
        0.0,
        point,
        velocity,
        1.0,
        0.0,
    );
    let full = lobe_of(&units[..16], Vec2::new(100.0, 100.0), 1.0);
    assert!(same(&standing, &full), "a standing holder leads in full");
    let mut fast = Writes::default();
    seek(
        &mut fast,
        &units[..16],
        Vec2::ZERO,
        400.0,
        point,
        velocity,
        1.0,
        0.0,
    );
    let reach = lobe_of(&units[..16], Vec2::new(100.0, 25.0), 1.0);
    assert!(same(&fast, &reach), "led by the 0.25 s it takes to reach");
    let mut unled = Writes::default();
    seek(
        &mut unled,
        &units[..16],
        Vec2::ZERO,
        0.0,
        point,
        velocity,
        0.0,
        0.0,
    );
    assert!(same(&unled, &lobe_of(&units[..16], Vec2::X, 1.0)));
}

#[test]
fn seek_eases_within_arrive_and_rests_on_its_point() {
    let units = directions(8);
    let mut writes = Writes::default();
    let point = Vec2::new(10.0, 0.0);
    seek(
        &mut writes,
        &units[..8],
        Vec2::ZERO,
        0.0,
        point,
        Vec2::ZERO,
        0.0,
        40.0,
    );
    assert!(close(writes.interest[0], 0.25));
    let mut there = Writes::default();
    seek(
        &mut there,
        &units[..8],
        point,
        0.0,
        point,
        Vec2::ZERO,
        0.0,
        40.0,
    );
    assert!(same(&there, &Writes::default()));
}

#[test]
fn flee_writes_away_and_danger_toward_within_its_range() {
    let units = directions(16);
    let mut near = Writes::default();
    flee(
        &mut near,
        &units[..16],
        Vec2::ZERO,
        Vec2::new(40.0, 0.0),
        Vec2::ZERO,
        160.0,
        0.0,
    );
    assert!(close(near.interest[8], 0.75), "away at 1 − 40 / 160");
    assert!(close(near.interest[0], 0.0));
    assert!(close(near.danger[0], 0.75), "danger toward it");
    assert_eq!(near.danger[8], 0.0);
    let mut out = Writes::default();
    flee(
        &mut out,
        &units[..16],
        Vec2::ZERO,
        Vec2::new(200.0, 0.0),
        Vec2::ZERO,
        160.0,
        0.0,
    );
    assert!(same(&out, &Writes::default()), "past its range");
    let mut led = Writes::default();
    let closing = Vec2::new(-160.0, 0.0);
    flee(
        &mut led,
        &units[..16],
        Vec2::ZERO,
        Vec2::new(200.0, 0.0),
        closing,
        160.0,
        1.0,
    );
    assert!(same(&led, &near), "its point led by velocity × lead");
}

#[test]
fn wander_eases_from_one_draw_to_the_next_along_the_shorter_arc() {
    let draws = |period: u64| [0.0, 0.25, 0.05, 0.95][period as usize % 4];
    let at = |game: f64| wander_angle(game, 1.5, TAU, draws);
    assert!(close(at(0.0), -PI));
    assert!(close(at(1.5), -PI / 2.0));
    assert!(close(at(0.75), -0.75 * PI), "eased halfway");
    // From −0.9π to 0.9π the short way passes west, not east.
    assert!(close(at(3.0 + 0.75).abs(), PI));
    assert!(close(wander_angle(9.0, 1.5, 0.0, draws), 0.0));
    let units = directions(8);
    let mut writes = Writes::default();
    wander(&mut writes, &units[..8], PI / 2.0);
    assert!(same(&writes, &lobe_of(&units[..8], Vec2::Y, 1.0)));
}

#[test]
fn keep_range_closes_backs_away_and_circles_between() {
    let units = directions(16);
    let mut far = Writes::default();
    keep_range(
        &mut far,
        &units[..16],
        Vec2::ZERO,
        Vec2::new(200.0, 0.0),
        96.0,
        160.0,
    );
    assert!(same(&far, &lobe_of(&units[..16], Vec2::X, 1.0)));
    let mut near = Writes::default();
    keep_range(
        &mut near,
        &units[..16],
        Vec2::ZERO,
        Vec2::new(50.0, 0.0),
        96.0,
        160.0,
    );
    assert!(same(&near, &lobe_of(&units[..16], -Vec2::X, 1.0)));
    let mut between = Writes::default();
    keep_range(
        &mut between,
        &units[..16],
        Vec2::ZERO,
        Vec2::new(120.0, 0.0),
        96.0,
        160.0,
    );
    assert!(close(between.interest[4], 0.5) && close(between.interest[12], 0.5));
    assert!(close(between.interest[0], 0.0) && close(between.interest[8], 0.0));
}

#[test]
fn strafe_takes_the_tangent_its_draw_picks() {
    let units = directions(16);
    let point = Vec2::new(100.0, 0.0);
    let mut low = Writes::default();
    strafe(&mut low, &units[..16], Vec2::ZERO, point, 0.2);
    assert!(same(&low, &lobe_of(&units[..16], Vec2::Y, 1.0)));
    let mut high = Writes::default();
    strafe(&mut high, &units[..16], Vec2::ZERO, point, 0.7);
    assert!(same(&high, &lobe_of(&units[..16], -Vec2::Y, 1.0)));
}

#[test]
fn follow_aims_behind_its_target_along_its_heading() {
    let units = directions(16);
    let point = Vec2::new(100.0, 0.0);
    let mut east = Writes::default();
    follow(
        &mut east,
        &units[..16],
        Vec2::ZERO,
        point,
        Some(Vec2::X),
        48.0,
        24.0,
    );
    assert!(same(&east, &lobe_of(&units[..16], Vec2::X, 1.0)));
    let mut north = Writes::default();
    follow(
        &mut north,
        &units[..16],
        Vec2::ZERO,
        point,
        Some(Vec2::Y * 5.0),
        48.0,
        24.0,
    );
    let behind = lobe_of(&units[..16], Vec2::new(100.0, -48.0), 1.0);
    assert!(same(&north, &behind), "behind along its heading");
    let mut unled = Writes::default();
    follow(
        &mut unled,
        &units[..16],
        Vec2::ZERO,
        point,
        None,
        48.0,
        24.0,
    );
    assert!(same(&unled, &east), "short of it on the holder's side");
    let mut arriving = Writes::default();
    let centre = Vec2::new(40.0, 0.0);
    follow(
        &mut arriving,
        &units[..16],
        centre,
        point,
        Some(Vec2::X),
        48.0,
        24.0,
    );
    assert!(close(arriving.interest[0], 0.5), "eased within arrive");
}

#[test]
fn separation_rises_as_the_gap_closes_and_stops_at_one() {
    let units = directions(8);
    let at = |x: f32| {
        let mut writes = Writes::default();
        separate(
            &mut writes,
            &units[..8],
            Vec2::ZERO,
            8.0,
            Vec2::new(x, 0.0),
            8.0,
            24.0,
        );
        writes.danger[0]
    };
    assert_eq!(at(40.0), 0.0, "a gap of its radius");
    assert!(close(at(30.0), 1.0 - 14.0 / 24.0));
    assert!(close(at(10.0), 1.0), "overlapping");
    let mut both = Writes::default();
    for x in [20.0, 20.0] {
        separate(
            &mut both,
            &units[..8],
            Vec2::ZERO,
            8.0,
            Vec2::new(x, 0.0),
            8.0,
            24.0,
        );
    }
    let mut map = ContextMap::new(8);
    map.add(0, 1.0, &both);
    assert_eq!(map.danger[0], 1.0, "two neighbours add, stopped at 1");
}

#[test]
fn alignment_leans_along_the_mean_velocity_at_its_length_over_the_speed() {
    let units = directions(8);
    let aligned = |mean: Vec2, speed: f32| {
        let mut writes = Writes::default();
        align(&mut writes, &units[..8], mean, speed);
        writes
    };
    let half = aligned(Vec2::new(60.0, 0.0), 120.0);
    assert!(
        same(&half, &lobe_of(&units[..8], Vec2::X, 0.5)),
        "60 over 120"
    );
    let whole = aligned(Vec2::new(0.0, 30.0), 0.0);
    assert!(
        same(&whole, &lobe_of(&units[..8], Vec2::Y, 1.0)),
        "a standing holder takes it whole"
    );
    assert!(
        same(
            &aligned(Vec2::new(200.0, 0.0), 120.0),
            &lobe_of(&units[..8], Vec2::X, 1.0)
        ),
        "at most 1"
    );
    assert!(
        same(&aligned(Vec2::ZERO, 120.0), &Writes::default()),
        "none moving"
    );
    assert!(
        same(&aligned(Vec2::new(1.0e-5, 0.0), 0.0), &Writes::default()),
        "a mean cancelled to a rounding's length, standing: next to nothing"
    );
    assert!(
        same(
            &aligned(Vec2::new(0.0, 0.5), 0.0),
            &lobe_of(&units[..8], Vec2::Y, 0.5)
        ),
        "a standing holder's speed read as 1 px/s"
    );
}

#[test]
fn cohesion_draws_toward_the_mean_centre_by_its_distance_over_the_radius() {
    let units = directions(8);
    let drawn = |mean: Vec2| {
        let mut writes = Writes::default();
        cohere(&mut writes, &units[..8], Vec2::ZERO, mean, 96.0);
        writes
    };
    assert!(same(
        &drawn(Vec2::new(48.0, 0.0)),
        &lobe_of(&units[..8], Vec2::X, 0.5)
    ));
    assert!(
        same(
            &drawn(Vec2::new(0.0, -200.0)),
            &lobe_of(&units[..8], -Vec2::Y, 1.0)
        ),
        "at most 1"
    );
    assert!(same(&drawn(Vec2::ZERO), &Writes::default()), "on it");
}

#[test]
fn a_queue_cuts_behind_a_neighbour_ahead_within_forty_five_degrees() {
    // Heading east; radii 12, so a centre 20 px ahead is a gap of 8, half
    // the gap of 16. Its speed is not read: one pulling away opens the gap.
    let factor = |ahead: Vec2| queue_factor(Vec2::X, ahead, 12.0, 16.0);
    assert!(close(factor(Vec2::new(20.0, 0.0)), 0.5));
    let at = |degrees: f32| Vec2::from_angle(degrees.to_radians()) * 20.0;
    assert!(factor(at(44.0)) < 1.0, "inside 45°");
    assert_eq!(factor(at(46.0)), 1.0, "outside 45°");
    assert_eq!(factor(Vec2::new(28.0, 0.0)), 1.0, "a gap of `gap`");
    assert_eq!(factor(Vec2::new(10.0, 0.0)), 0.0, "overlapping");
    assert_eq!(factor(Vec2::ZERO), 1.0, "on it, no way ahead");
    assert_eq!(factor(Vec2::new(-20.0, 0.0)), 1.0, "behind");
}

#[test]
fn walls_read_the_first_blocked_cell_past_the_start() {
    let units = directions(4);
    let mut blocked = vec![0_u8; 8 * 3];
    blocked[8] = 1; // the start cell, (0, 1): unread
    blocked[8 + 3] = 1; // (3, 1)
    let cells = Cells {
        origin: Vec2::ZERO,
        cell: Vec2::splat(16.0),
        width: 8,
        height: 3,
        blocked: &blocked,
    };
    let from = Vec2::new(8.0, 24.0);
    assert_eq!(cells.first_blocked(from, Vec2::X, 64.0), Some(40.0));
    let mut writes = Writes::default();
    walls(&mut writes, &units[..4], &cells, from, 64.0);
    assert!(close(writes.danger[0], 1.0 - 40.0 / 64.0));
    assert_eq!(writes.danger[2], 0.0, "off the grid is open");
    let mut short = Writes::default();
    walls(&mut short, &units[..4], &cells, from, 32.0);
    assert!(same(&short, &Writes::default()), "past its reach");
}

#[test]
fn boxes_read_their_entry_and_from_inside_the_way_out() {
    let units = directions(4);
    let slab = (Vec2::new(40.0, -8.0), Vec2::new(60.0, 8.0));
    assert_eq!(enters(Vec2::ZERO, Vec2::X, slab), Some(40.0));
    assert_eq!(enters(Vec2::ZERO, -Vec2::X, slab), None);
    let mut outside = Writes::default();
    ray_rects(
        &mut outside,
        &units[..4],
        Vec2::ZERO,
        50.0,
        [slab].into_iter(),
    );
    assert!(close(outside.danger[0], 0.2));
    assert_eq!(outside.danger[2], 0.0);
    let mut inside = Writes::default();
    let from = Vec2::new(50.0, 0.0);
    ray_rects(&mut inside, &units[..4], from, 50.0, [slab].into_iter());
    assert!(close(inside.danger[0], 2.0 / 50.0) && close(inside.danger[2], 2.0 / 50.0));
    assert!(
        close(inside.danger[1], 0.0),
        "the shortest way out least dangerous"
    );
    let wide = (Vec2::new(30.0, -40.0), Vec2::new(70.0, 40.0));
    let mut both = Writes::default();
    ray_rects(&mut both, &units[..4], from, 50.0, [slab, wide].into_iter());
    assert!(
        close(both.danger[1], 20.0 / 50.0),
        "the larger of overlapping boxes"
    );
}

#[test]
fn a_holder_deep_in_a_large_box_leaves_by_the_shortest_way_at_its_pace() {
    let units = directions(4);
    let large = (Vec2::splat(-200.0), Vec2::splat(200.0));
    let mut writes = Writes::default();
    ray_rects(
        &mut writes,
        &units[..4],
        Vec2::new(150.0, 0.0),
        32.0,
        [large].into_iter(),
    );
    assert_eq!(writes.danger[0], 0.0, "east, the short way out");
    assert!(
        writes.danger[1..4].iter().all(|danger| *danger == 1.0),
        "the long ways"
    );
    let mut map = ContextMap::new(4);
    map.add(0, 1.0, &writes);
    map.interest[..4].fill(1.0);
    let choice = choose(&map, &units[..4], 0.05, 0.0, None);
    assert_eq!(choice.winner, Some(0));
    assert_eq!(choice.speed, 1.0, "at its pace: {choice:?}");
}

#[test]
fn ease_is_a_smooth_step_held_in_its_range() {
    assert_eq!((ease(0.0), ease(1.0)), (0.0, 1.0));
    assert!(close(ease(0.5), 0.5));
    assert_eq!((ease(-1.0), ease(2.0)), (0.0, 1.0));
    assert!(ease(0.25) < 0.25 && ease(0.75) > 0.75);
}

#[test]
fn pass_reads_a_neighbour_ahead_coming_against_its_reference() {
    // Reference east; radii 12, so a centre 24 px ahead is a gap of 12 in a
    // reach of 48.
    let strength =
        |ahead: Vec2, velocity: Vec2| pass_strength(Vec2::X, ahead, 12.0, velocity, 48.0);
    let against = Vec2::new(-60.0, 0.0);
    assert!(close(strength(Vec2::new(24.0, 0.0), against), 0.75));
    let at = |degrees: f32| Vec2::from_angle(degrees.to_radians()) * 24.0;
    assert!(
        close(strength(at(60.0), against), 0.75 * 0.5),
        "its bearing's cosine"
    );
    assert_eq!(strength(at(90.0), against), 0.0, "abreast");
    assert_eq!(strength(Vec2::new(-24.0, 0.0), against), 0.0, "behind");
    assert_eq!(strength(Vec2::new(24.0, 0.0), Vec2::ZERO), 0.0, "standing");
    assert_eq!(
        strength(Vec2::new(24.0, 0.0), Vec2::new(60.0, 0.0)),
        0.0,
        "going its way"
    );
    assert!(
        strength(Vec2::new(24.0, 0.0), Vec2::new(-1.0, 50.0)) > 0.0,
        "any part against it"
    );
    assert_eq!(
        strength(Vec2::new(60.0, 0.0), against),
        0.0,
        "a gap of `reach`"
    );
    assert!(
        close(strength(Vec2::new(6.0, 0.0), against), 1.0),
        "overlapping"
    );
    assert_eq!(strength(Vec2::ZERO, against), 0.0, "on it");
}

#[test]
fn pass_turns_what_the_map_wants_to_the_right_on_a_y_down_screen() {
    assert!(
        right_of(Vec2::X).abs_diff_eq(Vec2::Y, EPS),
        "east's right is south"
    );
    assert!(
        right_of(-Vec2::Y).abs_diff_eq(Vec2::X, EPS),
        "north's right is east"
    );
    let units = directions(16);
    let mut map = ContextMap::new(16);
    assert_eq!(map.wanted(&units[..16]), None, "no interest, no reference");
    let toward = Vec2::new(3.0, -1.0).normalize();
    map.add(0, 1.0, &lobe_of(&units[..16], toward, 0.8));
    let wanted = map.wanted(&units[..16]).unwrap();
    assert!(
        wanted.abs_diff_eq(toward, EPS),
        "a lobe's own direction: {wanted}"
    );
    map.add(1, 1.0, &lobe_of(&units[..16], -toward, 0.8));
    assert_eq!(map.wanted(&units[..16]), None, "two opposed lobes cancel");
}
