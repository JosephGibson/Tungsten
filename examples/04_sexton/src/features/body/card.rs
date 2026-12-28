//! What the body's page says: the slips of its [`List`], each in two lines
//! ([`slip`]), the [`card`] of one, and the [`caption`] under him. A part is
//! flesh, hurt or not, a graft in its [`State`], or gone; what is wrong says
//! so in its place, and by when, and each says on its slip what it gives. A
//! graft on the bench says what it would change, nothing in a graft's place
//! what that would cost, a body at the slab what it would give.

use tungsten::core::save::Value;
use tungsten::core::{DataRegistry, Entity, World};
use tungsten::kit::build::explain_stat;
use tungsten::kit::sim::SimClock;
use tungsten::kit::{
    Effects, Inventory, Item, ItemBase, Line as Term, Modifier, Stats, Tags, built, opinion,
};

use crate::features::annals::word;
use crate::features::graft::slab::{self, Why};
use crate::features::graft::{
    self, DAY, DONOR, Deed as Job, Donor, Operation, POST, SINCE, SLOTS, State, TRAITS,
};
use crate::features::notebook::dated;
use crate::features::parish::{self, capital};
use crate::features::{harm, people, sexton};

/// What the list at the left holds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum List {
    /// His six parts.
    #[default]
    Parts,
    /// The bench's grafts that fit a slot.
    Bench(&'static str),
    /// The bodies that wait at the slab.
    Dead,
}

/// What a slip stands for: a part of his, a graft on the bench by its uid,
/// nothing in the place of the one he wears, or a body by its save ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum On {
    Part(&'static str),
    Graft(u32, &'static str),
    Nothing(&'static str),
    Body(u64),
}

impl On {
    /// Its row's key.
    #[must_use]
    pub fn key(self) -> String {
        match self {
            Self::Part(slot) => slot.to_owned(),
            Self::Graft(uid, _) => format!("graft_{uid}"),
            Self::Nothing(_) => "nothing".to_owned(),
            Self::Body(id) => format!("body_{id}"),
        }
    }
}

/// What `list` holds now.
#[must_use]
pub fn items(world: &World, list: List) -> Vec<On> {
    match list {
        List::Parts => SLOTS.iter().map(|(slot, _)| On::Part(slot)).collect(),
        List::Bench(slot) => {
            let worn = matches!(part(world, slot), Part::Graft(..));
            let grafts = bench(world, slot).into_iter();
            let grafts = grafts.map(|uid| On::Graft(uid, slot));
            grafts.chain(worn.then_some(On::Nothing(slot))).collect()
        }
        List::Dead => slab::waiting(world)
            .into_iter()
            .map(|(id, _)| On::Body(id))
            .collect(),
    }
}

/// The slot `on` is, or would be, at: a body's graft at the first of its
/// part's that is still flesh.
#[must_use]
pub fn slot_of(world: &World, on: On) -> Option<&'static str> {
    match on {
        On::Part(slot) | On::Graft(_, slot) | On::Nothing(slot) => Some(slot),
        On::Body(id) => {
            let kind = kind(world, gives(world, id)?)?;
            let mut fits = SLOTS
                .iter()
                .map(|&(slot, _)| slot)
                .filter(|slot| part_of(slot) == kind);
            let flesh = fits
                .clone()
                .find(|slot| matches!(part(world, slot), Part::Flesh(_)));
            flesh.or_else(|| fits.next())
        }
    }
}

/// The part a slot is one of, as its kind names it.
fn part_of(slot: &str) -> &str {
    slot.split('_').next().unwrap_or(slot)
}

/// The part `item` is made for.
fn kind<'a>(world: &'a World, item: &Item) -> Option<&'a str> {
    let base = world
        .get_resource::<DataRegistry>()?
        .get::<ItemBase>(item.base())?;
    base.slot()?.strip_prefix("graft_")
}

/// The graft on the bench of `uid`.
fn lies(world: &World, uid: u32) -> Option<&Item> {
    let bag = world.get::<Inventory>(sexton::entity(world)?)?;
    bag.cells().flatten().find(|item| item.uid() == uid)
}

/// The body at the slab of save ID `id`, and the graft it would give.
fn body(world: &World, id: u64) -> Option<Entity> {
    slab::waiting(world)
        .into_iter()
        .find(|&(of, _)| of == id)
        .map(|(_, body)| body)
}
fn gives(world: &World, id: u64) -> Option<&Item> {
    world.get::<Inventory>(body(world, id)?)?.cell(0)
}

/// A slip: its name and its state, what it wears and the most of what that
/// gives him now, or costs him.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Slip {
    pub part: String,
    pub state: String,
    pub bad: bool,
    pub wears: String,
    pub bonus: String,
}

/// A gauge of the card: how full, a word on it and its number.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Gauge {
    pub key: &'static str,
    pub name: String,
    pub share: f32,
    pub why: String,
    pub much: String,
    pub bad: bool,
}

/// A row of the card: a heading, or what, why and how much.
#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Band(String),
    Line {
        what: String,
        why: String,
        much: String,
        bad: bool,
    },
}

/// What the card's buttons do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Mend,
    /// The two that open the bench.
    Swap,
    Replace,
    /// What was broken off at this slot, taken up again.
    GoOn,
    PutOn,
    TakeOff,
    BreakUp,
    Render,
    Feed,
}

impl Act {
    /// Its word's name after `deed.`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Mend => "mend",
            Self::Swap => "swap",
            Self::Replace => "replace",
            Self::GoOn => "go_on",
            Self::PutOn => "put_on",
            Self::TakeOff => "take_off",
            Self::BreakUp => "break_up",
            Self::Render => "render",
            Self::Feed => "feed",
        }
    }
}

