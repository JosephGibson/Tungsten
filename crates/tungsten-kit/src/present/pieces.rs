//! A body in pieces: what an entity is made of, wears and holds, each
//! piece's picture picked by the frame its body shows, and all of them
//! drawn as one stack over it (core's `SpriteLayers`). Nothing is spawned.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use tungsten_core::assets::data::DataStamp;
use tungsten_core::{
    AnimationRegistry, AnimationState, AssetRegistry, DataRef, DataRegistry, Entity, Inspectable,
    MissingAsset, Plugin, Schedule, SpawnContext, Sprite, SpriteAsset, SpriteAssetId, SpriteLayer,
    SpriteLayers, Time, World, system,
};

use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, RPG, describe, describe_kind,
    describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::positive;
use crate::foundation::tags::{TagFilter, Tags};
use crate::items::base::ItemBase;
use crate::items::inventory::Inventory;
use crate::lifecycle::hit_stop::{HIT_STOP_PRESENT, HitStops};
use crate::present::animation::ANIMATION_TICK;
use crate::present::at_point::{BEHIND, POINT_FOLLOW};
use crate::present::character::CHARACTER_ANIMATOR;

/// [`PiecesPlugin`]'s system, in the present phase after the animation
/// tick and the character animator, before the hit stop's present and the
/// point follower.
pub const PIECES_DRESS: &str = "pieces_dress";

/// The scene component's name and the data kind's, the kind's shape, its
/// loop's and its poses'.
pub(crate) const PIECES: &str = "pieces";
const PIECE: &str = "piece";
const PIECE_LOOP: &str = "piece_loop";
const PIECE_POSES: &str = "piece_poses";

/// The kind of [`PieceOrders`], and its shape.
pub(crate) const PIECE_ORDERS: &str = "piece_orders";
/// The shape of a row of its `places`.
const PIECE_PLACE: &str = "piece_place";

/// The part the body itself is.
const BODY: &str = "body";

/// One piece of a body, a `pieces` entry: the pictures it shows on each
/// frame of whoever wears it ([`Pieces`]).
///
/// Data form, `sprite` alone needed: `{ "sprite": "hat", "at": "head",
/// "place": 11300, "parts": ["hat"], "dye": "cloth", "when": { "none":
/// ["bareheaded"] }, "loop": { "frames": 3, "seconds": 0.1 } }`.
///
/// - `sprite`: how its pictures' names start. The picture is
///   `<sprite>_<build>_<tail>`, else `<sprite>_<tail>`, and without either
///   it is not drawn, which is said once a name.
/// - `at`: a point of the body's frame. Without it the tail is the body's
///   own name past its `frames`, so a coat keeps the body's frame, its
///   anchor on the body's. With it the tail is what follows `at` in the
///   name of the frame's point, so the point `head_se_bowed` asks for
///   `hat_se_bowed`, and a point named `head` alone for the body's facing,
///   `hat_se`; its anchor stands on the point. Of two such points, `hand_se`
///   and `hand_off_se` for `hand`, it takes the one that goes on with the
///   body's facing, else the shorter. A frame without one shows none. A
///   last `_behind` is no part of the tail: it is for what hangs on the
///   point ([`AtPoint`](crate::AtPoint)), and a piece goes by its place.
/// - `place`: where it stands from back to front, a higher one nearer, when
///   its picture's manifest entry has no `place` of its own; equal ones go
///   as they are worn.
/// - `parts`: the parts it stands in for. The last piece drawn of a part
///   has it, and an earlier one that names the same is not drawn: a helm
///   in place of the head. `body` is the body's own picture.
/// - `dye`: the wearer's colour of that name tints it.
/// - `when`: it shows while the wearer's tags pass.
/// - `loop`: its pictures end in `_0`, `_1` and on, each shown `seconds` of
///   the wearer's own time, which a hit stop holds.
/// - `limb`: one of the wearer's, which it is or is held in. Its tail is
///   then `<pose>_<facing>`, the pose the limb's: `{ "sprite": "arm",
///   "limb": "right", "at": "shoulder_right" }` asks for `arm_low_se`. While
///   the limb has no pose it is not drawn.
/// - `poses`: how the wearer's limbs are held while it is worn, drawn or
///   not, as rows: `{ "clip": "strike", "when": {}, "show": { "right":
///   ["up", "across"] } }`, a limb's pose, or one for each frame of the
///   body's clip. A limb takes the first row that fits it, of the last worn
///   piece with one: a row fits the clip it names, or any without one, while
///   its `when` passes. With `seconds`, one number or one a pose, the poses
///   run on the wearer's own time from when the limb took the row, whatever
///   the body's clip does, playing again included; the last then stays, or
///   with `loop` they go round.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    sprite: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    at: Option<String>,
    #[serde(default)]
    place: i32,
    #[serde(default)]
    parts: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dye: Option<String>,
    #[serde(default)]
    when: TagFilter,
    #[serde(default, rename = "loop", skip_serializing_if = "Option::is_none")]
    cycle: Option<PieceLoop>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limb: Option<String>,
    #[serde(default)]
    poses: Vec<PoseRow>,
}

