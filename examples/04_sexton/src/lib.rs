//! Sexton (`D-352`): `main.rs` builds the app; `game` and `save` are the
//! seam the shell calls; `shell` holds the screens every game keeps, and
//! `features` the game, one folder per part. The library lets `tests/`
//! drive the same code on the engine's headless harness.

pub mod features;
pub mod game;
pub mod save;
pub mod shell;
