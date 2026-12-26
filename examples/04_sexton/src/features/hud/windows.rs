//! The foot of the HUD: a window a skill (`windows.json`, which the Skills
//! page includes too), whose light stands as high as its fuel, with the uses
//! it holds, the beads of his health over them, and over those the line that
//! says why a skill was refused or what harmed him.

use tungsten::core::ui::{PromptText, UiKey, UiRouter, UiRow, UiTree, Visibility, WidgetId};
use tungsten::core::{ActionMap, Entity, Time, Vec2, World};
use tungsten::kit::sim::{SimClock, SimState};
use tungsten::kit::{Abilities, Health, Stats};

use super::showing::{blink, shake};
use super::{Hud, clip};
use crate::features::parish::{self, Slot};
use crate::features::skills::{self, page::SKILLS};
use crate::features::{harm, sexton};
use crate::shell;

/// How high the window's light stands over its foot when full, in UI units,
/// and how far under the window's top that is.
const HIGH: f32 = 68.0;
const UNDER: f32 = 3.0;
/// How high its sign is.
const SIGN: f32 = 42.0;
/// The game seconds a light takes to fall by most of the way.
const FALLS: f32 = 0.16;
/// The game seconds a window's frame flashes for a use, and stands red for a
/// refusal, and those of its shake and of the beads'.
const USED: f64 = 0.34;
const REFUSED: f64 = 0.9;
const SHAKES: f64 = 0.22;
/// The game seconds of a blink near death, and how dark it goes.
const BLINK: (f64, f32) = (0.9, 0.45);
/// How near a use's cost a fuel counts as enough.
const EDGE: f64 = 1e-6;

/// One skill's window, as it moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Window {
    /// How high its light is drawn, 0 to 1, on its way to its fuel's level;
    /// `None` before the first.
    pub light: Option<f32>,
    /// When the skill last ran and last refused, by the game clock.
    pub used: f64,
    pub refused: f64,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            light: None,
            used: f64::NEG_INFINITY,
            refused: f64::NEG_INFINITY,
        }
    }
}

/// A skill's fuel, as its window shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fuel {
    /// Its level over its full, 0 to 1.
    pub level: f32,
    /// What one use takes of that, or, for a forbidden skill, adds.
    pub cost: f32,
    /// How many uses it holds; `None` for a forbidden skill, which spends
    /// nothing.
    pub uses: Option<u32>,
    /// Whether a use would be refused for it.
    pub spent: bool,
}

/// `holder`'s fuel of `slot` with the skill `ability` in it; `None` for a
/// stat he does not carry, as on a save from before it.
#[must_use]
pub fn fuel(world: &World, holder: Entity, slot: &Slot, ability: &str) -> Option<Fuel> {
    let stats = world.get::<Stats>(holder)?;
    let stat = |name: &str| stats.get(name).map(f64::from);
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let state = world.get::<SimState>(holder);
    let level = state
        .and_then(|state| state.value(&slot.fuel, now))
        .or_else(|| stat(&slot.fuel))?;
    let full = match &slot.full {
        Some(name) => stat(name),
        None => stats.bounds(&slot.fuel).map(|(_, most)| f64::from(most)),
    };
    let full = full.filter(|full| full.is_finite()).unwrap_or(1.0);
    let share = |of: f64| (of / full.max(f64::EPSILON)).clamp(0.0, 1.0) as f32;
    let cost = skills::burns(world, holder, slot, ability);
    if let Some(cap) = &slot.cap {
        return Some(Fuel {
            level: share(level),
            cost: share(cost),
            uses: None,
            spent: level >= stat(cap).unwrap_or(1.0) - EDGE,
        });
    }
    let uses = (cost > 0.0).then(|| ((level + EDGE) / cost).floor() as u32);
    Some(Fuel {
        level: share(level),
        cost: share(cost),
        uses,
        spent: uses == Some(0),
    })
}

