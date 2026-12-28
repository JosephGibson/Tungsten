//! The site (SX45): the outside's one room, [`YARD`], generated from the
//! listed room [`SITE`], its template, by the generator [`GENERATOR`]. The
//! template keeps the ground, the walls, the `entry` and the `exit`, and
//! holds one exemplar of each thing the generator lays, since a room's
//! entries are copies: a 2 × 2 wall block, a raider, a remains, a salvage
//! cache, and one of each kind of demon, so a kind more is an object more.
//!
//! Demons stand in packs of a kind and raiders in one band, each a squad
//! of its own, at the level of the day and its threat ([`State::level`]),
//! and the first of each may be of an older rank ([`rank`]). The last of a
//! band breaks: each loss takes its share of what the band has.
//!
//! A generator is given its seed and nothing else, and a save keeps the
//! seed alone, so the region's state reaches it packed in the seed: a gap
//! worked around here, in the roadmap's forced-change log. [`seed_of`]
//! packs the day and the day's [`State`] under a draw of the parish's
//! seed; [`day_of`] and [`state_of`] read them back. One site stands a
//! day, the day he reaches it: [`prepare`] keeps that day's and replaces
//! another's, and the game holds no seed of its own.
//!
//! The town's lost come over that, since no seed names them: as he enters,
//! [`meet`] stands up to [`MOST_LOST`] of [`Stages`]' there, each a demon of
//! the kind their own draw gives, saved with the site. One he strikes down
//! leaves the body they were ([`fell`]); one he does not is at the next day's
//! site again. And one site in three has two Censers, whom the
//! [purge](crate::features::purge::meet) stands there after them.

use std::collections::BTreeMap;

use tungsten::areas::{AREAS_TRAVEL, AreaChanged};
use tungsten::core::assets::room::{RoomObject, RoomRegistry};
use tungsten::core::assets::{Generate, RoomGenerator};
use tungsten::core::save::{Saved, Value};
use tungsten::core::{
    CommandBuffer, Entity, EventCursor, EventQueue, Schedule, Stage, TilemapInstance, Vec2, World,
    system,
};
use tungsten::kit::sim::SimClock;
use tungsten::kit::{
    Damaged, GroundItem, Health, Level, Phase, Pickup, Tags, centre_of, ensure_phases, keyed_draw,
};
use tungsten::{Plugin, SceneEntity};

use crate::features::people::Townsperson;
use crate::features::stages::{Lost, Stages};
use crate::features::trip::{SITE, SITES_AT, YARD};
use crate::features::{dead, parish, spiral};
use crate::game::GAMEPLAY;

/// The generator's ID, the prefix of its rooms and its one room's own
/// name: [`YARD`] is `<PREFIX>_<LOCAL>`.
pub const GENERATOR: &str = "site";
pub const PREFIX: &str = "site";
pub const LOCAL: &str = "yard";

/// The seed's key among the parish seed's draws, and its state's.
const SITE_KEY: u64 = 0x5349_5445;
const STATE_KEY: u64 = 0x5354_4154;

/// The template's exemplars by their names: the wall block, a shape, and the
/// objects that are no demon. Every other object is one kind of demon.
pub const BLOCK: &str = "block";
pub const RAIDER: &str = "raider";
pub const REMAINS: &str = "remains";
pub const CACHE: &str = "salvage";

/// The first column a block's corner takes, east of column 8, and the
/// first an object stands in: 272 px or more from the `entry`, beyond a
/// demon's sight. A raider sees 320 px, so its first is further.
const BLOCKS_FROM: u32 = 9;
pub const OBJECTS_FROM: u32 = 14;
pub const RAIDERS_FROM: u32 = 16;

/// The rows the `entry`'s line runs between, kept clear of blocks and
/// bodies: his way in, and a foe's straight way to him.
const LANE: [u32; 2] = [11, 12];

/// The highest level a site's foes have.
pub const MOST: u32 = 10;

/// What a band's losses take of its morale together: a share of it each, so
/// that one with a single raider left breaks, whatever its size.
const NERVE: f64 = 1.2;

