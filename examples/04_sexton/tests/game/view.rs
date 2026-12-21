//! The view: a run draws at zoom 3 on whole screen pixels, the art's
//! three texels a world px a texel a pixel, and `[` and `]` step nothing.

use example_04_sexton::features::view::{ZOOM_IN, ZOOM_OUT};
use tungsten::core::{CameraRig, CameraState};
use tungsten::testing::UiHarness;

use super::{harness, player_entity, start, tap};

/// The camera's zoom and snap, and the Sexton's rig's zoom.
fn view(harness: &UiHarness) -> (f32, bool, f32) {
    let camera = harness.world().resource::<CameraState>();
    let rig = harness
        .world()
        .get::<CameraRig>(player_entity(harness))
        .expect("the Sexton's rig");
    (camera.zoom, camera.pixel_snap, rig.zoom)
}

#[test]
fn a_runs_view_stands_at_zoom_three_whatever_is_pressed() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    assert_eq!(view(&harness), (3.0, true, 3.0));
    for action in [ZOOM_IN, ZOOM_OUT] {
        tap(&mut harness, action);
        harness.step(1);
        assert_eq!(view(&harness), (3.0, true, 3.0), "after {action}");
    }
}
