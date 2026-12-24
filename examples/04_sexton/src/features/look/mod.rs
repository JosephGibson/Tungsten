//! What the screens' look (`tools/ui.md`) asks and no file of theirs can
//! say: one device drives a screen at a time, the pointer is drawn while the
//! mouse does, paper moves under it, he breathes and the candles burn. The
//! files are in `assets/ui/`.

use tungsten::Plugin;
use tungsten::core::assets::SpriteAssetId;
use tungsten::core::ui::{
    InputDevice, PointerSprite, UiBindings, UiRouter, UiTrack, UiTree, WidgetId,
};
use tungsten::core::{
    AssetRegistry, InputState, ScaleFactor, Schedule, Stage, Time, Vec2, World, system,
};

use crate::game::{GAMEPLAY, difficulty_note};
use crate::shell::{self, Difficulty};

/// [`point`]'s name in the schedule.
pub const POINT: &str = "look_point";
/// [`lean`]'s name in the schedule.
pub const LEAN: &str = "look_lean";
/// [`burn`]'s name in the schedule.
pub const BURN: &str = "look_burn";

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

/// His frames as he breathes, a flame's as it burns, and a flame's light:
/// the pictures that turn by a clock wherever a screen's file puts them.
const HIM: [&str; 4] = ["ui_him_0", "ui_him_1", "ui_him_2", "ui_him_3"];
const FLAME: [&str; 6] = [
    "ui_flame_0",
    "ui_flame_1",
    "ui_flame_2",
    "ui_flame_3",
    "ui_flame_4",
    "ui_flame_5",
];
const HALO: &str = "ui_halo";
/// The real seconds of a turn of each, and how far into its own the next
/// candle of a screen is, its flame ahead and its light behind.
const HIM_SECS: f64 = 1.12;
const FLAME_SECS: (f64, f64) = (0.78, 0.23);
const HALO_SECS: (f64, f64) = (1.9, -0.31);
/// How bright a flame's light is at a share of its turn; it goes from one to
/// the next in [`FLICKERS`] steps.
const FLICKER: [(f64, f64); 5] = [
    (0.0, 1.0),
    (0.35, 0.78),
    (0.6, 0.95),
    (0.8, 0.7),
    (1.0, 1.0),
];
const FLICKERS: f64 = 5.0;

/// The pointer as `tungsten.json` sets it, and gone.
struct Pointers {
    shown: PointerSprite,
    gone: PointerSprite,
}

/// The paper that has moved under the pointer.
#[derive(Default)]
struct Leaning(Option<WidgetId>);

/// The pictures that turn, by their sprites.
struct Turning {
    him: [SpriteAssetId; 4],
    flame: [SpriteAssetId; 6],
    halo: SpriteAssetId,
}

/// Has one device drive the UI at a time, gives the title the health of each
/// difficulty (`easy_note`, `normal_note`, `hard_note`), and adds [`point`],
/// [`lean`] and [`burn`].
pub struct LookPlugin;

impl Plugin for LookPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        let settings = world.resource_mut::<UiRouter>().settings_mut();
        settings.pointer_drives = true;
        UiBindings::of(world)
            .text("easy_note", |_| difficulty_note(Difficulty::Easy))
            .text("normal_note", |_| difficulty_note(Difficulty::Normal))
            .text("hard_note", |_| difficulty_note(Difficulty::Hard));
        world.insert_resource(Leaning::default());
        schedule.add(Stage::Update, system(LEAN, lean));
        let sprites = world.resource_mut::<AssetRegistry>();
        let turning = Turning {
            him: HIM.map(|name| sprites.intern_sprite(name)),
            flame: FLAME.map(|name| sprites.intern_sprite(name)),
            halo: sprites.intern_sprite(HALO),
        };
        world.insert_resource(turning);
        schedule.add(Stage::Update, system(BURN, burn));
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

/// `look_burn`, each frame: has him breathe and the candles burn by the real
/// clock, wherever a screen's file puts their pictures.
pub fn burn(world: &mut World) {
    let now = world.resource::<Time>().real_elapsed();
    let turning = world.resource::<Turning>();
    let (him, flame, halo) = (turning.him, turning.flame, turning.halo);
    let sprites = world.resource::<AssetRegistry>();
    let size = |id| {
        sprites
            .sprite_size(id)
            .map(|(x, y)| Vec2::new(x as f32, y as f32))
    };
    let (Some(him_size), Some(flame_size)) = (size(him[0]), size(flame[0])) else {
        return;
    };
    let him_now = him[frame(now / HIM_SECS, him.len())];
    let tree = world.resource_mut::<UiTree>();
    let mut left = tree.roots().to_vec();
    let (mut flames, mut halos) = (0.0, 0.0);
    while let Some(id) = left.pop() {
        left.extend(tree.children(id).iter().rev());
        let Some(sprite) = tree.image_sprite(id) else {
            continue;
        };
        if him.contains(&sprite) {
            tree.set_image(id, him_now, him_size);
        } else if flame.contains(&sprite) {
            let turns = (now + flames * FLAME_SECS.1) / FLAME_SECS.0;
            tree.set_image(id, flame[frame(turns, flame.len())], flame_size);
            flames += 1.0;
        } else if sprite == halo {
            let lit = flicker((now + halos * HALO_SECS.1) / HALO_SECS.0);
            tree.set_image_tint(id, [255, 255, 255, (lit * 255.0) as u8]);
            halos += 1.0;
        }
    }
}

/// Which of `count` frames shows after `turns` of their clock.
fn frame(turns: f64, count: usize) -> usize {
    (turns.rem_euclid(1.0) * count as f64) as usize % count
}

/// How bright a flame's light is after `turns` of its clock, from 0 to 1.
fn flicker(turns: f64) -> f64 {
    let share = turns.rem_euclid(1.0);
    let next = FLICKER.iter().position(|&(at, _)| at > share).unwrap_or(1);
    let ((from, was), (to, is)) = (FLICKER[next - 1], FLICKER[next]);
    let part = ((share - from) / (to - from) * FLICKERS).floor() / FLICKERS;
    was + (is - was) * part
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