/// The rank of the first of a pack or a band by a draw of twelve: an old one a
/// quarter of the time, and from a threat of 2 a dire one of the rest.
#[must_use]
pub fn rank(draw: usize, threat: u32) -> Option<&'static str> {
    match draw {
        0 if threat >= 2 => Some("dire"),
        1..=3 => Some("old"),
        _ => None,
    }
}

/// The region's state, a seed's low four bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct State {
    /// 0 to 3, by the district's discord at the departure.
    pub threat: u32,
    /// Whether raiders are out.
    pub raiders: bool,
    /// Whether a second body lies there.
    pub second: bool,
}

impl State {
    /// How many demons, raiders and bodies the site holds.
    #[must_use]
    pub fn counts(self) -> [usize; 3] {
        let threat = self.threat as usize;
        let raiders = if self.raiders { 2 + threat / 2 } else { 0 };
        [2 + threat, raiders, 1 + usize::from(self.second)]
    }

    /// How many demons stand in each of its packs: one pack, and two from a
    /// threat of 2.
    #[must_use]
    pub fn packs(self) -> Vec<usize> {
        let [demons, ..] = self.counts();
        match self.threat {
            0 | 1 => vec![demons],
            _ => vec![demons - demons / 2, demons / 2],
        }
    }

    /// The level of its foes on `day`: a level a threat over the first and one
    /// each three days, [`MOST`] at most.
    #[must_use]
    pub fn level(self, day: u32) -> u32 {
        (1 + self.threat + day.saturating_sub(1) / 3).min(MOST)
    }
}

/// The state `seed` carries.
#[must_use]
pub fn state_of(seed: u64) -> State {
    State {
        threat: (seed & 3) as u32,
        raiders: seed & 4 != 0,
        second: seed & 8 != 0,
    }
}

/// The day `seed` carries, in twelve bits.
#[must_use]
pub fn day_of(seed: u64) -> u32 {
    (seed >> 4 & 0xfff) as u32
}

/// The site's seed on `day` under the parish's seed: a draw of the day
/// over the day itself and its state, whose threat is `threat`, the
/// district's at the departure ([`spiral::threat`]), 3 at most, and whose
/// raiders and second body are draws of the day.
#[must_use]
pub fn seed_of(parish: u64, day: u32, threat: u32) -> u64 {
    let day = u64::from(day) & 0xfff;
    let threat = u64::from(threat.min(3));
    let draw = keyed_draw(parish, STATE_KEY, day);
    let state = threat | (draw & 1) << 2 | (draw >> 1 & 1) << 3;
    keyed_draw(parish, SITE_KEY, day) << 16 | day << 4 | state
}

/// The run's day at world time `at`, from 1: the whole days its clock
/// counts to then, and one. `None` before the clock's first step.
#[must_use]
pub fn day_at(world: &World, at: u64) -> Option<u32> {
    let clock = world.get_resource::<SimClock>()?;
    let day = at / clock.calendar_in_use().day_ms().max(1) + 1;
    clock.started().then_some((day & 0xfff) as u32)
}

/// Makes [`YARD`] `day`'s site: one generated for that day stays, with
/// what its kept record holds; another day's, or none, is removed and
/// that day's generated in its place.
///
/// # Errors
///
/// The generation's own error, with no site left standing.
pub fn prepare(world: &mut World, day: u32) -> Result<(), String> {
    let rooms = world.get_resource::<RoomRegistry>();
    let made = rooms
        .and_then(|rooms| rooms.generation(YARD))
        .map(|generation| day_of(generation.seed));
    if made == Some(day & 0xfff) {
        return Ok(());
    }
    remove(world);
    let parish = parish::data(world).map_or(0, |parish| parish.seed);
    world
        .generate_rooms(
            GENERATOR,
            seed_of(parish, day, spiral::threat(world)),
            PREFIX,
        )
        .map(drop)
        .map_err(|err| err.to_string())
}

/// Puts [`YARD`] away and forgets it, its kept record too, so the next
/// departure generates: a run's end, and a day's.
pub fn remove(world: &mut World) {
    let rooms = world.get_resource::<RoomRegistry>();
    if rooms.is_none_or(|rooms| rooms.room(YARD).is_none()) {
        return;
    }
    // What a kill left there is saved in the yard's area under no name,
    // which a room's despawn leaves.
    let left: Vec<Entity> = world
        .query::<(Entity, &Saved)>()
        .filter(|(_, saved)| saved.area() == Some(YARD))
        .map(|(entity, _)| entity)
        .collect();
    for entity in left {
        world.despawn(entity);
    }
    let gone = world.despawn_room(YARD).map(drop);
    if let Err(err) = gone.and_then(|()| world.remove_room(YARD).map(drop)) {
        log::warn!("The site `{YARD}` stays: {err}");
    }
}

