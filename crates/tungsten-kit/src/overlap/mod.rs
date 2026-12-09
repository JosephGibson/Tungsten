//! Overlap: zones entered by tagged entities, trigger zones over a game's
//! own types, the interactor and what it acts on, and the hit items: hit shapes, contact damage, projectiles
//! and their families, pickups, an ability's cone of rays and impact damage.

pub(crate) mod cone;
pub(crate) mod contact;
pub(crate) mod family;
pub(crate) mod grid;
pub(crate) mod hit;
pub(crate) mod impact;
pub(crate) mod interact;
pub(crate) mod pickup;
pub(crate) mod projectile;
pub(crate) mod trigger;
pub(crate) mod zone;
