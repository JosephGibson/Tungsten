//! The player's view: `[` steps the Sexton's follow rig closer through
//! [`ZOOMS`] and `]` steps it back, whole scales so a quad keeps its size
//! as it moves. The step is kept in [`Zoom`] for the session, so a new
//! run's Sexton or a continued one's comes back at the zoom the player
//! left; a launch opens at 3.
//!
//! The art is drawn at three texels a world px and shown at a third scale,
//! so nearest sampling puts a texel on a screen pixel at 3 alone,
//! `render.pixel_snap` keeping each quad on whole pixels. The other steps
//! drop or double texel columns, a little uneven in a still, until the
//! engine has a sharp-bilinear sampler and mipmaps (the roadmap's
//! forced-change row 21).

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

/// The scales a press steps through: the view is the window's height in
/// world pixels over each.
pub const ZOOMS: [f32; 4] = [1.0, 2.0, 3.0, 4.0];

/// The step a launch opens at: 3, where a texel is a screen pixel.
const LAUNCH: usize = 2;

/// The session's step into [`ZOOMS`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zoom(usize);

impl Default for Zoom {
    fn default() -> Self {
        Self(LAUNCH)
    }
}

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
