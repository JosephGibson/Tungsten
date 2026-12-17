mod archetype;
pub(crate) use archetype::TypeIdMap;
pub mod bundle;
mod command_buffer;
mod entity;
mod event_queue;
pub mod lease;
pub mod query;
mod resource;
mod storage;
mod world;

pub use bundle::Bundle;
pub use command_buffer::{CommandBuffer, PendingEntity};
pub use entity::Entity;
pub use event_queue::{EventCursor, EventQueue, EventRead, ShakeEvent, SquashEvent};
pub use query::{OptionalColumn, With, Without};
pub use world::{World, WorldCounters};

#[cfg(test)]
#[path = "../tests/ecs/oracle.rs"]
pub(crate) mod oracle;
