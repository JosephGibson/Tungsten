# Levels

How a game's levels are made, changed and checked: room and tileset files, the `tungsten level` command line, a script's level steps and the in-game editor. [Assets](assets.md) lists every field of the two formats; [getting started](getting-started.md) covers the rest of a game. Every surface edits a room through the same commands, so an edit is checked, journaled and undone alike wherever it is made (`D-264`, `D-267`, `D-268`).

What each surface reaches:

| Edit | The editor | `tungsten level` | A script |
| --- | --- | --- | --- |
| Objects: place, move, delete, copy, rename, override | yes | yes | yes |
| Cells: paint and erase, by cell or by rectangle | yes | yes | yes |
| Places: a point and an area placed, moved, deleted, linked | yes | yes | yes |
| Shapes, layers, routes and the room's own fields (size, orientation, floors, tileset, post, ambient, budget) | no: the command line's | yes | yes |
| Undo and redo | yes, 64 a room | yes, every apply | yes, 64 a room |
| Make a room | opens any listed room; makes none | `new` | no: it stages listed rooms |
| Write the room's file | at each edit | at each apply | never: a `level` step edits the live room alone |
| Read an entry back | the panel, the `editor` probe | `query`, `map`, `describe` | the `room` probe |
| Check the level rules | the findings after each edit | `check`, `apply --check` | no: `tungsten level check` after |

## A room, its tileset and the manifest

A room is one JSON file, listed in the manifest's `rooms` by its ID. Its tiles come from a tileset file, listed in `tilesets`, which names each tile by a sprite's ID. `tungsten level new yard --size 24x14 --cell 32 --tile dummy` writes the pair to start from, a room with a render layer `art` and a collision layer `solid` and a tileset `tiles` holding that tile, and lists both in the manifest; batches build the rest. Written by hand, the smallest pair that draws and collides, on a new game's own sprites:

```json
{ "version": 1, "tiles": [{ "sprite": "dummy" }] }
```

```json
{
  "version": 1,
  "cell": [32, 32],
  "size": [24, 14],
  "tileset": "tiles",
  "layers": [
    { "name": "art" },
    { "name": "solid", "kind": "collision" }
  ],
  "shapes": [
    { "id": "floor", "rect": [0, 12, 24, 2], "tile": "dummy", "layers": ["art", "solid"] }
  ],
  "objects": [{ "id": "gem_1", "prefab": "gem", "at": [11, 11] }],
  "places": [{ "id": "start", "point": [2, 11] }]
}
```

```json
"tilesets": { "tiles": { "path": "tilesets/tiles.json" } },
"rooms": { "yard": { "path": "rooms/yard.json" } }
```

The conventions every surface shares:

