//! The view: a run opens at zoom 3 on whole screen pixels, the art's three
//! texels a world px a texel a pixel, and `[` and `]` step it from there.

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
fn the_brackets_step_the_view_from_three_and_hold_at_the_ends() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    assert_eq!(view(&harness), (3.0, true, 3.0), "a run opens at 3");
    for (action, zoom) in [
        (ZOOM_IN, 4.0),
        (ZOOM_IN, 4.0),
        (ZOOM_OUT, 3.0),
        (ZOOM_OUT, 2.0),
        (ZOOM_OUT, 1.0),
        (ZOOM_OUT, 1.0),
        (ZOOM_IN, 2.0),
    ] {
        tap(&mut harness, action);
        harness.step(1);
        assert_eq!(view(&harness), (zoom, true, zoom), "after {action}");
    }
}
