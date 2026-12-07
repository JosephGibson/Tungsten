//! What the level editor draws in the world, so a click's effect shows
//! before it: each live room's bounds and ID, the current room's cell grid,
//! a marker at every object's spawn point (an object a generator made in
//! its own hue), its places, a box about the object or place under the
//! cursor and about the pick with their IDs, a drag's preview, a stroke's
//! cells, a mark's point or area, and the tool's ghost at the cursor's
//! cell. Lines go through `DebugDraw` and
//! IDs through `WorldLabels`.
//!
//! It draws what the view holds: a grid line and an object's marker
//! outside it are skipped, so a room of thousands of objects costs what is
//! on screen.
//!
//! The debug draw draws each ground point at its view point (redo 8.3):
//! a cell or an area is its diamond under the isometric view, lifted by
//! its floor through [`Projection::raise`]; the grid, a stroke, a mark and
//! the ghost go on the cursor's floor, a marker and a place on their own.
//! An object's box stands upright in the view, its sides drawn through
//! `to_ground`, and a label anchors at the ground point of its view point.

use glam::Vec2;
use tungsten_core::assets::{CompiledPlace, PlaceShape, RoomRegistry};
use tungsten_core::text::TextOutline;
use tungsten_core::{CameraState, DebugDraw, World, WorldLabel, WorldLabels};

use super::{LevelEditor, Live, Projection, Tool, object_box, prefab_size};
use crate::app::WindowSize;
use crate::tilemap_extract::FloorView;

/// The overlay's colours, linear RGBA.
const BOUNDS: [f32; 4] = [0.55, 0.55, 0.62, 0.9];
/// Faint: the blend is in linear light, where a low alpha reads heavy.
const GRID: [f32; 4] = [1.0, 1.0, 1.0, 0.035];
const AUTHORED: [f32; 4] = [0.3, 0.8, 0.95, 1.0];
const GENERATED: [f32; 4] = [0.72, 0.6, 1.0, 1.0];
const PLACE: [f32; 4] = [0.35, 0.85, 0.45, 0.9];
const HOVER: [f32; 4] = [1.0, 1.0, 1.0, 0.55];
const SELECTED: [f32; 4] = [0.95, 0.85, 0.3, 1.0];
const PREVIEW: [f32; 4] = [0.96, 0.6, 0.25, 1.0];
const ERASING: [f32; 4] = [0.95, 0.3, 0.3, 1.0];

/// The labels' colours, sRGB: a room's ID, the hovered object's and the
/// pick's, and the outline under each.
const ROOM_LABEL: [u8; 4] = [200, 200, 210, 255];
const HOVER_LABEL: [u8; 4] = [235, 235, 235, 255];
const PICK_LABEL: [u8; 4] = [250, 235, 150, 255];
const LABEL_OUTLINE: [u8; 4] = [0, 0, 0, 220];
/// The labels' size, in UI units.
const LABEL_SIZE: f32 = 12.0;

/// The smallest cell, in screen pixels, the grid is drawn at: below it the
/// lines would fill the room.
pub(super) const GRID_MIN_CELL: f32 = 6.0;
/// How far outside the view, in screen pixels, an object's spawn point may
/// lie and still be drawn: its box reaches in from there.
const CULL_MARGIN: f32 = 256.0;

/// One overlay mark, gathered before the `DebugDraw` is borrowed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Mark {
    Aabb(Vec2, Vec2, [f32; 4]),
    Circle(Vec2, f32, [f32; 4]),
    Line(Vec2, Vec2, [f32; 4]),
}

/// A label: its text, the world point its bottom-left sits on, its colour.
type Label = (String, Vec2, [u8; 4], Side);

/// Where a label sits against its point: a room's and the pick's over it,
/// the hovered entry's under its box, so the two never share a line when
/// the cursor is over the pick's neighbour in the same cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Over,
    Under,
}

/// The frame's overlay: its marks and its labels, in draw order.
#[derive(Debug, Default)]
pub(super) struct Overlay {
    pub(super) marks: Vec<Mark>,
    pub(super) labels: Vec<Label>,
}

