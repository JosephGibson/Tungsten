//! Handlers (redo 8.7's second plan, PA-20's second half): named Rust
//! functions a unique's or a support's `handler` calls on one of five fixed
//! hooks, from §3.6 of the ARPG design, and [`HANDLERS`], the system that
//! calls them.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use tungsten_core::save::on_restore;
use tungsten_core::{DataRegistry, Entity, EventCursor, EventQueue, MissingAsset, World};

use crate::build::uniques::Unique;
use crate::damage::health::Damaged;
use crate::foundation::stats::valid_stat;
use crate::intent::ability::{Abilities, Ability};
use crate::intent::sheet::apply_links;
use crate::items::inventory::{Inventory, item_source};
use crate::items::item::Item;
use crate::motion::drive::centre_of;

/// The restore hook that drops the calls queued before a restore.
const RESTORE_HOOK: &str = "kit.handlers";

/// The system that calls handlers, in the react phase after
/// [`CUES`](crate::CUES) and before the kit's despawn, which
/// [`ItemGenPlugin`](crate::build::ItemGenPlugin) adds.
pub const HANDLERS: &str = "handlers";

/// A hook a handler runs on (§3.6 of the ARPG design). [`HANDLERS`] calls
/// them in this order, each in its events' order, then its holder's worn
/// slots in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hook {
    /// A unique put on, never at a restore's rebuild: its wearer's.
    Equip,
    /// A use, called once however many runs it bursts: its user's worn
    /// uniques', then the supports the use applied, in link order.
    Use,
    /// A hit, not periodic, by a source wearing the unique.
    Hit,
    /// A hit, not periodic, that killed: after the step's hits.
    Kill,
    /// A chained strike: a projectile's hit after its delivery chained.
    Chain,
}

/// A handler: a free function a game registers by name with
/// [`add_handler`], called on its hook with the World and the call. It
/// sends no kit event; one that draws takes the World's stream itself.
pub type Handler = fn(&mut World, &HandlerCall);

/// One call of a handler: its hook and name, the parameters its data
/// gives, whom it is about and where.
#[derive(Debug, Clone, PartialEq)]
pub struct HandlerCall {
    /// The hook it runs on.
    pub hook: Hook,
    /// The handler's name.
    pub name: String,
    /// Its data's other fields: `{ "seconds": 1, "radius": 32 }` for
    /// `{ "name": "scorch_trail", "seconds": 1, "radius": 32 }`.
    pub params: Map<String, Value>,
    /// The wearer, or the user.
    pub holder: Entity,
    /// The target hit, killed or struck by a chain; none on equip and use.
    pub other: Option<Entity>,
    /// The hit's, the chained strike's or the use's position, else the
    /// holder's centre.
    pub at: Vec2,
    /// What names the handler: `item:<uid>` or `support:<id>`.
    pub source: String,
}

/// A handler as a unique's or a support's `handler` names it: its name and
/// its other fields, the parameters each of its calls carries.
///
/// Data form: `{ "name": "scorch_trail", "seconds": 1, "radius": 32 }`.
///
/// # Examples
///
/// ```
/// use tungsten_kit::build::HandlerRef;
///
/// let trail: HandlerRef =
///     serde_json::from_str(r#"{ "name": "scorch_trail", "seconds": 1, "radius": 32 }"#).unwrap();
/// assert_eq!(trail.name(), "scorch_trail");
/// assert_eq!(trail, HandlerRef::new("scorch_trail").with_param("seconds", 1).with_param("radius", 32));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "HandlerFields", into = "HandlerFields")]
pub struct HandlerRef {
    name: String,
    params: Map<String, Value>,
}

/// A handler as data writes it: its name, its other fields its parameters.
#[derive(Serialize, Deserialize)]
struct HandlerFields {
    name: String,
    #[serde(flatten)]
    params: Map<String, Value>,
}

impl TryFrom<HandlerFields> for HandlerRef {
    type Error = String;

    fn try_from(fields: HandlerFields) -> Result<Self, Self::Error> {
        if !valid_stat(&fields.name) {
            return Err(format!(
                "handler: `{}` is not a handler name (`[a-z][a-z0-9_]*`)",
                fields.name
            ));
        }
        Ok(Self {
            name: fields.name,
            params: fields.params,
        })
    }
}