/// A button of the card: its price, or why it cannot be done now.
#[derive(Debug, Clone, PartialEq)]
pub struct Deed {
    pub act: Act,
    pub name: String,
    pub price: Result<String, String>,
}

/// What the glass holds of one part.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Card {
    pub title: String,
    pub whose: String,
    pub from: String,
    /// The print's sprite.
    pub print: String,
    pub gauges: Vec<Gauge>,
    pub rows: Vec<Row>,
    pub deeds: Vec<Deed>,
}

/// What stands at a slot.
enum Part<'a> {
    /// His own flesh, and when the wound in it closes.
    Flesh(Option<u64>),
    Graft(&'a Item, State),
    /// What a graft taken off left there.
    Gone(&'a Item),
}

fn part<'a>(world: &'a World, slot: &str) -> Part<'a> {
    let Some(sexton) = sexton::entity(world) else {
        return Part::Flesh(None);
    };
    if let Some(gone) = graft::gone(world, sexton, slot) {
        return Part::Gone(gone);
    }
    let item = graft::worn(world, sexton, slot);
    if let Some((item, state)) = item.zip(graft::state(world, sexton, slot)) {
        return Part::Graft(item, state);
    }
    let site = SLOTS
        .iter()
        .find(|(name, _)| *name == slot)
        .map(|&(_, site)| site);
    let open = harm::wounds(world, sexton).into_iter();
    let here = open.filter(|(at, _)| Some(at.as_str()) == site);
    Part::Flesh(here.map(|(_, closes)| closes).max())
}

/// Whether `on` is a part that is hurt or gives less than it should.
#[must_use]
pub fn wrong(world: &World, on: On) -> bool {
    let On::Part(slot) = on else {
        return false;
    };
    match part(world, slot) {
        Part::Flesh(wound) => wound.is_some(),
        Part::Graft(_, state) => state != State::Sound,
        Part::Gone(_) => true,
    }
}

/// Whether what was broken off at the slab is to go on at `on`.
#[must_use]
pub fn pending(world: &World, on: On) -> bool {
    match (slab::open(world).map(|open| &open.deed), on) {
        (Some(Job::Render { body }), On::Body(id)) => *body == id,
        (
            Some(Job::Wear { slot: at, .. } | Job::TakeOff { slot: at } | Job::Mend { slot: at }),
            On::Part(slot),
        ) => at == slot,
        _ => false,
    }
}

fn now(world: &World) -> u64 {
    world.get_resource::<SimClock>().map_or(0, SimClock::now)
}

/// When `at` comes, as near as helps: its hour today, else tomorrow or its
/// day.
fn when(world: &World, at: u64) -> String {
    let ((today, ..), (day, hour, minute)) = (dated(world, now(world)), dated(world, at));
    match day.saturating_sub(today) {
        0 => format!("{hour:02}:{minute:02}"),
        1 => word(world, "tomorrow"),
        _ => format!("{} {day}", word(world, "notebook.day")),
    }
}

/// `share` in whole percents, one at least while there is any.
fn percent(share: f64) -> String {
    let least = f64::from(u8::from(share > 0.0));
    format!("{:.0} %", (share * 100.0).round().max(least))
}

/// The item's name without its article, as a slip has room for.
fn bare(name: &str) -> String {
    let articles = ["A ", "An ", "The "];
    let own = articles
        .iter()
        .find_map(|article| name.strip_prefix(article));
    capital(own.unwrap_or(name))
}

/// The word for `state` when it is not sound.
fn state_word(world: &World, state: State) -> String {
    word(
        world,
        match state {
            State::Sound | State::Failing => "body.failing",
            State::Hot => "hot",
            State::Dark => "body.dark",
            State::Seized => "body.seized",
        },
    )
}

/// The most of what `item` does as `state` has it, as a slip has room for:
/// its first line, a relic's own first, with all else it does to that stat.
/// Nothing while it does nothing.
fn bonus(world: &World, item: &Item, state: State) -> String {
    if matches!(state, State::Hot | State::Dark | State::Seized) {
        return String::new();
    }
    let does = does(world, item, state);
    let sums = summed(world, &does.lines);
    let first = sums
        .iter()
        .find(|sum| Some(&sum.stat) == does.first.as_ref());
    let says = first.and_then(|sum| {
        let short = word(world, &format!("bonus.{}", sum.stat));
        Some(format!("{} {short}", sum.much()?))
    });
    says.unwrap_or_default()
}

/// What the slip of `on` says.
#[must_use]
pub fn slip(world: &World, on: On) -> Slip {
    let slot = match on {
        On::Part(slot) => slot,
        On::Graft(uid, _) => {
            let state = |item: &Item| graft::by_use(world, item, now(world));
            return lies(world, uid).map_or_else(Slip::default, |item| Slip {
                part: capital(&whose(world, item).0),
                state: percent(graft::left(world, item, now(world))),
                wears: bare(&item_name(world, item)),
                bonus: bonus(world, item, state(item)),
                bad: false,
            });
        }
        On::Nothing(slot) => {
            let gone = graft::left_at(slot);
            return Slip {
                part: word(world, "body.nothing"),
                wears: bare(&item_name(world, &gone)),
                bonus: bonus(world, &gone, State::Sound),
                ..Slip::default()
            };
        }
        On::Body(id) => {
            let (name, post) = dead(world, id);
            let item = gives(world, id);
            let wears = item.map(|item| bare(&item_name(world, item)));
            let bonus = item.map(|item| bonus(world, item, State::Sound));
            return Slip {
                part: capital(&name),
                state: post,
                wears: wears.unwrap_or_default(),
                bonus: bonus.unwrap_or_default(),
                bad: false,
            };
        }
    };
    let name = capital(&word(world, &format!("part.{slot}")));
    let slip = match part(world, slot) {
        Part::Flesh(wound) => Slip {
            part: name,
            state: word(world, if wound.is_some() { "cut" } else { "body.whole" }),
            bad: wound.is_some(),
            wears: word(world, "body.flesh"),
            bonus: String::new(),
        },
        Part::Gone(gone) => Slip {
            part: name,
            state: word(world, "gone"),
            bad: true,
            wears: bare(&item_name(world, gone)),
            bonus: bonus(world, gone, State::Sound),
        },
        Part::Graft(item, state) => Slip {
            part: name,
            state: match state {
                State::Sound => percent(graft::left(world, item, now(world))),
                _ => state_word(world, state),
            },
            bad: state != State::Sound,
            wears: bare(&item_name(world, item)),
            bonus: bonus(world, item, state),
        },
    };
    match cut_open(world, slot) {
        true => Slip {
            state: word(world, "refused.open"),
            bad: true,
            ..slip
        },
        false => slip,
    }
}

