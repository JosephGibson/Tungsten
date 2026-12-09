//! Facing: the direction an entity faces, from its motion, its intent or
//! its aim, snapped and held while it stops.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::components::SpriteFlip;
use tungsten_core::physics::{Position, PrevPosition, Velocity};
use tungsten_core::{
    Entity, Inspectable, Orientation, Plugin, Schedule, SpawnContext, Time, Transform, World,
    system,
};

use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, PLATFORMER, RPG, SHOOTER,
    TOP_DOWN, describe, round_trip,
};
use crate::foundation::inspect::{point, register_rows};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::{finite, non_negative, vec2};
use crate::intent::action_input::Intent;
use crate::intent::aim::Aim;
use crate::motion::linear::LinearMotion;

/// [`FacingPlugin`]'s system, in the present phase.
pub const FACING: &str = "facing";

/// The scene component the plugin registers.
const FACING_COMPONENT: &str = "facing";

/// The default speed below which a moving entity keeps facing, in world
/// pixels per second.
const DEFAULT_MIN_SPEED: f32 = 1.0;

/// Where a facing takes its direction from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum FacingFrom {
    #[default]
    Motion,
    Intent,
    Aim,
}

/// How a facing snaps its direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Snap {
    #[default]
    Free,
    Horizontal,
    Four,
    Eight,
}

/// The direction its entity faces, a unit vector each frame: which way a
/// character looks, a ship's heading, a gun's barrel. [`FacingPlugin`]'s
/// system takes it from one source:
///
/// - `motion`, the entity's velocity: its `Velocity`, else its
///   [`LinearMotion`](crate::LinearMotion)'s, so a bodiless shot faces its
///   flight from its first frame and through a turn, else its last step's
///   move (`Position − PrevPosition`) over the step;
/// - `intent`, its [`Intent`](crate::Intent)'s movement;
/// - `aim`, its [`Aim`](crate::Aim)'s direction.
///
/// It holds while the speed is under its minimum or the source gives
/// nothing, so a stopped character keeps facing the way it went, then
/// snaps: `free` keeps the direction, `four` and `eight` round it to the
/// nearest of four or eight, and `horizontal` to left or right, keeping
/// the last side while it moves straight up or down. It starts facing
/// right.
///
/// With `turn`, it writes `Transform.rotation` as the direction's angle
/// plus its offset, so art drawn facing up turns with an offset of `π/2`; a
/// rotation tween or an oscillator on the same entity is hidden. With
/// `mirror` beside `turn`, art drawn facing right stays right side up:
/// while the direction points left of the vertical the entity's
/// `SpriteFlip` is set and the rotation is the angle less `π` and the
/// offset, else unflipped at the angle plus the offset; a direction
/// straight up or down keeps the last side. With
/// `flip`, it writes the entity's `SpriteFlip` for art drawn facing right:
/// flipped while it faces left, unflipped while it faces right, kept while
/// it faces straight up or down, so one set of frames serves both sides
/// (redo 7.9); a [`CharacterAnimator`](crate::CharacterAnimator)'s clip set
/// may show mirrored art instead. It reads no gameplay's state and gameplay
/// reads none of its, and it works on children.
///
/// A game turns it with [`face`](Self::face), [`face_in`](Self::face_in)
/// or [`face_toward`]: the direction holds while its source gives nothing,
/// so a face lasts until the entity moves, aims or steers another way.
///
/// Under the isometric view ([`Orientation`], redo 8.12) the direction
/// stays a ground direction, snapped on the screen: `four`, `eight` and
/// `horizontal` round the direction it draws at, `to_view` of it, and keep
/// the ground direction drawn at the rounded one, so `eight` faces the
/// screen's eight; `free` keeps it as it comes. `flip` and `mirror` read
/// the side it draws at, and `turn` writes the angle it draws at plus the
/// offset.
///
/// Scene name `facing`:
/// `{ "from": "motion", "snap": "free", "turn": false, "offset": 0, "min_speed": 1, "flip": false, "mirror": false }`,
/// `from` one of `motion` (default), `intent` and `aim`, `snap` one of
/// `free` (default), `horizontal`, `four` and `eight`, `offset` in radians
/// and `min_speed` in world pixels per second, each with those defaults;
/// `mirror` needs `turn`. It is data: a game's save can hold it.
///
/// # Examples
///
/// ```
/// use std::f32::consts::FRAC_PI_2;
///
/// use glam::Vec2;
/// use tungsten_core::physics::{Position, PrevPosition, Velocity};
/// use tungsten_core::{Plugin, Schedule, Stage, Transform, World};
/// use tungsten_kit::{Facing, FacingPlugin};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// FacingPlugin.build(&mut schedule, &mut world);
/// schedule.resolve().unwrap();
///
/// // A ship drawn pointing up, turned to its heading in eight steps.
/// let ship = world.spawn_with((
///     Facing::new().eight_way().turning(FRAC_PI_2),
///     Transform::default(),
///     Velocity(Vec2::new(30.0, -40.0)),
/// ));
/// assert_eq!(world.get::<Facing>(ship).unwrap().direction(), Vec2::X, "it starts facing right");
/// schedule.run_stage(Stage::PostUpdate, &mut world, |_, _| {});
/// let up_right = Vec2::new(1.0, -1.0).normalize();
/// assert!((world.get::<Facing>(ship).unwrap().direction() - up_right).length() < 1e-6);
/// assert!((world.get::<Transform>(ship).unwrap().rotation - FRAC_PI_2 / 2.0).abs() < 1e-6);
///
/// // Stopped, it keeps facing the way it went.
/// world.get_mut::<Velocity>(ship).unwrap().0 = Vec2::ZERO;
/// schedule.run_stage(Stage::PostUpdate, &mut world, |_, _| {});
/// assert!((world.get::<Facing>(ship).unwrap().direction() - up_right).length() < 1e-6);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "FacingFields", into = "FacingFields")]
pub struct Facing {
    from: FacingFrom,
    snap: Snap,
    turn: bool,
    offset: f32,
    min_speed: f32,
    /// It writes the entity's `SpriteFlip`.
    flip: bool,
    /// It turns art drawn facing right, mirrored past the vertical.
    mirror: bool,
    /// The unit direction at its last frame.
    direction: Vec2,
}