impl From<HandlerRef> for HandlerFields {
    fn from(handler: HandlerRef) -> Self {
        Self {
            name: handler.name,
            params: handler.params,
        }
    }
}

impl HandlerRef {
    /// A call of handler `name` with no parameters.
    ///
    /// # Panics
    ///
    /// When `name` is not `[a-z][a-z0-9_]*`.
    #[must_use]
    #[track_caller]
    pub fn new(name: &str) -> Self {
        assert!(
            valid_stat(name),
            "HandlerRef::new: `{name}` is not a handler name (`[a-z][a-z0-9_]*`)"
        );
        Self {
            name: name.to_owned(),
            params: Map::new(),
        }
    }

    /// It, with parameter `key` at `value`.
    ///
    /// # Panics
    ///
    /// When `key` is `name`, the handler's own field.
    #[must_use]
    #[track_caller]
    pub fn with_param(mut self, key: &str, value: impl Into<Value>) -> Self {
        assert!(
            key != "name",
            "HandlerRef::with_param: `name` is the handler's own field"
        );
        self.params.insert(key.to_owned(), value.into());
        self
    }

    /// The handler's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The parameters each call carries.
    #[must_use]
    pub fn params(&self) -> &Map<String, Value> {
        &self.params
    }

    /// A call of it on `hook`.
    fn call(
        &self,
        hook: Hook,
        holder: Entity,
        other: Option<Entity>,
        at: Vec2,
        source: String,
    ) -> HandlerCall {
        HandlerCall {
            hook,
            name: self.name.clone(),
            params: self.params.clone(),
            holder,
            other,
            at,
            source,
        }
    }
}

/// The handlers a game registered, by name, each on its hook, and the
/// calls queued for [`HANDLERS`]: a World resource [`add_handler`] and
/// [`ItemGenPlugin`](crate::build::ItemGenPlugin) insert. Calls queue only
/// while the plugin's system runs them.
#[derive(Debug, Default)]
pub(crate) struct Handlers {
    named: Vec<(String, Hook, Handler)>,
    /// Whether [`HANDLERS`] runs: the plugin sets it.
    called: bool,
    equips: Vec<HandlerCall>,
    uses: Vec<HandlerCall>,
    /// Chained strikes: the delivery's holder, the target and the place.
    chains: Vec<(Entity, Entity, Vec2)>,
}

impl Handlers {
    /// The hook and the function of handler `name`.
    pub(crate) fn find(&self, name: &str) -> Option<(Hook, Handler)> {
        self.named
            .iter()
            .find(|(known, ..)| known == name)
            .map(|&(_, hook, handler)| (hook, handler))
    }

    /// Whether `handler` is registered on `hook`.
    fn on(&self, handler: &HandlerRef, hook: Hook) -> bool {
        self.find(&handler.name).is_some_and(|(on, _)| on == hook)
    }

    /// Whether calls on `hook` queue: the system runs, and a handler is
    /// registered on it.
    fn queues(&self, hook: Hook) -> bool {
        self.called && self.named.iter().any(|&(_, on, _)| on == hook)
    }

    /// The calls queued so far, for a test.
    #[cfg(test)]
    pub(crate) fn queued(&self) -> usize {
        self.equips.len() + self.uses.len() + self.chains.len()
    }
}

/// Registers `handler` as `name` on `hook`, replacing one of that name: a
/// unique's or a support's `handler` names it, and [`HANDLERS`] calls it on
/// its hook. Register it before the data that names it loads: the load
/// refuses a name no handler holds, and a support's handler not on
/// [`Hook::Use`].
///
/// # Panics
///
/// When `name` is not `[a-z][a-z0-9_]*`.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Transform, World};
/// use tungsten_kit::build::{HandlerCall, Hook, add_handler};
///
/// // Each chained strike leaves a mark where it landed.
/// fn scorch_trail(world: &mut World, call: &HandlerCall) {
///     world.spawn_with((Transform::from_position(call.at),));
/// }
///
/// let mut world = World::new();
/// add_handler(&mut world, "scorch_trail", Hook::Chain, scorch_trail);
/// ```
#[track_caller]
pub fn add_handler(world: &mut World, name: impl Into<String>, hook: Hook, handler: Handler) {
    let name = name.into();
    assert!(
        valid_stat(&name),
        "add_handler: `{name}` is not a handler name (`[a-z][a-z0-9_]*`)"
    );
    let handlers = ensure_handlers(world);
    handlers.named.retain(|(known, ..)| *known != name);
    handlers.named.push((name, hook, handler));
}

