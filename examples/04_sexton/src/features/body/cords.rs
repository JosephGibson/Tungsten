//! The cords of the body's page: a slack one from each slip to a brass pin on
//! the part it names, and what else of the page is drawn in lines, a gauge's
//! ticks ([`ticks`]) and the light that crosses a print ([`light`]).

use tungsten::core::assets::SpriteAssetId;
use tungsten::core::ui::{Anchor, LayoutStyle, Sizing, UiTree, UiVertex, WidgetId};
use tungsten::core::{AssetRegistry, Vec2, World};

use crate::features::notebook::tracery::Ink;

/// Where each slot's pin is on the page, in the slots' order.
pub const PINS: [Vec2; 6] = [
    Vec2::new(563.0, 229.0),
    Vec2::new(557.0, 281.0),
    Vec2::new(525.0, 340.0),
    Vec2::new(641.0, 326.0),
    Vec2::new(546.0, 517.0),
    Vec2::new(595.0, 523.0),
];
/// A pin's picture, and lit.
const PIN: [&str; 2] = ["ui_pin", "ui_pin_lit"];
const PIN_SIZE: Vec2 = Vec2::splat(13.0);
/// How far a cord hangs under its lower end, where across it bends, and how
/// many straight parts it is drawn in.
const SLACK: f32 = 14.0;
const BENDS: [f32; 2] = [0.36, 0.66];
const PARTS: u8 = 24;
/// Its edge, its width at rest and chosen, and their colours.
const EDGE: (f32, [u8; 3]) = (3.6, [0x04, 0x04, 0x04]);
const REST: (f32, [u8; 3]) = (1.7, [0x5d, 0x4f, 0x39]);
const BAD: (f32, [u8; 3]) = (1.7, [0x7a, 0x2c, 0x1c]);
const OPEN: (f32, [u8; 3]) = (2.0, [0xd9, 0xc0, 0x70]);

/// How a cord looks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Rest,
    Bad,
    Open,
}

/// Where a cord leaves its slip, `None` while that is scrolled out of view,
/// and how it looks.
pub type End = (Option<Vec2>, Tone);

/// The cords' nodes, in the page's mount.
#[derive(Debug, Clone, Default)]
pub struct Cords {
    mount: Option<WidgetId>,
    mesh: Option<WidgetId>,
    pins: Vec<WidgetId>,
    drawn: [End; 6],
}

impl Cords {
    /// Hangs them in `mount`, a node just built.
    pub fn mount(&mut self, mount: WidgetId) {
        *self = Self {
            mount: Some(mount),
            ..Self::default()
        };
    }

    /// The mesh they are drawn in, once it stands.
    #[must_use]
    pub fn mesh(&self) -> Option<WidgetId> {
        self.mesh
    }

    /// The slots' pins, once they stand.
    #[must_use]
    pub fn pins(&self) -> &[WidgetId] {
        &self.pins
    }

    /// What was last drawn.
    #[must_use]
    pub fn drawn(&self) -> &[End; 6] {
        &self.drawn
    }

    /// Draws them from `ends`, when those are not what stands.
    pub fn hang(&mut self, world: &mut World, ends: [End; 6]) {
        let sprites = world.resource_mut::<AssetRegistry>();
        let pin = PIN.map(|name| sprites.intern_sprite(name));
        let tree = world.resource_mut::<UiTree>();
        let Some(mount) = self.mount.filter(|mount| tree.contains(*mount)) else {
            return;
        };
        let Some(size) = tree.rect(mount).map(|rect| rect.size()) else {
            return;
        };
        let fresh = self.mesh.is_none();
        let mesh = *self.mesh.get_or_insert_with(|| {
            tree.set_hit_testable(mount, false);
            cover(tree, mount)
        });
        if fresh {
            self.pins = PINS.map(|at| stand(tree, mount, pin[0], at)).to_vec();
        } else if self.drawn == ends {
            return;
        }
        for (&at, (_, tone)) in self.pins.iter().zip(ends) {
            tree.set_image(at, pin[usize::from(tone == Tone::Open)], PIN_SIZE);
        }
        let mut order: Vec<usize> = (0..ends.len()).collect();
        // The chosen one lies over the rest.
        order.sort_by_key(|&slot| ends[slot].1 == Tone::Open);
        let mut ink = Ink::new(size);
        for slot in order {
            if let (Some(from), tone) = ends[slot] {
                let path = path(from, PINS[slot]);
                let (wide, color) = match tone {
                    Tone::Rest => REST,
                    Tone::Bad => BAD,
                    Tone::Open => OPEN,
                };
                ink.line(&path, EDGE.0, EDGE.1, 1.0);
                ink.line(&path, wide, color, 1.0);
            }
        }
        tree.set_mesh(mesh, &ink.triangles);
        self.drawn = ends;
    }
}

