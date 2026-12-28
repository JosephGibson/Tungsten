//! Confession (SX36): what he did, said to the Prior or held back from him,
//! over `confession.json`, the notebook's layout without its rail
//! (`tools/ui.md`). It opens at a press on the Prior.
//!
//! A sin is a deed of his that some edict names, in force or not, until he has
//! confessed it; what he had a licence for is none ([`sins`]). To [`confess`]
//! one costs its edict's penance, answers it where the law had judged it, with
//! its heresy off him, and nobody judges it after. To [`hold_back`] one costs
//! nothing, unless the law has judged it or the Prior knows of it himself:
//! that he says only then. Once nothing is left unsaid he is absolved, once a
//! day, but never on the day he was caught.
//!
//! The keys go as they do on the law's own page ([`super::page`]), down from
//! the one deed to the other.

use tungsten::core::save::Saved;
use tungsten::core::ui::{
    InputDevice, UiBindings, UiEvent, UiRouter, UiRow, UiTrack, UiTree, WidgetId, screen_build,
};
use tungsten::core::{Easing, Entity, Schedule, Stage, World, system};
use tungsten::kit::sim::SimState;
use tungsten::kit::{Counters, Phase, Tags, release_place, reservation_of};
use tungsten::screens::{self, ModalScreen};
use tungsten::{GameState, StateContext, StateId};

use super::{Confession, Deed, Deeds, Edict, HERESY, KEPT, Known, KnownAct, Offences, Shrift};
use super::{edict, edicts, hours, in_force, keep, licensed, now, one, prior};
use crate::features::annals::{self, word};
use crate::features::body::SECOND;
use crate::features::notebook::{self, dated};
use crate::features::parish::capital;
use crate::features::rail::list::{along, node, parts, set_ways};
use crate::features::{hud, rail, sexton, spiral, stages};
use crate::shell;

/// The page's state, and its file by its manifest ID.
pub const CONFESSION: StateId = "confession";

/// The Prior's advert that a press on him holds.
pub const CONFESS: &str = "confess";

/// [`press`] and [`open`]'s names in the schedule.
pub const PRESS: &str = "law_confess";
pub const OPEN: &str = "confession_open";

/// The parish's word for his penance as the cause of what it takes.
pub const PENANCE: &str = "cause.confession";

/// How he stands with the Prior: with something still to answer for, caught at
/// what he held back, absolved, past what absolution lifts, and with nothing
/// more to say. The parish has two words for each, `confession.<it>` for him
/// and `prior.<it>`, which the Prior says.
pub const STANDS: [&str; 5] = ["owes", "caught", "absolved", "marks", "none"];

/// The parish's words for what the Prior says while more is unsaid: to what he
/// confesses, and to what he holds back.
pub const HEARD: &str = "prior.heard";
pub const MORE: &str = "prior.more";

/// The least corruption absolution is spent on: one in the hundred he reads it
/// by.
const BEARS: f64 = 0.01;

/// The real seconds the glass's words take to come in, and those before.
const COMES: f32 = 0.22;
const AFTER: f32 = 0.05;

/// One of his sins: the deed, the edict that names it, by its ID, and whether
/// he has held it back today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sin {
    pub deed: Deed,
    pub edict: String,
    pub held: bool,
}

impl Sin {
    /// Its row's key on the page.
    #[must_use]
    pub fn key(&self) -> String {
        format!("{}.{}", self.deed.act, self.deed.at)
    }
}

/// The two things he can do with a sin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Confess,
    HoldBack,
}

impl Answer {
    const BOTH: [Self; 2] = [Self::Confess, Self::HoldBack];

    /// Its row's key on the page.
    const fn key(self) -> &'static str {
        match self {
            Self::Confess => "confess",
            Self::HoldBack => "hold_back",
        }
    }
}