/// The most of the lost that stand in one day's site, those who fell there
/// counted.
pub const MOST_LOST: usize = 3;

/// What one of the lost is drawn by, beside the save ID they had in town: the
/// kind they are, one for good, and the cell they stand in, by the site.
const KIND: u64 = 0x4c4f_5354;
const CELL: u64 = 0x4345_4c4c;

/// How far apart one of the lost and what stands there already are at the
/// least, in px: a cell between them.
const APART: f32 = 48.0;

/// The tag of whatever a site holds against him.
const FOE: &str = "team.foe";

/// [`meet`] and [`fell`]'s names in the schedule.
pub const MEET: &str = "site_meet";
pub const FELL: &str = "site_fell";

/// Adds [`meet`] to the frame's pre-update, after the areas driver's system,
/// which says when he has entered, and [`fell`] to the react phase, after the
/// step's hits have landed.
pub struct SitePlugin;

impl Plugin for SitePlugin {
    fn build(&self, schedule: &mut Schedule, _: &mut World) {
        ensure_phases(schedule);
        let mut changes = EventCursor::<AreaChanged>::new();
        let meet = system(MEET, move |world: &mut World| meet(world, &mut changes));
        schedule.add(Stage::PreUpdate, meet.after(AREAS_TRAVEL));
        let mut hits = EventCursor::<Damaged>::new();
        let fell = system(FELL, move |world: &mut World| fell(world, &mut hits));
        schedule.add(Phase::React.stage(), Phase::React.join(fell));
    }
}

/// `site_meet`, in the frame's pre-update, once he has entered [`YARD`]: each
/// of the lost not met there yet, oldest first and [`MOST_LOST`] a site at
/// most, stands in it as a demon at the site's level, where [`ground`] has
/// room.
pub fn meet(world: &mut World, changes: &mut EventCursor<AreaChanged>) {
    let Some(queue) = world.get_resource::<EventQueue<AreaChanged>>() else {
        return;
    };
    let mut entered = false;
    for change in changes.read(queue) {
        entered = change.to.as_deref() == Some(YARD);
    }
    let Some(stages) = world.get_resource::<Stages>().filter(|_| entered) else {
        return;
    };
    let Some((seed, kinds, mut free)) = ground(world) else {
        return;
    };
    let day = day_of(seed);
    let (last, met) = stages.met;
    let mut met = if last == day { met } else { 0 };
    let coming = stages.lost.iter().filter(|lost| lost.met != Some(day));
    let coming = coming.take(MOST_LOST.saturating_sub(met));
    let coming: Vec<Lost> = coming.cloned().collect();
    let parish = parish::data(world).map_or(0, |parish| parish.seed);
    let level = Level::fixed(state_of(seed).level(day));
    for Lost { id, who, .. } in coming {
        let name = who.name();
        if free.is_empty() || kinds.is_empty() {
            log::warn!("The site has no room for {name}");
            return;
        }
        let pick = |seed: u64, key: u64, from: usize| keyed_draw(seed, id, key) as usize % from;
        let at = free[pick(seed, CELL, free.len())];
        let prepared = world.prepare_prefab(&kinds[pick(parish, KIND, kinds.len())], at);
        let prepared = match prepared {
            Ok(prepared) => prepared,
            Err(err) => {
                log::warn!("{name} is not at the site: {err}");
                continue;
            }
        };
        free.retain(|cell| cell.distance(at) > APART);
        let scene = SceneEntity { state_id: GAMEPLAY };
        let prepared = prepared.with((scene, level.clone(), who));
        prepared.saved(world, Some(YARD)).spawn(world);
        let stages = world.resource_mut::<Stages>();
        if let Some(lost) = stages.lost.iter_mut().find(|lost| lost.id == id) {
            lost.met = Some(day);
        }
        met += 1;
        stages.met = (day, met);
    }
}