/// A clear mesh over all of `mount`, which takes no press.
pub fn cover(tree: &mut UiTree, mount: WidgetId) -> WidgetId {
    let all = Sizing::Percent(100.0);
    let whole = LayoutStyle::default()
        .anchored(Anchor::TopStart, Vec2::ZERO)
        .with_size(all, all);
    let mesh = tree.mesh(mount, whole);
    tree.set_look(mesh, Some("clear"));
    tree.set_hit_testable(mesh, false);
    mesh
}

/// A pin round `at`.
fn stand(tree: &mut UiTree, mount: WidgetId, pin: SpriteAssetId, at: Vec2) -> WidgetId {
    let min = at - (PIN_SIZE - 1.0) / 2.0;
    let place = LayoutStyle::default().anchored(Anchor::TopStart, min);
    let pin = tree.image(mount, pin, PIN_SIZE, place);
    tree.set_hit_testable(pin, false);
    pin
}

/// A cord's way from its slip to its pin.
fn path(from: Vec2, to: Vec2) -> Vec<Vec2> {
    let low = from.y.max(to.y) + SLACK;
    let [near, far] = BENDS.map(|share| Vec2::new(from.x + (to.x - from.x) * share, low));
    let at = |part: u8| {
        let t = f32::from(part) / f32::from(PARTS);
        let left = 1.0 - t;
        from * left.powi(3)
            + near * (3.0 * left * left * t)
            + far * (3.0 * left * t * t)
            + to * t.powi(3)
    };
    (0..=PARTS).map(at).collect()
}

/// A gauge's ticks in a box of `size`, 4 units on and 2 off, as far as
/// `share` of it; well, or `bad`.
#[must_use]
pub fn ticks(size: Vec2, share: f32, bad: bool) -> Vec<UiVertex> {
    let color = [[0x63, 0x9b, 0x69], [0xff, 0xb8, 0x4a]][usize::from(bad)];
    let mut ink = Ink::new(size);
    let (from, to) = (1.0, 1.0 + (size.x - 2.0) * share.clamp(0.0, 1.0));
    let mut x = from;
    while x < to {
        let max = Vec2::new((x + 4.0).min(to), size.y - 1.0);
        ink.quad(Vec2::new(x, 1.0), max, color, [1.0, 1.0]);
        x += 6.0;
    }
    ink.triangles
}

/// The line of light `share` of its way down a print of `size`: a glow that
/// ends in a bright edge.
#[must_use]
pub fn light(size: Vec2, share: f32) -> Vec<UiVertex> {
    const HIGH: f32 = 36.0;
    let (top, lit) = (
        -HIGH + (size.y + HIGH) * share,
        ((1.0 - share) / 0.15).min(1.0),
    );
    let mut ink = Ink::new(size);
    let mut band = |from: f32, to: f32, color: [u8; 3], [a, b]: [f32; 2]| {
        let [y, end] = [from, to].map(|at| top + HIGH * at);
        ink.quad(
            Vec2::new(0.0, y),
            Vec2::new(size.x, end),
            color,
            [a * lit, b * lit],
        );
    };
    band(0.0, 0.92, [0x5c, 0x94, 0x63], [0.0, 0.27]);
    band(0.92, 0.97, [0xcd, 0xee, 0xbf], [0.27, 1.0]);
    band(0.97, 1.0, [0xcd, 0xee, 0xbf], [1.0, 0.0]);
    ink.triangles
}