/// The windows' rows: `look`, `light`, `sign` and `lit` name its frame, its
/// light, its dim sign and the bright one that stands over it; `counted` with
/// its `uses`, `notched` for a forbidden skill, whose light has a notch a
/// stage; `press` is its key.
pub(super) fn rows(world: &World) -> Vec<UiRow> {
    let parts = (
        parish::data(world),
        world.get_resource::<Hud>(),
        sexton::entity(world),
    );
    let (Some(parish), Some(hud), Some(sexton)) = parts else {
        return Vec::new();
    };
    let now = world.resource::<Time>().elapsed();
    let device = world.resource::<UiRouter>().last_device();
    // On the page, which holds the clock, a flash would stay.
    let plays = shell::top(world) != Some(SKILLS);
    let row = |(slot, window): (&Slot, &Window)| {
        let forbidden = slot.cap.is_some();
        let stands = skills::chosen(world, slot);
        let fuel = fuel(world, sexton, slot, &stands);
        let spent = fuel.is_none_or(|fuel| fuel.spent);
        let under = hud.over.as_deref() == Some(slot.slot.as_str());
        let look = match () {
            () if plays && now - window.refused < REFUSED => "skill_no",
            () if skills::locked(world, sexton, &stands) => "skill_hot",
            () if plays && now - window.used < USED || under => "skill_lit",
            () if spent => "skill_none",
            () => "skill",
        };
        let light = ["ui_light_fuel", "ui_light_corruption"][usize::from(forbidden)];
        let uses = fuel.and_then(|fuel| fuel.uses);
        let mut press = PromptText::new(&format!("{{short:skill_{}}}", slot.slot));
        UiRow::new(slot.slot.as_str())
            .with("name", parish.hud.word(&format!("skill.{stands}")))
            .with("look", look)
            .with("light", light)
            .with("sign", format!("ui_sign_{stands}_dim"))
            .with("lit", format!("ui_sign_{stands}"))
            .flag("notched", forbidden)
            .flag("counted", uses.is_some())
            .with("uses", uses.unwrap_or_default().to_string())
            .with(
                "press",
                press.text(world.get_resource::<ActionMap>(), device),
            )
    };
    parish.skills.iter().zip(&hud.windows).map(row).collect()
}

/// Whether `health` is near death by the parish's rule.
pub(super) fn low(world: &World, health: &Health) -> bool {
    parish::data(world).is_some_and(|parish| health.current() <= parish.hud.low)
}

/// The beads' rows, one a point of his health: `bead` is lit up to what he
/// has, red near death, and an empty ring past it.
pub(super) fn beads(world: &World) -> Vec<UiRow> {
    let health = sexton::entity(world).and_then(|sexton| world.get::<Health>(sexton));
    let Some(health) = health else {
        return Vec::new();
    };
    let lit = ["ui_bead", "ui_bead_low"][usize::from(low(world, health))];
    let left = health.current().ceil() as usize;
    let bead = |at: usize| {
        let bead = if at < left { lit } else { "ui_bead_off" };
        UiRow::new(at.to_string()).with("bead", bead)
    };
    (0..health.max().ceil() as usize).map(bead).collect()
}

/// The line over the beads: why the last press did nothing, else what harmed
/// him last, for as long as each shows.
pub(super) fn line(world: &World) -> String {
    let refused = skills::shown(world);
    refused.or_else(|| harm::shown(world)).unwrap_or_default()
}

/// The line's text style: a refusal's is red.
pub(super) fn line_style(world: &World) -> String {
    ["line", "line_no"][usize::from(skills::shown(world).is_some())].to_owned()
}

/// A slot by its name, whether it is the forbidden one, its fuel with the skill
/// that stands in it and how much of that one's wait is left, 0 to 1.
pub type Stands = (String, bool, Option<Fuel>, f32);

/// How the skill in each of `sexton`'s slots stands, in the parish's order.
#[must_use]
pub fn stands(world: &World, sexton: Entity) -> Vec<Stands> {
    let abilities = world.get::<Abilities>(sexton);
    let of = |slot: &Slot| {
        let stands = skills::chosen(world, slot);
        let fuel = fuel(world, sexton, slot, &stands);
        let left = abilities.and_then(|his| his.cooldown_left(&stands));
        let left = left.filter(|left| *left > 0.0).map_or(0.0, |left| {
            (left / skills::cooldown(world, sexton, &stands)).min(1.0)
        });
        (slot.slot.clone(), slot.cap.is_some(), fuel, left)
    };
    parish::data(world).map_or_else(Vec::new, |parish| parish.skills.iter().map(of).collect())
}