- Positions are in cells from the room's top-left corner, x to the right and y down; `cell` is a cell's size in pixels and `size` the room's in cells.
- `orientation` is how the room's ground draws. Absent, the game's view stays as it is. `"isometric"` draws each cell as a 2:1 diamond, a 32-pixel cell as 64 × 32, and needs square cells; the room's spawn sets the game's view to it (the World's `Orientation`), and a later room that gives one sets it again. A room without one, a generated room included, and a `.tmj` map take the game's view, so one World holds one view. Despawning a room keeps its view and its `floors` table: a game that leaves it for a flat state removes the World's `Orientation` and `Floors`, as the editor does on closing. Positions, physics and saves stay on the flat ground in either view. A Tiled `.tmj` map loads orthogonal only and refuses another `orientation`. `query`, `map` and `describe` print `orientation isometric` in such a room's header.
- Under the isometric view a tile draws at its sprite's own size with its bottom centre on its cell's bottom vertex: a 64 × 32 floor fills a 32-pixel cell's diamond and a taller block stands on it, so art wider than a cell is cut per cell. A sprite's own size is its pixels over its tileset's `texels`, 1 by default: under `"texels": 3` a 192 × 96 floor fills the cell a 64 × 32 one does, in either view. A render layer without a `z` is ground, under every sprite. One with a `z` stands among the sprites a diagonal at a time: the tiles of a diagonal sort at the layer's `z` plus the rounded screen height of their cells' centre, an actor whose `z_order` is that `z` plus the rounded screen height of its point sorts among them, and at a tie the tile draws first. So an actor in the cell behind a wall draws before it, and one in the cell in front after it. A sprite draws where its ground point lands on the screen; a `draw_height` in screen pixels lifts it, in either view, without moving it. An isometric actor's sprite takes an `anchor` at its feet, and its body and shapes no offset, so its feet draw on its point.
- Under the isometric view a tile of a layer with a `z` gives way before an entity with a `view_focus`: when it stands in front of the entity, its cell's centre lower on the screen than the entity's point, and its drawn rect meets the focus's box, it draws its tileset `cut` tile in its place, a wall cut low, or without one draws at its alpha times the least `fade` of the focuses it hides. The extract reads the four visible focuses nearest the view's centre. The map's cells stay as they are, and a ground layer, a tile behind the entity and an orthogonal room draw whole.
- A `rect` is `[col, row, width, height]`. A shape's rect, polygon and line take whole cells.
- An object's `at` and a place's `point` are in cells too, fractions allowed: `at` times `cell` is where the prefab's sprite draws from, its top-left unless the sprite has an anchor. An object one cell tall standing on a floor whose top row is 12 has `at` row 11.
- IDs, layer names and room IDs are `[a-z][a-z0-9_]*`. An ID is unique across the room's shapes, objects and places. In the running game an object is named `<room>.<id>`.
- A layer is drawn (`render`, the default) or collided with (`collision`); terrain that does both paints into one of each, as `floor` does above. A collision layer alone draws nothing. A navigator's grid is blocked by collision tiles and shut doors alone: a prop's body leaves its cell open, so a prop that navigators walk round stands on a collision tile.
- Terrain is `shapes` painted in order into the layers each names, then each layer's `cells`, overrides keyed `"<col>,<row>"` that name a tile or `null` for empty.
- An object's `set` overrides its prefab's components by dotted path: `"set": { "health.max": 50 }`.
- A place is a `point`, a `rect` or a `route`; a point's or an area's `to` links it to `<room>.<place>`. A navigator after a place in another room reads the links: it walks to its own room's place linked toward that room (the shortest chain over at most 8 rooms), where `Navigator::door` names the `to` and a walking resident leaves. A route's stops are points too: the level rules read a top-down mover's stop as the cell it falls in, and a platformer mover's as its body's centre, on the first row it can stand on within 2 cells under it.
- `floors` stacks storeys on the flat ground: `base` names the game's physics layers every level copies, layer 0's among them, and each of `levels` a floor from −16 to 16 other than 0 with its own copy of each, in order, as `"floors": { "base": ["world", "solid"], "levels": [{ "floor": 1, "layers": ["world_1", "solid_1"] }] }`, every name one of the manifest's `physics_layers`. A layer's, an object's and a place's `floor` puts it on one, 0 when absent: a collision layer's tiles are in and meet that floor's copies, and an object's body takes them as it spawns, so a body on one floor meets nothing on another. A nonzero floor is one of the levels, except a render layer's, which may draw on a floor above the top one, a roof's; a room without `floors` keeps everything on 0 and takes no `cutaway`. `storey` is how far each floor draws above the one below, in screen pixels at zoom 1 (twice the cell in an isometric room, else 0, when absent), `above` is what draws above the focus's floor, `hide` or `cut` (over a place's `cutaway` area), and a link's `climb` is its crossing in seconds. The room's spawn sets the game's floors table, the World's `Floors`, before its objects spawn when the room gives one that differs, so the last floored room spawned wins and two live rooms with different tables are unsupported; a room without `floors` leaves it, and a table whose base differs is refused with a warning, its objects on a level the game's table lacks put on floor 0. `query`, `map` and `describe` print a storeyed room's floors, storey and `above` in its header, as `floors 0/1/2, storey 32, above cut`, and their JSON gives its `floors` as the `room` probe does.
- Floors draw in bands. Each floor draws a `storey` higher on the screen than the one below; its ground draws over the actors of the floor below and under its own, and a basement's actors draw under floor 0's ground. The focus floor is the floor of the visible view focus nearest the view's centre: under `hide` the floors above it do not draw, and under `cut` only what draws over the `cutaway` area the focus stands in is cut away: the cells whose ground lies in the area widened by a storey a floor toward +y, and toward +x too under the isometric view, so a roof vanishes over the room the focus is in. A standing tile gives way before a focus on its own floor alone, and with no focus every floor draws.

`tungsten schema room` and `tungsten schema tileset` print each format's JSON Schema, every field with its description.

The game spawns a room by its ID, as it spawns a map: `world.spawn_room("yard", [0.0, 0.0], &(SceneEntity { state_id: GAMEPLAY },))`, the bundle going to the room's instance and to each object. `SceneEntity` is `tungsten::SceneEntity`, `SpawnedRoom` is `tungsten::core::SpawnedRoom` and a place's `shape` a `tungsten::core::assets::PlaceShape`; the bundle holds one component or more, so a test with nothing to hand passes a marker of its own, never `&()`. `spawn_room` returns a `SpawnedRoom`: `object(id)` an object's entity and `place(id)` a place in world pixels, whose `shape.anchor()` is the point, an area's top-left or a route's first stop. A room is live once at a time: `spawn_room` refuses while the instance of its last spawn lives. A replaced state's entities are despawned at the frame's command flush, after the state that replaces it has entered, so a state that spawns its room calls `world.despawn_room("yard")` first, or on its exit, to spawn it again on a Retry or a Load.

A room left during a run is unloaded instead, `world.unload_room("yard")`, at a frame boundary (it refuses while the command buffer holds commands): the area's unload hooks run (`save::on_area_unload`), its changes are captured into a kept record as a save writes them, the references other entities and saved resources hold into it wait by save ID, and its entities despawn. Spawned again and entered (`save::enter_area`), it takes every change back, those references resolve, and the area's load hooks run (`save::on_area_load`). A large room spawns a slice at a time: `world.begin_room(id, origin, &bundle)` spawns its instance and returns a `RoomLoad`, whose `spawn_next(world, objects, &bundle)` spawns the next objects and whose `finish` ends it as `spawn_room` does; `abandon` puts a failed load away, and a save waits while a load is open.

A game that moves between rooms adds `tungsten::areas::AreasPlugin::new((SceneEntity { state_id: GAMEPLAY },))` and enters its first with `areas::start(world, "yard")`. A door's cue `{ "travel": "cellar.stairs" }` (the event's other entity, its interactor on `interacted`; `{ "to": .., "who": "self" }` for the subject), or `areas::travel(world, who, "cellar.stairs")`, asks for a change, which runs behind a fade once the screens settle: the game clock stops (`Time::is_loading`), the current room unloads, the destination spawns at the driver's origin, `(0, 0)` unless `.origin(at)` sets another (a game whose own map fills `(0, 0)`), a slice a frame (`.slice_ms(4.0)` by default, `.slice_objects(n)` for a fixed count), its entry applies its record, the traveller lands at the place's spot (a point, a rect's centre, a route's first stop) and the camera cuts to it, and `AreaChanged` goes out once the clock runs again, as the fade begins to lift; `areas::changing` holds until it has lifted (0.25 s unless `.fade` sets another). A traveller is global or unsaved: a room's own entity would unload with it, so it is refused. `areas::leave(world, who, at)` goes back to the game's own map the same way: the room unloads into its kept record, `who` lands at `at`, the camera cuts to it and `AreaChanged` goes out with `to: None`; a leave in no room or beside a waiting change is refused (`LeaveError`). A body the traveller carries goes with it: a room's own leaves that room's record at the cover and is the room's it enters, or after a leave the loaded area's whose live map holds `at`, else no area's; one that core cannot give over (`save::move_entity`), such as one the game named itself, stops the change where it stands, and a change that fails gives it back. Where a run ends, in the exit of the state that owns its rooms, `areas::reset(world)` forgets the room, a change in flight with the body it had taken out of its room, what waits and the last error, so the next run's driver names no room. A change that fails after its unload goes back to the room it left (`Areas::last_error` keeps why); `areas::changing` and the `areas` probe tell a change in flight, and the screens wait on it. A room's first-entry scene is data: a sensor `zone` object over the room's entry place, tagged, and a `cue_rules` rule on `zone_entered` over that tag, gated by a game flag the scene's first step sets (`"flags": { "none": ["yard.seen"] }`), whose action is `{ "cutscene": "yard_intro" }`.

## `tungsten level`

Run it in the game's folder. A `<room>` is a `rooms` ID or a room file's path. `tungsten level --help` prints a worked example, every verb and the batch commands, and `tungsten level <verb> --help` one verb's; a mistake is answered with its reason and that verb's usage alone. A verb that runs the game prints the game's warnings and errors and leaves out its INFO log lines, which `RUST_LOG=info` shows.

| Verb | What it does | Needs the game's build |
| --- | --- | --- |
| `new <room>` | Makes a room file, `rooms/<room>.json` beside the manifest, with a render layer `art` and a collision layer `solid`, and lists it in the manifest, keeping the manifest's formatting. `--size <cols>x<rows>` (40x24), `--cell <px>` or `<w>x<h>` (the cell of the tileset's other rooms, else 16) and `--tileset <id>` (the game's only tileset) set it. With no tileset listed, or a `--tileset` the manifest lacks, it also writes that tileset, `tiles` by default, with a tile for each `--tile <sprite>`. It refuses an ID a room or a tilemap holds and a file that exists; `--dry-run` reports and writes nothing. | no |
| `apply <room> <batch>` | Applies a batch of commands, a JSON array in a file or on stdin for `-`, writes the room in its canonical form and journals the batch. `apply <room> --undo` undoes the journal's newest batch and `apply <room> --redo` applies the newest undone one again. `--dry-run` checks and reports what would change and writes nothing; `--check` runs `level check` on the room after the write, and says how to take the batch back when it brought a finding; `--inverse <file>` also writes the batch that undoes this one. Its report lists the batch's first 20 commands and counts the rest, and names any other room the manifest lists on the same file, which changes with it. | no |
| `query <room>` | Lists every layer, shape, object and place with its geometry, a line each. `query <room> <id>` prints one entry, and `query <room> --at <col>,<row>` what lies at a cell: each layer's tile, the shapes over it, the objects in it and the places holding it. `--json` prints JSON. | no |
| `map <room>` | Prints the room as text, a character a cell: `#` solid, `=` one-way, `/` and `\` slopes, `+` drawn only, `.` empty, a letter for each object and a digit for each place, an area's digit over each empty cell it covers, listed under the map. `--rect <col>,<row>,<width>,<height>` prints those cells, lettered from `a` and listed alone, which a room past 200 by 100 cells needs; objects past the 52 letters show `*` and are counted. | no |
| `describe [<room>]` | Lists each room's layers and named things by kind, with its links, the first 40 of a kind and a count of the rest. `--json` prints JSON, every entry. | no |
| `check [<room>...]` | Runs the game's check and prints those rooms' findings, every room's with none named, and every room generator's (`--seeds`, `--seed` as `check` takes them). | yes |
| `render <room> -o <png>` | Stages the room on an empty stage and captures it, with `--overlay`, `--size`, `--frame`, `--save-script` and `--release` as `render` takes them; an isometric room stages through the view, the camera fitted to its diamond and its floors' lifts. `--overlay physics` outlines what collides and `--overlay view` marks each sprite's ground point and each standing tile's foot with the z it sorts at, on floors where its floor draws it and with that floor (`74 f1`), a floor the view hides left out; `--save-script <file>` keeps the script it ran, its `stage` and `room` steps a start for one of your own. | yes |
| `generate <generator>` | Runs a room generator and writes its rooms as files (below). | yes |

Exit codes: 0 when it worked, 1 when it found errors or failed, 2 on a usage mistake.

`map` is the quickest look at a room without a render. The room above, a second gem added:

```text
$ tungsten level map yard --rect 0,9,24,5
yard: 24 × 14 cells of 32 × 32 px, cells 0,9 to 23,13
# solid  = one-way  / \ slope  + drawn only  . empty  a-z objects  1-9 places, an area over its empty cells
   0         1         2
   012345678901234567890123
 9 ........................
10 ........................
11 ..1........a.b..........
12 ########################
13 ########################
objects:
  a gem_1 (gem) at 11, 11
  b gem_2 (gem) at 13, 11
places:
  1 start point at 2, 11
```

### Batches

A batch is a JSON array of commands, each an object with one verb. `tungsten schema batch` prints its JSON Schema, every field described and every verb with an example. Every command is checked against the room as the earlier ones leave it, and nothing is written unless all pass; an error names its command and field, as `commands[1].move.id`, and the nearest name when one is near: ``no entry `gaurd`; did you mean `guard`?``. A tile the tileset lacks lists a small tileset's tiles.

| Verb | Fields | Example |
| --- | --- | --- |
| `place` | one of `objects`, `shapes`, `places` (an entry as the room file writes it) or `layers` (a layer); `index` in its list, its end when absent | `{ "place": { "objects": { "id": "gem_2", "prefab": "gem", "at": [13, 11] } } }` |
| `move` | `id`, and `by` an offset or `to` a point, in cells; a shape moves by whole cells and carries the objects `on` it | `{ "move": { "id": "gem_2", "by": [3, 0] } }` |
| `set` | `path` and `value`, on entry `id`, on layer `layer`, or on the room itself (`size`, `orientation`, `floors`, `tileset`, `post`, `ambient`, `budget`) with neither; `set.<key>` is one override of an object; `null` removes an optional field | `{ "set": { "id": "guard", "path": "set.health.max", "value": 50 } }` |
| `delete` | `id` or `layer` | `{ "delete": { "id": "gem_2" } }` |
| `duplicate` | `id`, `as` the copy's ID, `by` its offset | `{ "duplicate": { "id": "gem_1", "as": "gem_2", "by": [2, 0] } }` |
| `paint` | `layer`, `rect` or `cells` (`[col, row]` each), `tile` by its sprite; `"tile": null` removes the overrides | `{ "paint": { "layer": "solid", "rect": [4, 12, 2, 2], "tile": "dummy" } }` |
| `erase` | `layer`, `rect` or `cells`: empty overrides | `{ "erase": { "layer": "solid", "rect": [4, 12, 2, 2] } }` |
| `link` | `id` of a point or an area, `to` `<room>.<place>` or `null` | `{ "link": { "id": "exit", "to": "cellar.door" } }` |
| `rename` | `id`, `to`; the room's own references follow | `{ "rename": { "id": "dummy_2", "to": "guard" } }` |

`apply` answers with a line a command and the commands that undo and check it:

```text
$ tungsten level apply yard - <<<'[{ "move": { "id": "gem_1", "by": [1, 0] } }]'
applied 1 command to assets/rooms/yard.json:
  move `gem_1` by 1, 0
undo: tungsten level apply yard --undo
```

`apply` checks what the room file alone decides: IDs, geometry, layers, tiles and prefab IDs. An override's path and value are checked against the game's components by `tungsten level check`, which needs the game's build: a batch that places an object or sets an override names that check in its answer, and `--check` runs it at once.

`apply` appends each batch with the one that undoes it to `target/tungsten/journal/<room>.jsonl`, with the room file's hashes before and after; `--undo` refuses a file edited since, and moves the batch to `<room>.redo.jsonl`, which `--redo` reads and a new `apply` empties. `--redo` refuses a file edited since its undo. Each of the three writes the room file and its journals as one set: when a write fails, the files written before it are put back and the command fails with nothing changed.

### Findings

`tungsten check` and `tungsten level check` hold each room to the level rules: an object's dynamic or kinematic body clear of the terrain it meets, each prop with the `support` its prefab names, each link's room and place there, the budget kept and, with the kit, each route with a `by` reachable by that prefab's mover. A finding prints as `<file>: <room>: <id>: <path>: <message>`, and so does an object whose prefab is unknown or whose override names a field its component lacks: ``assets/rooms/yard.json: yard: guard: objects[1]: prefab `dummy`: component `health`, field `maxx`: unknown field `maxx`, expected one of `max`, …``. A file that does not load prints the loader's error under the same file.

### Generated rooms

`tungsten level generate <generator> [--seed <seed>] [--prefix <prefix>]` runs a room generator in the game's build (the game checks clean first) and writes its rooms as room files: a new room as `<into>/<id>.json` (`--into`, a folder inside the manifest's, given from the game's folder as `assets/rooms/gen`; the manifest's `rooms/` by default), with the manifest entry to add printed, since it never edits the manifest. Every object it writes carries `"generator"`, and a hand edit through the commands (`move`, `set`, `rename`) drops the mark. A room the manifest lists is rewritten only with `--regenerate`, keeping the objects that do not carry the generator, so moved or placed objects survive while the terrain, places and the generator's own objects are the new output's. It writes no file until every room's file is decided, refuses a file another listed room or a template shares, and puts back the files written before a write that fails. Git undoes a generation.

### Writing a generator

A generator is a type that implements `tungsten::core::RoomGenerator`: `version`, raised whenever a seed would no longer give the same rooms, and `generate`, which adds the rooms its seed gives. `generation.template("yard")` returns a copy of a listed room, never a generated one, to edit through its `pub` fields or by a batch: `generation.apply("main", &mut room, &batch)`, the batch read by `RoomCommand::parse_batch` from a batch file's JSON. A room's entries are `#[non_exhaustive]`, so a new one is a copy of another, edited, or a batch's `place`. `generation.add("main", room, origin)` adds the room as `main`, an ID unique in the generation, to be spawned at `origin` in pixels. `generation.rng()` is a random stream seeded with the seed, so a seed always gives the same rooms. The yard with a second gem at a random column:

```rust
use tungsten::core::{Generate, RoomGenerator};

struct Gems;

impl RoomGenerator for Gems {
    fn version(&self) -> u32 {
        1
    }

    fn generate(&self, generation: &mut Generate<'_>) -> Result<(), String> {
        let mut room = generation.template("yard")?;
        let mut gem = room.objects.first().ok_or("the yard holds a gem")?.clone();
        gem.id = "gem_2".into();
        gem.at[0] = generation.rng().next_range(1.0, 22.0).floor();
        room.objects.push(gem);
        generation.add("main", room, [0.0, 0.0])
    }
}
```

`app.register_generator("gems", Gems)` registers it, as `world.register_generator` does in a plugin's `build`. `world.generate_rooms("gems", seed, "gems")` then registers each room the generator adds as `<prefix>_<local>`, here `gems_main` with its objects `gems_main.gem_1` and `gems_main.gem_2`, and spawns none; `generation.id("main")` gives the same ID, for a link's `to`. `tungsten check`, a script's `generate` step and `tungsten level generate` take the generator's ID as the prefix unless given one. A state spawns each of the result's `rooms()` at its origin, `world.spawn_room(id, origin, &(SceneEntity { state_id: GAMEPLAY },))`. A prefix generates again only once its rooms are removed, so a state that generates on its entry first takes the last run's rooms out, `despawn_room` and then `remove_room` each. `tungsten check` generates each generator's rooms at seeds 0 to 15 and checks them as listed rooms (`--seeds <count>` for 0 to `<count>` − 1, `--seed <seed>` for one), a finding filed under `generator <id>` with the seeds that gave it.

A save holding a generated area restores only into a World that holds that area's generation again, or `save::restore_world` refuses it: a continued run calls `save::regenerate(world, &save.world)`, which only registers every generation the save names (its generator, seed and prefix); the game then spawns the rooms it shows and calls `save::restore_world`, so it keeps no seed of its own. An area whose generation changed since the save restores through its generator's `migrate`, which refuses by default.

## In a script

`tungsten run --script` stages and edits rooms in the running game ([getting started](getting-started.md#script-render-and-describe) has the script's other verbs, and `tungsten schema script` every verb's value with an example):

| Step | Value |
| --- | --- |
| `stage` | `{}`: clears the game's states for an empty stage, where the steps below spawn. The stage holds to the script's end and clears any state pushed after it, as by an action that starts a run, so a script does what needs its run before it stages; with no stage, the steps below spawn owned by the top state. |
| `room` | a `rooms` ID, spawned at the origin. An isometric room sets the game's view, and a `camera` step's `{"fit": "staged"}` then covers its diamond, grown by its highest floor's lift, a roof's among them, and its lowest's drop. |
| `level` | `{ "room": "<id>", "apply": [<commands>] }` applies a batch to the live room and journals it; `{ "room": "<id>", "undo": true }` undoes its newest batch and `{ "room": "<id>", "redo": true }` applies the newest undone one again. No file is written, so a script never changes a room's file. |
| `generate` | `{ "generator": "<id>", "seed": <n>, "prefix": "<id>" }`: generates rooms and spawns each at its origin. |

Two probes read a room back:

- `room` is the script's `query`. `{ "room": "yard" }` gives the room whole: `live`, `origin`, `cell`, `size`, `orientation` (its own, or `null`), a storeyed room's `floors` (its `base`, `levels`, `storey` and `above`), `tileset`, its `layers`, its `shapes`, `objects` and `places` as the file writes them, and its journal's `undo` and `redo` counts. While the room is live each object also carries `world`, its spawn point in world pixels, and `alive`, whether the entity it spawned as still lives. `{ "room": "yard", "id": "gem_1" }` gives one entry as `{kind, index, entry}`; a `path` picks a field, as `/entry/at`. An ID the room lacks reads `null` under each of the three, so `"path": "/kind", "op": "==", "value": null` asserts an entry is gone; `nearest` beside them is the ID a misspelt one may have meant.
- `place` reads a live room's place in world pixels: `{ "room": "yard", "id": "start" }` gives a point `[x, y]`, an area `{min, size}` or a route's points.

On floors the `floors` probe reads the World's table: `base`, `levels` (each `{floor, layers}`, lowest first), `storey`, `above` and `focus`, the floor the view shows, `null` with no focus; `{ "levels": [] }` without a table. `{ "of": "keeper" }` adds that named entity's `floor` and whether it is `climbing` a stair or ladder. A `cursor` step's `{ "world": [x, y], "floor": 1 }` lands where floor 1 draws that point.

```json
{
  "version": 1,
  "frames": 30,
  "steps": [
    { "frame": 1, "stage": {} },
    { "frame": 2, "room": "yard" },
    { "frame": 5, "assert": { "probe": "place", "args": { "room": "yard", "id": "start" }, "op": "==", "value": [64.0, 352.0] } },
    { "frame": 6, "level": { "room": "yard", "apply": [{ "move": { "id": "gem_1", "by": [1, 0] } }] } },
    { "frame": 8, "assert": { "probe": "room", "args": { "room": "yard", "id": "gem_1" }, "path": "/entry/at", "op": "==", "value": [12, 11] } },
    { "frame": 10, "capture": "yard.png" },
    { "frame": 12, "level": { "room": "yard", "undo": true } },
    { "frame": 14, "assert": { "probe": "room", "args": { "room": "yard" }, "path": "/redo", "op": "==", "value": 1 } }
  ]
}
```

## While the game runs

A debug build watches its assets. Save a room file, or its tileset, and the live room changes in place: its edited cells, and its objects despawned, spawned or spawned again where the file changed them; a file that fails to load keeps the room as it was.

## The editor

F10 opens the level editor in a build that watches its assets: the game clock stops and a panel takes the window's right side. Every action is a button or a row of the panel, and the keys are listed at its foot. From the top it shows:

- **What happened.** The last edit as a sentence ("Moved `crate_1` by 1, 0."), or in red why one was refused ("Can't move `crate_1`: [5, 31] is past the room's 40 × 24 cells."). Under it, what a click does with the current tool and the cell under the cursor. A game with no live room says so here. The buttons below stay where they are from one message to the next.
- **Rooms.** Every room the game lists. A live one shows the file its edits write to, or `read only` (a generated room, and one whose file another room shares); a click makes it current and fits it in view, and otherwise the current room is the one under the view's centre. A room the game has not spawned shows `click to open`: the editor spawns it beside the live rooms to be edited and puts it away when it closes, so a game needs no code to make a new room editable. It opens no room this run has had live or a loaded save holds, since a spawn would write over that progress, nor one whose floor table would move a live body (below).
- **Tools.** Select, Place, Paint, Erase, Pick and Mark, then Undo and Redo with their counts, Delete, Copy, Fit, Home (the game's view), Grid, and Rename, Set and Link. A button that has nothing to act on is dimmed.
- **Layer.** The layer Paint and Erase write to, or every layer. In a room with floors, the target layer's floor is the one the editor works on.
- **The palette.** The prefabs with their sprites, or the room's tiles under Paint and Erase. A click takes one and takes up its tool.
- **Pick, findings.** The picked object's ID, prefab, cell and overrides, or the picked place's kind, cells and link; then the room's findings as `tungsten check` reports them, read again after each edit.

| Input | Does |
| --- | --- |
| left button | Select: a click picks an object or a place, a drag moves it by whole cells. Place: the palette's prefab at the cell. Paint and Erase: a stroke of cells, one undo step. Pick: takes the prefab of the object, or the tile and layer of the cell, under the cursor, and the tool that uses it. Mark: a click places a point place, a drag an area. |
| Shift + drag | Paint and Erase: the rectangle from the first cell to the cursor's, one `rect` in the batch |
| Alt + left button | Pick's take, in any tool |
| right button | erases: a stroke of cells under Paint and Erase, the object or place under the cursor under the other tools |
| middle drag, arrows, wheel | pan and zoom |
| `1` `2` `3` `4` `5` `6` | Select, Place, Paint, Erase, Pick, Mark |
| `R` | rename the pick |
| `[` `]`, `L` | step the palette; step the layer |
| Delete, Ctrl+D | delete the pick; copy it a cell right |
| Ctrl+Z, Ctrl+Y | undo, redo |
| `F`, Home, `G` | fit the current room beside the panel; back to the game's view; the grid on or off |
| Escape | drops a drag, a stroke or a mark under way, nothing edited; else the pick |
| F10 | close |

A point place is picked by its marker and an area by its outline, so a press inside an area is still the room's. Rename, Set and Link open a one-line prompt in the hint, for what has no gesture: a new ID for the pick; an object's override as `path = value` (`rigid_body.shape.radius = 5`; the value is JSON where it reads as JSON, and an empty one takes the override off); a point's or an area's link as `room.place` (empty unlinks). Enter commits and Escape cancels; a refused prompt stays open on its text with the reason above it. While it is open the keys type and nothing else acts. It types letters, digits, space and `_ - . , = [ ] ' "` as a US layout places them; the script action below takes any text.

In the world the editor draws what a click will act on: each live room's bounds and ID, the current room's cell grid once a cell is 6 px or more on screen, a marker at every object's spawn point, a box and the ID of the object or place under the cursor and of the pick, and a ghost of the tool's effect at the cursor's cell: Place's prefab as its sprite's box, Paint's and Erase's cell, a stroke's cells or rectangle, a mark's point or area.

An isometric room, and one with `floors`, is edited through the view. The cursor reads the ground under it on the working floor's plane: the target layer's floor, or 0 with every layer the target. Cells, strokes, Place, Mark, drags and the eyedropper, which reads each layer on its own floor, take that point, so a click lands on the diamond it is drawn on, lifted a storey a floor, and a new object or place goes on the working floor. An object is picked by its sprite as it stands in the view, where its box is drawn upright; the grid, a stroke and the ghost draw on the working floor, and Place's ghost is the cell its prefab stands on. A stroke over every layer writes only when they stand on one floor: across floors it is refused, since the cursor is a different cell on each, and `L` picks a layer to write on its floor. While it is open the editor holds the view's floor focus on the target layer's floor, so under `above: hide` the floors above it hide wherever a live focus stands, and with every layer the target every floor draws. Fit frames the room's diamond, its tallest tile and its floors' lifts. Opening a room installs its floor table, which no later restore undoes for a live body, so a room is opened only when its table keeps the game's base and every floor a live body stands on, or, in a game with no table, when every live body stands on floor 0. Closing puts the game's floor table, or none, and its view back.

Each edit is one batch: checked as `tungsten level apply` checks it, journaled, and written to the room's file at once, which the reload then finds unchanged. A refused edit changes nothing, and a file that can't be written takes the edit back out of the room.

A script drives the editor through the `editor` action, which does what the buttons do, and reads it through the `editor` probe:

```json
{ "frame": 5, "action": "editor", "args": { "open": true, "tool": "paint", "tile": "rock", "layer": "solid" } },
{ "frame": 9, "action": "editor", "args": { "select": "gem_1", "do": "copy" } },
{ "frame": 10, "assert": { "probe": "editor", "path": "/status", "op": "==", "value": "Copied `gem_1` as `gem_2`, a cell right." } }
```

The action's fields, each optional, apply in this order: `open`, `room` (a live room made current, or one that is not live opened), `tool`, `prefab`, `tile`, `layer` (a name, or `null` for every layer), `select` (an object's or a place's ID, or `null`), `do` (`undo`, `redo`, `delete`, `copy`, `fit`, `game_view`, `grid`, `palette_next`, `palette_previous`, `layer_next`), then `prompt` (`rename`, `set` or `link`) with its `text`, which opens the prompt for the pick and commits the text, as `{ "select": "gem_1", "prompt": "rename", "text": "key" }`; without `text` it stays open. One the editor refuses fails the step with the sentence the panel shows. The probe gives `available`, `open`, `tool`, `room`, `rooms` (the live ones), `opened` (those the editor opened), `layer`, `prefab`, `tile`, `selection`, `status`, `refused`, `hint`, `undo`, `redo`, `findings`, `grid`, `prompt` and `view`. Unlike a `level` step, an edit made through the editor writes the room's file. A scripted run watches no file, so a room's file changed from outside during the run is not reloaded, and the editor then refuses to edit that room, whose file differs from the live one. A click in the world is a `cursor` step and a press of `engine_editor_primary` (`engine_editor_secondary` for the right button), as any input is; a script holds no Shift or Alt and types no key, so a rectangle is a `level` step's `rect`, a take is the action's `prefab` or `tile` and a prompt's text is the action's `text`.
