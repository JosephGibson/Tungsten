//! The player's view: `[` and `]` step the Sexton's follow rig through
//! [`ZOOMS`], whole scales so a drawn pixel stays square. The step is kept
//! in [`Zoom`] for the session, so a new run's Sexton or a continued one's
//! comes back at the zoom the player left; a launch starts at the first.
//!
//! [`ZOOMS`] holds 3 alone. The art is drawn at three texels a world px and
//! shown at a third scale, so nearest sampling puts a texel on a screen
//! pixel at zoom 3 alone, `render.pixel_snap` keeping each quad on whole
//! pixels; another zoom doubles or drops texel columns. The keys stay bound
//! and the steps stay for the zooms a sharp-bilinear sampler would bring,
//! crisp over 3 (the roadmap's forced-change row 21); until then the keys
//! have no label in `input.json`, so the Keybindings rows offer none.

use tungsten::Plugin;
use tungsten::core::{
    ActionMap, CameraRig, InputState, RoutedInput, Schedule, Stage, World, system,
};

use crate::features::sexton;
use crate::game::GAMEPLAY;
use crate::shell;

/// The steps' actions, `[` and `]` in `input.json`.
pub const ZOOM_IN: &str = "zoom_in";
pub const ZOOM_OUT: &str = "zoom_out";

/// [`zoom`]'s name in the schedule.
pub const ZOOM: &str = "view_zoom";

/// The scales a press steps through, the first the launch's: the window's
/// height in world pixels over each. 3 alone, as the module's doc says.
pub const ZOOMS: [f32; 1] = [3.0];

/// The session's step into [`ZOOMS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Zoom(usize);

impl Zoom {
    /// The scale the view draws at.
    #[must_use]
    pub fn scale(self) -> f32 {
        ZOOMS[self.0.min(ZOOMS.len() - 1)]
    }
}

/// Adds [`zoom`] to the frame's update and the session's [`Zoom`].
pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        world.insert_resource(Zoom::default());
        schedule.add(Stage::Update, system(ZOOM, zoom));
    }
}

/// `view_zoom`, each frame: with gameplay on top, a press of [`ZOOM_IN`]
/// or [`ZOOM_OUT`] the UI left to the game moves [`Zoom`] a step, held at
/// the ends; then the Sexton's rig takes its scale, whatever spawned him.
pub fn zoom(world: &mut World) {
    let pressed = |action| {
        let map = world.get_resource::<ActionMap>()?;
        Some(match world.get_resource::<RoutedInput>() {
            Some(input) => map.just_pressed(input, action),
            None => map.just_pressed(world.get_resource::<InputState>()?, action),
        })
    };
    let free = shell::top(world) == Some(GAMEPLAY);
    let closer = free && pressed(ZOOM_IN) == Some(true);
    let wider = free && pressed(ZOOM_OUT) == Some(true);
    let Some(step) = world.get_resource::<Zoom>().map(|zoom| zoom.0) else {
        return;
    };
    let next = match (closer, wider) {
        (true, false) => (step + 1).min(ZOOMS.len() - 1),
        (false, true) => step.saturating_sub(1),
        _ => step,
    };
    if next != step {
        world.insert_resource(Zoom(next));
    }
    let scale = Zoom(next).scale();
    let rig = sexton::entity(world).and_then(|sexton| world.get_mut::<CameraRig>(sexton));
    if let Some(rig) = rig.filter(|rig| rig.zoom != scale) {
        rig.zoom = scale;
    }
}
