//! Test-only fixtures: the scenes behind the smoke rows and the pixel tests
//! of `just visual` (`D-193`). None of it shows how to write a game, and no
//! game copies it: the template's shell is the UI reference.
//!
//! `TUNGSTEN_FIXTURE` picks the scene at startup; unset means `ui`. Each scene
//! keeps reading its own variables, which its module lists, and ignores the
//! others'.
//!
//! - `post` ([`post`]): the stock post stack, SMAA, bloom, game feel, a mesh
//!   particle trail and material pairs (`TUNGSTEN_POST_STACK_FIXTURE`,
//!   `TUNGSTEN_POST_AA_FIXTURE`, `TUNGSTEN_BLOOM_FIXTURE`,
//!   `TUNGSTEN_GAME_FEEL_FIXTURE`, `TUNGSTEN_MESH_TRAIL_FIXTURE`,
//!   `TUNGSTEN_MATERIAL_PAIR_FIXTURE`).
//! - `transition` ([`transition`]): state changes behind the screen
//!   transitions, and the frame-cap row's plain run
//!   (`TUNGSTEN_TRANSITION_FIXTURE`).
//! - `ui` ([`ui`]): the UI overlay's paint path, world labels, gameplay
//!   screens, debug views and the prewarm budget menu
//!   (`TUNGSTEN_UI_LAB_FIXTURE`, `TUNGSTEN_UI_LAB_POST`,
//!   `TUNGSTEN_UI_LAB_BOUNDS`, `TUNGSTEN_UI_LAB_MAXIMIZE_WAIT`).
//! - `lighting` ([`lighting`]): lit and unlit sprites under point and
//!   directional lights, the M29 smoke row; no variables of its own.
//! - `seams` ([`seams`]): a piece for each drawing seam of redo 7.9, whose
//!   pixels `just visual` checks; no variables of its own.
//! - `story` ([`story`]): redo 8.1's sketch of the kit's story systems, a
//!   talk, a quest, a bark, the journal and a name typed into a text field;
//!   no variables of its own. A scene on the kit, so its data is inline
//!   JSON and the manifest lists its screen files alone.
//! - `items` ([`items`]): redo 8.1's second sketch, the kit's items: ground
//!   items labelled by rarity, the chandler's shop and the inventory, with
//!   its tooltips, cell menu and drags; no variables of its own. On the kit
//!   as `story` is.
//! - `sim_night` ([`sim_night`]): redo 8.9's first part, §10.4's night:
//!   Pell asleep in a cold shack, its stove running out, a skip to her
//!   wake at 05:54; driven by script. On the kit and the sim's set.
//! - `harbour` ([`harbour`]): 8.1's third plan's sketch of the cutscene,
//!   the clock and areas: the quay's lamp failing in a cutscene the zone
//!   starts and Cancel skips, a calendar's night, the harbourmaster's day
//!   and the door's travel to the office; no variables of its own. On the
//!   kit, the sim's set and the areas driver.
//! - `watch` ([`watch`]): 8.2's first plan's sketch of navigation and
//!   perception: a vault, two prowlers that see, hear and tell, hounds and
//!   motes on flow fields, a pebble's noise, a wall the B key breaks and a
//!   door a lever opens; no variables of its own. On the kit.
//! - `ledges` ([`ledges`]): 8.2's first plan's sketch of the platform
//!   walker: a pacer turning at a crate and a ledge and stepping down, a
//!   stalker hopping the crate, leaping a narrow gap and stopping at a wide
//!   one, and the runner; no variables of its own. On the kit.
//! - `square` ([`square`]): 8.2's second plan's sketch of smart objects,
//!   minds and `explain`: a village square at 19:10, the tavern's hearth,
//!   the home's stove and bed, a fire pit and a bench, six villagers
//!   choosing among them, Tobin claustrophobic (T toggles it), the night at
//!   22:00 (N), the player sitting on the bench (E); no variables of its
//!   own. On the kit and the sim's set.
//! - `squads` ([`squads`]): 8.2's second plan's sketch of threat, cover and
//!   squads: Static Front's room with cover blocks, squad A (three troopers
//!   and a flanker) and squad B (two troopers and a bulwark) taking cover
//!   from the breacher (WASD), B breaking the block nearest the cursor, J
//!   jamming squad A for 3 s, K killing squad B's nearest member till it
//!   breaks for its rally post; no variables of its own. On the kit.
//! - `range` ([`range`]): 8.2's third plan's sketch of weapons and
//!   hit-stop: a firing range, the player (WASD, the mouse to aim and fire,
//!   R to reload) with five weapons on 1 to 5 (the pulse carbine, the
//!   scattergun, the minigun, the charge bow and the cinder wand), a lane
//!   of five dummies that stop 0.06 s when struck, a pack of twelve brutes
//!   the wand's embers chain through, T toggling the band's chain line;
//!   no variables of its own. On the kit.
//! - `cores` ([`cores`]): 8.2's third plan's sketch of patterns and waves:
//!   a core orbiting its spawn point cycling a ring that turns 7° a run, a
//!   fan aimed at the player and a fan fired away from a lure; a walled
//!   vault whose zone shuts its doors by a game flag and starts three waves
//!   of drones at four pads, the doors opening on `waves_cleared`; the
//!   player (WASD, the mouse to aim, the scattergun) stopped 0.08 s when
//!   struck, K killing the living drones; no variables of its own. On the
//!   kit.
//! - `herd` ([`herd`]): 8.14's first plan's sketch of flocks and a
//!   surrounding pack: a walled meadow with a fence and a gate of three
//!   cells, twenty-four grazers that keep together, align and flee, six
//!   wolves that each take a slot of the player's ring of six, the player
//!   (WASD) walking the pack at the herd, which flees through the gate; no
//!   variables of its own. On the kit.
//! - `market` ([`market`]): 8.14's second plan's sketch of meetings, a
//!   theft and its witnesses: a walled market square, a merchant offering
//!   a `trade` meeting to whoever it is not hostile toward, a fruit stall
//!   whose "Take" makes a `theft`, a guard that confronts a thief it saw,
//!   eight villagers who stroll to the fountain and meet to chat, the
//!   player (WASD, E) trading, taking and refused; no variables of its
//!   own. On the kit.
//! - `colony` ([`colony`]): redo 8.9's §2.13 sketch of the sim's colony:
//!   three colonists choosing by need at 6×, four logs hauled to a wall's
//!   blueprint and a yard stockpile, the wall built, a larder and cots, and
//!   K skipping 60 world days a storyteller check at a time to its pinned
//!   log; no variables of its own. On the kit and the sim's set.
//! - `town` ([`town`]): redo 8.9's §2.13 scale scene: the `sim` bench's
//!   world at `default` drawn, 5,000 characters, 2,500 objects, 600
//!   spaces and 100,000 rows, the near ones on bodies; the arrows pan,
//!   J jumps, N skips the night, V loads and unloads a village of 500
//!   rows; no variables of its own. On the kit and the sim's set.
//! - `town_iso` ([`town::run_iso`]): redo 8.13's §2.15: `town` drawn
//!   through the isometric view, with no floors, on a ground of `iso` floor
//!   tiles; the same keys and no variables of its own.
//! - `sanctum` ([`sanctum`]): redo 8.7's first plan's sketch of skills,
//!   supports and passives: the magus on the design's §9.1 build, its
//!   Cinder Volley linked to three supports and a melee strike to a
//!   melee-only one, nine nodes of its tree allocated, Space casting the
//!   volley at four chilled training dummies; script actions allocate,
//!   refund, link and unlink, and probes explain a stat and a hit; no
//!   variables of its own. On the kit and the build's set.
//! - `barrow` ([`barrow`]): redo 8.7's second plan's sketch of item
//!   generation and monsters: the exile in the Cinderwake Band and an
//!   ashwood wand, Space casting a chaining volley and J a lash, a pack of
//!   six fen brutes at levels 12 to 38 rolling their rarities and, killed,
//!   their drops, the band's handler laying a patch where a chained hit
//!   lands; a script action kills a brute, and probes explain an item, a
//!   brute's rarity, the patches and a hit; no variables of its own. On the
//!   kit and the build's set.
//! - `crypt` ([`crypt`]): redo 8.12's sketch of the isometric view: a
//!   20 × 20 crypt whose room data set the view, the hooded walker under
//!   its own light walking where the left button clicks and facing eight
//!   ways, walls that cut and pillars that fade in front of it, and a pack
//!   of three red walkers lashing it with `barrow`'s skill; script actions
//!   walk it to a point and round an octagon, and a probe reads it; no
//!   variables of its own. On the kit.
//! - `house` ([`house`]): redo 8.13's sketch of floors: a house its room's
//!   data stack on floors -1, 0 and 1 under a roof on floor 2, cut away
//!   over the storey the walker stands in, a stair and a ladder it climbs
//!   where the left button clicks, a lamp a storey lit with the view's
//!   floor, and a resident who goes upstairs to sleep; script actions walk
//!   it upstairs, into the cellar and out, and a probe reads both, their
//!   floors through core's `floors`; no variables of its own. On the kit.
//!
//! Like `02_bench`, every scene runs from the repository root on the root
//! `tungsten.json` and `input.json`, and composes the root manifest with
//! `examples/03_fixtures/assets/manifest.json`. `crypt` and `house` find
//! their config and manifests from the crate's folder, so they run from 03's
//! folder too, there on the engine's default input map.

