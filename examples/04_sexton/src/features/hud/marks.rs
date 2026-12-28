//! What is wrong with him, as the column of marks under the hour has it: the
//! law's eye at its head ([`eye::mark`]), his body's own marks, a need once a
//! band of its stat holds or comes within hours, and his corruption by its
//! stage. What is well has no mark. And over each one he sees with an eye on
//! him, that eye ([`Eye`]).

use tungsten::core::assets::AssetRegistry;
use tungsten::core::ui::{Align, LayoutStyle, UiLayer, UiTree, WidgetId};
use tungsten::core::{CameraState, Entity, Orientation, ScaleFactor, Time, Vec2, World};
use tungsten::kit::sim::{RateRecord, SimClock, explain_rate};
use tungsten::kit::{Tags, centre_of};

use super::showing::Showing;
use super::{EVERY, Hud, come, prompt::drawn};

use crate::features::graft;
use crate::features::law::eye;
use crate::features::notebook::dated;
use crate::features::parish::{self, Grade, HudWords, MarkRule, capital};
use crate::features::stages::MUTTERING;

/// One mark as it hangs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub stat: String,
    /// Its picture's name, `ui_sign_<sign>_<grade>`.
    pub sign: String,
    pub grade: Grade,
    /// `Hungry at 14:20`, `Hungry, starving at 02:00 tomorrow`, `Whispers`.
    pub words: String,
}

/// `holder`'s marks, the law's eye first and the rest in the parish's order;
/// `None` while the sim has a change of one of their stats still to read, whose
/// bands' times are the old motion's.
#[must_use]
pub fn read(world: &World, holder: Entity) -> Option<Vec<Mark>> {
    let words = &parish::data(world)?.hud;
    let mut marks = Vec::from_iter(eye::mark(world, holder));
    marks.extend(graft::marks::read(world, holder));
    for rule in &words.marks {
        // None for a stat a save from before it does not hold.
        let Some(record) = explain_rate(world, holder, &rule.stat) else {
            continue;
        };
        if record.pending {
            return None;
        }
        marks.extend(hang(world, words, rule, &record));
    }
    Some(marks)
}

/// The mark `rule` hangs by its stat's `record`, if any.
fn hang(world: &World, words: &HudWords, rule: &MarkRule, record: &RateRecord) -> Option<Mark> {
    let clock = world.get_resource::<SimClock>()?;
    let calendar = clock.calendar_in_use();
    let hour = calendar.day_ms() as f64 / f64::from(calendar.hours_per_day());
    let name = |band: usize| {
        let (stat, own) = (&rule.stat, format!("mark.{}.{band}", rule.stat));
        let word = words.words.get(&own).cloned();
        word.unwrap_or_else(|| words.word(&format!("{stat}.{band}")).to_owned())
    };
    let held = record.bands.iter().filter(|band| band.held);
    let ahead = record.bands.iter().filter(|band| !band.held);
    let next = ahead
        .filter_map(|band| Some((band.at?, band.band)))
        .min_by_key(|&(at, _)| at);
    let (grade, text) = match held.max_by_key(|band| band.band) {
        None => {
            let (at, band) = next?;
            let soon = clock.now() + (rule.soon? * hour) as u64;
            let words = format!("{} {}", name(band), when(world, words, "at", at));
            (Grade::Noted, (at <= soon).then_some(words)?)
        }
        Some(band) => {
            let grade = rule.grades.get(band.band).or(rule.grades.last())?;
            let mut text = name(band.band);
            match (rule.soon, band.at, next) {
                (Some(_), Some(at), _) => {
                    text = format!("{text} {}", when(world, words, "until", at));
                }
                (Some(_), None, Some((at, next))) => {
                    text = format!("{text}, {} {}", name(next), when(world, words, "at", at));
                }
                _ => {}
            }
            (*grade, text)
        }
    };
    Some(Mark {
        stat: rule.stat.clone(),
        sign: rule.sign.clone(),
        grade,
        words: capital(&text),
    })
}

/// The world time `at` after the word `by`, as `at 02:00 tomorrow` or `until
/// 09:30 on day 5`; the day's own hours are the time alone.
#[must_use]
pub fn when(world: &World, words: &HudWords, by: &str, at: u64) -> String {
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let ((today, ..), (day, hour, minute)) = (dated(world, now), dated(world, at));
    let time = format!("{} {hour:02}:{minute:02}", words.word(by));
    match day.saturating_sub(today) {
        0 => time,
        1 => format!("{time} {}", words.word("tomorrow")),
        _ => format!("{time} {} {day}", words.word("on")),
    }
}

/// The most eyes that stand over people at once.
const EYES: usize = 24;