/// Whether `slot` lies open for a graft that is not on it yet, or not off.
fn cut_open(world: &World, slot: &str) -> bool {
    slab::open(world).and_then(Operation::slot) == Some(slot)
}

/// What he cannot do while `slot` lies open: each skill its part does.
fn without(world: &World, slot: &str) -> String {
    let rules = parish::data(world).map(|parish| &parish.grafts.heat);
    let does = rules.into_iter().flatten();
    let does = does.filter(|(_, rule)| rule.slots.iter().any(|at| at == slot));
    let no: Vec<String> = does
        .map(|(skill, _)| word(world, &format!("no.{skill}")))
        .collect();
    no.join(", ")
}

/// The line of a part that lies open: until when, and what he is without.
fn opened(world: &World, slot: &str) -> Option<Row> {
    cut_open(world, slot).then(|| Row::Line {
        what: word(world, "refused.open"),
        why: word(world, "body.until"),
        much: without(world, slot),
        bad: true,
    })
}

fn item_name(world: &World, item: &Item) -> String {
    built(world, item).map_or_else(String::new, |built| built.name().to_owned())
}

/// Who the body of save ID `id` was: their name, or a stranger, and post.
fn dead(world: &World, id: u64) -> (String, String) {
    let donor = body(world, id).and_then(|body| world.get::<Donor>(body));
    let name = donor.and_then(|donor| donor.name.clone());
    let post = donor.and_then(|donor| donor.post.clone());
    (
        name.unwrap_or_else(|| word(world, "body.stranger")),
        post.unwrap_or_default(),
    )
}

/// Whose `item` was, with their post, and when it was rendered.
fn whose(world: &World, item: &Item) -> (String, String, String) {
    let says = |name: &str| item.data(name).and_then(Value::as_str);
    let day = item.data(DAY).and_then(Value::as_i64);
    // One rendered from someone without a name was a stranger's.
    let none = match day {
        _ if item.unique().is_some() => "body.relic",
        Some(_) => "body.stranger",
        None => "body.salvaged",
    };
    let name = says(DONOR).map_or_else(|| word(world, none), str::to_owned);
    let with = says(POST).map_or_else(|| name.clone(), |post| format!("{name}, {post}"));
    let from = day.map_or_else(String::new, |day| {
        format!("{} {day}", word(world, "body.rendered"))
    });
    (name, with, from)
}

/// The card of what `on` stands for, and what the engine burns while he lies
/// there for it: last, but where its tallow runs out ahead of all but what the
/// part is, since a long card's end is out of sight.
#[must_use]
pub fn card(world: &World, on: On) -> Card {
    let mut card = match on {
        On::Part(slot) => match part(world, slot) {
            Part::Flesh(wound) => flesh(world, slot, wound),
            Part::Graft(item, state) => worn(world, slot, item, state),
            Part::Gone(item) => gone(world, slot, item),
        },
        On::Nothing(slot) => nothing(world, slot),
        On::Graft(uid, slot) => {
            lies(world, uid).map_or_else(Card::default, |item| benched(world, slot, item))
        }
        On::Body(id) => rendered(world, id),
    };
    let burns = meanwhile(world, on);
    let short = burns
        .iter()
        .any(|row| matches!(row, Row::Line { bad: true, .. }));
    let is = Row::Band(word(world, "body.is"));
    let bands = card.rows.iter().enumerate().skip(1);
    let mut bands = bands.filter(|(_, row)| matches!(row, Row::Band(_)));
    let at = match card.rows.first() {
        _ if !short => card.rows.len(),
        Some(first) if *first == is => bands.next().map_or(card.rows.len(), |(at, _)| at),
        _ => 0,
    };
    card.rows.splice(at..at, burns);
    card
}

/// The deed of `on`'s card that he lies down for: the one broken off there, or
/// its own.
fn lies_for(world: &World, on: On) -> Job {
    let slot = |slot: &str| slot.to_owned();
    match on {
        On::Part(at) => {
            let open = slab::open(world).filter(|open| open.slot() == Some(at));
            open.map_or_else(|| Job::Mend { slot: slot(at) }, |open| open.deed.clone())
        }
        On::Nothing(at) => Job::TakeOff { slot: slot(at) },
        On::Graft(graft, at) => Job::Wear {
            slot: slot(at),
            graft,
        },
        On::Body(body) => Job::Render { body },
    }
}