/// A piece's loop: how many pictures it goes round, and the seconds each
/// shows.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PieceLoop {
    frames: std::num::NonZeroU32,
    #[serde(deserialize_with = "positive")]
    seconds: f32,
}

impl PieceLoop {
    /// The picture it shows at `time`, and the time it turns to the next.
    fn at(self, time: f64) -> (u64, f64) {
        let seconds = f64::from(self.seconds);
        let turns = (time / seconds).floor();
        (
            turns as u64 % u64::from(self.frames.get()),
            (turns + 1.0) * seconds,
        )
    }
}

/// A row of a piece's `poses`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PoseRow {
    /// The body's clip it is for: its name past the body's `frames` and
    /// before the facing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    clip: Option<String>,
    #[serde(default)]
    when: TagFilter,
    /// The poses of each limb it holds.
    show: BTreeMap<String, OneOrEach<String>>,
    /// How long each pose shows, on the wearer's own time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seconds: Option<OneOrEach<Seconds>>,
    #[serde(default, rename = "loop")]
    again: bool,
}

/// A time above nought.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
struct Seconds(#[serde(deserialize_with = "positive")] f32);

/// One for all, or a list of one each.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged, expecting = "one for all, or a list of one each")]
enum OneOrEach<T> {
    One(T),
    Each(Vec<T>),
}

impl<T> OneOrEach<T> {
    /// The `n`th one's, or the last's past the end of a list.
    fn at(&self, n: usize) -> Option<&T> {
        match self {
            Self::One(all) => Some(all),
            Self::Each(each) => each.get(n).or(each.last()),
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::One(_) => 1,
            Self::Each(each) => each.len(),
        }
    }
}

impl PoseRow {
    /// Whether it holds `limb` while the body plays `clip`.
    fn fits(&self, limb: &str, clip: Option<&str>, tags: Option<&Tags>) -> bool {
        self.show.contains_key(limb)
            && (self.clip.is_none() || self.clip.as_deref() == clip)
            && self.when.matches(tags)
    }

    /// `limb`'s pose on frame `frame` of the body's clip or, with times of
    /// its own, at `now` since `since`; and the time at which it changes.
    fn pose(&self, limb: &str, frame: usize, since: f64, now: f64) -> (Option<&str>, f64) {
        let Some(poses) = self.show.get(limb) else {
            return (None, f64::INFINITY);
        };
        let pose = |n: usize| poses.at(n).map(String::as_str);
        let span = |n: usize| Some(f64::from(self.seconds.as_ref()?.at(n)?.0));
        let round: Option<f64> = (0..poses.len()).map(span).sum();
        let Some(round) = round.filter(|&round| round > 0.0) else {
            return (pose(frame), f64::INFINITY);
        };
        let mut end = since;
        if self.again {
            end += ((now - since) / round).floor() * round;
        }
        for (n, seconds) in (0..poses.len()).filter_map(|n| Some((n, span(n)?))) {
            end += seconds;
            if now < end {
                return (pose(n), end);
            }
        }
        (
            pose(poses.len()),
            if self.again { now } else { f64::INFINITY },
        )
    }
}

/// Where a picture stands while another shows, a `piece_orders` entry. What
/// shows settles it, and no row waits for another's.
///
/// - `places`: `{ "pad_up_s": [{ "with": ["mail_low_s", "mail_mid_s"],
///   "place": 26100 }] }`. While one of `with` shows too, the picture stands
///   there in place of its own, up or down, by the first row that fits, the
///   entries by their IDs.
/// - `under`, after every entry's `places`: `{ "from": 11900, "under": {
///   "saw_across_se": { "lamp_low_se": 8000 } } }`. While the first picture
///   and the second both show, those of the first's limb that stand at
///   `from` or over it go down to that place, the lowest where several rows
///   fit, in their own order: the hand with the saw lies beyond the lamp.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PieceOrders {
    #[serde(default)]
    places: BTreeMap<String, Vec<PlaceRow>>,
    #[serde(default)]
    from: i32,
    #[serde(default)]
    under: BTreeMap<String, BTreeMap<String, i32>>,
}