/// A facing as a save writes it, before its values are checked.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct FacingFields {
    #[serde(default)]
    from: FacingFrom,
    #[serde(default)]
    snap: Snap,
    #[serde(default)]
    turn: bool,
    #[serde(default)]
    offset: f32,
    #[serde(default = "default_min_speed")]
    min_speed: f32,
    #[serde(default = "right", with = "vec2")]
    direction: Vec2,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    flip: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    mirror: bool,
}

fn default_min_speed() -> f32 {
    DEFAULT_MIN_SPEED
}

fn right() -> Vec2 {
    Vec2::X
}

impl TryFrom<FacingFields> for Facing {
    type Error = String;

    fn try_from(fields: FacingFields) -> Result<Self, Self::Error> {
        if !fields.offset.is_finite() {
            return Err(format!("offset: must be finite (got {})", fields.offset));
        }
        if !(fields.min_speed.is_finite() && fields.min_speed >= 0.0) {
            return Err(format!(
                "min_speed: must be finite and >= 0 (got {})",
                fields.min_speed
            ));
        }
        if !(fields.direction.is_finite() && (fields.direction.length() - 1.0).abs() <= 1e-3) {
            return Err(format!(
                "direction: must be a unit vector (got {})",
                fields.direction
            ));
        }
        mirror_needs_turn(fields.mirror, fields.turn)?;
        Ok(Self {
            from: fields.from,
            snap: fields.snap,
            turn: fields.turn,
            offset: fields.offset,
            min_speed: fields.min_speed,
            flip: fields.flip,
            mirror: fields.mirror,
            direction: fields.direction,
        })
    }
}

impl From<Facing> for FacingFields {
    fn from(facing: Facing) -> Self {
        Self {
            from: facing.from,
            snap: facing.snap,
            turn: facing.turn,
            offset: facing.offset,
            min_speed: facing.min_speed,
            direction: facing.direction,
            flip: facing.flip,
            mirror: facing.mirror,
        }
    }
}

/// The check both forms share: `mirror` only beside `turn`.
fn mirror_needs_turn(mirror: bool, turn: bool) -> Result<(), String> {
    if mirror && !turn {
        Err("mirror: needs `turn`".to_string())
    } else {
        Ok(())
    }
}

