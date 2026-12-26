//! What a blow shows over whoever it lands on: its amount, rising as it
//! fades, while the settings have it so, bright over a foe and red over him;
//! and over the foe he struck last its health, a bar a point, while he sees
//! it.

use tungsten::core::text::TextOutline;
use tungsten::core::ui::{UiRow, UiTree};
use tungsten::core::{Entity, EventCursor, EventQueue, Time, Vec2, World, WorldLabel, WorldLabels};
use tungsten::kit::{Damaged, Health, Perception, centre_of};

use super::Hud;
use super::prompt::drawn;
use super::showing::Showing;
use crate::features::foes;
use crate::shell::options::GameOptions;

/// How long a number shows, in game seconds, and how far it rises over them,
/// in UI units.
const SHOWS: f64 = 0.7;
const RISES: f32 = 10.0;

/// How long the health of the foe he struck last stays, in game seconds: as
/// long as he sees it, looked at every frame.
const HELD: f64 = 0.1;

/// The face, the size, the ink over a foe, over him, and the outline.
const FACE: &str = "grenze_semibold";
const SIZE: f32 = 15.0;
const INKS: [[u8; 3]; 2] = [[0xdc, 0xf2, 0xd2], [0xff, 0x6a, 0x50]];
const OUTLINE: [u8; 3] = [0x05, 0x08, 0x05];

/// One blow's number: where it is anchored, how far over that point, in UI
/// units, and since when.
#[derive(Debug, Clone, PartialEq)]
pub struct Number {
    at: Vec2,
    over: f32,
    text: String,
    his: bool,
    since: f64,
}

/// Takes the blows since the last frame: the numbers they show and the foe he
/// struck last.
pub(super) fn hear(world: &World, hud: &mut Hud, heard: &mut EventCursor<Damaged>, sexton: Entity) {
    let now = world.resource::<Time>().elapsed();
    let Some(queue) = world.get_resource::<EventQueue<Damaged>>() else {
        return;
    };
    let shows = world.get_resource::<GameOptions>();
    let shows = shows.is_some_and(|options| options.damage_numbers);
    hud.numbers.retain(|number| now - number.since < SHOWS);
    for blow in heard.read(queue) {
        // Hunger, blight and what he owes nobody have no hand behind them.
        let Some(source) = blow.source.filter(|_| blow.amount > 0.0) else {
            continue;
        };
        let on = blow.entity;
        if source == sexton && foes::is_one(world, on) && hud.foe != Some(on) {
            (hud.foe, hud.bars) = (Some(on), Showing::default());
        }
        if hud.foe == Some(on) {
            // Its bars are read this frame, before they show.
            hud.since = hud.since.max(super::EVERY);
        }
        if let Some((at, over)) = shows.then(|| head(world, on)).flatten() {
            hud.numbers.push(Number {
                at,
                over,
                text: amount(blow.amount),
                his: on == sexton,
                since: now,
            });
        }
    }
    let seen = hud.foe.filter(|&foe| {
        let alive = world
            .get::<Health>(foe)
            .is_some_and(|health| !health.is_dead());
        let sight = world.get::<Perception>(sexton);
        alive && sight.is_some_and(|sight| sight.sees(foe))
    });
    if seen.is_some() {
        hud.bars.show(now, HELD);
    }
}

/// A blow's amount, to a tenth.
fn amount(amount: f32) -> String {
    let text = format!("{amount:.1}");
    text.strip_suffix(".0").map_or(text.clone(), str::to_owned)
}

/// Where the top of `on`'s picture is: the point it stands on and how far
/// over it, in UI units.
fn head(world: &World, on: Entity) -> Option<(Vec2, f32)> {
    let (corner, _) = drawn(world, on)?;
    Some((centre_of(world, on)?, corner.y))
}

/// The most bars over a foe: with more health than that each stands for more
/// than a point of it.
const BARS: usize = 10;

/// The bars of the foe he struck last, one a point of its health up to
/// [`BARS`]: lit up to what it has left.
pub(super) fn bars(world: &World) -> Vec<UiRow> {
    let foe = world.get_resource::<Hud>().and_then(|hud| hud.foe);
    let Some(health) = foe.and_then(|foe| world.get::<Health>(foe)) else {
        return Vec::new();
    };
    let whole = health.max().ceil() as usize;
    let bars = whole.min(BARS);
    let left = (health.current() / health.max() * bars as f32).ceil() as usize;
    let bar = |at: usize| {
        let bar = ["foe_bar_off", "foe_bar"][usize::from(at < left)];
        UiRow::new(at.to_string()).with("bar", bar)
    };
    (0..bars).map(bar).collect()
}

/// Pushes the numbers and stands the bars over their foe.
pub(super) fn play(world: &mut World, hud: &Hud) {
    let now = world.resource::<Time>().elapsed();
    let labels = hud.numbers.iter().map(|number| {
        let share = ((now - number.since) / SHOWS).clamp(0.0, 1.0) as f32;
        let up = number.over - 4.0 - RISES * share;
        let alpha = (255.0 * (1.0 - share * share)) as u8;
        let ink = |ink: [u8; 3]| [ink[0], ink[1], ink[2], alpha];
        WorldLabel::new(number.text.clone(), number.at, FACE, SIZE)
            .with_offset(Vec2::new(0.0, up))
            .with_color(ink(INKS[usize::from(number.his)]))
            .with_outline(TextOutline::new(ink(OUTLINE), 1.5))
    });
    let labels: Vec<WorldLabel> = labels.collect();
    if let Some(all) = world.get_resource_mut::<WorldLabels>() {
        labels.into_iter().for_each(|label| all.push(label));
    }
    let place = hud.foe.and_then(|foe| head(world, foe));
    let tree = world.resource_mut::<UiTree>();
    super::come(tree, Some(hud.bar), hud.bars.share(now), Vec2::ZERO);
    if let Some((at, over)) = place {
        let wide = tree.rect(hud.bar).map_or(0.0, |rect| rect.width());
        tree.anchor_to_world(hud.bar, at, Vec2::new(-0.5 * wide, over - 10.0));
    }
}
