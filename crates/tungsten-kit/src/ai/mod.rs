//! AI (redo 8.2): what characters sense and choose, the domain the sim
//! design's PS-Q2 names for 8.2's minds: perception's sight and memory,
//! and its hearing and sharing; smart objects and their reservations;
//! minds that score adverts and the behaviours they run, and why a mind
//! chose as it did; a mind's threat and cover points on the terrain;
//! squads that share a threat and break. Crowds (redo 8.14's first plan):
//! one neighbour index a step over every agent's point, each agent's band
//! by the view and one queue of the AI's deferred work under a step cap;
//! patterns steered by context, and the surround and formation slots their
//! holders reserve; influence maps that steering and scoring read.
//! Relations and meetings (redo 8.14's second plan): factions, opinions
//! and reputation behind one stance; meetings on character adverts,
//! reserved on both sides, their partners found on the neighbour index;
//! attack tokens that bound a target's strikers by kind; threat tables
//! from damage, closeness and taunts; acts that witnesses see, remember
//! and tell once, and one character's state read at once.

pub(crate) mod acts;
pub(crate) mod agent;
pub(crate) mod behaviour;
pub(crate) mod choice;
pub(crate) mod context;
pub(crate) mod cover;
pub(crate) mod detail;
pub(crate) mod influence;
pub(crate) mod meetings;
pub(crate) mod mind;
pub(crate) mod neighbours;
pub(crate) mod noise;
pub(crate) mod pattern;
pub(crate) mod perception;
pub(crate) mod relations;
pub(crate) mod slots;
pub(crate) mod smart;
pub(crate) mod squad;
pub(crate) mod threat;
pub(crate) mod tokens;