impl Default for Facing {
    fn default() -> Self {
        Self::new()
    }
}

impl Facing {
    /// A facing from the entity's motion, unsnapped, turning nothing, held
    /// under 1 world pixel per second, facing right.
    #[must_use]
    pub fn new() -> Self {
        Self {
            from: FacingFrom::Motion,
            snap: Snap::Free,
            turn: false,
            offset: 0.0,
            min_speed: DEFAULT_MIN_SPEED,
            flip: false,
            mirror: false,
            direction: Vec2::X,
        }
    }

    /// The facing, from the entity's [`Intent`](crate::Intent)'s movement.
    #[must_use]
    pub fn from_intent(mut self) -> Self {
        self.from = FacingFrom::Intent;
        self
    }

    /// The facing, from the entity's [`Aim`](crate::Aim)'s direction.
    #[must_use]
    pub fn from_aim(mut self) -> Self {
        self.from = FacingFrom::Aim;
        self
    }

    /// The facing, snapped to left or right, the last side kept while the
    /// direction is straight up or down.
    #[must_use]
    pub fn horizontal(mut self) -> Self {
        self.snap = Snap::Horizontal;
        self
    }

    /// The facing, snapped to the nearest of right, down, left and up.
    #[must_use]
    pub fn four_way(mut self) -> Self {
        self.snap = Snap::Four;
        self
    }

    /// The facing, snapped to the nearest of eight directions, 45° apart.
    #[must_use]
    pub fn eight_way(mut self) -> Self {
        self.snap = Snap::Eight;
        self
    }

    /// The facing, writing `Transform.rotation` each frame as the
    /// direction's angle plus `offset` radians.
    ///
    /// # Panics
    ///
    /// When `offset` is not finite.
    #[must_use]
    #[track_caller]
    pub fn turning(mut self, offset: f32) -> Self {
        assert!(
            offset.is_finite(),
            "Facing::turning: offset must be finite (got {offset})"
        );
        self.turn = true;
        self.offset = offset;
        self
    }

    /// The facing, writing the entity's `SpriteFlip` from its side: flipped
    /// facing left, for art drawn facing right.
    #[must_use]
    pub fn flipping(mut self) -> Self {
        self.flip = true;
        self
    }

    /// The turning facing, mirrored past the vertical so art drawn facing
    /// right stays right side up: while it points left it sets the
    /// entity's `SpriteFlip` and turns to the angle less `π` and its
    /// offset; straight up or down keeps the last side.
    ///
    /// # Panics
    ///
    /// When it does not turn: [`turning`](Self::turning) first.
    #[must_use]
    #[track_caller]
    pub fn mirroring(mut self) -> Self {
        assert!(self.turn, "Facing::mirroring: a mirror needs turning first");
        self.mirror = true;
        self
    }