/// Queues the overlay on the World's `DebugDraw` and `WorldLabels`.
pub(super) fn draw(editor: &LevelEditor, world: &mut World, rooms: &[Live], camera: CameraState) {
    let overlay = gather(editor, world, rooms, camera);
    if let Some(debug) = world.get_resource_mut::<DebugDraw>() {
        for mark in overlay.marks {
            match mark {
                Mark::Aabb(min, max, color) => debug.draw_aabb(min, max, color, 1.0),
                Mark::Circle(centre, radius, color) => {
                    debug.draw_circle(centre, radius, color, 1.0);
                }
                Mark::Line(a, b, color) => debug.draw_line(a, b, color, 1.0),
            }
        }
    }
    if let Some(labels) = world.get_resource_mut::<WorldLabels>() {
        for (text, anchor, color, side) in overlay.labels {
            let (pivot, offset) = match side {
                Side::Over => (Vec2::new(0.0, 1.0), Vec2::new(0.0, -2.0)),
                Side::Under => (Vec2::ZERO, Vec2::new(0.0, 2.0)),
            };
            labels.push(
                WorldLabel::new(text, anchor, editor.font_id.clone(), LABEL_SIZE)
                    .with_pivot(pivot)
                    .with_offset(offset)
                    .with_color(color)
                    .with_outline(TextOutline::new(LABEL_OUTLINE, 1.0)),
            );
        }
    }
}

