//! The game on the engine's headless harness, laid out after each frame: no
//! window or renderer, the frames stepped one call at a time. `skeleton`
//! holds the town, the Sexton and his movement, `trip` the way to the site
//! and back with its saves, `probes` the roadmap's premises on the game's
//! own data, `clock` the run's clock and the hour's light, `people` the
//! roster and its day, `pieces` what they are drawn from, as their painter
//! has it, `engine` the chapel's engine and his press on it,
//! `night` his sleep as a skip and a slept night beside a ticked one, `hud`
//! the HUD of his needs, `fuels` his four fuels, `foes` the outside's
//! starvelings and raiders, `hits` what a blow shows, stops and sounds,
//! `harm` his wounds, his death and his hunger,
//! `skills` his four slots and why one refuses, `sixteen` the skills that
//! stand in them and what each does, `site` the generated
//! site, its day and its state, `dead` salvage and the bodies he lifts,
//! carries home and lays in the chapel, `annals` each bad event recorded
//! once with its causes, `blight` the ground's blight, drawn and
//! tainting, kept to the district and off the lamps, `director` the
//! spiral's storyteller, its three events enacted at their firing slept
//! or ticked, `district` the district's
//! discord by the hour and the dawn's reckoning, `edicts` the eight laws,
//! enacted and lifted, and the acts and states they judge, `owned` what is
//! somebody's, taken or struck, and what he did though nobody saw, `law` the
//! judging, the Wardens' beat, where they look and the confrontation, `stocks`
//! the arrest and its six hours, `confession` the Prior and what he is told,
//! `purge` the Censers, their call, their fire and the pair at a site,
//! `notebook` what
//! reaches him, by sight, telling or feeling, and its screen, `dark` the one
//! rule by which what stands unlit goes unseen, `stages` a body's
//! corruption, what drives it, its four stages and the turn, `session`
//! the truth log and the tester's keys, `ten_days` ten days idle, again
//! and fed, `thirty_days` the whole of the spiral, idle to its end and kept
//! from it, `view` the keys that step its zoom, `fit` every screen at the
//! windows and the words' extremes of its page, `screens` the shell's
//! screen files, `parts` the parts of `tools/ui.md` in one file, `boot`
//! the boot splash and `art_limit` what the art takes of the GPU's memory.

mod aim;
mod annals;
mod art_limit;
mod blight;
mod body;
mod boot;
mod clock;
mod confession;
mod dark;
mod dead;
mod demons;
mod director;
mod district;
mod edicts;
mod engine;
mod eye;
mod fit;
mod foes;
mod fuels;
mod graft;
mod harm;
mod hits;
mod hud;
mod law;
mod law_page;
mod menus;
mod night;
mod notebook;
mod owned;
mod packs;
mod parts;
mod people;
mod pieces;
mod probes;
mod purge;
mod report;
mod screens;
mod session;
mod site;
mod sixteen;
mod skeleton;
mod skill_page;
mod skills;
mod stages;
mod stocks;
mod ten_days;
mod thirty_days;
mod trip;
mod view;

use std::path::PathBuf;

use example_04_sexton::features::dead::REMAINS;
use example_04_sexton::features::hud::Hud;
use example_04_sexton::features::law::LAW;
use example_04_sexton::features::people::{Townsperson, people as townspeople};
use example_04_sexton::features::sexton::{self, INTERACT, MOVE_TO};
use example_04_sexton::features::spiral;
use example_04_sexton::features::town::{TOWN, Town};
use example_04_sexton::features::trip::{EXIT, YARD, live_place, room as trip_room};
use example_04_sexton::game;
use example_04_sexton::shell::{self as game_shell, Difficulty, GameInfo, RunStart};
use tungsten::areas;
use tungsten::core::assets::room::{PlaceShape, RoomRegistry};
use tungsten::core::input::{ActionMap, Binding};
use tungsten::core::physics::teleport;
use tungsten::core::save::{SaveId, Saved, Value};
use tungsten::core::script::ScriptHooks;
use tungsten::core::ui::{UiKey, Visibility, WidgetId};
use tungsten::core::{
    Config, Entity, Position, ScaleFactor, Settings, Transform, UserFolder, Vec2, World,
};
use tungsten::kit::sim::{Priority, SimClock, SimState, SkipReason, add_delta, set_priority};
use tungsten::kit::{
    Health, Mind, Navigator, SmartObject, Stats, Tags, TopDownMover, reservation_of,
};
use tungsten::testing::UiHarness;
use tungsten::{App, SceneEntity, StateId, WindowSize};