/// A row of a [`PieceOrders`]' `places`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaceRow {
    /// It fits while one of these sprites shows.
    with: Vec<String>,
    place: i32,
}

/// A body and the pieces it wears, drawn as one: each frame its
/// [`Sprite`]'s picture and theirs fill its [`SpriteLayers`], so they
/// step, sort, flip, flash and tint together.
///
/// Its sprites are named `<frames>_<clip>_<facing>_<n>` and its clips
/// `<frames>_<clip>_<facing>`; while it shows a sprite of another name it
/// draws alone. Each piece it wears, a `pieces` entry ([`Piece`]) by ID,
/// finds its own picture for that frame, in this `build` when it has one.
/// Those come first, and after them what its worn items show: the `pieces`
/// of each one's base ([`ItemBase`]), by the slots' names, so of two the
/// later slot's has a part, or says how a limb is held. A piece named twice
/// is drawn once, as the last of them.
/// Its `dyes` are the colours its pieces name, as a sprite's `color`, times
/// that colour. They are looked up again only when something they hang on
/// has changed.
///
/// Scene name `pieces`: `{ "frames": "person", "build": "lean", "wear":
/// ["smock", "hat"], "dyes": { "cloth": [120, 60, 50, 255] } }`, `frames`
/// alone needed; the load checks that a clip starts so, and each ID. It is
/// data, but the kit does not save it: a game that changes it in play
/// registers it as saved. One that takes it off takes the [`SpriteLayers`]
/// off with it, or the last stack stays.
///
/// # Examples
///
/// ```
/// use tungsten_kit::Pieces;
///
/// let porter = Pieces::new("person")
///     .with_piece("smock")
///     .with_piece("hat")
///     .with_dye("cloth", [120, 60, 50, 255]);
/// let data = serde_json::json!({
///     "frames": "person",
///     "wear": ["smock", "hat"],
///     "dyes": { "cloth": [120, 60, 50, 255] },
/// });
/// assert_eq!(serde_json::from_value::<Pieces>(data).unwrap(), porter);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pieces {
    frames: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    build: Option<String>,
    #[serde(default)]
    wear: Vec<String>,
    #[serde(default)]
    dyes: BTreeMap<String, [u8; 4]>,
}

impl Pieces {
    /// A body whose sprites' and clips' names start with `frames`, wearing
    /// nothing.
    #[must_use]
    pub fn new(frames: impl Into<String>) -> Self {
        Self {
            frames: frames.into(),
            ..Self::default()
        }
    }

    /// The body, of this build: a piece's picture for it goes before the
    /// one every build shares.
    #[must_use]
    pub fn with_build(mut self, build: impl Into<String>) -> Self {
        self.build = Some(build.into());
        self
    }

    /// The body, wearing the `pieces` entry `id` after the others.
    #[must_use]
    pub fn with_piece(mut self, id: impl Into<String>) -> Self {
        self.wear.push(id.into());
        self
    }

    /// The body, the pieces that name the dye `name` tinted `color`.
    #[must_use]
    pub fn with_dye(mut self, name: impl Into<String>, color: [u8; 4]) -> Self {
        self.dyes.insert(name.into(), color);
        self
    }

    /// The IDs of the pieces it wears of its own, in order.
    #[must_use]
    pub fn wear(&self) -> &[String] {
        &self.wear
    }
}

impl Inspectable for Pieces {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let build = self.build.as_deref().unwrap_or("any build");
        vec![
            ("body", format!("{}, {build}", self.frames)),
            ("wear", self.wear.join(", ")),
        ]
    }
}

/// Registers the `pieces` data kind and scene component with their
/// descriptions, and [`PIECES_DRESS`] in the present phase.
#[derive(Debug, Default, Clone, Copy)]
pub struct PiecesPlugin;