pub mod barrow;
pub mod colony;
pub mod cores;
pub mod crypt;
pub mod harbour;
pub mod herd;
pub mod house;
pub mod items;
pub mod ledges;
pub mod lighting;
pub mod market;
pub mod post;
pub mod range;
pub mod sanctum;
pub mod seams;
pub mod sim_night;
pub mod squads;
pub mod square;
pub mod story;
pub mod town;
pub mod transition;
pub mod ui;
pub mod watch;

/// The scenes `TUNGSTEN_FIXTURE` accepts.
const SCENES: &str = "post, transition, ui, lighting, seams, story, items, sim_night, harbour, watch, ledges, square, squads, range, cores, herd, market, colony, town, town_iso, sanctum, barrow, crypt, house";

/// Runs the scene `TUNGSTEN_FIXTURE` names, `ui` when it is unset; any other
/// value fails with the list of scenes.
pub fn run() -> anyhow::Result<()> {
    let scene = std::env::var("TUNGSTEN_FIXTURE").unwrap_or_else(|_| "ui".to_owned());
    match scene.as_str() {
        "post" => post::run(),
        "transition" => transition::run(),
        "ui" => ui::run(),
        "lighting" => lighting::run(),
        "seams" => seams::run(),
        "story" => story::run(),
        "items" => items::run(),
        "sim_night" => sim_night::run(),
        "harbour" => harbour::run(),
        "watch" => watch::run(),
        "ledges" => ledges::run(),
        "square" => square::run(),
        "squads" => squads::run(),
        "range" => range::run(),
        "cores" => cores::run(),
        "herd" => herd::run(),
        "market" => market::run(),
        "colony" => colony::run(),
        "town" => town::run(),
        "town_iso" => town::run_iso(),
        "sanctum" => sanctum::run(),
        "barrow" => barrow::run(),
        "crypt" => crypt::run(),
        "house" => house::run(),
        _ => anyhow::bail!("invalid TUNGSTEN_FIXTURE='{scene}': expected one of {SCENES}"),
    }
}