/// The game's config with its user folder set: `Off` unless a test checks
/// what persists, so tests never touch the developer's own files.
pub fn config(user_folder: UserFolder) -> Config {
    let mut config = Config::load("tungsten.json").expect("tungsten.json loads");
    config.game.user_folder = user_folder;
    config
}

/// What `main.rs` hands the shell: the window's title from `tungsten.json`.
pub fn info() -> GameInfo {
    GameInfo {
        title: config(UserFolder::Off).window.title,
        version: env!("CARGO_PKG_VERSION").into(),
    }
}

/// The app as `main.rs` builds it, with no window.
pub fn app(user_folder: UserFolder) -> App {
    let mut app = App::new(config(user_folder)).expect("App::new failed");
    app.set_exit_on_escape(false);
    game::register(&mut app, info());
    app
}

/// The game with its manifest's headless sections loaded and one frame
/// stepped: the title on top.
pub fn harness() -> UiHarness {
    harness_with(UserFolder::Off)
}

pub fn harness_with(user_folder: UserFolder) -> UiHarness {
    harness_of(app(user_folder))
}

/// [`harness`] on `app`, which a test built with something of its own.
pub fn harness_of(app: App) -> UiHarness {
    let mut harness = UiHarness::new(app);
    harness
        .harness_mut()
        .load_manifest(game::MANIFEST)
        .expect("the manifest loads");
    harness.step(1);
    harness
}