    /// The facing, held while the entity moves slower than `speed` world
    /// pixels per second.
    ///
    /// # Panics
    ///
    /// When `speed` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_min_speed(mut self, speed: f32) -> Self {
        assert!(
            speed.is_finite() && speed >= 0.0,
            "Facing::with_min_speed: speed must be finite and >= 0 (got {speed})"
        );
        self.min_speed = speed;
        self
    }

    /// The unit direction it faces, snapped: right until its first frame
    /// that gives one.
    #[must_use]
    pub fn direction(&self) -> Vec2 {
        self.direction
    }

    /// Whether the present pass turns or flips its entity (`turn`, `flip`
    /// or `mirror`): a facing with none leaves its entity drawn as it is.
    pub(crate) fn turns_or_flips(&self) -> bool {
        self.turn || self.flip || self.mirror
    }

    /// Faces `direction`, snapped as the facing snaps, whatever its minimum
    /// speed; a zero or non-finite direction is ignored. The next present
    /// pass turns the entity to it, and the facing holds it while its
    /// source gives nothing, until the entity moves, aims or steers
    /// another way. It snaps on the ground, as the plain view does, having
    /// no World: under the isometric view [`Facing::face_in`] snaps on the
    /// screen as the facing system does.
    pub fn face(&mut self, direction: Vec2) {
        if let Some(direction) = self.snap_from(direction, f32::EPSILON) {
            self.direction = direction;
        }
    }

    /// Faces ground direction `direction` as [`face`](Self::face) does,
    /// snapped as [`FacingPlugin`]'s system snaps it in `orientation`'s
    /// view: under the isometric view (redo 8.12) on the screen's eight,
    /// four or two, as the [`Facing`] says; under orthogonal as `face`.
    /// [`face_toward`] calls it with the World's [`Orientation`].
    pub fn face_in(&mut self, direction: Vec2, orientation: Orientation) {
        if let Some(direction) = self.snap_in(direction, f32::EPSILON, orientation) {
            self.direction = direction;
        }
    }

    /// `input` snapped as the facing snaps, or `None` to hold: no input, or
    /// a motion under the minimum speed.
    fn snapped(&self, input: Vec2) -> Option<Vec2> {
        self.snap_from(input, self.floor())
    }

    /// [`snapped`](Self::snapped) in `orientation`'s view.
    fn snapped_in(&self, input: Vec2, orientation: Orientation) -> Option<Vec2> {
        if !orientation.is_isometric() {
            return self.snapped(input);
        }
        self.snap_in(input, self.floor(), orientation)
    }

    /// The speed under which its source gives nothing: its minimum for a
    /// motion, any for an intent or an aim.
    fn floor(&self) -> f32 {
        match self.from {
            FacingFrom::Motion => self.min_speed.max(f32::EPSILON),
            FacingFrom::Intent | FacingFrom::Aim => f32::EPSILON,
        }
    }

    /// `input` snapped as the facing snaps, or `None` under `floor` or not
    /// finite.
    fn snap_from(&self, input: Vec2, floor: f32) -> Option<Vec2> {
        if !input.is_finite() || input.length() < floor {
            return None;
        }
        Some(self.round(input, self.direction.x))
    }

    /// [`snap_from`](Self::snap_from) in `orientation`'s view: under the
    /// isometric view a snap but `free` rounds the direction `input` draws
    /// at and gives the unit ground direction drawn at the rounded one.
    fn snap_in(&self, input: Vec2, floor: f32, orientation: Orientation) -> Option<Vec2> {
        if !orientation.is_isometric() || self.snap == Snap::Free {
            return self.snap_from(input, floor);
        }
        if !input.is_finite() || input.length() < floor {
            return None;
        }
        let side = orientation.to_view(self.direction).x;
        let rounded = self.round(orientation.to_view(input), side);
        Some(orientation.to_ground(rounded).normalize())
    }

    /// Finite, non-zero `input` rounded as the facing snaps; `side` is the
    /// x of the last direction, whose side `horizontal` keeps while `input`
    /// points straight up or down.
    fn round(&self, input: Vec2, side: f32) -> Vec2 {
        match self.snap {
            Snap::Free => input.normalize(),
            Snap::Horizontal if input.x == 0.0 => Vec2::new(side.signum(), 0.0),
            Snap::Horizontal => Vec2::new(input.x.signum(), 0.0),
            Snap::Four if input.x.abs() >= input.y.abs() => Vec2::new(input.x.signum(), 0.0),
            Snap::Four => Vec2::new(0.0, input.y.signum()),
            Snap::Eight => {
                let step = std::f32::consts::FRAC_PI_4;
                Vec2::from_angle((input.to_angle() / step).round() * step)
            }
        }
    }
}

/// Registers the `facing` scene component and [`FACING`] in the present
/// phase. Its system sets every [`Facing`]'s direction once a frame, and
/// its entity's rotation when it turns.
#[derive(Debug, Default, Clone, Copy)]
pub struct FacingPlugin;