impl Plugin for PiecesPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<Pieces>(world, "Pieces");
        world.register_data_kind_with_assets(PIECES, |piece: &Piece, world: &World| {
            piece.when.check(world, "when")?;
            let mut rows = piece.poses.iter().enumerate();
            rows.try_for_each(|(i, row)| row.when.check(world, &format!("poses.{i}.when")))
        });
        world.register_data_kind::<PieceOrders>(PIECE_ORDERS);
        describe_pieces(world);
        world.register_component_with_assets(
            PIECES,
            check_pieces,
            |pieces: Pieces, _: &SpawnContext<'_>| (pieces,),
        );
        if !world.has_resource::<Wardrobe>() {
            world.insert_resource(Wardrobe::default());
        }
        schedule.add(
            Phase::Present.stage(),
            Phase::Present.join(
                system(PIECES_DRESS, pieces_dress)
                    .after_if_present(ANIMATION_TICK)
                    .after_if_present(CHARACTER_ANIMATOR)
                    .before_if_present(HIT_STOP_PRESENT)
                    .before_if_present(POINT_FOLLOW),
            ),
        );
    }
}

/// The load's check of a `pieces` component: its clips and each piece.
fn check_pieces(pieces: &Pieces, world: &World) -> Result<(), MissingAsset> {
    if let Some(clips) = world.get_resource::<AnimationRegistry>()
        && !clips
            .iter()
            .any(|(id, _)| past(id, &pieces.frames).is_some_and(|clip| !clip.is_empty()))
    {
        return Err(MissingAsset::new(
            "frames",
            "animation prefix",
            pieces.frames.as_str(),
        ));
    }
    for (i, id) in pieces.wear.iter().enumerate() {
        DataRef::<Piece>::by_id(id.as_str()).check(world, &format!("wear.{i}"))?;
    }
    Ok(())
}

/// What follows `start` in `name` and its `_`, empty for `start` alone;
/// `None` for a name that starts otherwise.
fn past<'a>(name: &'a str, start: &str) -> Option<&'a str> {
    let rest = name.strip_prefix(start)?;
    if rest.is_empty() {
        Some(rest)
    } else {
        rest.strip_prefix('_')
    }
}

/// What a holder's stack was made from, kept beside it.
#[derive(Debug, Default)]
struct Dressed {
    /// Its own time, in seconds: the game's less what hit stops held of it.
    time: f64,
    /// The time at which a loop of its next turns.
    turn: f64,
    frame: Option<SpriteAssetId>,
    /// The clip its sprite plays, and the frame of it.
    clip: String,
    step: u32,
    sprites: u64,
    data: Option<DataStamp>,
    tags: Option<Tags>,
    pieces: Pieces,
    /// The base worn in each slot that has one.
    items: Vec<(String, String)>,
    /// The row each limb takes its pose from, by its piece and its place
    /// there, and since when.
    limbs: BTreeMap<String, (String, usize, f64)>,
}

/// A picture of a body's, as it is put in order.
struct Shown<'a> {
    place: i32,
    /// Its own place, whatever a [`PieceOrders`]' `under` says.
    own: i32,
    limb: Option<&'a str>,
    layer: SpriteLayer,
}

/// The dresser's scratch, and what it has said is missing.
#[derive(Debug, Default)]
struct Wardrobe {
    holders: Vec<Entity>,
    missed: BTreeSet<String>,
}

/// Fills every holder's [`SpriteLayers`] for the frame its body shows; one
/// for whom nothing has changed keeps its own. A World with none runs no
/// query (`D-247`).
fn pieces_dress(world: &mut World) {
    if !world.has_any::<Pieces>() {
        return;
    }
    let mut wardrobe = std::mem::take(world.resource_mut::<Wardrobe>());
    wardrobe.holders.clear();
    wardrobe.holders.extend(
        world
            .query::<(Entity, &Pieces, &Sprite)>()
            .map(|(holder, _, _)| holder),
    );
    let delta = world.get_resource::<Time>().map_or(0.0, Time::delta);
    for &holder in &wardrobe.holders {
        if !world.has::<Dressed>(holder) || !world.has::<SpriteLayers>(holder) {
            world.insert_bundle(holder, (Dressed::default(), SpriteLayers::default()));
        }
        let mut dressed = std::mem::take(world.get_mut::<Dressed>(holder).unwrap());
        let share = world
            .get_resource::<HitStops>()
            .map_or(1.0, |stops| stops.free_share(holder));
        dressed.time += f64::from(delta * share);
        if let Some(layers) = dressed.dress(world, holder, &mut wardrobe.missed) {
            world.get_mut::<SpriteLayers>(holder).unwrap().0 = layers;
        }
        *world.get_mut::<Dressed>(holder).unwrap() = dressed;
    }
    *world.resource_mut::<Wardrobe>() = wardrobe;
}