/// A fresh user folder for one persistence test.
pub fn user_folder(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tungsten-sexton-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Sets the window and the scales, the UI and text scales as a player
/// does, through `Settings`, and runs the frame that takes them. Under the
/// game's page the two scale the words alone.
pub fn set_scales(harness: &mut UiHarness, window: [u32; 2], [os, ui, text]: [f32; 3]) {
    let world = harness.world_mut();
    world.insert_resource(WindowSize {
        width: window[0],
        height: window[1],
    });
    world.resource_mut::<ScaleFactor>().set_os(os);
    let settings = world.resource_mut::<Settings>();
    settings.set_ui_scale(Some(ui));
    settings.set_text_scale(Some(text));
    tungsten::apply_settings(world);
    harness.step(1);
    harness.layout();
}

/// The front modal's controls that can take the focus, in tree order.
pub fn controls(harness: &UiHarness) -> Vec<WidgetId> {
    let tree = harness.tree();
    let mut found = Vec::new();
    let mut stack = vec![harness.front_modal().expect("a screen")];
    while let Some(id) = stack.pop() {
        if tree.visibility(id) == Some(Visibility::Visible) {
            stack.extend(tree.children(id).iter().rev().copied());
            found.extend(tree.can_focus(id).then_some(id));
        }
    }
    found
}

/// Runs `act` with the keys' bindings taken off what moves the focus,
/// accepts and goes back, so an action tapped meanwhile is the pad's.
pub fn by_pad(harness: &mut UiHarness, act: impl FnOnce(&mut UiHarness)) {
    const PRESSES: [&str; 6] = [
        "ui_up",
        "ui_down",
        "ui_left",
        "ui_right",
        "ui_accept",
        "ui_cancel",
    ];
    let map = harness.world_mut().resource_mut::<ActionMap>();
    let kept = PRESSES.map(|press| map.bindings(press).to_vec());
    for (press, bindings) in PRESSES.into_iter().zip(&kept) {
        let pad = |binding: &&Binding| matches!(binding, Binding::GamepadButton { .. });
        let pad = bindings.iter().filter(pad).copied().collect();
        map.replace_bindings(press, pad);
    }
    act(harness);
    let map = harness.world_mut().resource_mut::<ActionMap>();
    for (press, bindings) in PRESSES.into_iter().zip(kept) {
        map.replace_bindings(press, bindings);
    }
}

/// Presses the D-pad's four ways from the focused control, then from each
/// control they reach, and fails on one of [`controls`] none of them does.
pub fn reached_by_the_pad(harness: &mut UiHarness, what: &str) {
    by_pad(harness, |harness| reach_all(harness, what));
}

fn reach_all(harness: &mut UiHarness, what: &str) {
    const WAYS: [&str; 4] = ["ui_up", "ui_down", "ui_left", "ui_right"];
    let opened = harness
        .tree()
        .focused()
        .expect("a screen opens on a control");
    let mut reached = vec![opened];
    let mut at = 0;
    while let Some(&from) = reached.get(at) {
        at += 1;
        for way in WAYS {
            assert!(harness.focus(from));
            harness.tap_action(way);
            let to = harness.tree().focused().expect("the focus stays");
            if !reached.contains(&to) {
                reached.push(to);
            }
        }
    }
    let missed: Vec<String> = controls(harness)
        .into_iter()
        .filter(|id| !reached.contains(id))
        .map(|id| {
            let tree = harness.tree();
            let name = tree.key_name(id).or(tree.accessible_name(id));
            format!("{} at {:?}", name.unwrap_or("unnamed"), tree.rect(id))
        })
        .collect();
    assert!(missed.is_empty(), "{what}: the D-pad misses {missed:?}");
    assert!(harness.focus(opened));
}

/// The first thing that offers `advert`.
pub fn offers(harness: &UiHarness, advert: &str) -> Entity {
    let mut things = harness.world().query::<(Entity, &SmartObject)>();
    let found = things.find(|(_, smart)| smart.advert(advert).is_some());
    found
        .map(|(thing, _)| thing)
        .expect("a thing that offers it")
}

/// The HUD's part keyed `key`, in the root that is not the prompt's.
pub fn hud_part(harness: &UiHarness, key: &str) -> Option<WidgetId> {
    let root = harness.world().resource::<Hud>().root;
    harness.tree().find_key(root, UiKey::new(key))
}

/// The texts under `id` in tree order, but for the hidden and the empty.
pub fn reads(harness: &UiHarness, id: WidgetId) -> Vec<String> {
    let tree = harness.tree();
    if tree.visibility(id) != Some(Visibility::Visible) {
        return Vec::new();
    }
    let own = tree.text(id).map(|_| tree.plain_text(id));
    let mut read: Vec<String> = own.into_iter().filter(|text| !text.is_empty()).collect();
    for child in tree.children(id) {
        read.extend(reads(harness, *child));
    }
    read
}

/// What the HUD's part `key` reads.
pub fn hud_reads(harness: &UiHarness, key: &str) -> Vec<String> {
    hud_part(harness, key).map_or_else(Vec::new, |id| reads(harness, id))
}

/// Whether `id`'s box, moved as the scroll panels above it are scrolled,
/// lies inside each of them.
pub fn in_view(harness: &UiHarness, id: WidgetId) -> bool {
    let tree = harness.tree();
    let mut rect = harness.rect(id).expect("a box");
    let mut above = tree.parent(id);
    while let Some(panel) = above {
        if let Some(offset) = tree.scroll(panel) {
            rect.min.y -= offset;
            rect.max.y -= offset;
            let view = harness.rect(panel).expect("the panel's box");
            if rect.min.y < view.min.y - 0.01 || rect.max.y > view.max.y + 0.01 {
                return false;
            }
        }
        above = tree.parent(panel);
    }
    true
}

/// The state on top.
pub fn top(harness: &UiHarness) -> Option<StateId> {
    game_shell::top(harness.world())
}

/// Steps until no screen change runs: a push the dispatcher has not
/// applied, a closing screen, the curtain or an engine transition.
pub fn settle(harness: &mut UiHarness) {
    let mut frames = 0;
    while game_shell::transitioning(harness.world()) {
        if harness.step(1) == 0 {
            return;
        }
        frames += 1;
        assert!(frames < 200, "the transition never ended");
    }
}

/// Taps `action`, then waits out the transition it started.
pub fn tap(harness: &mut UiHarness, action: &str) {
    harness.tap_action(action);
    settle(harness);
}

/// Focuses the control named `name` and activates it with `ui_accept`.
pub fn press(harness: &mut UiHarness, name: &str) {
    let id = harness
        .find(name)
        .unwrap_or_else(|| panic!("no enabled control '{name}'"));
    assert!(harness.focus(id), "'{name}' takes focus");
    tap(harness, "ui_accept");
}

/// Starts a run as the shell's New Game, Continue, Load and Retry do, and
/// steps into it through the curtain, returning once the curtain has
/// lifted: the game clock has run through its fade out, about 0.14 s into
/// the run.
pub fn start_with(harness: &mut UiHarness, start: RunStart) {
    game_shell::start_run(harness.world_mut(), start, None);
    settle(harness);
    assert_eq!(top(harness), Some(game::GAMEPLAY));
}

/// Starts a fresh run at `difficulty` as the title's New Game does.
pub fn start_at(harness: &mut UiHarness, difficulty: Difficulty) {
    let save = None;
    start_with(harness, RunStart { difficulty, save });
}

pub fn start(harness: &mut UiHarness) {
    start_at(harness, Difficulty::Normal);
}

/// The town's Wardens, who walks the beat from the square first.
pub fn wardens(harness: &UiHarness) -> Vec<Entity> {
    let tagged = harness.world().query::<(Entity, &Tags)>();
    let law = tagged.filter(|(_, tags)| tags.has(LAW));
    law.map(|(warden, _)| warden).collect()
}

/// The first of the town's [`wardens`].
pub fn warden(harness: &UiHarness) -> Entity {
    wardens(harness)[0]
}

/// Takes `who`'s mind and legs off, so they stand where they are put.
pub fn stays(harness: &mut UiHarness, who: Entity) {
    let world = harness.world_mut();
    world.remove_component::<Mind>(who);
    world.remove_component::<Navigator>(who);
    world.remove_component::<TopDownMover>(who);
}

/// The run's Sexton, the player.
pub fn player_entity(harness: &UiHarness) -> Entity {
    sexton::entity(harness.world()).expect("a run is live")
}

/// His body's ground point: where the mover left it.
pub fn at(harness: &UiHarness) -> Vec2 {
    let sexton = player_entity(harness);
    harness
        .world()
        .get::<Position>(sexton)
        .expect("the Sexton has a body")
        .0
}

/// The room the trip has him in, `None` in town.
pub fn room(harness: &UiHarness) -> Option<String> {
    trip_room(harness.world()).map(str::to_owned)
}

/// Spawns a `remains` the town owns at `at`.
pub fn body_at(harness: &mut UiHarness, at: Vec2) -> Entity {
    let world = harness.world_mut();
    let scene = (SceneEntity {
        state_id: game::GAMEPLAY,
    },);
    let body = world.prepare_prefab(REMAINS, at).expect("a body prepares");
    body.saved(world, Some(TOWN)).with(scene).spawn(world)
}

/// Reads the probe `name` with `args`, as a script's step does.
pub fn probe(harness: &UiHarness, name: &str, args: Value) -> Value {
    ScriptHooks::read_probe(harness.world(), name, &args)
        .unwrap_or_else(|err| panic!("the `{name}` probe: {err}"))
}

/// Puts the cursor on the ground point `ground`, where core's `view` probe
/// draws it through the game's camera, and taps [`MOVE_TO`]: a click.
pub fn click_ground(harness: &mut UiHarness, ground: Vec2) {
    let args = Value::from_iter([("at", vec![ground.x, ground.y])]);
    let read = probe(harness, "view", args);
    let axis = |i: usize| read["screen"][i].as_f64().expect("a screen point") as f32;
    harness.harness_mut().set_cursor(axis(0), axis(1));
    harness.tap_action(MOVE_TO);
}

/// The centre of `shape`, a rect.
pub fn centre(shape: &PlaceShape) -> Vec2 {
    match shape {
        PlaceShape::Rect { min, size } => *min + *size * 0.5,
        other => panic!("a rect, not {other:?}"),
    }
}

/// Whether room `room`'s last spawn lives.
pub fn live(world: &World, room: &str) -> bool {
    world
        .resource::<RoomRegistry>()
        .live(room)
        .is_some_and(|instance| world.is_alive(instance))
}

/// Walks him to `to` as a click does, until the trip names `room_after`
/// and no change runs.
pub fn walk_until(harness: &mut UiHarness, to: Vec2, room_after: Option<&str>) {
    assert!(sexton::walk_to(harness.world_mut(), to));
    step_until(harness, 900, "the trip's change", |harness| {
        room(harness).as_deref() == room_after && !areas::changing(harness.world())
    });
}

/// Through the town's gate to the day's site, as the road takes him: its
/// hours on the clock and its supply paid.
pub fn to_site(harness: &mut UiHarness) {
    let gate = centre(&harness.world().resource::<Town>().gate);
    walk_until(harness, gate, Some(YARD));
}

/// Despawns the foes the day's site holds, so a test that stands there
/// meets its own alone.
pub fn quiet_site(harness: &mut UiHarness) {
    let world = harness.world_mut();
    let foes: Vec<Entity> = world
        .query::<(Entity, &Tags)>()
        .filter(|(_, tags)| tags.has("team.foe"))
        .map(|(foe, _)| foe)
        .collect();
    for foe in foes {
        world.despawn(foe);
    }
}

/// The live entity holding the save identity `id`, a room's object as
/// `<room>.<id>`.
pub fn find_named(world: &World, id: &str) -> Option<Entity> {
    let id = SaveId::authored(id);
    world
        .query::<(Entity, &Saved)>()
        .find(|(_, saved)| saved.id() == id)
        .map(|(entity, _)| entity)
}

/// Through the site's exit to the town.
pub fn home(harness: &mut UiHarness) {
    let exit = live_place(harness.world(), YARD, EXIT).expect("the site is live");
    walk_until(harness, centre(&exit), None);
}

/// Steps until `done` holds, at most `frames`; the frames it took.
pub fn step_until(
    harness: &mut UiHarness,
    frames: u32,
    what: &str,
    mut done: impl FnMut(&UiHarness) -> bool,
) -> u32 {
    for frame in 1..=frames {
        harness.step(1);
        if done(harness) {
            return frame;
        }
    }
    panic!("{what}: not within {frames} frames");
}

/// The run's clock.
pub fn sim_clock(harness: &UiHarness) -> &SimClock {
    harness.world().resource::<SimClock>()
}

/// The world time of `hour` on `day`, by the calendar the clock runs on,
/// counted from its own start, so no test spells a world millisecond.
pub fn time_at(harness: &UiHarness, day: u32, hour: f64) -> u64 {
    let calendar = sim_clock(harness).calendar_in_use();
    let start = calendar.read(calendar.start_ms());
    let day_ms = calendar.day_ms() as f64;
    let days = f64::from(day) - f64::from(start.day);
    let hours = (hour - start.hour) / f64::from(calendar.hours_per_day());
    (calendar.start_ms() as f64 + (days + hours) * day_ms).round() as u64
}

/// Skips the run's world time to `hour` on `day`, watching no one, as the
/// game's own skip does, then steps a frame, so the frame's systems have
/// read the hour.
pub fn skip_to(harness: &mut UiHarness, day: u32, hour: f64) {
    let until = time_at(harness, day, hour);
    pass_to(harness, until);
    harness.step(1);
}

/// The game's skip to `until`, watching no one: it reaches it.
pub fn pass_to(harness: &mut UiHarness, until: u64) {
    let skipped = spiral::pass(harness.world_mut(), until, &[]).expect("the skip runs");
    assert_eq!(
        (skipped.reached, skipped.reason),
        (until, SkipReason::Until)
    );
}

/// Puts him at `object`'s advert `advert`'s first place, in his reach of
/// it, and presses: the object's first advert that has room, stock and
/// its `when`.
pub fn press_at(harness: &mut UiHarness, object: Entity, advert: &str) {
    let world = harness.world();
    let spot = world
        .get::<SmartObject>(object)
        .and_then(|smart| smart.advert(advert))
        .expect("the advert")
        .spot(0);
    let at = world.get::<Transform>(object).expect("placed").position + spot;
    let sexton = player_entity(harness);
    teleport(harness.world_mut(), sexton, at);
    harness.step(2);
    harness.tap_action(INTERACT);
    harness.step(3);
}

/// The advert whose place he holds.
pub fn using(harness: &UiHarness) -> Option<String> {
    reservation_of(harness.world(), player_entity(harness)).map(|place| place.advert().to_owned())
}

/// `holder`'s simulated `stat` now.
pub fn value(harness: &UiHarness, holder: Entity, stat: &str) -> f64 {
    let now = sim_clock(harness).now();
    harness
        .world()
        .get::<SimState>(holder)
        .and_then(|state| state.value(stat, now))
        .unwrap_or_else(|| panic!("{holder:?} simulates `{stat}`"))
}

/// Whether `holder` carries `tag`.
pub fn tagged(harness: &UiHarness, holder: Entity, tag: &str) -> bool {
    harness
        .world()
        .get::<Tags>(holder)
        .is_some_and(|tags| tags.has(tag))
}

/// Skips `hours` world hours on from now, watching no one, and steps no
/// frame.
pub fn skip_hours(harness: &mut UiHarness, hours: f64) {
    let hour = (time_at(harness, 1, 8.0) - time_at(harness, 1, 7.0)) as f64;
    let until = sim_clock(harness).now() + (hours * hour).round() as u64;
    pass_to(harness, until);
}

/// His plain `stat`, as his `Stats` read it.
pub fn stat(harness: &UiHarness, stat: &str) -> f32 {
    let stats = harness.world().get::<Stats>(player_entity(harness));
    stats
        .and_then(|stats| stats.get(stat))
        .unwrap_or_else(|| panic!("he carries `{stat}`"))
}

/// A foe of `prefab` spawned `off` from him, gameplay's own as a room's
/// are, so it leaves with the run.
pub fn foe(harness: &mut UiHarness, prefab: &str, off: Vec2) -> Entity {
    let at = at(harness) + off;
    let world = harness.world_mut();
    let state_id = game::GAMEPLAY;
    world
        .prepare_prefab(prefab, at)
        .unwrap_or_else(|err| panic!("the `{prefab}` prefab: {err}"))
        .with((SceneEntity { state_id },))
        .spawn(world)
}

/// Gives `foe` `health` in place of its kind's, all of it.
pub fn hale(harness: &mut UiHarness, foe: Entity, health: f32) {
    let world = harness.world_mut();
    let stats = world.get_mut::<Stats>(foe).expect("its stats");
    stats.set_base(Stats::MAX_HEALTH, health);
    world.insert(foe, Health::new(health));
}

/// His health back to its full, so a test's hits have him to land on.
pub fn mend(harness: &mut UiHarness) {
    let sexton = player_entity(harness);
    let health = harness.world_mut().get_mut::<Health>(sexton);
    let health = health.expect("his health");
    health.heal(health.max());
}

/// Sets `holder`'s simulated `stat` to `to` by the sim's delta.
pub fn set_value(harness: &mut UiHarness, holder: Entity, stat: &str, to: f64) {
    let delta = to - value(harness, holder, stat);
    assert!(add_delta(harness.world_mut(), holder, stat, delta));
}

/// The town's district, the space its discord stands on.
pub fn district(harness: &UiHarness) -> Entity {
    spiral::district(harness.world()).expect("the town's district")
}

/// The district's discord now.
pub fn discord(harness: &UiHarness) -> f64 {
    spiral::discord(harness.world()).expect("the district's discord")
}

/// The centre of the town's place `place`.
pub fn town_place(harness: &UiHarness, place: &str) -> Vec2 {
    centre(&live_place(harness.world(), TOWN, place).expect("the town is live"))
}

/// A person who stands where they are put: the `person` prefab at the
/// town's place `place`, gameplay's own and no room's, its mind taken
/// off, so the sim alone moves it. Unsaved, it is no townsperson: nothing
/// rolls it a name or a post, and nothing answers its stages.
pub fn bystander(harness: &mut UiHarness, place: &str) -> Entity {
    let at = town_place(harness, place);
    bystander_at(harness, at)
}

/// [`bystander`], at the town's point `at`.
pub fn bystander_at(harness: &mut UiHarness, at: Vec2) -> Entity {
    let world = harness.world_mut();
    let state_id = game::GAMEPLAY;
    let person = world
        .prepare_prefab("person", at)
        .expect("the person's prefab")
        .with((SceneEntity { state_id },))
        .spawn(world);
    world.remove_component::<Mind>(person);
    person
}

/// Puts `body` at the town's place `place`.
pub fn put(harness: &mut UiHarness, body: Entity, place: &str) {
    let at = town_place(harness, place);
    teleport(harness.world_mut(), body, at);
}

/// `holder`'s plain `stat`, as its `Stats` mirror it.
pub fn mirrored(harness: &UiHarness, holder: Entity, stat: &str) -> f32 {
    let stats = harness.world().get::<Stats>(holder);
    stats
        .and_then(|stats| stats.get(stat))
        .unwrap_or_else(|| panic!("{holder:?} carries `{stat}`"))
}

/// Ticks the run's world time to `until` exactly: ten steps a frame, one
/// a frame for the last of it.
pub fn tick_to(harness: &mut UiHarness, until: u64) {
    let step = sim_clock(harness).step_ms();
    SimClock::set_speed(harness.world_mut(), 10.0);
    while sim_clock(harness).now() < until {
        if until - sim_clock(harness).now() <= 40 * step {
            SimClock::set_speed(harness.world_mut(), 1.0);
        }
        harness.step(1);
    }
    SimClock::set_speed(harness.world_mut(), 1.0);
    assert_eq!(sim_clock(harness).now(), until);
}

/// Takes `post` from everyone who holds it, their priority for its job
/// with it, so no one works it: how many held it.
pub fn unpost(harness: &mut UiHarness, post: &str) -> usize {
    let holders: Vec<Entity> = townspeople(harness.world())
        .into_iter()
        .map(|(_, person)| person)
        .filter(|&person| {
            let rolled = harness.world().get::<Townsperson>(person);
            rolled.is_some_and(|rolled| rolled.post.as_deref() == Some(post))
        })
        .collect();
    for &person in &holders {
        let world = harness.world_mut();
        world.get_mut::<Townsperson>(person).expect("rolled").post = None;
        assert!(set_priority(world, person, post, Priority::Never));
    }
    holders.len()
}

/// A living townsperson who holds `post`, the first in save order: their
/// save ID and entity.
pub fn holder_of(harness: &UiHarness, post: &str) -> (u64, Entity) {
    let world = harness.world();
    let mut people = townspeople(world).into_iter();
    let holds = |person: Entity| {
        let rolled = world.get::<Townsperson>(person);
        rolled.is_some_and(|rolled| rolled.post.as_deref() == Some(post))
    };
    let found = people.find(|&(_, person)| holds(person));
    found.unwrap_or_else(|| panic!("someone holds the post `{post}`"))
}

/// The entity saved as `id` that carries `tag`.
pub fn saved_as(harness: &UiHarness, id: u64, tag: &str) -> Option<Entity> {
    let mut saved = harness.world().query::<(Entity, &Saved, &Tags)>();
    let found = saved.find(|(_, saved, tags)| saved.id().0 == id && tags.has(tag));
    found.map(|(entity, ..)| entity)
}

/// The Sexton's food and rest back to full, by the sim's delta: his meals
/// and his sleep, where a test passes hours he would not live idle.
pub fn keep(harness: &mut UiHarness) {
    let sexton = player_entity(harness);
    set_value(harness, sexton, "food", 1.0);
    set_value(harness, sexton, "rest", 1.0);
}