impl Plugin for FacingPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<Facing>(world, "Facing");
        world.register_saved::<Facing>(FACING_COMPONENT);
        describe(
            world,
            ComponentDescription::new(
                FACING_COMPONENT,
                "The direction the entity faces, from its motion, intent or aim, snapped and held while it stops; it turns the entity when asked.",
            )
            .field(
                FieldDescription::new(
                    "from",
                    FieldType::Enum(&["motion", "intent", "aim"]),
                    "the velocity, the intent's movement or the aim's direction",
                )
                .default("\"motion\""),
            )
            .field(
                FieldDescription::new(
                    "snap",
                    FieldType::Enum(&["free", "horizontal", "four", "eight"]),
                    "unsnapped, left or right, or the nearest of four or eight",
                )
                .default("\"free\""),
            )
            .field(
                FieldDescription::new(
                    "turn",
                    FieldType::Bool,
                    "writes the entity's rotation as the direction's angle plus `offset`",
                )
                .default("false"),
            )
            .field(
                FieldDescription::new(
                    "offset",
                    FieldType::F32 {
                        min: Bound::Open,
                        max: Bound::Open,
                    },
                    "radians added to the angle it turns to: π/2 for art drawn facing up",
                )
                .default("0.0"),
            )
            .field(
                FieldDescription::new(
                    "min_speed",
                    FieldType::F32 {
                        min: Bound::Inclusive(0.0),
                        max: Bound::Open,
                    },
                    "world pixels per second under which it keeps facing",
                )
                .default("1.0"),
            )
            .field(
                FieldDescription::new(
                    "flip",
                    FieldType::Bool,
                    "writes the entity's sprite flip from the side it faces, for art drawn facing right",
                )
                .default("false"),
            )
            .field(
                FieldDescription::new(
                    "mirror",
                    FieldType::Bool,
                    "with `turn`: art drawn facing right stays right side up, flipped and turned the other way while it faces left of the vertical",
                )
                .default("false"),
            )
            .genre(PLATFORMER)
            .genre(TOP_DOWN)
            .genre(RPG)
            .genre(SHOOTER)
            .genre(ARPG)
            .sample("{}")
            .roundtrip(round_trip::<FacingDef>),
        );
        world.register_component_with(FACING_COMPONENT, |def: FacingDef, _: &SpawnContext<'_>| {
            let mut facing = Facing::new().with_min_speed(def.min_speed);
            facing.from = def.from;
            facing.snap = def.snap;
            if def.turn {
                facing = facing.turning(def.offset);
            } else {
                facing.offset = def.offset;
            }
            facing.flip = def.flip;
            facing.mirror = def.mirror;
            (facing,)
        });
        let mut entities = Vec::new();
        schedule.add(
            Phase::Present.stage(),
            Phase::Present.join(system(FACING, move |world: &mut World| {
                facing(world, &mut entities);
            })),
        );
    }
}

/// `components.facing` as a scene writes it.
#[derive(Serialize, Deserialize)]
#[serde(try_from = "FacingScene")]
struct FacingDef {
    from: FacingFrom,
    snap: Snap,
    turn: bool,
    offset: f32,
    min_speed: f32,
    flip: bool,
    mirror: bool,
}

/// `components.facing` before its `mirror` is checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FacingScene {
    #[serde(default)]
    from: FacingFrom,
    #[serde(default)]
    snap: Snap,
    #[serde(default)]
    turn: bool,
    #[serde(default, deserialize_with = "finite")]
    offset: f32,
    #[serde(default = "default_min_speed", deserialize_with = "non_negative")]
    min_speed: f32,
    #[serde(default)]
    flip: bool,
    #[serde(default)]
    mirror: bool,
}

impl TryFrom<FacingScene> for FacingDef {
    type Error = String;

    fn try_from(scene: FacingScene) -> Result<Self, Self::Error> {
        mirror_needs_turn(scene.mirror, scene.turn)?;
        Ok(Self {
            from: scene.from,
            snap: scene.snap,
            turn: scene.turn,
            offset: scene.offset,
            min_speed: scene.min_speed,
            flip: scene.flip,
            mirror: scene.mirror,
        })
    }
}

/// Faces `entity`'s [`Facing`] toward ground point `point` from the
/// entity's point (its `Position`, else its `Transform`), as
/// [`Facing::face_in`] does in the World's [`Orientation`], so it holds
/// until the entity's source turns it; false when the entity has no
/// facing or no point, or stands on `point`.
pub fn face_toward(world: &mut World, entity: Entity, point: Vec2) -> bool {
    let orientation = Orientation::of(world);
    let at = world
        .get::<Position>(entity)
        .map(|position| position.0)
        .or_else(|| {
            world
                .get::<Transform>(entity)
                .map(|transform| transform.position)
        });
    let (Some(at), Some(facing)) = (at, world.get_mut::<Facing>(entity)) else {
        return false;
    };
    let toward = point - at;
    let faces = toward.is_finite() && toward.length() >= f32::EPSILON;
    if faces {
        facing.face_in(toward, orientation);
    }
    faces
}