/// The base of each item `holder` wears, with its slot's name, by name.
fn worn_bases(world: &World, holder: Entity) -> impl Iterator<Item = (&str, &str)> {
    let slots = world.get::<Inventory>(holder).into_iter();
    slots
        .flat_map(Inventory::slots)
        .filter_map(|(name, slot)| Some((name, slot.item()?.base())))
}

impl Dressed {
    /// `holder`'s stack from the back to the front, or `None` while all it
    /// hangs on is as it was.
    fn dress(
        &mut self,
        world: &World,
        holder: Entity,
        missed: &mut BTreeSet<String>,
    ) -> Option<Vec<SpriteLayer>> {
        let assets = world.get_resource::<AssetRegistry>()?;
        let data = world.get_resource::<DataRegistry>()?;
        let pieces = world.get::<Pieces>(holder)?;
        let frame = world.get::<Sprite>(holder)?.asset_id;
        let tags = world.get::<Tags>(holder);
        let (clip, step) = world
            .get::<AnimationState>(holder)
            .map_or(("", 0), |state| (&state.animation_id, state.frame_index));
        if self.time < self.turn
            && self.frame == Some(frame)
            && self.clip == clip
            && self.step == step
            && self.sprites == assets.sprite_epoch()
            && self.data.as_ref() == Some(data.stamp())
            && self.tags.as_ref() == tags
            && self.pieces == *pieces
            && (self.items.iter())
                .map(|(slot, base)| (&**slot, &**base))
                .eq(worn_bases(world, holder))
        {
            return None;
        }
        self.frame = Some(frame);
        clip.clone_into(&mut self.clip);
        self.step = step;
        self.sprites = assets.sprite_epoch();
        self.data = Some(data.stamp().clone());
        self.tags = tags.cloned();
        self.pieces.clone_from(pieces);
        self.items = worn_bases(world, holder)
            .map(|(slot, base)| (slot.to_owned(), base.to_owned()))
            .collect();
        self.turn = f64::INFINITY;
        let name = assets.sprite_name(frame).unwrap_or_default();
        let (Some(body), Some(own)) = (assets.sprite(frame), past(name, &pieces.frames)) else {
            self.limbs.clear();
            return Some(Vec::new());
        };
        let facing = own
            .rsplit('_')
            .find(|part| !part.bytes().all(|byte| byte.is_ascii_digit()))
            .unwrap_or_default();
        let of_items = worn_bases(world, holder).flat_map(|(slot, base)| {
            let base = data.get::<ItemBase>(base).into_iter();
            base.flat_map(move |base| base.pieces(slot))
        });
        let mut worn = Vec::with_capacity(pieces.wear.len());
        for id in pieces.wear.iter().map(String::as_str).chain(of_items) {
            match data.get::<Piece>(id) {
                Some(piece) if piece.when.matches(tags) => {
                    // Two items' piece, or an item's and his own, is drawn once.
                    worn.retain(|&(other, _)| other != id);
                    worn.push((id, piece));
                }
                Some(_) => {}
                None => {
                    miss(missed, format!("the piece `{id}`"));
                }
            }
        }
        let clip = past(clip, &pieces.frames).map(|clip| {
            let bare = clip.strip_suffix(facing);
            bare.and_then(|bare| bare.strip_suffix('_')).unwrap_or(clip)
        });
        let poses = self.hold(&worn, clip, tags);
        let mut taken: Vec<&str> = Vec::new();
        let mut shown = Vec::with_capacity(worn.len() + 1);
        // From the last worn, which keeps the parts it stands in for.
        for &(_, piece) in worn.iter().rev() {
            if piece.parts.iter().any(|part| taken.contains(&&**part)) {
                continue;
            }
            let (mut tail, spot) = match &piece.at {
                None => (own.to_owned(), body.anchor),
                Some(at) => {
                    let Some((tail, spot)) = body
                        .points
                        .iter()
                        .filter_map(|(name, &spot)| {
                            let name = name.strip_suffix(BEHIND).unwrap_or(name);
                            Some((past(name, at)?, spot))
                        })
                        .min_by_key(|(tail, _)| (past(tail, facing).is_none(), tail.len()))
                    else {
                        continue;
                    };
                    let tail = if tail.is_empty() { facing } else { tail };
                    (tail.to_owned(), Some(spot))
                }
            };
            if let Some(limb) = &piece.limb {
                let Some(pose) = poses.get(&**limb) else {
                    continue;
                };
                tail = format!("{pose}_{facing}");
            }
            if let Some(cycle) = piece.cycle {
                let (n, turn) = cycle.at(self.time);
                tail = format!("{tail}_{n}");
                self.turn = self.turn.min(turn);
            }
            let Some((sprite, picture)) = piece.picture(assets, pieces.build.as_deref(), &tail)
            else {
                miss(missed, format!("the sprite `{}_{tail}`", piece.sprite));
                continue;
            };
            let dye = piece.dye.as_ref().and_then(|dye| pieces.dyes.get(dye));
            let layer = SpriteLayer {
                sprite,
                at: over(spot, picture.anchor),
                color: dye.copied().unwrap_or([255; 4]),
            };
            taken.extend(piece.parts.iter().map(String::as_str));
            let place = picture.place.unwrap_or(piece.place);
            shown.push(Shown {
                place,
                own: place,
                limb: piece.limb.as_deref(),
                layer,
            });
        }
        if !taken.contains(&BODY) {
            let place = body.place.unwrap_or_default();
            shown.push(Shown {
                place,
                own: place,
                limb: None,
                layer: SpriteLayer::new(frame),
            });
        }
        shown.reverse();
        let orders: Vec<_> = data.entries::<PieceOrders>().collect();
        if !orders.is_empty() {
            let names: Vec<_> = shown
                .iter()
                .map(|shown| assets.sprite_name(shown.layer.sprite).unwrap_or_default())
                .collect();
            for (name, shown) in names.iter().zip(&mut shown) {
                let mut rows = orders.iter().map(|(_, orders)| orders.place(name, &names));
                if let Some(place) = rows.find_map(|place| place) {
                    (shown.place, shown.own) = (place, place);
                }
            }
            for (_, orders) in orders {
                orders.lower(&names, &mut shown);
            }
        }
        shown.sort_by_key(|shown| (shown.place, shown.own));
        Some(shown.into_iter().map(|shown| shown.layer).collect())
    }

