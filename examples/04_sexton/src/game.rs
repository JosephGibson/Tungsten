//! The seam between the shell and the game: the names the shell calls,
//! which point at the town's gameplay, and `register`, which adds the kit,
//! the sim, the shell, the areas driver and the game's features. `save.rs`
//! holds the rest of it.

use tungsten::areas::AreasPlugin;
use tungsten::kit::build::{ItemGenPlugin, MonsterRarityPlugin};
use tungsten::kit::sim::SimPlugins;
use tungsten::kit::{ChemistryPlugin, KitPlugins};
use tungsten::{App, GameState, SceneEntity, StateId};

use crate::features::annals::AnnalsPlugin;
use crate::features::blight::BlightPlugin;
use crate::features::body::BodyPlugin;
use crate::features::dead::DeadPlugin;
use crate::features::graft::GraftPlugin;
use crate::features::harm::HarmPlugin;
use crate::features::hud::HudPlugin;
use crate::features::law::LawPlugin;
use crate::features::look::LookPlugin;
use crate::features::notebook::NotebookPlugin;
use crate::features::parish::ParishPlugin;
use crate::features::people::PeoplePlugin;
use crate::features::purge::{self, PurgePlugin};
use crate::features::rail::RailPlugin;
use crate::features::session::SessionPlugin;
use crate::features::sexton::{SextonPlugin, max_health};
use crate::features::site::{self, SitePlugin};
use crate::features::skills::SkillsPlugin;
use crate::features::spiral::SpiralPlugin;
use crate::features::stages::StagesPlugin;
use crate::features::town::GameplayState;
use crate::features::trip::{SITES_AT, TripPlugin};
use crate::features::view::ViewPlugin;
use crate::shell::{Difficulty, GameInfo, RunStart, ShellPlugin, boot};

/// The game's manifest, relative to its folder.
pub const MANIFEST: &str = "assets/manifest.json";

/// The gameplay state's ID: pause opens over it, and losing focus pauses
/// it.
pub const GAMEPLAY: StateId = "gameplay";

/// The state the shell puts on the stack for New Game, Continue, Load and
/// Retry: the town's.
#[must_use]
pub fn gameplay(start: RunStart) -> impl GameState {
    GameplayState::new(start)
}

/// What `difficulty` changes, on its card in the New Game picker: short
/// facts joined by " · ", each a line of its own under the difficulty's
/// name and rank, as short as `8 health`, since three cards share a row,
/// which `tests/game/fit.rs` checks at text 200 %.
#[must_use]
pub fn difficulty_note(difficulty: Difficulty) -> String {
    format!("{} health", max_health(difficulty))
}

/// Registers the game with `app`: the kit's plugins, its chemistry with the
/// purge's handler, and the sim's, which the Sexton's `sim` and `body` need,
/// the shell, the areas driver, whose rooms spawn at [`SITES_AT`] owned by
/// gameplay, then the game's features with the site's generator, and the
/// shell's boot splash.
pub fn register(app: &mut App, info: GameInfo) {
    let chemistry = ChemistryPlugin::new().with_handler(purge::CENSE, purge::cense);
    app.add_plugins(KitPlugins::set().with(chemistry));
    app.add_plugins(SimPlugins::set());
    app.add_plugin(ItemGenPlugin);
    app.add_plugin(MonsterRarityPlugin);
    app.add_plugin(ShellPlugin::new(info));
    let scene = (SceneEntity { state_id: GAMEPLAY },);
    app.add_plugin(AreasPlugin::new(scene).origin(SITES_AT));
    app.add_plugin(ParishPlugin);
    app.add_plugin(PeoplePlugin);
    app.add_plugin(SextonPlugin);
    app.add_plugin(ViewPlugin);
    app.add_plugin(TripPlugin);
    app.add_plugin(SitePlugin);
    app.register_generator(site::GENERATOR, site::Site);
    app.add_plugin(HarmPlugin);
    app.add_plugin(DeadPlugin);
    app.add_plugin(GraftPlugin);
    app.add_plugin(SkillsPlugin);
    app.add_plugin(SpiralPlugin);
    app.add_plugin(AnnalsPlugin);
    app.add_plugin(StagesPlugin);
    app.add_plugin(BlightPlugin);
    app.add_plugin(LawPlugin);
    app.add_plugin(PurgePlugin);
    app.add_plugin(RailPlugin);
    app.add_plugin(NotebookPlugin);
    app.add_plugin(BodyPlugin);
    app.add_plugin(SessionPlugin);
    app.add_plugin(HudPlugin);
    app.add_plugin(LookPlugin);
    app.set_boot_view(boot::view);
}