/// His sins, the newest first.
#[must_use]
pub fn sins(world: &World) -> Vec<Sin> {
    let Some(him) = sexton::entity(world) else {
        return Vec::new();
    };
    let held = today(world, him).held;
    let deeds = world.get::<Deeds>(him).into_iter();
    let deeds = deeds.flat_map(|Deeds(deeds)| deeds.iter().rev());
    let sin = |deed: &Deed| {
        let named = edicts(world).filter(|(_, edict)| edict.act == deed.act);
        let (id, _) = named.min_by_key(|(id, _)| !in_force(world, id))?;
        licensed(world, id, him, deed.at).is_none().then(|| Sin {
            deed: deed.clone(),
            edict: id.to_owned(),
            held: held.contains(deed),
        })
    };
    deeds.filter_map(sin).collect()
}

/// What passed between him and the Prior today.
fn today(world: &World, him: Entity) -> Shrift {
    let (day, ..) = dated(world, now(world));
    let last = world.get::<Confession>(him).map(|said| &said.last);
    let today = last.filter(|last| last.day == day).cloned();
    today.unwrap_or_else(|| Shrift {
        day,
        ..Shrift::default()
    })
}

/// Whether `who` has confessed what `edict` is on, done at world time `at`.
pub(super) fn confessed(world: &World, edict: &Edict, who: Entity, at: u64) -> bool {
    let said = world.get::<Confession>(who).into_iter();
    let mut said = said.flat_map(|said| &said.confessed);
    said.any(|deed| deed.act == edict.act && one(world, edict, deed.at, at))
}

/// Whether `act` is one the Sexton has confessed: the Prior tells nobody of it.
pub(super) fn sealed(world: &World, act: &KnownAct) -> bool {
    let his = |him: &Entity| {
        let saved = world.get::<Saved>(*him);
        saved.is_some_and(|saved| saved.id().0 == act.by)
    };
    let mut named = edicts(world).filter(|(_, edict)| edict.act == act.act);
    let him = sexton::entity(world).filter(his);
    him.is_some_and(|him| named.any(|(_, edict)| confessed(world, edict, him, act.at)))
}

/// Which of what the law has judged of `him` is `sin`: the nearest to its time.
fn judged(world: &World, him: Entity, sin: &Sin) -> Option<usize> {
    let edict = edict(world, &sin.edict)?;
    let kept = world.get::<Offences>(him)?.kept.iter().enumerate();
    let same =
        kept.filter(|(_, kept)| kept.edict == sin.edict && one(world, edict, kept.at, sin.deed.at));
    let nearest = same.min_by_key(|(_, kept)| kept.at.abs_diff(sin.deed.at));
    nearest.map(|(at, _)| at)
}

/// Whether the Prior saw `sin` of `him`, or was told of it.
fn knows(world: &World, him: Entity, sin: &Sin) -> bool {
    let known = prior::entity(world).and_then(|prior| world.get::<Known>(prior));
    let him = world.get::<Saved>(him).map(|saved| saved.id().0);
    let Some(edict) = edict(world, &sin.edict) else {
        return false;
    };
    let mut acts = known.into_iter().flat_map(|known| &known.acts);
    acts.any(|act| {
        Some(act.by) == him && act.act == sin.deed.act && one(world, edict, act.at, sin.deed.at)
    })
}

