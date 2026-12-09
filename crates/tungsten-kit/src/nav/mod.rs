//! Navigation (redo 8.2's first plan): grids of a map placement's cells as
//! one mover's casts meet them, kept up to date by the map's journal, and
//! an A* search over them whose path is pulled straight where the body's
//! box passes.

pub(crate) mod door;
pub(crate) mod flow;
pub(crate) mod grid;
pub(crate) mod navigator;
pub(crate) mod search;
pub(crate) mod walker;