/// What [`meet`] stands the lost on, and the purge its Censers: the site's
/// seed, the prefabs of the template's demons, and in world px the middle of
/// each cell with room for one more, none beside what the generator laid.
/// `None` with no site live.
pub fn ground(world: &World) -> Option<(u64, Vec<String>, Vec<Vec2>)> {
    let rooms = world.get_resource::<RoomRegistry>()?;
    let seed = rooms.generation(YARD)?.seed;
    let corner = world.get::<TilemapInstance>(rooms.live(YARD)?)?.origin;
    let others = [RAIDER, REMAINS, CACHE];
    let demons = rooms.room(SITE)?.objects.iter();
    let demons = demons.filter(|object| !others.contains(&object.id.as_str()));
    let kinds = demons.map(|object| object.prefab.clone()).collect();
    let room = rooms.room(YARD)?;
    let blocks = room
        .shapes
        .iter()
        .filter(|shape| shape.id.starts_with(BLOCK));
    let blocks: Vec<[u32; 2]> = blocks
        .filter_map(|shape| shape.rect.map(|[x, y, ..]| [x, y]))
        .collect();
    let cell = Vec2::new(room.cell[0] as f32, room.cell[1] as f32);
    let on = |at: [f32; 2]| corner + Vec2::from_array(at) * cell;
    let laid: Vec<Vec2> = room.objects.iter().map(|object| on(object.at)).collect();
    let open = standing(room.size, &blocks).into_iter();
    let open = open.map(|[x, y]| on([x as f32 + 0.5, y as f32 + 0.5]));
    let free = open.filter(|at| laid.iter().all(|laid| laid.distance(*at) > APART));
    Some((seed, kinds, free.collect()))
}

/// `site_fell`, each step in the react phase: one of the lost struck down
/// leaves the body they were where they fell, which the grafts' claim names,
/// and is among the [`Lost`] no more.
pub fn fell(world: &mut World, hits: &mut EventCursor<Damaged>) {
    let Some(queue) = world.get_resource::<EventQueue<Damaged>>() else {
        return;
    };
    let killed: Vec<Damaged> = hits.read(queue).filter(|hit| hit.killed).copied().collect();
    for hit in killed {
        let foe = world.get::<Tags>(hit.entity).is_some_and(|it| it.has(FOE));
        let who = world.get::<Townsperson>(hit.entity).filter(|_| foe);
        let Some(name) = who.map(Townsperson::name) else {
            continue;
        };
        let at = hit.position.or_else(|| centre_of(world, hit.entity));
        match world.prepare_prefab(dead::REMAINS, at.unwrap_or_default()) {
            Ok(remains) => {
                let mut commands = CommandBuffer::new();
                commands.spawn_prefab_from(hit.entity, remains);
                world.flush(commands);
            }
            Err(err) => log::warn!("{name} leaves no body: {err}"),
        }
        if let Some(stages) = world.get_resource_mut::<Stages>() {
            stages.lost.retain(|lost| lost.who.name() != name);
        }
    }
}

/// The site's probe, by its name in a script.
pub const PROBE: &str = "site";

/// Adds the [`PROBE`] probe.
pub fn add_probe(world: &mut World) {
    world.add_script_probe(
        PROBE,
        "The day's site: `{room, day, level, state: {threat, raiders, second}, foes, remains, salvage}`, the generated room's ID, the day, its foes' level and the region's state its seed carries (each null before a departure has made one), and the live foes, bodies and salvage its area holds.",
        probe,
    );
}