/// He confesses `sin`: its edict's penance off him, and the deed kept apart from
/// the rest, for [`confessed`]. False for one he has not.
pub fn confess(world: &mut World, sin: &Sin) -> bool {
    let him = sexton::entity(world);
    let edict = edict(world, &sin.edict).cloned();
    let (Some(him), Some(edict)) = (him, edict) else {
        return false;
    };
    let mut deeds = world.get::<Deeds>(him).cloned().unwrap_or_default();
    let Some(at) = deeds.0.iter().position(|deed| *deed == sin.deed) else {
        return false;
    };
    let deed = deeds.0.remove(at);
    world.insert(him, deeds);
    for penance in &edict.penance {
        annals::delta(world, him, &penance.stat, penance.delta, PENANCE);
    }
    let now = now(world);
    if let Some(at) = judged(world, him, sin) {
        let mut offences = world.get::<Offences>(him).cloned().unwrap_or_default();
        offences.kept[at].answered.get_or_insert(now);
        // Two deeds of an edict's hours are one offence, taken off once.
        let off = confessed(world, &edict, him, offences.kept[at].at);
        keep(world, him, offences);
        if !off {
            heresy(world, him, -edict.heresy);
        }
    }
    let mut said = world.get::<Confession>(him).cloned().unwrap_or_default();
    let forgotten = now.saturating_sub(hours(world, KEPT));
    said.confessed.retain(|deed| deed.at >= forgotten);
    said.confessed.push(deed);
    world.insert(him, said);
    absolve(world);
    true
}

/// He holds `sin` back. Whether it was known: one more against him then, and no
/// absolution today. `None` for one he has not, or has held back already.
pub fn hold_back(world: &mut World, sin: &Sin) -> Option<bool> {
    let him = sexton::entity(world)?;
    let sin = sins(world)
        .into_iter()
        .find(|his| his == sin && !his.held)?;
    let known = judged(world, him, &sin).is_some() || knows(world, him, &sin);
    let mut today = today(world, him);
    today.held.push(sin.deed);
    today.known |= known;
    keep_day(world, him, today);
    if known {
        heresy(world, him, 1);
    }
    absolve(world);
    Some(known)
}

/// Adds `by` to what stands against `him`, never under 0.
fn heresy(world: &mut World, him: Entity, by: i64) {
    if let Some(counters) = world.get_mut::<Counters>(him) {
        counters.set(HERESY, (counters.get(HERESY) + by).max(0));
    }
}

fn keep_day(world: &mut World, him: Entity, today: Shrift) {
    let mut said = world.get::<Confession>(him).cloned().unwrap_or_default();
    said.last = today;
    world.insert(him, said);
}

/// Whether the Prior has yet to absolve him today of what absolution takes:
/// with nothing unsaid and nothing of it known, and corruption on him.
fn due(world: &World, him: Entity) -> bool {
    let today = today(world, him);
    let bears = world.get::<SimState>(him);
    let bears = bears.and_then(|state| state.value(spiral::CORRUPTION, now(world)));
    let bears = bears.is_some_and(|bears| bears >= BEARS);
    bears && !today.absolved && !today.known && unsaid(world) == 0
}

/// Absolves him where that is [`due`].
fn absolve(world: &mut World) {
    let Some(him) = sexton::entity(world).filter(|him| due(world, *him)) else {
        return;
    };
    if stages::absolve(world, him) {
        let mut today = today(world, him);
        today.absolved = true;
        keep_day(world, him, today);
    }
}

/// How he stands with the Prior, as the one of [`STANDS`] that says it.
#[must_use]
pub fn stands(world: &World) -> &'static str {
    let him = sexton::entity(world);
    let today = him.map(|him| today(world, him)).unwrap_or_default();
    let tags = him.and_then(|him| world.get::<Tags>(him));
    let marked = tags.is_some_and(|tags| tags.has(stages::MARKS));
    STANDS[match () {
        () if today.known => 1,
        () if unsaid(world) > 0 => 0,
        () if today.absolved => 2,
        () if marked => 3,
        () => 4,
    }]
}

/// How many of his sins he has yet to answer for.
fn unsaid(world: &World) -> usize {
    sins(world).iter().filter(|sin| !sin.held).count()
}

/// A press on the Prior asks for the page, once.
struct Asked;

/// The page while it is open: a `World` resource its state owns.
#[derive(Debug, Clone, Default)]
pub struct Page {
    /// The sin on the glass, by its key; empty with none.
    pub at: String,
    /// What the Prior says, by the parish's word for it.
    pub says: String,
    /// What held the focus when the file was last read again for it.
    on: Option<WidgetId>,
}