    /// The pose of each limb of the pieces `worn` that has one, while the
    /// body plays `clip`; keeps since when each took its row.
    fn hold<'a>(
        &mut self,
        worn: &[(&str, &'a Piece)],
        clip: Option<&str>,
        tags: Option<&Tags>,
    ) -> BTreeMap<&'a str, &'a str> {
        let before = std::mem::take(&mut self.limbs);
        let mut poses = BTreeMap::new();
        for limb in worn.iter().filter_map(|(_, piece)| piece.limb.as_deref()) {
            if self.limbs.contains_key(limb) {
                continue;
            }
            let row = worn.iter().rev().find_map(|&(id, piece)| {
                let mut rows = piece.poses.iter().enumerate();
                let (n, row) = rows.find(|(_, row)| row.fits(limb, clip, tags))?;
                Some((id, n, row))
            });
            let Some((id, n, row)) = row else {
                continue;
            };
            let since = match before.get(limb) {
                Some((piece, row, since)) if piece == id && *row == n => *since,
                _ => self.time,
            };
            let (pose, turn) = row.pose(limb, self.step as usize, since, self.time);
            self.turn = self.turn.min(turn);
            self.limbs
                .insert(limb.to_owned(), (id.to_owned(), n, since));
            poses.extend(pose.map(|pose| (limb, pose)));
        }
        poses
    }
}

impl PieceOrders {
    /// Where its `places` put the picture `name` while `names` show.
    fn place(&self, name: &str, names: &[&str]) -> Option<i32> {
        let mut rows = self.places.get(name)?.iter();
        let row = rows.find(|row| row.with.iter().any(|with| names.contains(&&**with)))?;
        Some(row.place)
    }

