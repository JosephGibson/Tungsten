//! The foot of the HUD: a window a skill, whose light stands as high as its
//! fuel, with the uses it holds, the beads of his health over them, and over
//! those the line that says why a skill was refused or what harmed him.

use tungsten::core::ui::{PromptText, UiKey, UiRouter, UiRow, UiTree, WidgetId};
use tungsten::core::{ActionMap, DataRegistry, Entity, Time, Vec2, World};
use tungsten::kit::sim::{SimClock, SimState};
use tungsten::kit::{Ability, Effect, Health, Stats};

use super::showing::{blink, shake};
use super::{Hud, clip};
use crate::features::parish::{self, Skill};
use crate::features::skills::{self, systems::RITE};
use crate::features::{harm, sexton};

/// How high the window's light stands over its foot when full, in UI units,
/// and how far under the window's top that is.
const HIGH: f32 = 68.0;
const UNDER: f32 = 3.0;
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
    /// What one use takes of that, or, for the forbidden skill, adds.
    pub cost: f32,
    /// How many uses it holds; `None` for the forbidden skill, which spends
    /// nothing.
    pub uses: Option<u32>,
    /// Whether a use would be refused for it.
    pub spent: bool,
}

/// `holder`'s fuel of `skill`; `None` for a stat he does not carry, as on a
/// save from before it.
#[must_use]
pub fn fuel(world: &World, holder: Entity, skill: &Skill) -> Option<Fuel> {
    let parish = parish::data(world)?;
    let data = world.get_resource::<DataRegistry>()?;
    let stats = world.get::<Stats>(holder)?;
    let stat = |name: &str| stats.get(name).map(f64::from);
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let state = world.get::<SimState>(holder);
    let level = state
        .and_then(|state| state.value(&skill.fuel, now))
        .or_else(|| stat(&skill.fuel))?;
    let full = match &skill.full {
        Some(name) => stat(name),
        None => stats.bounds(&skill.fuel).map(|(_, most)| f64::from(most)),
    };
    let full = full.filter(|full| full.is_finite()).unwrap_or(1.0);
    let share = |of: f64| (of / full.max(f64::EPSILON)).clamp(0.0, 1.0) as f32;
    if skill.ability == parish.forbidden.ability {
        let rite = data.get::<Effect>(RITE).and_then(Effect::restore);
        let cap = stat(&parish.forbidden.cap).unwrap_or(1.0);
        return Some(Fuel {
            level: share(level),
            cost: share(rite.map_or(0.0, |(_, adds, _)| f64::from(adds))),
            uses: None,
            spent: level >= cap - EDGE,
        });
    }
    let ability = data.get::<Ability>(&skill.ability)?;
    let cost = ability.cost_for(Some(stats));
    let cost = cost.map_or(0.0, |(_, takes)| f64::from(takes));
    let uses = (cost > 0.0).then(|| ((level + EDGE) / cost).floor() as u32);
    Some(Fuel {
        level: share(level),
        cost: share(cost),
        uses,
        spent: uses == Some(0),
    })
}

/// The windows' rows: `look`, `light` and `sign` name its frame, its light
/// and its sign; `counted` with its `uses`, `notched` for the forbidden
/// skill, whose light has a notch a stage; `press` is its key.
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
    let row = |(skill, window): (&Skill, &Window)| {
        let forbidden = skill.ability == parish.forbidden.ability;
        let fuel = fuel(world, sexton, skill);
        let spent = fuel.is_none_or(|fuel| fuel.spent);
        let under = hud.over.as_deref() == Some(skill.slot.as_str());
        let look = match () {
            () if now - window.refused < REFUSED => "skill_no",
            () if now - window.used < USED || under => "skill_lit",
            () if spent => "skill_none",
            () => "skill",
        };
        let light = ["ui_light_fuel", "ui_light_corruption"][usize::from(forbidden)];
        let sign = format!(
            "ui_sign_{}{}",
            skill.ability,
            ["", "_dim"][usize::from(spent)]
        );
        let uses = fuel.and_then(|fuel| fuel.uses);
        let mut press = PromptText::new(&format!("{{short:skill_{}}}", skill.slot));
        UiRow::new(skill.slot.as_str())
            .with("look", look)
            .with("light", light)
            .with("sign", sign)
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

/// Moves the windows and the beads for `step` game seconds to `now`: a light
/// stands at its fuel, the hairline where the next use leaves it, a refusal
/// shakes its window, a blow the beads, and near death they blink. `struck`
/// is when the last blow landed.
pub(super) fn play(world: &mut World, hud: &mut Hud, sexton: Entity, struck: f64) {
    let time = world.resource::<Time>();
    let (now, step) = (time.elapsed(), time.game_delta());
    let Some(parish) = parish::data(world) else {
        return;
    };
    let fuels: Vec<(String, bool, Option<Fuel>)> = parish
        .skills
        .iter()
        .map(|skill| {
            let forbidden = skill.ability == parish.forbidden.ability;
            (skill.slot.clone(), forbidden, fuel(world, sexton, skill))
        })
        .collect();
    let health = world.get::<Health>(sexton);
    let left = health.map_or(0, |health| health.current().ceil() as usize);
    let beads = health.map_or(0, |health| health.max().ceil() as usize);
    let dying = health.is_some_and(|health| low(world, health));
    let tree = world.resource_mut::<UiTree>();
    let find = |tree: &UiTree, key: &str| tree.find_key(hud.root, UiKey::new(key));
    for ((slot, forbidden, fuel), window) in fuels.iter().zip(&mut hud.windows) {
        let node = |tree: &UiTree, key: &str| find(tree, &format!("skills/{slot}/{key}"));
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
        if let Some(next) = node(tree, "next") {
            let by = [-fuel.cost, fuel.cost][usize::from(*forbidden)];
            let high = (light + by).clamp(0.0, 1.0) * HIGH;
            tree.set_translation(next, Vec2::new(0.0, -high));
            tree.set_opacity(next, f32::from(u8::from(!fuel.spent)));
        }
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