/// Registers the page by its name with what its file reads, and adds [`press`]
/// to the react phase and [`open`] to the frame's update.
pub(super) fn register(schedule: &mut Schedule, world: &mut World) {
    bind(UiBindings::of(world));
    screens::register(world, CONFESSION, || Box::new(ConfessionState::default()));
    let press = Phase::React.join(system(PRESS, press));
    schedule.add(Phase::React.stage(), press);
    schedule.add(Stage::Update, system(OPEN, open));
}

/// `law_confess`, each step in the react phase: his press on the Prior holds
/// his [`CONFESS`] and asks for the page. It is let go at once, so that the
/// next press is another.
pub fn press(world: &mut World) {
    let Some(him) = sexton::entity(world) else {
        return;
    };
    let held = reservation_of(world, him);
    if held.is_some_and(|held| held.advert() == CONFESS) {
        release_place(world, him);
        world.insert_resource(Asked);
    }
}

/// `confession_open`, each frame: opens the page a press asked for.
pub fn open(world: &mut World) {
    if world.remove_resource::<Asked>().is_some() && rail::free(world) {
        shell::push(world, ConfessionState::default());
    }
}

/// What `confession.json` reads.
fn bind(bindings: &mut UiBindings) {
    bindings
        .rows("confession_sins", sin_rows)
        .rows("confession_lines", line_rows)
        .rows("confession_answers", answer_rows)
        .text("confession_stands", |world| {
            capital(&word(world, &format!("confession.{}", stands(world))))
        })
        .text("confession_left", |world| match unsaid(world) {
            0 => String::new(),
            left => format!("{left} {}", word(world, "confession.left")),
        })
        .text("confession_says", |world| {
            page(world).map_or_else(String::new, |page| word(world, &page.says))
        })
        .text("confession_sin", |world| {
            on_glass(world).map_or_else(String::new, |sin| called(world, &sin))
        })
        .text("confession_what", |world| {
            let edict = on_glass(world).and_then(|sin| edict(world, &sin.edict));
            edict.map_or_else(String::new, |edict| edict.words.forbids.clone())
        })
        .text("confession_does", |world| match held(world) {
            Some(Control::Answer(answer)) => named(world, answer).to_lowercase(),
            _ => word(world, "body.to_deeds"),
        })
        .text("confession_second", |world| {
            named(world, Answer::HoldBack).to_lowercase()
        })
        .visible("confession_picks", |world| on_glass(world).is_some())
        .visible("confession_seconds", |world| {
            let can = on_glass(world).is_some_and(|sin| !sin.held);
            can && held(world) != Some(Control::Answer(Answer::HoldBack))
        })
        .text("confession_backs", |world| {
            let words = ["body.close", "body.back"];
            word(world, words[usize::from(inside(world))])
        });
}

fn page(world: &World) -> Option<&Page> {
    world.get_resource::<Page>()
}

/// The sin on the glass.
fn on_glass(world: &World) -> Option<Sin> {
    let at = &page(world)?.at;
    sins(world).into_iter().find(|sin| sin.key() == *at)
}

/// What `sin` is called: the offence it is to its edict.
fn called(world: &World, sin: &Sin) -> String {
    capital(super::offence(world, &sin.edict))
}

/// The words of `answer`'s deed.
fn named(world: &World, answer: Answer) -> String {
    word(world, &format!("deed.{}", answer.key()))
}

/// The sins' rows: `what` each is, `how`, the hour he did it at and whose it
/// was, or that he has held it back, and the day as `when`. One he has yet to
/// answer for lies on lit paper.
fn sin_rows(world: &World) -> Vec<UiRow> {
    let Some(page) = page(world) else {
        return Vec::new();
    };
    let row = |sin: Sin| {
        let (day, hour, minute) = dated(world, sin.deed.at);
        let time = [Some(format!("{hour:02}:{minute:02}")), sin.deed.of.clone()];
        let how = match sin.held {
            true => word(world, "confession.held"),
            false => time.into_iter().flatten().collect::<Vec<_>>().join(", "),
        };
        let key = sin.key();
        let look = match () {
            () if key == page.at => "entry_open",
            () if sin.held => "entry_read",
            () => "entry",
        };
        let row = UiRow::new(key.as_str()).with("what", called(world, &sin));
        let row = row.with("how", how).with("look", look);
        row.with("when", format!("{} {day}", word(world, notebook::DAY)))
    };
    sins(world).into_iter().map(row).collect()
}