/// What the overlay shows this frame.
pub(super) fn gather(
    editor: &LevelEditor,
    world: &World,
    rooms: &[Live],
    camera: CameraState,
) -> Overlay {
    let mut overlay = Overlay::default();
    let Some(registry) = world.get_resource::<RoomRegistry>() else {
        return overlay;
    };
    let zoom = camera.zoom.max(f32::EPSILON);
    let window = world
        .get_resource::<WindowSize>()
        .map_or(Vec2::new(1280.0, 720.0), |size| {
            Vec2::new(size.width as f32, size.height as f32)
        });
    // The view in its own pixels; the editor's camera is unrotated.
    let view = (camera.position, camera.position + window / zoom);
    let reach = CULL_MARGIN / zoom;
    // Whether view point `at` is in the view.
    let in_view = |at: Vec2| {
        at.x >= view.0.x - reach
            && at.y >= view.0.y - reach
            && at.x <= view.1.x + reach
            && at.y <= view.1.y + reach
    };
    let radius = 3.0 / zoom;
    let projection = Projection::of(world);
    // A label's anchor: the ground point drawn at view point `at`.
    let anchor = |at: Vec2| projection.orientation.to_ground(at);
    // What the view hides is neither drawn nor picked: a floor above the
    // editor's focus under `above: hide`.
    let floors = FloorView::of(world);
    let floors = floors.as_ref();
    let hides = |floor: i8| floors.is_some_and(|view| view.hides_all(floor));
    let current = editor.current.as_deref();
    let picked =
        |room: &str, id: &str| current == Some(room) && editor.selection.as_deref() == Some(id);
    // No hover while a drag is under way: the cursor is the drag's.
    let hovered = |room: &str, id: &str| {
        !editor.over_window
            && editor.drag.is_none()
            && (editor.hover.as_ref()).is_some_and(|(over, object)| over == room && object == id)
    };
    let Overlay { marks, labels } = &mut overlay;
    for live in rooms {
        let Some(document) = registry.room(&live.id) else {
            continue;
        };
        if editor.grid && current == Some(live.id.as_str()) {
            grid(marks, live, view, zoom, projection, editor.plane);
        }
        marks.push(Mark::Aabb(live.origin, live.origin + live.size, BOUNDS));
        labels.push((live.id.clone(), live.origin, ROOM_LABEL, Side::Over));
        for object in &document.objects {
            let ground = live.origin + Vec2::from(object.at) * live.cell;
            let marker = projection.view(ground, object.floor);
            if !in_view(marker) || hides(object.floor) {
                continue;
            }
            let hue = if object.generator.is_some() {
                GENERATED
            } else {
                AUTHORED
            };
            let lifted = ground + projection.raise(object.floor);
            marks.push(Mark::Aabb(
                lifted - Vec2::splat(radius),
                lifted + Vec2::splat(radius),
                hue,
            ));
            if picked(&live.id, &object.id) {
                let (min, size) = object_box(world, &live.id, &object.id, marker, camera, floors);
                upright(marks, projection, min, min + size, SELECTED);
                labels.push((object.id.clone(), anchor(min), PICK_LABEL, Side::Over));
                if let Some(drag) = &editor.drag {
                    let by = projection
                        .orientation
                        .to_view(Vec2::from(drag.by) * live.cell);
                    upright(marks, projection, min + by, min + size + by, PREVIEW);
                }
            } else if hovered(&live.id, &object.id) {
                let (min, size) = object_box(world, &live.id, &object.id, marker, camera, floors);
                upright(marks, projection, min, min + size, HOVER);
                let under = Vec2::new(min.x, min.y + size.y);
                labels.push((object.id.clone(), anchor(under), HOVER_LABEL, Side::Under));
            }
        }
        if let Some(stroke) = (editor.stroke.as_ref()).filter(|stroke| stroke.room == live.id) {
            let hue = if stroke.erase { ERASING } else { PREVIEW };
            let raise = projection.raise(stroke.floor);
            let cell = |col: u32, row: u32| {
                live.origin + Vec2::new(col as f32, row as f32) * live.cell + raise
            };
            if stroke.rect {
                let [col, row, width, height] = stroke.bounds();
                marks.push(Mark::Aabb(
                    cell(col, row),
                    cell(col + width, row + height),
                    hue,
                ));
            } else {
                for &[col, row] in &stroke.cells {
                    marks.push(Mark::Aabb(cell(col, row), cell(col + 1, row + 1), hue));
                }
            }
        }
        if let Some(mark) = (editor.mark.as_ref()).filter(|mark| mark.room == live.id) {
            let [col, row, width, height] = mark.bounds();
            let min = live.origin
                + Vec2::new(col as f32, row as f32) * live.cell
                + projection.raise(mark.floor);
            let size = Vec2::new(width as f32, height as f32) * live.cell;
            marks.push(Mark::Aabb(min, min + size, PLACE));
        }
        if let Some(compiled) = registry.compiled(&live.id) {
            for (id, place) in &compiled.places {
                if hides(place.floor) {
                    continue;
                }
                // On its floor's plane.
                let origin = live.origin + projection.raise(place.floor);
                place_marks(marks, origin, place, radius);
                // A point's box is its marker's; a route has none.
                let (min, size) = match &place.shape {
                    PlaceShape::Point(point) => (
                        origin + *point - Vec2::splat(radius * 2.0),
                        Vec2::splat(radius * 4.0),
                    ),
                    PlaceShape::Rect { min, size } => (origin + *min, *size),
                    _ => continue,
                };
                // Its labels over and under the box the view draws.
                let (top, bottom) = {
                    let (low, high) = (projection.orientation).view_rect(min, min + size);
                    (anchor(low), anchor(Vec2::new(low.x, high.y)))
                };
                if picked(&live.id, id) {
                    marks.push(Mark::Aabb(min, min + size, SELECTED));
                    labels.push((id.clone(), top, PICK_LABEL, Side::Over));
                    if let Some(drag) = &editor.drag {
                        let by = Vec2::from(drag.by) * live.cell;
                        marks.push(Mark::Aabb(min + by, min + size + by, PREVIEW));
                    }
                } else if hovered(&live.id, id) {
                    marks.push(Mark::Aabb(min, min + size, HOVER));
                    labels.push((id.clone(), bottom, HOVER_LABEL, Side::Under));
                }
            }
        }
        ghost(marks, editor, world, live, projection);
    }
    overlay
}

/// A box upright in the view from view point `min` to `max`: an AABB in
/// the plain view, else its four sides through `to_ground`, so the debug
/// draw, which draws each ground point at its view point, draws the
/// rectangle.
fn upright(marks: &mut Vec<Mark>, projection: Projection, min: Vec2, max: Vec2, color: [f32; 4]) {
    let orientation = projection.orientation;
    if !orientation.is_isometric() {
        marks.push(Mark::Aabb(min, max, color));
        return;
    }
    let corners = [min, Vec2::new(max.x, min.y), max, Vec2::new(min.x, max.y)]
        .map(|corner| orientation.to_ground(corner));
    for (i, &corner) in corners.iter().enumerate() {
        marks.push(Mark::Line(corner, corners[(i + 1) % corners.len()], color));
    }
}