/// Sets the lights, the hairlines and the signs of the windows under `root`
/// as their skills stand, each light on its way there for `step` game seconds.
pub fn stand(
    tree: &mut UiTree,
    root: WidgetId,
    fuels: &[Stands],
    windows: &mut [Window],
    step: f32,
) {
    for ((slot, forbidden, fuel, left), window) in fuels.iter().zip(windows) {
        let node = |tree: &UiTree, key: &str| {
            tree.find_key(root, UiKey::new(&format!("skills/{slot}/{key}")))
        };
        // Its caption only names it.
        let caption = node(tree, "window").and_then(|it| tree.children(it).first().copied());
        if let Some(caption) = caption {
            tree.set_visibility(caption, Visibility::Hidden);
        }
        let fuel = fuel.unwrap_or(Fuel {
            level: 0.0,
            cost: 0.0,
            uses: None,
            spent: true,
        });
        let light = window.light.get_or_insert(fuel.level);
        *light += (fuel.level - *light) * (1.0 - (-3.0 * step / FALLS).exp());
        let light = *light;
        if let Some(cut) = node(tree, "light") {
            clip(tree, cut, UNDER + (1.0 - light) * HIGH);
        }
        // It cools from the foot up.
        if let Some(cut) = node(tree, "lit") {
            clip(tree, cut, left * SIGN);
            tree.set_opacity(cut, f32::from(u8::from(!fuel.spent)));
        }
        if let Some(whole) = node(tree, "cools") {
            tree.set_clip_children(whole, true);
        }
        if let Some(next) = node(tree, "next") {
            let by = [-fuel.cost, fuel.cost][usize::from(*forbidden)];
            let high = (light + by).clamp(0.0, 1.0) * HIGH;
            tree.set_translation(next, Vec2::new(0.0, -high));
            tree.set_opacity(next, f32::from(u8::from(!fuel.spent)));
        }
    }
}

/// Moves the windows and the beads for `step` game seconds to `now`: a light
/// stands at its fuel, the hairline where the next use leaves it, a refusal
/// shakes its window, a blow the beads, and near death they blink. `struck`
/// is when the last blow landed.
pub(super) fn play(world: &mut World, hud: &mut Hud, sexton: Entity, struck: f64) {
    let time = world.resource::<Time>();
    let (now, step) = (time.elapsed(), time.game_delta());
    let fuels = stands(world, sexton);
    let health = world.get::<Health>(sexton);
    let left = health.map_or(0, |health| health.current().ceil() as usize);
    let beads = health.map_or(0, |health| health.max().ceil() as usize);
    let dying = health.is_some_and(|health| low(world, health));
    let tree = world.resource_mut::<UiTree>();
    let find = |tree: &UiTree, key: &str| tree.find_key(hud.root, UiKey::new(key));
    stand(tree, hud.root, &fuels, &mut hud.windows, step);
    for ((slot, ..), window) in fuels.iter().zip(&hud.windows) {
        if let Some(whole) = find(tree, &format!("skills/{slot}")) {
            let to = shake(now - window.refused, SHAKES, 3.0);
            tree.set_translation(whole, Vec2::new(to, 0.0));
        }
    }
    if let Some(row) = find(tree, "beads") {
        let to = shake(now - struck, SHAKES, 3.0);
        tree.set_translation(row, Vec2::new(to, 0.0));
    }
    for at in 0..beads {
        let bead: Option<WidgetId> = find(tree, &format!("beads/{at}/bead"));
        let lit = if dying && at < left {
            blink(now, BLINK.0, BLINK.1)
        } else {
            1.0
        };
        if let Some(bead) = bead {
            tree.set_opacity(bead, lit);
        }
    }
}