/// The glass's lines for the sin on it: when he did it and whose it was, the
/// penance, and what follows from either answer. That the law or the Prior
/// knows of it, nothing here says.
fn line_rows(world: &World) -> Vec<UiRow> {
    let Some(sin) = on_glass(world) else {
        return Vec::new();
    };
    let line = |key: &str, what: &str, why: String, much: String| {
        let row = UiRow::new(key).with("what", word(world, what));
        row.with("why", why).with("much", much)
    };
    let (day, hour, minute) = dated(world, sin.deed.at);
    let at = format!(
        "{} {day}, {hour:02}:{minute:02}",
        word(world, notebook::DAY)
    );
    let mut lines = vec![line("when", "confession.when", at, String::new())];
    if let Some(of) = sin.deed.of.clone() {
        lines.push(line("whose", "confession.whose", of, String::new()));
    }
    let penance = edict(world, &sin.edict).map_or(&[][..], |edict| &edict.penance);
    for (at, penance) in penance.iter().enumerate() {
        let stat = word(world, &format!("stat.{}", penance.stat));
        let much = format!("{:+.0} %", penance.delta * 100.0);
        let row = line(&penance.stat, "law.penance", stat, much);
        lines.push(if at == 0 { row } else { row.with("what", "") });
    }
    for (key, what) in [("said", "confession.said"), ("held", "confession.held")] {
        let follows = word(world, &format!("{what}.then"));
        lines.push(line(key, what, follows, String::new()));
    }
    lines
}

/// The two deeds' rows: each its `name`, its `price`, or that he has held it
/// back, and whether he `can`.
fn answer_rows(world: &World) -> Vec<UiRow> {
    let Some(sin) = on_glass(world) else {
        return Vec::new();
    };
    let row = |answer: Answer| {
        let price = match answer {
            Answer::Confess => word(world, "law.penance"),
            Answer::HoldBack if sin.held => word(world, "confession.held"),
            Answer::HoldBack => String::new(),
        };
        let can = answer == Answer::Confess || !sin.held;
        let row = UiRow::new(answer.key()).with("name", named(world, answer));
        row.with("price", price).flag("can", can)
    };
    Answer::BOTH.map(row).into()
}

/// One of the page's controls: a sin's entry by its key, one of the two deeds,
/// and a line of the glass while they scroll.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Control {
    Sin(String),
    Answer(Answer),
    Line,
}

/// What `widget` is of the page.
fn control(world: &World, widget: WidgetId) -> Option<Control> {
    page(world)?;
    let key = world.resource::<UiTree>().key_name(widget)?;
    match key.split_once('/')? {
        ("entries", sin) => Some(Control::Sin(sin.to_owned())),
        ("deeds", deed) => {
            let mut answers = Answer::BOTH.into_iter();
            let answer = answers.find(|answer| answer.key() == deed)?;
            Some(Control::Answer(answer))
        }
        ("rows", _) => Some(Control::Line),
        _ => None,
    }
}

/// The page's control that holds the focus.
fn held(world: &World) -> Option<Control> {
    control(world, world.get_resource::<UiTree>()?.focused()?)
}

/// Whether the keys stand on the glass, from where Back goes to the list.
fn inside(world: &World) -> bool {
    matches!(held(world), Some(Control::Answer(_) | Control::Line))
}