/// Sets every facing's direction from its source, its entity's rotation
/// when it turns and its `SpriteFlip` when it flips, by the direction it
/// draws at in the World's [`Orientation`]; `entities` is the frame's
/// scratch list.
fn facing(world: &mut World, entities: &mut Vec<Entity>) {
    let step = world.get_resource::<Time>().map_or(0.0, Time::fixed_step);
    let orientation = Orientation::of(world);
    entities.clear();
    entities.extend(world.query::<(Entity, &Facing)>().map(|(entity, _)| entity));
    for &entity in entities.iter() {
        let facing = *world.get::<Facing>(entity).unwrap();
        let input = match facing.from {
            FacingFrom::Motion => motion_of(world, entity, step),
            FacingFrom::Intent => world.get::<Intent>(entity).map(Intent::movement),
            FacingFrom::Aim => world.get::<Aim>(entity).and_then(Aim::direction),
        };
        let direction = input
            .and_then(|input| facing.snapped_in(input, orientation))
            .unwrap_or(facing.direction);
        world.get_mut::<Facing>(entity).unwrap().direction = direction;
        // The side and the angle are the drawn direction's: the ground's
        // own in the plain view.
        let shown = orientation.to_view(direction);
        // A mirror keeps its last side while the direction is vertical.
        let left = if shown.x == 0.0 {
            world.get::<SpriteFlip>(entity).is_some_and(|flip| flip.0)
        } else {
            shown.x < 0.0
        };
        let mirrored = facing.mirror && left;
        if facing.turn
            && let Some(transform) = world.get_mut::<Transform>(entity)
        {
            transform.rotation = if mirrored {
                shown.to_angle() - std::f32::consts::PI - facing.offset
            } else {
                shown.to_angle() + facing.offset
            };
        }
        if facing.mirror {
            write_flip(world, entity, left);
        } else if facing.flip && shown.x != 0.0 {
            write_flip(world, entity, shown.x < 0.0);
        }
    }
}

/// Sets `entity`'s `SpriteFlip` to `flipped`, inserting one the first time
/// it flips; afterwards it stays, so a turn moves no archetype.
pub(crate) fn write_flip(world: &mut World, entity: Entity, flipped: bool) {
    match world.get_mut::<SpriteFlip>(entity) {
        Some(flip) => flip.0 = flipped,
        None if flipped => world.insert(entity, SpriteFlip(true)),
        None => {}
    }
}

/// An entity's velocity: its `Velocity`, else its [`LinearMotion`]'s,
/// else its last step's move over the step.
fn motion_of(world: &World, entity: Entity, step: f32) -> Option<Vec2> {
    if let Some(velocity) = world.get::<Velocity>(entity) {
        return Some(velocity.0);
    }
    if let Some(motion) = world.get::<LinearMotion>(entity) {
        return Some(motion.velocity());
    }
    let moved = world.get::<Position>(entity)?.0 - world.get::<PrevPosition>(entity)?.0;
    (step > 0.0).then(|| moved / step)
}

impl Inspectable for Facing {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let from = match self.from {
            FacingFrom::Motion => "motion",
            FacingFrom::Intent => "intent",
            FacingFrom::Aim => "aim",
        };
        let snap = match self.snap {
            Snap::Free => "free",
            Snap::Horizontal => "horizontal",
            Snap::Four => "four",
            Snap::Eight => "eight",
        };
        let turn = if self.turn {
            format!(", turning +{:.2} rad", self.offset)
        } else {
            String::new()
        };
        let flip = match (self.flip, self.mirror) {
            (_, true) => ", mirroring",
            (true, false) => ", flipping",
            (false, false) => "",
        };
        vec![
            ("source", format!("{from}, snap {snap}{turn}{flip}")),
            ("direction", point(self.direction)),
        ]
    }
}

#[cfg(test)]
#[path = "../tests/facing.rs"]
mod tests;
