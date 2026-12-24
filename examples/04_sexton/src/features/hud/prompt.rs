//! What a press of his would do, hung beside the thing it is about: the key,
//! the deed and its price, from the advert the kit's press would run, or why
//! it would run none.
//!
//! The kit words its own prompt over the thing, a verb from the thing's data
//! with no price and no reason, and has no switch for it: [`quiet`] takes it
//! back, a gap worked around here, in the roadmap's forced-change log.

use tungsten::areas;
use tungsten::core::{
    AssetRegistry, CameraState, Entity, ScaleFactor, Sprite, Transform, Vec2, World, WorldLabel,
    WorldLabels,
};
use tungsten::kit::sim::{SimClock, SimState};
use tungsten::kit::{
    Advert, Health, Interactor, SmartObject, Stats, carried_by, centre_of, reservation_of, reserved,
};

use crate::features::notebook::dated;
use crate::features::parish::{self, HudWords};
use crate::features::sexton::sleep::{SLEEP, next_wake};
use crate::features::{dead, sexton};
use crate::game::GAMEPLAY;
use crate::shell;

/// The space between a thing and its prompt, in UI units.
const APART: f32 = 8.0;

/// Whether the press does the deed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    Can,
    Cannot,
    /// He is at it: a press does no more.
    AtIt,
}

/// What a press would do, and to what.
#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    pub on: Entity,
    /// `Feed the engine`.
    pub deed: String,
    /// What it takes, `1 meal, 1 hour`, or why he cannot; empty with neither.
    pub price: String,
    pub press: Press,
}

/// What `sexton`'s press would do now; `None` with nothing in his reach that
/// has a deed for him, off gameplay, on a change of room, and dead.
#[must_use]
pub fn offer(world: &World, sexton: Entity) -> Option<Offer> {
    let words = &parish::data(world)?.hud;
    let dead = world.get::<Health>(sexton).is_some_and(Health::is_dead);
    let free = shell::top(world) == Some(GAMEPLAY) && shell::idle(world);
    if dead || !free || areas::changing(world) {
        return None;
    }
    let deed = |name: &str| words.word(&format!("prompt.{name}")).to_owned();
    let plain = |on, name| Offer {
        on,
        deed: deed(name),
        price: String::new(),
        press: Press::Can,
    };
    if let Some(body) = carried_by(world, sexton) {
        return Some(plain(body, "lay"));
    }
    let on = world.get::<Interactor>(sexton)?.focus()?;
    if dead::is_remains(world, on) {
        return Some(plain(on, "lift"));
    }
    if let Some(place) = reservation_of(world, sexton).filter(|place| place.object() == on) {
        let press = Press::AtIt;
        return Some(Offer {
            press,
            ..plain(on, place.advert())
        });
    }
    // The press runs the first of these with room and stock.
    let adverts = world.get::<SmartObject>(on)?.adverts().iter();
    let offered = adverts.filter(|advert| {
        let when = advert.when();
        when.is_none_or(|when| when.holds(world, Some(on), Some(sexton)))
    });
    let mut refused = None;
    for advert in offered {
        let short = short_of(world, on, advert);
        let room = reserved(world, on, advert.id()) < usize::from(advert.capacity());
        if short.is_none() && room {
            let price = price(world, words, advert);
            return Some(Offer {
                price,
                ..plain(on, advert.id())
            });
        }
        refused.get_or_insert((advert, short));
    }
    let (advert, short) = refused?;
    let why = match short {
        Some(stat) => {
            let own = words.words.get(&format!("prompt.out.{stat}"));
            own.cloned().unwrap_or_else(|| deed("out"))
        }
        None => deed("full"),
    };
    Some(Offer {
        price: why,
        press: Press::Cannot,
        ..plain(on, advert.id())
    })
}

/// The stat `object` is short of for a use of `advert`.
fn short_of<'a>(world: &World, object: Entity, advert: &'a Advert) -> Option<&'a str> {
    let stock = advert.stock()?;
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let state = world.get::<SimState>(object);
    let held = state
        .and_then(|state| state.value(stock.stat(), now))
        .or_else(|| {
            let stats = world.get::<Stats>(object)?;
            stats.base(stock.stat()).map(f64::from)
        })
        .unwrap_or_default();
    (held < f64::from(stock.per())).then(|| stock.stat())
}