/// What the engine burns while he lies on the slab for `on`, where he can now,
/// and whether what it holds lasts until he rises: the slab says so, and he
/// chooses.
fn meanwhile(world: &World, on: On) -> Vec<Row> {
    let job = lies_for(world, on);
    let can = slab::may(world, &job).is_ok();
    let Some(burn) = slab::burn(world, &job).filter(|_| can) else {
        return Vec::new();
    };
    let tenths = |tallow: f64| ((tallow * 10.0).round() / 10.0).to_string();
    let lasts = match burn.out {
        None => word(world, "body.enough"),
        Some(_) if burn.holds <= 0.0 => word(world, "body.silent"),
        Some(at) => {
            let [out, unfed] = ["body.out", "body.unfed"].map(|key| word(world, key));
            format!("{out} {} {unfed}", when(world, at))
        }
    };
    let line = |what: &str, why: String, much: f64, bad: bool| Row::Line {
        what: word(world, what),
        why,
        much: tenths(much),
        bad,
    };
    let of = word(world, "body.of_tallow");
    vec![
        Row::Band(word(world, "body.meanwhile")),
        line("body.burns", of, burn.burns, false),
        line("body.holds", lasts, burn.holds, burn.out.is_some()),
    ]
}

/// What each faction of the town would think of `turned` parts more of him
/// machine, with who is in it.
fn town(world: &World, turned: i64) -> Vec<Row> {
    let rows = people::factions(world).into_iter().map(|(faction, _)| {
        let name = format!("faction.{}", faction.name);
        Row::Line {
            what: word(world, &name),
            why: word(world, &format!("{name}.who")),
            much: count(faction.machine * turned),
            bad: false,
        }
    });
    let band = Row::Band(word(world, "body.town"));
    [band].into_iter().chain(rows).collect()
}

/// `number` with its sign, none on nothing.
fn count(number: i64) -> String {
    match number {
        0 => "0".to_owned(),
        _ => format!("{number:+}"),
    }
}

/// The card of a part that is gone: what is there, and what that costs him.
fn gone(world: &World, slot: &str, item: &Item) -> Card {
    let open = opened(world, slot).unwrap_or_else(|| lacks(world, slot));
    let mut rows = vec![Row::Band(word(world, "body.is")), open];
    let does = does(world, item, State::Sound);
    rows.push(Row::Band(word(world, "body.takes")));
    rows.extend(does.lines.iter().filter_map(|line| line.row(world, true)));
    let part = word(world, &format!("part.{slot}"));
    Card {
        title: item_name(world, item),
        whose: format!("{} {part}", word(world, "body.instead")),
        print: format!("ui_print_{slot}_worn"),
        rows,
        deeds: goes_on(world, slot)
            .into_iter()
            .chain([second(world, slot, Act::Replace)])
            .collect(),
        ..Card::default()
    }
}

/// The line of a part that is gone: what he is without until it is replaced.
fn lacks(world: &World, slot: &str) -> Row {
    let part = word(world, &format!("part.{slot}"));
    Row::Line {
        what: format!("{part} {}", word(world, "gone")),
        why: word(world, "body.replaced"),
        much: without(world, slot),
        bad: true,
    }
}

/// The card of nothing in the place of the graft at `slot`: what is left of
/// the part, what he loses with it, and what the town makes of it.
fn nothing(world: &World, slot: &'static str) -> Card {
    let item = graft::left_at(slot);
    let worn = match part(world, slot) {
        Part::Graft(worn, state) => Some((worn, state)),
        _ => None,
    };
    let part = word(world, &format!("part.{slot}"));
    let is = [Row::Band(word(world, "body.is")), lacks(world, slot)];
    let off = Job::TakeOff {
        slot: slot.to_owned(),
    };
    Card {
        title: item_name(world, &item),
        whose: format!("{} {part}", word(world, "body.instead")),
        print: format!("ui_print_{slot}_worn"),
        rows: [is.into(), against(world, &item, worn), town(world, -1)].concat(),
        deeds: vec![priced(world, Act::TakeOff, &off)],
        ..Card::default()
    }
}

/// The card of a graft on the bench, against what stands at `slot`.
fn benched(world: &World, slot: &'static str, item: &Item) -> Card {
    let (has, town) = match part(world, slot) {
        Part::Graft(worn, state) => (Some((worn, state)), Vec::new()),
        Part::Gone(gone) => (Some((gone, State::Sound)), town(world, 1)),
        Part::Flesh(_) => (None, town(world, 1)),
    };
    let (_, whose, from) = whose(world, item);
    let left = graft::left(world, item, now(world));
    let state = graft::by_use(world, item, now(world));
    let wear = Job::Wear {
        slot: slot.to_owned(),
        graft: item.uid(),
    };
    let held = slab::held(world, item.uid());
    let mut on = priced(world, Act::PutOn, &wear);
    // Its price is its days, and what he is without until it holds.
    let no = without(world, slot);
    if let Ok(price) = &mut on.price
        && !held
        && !no.is_empty()
    {
        *price = format!("{price}, {no}");
    }
    let scrap = parish::data(world).map_or(0.0, |parish| parish.grafts.scrap);
    let scrap = format!("+{scrap} {}", word(world, "deed.supply"));
    Card {
        title: item_name(world, item),
        whose,
        from,
        print: format!("ui_print_{slot}"),
        gauges: vec![Gauge {
            key: "use",
            name: word(world, "body.use"),
            share: left as f32,
            why: match state {
                State::Sound => String::new(),
                _ => state_word(world, state),
            },
            much: percent(left),
            bad: state != State::Sound,
        }],
        rows: [against(world, item, has), town].concat(),
        deeds: vec![
            on,
            deed(
                world,
                Act::BreakUp,
                match () {
                    () if !slab::at(world) => Err(why_not(world, &Why::Away)),
                    () if held => Err(why_not(world, &Why::Open)),
                    () => Ok(scrap),
                },
            ),
        ],
    }
}