/// Its picture, plain and over one who saw an offence, how wide and high it is
/// and how far over the head it stands, in UI units.
const SIGNS: [&str; 2] = ["ui_sign_eye_mind", "ui_sign_eye_red"];
const WIDE: f32 = 28.0;
const OVER: f32 = 2.0;

/// How far over the middle of whoever mutters the mark of it reaches, in the
/// world's pixels (`person.json`'s `looks`): their eye stands over that.
const MUTTER: f32 = 39.0;

/// How long an eye outlasts the read that found it, in game seconds: past the
/// next one, so it holds from one to the other.
const HELD: f64 = EVERY as f64 * 2.5;

/// An eye over one who sees him: its root, whose it is, and whether they saw
/// an offence of his, which makes it red.
#[derive(Debug, Clone, PartialEq)]
pub struct Eye {
    pub root: WidgetId,
    sign: WidgetId,
    pub who: Option<Entity>,
    pub red: bool,
    shows: Showing,
}

/// The eyes, each a root of its own and none of them shown, for the state that
/// owns the HUD to own.
pub(super) fn eyes(world: &mut World) -> Vec<Eye> {
    let sign = world
        .resource_mut::<AssetRegistry>()
        .intern_sprite(SIGNS[0]);
    let tree = world.resource_mut::<UiTree>();
    // As large as its picture, so that it stands where it is anchored.
    let snug = LayoutStyle {
        align_self: Some(Align::Start),
        ..LayoutStyle::column()
    };
    let eye = |_| {
        let root = tree.add_root(UiLayer::Game, snug.clone());
        tree.set_look(root, Some("clear"));
        let sign = tree.image(root, sign, Vec2::splat(WIDE), LayoutStyle::default());
        for node in [root, sign] {
            tree.set_hit_testable(node, false);
        }
        come(tree, Some(root), 0.0, Vec2::ZERO);
        Eye {
            root,
            sign,
            who: None,
            red: false,
            shows: Showing::default(),
        }
    };
    (0..EYES).map(eye).collect()
}

/// Gives each one he sees with an eye on him theirs, for a while.
pub(super) fn look(world: &World, hud: &mut Hud, sexton: Entity) {
    let now = world.resource::<Time>().elapsed();
    for look in eye::looks(world, sexton) {
        let own = hud.eyes.iter().position(|eye| eye.who == Some(look.who));
        let free = || hud.eyes.iter().position(|eye| eye.shows.gone(now));
        if let Some(at) = own.or_else(free) {
            let eye = &mut hud.eyes[at];
            (eye.who, eye.red) = (Some(look.who), look.saw.is_some());
            eye.shows.show(now, HELD);
        }
    }
}

/// Stands each eye over its owner's head. One of nobody stands nowhere, nor one
/// whose owner is off the window, which would be held at its edge.
pub(super) fn play(world: &mut World, hud: &Hud) {
    let now = world.resource::<Time>().elapsed();
    let sprites = world.resource_mut::<AssetRegistry>();
    let signs = SIGNS.map(|name| sprites.intern_sprite(name));
    let page = world.resource::<UiTree>().rect(hud.root);
    let camera = world.get_resource::<CameraState>().copied();
    let unit = world.resource::<ScaleFactor>().get();
    let place = |eye: &Eye| {
        let ((page, camera), who) = (page.zip(camera)?, eye.who?);
        let (at, (corner, size)) = (centre_of(world, who)?, drawn(world, who)?);
        let tags = world.get::<Tags>(who);
        let mutters = tags.is_some_and(|tags| tags.has(MUTTERING));
        let mark = corner.y + 0.5 * size.y - MUTTER * camera.zoom / unit;
        let top = if mutters {
            corner.y.min(mark)
        } else {
            corner.y
        };
        let up = Vec2::new(-0.5 * WIDE, top - OVER - WIDE);
        let min = Orientation::of(world).screen_at(&camera, at) / unit + up;
        let inside = min.cmpge(page.min).all() && (min + WIDE).cmple(page.max).all();
        inside.then_some((at, up))
    };
    let places: Vec<_> = hud.eyes.iter().map(place).collect();
    let tree = world.resource_mut::<UiTree>();
    for (eye, place) in hud.eyes.iter().zip(places) {
        let share = place.map_or(0.0, |_| eye.shows.share(now));
        come(tree, Some(eye.root), share, Vec2::ZERO);
        if let Some((at, up)) = place {
            let sign = signs[usize::from(eye.red)];
            tree.set_image(eye.sign, sign, Vec2::splat(WIDE));
            tree.anchor_to_world(eye.root, at, up);
        }
    }
}