/// What `advert` takes: its stock, then its hours, or for a night's sleep
/// the hour he wakes.
fn price(world: &World, words: &HudWords, advert: &Advert) -> String {
    let count = |of: f32, name: &str| {
        let one = name.strip_suffix('s').filter(|_| (of - 1.0).abs() < 1e-6);
        let word = words
            .word(&format!("prompt.{}", one.unwrap_or(name)))
            .to_owned();
        format!("{of} {word}")
    };
    let stock = advert.stock();
    let stock = stock.map(|stock| count(stock.per(), stock.stat()));
    let hour = world
        .get_resource::<SimClock>()
        .map(|clock| clock.calendar().hour);
    let night = parish::data(world).map(|parish| parish.sleep);
    let slept = (advert.id() == SLEEP)
        .then(|| night?.holds(hour?).then(|| next_wake(world))?)
        .flatten();
    let time = match slept {
        Some(wake) => {
            let (_, hour, minute) = dated(world, wake);
            Some(format!("{} {hour:02}:{minute:02}", words.word("until")))
        }
        None => (advert.hours() > 0.0).then(|| count(advert.hours(), "hours")),
    };
    let parts: Vec<String> = stock.into_iter().chain(time).collect();
    parts.join(", ")
}

/// Where the prompt for `on` hangs: the point it is anchored to and how far
/// its top-left corner stands from it, in UI units, so that `high` units of
/// it stand beside the middle of the thing's picture.
#[must_use]
pub fn place(world: &World, on: Entity, high: f32) -> Option<(Vec2, Vec2)> {
    let at = centre_of(world, on)?;
    let picture = || {
        let (sprite, transform) = (world.get::<Sprite>(on)?, world.get::<Transform>(on)?);
        let sprites = world.get_resource::<AssetRegistry>()?;
        let (wide, tall) = sprites.sprite_size(sprite.asset_id)?;
        let size = Vec2::new(wide as f32, tall as f32);
        let foot = sprites
            .sprite_anchor(sprite.asset_id)
            .map_or(size * 0.5, Vec2::from_array);
        let zoom = world.get_resource::<CameraState>()?.zoom;
        let unit = zoom / world.get_resource::<ScaleFactor>()?.get();
        Some((Vec2::new(size.x, size.y * 0.5) - foot) * transform.scale * unit)
    };
    let side = picture().unwrap_or_default();
    Some((at, side + Vec2::new(APART, -0.5 * high)))
}

/// The prompt's texts and flags, each from the HUD's last [`offer`].
pub(super) fn deed(world: &World) -> String {
    read(world, |offer| offer.deed.clone())
}
pub(super) fn price_or_why(world: &World) -> String {
    read(world, |offer| offer.price.clone())
}
pub(super) fn look(world: &World) -> String {
    let look = |offer: &Offer| ["", "prompt_not"][usize::from(offer.press == Press::Cannot)];
    read(world, |offer| look(offer).to_owned())
}
pub(super) fn keyed(world: &World) -> bool {
    read(world, |offer| offer.press != Press::AtIt)
}
pub(super) fn can(world: &World) -> bool {
    read(world, |offer| offer.press == Press::Can)
}
pub(super) fn priced(world: &World) -> bool {
    read(world, |offer| !offer.price.is_empty())
}

/// `of` the last offer, or nothing.
fn read<T: Default>(world: &World, of: impl Fn(&Offer) -> T) -> T {
    let hud = world.get_resource::<super::Hud>();
    let offer = hud.and_then(|hud| hud.offer.as_ref());
    offer.map(of).unwrap_or_default()
}

/// `hud_quiet`, each frame after the kit's prompt and before its other
/// labels: takes the prompt's label back, the last one worded so far and at
/// the middle of what is in his reach, and leaves a tool's before it.
pub fn quiet(world: &mut World) {
    let sexton = sexton::entity(world);
    let focus = sexton.and_then(|sexton| world.get::<Interactor>(sexton)?.focus());
    let Some(at) = focus.and_then(|focus| centre_of(world, focus)) else {
        return;
    };
    if let Some(labels) = world.get_resource_mut::<WorldLabels>() {
        let mut worded: Vec<WorldLabel> = labels.drain().collect();
        worded.pop_if(|label| label.anchor == at);
        for label in worded {
            labels.push(label);
        }
    }
}