/// The [`PROBE`] probe's value: what [`YARD`]'s generation carries, and
/// a live count of each thing saved in its area, a kill's leavings too.
///
/// # Errors
///
/// None; a World with no site reads nulls and zeroes.
pub fn probe(world: &World, _: &Value) -> Result<Value, String> {
    let rooms = world.get_resource::<RoomRegistry>();
    let seed = rooms
        .and_then(|rooms| rooms.generation(YARD))
        .map(|generation| generation.seed);
    let state = seed.map(state_of).map(|state| {
        Value::from_iter([
            ("threat", Value::from(state.threat)),
            ("raiders", Value::from(state.raiders)),
            ("second", Value::from(state.second)),
        ])
    });
    let own = |entity: Entity| {
        let saved = world.get::<Saved>(entity);
        saved.is_some_and(|saved| saved.area() == Some(YARD))
    };
    let alive = |entity: Entity| !world.get::<Health>(entity).is_some_and(Health::is_dead);
    let tagged = |tag: &str| {
        let all = world.query::<(Entity, &Tags)>();
        all.filter(|(entity, tags)| tags.has(tag) && own(*entity) && alive(*entity))
            .count()
    };
    let pickups = world.query::<(Entity, &Pickup)>();
    let here = pickups.filter(|(entity, _)| own(*entity));
    let (grafts, salvage): (Vec<Entity>, Vec<Entity>) = here
        .map(|(entity, _)| entity)
        .partition(|&entity| world.has::<GroundItem>(entity));
    Ok([
        ("room", seed.map_or(Value::Null, |_| Value::from(YARD))),
        (
            "day",
            seed.map_or(Value::Null, |seed| Value::from(day_of(seed))),
        ),
        (
            "level",
            seed.map_or(Value::Null, |seed| {
                Value::from(state_of(seed).level(day_of(seed)))
            }),
        ),
        ("state", state.unwrap_or(Value::Null)),
        ("foes", Value::from(tagged("team.foe"))),
        ("remains", Value::from(tagged("remains"))),
        ("salvage", Value::from(salvage.len())),
        ("grafts", Value::from(grafts.len())),
    ]
    .into_iter()
    .collect())
}

/// Takes the first entry `is` holds for out of `list`.
fn take<T>(list: &mut Vec<T>, is: impl Fn(&T) -> bool) -> Option<T> {
    let at = list.iter().position(is)?;
    Some(list.remove(at))
}

/// The cells a body may stand on: from column [`OBJECTS_FROM`] on, off the
/// walls round the room, the [`LANE`] and the `blocks`, each by its corner.
fn standing([width, height]: [u32; 2], blocks: &[[u32; 2]]) -> Vec<[u32; 2]> {
    let walled = |x: u32, y: u32| {
        let holds = |&[bx, by]: &[u32; 2]| (bx..bx + 2).contains(&x) && (by..by + 2).contains(&y);
        blocks.iter().any(holds)
    };
    (OBJECTS_FROM..width.saturating_sub(1))
        .flat_map(|x| (1..height.saturating_sub(1)).map(move |y| [x, y]))
        .filter(|&[x, y]| !LANE.contains(&y) && !walled(x, y))
        .collect()
}

/// The cells still free, none beside what is laid.
struct Free(Vec<[u32; 2]>);

impl Free {
    /// `count` cells from column `from` on, one `pick` draws and the nearest
    /// to it, taken out with what is beside them.
    fn take(
        &mut self,
        count: usize,
        from: u32,
        pick: &mut impl FnMut(usize) -> usize,
    ) -> Option<Vec<[u32; 2]>> {
        let open = self.0.iter().copied().filter(|cell| cell[0] >= from);
        let mut open: Vec<[u32; 2]> = open.collect();
        if open.len() < count {
            return None;
        }
        let [x, y] = open[pick(open.len())];
        open.sort_by_key(|&[cx, cy]| cx.abs_diff(x).max(cy.abs_diff(y)));
        open.truncate(count);
        let clear = |[cx, cy]: [u32; 2]| {
            let off = |&[x, y]: &[u32; 2]| cx.abs_diff(x) > 1 || cy.abs_diff(y) > 1;
            open.iter().all(off)
        };
        self.0.retain(|&cell| clear(cell));
        Some(open)
    }
}

/// One group the generator lays: of what, how many, from which column on, and
/// the squad its foes are of.
struct Group {
    of: RoomObject,
    count: usize,
    from: u32,
    squad: Option<String>,
}

/// The site's generator, version 2: the template less its exemplars, three
/// to six blocks a cell or more apart and off the walls, then the state's
/// packs of demons, its band of raiders, its remains and one or two salvage
/// caches on free cells, no two groups beside each other.
pub struct Site;

impl RoomGenerator for Site {
    fn version(&self) -> u32 {
        2
    }