/// The card of the body of save ID `id`: what its graft would give.
fn rendered(world: &World, id: u64) -> Card {
    let Some(item) = gives(world, id) else {
        return Card::default();
    };
    let slot = slot_of(world, On::Body(id)).unwrap_or(SLOTS[0].0);
    let (name, post) = dead(world, id);
    let tallow = parish::data(world).map_or(0.0, |parish| parish.render.tallow);
    let fed = format!("+{tallow} {}", word(world, "deed.tallow"));
    let away = Err(why_not(world, &Why::Away));
    Card {
        title: item_name(world, item),
        whose: if post.is_empty() {
            name
        } else {
            format!("{name}, {post}")
        },
        from: String::new(),
        print: format!("ui_print_{slot}"),
        gauges: Vec::new(),
        rows: against(world, item, None),
        deeds: vec![
            priced(world, Act::Render, &Job::Render { body: id }),
            deed(
                world,
                Act::Feed,
                if slab::at(world) { Ok(fed) } else { away },
            ),
        ],
    }
}

/// What `item` would give and take as its use stands, once there is power for
/// it. A stat that what is at the slot, `has`, does something to as well
/// stands once, all of it together, with what that does there `now`, or did
/// while it had power and was not too hot. Then what a graft there gives and
/// this does not, or what ends with a part gone. A seized one gives nothing:
/// its lines say so, and it stands against nothing.
fn against(world: &World, item: &Item, has: Option<(&Item, State)>) -> Vec<Row> {
    let mut new = does(world, item, graft::by_use(world, item, now(world)));
    let dark = sexton::entity(world).is_some_and(|sexton| graft::dark(world, sexton));
    new.idle = dark && !graft::leaves(item);
    let Some((worn, state)) = has.filter(|(_, state)| *state != State::Seized) else {
        return new.rows(world);
    };
    let (old, gone) = (does(world, worn, state), graft::leaves(worn));
    let mut has = summed(world, &old.lines);
    if new.state != State::Seized {
        let stopped = matches!(state, State::Hot | State::Dark);
        let time = word(world, ["body.now", "body.was"][usize::from(stopped)]);
        let then = |much: String| format!("{time} {much}");
        let sums = summed(world, &new.lines);
        let both = sums.iter().filter_map(|sum| {
            let had = has.iter().find(|line| line.stat == sum.stat)?.much()?;
            Some(Told {
                why: then(had),
                ..sum.clone()
            })
        });
        let both: Vec<Told> = both.collect();
        let mut own = new.lines;
        own.retain(|line| !both.iter().any(|sum| sum.stat == line.stat));
        new.lines = [both, own].concat();
        if !gone {
            new.why = then(supply(old.draw));
        }
        let alone = |stat: &str| {
            let sum = sums.iter().find(|sum| sum.stat == stat);
            sum.is_none_or(|sum| sum.much().is_none())
        };
        has.retain(|line| alone(&line.stat));
    }
    let bad = state != State::Sound;
    let ends = has.iter().filter(|line| line.gives() != gone);
    let ends: Vec<Row> = ends.filter_map(|line| line.row(world, bad)).collect();
    let mut rows = new.rows(world);
    if !ends.is_empty() {
        let band = ["body.loses", "body.ends"][usize::from(gone)];
        rows.push(Row::Band(word(world, band)));
        rows.extend(ends);
    }
    rows
}

fn flesh(world: &World, slot: &str, wound: Option<u64>) -> Card {
    let part = word(world, &format!("part.{slot}"));
    let line = |what: String, why: String, much: String, bad: bool| Row::Line {
        what,
        why,
        much,
        bad,
    };
    let mut rows = vec![Row::Band(word(world, "body.is"))];
    let open = opened(world, slot);
    let cut = open.is_some();
    rows.extend(open);
    match wound {
        None if cut => {}
        None => rows.push(line(
            word(world, "body.born"),
            String::new(),
            word(world, "body.whole"),
            false,
        )),
        Some(closes) => {
            let by = format!("{} {}", word(world, "body.by"), when(world, closes));
            rows.push(line(word(world, "body.closing"), by, String::new(), true));
            let costs = costs(world, slot);
            if !costs.is_empty() {
                rows.push(Row::Band(word(world, "body.takes")));
            }
            let open = word(world, "body.open");
            rows.extend(
                costs
                    .into_iter()
                    .map(|(what, much)| line(what, open.clone(), much, true)),
            );
        }
    }
    let worn = ["", "_worn"][usize::from(wound.is_some())];
    Card {
        title: word(world, "body.flesh"),
        whose: format!("{} {part}", word(world, "body.own")),
        from: String::new(),
        print: format!("ui_print_{slot}{worn}"),
        gauges: Vec::new(),
        rows,
        deeds: goes_on(world, slot)
            .into_iter()
            .chain([second(world, slot, Act::Replace)])
            .collect(),
    }
}

/// What the wound at `slot` costs him: the stats his limbs' capacities feed,
/// each by this limb's share of what is lost.
fn costs(world: &World, slot: &str) -> Vec<(String, String)> {
    let pair = slot.split('_').next().unwrap_or(slot);
    let stat = match pair {
        "leg" => "move_speed",
        "arm" => "max_stamina",
        _ => return Vec::new(),
    };
    let Some(sexton) = sexton::entity(world) else {
        return Vec::new();
    };
    let hurt = SLOTS.iter().filter(|(name, _)| name.starts_with(pair));
    let hurt = hurt.filter(|(name, _)| matches!(part(world, name), Part::Flesh(Some(_))));
    let hurt = hurt.count().max(1) as f32;
    let read = explain_stat(world, sexton, stat, None, None);
    let lines = read.map_or_else(Vec::new, |read| read.stat.lines);
    let lost: f32 = lines
        .iter()
        .filter(|line| !line.source.starts_with("item"))
        .filter_map(|line| match line.modifier {
            Modifier::Pct(by) if by < 0.0 => Some(by),
            _ => None,
        })
        .sum();
    let much = signed(f64::from(lost / hurt) * 100.0).map(|much| format!("{much} %"));
    much.map(|much| (word(world, &format!("stat.{stat}")), much))
        .into_iter()
        .collect()
}