/// The World's [`Handlers`], inserted when missing.
fn ensure_handlers(world: &mut World) -> &mut Handlers {
    if !world.has_resource::<Handlers>() {
        world.insert_resource(Handlers::default());
    }
    world.resource_mut::<Handlers>()
}

/// The load's check of a `handler` at `field`: a name some handler holds,
/// on `hook` when one is asked.
pub(crate) fn check_handler(
    world: &World,
    field: &str,
    handler: &HandlerRef,
    hook: Option<Hook>,
) -> Result<(), MissingAsset> {
    let found = world
        .get_resource::<Handlers>()
        .and_then(|handlers| handlers.find(&handler.name));
    match (found, hook) {
        (None, _) => Err(MissingAsset::new(field, "handler", handler.name.as_str())),
        (Some((on, _)), Some(Hook::Use)) if on != Hook::Use => Err(MissingAsset::new(
            field,
            "handler on the `use` hook",
            handler.name.as_str(),
        )),
        _ => Ok(()),
    }
}

/// Pushes the calls on `hook` of `holder`'s worn uniques' handlers, in
/// slot order.
fn push_worn(
    world: &World,
    handlers: &Handlers,
    hook: Hook,
    (holder, other, at): (Entity, Option<Entity>, Vec2),
    calls: &mut Vec<HandlerCall>,
) {
    let (Some(bag), Some(data)) = (
        world.get::<Inventory>(holder),
        world.get_resource::<DataRegistry>(),
    ) else {
        return;
    };
    for (_, slot) in bag.slots() {
        let Some((item, (id, _))) = slot.item().and_then(|item| Some((item, item.unique()?)))
        else {
            continue;
        };
        if let Some(handler) = data.get::<Unique>(id).and_then(Unique::handler)
            && handlers.on(handler, hook)
        {
            calls.push(handler.call(hook, holder, other, at, item_source(item.uid())));
        }
    }
}

/// Queues worn `item`'s equip call on `holder`, when it is a unique whose
/// handler is on [`Hook::Equip`]: `put_on` calls it, never at a restore.
pub(crate) fn queue_equip(world: &mut World, holder: Entity, item: &Item) {
    let Some((id, _)) = item.unique() else {
        return;
    };
    let Some(handlers) = world
        .get_resource::<Handlers>()
        .filter(|handlers| handlers.queues(Hook::Equip))
    else {
        return;
    };
    let Some(handler) = world
        .get_resource::<DataRegistry>()
        .and_then(|data| data.get::<Unique>(id))
        .and_then(Unique::handler)
        .filter(|handler| handlers.on(handler, Hook::Equip))
    else {
        return;
    };
    let at = centre_of(world, holder).unwrap_or(Vec2::ZERO);
    let call = handler.call(Hook::Equip, holder, None, at, item_source(item.uid()));
    world.resource_mut::<Handlers>().equips.push(call);
}

/// The calls of `holder`'s use of `entry`, read with its sheet: its worn
/// uniques' use handlers in slot order, then the handlers of the supports
/// the use applies, in link order, by the sheet's rule. None unless a
/// handler is on [`Hook::Use`]; each at the origin until
/// [`queue_use`] places it.
pub(crate) fn use_calls(
    world: &World,
    holder: Entity,
    entry: &str,
    ability: &Ability,
) -> Vec<HandlerCall> {
    let mut calls = Vec::new();
    let Some(handlers) = world
        .get_resource::<Handlers>()
        .filter(|handlers| handlers.queues(Hook::Use))
    else {
        return calls;
    };
    push_worn(
        world,
        handlers,
        Hook::Use,
        (holder, None, Vec2::ZERO),
        &mut calls,
    );
    // Only a skill reads its links.
    if ability.skill().is_some() {
        let mut applied = Vec::new();
        apply_links(
            world.get_resource::<DataRegistry>(),
            world
                .get::<Abilities>(holder)
                .into_iter()
                .flat_map(|abilities| abilities.links(entry)),
            ability.tags(),
            false,
            &mut applied,
            |_, _| {},
        );
        for (id, support) in applied {
            if let Some(handler) = support.handler()
                && handlers.on(handler, Hook::Use)
            {
                let source = format!("support:{id}");
                calls.push(handler.call(Hook::Use, holder, None, Vec2::ZERO, source));
            }
        }
    }
    calls
}