/// The current room's cell lines inside the view on floor `floor`'s
/// plane, while a cell is at least [`GRID_MIN_CELL`] screen pixels.
fn grid(
    marks: &mut Vec<Mark>,
    live: &Live,
    view: (Vec2, Vec2),
    zoom: f32,
    projection: Projection,
    floor: i8,
) {
    if live.cell.min_element() * zoom < GRID_MIN_CELL {
        return;
    }
    // The ground the view shows on the floor's plane: the view lowered by
    // its lift, through `to_ground`.
    let lift = Vec2::new(0.0, projection.lift(floor));
    let shown = (projection.orientation).ground_rect(view.0 + lift, view.1 + lift);
    let min = live.origin.max(shown.0);
    let max = (live.origin + live.size).min(shown.1);
    if min.x >= max.x || min.y >= max.y {
        return;
    }
    let first = ((min - live.origin) / live.cell).ceil();
    let last = ((max - live.origin) / live.cell).floor();
    // The room's own edges are its bounds' lines.
    let columns = (live.size.x / live.cell.x) as i64;
    let rows = (live.size.y / live.cell.y) as i64;
    let raise = projection.raise(floor);
    for col in (first.x as i64).max(1)..=(last.x as i64).min(columns - 1) {
        let x = live.origin.x + col as f32 * live.cell.x;
        marks.push(Mark::Line(
            Vec2::new(x, min.y) + raise,
            Vec2::new(x, max.y) + raise,
            GRID,
        ));
    }
    for row in (first.y as i64).max(1)..=(last.y as i64).min(rows - 1) {
        let y = live.origin.y + row as f32 * live.cell.y;
        marks.push(Mark::Line(
            Vec2::new(min.x, y) + raise,
            Vec2::new(max.x, y) + raise,
            GRID,
        ));
    }
}

/// What the tool will do at the cursor's cell in `live`, on the cursor's
/// floor: Place's prefab as its sprite's box from the cell's top-left, the
/// cell itself under the isometric view, where the sprite stands up from
/// it; Paint's and Erase's cell before a stroke starts, and the
/// eyedropper's cell.
fn ghost(
    marks: &mut Vec<Mark>,
    editor: &LevelEditor,
    world: &World,
    live: &Live,
    projection: Projection,
) {
    let Some((room, [col, row])) = &editor.cursor else {
        return;
    };
    if *room != live.id
        || editor.over_window
        || editor.drag.is_some()
        || editor.stroke.is_some()
        || editor.mark.is_some()
        || editor.prompt.is_some()
    {
        return;
    }
    let min = live.origin
        + Vec2::new(*col as f32, *row as f32) * live.cell
        + projection.raise(editor.plane);
    let (size, hue) = match editor.tool {
        _ if editor.picking => (live.cell, HOVER),
        Tool::Place if projection.orientation.is_isometric() => (live.cell, PREVIEW),
        Tool::Place => {
            let size = (editor.prefab_or_first(world))
                .and_then(|prefab| prefab_size(world, &prefab))
                .unwrap_or(live.cell);
            (size, PREVIEW)
        }
        Tool::Paint => (live.cell, PREVIEW),
        Tool::Erase => (live.cell, ERASING),
        Tool::Mark => (live.cell, PLACE),
        Tool::Select | Tool::Pick => return,
    };
    marks.push(Mark::Aabb(min, min + size, hue));
}

/// A place's marks: a point's circle, an area's box, a route's lines.
fn place_marks(marks: &mut Vec<Mark>, origin: Vec2, place: &CompiledPlace, radius: f32) {
    match &place.shape {
        PlaceShape::Point(point) => marks.push(Mark::Circle(origin + *point, radius * 2.0, PLACE)),
        PlaceShape::Rect { min, size } => {
            marks.push(Mark::Aabb(origin + *min, origin + *min + *size, PLACE));
        }
        PlaceShape::Route(points) => {
            for pair in points.windows(2) {
                marks.push(Mark::Line(origin + pair[0], origin + pair[1], PLACE));
            }
        }
        _ => {}
    }
}