/// Focuses the sin on the glass, in the list.
fn to_list(world: &mut World, root: WidgetId) {
    let at = page(world).map(|page| format!("entries/{}", page.at));
    let tree = world.resource_mut::<UiTree>();
    if let Some(entry) = at.and_then(|at| node(tree, root, &at)) {
        tree.focus(entry);
    }
}

/// The deeds' buttons the keys may stand on.
fn deeds(tree: &UiTree, root: WidgetId) -> Vec<WidgetId> {
    let deeds = parts(tree, root, "deeds").into_iter();
    deeds.filter(|deed| tree.can_focus(*deed)).collect()
}

/// Puts the sin `key` on the glass; the one there stays.
fn pick(world: &mut World, root: WidgetId, key: &str) {
    if page(world).is_none_or(|page| page.at == key) {
        return;
    }
    key.clone_into(&mut world.resource_mut::<Page>().at);
    show(world, root);
}

/// Reads the glass again for the sin on it, from its first line.
fn show(world: &mut World, root: WidgetId) {
    screen_build::refresh(world, root);
    let tree = world.resource_mut::<UiTree>();
    if let Some(lines) = node(tree, root, "lines") {
        tree.set_scroll(lines, 0.0);
    }
    come(tree, root);
}

/// Fades in the words on the glass.
fn come(tree: &mut UiTree, root: WidgetId) {
    for key in ["says", "title", "lines"] {
        if let Some(words) = node(tree, root, key) {
            let fade = UiTrack::opacity(0.0, 1.0, COMES).with_easing(Easing::CubicOut);
            tree.animate(words, fade.with_delay(AFTER));
        }
    }
}

/// What the Prior says of how he stands.
fn says(world: &World) -> String {
    format!("prior.{}", stands(world))
}

/// The key of the sin the page stands on: the newest he has yet to answer for,
/// or with none the newest of all.
fn first(world: &World) -> String {
    let sins = sins(world);
    let first = sins.iter().find(|sin| !sin.held).or(sins.first());
    first.map(Sin::key).unwrap_or_default()
}

/// Answers for the sin on the glass, and the Prior says what he makes of it.
/// The next he has yet to answer for takes its place, and the keys go to it.
fn deal(world: &mut World, root: WidgetId, answer: Answer) {
    let Some(sin) = on_glass(world) else {
        return;
    };
    let heard = match answer {
        Answer::Confess => confess(world, &sin).then_some(HEARD),
        Answer::HoldBack => hold_back(world, &sin).map(|known| if known { "" } else { MORE }),
    };
    let Some(heard) = heard else {
        return;
    };
    let says = match heard {
        "" => says(world),
        _ if unsaid(world) == 0 => says(world),
        heard => heard.to_owned(),
    };
    let next = first(world);
    let page = world.resource_mut::<Page>();
    (page.at, page.says) = (next, says);
    show(world, root);
    hud::refresh(world);
    to_list(world, root);
}

/// What the page's keys and its controls did at this routing.
fn act(world: &mut World, root: WidgetId) {
    if shell::pressed(world, SECOND, false) {
        return deal(world, root, Answer::HoldBack);
    }
    let points = world.resource::<UiRouter>().last_device() == InputDevice::Pointer;
    for event in shell::events(world) {
        let (widget, accepted) = match event {
            UiEvent::Activated { widget, .. } => (widget, true),
            // A press of the pointer's focuses too, but its click picks.
            UiEvent::FocusGained { widget, .. } if !points => (widget, false),
            _ => continue,
        };
        match control(world, widget) {
            Some(Control::Sin(key)) => {
                let picked = page(world).is_some_and(|page| page.at == key);
                pick(world, root, &key);
                let into = deeds(world.resource::<UiTree>(), root).first().copied();
                if let Some(into) = into.filter(|_| picked && accepted && !points) {
                    world.resource_mut::<UiTree>().focus(into);
                }
            }
            Some(Control::Answer(answer)) if accepted => return deal(world, root, answer),
            _ => {}
        }
    }
}