    fn generate(&self, generation: &mut Generate<'_>) -> Result<(), String> {
        let mut room = generation.template(SITE)?;
        let state = state_of(generation.seed());
        let level = state.level(day_of(generation.seed()));
        let [_, raiders, bodies] = state.counts();
        let [width, height] = room.size;
        let block = take(&mut room.shapes, |shape| shape.id == BLOCK)
            .ok_or_else(|| format!("template `{SITE}` holds no shape `{BLOCK}`"))?;
        let mut exemplar = |kind: &str| {
            take(&mut room.objects, |object| object.id == kind)
                .ok_or_else(|| format!("template `{SITE}` holds no object `{kind}`"))
        };
        let [raider, remains, cache] = [exemplar(RAIDER)?, exemplar(REMAINS)?, exemplar(CACHE)?];
        let demons = std::mem::take(&mut room.objects);
        if demons.is_empty() {
            return Err(format!("template `{SITE}` holds no demon"));
        }
        let rng = generation.rng();
        let mut pick = |from: usize| rng.next_u32() as usize % from.max(1);

        // A block's corner: a cell off each wall, and off the lane.
        let mut corners: Vec<[u32; 2]> = (BLOCKS_FROM..width.saturating_sub(3))
            .flat_map(|x| (2..height.saturating_sub(3)).map(move |y| [x, y]))
            .filter(|&[_, y]| !LANE.iter().any(|&row| row == y || row == y + 1))
            .collect();
        let mut blocks: Vec<[u32; 2]> = Vec::new();
        for n in 0..3 + pick(4) {
            if corners.is_empty() {
                break;
            }
            let [x, y] = corners.remove(pick(corners.len()));
            corners.retain(|&[cx, cy]| cx.abs_diff(x) > 2 || cy.abs_diff(y) > 2);
            let mut shape = block.clone();
            shape.id = format!("{BLOCK}_{n}");
            shape.rect = Some([x, y, 2, 2]);
            room.shapes.push(shape);
            blocks.push([x, y]);
        }

        let mut free = Free(standing(room.size, &blocks));
        let mut groups = Vec::new();
        for (n, count) in state.packs().into_iter().enumerate() {
            groups.push(Group {
                of: demons[pick(demons.len())].clone(),
                count,
                from: OBJECTS_FROM,
                squad: Some(format!("pack_{n}")),
            });
        }
        let one = |of: &RoomObject| Group {
            of: of.clone(),
            count: 1,
            from: OBJECTS_FROM,
            squad: None,
        };
        groups.push(Group {
            of: raider,
            count: raiders,
            from: RAIDERS_FROM,
            squad: Some("band".to_owned()),
        });
        groups.extend((0..bodies).map(|_| one(&remains)));
        groups.extend((0..1 + pick(2)).map(|_| one(&cache)));

        let mut laid: BTreeMap<String, usize> = BTreeMap::new();
        for group in groups.into_iter().filter(|group| group.count > 0) {
            let kind = group.of.id.clone();
            let cells = free
                .take(group.count, group.from, &mut pick)
                .ok_or_else(|| format!("no free cells for {} `{kind}`", group.count))?;
            for (first, [x, y]) in cells.into_iter().enumerate() {
                let n = laid.entry(kind.clone()).or_default();
                let mut object = group.of.clone();
                if *n > 0 {
                    object.id = format!("{kind}_{n}");
                }
                *n += 1;
                object.at = [x as f32 + 0.5, y as f32 + 0.5];
                if let Some(squad) = &group.squad {
                    let mut set = |path: &str, to: Value| object.set.insert(path.to_owned(), to);
                    set("level.level", Value::from(level));
                    set("squad.id", Value::from(squad.as_str()));
                    if kind == RAIDER {
                        let each = NERVE / group.count as f64;
                        set("squad.morale.loss", Value::from(each));
                    }
                    let rank = (first == 0).then(|| rank(pick(12), state.threat)).flatten();
                    if let Some(rank) = rank {
                        let seed = format!("{:#x}", pick(usize::MAX));
                        set("monster_rarity.rarity", Value::from(rank));
                        set("monster_rarity.seed", Value::from(seed));
                    }
                }
                room.objects.push(object);
            }
        }
        generation.add(LOCAL, room, SITES_AT)
    }
}