    /// Puts each limb down whose picture has a row of its `under` for
    /// another that shows, `names` being the names of `shown`.
    fn lower(&self, names: &[&str], shown: &mut [Shown<'_>]) {
        for (n, name) in names.iter().enumerate() {
            let Some(under) = self.under.get(*name) else {
                continue;
            };
            let fits = names.iter().filter_map(|other| under.get(*other));
            let Some(&place) = fits.min() else {
                continue;
            };
            let limb = shown[n].limb;
            for (other, shown) in shown.iter_mut().enumerate() {
                if (other == n || limb.is_some() && shown.limb == limb) && shown.own >= self.from {
                    shown.place = shown.place.min(place);
                }
            }
        }
    }
}

impl Piece {
    /// Its picture for `tail`: `build`'s own, else the one all share.
    fn picture<'a>(
        &self,
        assets: &'a AssetRegistry,
        build: Option<&str>,
        tail: &str,
    ) -> Option<(SpriteAssetId, &'a SpriteAsset)> {
        let find = |name: String| {
            let id = assets.sprite_id(&name)?;
            Some((id, assets.sprite(id)?))
        };
        build
            .and_then(|build| find(format!("{}_{build}_{tail}", self.sprite)))
            .or_else(|| find(format!("{}_{tail}", self.sprite)))
    }
}

/// Where the top-left of a picture anchored at `anchor` stands in the
/// body's frame, the anchor on `spot`: the nearest texel.
fn over(spot: Option<[f32; 2]>, anchor: Option<[f32; 2]>) -> [i32; 2] {
    let ([x, y], [left, top]) = (spot.unwrap_or_default(), anchor.unwrap_or_default());
    [x - left, y - top].map(|gap| (gap + 0.5).floor() as i32)
}

/// Says once that `what` is missing, and whether it did now.
fn miss(missed: &mut BTreeSet<String>, what: String) -> bool {
    let new = !missed.contains(&what);
    if new {
        log::warn!("pieces: {what} is missing, so it is not drawn");
        missed.insert(what);
    }
    new
}

/// Describes the `pieces` and `piece_orders` kinds, the component, and the
/// shapes of an entry of each, a loop, a row of poses and one of places.
fn describe_pieces(world: &mut World) {
    describe_kind(
        world,
        PIECES,
        "A piece of a body in the shape piece: the pictures it shows on each frame of whoever wears it.",
    );
    describe(
        world,
        ComponentDescription::new(
            PIECES,
            "Draws the entity's sprite and the pieces it wears as one body, each piece's picture picked by the frame the sprite shows, so they step, sort, flip, flash and tint together; unsaved, so a game that changes it in play registers it.",
        )
        .field(FieldDescription::new(
            "frames",
            FieldType::Text,
            "how its sprites' and clips' names start: `<frames>_<clip>_<facing>_<n>` and `<frames>_<clip>_<facing>`; the load checks that a clip does; it draws alone while it shows another sprite",
        ))
        .field(
            FieldDescription::new(
                "build",
                FieldType::Text,
                "a piece's picture for this build, `<sprite>_<build>_…`, goes before the one all builds share",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "wear",
                FieldType::List(Box::new(FieldType::Text)),
                "`pieces` IDs, over the body in this order where their places are equal, its worn items' `pieces` after them; the load checks each",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "dyes",
                FieldType::Object("dye name → [r, g, b, a], each 0 to 255, as a sprite's `color`"),
                "the colours its pieces name, each times the sprite's own",
            )
            .default("{}"),
        )
        .genre(RPG)
        .genre(ARPG)
        .sample(r#"{ "frames": "person" }"#)
        .roundtrip(round_trip::<Pieces>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            PIECE,
            "A piece of a body, a `pieces` entry: its picture is `<sprite>_<build>_<tail>`, else `<sprite>_<tail>`, the tail given by the body's frame.",
        )
        .field(FieldDescription::new(
            "sprite",
            FieldType::Text,
            "how its pictures' names start; a missing one is said once and not drawn",
        ))
        .field(
            FieldDescription::new(
                "at",
                FieldType::Text,
                "the start of a point's name on the body's frame: what follows it, a last `_behind` apart, is the tail, the body's facing where nothing does, and the picture's anchor stands on it; of two, the one that goes on with the body's facing, else the shorter; none, none shown; without `at` the tail is the body's own name past `frames`, anchor on anchor",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "place",
                FieldType::I64 {
                    min: Some(i64::from(i32::MIN)),
                    max: Some(i64::from(i32::MAX)),
                },
                "from back to front, a higher one nearer, for a picture whose manifest entry has no `place`",
            )
            .default("0"),
        )
        .field(
            FieldDescription::new(
                "parts",
                FieldType::List(Box::new(FieldType::Text)),
                "the parts it stands in for, `body` the body's own picture: the last piece drawn of a part has it, and an earlier one that names it is not drawn",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "dye",
                FieldType::Text,
                "the wearer's dye of this name tints it",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "when",
                FieldType::Filter,
                "it shows while the wearer's tags pass; the load checks each",
            )
            .default("{}"),
        )
        .field(
            FieldDescription::new(
                "loop",
                FieldType::Shape(PIECE_LOOP),
                "its pictures end in `_0`, `_1` and on, by turns",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "limb",
                FieldType::Text,
                "the wearer's limb it is or is held in: its tail is then `<pose>_<facing>`, the limb's pose; not drawn while the limb has none",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "poses",
                FieldType::List(Box::new(FieldType::Shape(PIECE_POSES))),
                "how the wearer's limbs are held while it is worn, drawn or not: a limb takes the first row that fits, of the last worn piece with one",
            )
            .default("[]"),
        )
        .sample(r#"{ "sprite": "smock" }"#)
        .roundtrip(round_trip::<Piece>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            PIECE_POSES,
            "A row of a piece's `poses`: the poses of its wearer's limbs while it fits.",
        )
        .field(
            FieldDescription::new(
                "clip",
                FieldType::Text,
                "the body's clip it fits, its name past the body's `frames` and before the facing; null fits any",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "when",
                FieldType::Filter,
                "it fits while the wearer's tags pass; the load checks each",
            )
            .default("{}"),
        )
        .field(FieldDescription::new(
            "show",
            FieldType::Object("limb → a pose, or a list of one for each frame of the body's clip"),
            "the poses of the limbs it holds; past a list's end its last stays",
        ))
        .field(
            FieldDescription::new(
                "seconds",
                FieldType::Object("f32 (> 0), or a list of one a pose"),
                "the poses run on the wearer's own time, each so long, from when the limb takes the row, whatever the body's clip does, playing again included",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "loop",
                FieldType::Bool,
                "with `seconds`, go round; else the last pose stays",
            )
            .default("false"),
        )
        .sample(r#"{ "show": { "right": "low" } }"#)
        .roundtrip(round_trip::<PoseRow>),
    );
    describe_kind(
        world,
        PIECE_ORDERS,
        "Where a picture stands while another shows, and which of two hands' goes under the other's, in the shape piece_orders.",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            PIECE_ORDERS,
            "A `piece_orders` entry: a picture's other place while one of some others shows; then, while two pictures show together, those of the first one's limb that stand at `from` or over it go down to the place given, in their own order.",
        )
        .field(
            FieldDescription::new(
                "places",
                FieldType::Object("sprite name → rows in the shape piece_place"),
                "where that picture stands in place of its own, by the first row that fits, the entries by their IDs",
            )
            .default("{}"),
        )
        .field(
            FieldDescription::new(
                "from",
                FieldType::I64 {
                    min: Some(i64::from(i32::MIN)),
                    max: Some(i64::from(i32::MAX)),
                },
                "the least place of what `under` puts down, asked once every entry's `places` are given",
            )
            .default("0"),
        )
        .field(
            FieldDescription::new(
                "under",
                FieldType::Object("sprite name → { sprite name → place }"),
                "the first picture, the second, and where the first's limb goes, the lowest where several rows fit",
            )
            .default("{}"),
        )
        .sample(
            r#"{ "places": { "pad_up_s": [{ "with": ["mail_low_s"], "place": 12 }] }, "from": 10, "under": { "saw_across_se": { "lamp_low_se": 5 } } }"#,
        )
        .roundtrip(round_trip::<PieceOrders>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            PIECE_PLACE,
            "A row of a `piece_orders` entry's `places`: where its picture stands while one of these shows too.",
        )
        .field(FieldDescription::new(
            "with",
            FieldType::List(Box::new(FieldType::Text)),
            "sprite names, one of them enough",
        ))
        .field(FieldDescription::new(
            "place",
            FieldType::I64 {
                min: Some(i64::from(i32::MIN)),
                max: Some(i64::from(i32::MAX)),
            },
            "from back to front, up or down from the picture's own",
        ))
        .sample(r#"{ "with": ["mail_low_s"], "place": 12 }"#)
        .roundtrip(round_trip::<PlaceRow>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            PIECE_LOOP,
            "A piece's pictures shown by turns, over and over, on its wearer's own time, which a hit stop holds.",
        )
        .field(FieldDescription::new(
            "frames",
            FieldType::U32 {
                min: Some(1),
                max: None,
            },
            "how many",
        ))
        .field(FieldDescription::new(
            "seconds",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "how long each shows",
        ))
        .sample(r#"{ "frames": 3, "seconds": 0.1 }"#)
        .roundtrip(round_trip::<PieceLoop>),
    );
}

#[cfg(test)]
#[path = "../tests/pieces.rs"]
mod tests;