fn worn(world: &World, slot: &str, item: &Item, state: State) -> Card {
    let (_, whose, from) = whose(world, item);
    let sound = state == State::Sound;
    let open = opened(world, slot).map(|open| [Row::Band(word(world, "body.is")), open]);
    let rows = [
        open.map_or_else(Vec::new, Vec::from),
        does(world, item, state).rows(world),
    ];
    Card {
        title: item_name(world, item),
        whose,
        from,
        print: format!(
            "ui_print_{slot}{}",
            ["_worn", ""][usize::from(sound || state == State::Dark)]
        ),
        gauges: gauges(world, slot, item, state),
        rows: rows.concat(),
        deeds: vec![
            goes_on(world, slot).unwrap_or_else(|| mend(world, slot)),
            second(world, slot, Act::Swap),
        ],
    }
}

/// How long `left` of a graft's use lasts while it runs, from two days on in
/// whole days.
fn lasts(world: &World, left: f64) -> String {
    let all = parish::data(world).map_or(0.0, |parish| parish.grafts.hours * left);
    let unit = if all >= 48.0 { 24.0 } else { 1.0 };
    let whole = (all / unit).floor().max(1.0) * unit;
    format!("{} {}", word(world, "body.lasts"), hours(world, whole))
}

/// How much of its use a graft has left with when it seizes, or for how long
/// that is where the dark comes first, and how hot it is and when it locks.
fn gauges(world: &World, slot: &str, item: &Item, state: State) -> Vec<Gauge> {
    let left = graft::left(world, item, now(world));
    let runs = item.data(SINCE).filter(|_| left > 0.0).map(|_| {
        let at = sexton::entity(world).and_then(|sexton| graft::seizes(world, sexton, item));
        at.map_or_else(
            || lasts(world, left),
            |at| format!("{} {}", word(world, "body.seizes"), when(world, at)),
        )
    });
    let heat = sexton::entity(world)
        .and_then(|sexton| {
            world
                .get::<Effects>(sexton)?
                .intensity(&format!("heat_{slot}"))
        })
        .unwrap_or(0.0);
    let (hot, fails) = (
        state == State::Hot,
        matches!(state, State::Failing | State::Seized),
    );
    let stopped = ["body.stopped", "body.seized"][usize::from(state == State::Seized)];
    vec![
        Gauge {
            key: "use",
            name: word(world, "body.use"),
            share: left as f32,
            why: runs.unwrap_or_else(|| word(world, stopped)),
            much: percent(left),
            bad: fails,
        },
        Gauge {
            key: "heat",
            name: word(world, "body.heat"),
            share: heat,
            why: word(world, ["body.locks", "body.locked"][usize::from(hot)]),
            much: percent(f64::from(heat)),
            bad: hot,
        },
    ]
}

/// `value` with its sign, whole where it is a whole at all; `None` for what
/// would read as nothing.
fn signed(value: f64) -> Option<String> {
    let tenth = (value * 10.0).round() / 10.0;
    if tenth == 0.0 {
        return None;
    }
    let whole = value.round();
    Some(
        if whole != 0.0 && (value.abs() >= 3.0 || (tenth - whole).abs() < 0.05) {
            format!("{whole:+.0}")
        } else {
            format!("{tenth:+.1}")
        },
    )
}

/// A line of a graft's: its stat as the word for it ends, what is behind it
/// or wrong with it, and how much, signed as it reads.
#[derive(Debug, Clone)]
struct Told {
    stat: String,
    why: String,
    by: f64,
    points: bool,
    worse: bool,
}

impl Told {
    /// Whether it is to his good.
    fn gives(&self) -> bool {
        (self.by > 0.0) != self.worse
    }

    /// How much; `None` for what would read as nothing.
    fn much(&self) -> Option<String> {
        let unit = if self.points { "" } else { " %" };
        signed(self.by).map(|much| much + unit)
    }

    fn row(&self, world: &World, bad: bool) -> Option<Row> {
        Some(Row::Line {
            what: word(world, &format!("stat.{}", self.stat)),
            why: self.why.clone(),
            much: self.much()?,
            bad,
        })
    }
}

/// `lines` with those on one stat as one line of them all.
fn summed(world: &World, lines: &[Told]) -> Vec<Told> {
    let mut sums: Vec<Told> = Vec::new();
    for line in lines {
        match sums.iter_mut().find(|sum| sum.stat == line.stat) {
            Some(sum) => {
                sum.by += line.by;
                if sum.why != line.why {
                    sum.why = word(world, "body.in_all");
                }
            }
            None => sums.push(line.clone()),
        }
    }
    sums
}

/// What a graft does in a state: its lines, and the supply it burns an hour
/// with what is said of that.
struct Does {
    state: State,
    /// Whether there is no power for it.
    idle: bool,
    lines: Vec<Told>,
    /// The stat of the line a slip tells: its first, or its first as a relic.
    first: Option<String>,
    draw: f64,
    why: String,
}

impl Does {
    /// Its lines under their headings, and its supply. Those of one that gives
    /// nothing now, or has no power, are what it would give.
    fn rows(&self, world: &World) -> Vec<Row> {
        let bad = self.state != State::Sound;
        let bands = match self.state {
            State::Sound | State::Failing if !self.idle => ["body.gives", "body.takes"],
            _ => ["body.would_give", "body.would_take"],
        };
        let mut rows = Vec::new();
        for (band, gives) in bands.into_iter().zip([true, false]) {
            let lines = self.lines.iter().filter(|line| line.gives() == gives);
            let lines: Vec<Row> = lines.filter_map(|line| line.row(world, bad)).collect();
            if !lines.is_empty() {
                rows.push(Row::Band(word(world, band)));
                rows.extend(lines);
            }
        }
        rows.push(Row::Line {
            what: word(world, "body.draw"),
            why: self.why.clone(),
            much: supply(self.draw),
            bad,
        });
        rows
    }
}

