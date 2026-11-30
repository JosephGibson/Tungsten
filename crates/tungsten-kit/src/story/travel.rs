//! Travel between rooms (8.1's third plan): the request the `travel` cue
//! action and [`request_travel`] write, which the umbrella's areas driver
//! (`tungsten::areas`) takes and carries out behind a fade. The kit holds
//! the one request waiting and runs no system of its own.

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize, Serializer};
use tungsten_core::save::Saved;
use tungsten_core::{Entity, World};

use crate::foundation::stats::valid_stat;

/// A travel waiting for the areas driver: who travels, and the room and
/// its place it goes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Travel {
    /// The traveller.
    pub who: Entity,
    /// The destination room's ID.
    pub room: String,
    /// The place in it the traveller lands at.
    pub place: String,
}

/// The one travel waiting, a World resource the first request inserts:
/// the areas driver [`take`](Self::take)s it when a change may start.
#[derive(Debug, Default)]
pub struct TravelRequest {
    waiting: Option<Travel>,
}

impl TravelRequest {
    /// The travel waiting.
    #[must_use]
    pub fn waiting(&self) -> Option<&Travel> {
        self.waiting.as_ref()
    }

    /// Takes the travel waiting, which no longer waits.
    pub fn take(&mut self) -> Option<Travel> {
        self.waiting.take()
    }
}

/// Why a travel was refused (8.1's third plan).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TravelError {
    /// A travel already waits: one at a time.
    Waiting,
    /// A cutscene runs: travel waits for its end.
    Cutscene,
    /// The traveller is not alive.
    Gone,
    /// The traveller belongs to a room (a name given in it, or a saved
    /// spawn of it), which the change unloads with it: a traveller is
    /// global or unsaved.
    Owned {
        /// The room.
        room: String,
    },
    /// The destination is no `<room>.<place>`.
    Place {
        /// The destination as given.
        to: String,
    },
}

impl std::fmt::Display for TravelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TravelError::Waiting => f.write_str("a travel already waits"),
            TravelError::Cutscene => f.write_str("a cutscene runs"),
            TravelError::Gone => f.write_str("the traveller is not alive"),
            TravelError::Owned { room } => write!(
                f,
                "the traveller belongs to room `{room}`, which the change unloads"
            ),
            TravelError::Place { to } => write!(f, "`{to}` is not `<room>.<place>`"),
        }
    }
}

impl std::error::Error for TravelError {}

/// `to` as its room and place: `<room>.<place>`, each `[a-z][a-z0-9_]*`.
#[must_use]
pub fn destination(to: &str) -> Option<(&str, &str)> {
    let (room, place) = to.split_once('.')?;
    (valid_stat(room) && valid_stat(place)).then_some((room, place))
}

/// Whether `who` may travel: alive, and global or unsaved, since an
/// unload despawns what its room owns.
///
/// # Errors
///
/// [`TravelError::Gone`] or [`TravelError::Owned`].
pub fn may_travel(world: &World, who: Entity) -> Result<(), TravelError> {
    if !world.is_alive(who) {
        return Err(TravelError::Gone);
    }
    match world.get::<Saved>(who).and_then(Saved::area) {
        Some(room) => Err(TravelError::Owned {
            room: room.to_owned(),
        }),
        None => Ok(()),
    }
}

/// Asks for `who` to travel to `to`, `<room>.<place>`, as the `travel` cue
/// action does (8.1's third plan): the request waits for the areas driver,
/// which takes it when a change may start. Whether the room and the place
/// exist is the driver's to find, since a game may build its rooms after
/// its manifest loads.
///
/// # Errors
///
/// [`TravelError::Waiting`] while a travel waits, [`TravelError::Cutscene`]
/// while a cutscene runs, [`TravelError::Place`] for a destination that is
/// no `<room>.<place>`, and as [`may_travel`]; nothing changes on an error.
pub fn request_travel(world: &mut World, who: Entity, to: &str) -> Result<(), TravelError> {
    if crate::story::cutscene::running(world).is_some() {
        return Err(TravelError::Cutscene);
    }
    if world
        .get_resource::<TravelRequest>()
        .is_some_and(|request| request.waiting.is_some())
    {
        return Err(TravelError::Waiting);
    }
    let Some((room, place)) = destination(to) else {
        return Err(TravelError::Place { to: to.to_owned() });
    };
    may_travel(world, who)?;
    let travel = Travel {
        who,
        room: room.to_owned(),
        place: place.to_owned(),
    };
    if !world.has_resource::<TravelRequest>() {
        world.insert_resource(TravelRequest::default());
    }
    world.resource_mut::<TravelRequest>().waiting = Some(travel);
    Ok(())
}

/// A `travel` action as data writes it: its destination alone, the
/// event's other entity travelling, or the object of `to` and `who`
/// (`self` or `other`); written back as the destination while the other
/// travels.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TravelDef {
    pub(crate) to: String,
    /// Whether the event's other entity travels, not the subject.
    pub(crate) other: bool,
}

/// Who a `travel` action moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Who {
    #[serde(rename = "self")]
    Subject,
    #[default]
    Other,
}

/// A `travel` action's object form.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TravelFields {
    to: String,
    #[serde(default)]
    who: Who,
}

impl TryFrom<TravelFields> for TravelDef {
    type Error = String;

    fn try_from(fields: TravelFields) -> Result<Self, String> {
        if destination(&fields.to).is_none() {
            return Err(format!(
                "to: `{}` is not `<room>.<place>`, each `[a-z][a-z0-9_]*`",
                fields.to
            ));
        }
        Ok(Self {
            to: fields.to,
            other: fields.who == Who::Other,
        })
    }
}

impl From<&TravelDef> for TravelFields {
    fn from(def: &TravelDef) -> Self {
        Self {
            to: def.to.clone(),
            who: if def.other { Who::Other } else { Who::Subject },
        }
    }
}

impl Serialize for TravelDef {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.other {
            self.to.serialize(serializer)
        } else {
            TravelFields::from(self).serialize(serializer)
        }
    }
}

impl<'de> Deserialize<'de> for TravelDef {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(deserializer)?;
        let fields = match value.as_str() {
            Some(to) => TravelFields {
                to: to.to_owned(),
                who: Who::Other,
            },
            None => TravelFields::deserialize(value).map_err(de::Error::custom)?,
        };
        TravelDef::try_from(fields).map_err(de::Error::custom)
    }
}

/// The `travel_action` round trip, through the object form so every
/// described field reads back.
pub(crate) fn travel_round_trip(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let def: TravelDef = serde_json::from_value(value).map_err(|e| e.to_string())?;
    serde_json::to_value(TravelFields::from(&def)).map_err(|e| e.to_string())
}
