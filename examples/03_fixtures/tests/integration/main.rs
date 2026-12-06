//! The fixtures crate's integration tests in one binary (redo 7.1), one
//! module per former binary: `screens` the `ui` scene on the headless
//! harness, `story` and `items` redo 8.1's two scenes on it, `sim_night`
//! redo 8.9's night on it, `harbour` 8.1's third plan's sketch on it,
//! `watch` and `ledges` 8.2's first plan's sketches on it, `square` and
//! `squads` 8.2's second plan's on it, `range` and `cores` 8.2's third
//! plan's on it, `herd` 8.14's first plan's on it, `market` its second
//! plan's on it, `colony` redo 8.9's §2.13 sketch and `town` its scale
//! scene on it, `sanctum` redo 8.7's first plan's sketch on it, `barrow`
//! its second plan's on it, `iso_art` redo 8.12's art contract on the
//! files, `crypt` its sketch on the harness, `house` redo 8.13's sketch on
//! it, and the opt-in GPU regressions `post_regression`,
//! `transition_regression` and `ui_regression`, with redo 7.9's
//! `seams_regression`, gated on `TUNGSTEN_VISUAL_REGRESSION=1`. Each
//! regression module runs its captures in parallel with no lock, so
//! `just visual` runs one module at a time.

mod barrow;
mod colony;
mod cores;
mod crypt;
mod harbour;
mod herd;
mod house;
mod iso_art;
mod items;
mod ledges;
mod market;
mod post_regression;
mod range;
mod sanctum;
mod screens;
mod seams_regression;
mod sim_night;
mod squads;
mod square;
mod story;
mod town;
mod transition_regression;
mod ui_regression;
mod watch;