/// What `item` does in `state`, a line each with the trait behind it, or with
/// what is wrong.
fn does(world: &World, item: &Item, state: State) -> Does {
    let rule = parish::data(world).map(|parish| &parish.grafts);
    let half = rule.map_or(1.0, |rule| rule.half);
    // One that gives nothing now has what it would: half too, once it fails.
    let fails = graft::by_use(world, item, now(world)) == State::Failing;
    let share = if fails { half } else { 1.0 };
    let made = built(world, &item.clone().with_condition(share));
    // Its base's own lines stand first, as many as one with no affixes has.
    let own = built(world, &Item::new(item.base())).map_or(0, |own| own.lines().len());
    let wrong = match state {
        State::Sound => String::new(),
        State::Failing => {
            format!(
                "{} {}",
                word(world, "body.worn"),
                percent(graft::left(world, item, now(world)))
            )
        }
        _ => state_word(world, state),
    };
    let day = world
        .get_resource::<SimClock>()
        .map_or(24, |clock| clock.calendar_in_use().hours_per_day());
    let (mut lines, mut draw) = (Vec::<Told>::new(), 0.0);
    let relic = item.unique().is_some();
    let mut first = None;
    let terms = made.iter().flat_map(|made| made.lines());
    for (at, line) in terms.enumerate() {
        let Some((stat, term)) = line.as_stat() else {
            continue;
        };
        let (Modifier::Add(by) | Modifier::Pct(by)) = term.modifier() else {
            continue;
        };
        if stat == "draw" {
            draw += f64::from(by);
            continue;
        }
        let told = rule
            .and_then(|rule| rule.tells.get(stat))
            .copied()
            .unwrap_or_default();
        let sign = if told.turned { -1.0 } else { 1.0 };
        let unit = if told.points { 1.0 } else { 100.0 };
        let daily = if told.daily { f64::from(day) } else { 1.0 };
        let affix = at.checked_sub(own).and_then(|at| item.affixes().get(at));
        let stat = format!("{stat}{}", skill(term));
        if first.is_none() && (at >= own || !relic) {
            first = Some(stat.clone());
        }
        lines.push(Told {
            stat,
            why: match (state, affix) {
                (State::Sound, Some(affix)) => why(world, affix.id()),
                (State::Sound, None) if relic && at >= own => word(world, "why.relic"),
                (State::Sound, None) if graft::leaves(item) => word(world, "why.gone"),
                (State::Sound, None) => word(world, "why.base"),
                _ => wrong.clone(),
            },
            by: f64::from(by) * sign * unit * daily,
            points: told.points,
            worse: told.worse,
        });
    }
    Does {
        state,
        idle: false,
        lines,
        first,
        draw,
        why: wrong,
    }
}

/// The word for what an affix was drawn for: a trait, a past, or its make.
fn why(world: &World, affix: &str) -> String {
    let (of, side) = affix.rsplit_once('_').unwrap_or((affix, ""));
    word(
        world,
        &format!("why.{}", if side == "make" { side } else { of }),
    )
}

/// A supply to two places, three where it takes them.
fn supply(by: f64) -> String {
    let whole = (by * 100.0).round() / 100.0;
    if (by - whole).abs() < 0.0005 {
        format!("{by:.2}")
    } else {
        format!("{by:.3}")
    }
}

/// The end of the word for a line that holds in one slot's skills alone.
fn skill(term: &Term) -> &'static str {
    const SKILLS: [(&str, &str); 2] = [("skill.saw", ".skill.saw"), ("skill.gun", ".skill.gun")];
    let filter = term.context_filter();
    if filter.matches(None) {
        return "";
    }
    let held = SKILLS
        .iter()
        .find(|(tag, _)| filter.matches(Some(&Tags::new([*tag]))));
    held.map_or("", |(_, end)| end)
}

/// Why a deed is not to be done, in the price's place.
fn why_not(world: &World, why: &Why) -> String {
    word(
        world,
        match why {
            Why::Away => "deed.away",
            Why::Open => "deed.open",
            Why::Supply => "deed.short",
            Why::Full => "deed.full",
            Why::Whole => "deed.none",
            Why::Nothing => "deed.nothing",
            Why::Starving => "deed.starving",
        },
    )
}

/// `hours` as a price says them, whole days in days.
fn hours(world: &World, hours: f64) -> String {
    let days = hours / 24.0;
    if days >= 1.0 && days.fract() == 0.0 {
        let day = ["deed.days", "deed.day"][usize::from(days == 1.0)];
        return format!("{days} {}", word(world, day));
    }
    format!("{hours} {}", word(world, "deed.hours"))
}

/// The button of `act` at its `price`, or with why not.
fn deed(world: &World, act: Act, price: Result<String, String>) -> Deed {
    Deed {
        act,
        name: word(world, &format!("deed.{}", act.name())),
        price,
    }
}

/// The button that does `job`: its price, what is left of one broken off, or
/// what stands against it.
fn priced(world: &World, act: Act, job: &Job) -> Deed {
    let open = slab::open(world).filter(|open| open.deed == *job);
    let price = slab::price(world, job);
    let says = match open {
        Some(open) => {
            let left = hours(world, open.left.ceil());
            if act == Act::GoOn {
                left
            } else {
                format!("{} {left}", word(world, "deed.goes_on"))
            }
        }
        None if price.supply > 0.0 => {
            format!(
                "{} {}, {}",
                price.supply,
                word(world, "deed.supply"),
                hours(world, price.hours)
            )
        }
        None => hours(world, price.hours),
    };
    deed(
        world,
        act,
        slab::may(world, job)
            .map(|()| says)
            .map_err(|why| why_not(world, &why)),
    )
}

