//! What the screens' look (`tools/ui.md`) asks and no file of theirs can
//! say: one device drives a screen at a time, the pointer is drawn while the
//! mouse does, and paper moves under it. The files are in `assets/ui/`.

use tungsten::Plugin;
use tungsten::core::ui::{InputDevice, PointerSprite, UiRouter, UiTrack, UiTree, WidgetId};
use tungsten::core::{
    AssetRegistry, InputState, ScaleFactor, Schedule, Stage, Vec2, World, system,
};

use crate::game::GAMEPLAY;
use crate::shell;

/// [`point`]'s name in the schedule.
pub const POINT: &str = "look_point";
/// [`lean`]'s name in the schedule.
pub const LEAN: &str = "look_lean";

/// The clear picture that stands in for the pointer while it is gone, so
/// the system's own stays hidden with it.
const GONE: &str = "ui_pointer_none";

/// How far paper moves to the right under the pointer, in UI units, by the
/// first word of its look.
const LEANS: [(&str, f32); 3] = [("menu", 4.0), ("slip", 4.0), ("entry", 3.0)];
/// A look of paper that is picked, and so glass, which stays.
const PICKED: &str = "_open";
/// The real seconds it takes.
const LEAN_SECS: f32 = 0.1;

/// The pointer as `tungsten.json` sets it, and gone.
struct Pointers {
    shown: PointerSprite,
    gone: PointerSprite,
}

/// The paper that has moved under the pointer.
#[derive(Default)]
struct Leaning(Option<WidgetId>);

/// Has one device drive the UI at a time, and adds [`point`] and [`lean`].
pub struct LookPlugin;

impl Plugin for LookPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        let settings = world.resource_mut::<UiRouter>().settings_mut();
        settings.pointer_drives = true;
        world.insert_resource(Leaning::default());
        schedule.add(Stage::Update, system(LEAN, lean));
        let Some(shown) = world.resource::<UiTree>().pointer_sprite() else {
            return;
        };
        let gone = world.resource_mut::<AssetRegistry>().intern_sprite(GONE);
        let gone = PointerSprite::new(gone, Vec2::ONE, Vec2::ZERO);
        world.insert_resource(Pointers { shown, gone });
        schedule.add(Stage::Update, system(POINT, point));
    }
}

/// `look_point`, each frame: draws the pointer while the mouse drives, and
/// in the running world while the keys do too, since the gun shoots at it.
pub fn point(world: &mut World) {
    let shown = match world.resource::<UiRouter>().last_device() {
        InputDevice::Pointer => true,
        InputDevice::Keyboard => shell::top(world) == Some(GAMEPLAY),
        _ => false,
    };
    let pointers = world.resource::<Pointers>();
    let sprite = [pointers.gone, pointers.shown][usize::from(shown)];
    let tree = world.resource_mut::<UiTree>();
    if tree.pointer_sprite() != Some(sprite) {
        tree.set_pointer_sprite(Some(sprite));
    }
    if !tree.pointer_sprite_shown() {
        tree.show_pointer_sprite(true);
    }
}

/// `look_lean`, each frame: moves the paper under the pointer to the right,
/// and back once the pointer leaves it or presses it, but never off the
/// pointer, since what is pressed moves with it.
pub fn lean(world: &mut World) {
    let pointer = world.resource::<InputState>().cursor_position();
    let (x, y) = pointer.unwrap_or_default();
    let at = Vec2::new(x, y) / world.resource::<ScaleFactor>().get();
    let last = world.resource::<Leaning>().0;
    let tree = world.resource_mut::<UiTree>();
    // Whether the pointer would be on `id` if that lay `by` from its place.
    let under = |tree: &UiTree, id: WidgetId, by: f32| {
        let moved = tree.translation(id).unwrap_or_default().x;
        let hit = tree.hit_test(at + Vec2::X * (moved - by));
        std::iter::successors(hit, |&on| tree.parent(on)).any(|on| on == id)
    };
    let next = tree.hovered().filter(|&id| {
        let Some(by) = tree.look(id).and_then(lean_of) else {
            return false;
        };
        let pressed = tree.pressed() == Some(id);
        let stays = if last == Some(id) {
            !pressed || !under(tree, id, 0.0)
        } else {
            !pressed && under(tree, id, by + 1.0)
        };
        stays && tree.enabled(id)
    });
    if next == last {
        return;
    }
    if let Some(id) = last {
        // Its place holds the pointer, which has just left it: at once.
        let left = tree.hovered() != Some(id) && under(tree, id, 0.0);
        let from = tree.translation(id).filter(|_| !left).unwrap_or_default();
        tree.animate(id, UiTrack::translation(from, Vec2::ZERO, LEAN_SECS));
    }
    if let Some(id) = next {
        let from = tree.translation(id).unwrap_or_default();
        let by = tree.look(id).and_then(lean_of).unwrap_or_default();
        tree.animate(id, UiTrack::translation(from, Vec2::X * by, LEAN_SECS));
    }
    world.resource_mut::<Leaning>().0 = next;
}

/// How far paper in `look` moves; `None` for what is no paper, or picked.
fn lean_of(look: &str) -> Option<f32> {
    let paper = |&&(name, _): &&(&str, f32)| look.split('_').next() == Some(name);
    let (_, by) = LEANS
        .iter()
        .find(paper)
        .filter(|_| !look.ends_with(PICKED))?;
    Some(*by)
}