/// Queues a use's `calls` at its position `at`.
pub(crate) fn queue_use(world: &mut World, mut calls: Vec<HandlerCall>, at: Vec2) {
    if calls.is_empty() {
        return;
    }
    for call in &mut calls {
        call.at = at;
    }
    if let Some(handlers) = world.get_resource_mut::<Handlers>() {
        handlers.uses.append(&mut calls);
    }
}

/// Whether a chained strike queues: a handler is on [`Hook::Chain`] and
/// [`HANDLERS`] runs. The projectiles read it once a sweep.
pub(crate) fn chains_queue(world: &World) -> bool {
    world
        .get_resource::<Handlers>()
        .is_some_and(|handlers| handlers.queues(Hook::Chain))
}

/// Queues a chained strike: `holder`'s delivery struck `target` at `at`.
pub(crate) fn queue_chain(world: &mut World, holder: Entity, target: Entity, at: Vec2) {
    if let Some(handlers) = world.get_resource_mut::<Handlers>() {
        handlers.chains.push((holder, target, at));
    }
}

/// Marks the World's handlers called, as [`ItemGenPlugin`](crate::build::ItemGenPlugin)
/// adds [`HANDLERS`], and drops what is queued at each restore, whose
/// entities a restore replaces.
pub(crate) fn ensure_called(world: &mut World) {
    ensure_handlers(world).called = true;
    on_restore(world, RESTORE_HOOK, drop_queued);
}

/// The restore hook: the calls queued before the restore go uncalled.
fn drop_queued(world: &mut World) {
    if let Some(handlers) = world.get_resource_mut::<Handlers>() {
        handlers.equips.clear();
        handlers.uses.clear();
        handlers.chains.clear();
    }
}

/// [`HANDLERS`]'s state: its read of [`Damaged`], and its scratch.
#[derive(Default)]
pub(crate) struct Dispatcher {
    damaged: EventCursor<Damaged>,
    calls: Vec<HandlerCall>,
    kills: Vec<HandlerCall>,
    chains: Vec<(Entity, Entity, Vec2)>,
}

impl Dispatcher {
    /// One step: the queued equips and uses, the step's hits and kills,
    /// then the queued chained strikes, each handler as registered now.
    /// With nothing registered it returns before reading.
    pub(crate) fn run(&mut self, world: &mut World) {
        let Some(handlers) = world
            .get_resource_mut::<Handlers>()
            .filter(|handlers| !handlers.named.is_empty())
        else {
            return;
        };
        let mut calls = std::mem::take(&mut self.calls);
        calls.append(&mut handlers.equips);
        calls.append(&mut handlers.uses);
        std::mem::swap(&mut self.chains, &mut handlers.chains);
        let handlers = world.resource::<Handlers>();
        let (hits, kills) = (
            handlers.named.iter().any(|&(_, on, _)| on == Hook::Hit),
            handlers.named.iter().any(|&(_, on, _)| on == Hook::Kill),
        );
        if let Some(queue) = world.get_resource::<EventQueue<Damaged>>() {
            let read = self.damaged.read(queue);
            if hits || kills {
                for event in read.filter(|event| !event.periodic) {
                    let Some(source) = event.source else {
                        continue;
                    };
                    let at = event
                        .position
                        .or_else(|| centre_of(world, source))
                        .unwrap_or(Vec2::ZERO);
                    let about = (source, Some(event.entity), at);
                    if hits {
                        push_worn(world, handlers, Hook::Hit, about, &mut calls);
                    }
                    if kills && event.killed {
                        push_worn(world, handlers, Hook::Kill, about, &mut self.kills);
                    }
                }
            }
        }
        calls.append(&mut self.kills);
        for (holder, target, at) in self.chains.drain(..) {
            push_worn(
                world,
                handlers,
                Hook::Chain,
                (holder, Some(target), at),
                &mut calls,
            );
        }
        for call in calls.drain(..) {
            let handler = world
                .get_resource::<Handlers>()
                .and_then(|handlers| handlers.find(&call.name))
                .filter(|&(on, _)| on == call.hook)
                .map(|(_, handler)| handler);
            if let Some(handler) = handler {
                handler(world, &call);
            }
        }
        self.calls = calls;
    }
}

#[cfg(test)]
#[path = "../tests/build_handlers.rs"]
pub(crate) mod tests;