/// The button that takes up what was broken off with `slot` cut open.
fn goes_on(world: &World, slot: &str) -> Option<Deed> {
    let open = slab::open(world).filter(|open| open.slot() == Some(slot))?;
    Some(priced(world, Act::GoOn, &open.deed))
}

fn mend(world: &World, slot: &str) -> Deed {
    let slot = slot.to_owned();
    priced(world, Act::Mend, &Job::Mend { slot })
}

/// The deed that opens the bench for `slot`: how many grafts there would fit
/// it, and what a first one takes when it can be begun now. He may look at
/// them wherever he is and whatever is not done: what stands against each,
/// its own deeds say. With none, a graft he wears may still come off.
fn second(world: &World, slot: &str, act: Act) -> Deed {
    let fits = bench(world, slot);
    let slot = slot.to_owned();
    let takes = |job: Job| {
        let free = slab::open(world).is_none() && slab::may(world, &job).is_ok();
        free.then(|| hours(world, slab::price(world, &job).hours))
    };
    let Some(&graft) = fits.first() else {
        if act != Act::Swap {
            return deed(world, act, Err(why_not(world, &Why::Nothing)));
        }
        let off = takes(Job::TakeOff { slot }).unwrap_or_default();
        return Deed {
            name: word(world, "deed.take_off"),
            ..deed(world, act, Ok(off))
        };
    };
    let lie = format!("{} {}", fits.len(), word(world, "deed.bench"));
    let price = match takes(Job::Wear { slot, graft }) {
        Some(hours) => format!("{lie}, {hours}"),
        None => lie,
    };
    deed(world, act, Ok(price))
}

/// The uids of the bench's grafts that fit `slot`.
fn bench(world: &World, slot: &str) -> Vec<u32> {
    let bag = sexton::entity(world).and_then(|sexton| world.get::<Inventory>(sexton));
    let fits = |item: &&Item| kind(world, item) == Some(part_of(slot));
    let cells = bag.into_iter().flat_map(|bag| bag.cells().flatten());
    cells.filter(fits).map(Item::uid).collect()
}

/// What the town thinks of him, in pieces with whether a piece is a number:
/// the faction that thinks the most of him and the one that thinks the
/// least, each the mean of its living, or what they all do.
fn regard(world: &World) -> Vec<(String, bool)> {
    let sexton = sexton::entity(world);
    let mean = |own: &[Entity]| {
        let held = own
            .iter()
            .filter_map(|&person| Some(opinion(world, person, sexton?)));
        let sum: i64 = held.map(i64::from).sum();
        (sum as f64 / own.len().max(1) as f64).round() as i64
    };
    let factions = people::factions(world).into_iter();
    let mut means: Vec<(i64, String)> = factions
        .map(|(faction, own)| (mean(&own), format!("faction.{}", faction.name)))
        .collect();
    means.sort_by_key(|&(mean, _)| -mean);
    match (means.first(), means.last()) {
        (Some((most, by)), Some((least, of))) if most != least => vec![
            (count(*most), true),
            (format!(" {}, ", word(world, by)), false),
            (count(*least), true),
            (format!(" {}", word(world, of)), false),
        ],
        (all, _) => vec![
            (count(all.map_or(0, |&(all, _)| all)), true),
            (format!(" {}", word(world, "body.opinion")), false),
        ],
    }
}

/// The three lines under him, each in pieces with whether a piece is a
/// number: how much of him is machine, or how many the `list` holds and for
/// what; what the town thinks of him; and his supply an hour with when it
/// runs out.
#[must_use]
pub fn caption(world: &World, list: List) -> [Vec<(String, bool)>; 3] {
    let sexton = sexton::entity(world);
    let machine = sexton.map_or(0, |sexton| graft::machine(world, sexton));
    let draw = sexton
        .and_then(|sexton| world.get::<Stats>(sexton)?.get("draw"))
        .map_or(0.0, f64::from);
    let dark = sexton.is_some_and(|sexton| machine > 0 && graft::dark(world, sexton));
    let mut burns = match dark {
        true => vec![
            (
                supply(sexton.map_or(0.0, |sexton| graft::supply(world, sexton))),
                true,
            ),
            (format!(" {}", word(world, "body.none")), false),
        ],
        false => vec![
            (
                if draw > 0.0 {
                    supply(draw)
                } else {
                    word(world, "body.no")
                },
                true,
            ),
            (format!(" {}", word(world, "body.draw")), false),
        ],
    };
    let ends = sexton
        .filter(|_| !dark)
        .and_then(|sexton| graft::darkens(world, sexton));
    if let Some(at) = ends {
        burns.push((format!(", {} ", word(world, "body.out")), false));
        burns.push((when(world, at), true));
    }
    let first = match list {
        List::Parts => {
            let machine = if machine > 0 {
                machine.to_string()
            } else {
                word(world, "body.not_one")
            };
            (machine, word(world, "body.machine"))
        }
        List::Bench(slot) => {
            let part = word(world, &format!("part.{slot}"));
            (
                bench(world, slot).len().to_string(),
                format!("{} {part}", word(world, "body.fits")),
            )
        }
        List::Dead => (
            items(world, list).len().to_string(),
            word(world, "body.waits"),
        ),
    };
    [
        vec![(first.0, true), (format!(" {}", first.1), false)],
        regard(world),
        burns,
    ]
}

/// The traits whose lines a graft carries, which its whys name.
#[must_use]
pub fn traits(item: &Item) -> Vec<String> {
    let held = item.data(TRAITS).and_then(Value::as_array);
    held.into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}