/// One turn of the page while it may act: what was pressed, then where each
/// press goes next.
fn turn(world: &mut World, root: WidgetId) {
    act(world, root);
    let Some(mut page) = world.remove_resource::<Page>() else {
        return;
    };
    let tree = world.resource_mut::<UiTree>();
    if let Some(entry) = node(tree, root, &format!("entries/{}", page.at)) {
        wire(tree, root, entry);
    }
    let on = tree.focused();
    let stale = page.on != on;
    let first = parts(tree, root, "rows").first().copied();
    let lines = node(tree, root, "lines").filter(|_| stale && first == on);
    if let Some((lines, first)) = lines.zip(first) {
        // What it was stands over the first line, and comes back with it, as
        // far as both have room.
        let ends = [first, lines].map(|part| tree.rect(part).map_or(0.0, |part| part.max.y));
        tree.set_scroll(lines, (ends[0] - ends[1]).max(0.0));
    }
    page.on = on;
    world.insert_resource(page);
    if stale {
        // The foot's words.
        screen_build::refresh(world, root);
    }
}

/// Sets where a press goes from what he may stand on: from `entry`, the one on
/// the glass, up and down the list, and right to the glass, its lines while
/// they scroll and under them the deeds.
fn wire(tree: &mut UiTree, root: WidgetId, entry: WidgetId) {
    let list = parts(tree, root, "entries");
    let [above, below] = along(&list, entry);
    let deeds = deeds(tree, root);
    let deed = deeds.first().copied();
    let lines = node(tree, root, "lines").and_then(|lines| tree.scroll_max(lines));
    let scrolls = lines.is_some_and(|most| most > 0.5);
    let mut lines = parts(tree, root, "rows");
    for line in &lines {
        if tree.focusable(*line) != scrolls {
            tree.set_focusable(*line, scrolls);
        }
    }
    lines.retain(|_| scrolls);
    let (first, last) = (lines.first().copied(), lines.last().copied());
    let mut ways = vec![(entry, [above, below, None, first.or(deed)])];
    for line in &lines {
        let [up, down] = along(&lines, *line);
        ways.push((*line, [up, down.or(deed), Some(entry), deed]));
    }
    for at in &deeds {
        let [up, down] = along(&deeds, *at);
        ways.push((*at, [up.or(last), down, Some(entry), None]));
    }
    set_ways(tree, ways);
}

/// The page's state: over gameplay, which holds the clock. It opens on the
/// newest sin he has yet to answer for, with one who has none absolved as he
/// comes; Back closes it.
#[derive(Default)]
pub struct ConfessionState {
    screen: Option<ModalScreen>,
}

impl GameState for ConfessionState {
    fn id(&self) -> StateId {
        CONFESSION
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        let world = &mut *ctx.world;
        absolve(world);
        let page = Page {
            at: first(world),
            says: says(world),
            on: None,
        };
        world.insert_resource(page);
        shell::stack(world).own_resource::<Page>();
        let root = shell::Menu::build(world, CONFESSION).root;
        self.screen = Some(ModalScreen::adopt(world, root, root));
        come(world.resource_mut::<UiTree>(), root);
        to_list(world, root);
    }

    fn on_resume(&mut self, ctx: &mut StateContext) {
        if let Some(screen) = &self.screen {
            to_list(ctx.world, screen.root);
        }
    }

    fn on_exit(&mut self, _ctx: &mut StateContext) {}

    fn update(&mut self, world: &mut World) {
        let Some(screen) = self.screen.as_mut() else {
            return;
        };
        let root = screen.root;
        let cancelled = shell::idle(world) && shell::cancelled(world, root);
        if cancelled && inside(world) {
            to_list(world, root);
        } else {
            // As the notebook's: a pop waits for the screens to be idle, so the
            // press that opened it does not close it.
            screen.update(world);
        }
        if shell::idle(world) {
            turn(world, root);
        }
    }
}
