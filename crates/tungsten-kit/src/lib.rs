//! The kit: generic 2D gameplay components and systems that a game, the
//! template and the examples take instead of writing their own copies.
//!
//! The kit depends on `tungsten-core` alone, never on the renderer or the
//! umbrella: each item is a component, a function over a
//! [`World`](tungsten_core::World) or a [`Plugin`](tungsten_core::Plugin)
//! that registers a system through the [`Schedule`](tungsten_core::Schedule).
//! It writes the core components the default extract already draws
//! (`Transform`, `Sprite`), so it adds no render type and no extract
//! contribution (`D-007`, `D-016`). The umbrella re-exports it as
//! `tungsten::kit` behind its default `kit` feature, so a game keeps one
//! dependency, and the kit's API is inside the 1.0 promise through that
//! re-export (`D-103`).
//!
//! An item joins the kit when it is generic, names no game type and passes
//! a recipe (a fixture of prefabs and data plus a harness test, with no
//! game Rust) in two of the six reference genres: platformer, top-down,
//! RPG, shooter, action RPG and simulation (`D-155`, as the kit foundations
//! amend it; `D-218`, `D-316`). Each item has a scene component under its
//! bare name, rustdoc with an example, a unit test and a harness test.
//!
//! # Composing a game
//!
//! [`KitPlugins::set()`] is every kit plugin that takes no game type, but
//! for the opt-in sets ([`build::BuildPlugins`], [`sim::SimPlugins`]): a
//! game builds it after the engine's `DefaultPlugins`
//! (`app.add_plugins(KitPlugins::set())`); `without` drops one.
//! [`SoundOnEvent`], [`TriggerZone`], [`StateMachinePlugin`] and
//! [`CuesOnEvent`] take a game type, so a game adds them itself. [`prelude`] imports the plugins,
//! components, events and helpers in one line. Each plugin registers its
//! scene component, so a prefab composes the kit with no Rust:
//!
//! ```json
//! {
//!   "sprite": { "asset_id": "hero" },
//!   "components": {
//!     "tags": ["team.player"],
//!     "action_input": { "move": ["move_left", "move_right", "move_up", "move_down"] },
//!     "top_down_mover": { "speed": 240 },
//!     "health": { "max": 5, "invulnerability": 0.5 },
//!     "hit_flash": { "seconds": 0.12 },
//!     "camera_target": null,
//!     "cues": { "damaged": [{ "shake": 0.25 }, { "label": { "font": "sans" } }] }
//!   }
//! }
//! ```
//!
//! Every value type keeps private fields behind a constructor and
//! `with_*` builders; a type that is data derives `Serialize` and
//! `Deserialize`, so a game's save can hold it.
//!
//! # Phases
//!
//! Every kit system joins one of seven phases, each an anchor system the
//! kit's plugins add once ([`ensure_phases`]) and order against the
//! engine's names: [`Phase::Tick`], [`Phase::Intent`], [`Phase::Move`],
//! [`Phase::Overlap`], [`Phase::Resolve`] and [`Phase::React`] in
//! `FixedUpdate`, around `physics_step`, and [`Phase::Present`] in
//! `PostUpdate`, after the physics sync and before the camera. Timers,
//! lifetimes, spawns and motion run on the fixed step, so a paused clock
//! holds them and a hit sequence lands the same at any frame rate; the
//! animation, the hit flash, the camera target and sounds run once a frame.
//! A game's system joins a phase with [`Phase::join`]; the [`Phase`] table
//! says what runs where.
//!
//! # Catalogue
//!
//! - **Foundation.** [`Tags`], [`TagFilter`] and [`TagsPlugin`]: dotted
//!   names on an entity, the filters items match on and the `tags` data
//!   kind that declares them. [`Source`] and [`SourcePlugin`]: the spawn
//!   chain's origin, derived at the flush. [`Stats`], [`Modifier`] and
//!   [`StatsPlugin`]: named values with ordered modifiers, which the
//!   movers, health, cooldowns and hit items read, and the `stats` data
//!   kind that declares a game's; [`StatId`]: a stat name's hash, which the
//!   by-ID reads compare. [`Curve`]: a piecewise-linear map, the
//!   `curves` kind that effects scale by and levels climb. [`KitRng`]: the
//!   kit's seeded random stream.
//!   [`KitTrace`], [`TraceEntry`] and [`TraceKind`]: what the items did,
//!   for a failing recipe or the debug view. [`Phase`], [`ensure_phases`]
//!   and [`KitPlugins`].
//! - **Intent.** [`ActionInput`], [`Intent`] and [`ActionInputPlugin`]:
//!   the action map read into what each entity means to do, which the
//!   movers take. [`StateMachine`] and [`StateMachinePlugin`]: a per-entity
//!   state with enter, exit and update hooks. [`cursor_to_world`]: the
//!   world point under the cursor, and [`cursor_floor`] the floor it
//!   points on. [`Aim`] and [`AimPlugin`]: the direction
//!   an entity aims in, from its intent, the cursor, its movement or a
//!   target. [`Ability`], [`Abilities`], [`use_ability`], [`AbilityUsed`],
//!   [`AbilityRefused`] and [`AbilitiesPlugin`]: what an entity can do on a
//!   trigger (an action pressed or held, an interval, or the `ability` cue
//!   action), at a cost, with a cooldown and charges, at a target, along the
//!   aim or the movement or away from the target ([`Direction`]): a spawn (from
//!   its centre with [`centre_of`], its motion kept, or a [`Lob`] onto the
//!   aim's point by [`lob_velocity`]), a [`Volley`] of rounds fanned,
//!   ringed or spun, its count, pierce, chain and fork from a skill's
//!   sheet, an effect, an impulse (a negative one a recoil) or a hitbox
//!   window; a [`Weapon`]'s bloom, bursts and a skill's repeats, spin-up
//!   and charge levels, and a magazine's reload; the `abilities` data kind
//!   and scene component.
//! - **Motion.** [`PlatformerController`] and
//!   [`PlatformerControllerPlugin`]: a platformer character on a kinematic
//!   body, with a ground check, coyote time, a jump buffer and variable
//!   jump height. [`TopDownMover`] and [`TopDownMoverPlugin`]: a top-down
//!   character that slides along walls on a kinematic body, or moves its
//!   `Position` without one. [`PathFollower`] and [`PathFollowerPlugin`]: a
//!   kinematic body moved along points, such as a moving platform.
//!   [`LinearMotion`] and [`LinearMotionPlugin`]: a velocity an
//!   acceleration changes. [`Oscillator`] and [`OscillatorPlugin`]: a sine
//!   wave on the position, rotation or scale. [`Follow`] and
//!   [`FollowPlugin`]: a target's point plus an offset, with a lag.
//!   [`carry`], [`Hold`], [`carried_by`], [`carrier_of`] and [`release`]: a
//!   body held at a carrier's point plus an offset, or centre over centre, a
//!   sensor until it is let go.
//!   [`Orbit`] and [`OrbitPlugin`]: a circle about a centre. [`Steering`]
//!   and [`SteeringPlugin`]: seek, flee or arrive, at a pace and switched
//!   on or off; [`steered_direction`] reads a steered mover's next
//!   direction. [`Target`]: what those
//!   items aim at. [`Knockback`], [`knock_back`] and [`KnockbackPlugin`]: a
//!   push back from a hit. [`SpeedLimit`] and [`SpeedLimitPlugin`]: a cap on
//!   the speed. [`Wrap`] and [`WrapPlugin`]: back in from the far side of an
//!   area. [`StayInView`] and [`StayInViewPlugin`]: a box clamped inside an
//!   area. A mover writes a root's `Position`, or a body's `Velocity`,
//!   before the physics step, a kinematic body has one kit driver, the
//!   constraints correct after the step, and presentation writes once a
//!   frame, one kit writer per channel.
//! - **Navigation.** [`Navigator`], [`NavGoal`], [`navigate`] and
//!   [`NavPlugin`]: a `top_down_mover` walked to the first of its goals that
//!   resolves (a point, a room's place or a [`Target`]) by paths on the grid,
//!   searching again as its goal moves or the walls change, arriving once a
//!   goal with the cue event `arrived`. [`Door`]: a static body that stands
//!   open while a condition holds, meeting nothing, and shut, blocking the
//!   grid cells it covers, otherwise. [`take_link`] and [`LinkError`]: a
//!   stair or ladder, a room's place whose `to` names another of its places
//!   on another floor, crossed at once or after its climb. [`Walker`], [`Ahead`] and
//!   [`WalkerPlugin`]: a `platformer_controller` walked by what its casts
//!   find ahead, hopping a body or a wall, walking off a drop, leaping a
//!   gap its reach spans and turning or stopping at its ends.
//!   [`find_path`], [`NavPath`] and
//!   [`NavEnd`]: an A\* path for a body over a grid of a map placement's
//!   cells as its mover's own casts meet them, round walls with no corner
//!   cut, pulled straight where its box passes, ending complete, near,
//!   bounded or unreachable. [`NavGrids`]: the grids, built per placement
//!   and filter and kept up to date by the map's journal, and the searches
//!   waiting for them. [`NavBudget`]: a search's node bound and the searches
//!   a step serves.
//! - **AI.** [`Perception`], [`Recall`], [`Sense`], [`PerceptionCounts`]
//!   and [`PerceptionPlugin`]: sight, throttled and staggered, past walls,
//!   cover, smoke and the dark, hearing of noises within reach, a memory
//!   that ages and forgets, and sharing within reach, a sighting pushing
//!   the cue event `spotted` and a noise heard `heard`; a navigator's
//!   `remembered` goal walks to its freshest record. [`make_noise`],
//!   [`make_noise_on`] and [`Noises`]: a noise at a point, on a floor, the
//!   cue action `noise`'s too.
//!   [`SmartObject`], [`Advert`], [`Reservations`], [`Reservation`],
//!   [`reserve`], [`release_place`], [`reserved`], [`reservation_of`],
//!   [`use_advert`], [`UseRefused`], [`press_use`], [`PressUse`] and
//!   [`SmartObjectsPlugin`]: what an object offers, as adverts that name the
//!   needs a use satisfies, its behaviour and its places, each place held by
//!   one holder and each holder holding one; a player's use, a press's on
//!   the first advert with room and stock while its focus stays, as
//!   [`press_use`] says before it is made, or [`use_advert`]'s on the one it
//!   names, running the advert's stock, status and work as a mind's use does
//!   and ending them with its place. [`Mind`],
//!   [`MindBudget`], [`MindCounts`], [`rethink`], [`behaviour_done`] and
//!   [`MindPlugin`]: a holder that scores the adverts near it by its
//!   `minds` entry's considerations, through curves and compensated for
//!   their count, weighted by a stat's lines in the candidate's context,
//!   with inertia and keyed ties, and runs the winner's `behaviours` entry:
//!   `go`, `use`, `wait`, `cue` and `release` steps that abort and release
//!   its place, or a game's state machine in their place.
//!   [`explain_choice`], [`ChoiceRecord`], [`CandidateRecord`] and
//!   [`ConsiderationRecord`]: a mind's choice as it scores it, each
//!   consideration's reading, the weight's lines and the winner, printed as
//!   the simulation design's §10.3 table and kept in [`KitExplain`].
//!   [`cover_points`]: the places a holder's footprint stands on its
//!   navigator's grid beside a blocked cell that blocks its line to a
//!   threat, which a mind's `cover` offers as adverts of one place, its
//!   `threat`, `cover`, `flank` and `range` inputs reading them.
//!   [`Squad`], [`Squads`], [`SquadBoard`], [`SquadThreat`], [`squad_of`]
//!   and [`SquadPlugin`]: members of one id share a board, its freshest
//!   hostile sighting told to each and its centre the flank's line, its
//!   morale falling by each death and breaking once under its line.
//!   [`Neighbours`] and [`neighbours_within`]: one index a step over every
//!   mover's, perceiver's and mind's point, bodiless ones included, by
//!   square cells in a fixed order, which perception's sharing and hearing
//!   read in place of their scans. [`AiDetail`], [`AiBand`] and [`ai_band`]:
//!   each member near or far by its distance to the view, a far one's
//!   looks, rechecks and searches for a moving goal rarer. [`AiQueue`],
//!   [`AiWork`] and [`AiBudget`]: one queue of the AI's deferred work, its
//!   looks, choices, searches and refreshes, each lane served near before
//!   far and oldest first under its budget or a step cap's share.
//!   [`Pattern`], [`PatternPlugin`], [`explain_steer`], [`SteerRecord`],
//!   [`SteerDirection`] and [`CrowdCounts`]: a top-down mover steered by
//!   context, its `patterns` entry's contributors (its navigator's path,
//!   seek, flee, wander, keep range, strafe, follow, separation, alignment,
//!   cohesion, a passing side, walls, hazards and areas) writing interest
//!   and danger over its directions and a queue cutting its speed behind a
//!   neighbour ahead, each holder mapped alone on the workers from the
//!   step's snapshot and applied in the World's order. [`Surround`],
//!   [`SurroundRing`], [`Formation`], [`Slots`], [`HeldSlot`], [`SlotKind`]
//!   and [`slot_of`]: rings of slots about a target and offsets in an
//!   anchor's frame, each held by one holder whose `surround` or
//!   `formation` contributor aims there, taken nearest first in the World's
//!   order and kept until a drop. [`Influence`], [`InfluencePlugin`] and
//!   [`influence_at`]: each `influence` layer's value over the cells of the
//!   placements its sources stand on, refreshed in the queue's lane and
//!   decaying between, which a pattern's `influence` contributor reads as
//!   danger and a mind's `influence` input as a candidate's level.
//!   Relations (redo 8.14's second plan): [`Relations`], [`FactionTable`],
//!   [`Stance`], [`stance`], [`hostile`], [`Who`] and [`RelationsPlugin`]:
//!   a character's faction, whose `factions` entry gives its members'
//!   stance toward each other faction, one-sided, behind one hostility
//!   query that sight, sharing, minds' and squads' `hostile`, a `nearest`
//!   target, conditions, a mind's `stance` input and an influence layer's
//!   `faction` read; a `Who` is a tag filter with an optional stance.
//!   [`opinion`], [`add_opinion`] and [`set_opinion`]: a character's
//!   opinion of another, −100 to 100, sparse and bounded, or a member
//!   counter its faction links for rated characters; a rated character's
//!   reputation is a game counter. `stance` reads opinion, then
//!   reputation, then the matrix, the first band that is not neutral; the
//!   cue action, condition form and mind input `opinion` write and read it.
//!   [`AttackTokens`] and [`TokensPlugin`]: a target's attack tokens by
//!   kind, which a behaviour's `attack` step takes before it closes and
//!   gives back after its strike, a nearer waiter taking an unstruck
//!   holder's. [`ThreatTable`] and [`ThreatPlugin`]: a holder's threats
//!   by entity, from the damage each deals it, its closeness and taunts,
//!   halving each half-life, which the mind input `threat_level` reads.
//!   [`make_act`] and [`Acts`]: an act of the `acts` kind, which its
//!   victim and the perceivers with relations that see its actor witness,
//!   keeping a record, moving their opinion of the actor and a rated
//!   actor's reputation, and which sharing tells once; the cue action
//!   `act`, the cue event `witnessed` and the mind input `witnessed`;
//!   [`Witnessed`], the event each record kept sends, seen or told, with
//!   where the act was done, when, and who told of it. [`tell`] has one
//!   character report an act to another and [`tell_lie`] has it make one up;
//!   `relations`' `acts` and `keep` say how many a holder keeps and how long.
//!   [`describe_agent`]: one character's faction, opinions, records,
//!   tokens, slot, meeting and threats, which the `agent` probe reads.
//! - **Lifecycle.** [`Lifetime`] and [`LifetimePlugin`]: an entity
//!   despawned once its time on the game clock has passed. [`hit_stop`],
//!   [`stopped`], [`HitStops`] and [`HitStopPlugin`]: an entity's own time
//!   stopped for a few steps from the next while the World runs on, its
//!   movement, windows and timers waiting, its intent holding with its
//!   presses kept for its first free step, and its clips holding.
//!   [`DespawnOutside`] and [`DespawnOutsidePlugin`]: one despawned once it
//!   leaves a world-space box or the camera's view. [`Spawner`] and
//!   [`SpawnerPlugin`]: a prefab spawned at an entity's position once per
//!   interval of game time. [`Waves`], [`start_waves`] and [`WavesPlugin`]:
//!   a schedule of waves, each wave's groups spawned at points in turn, the
//!   next starting after the last clears and rests or at its own time.
//!   [`Cooldown`], [`CooldownElapsed`] and
//!   [`CooldownPlugin`]: a repeating countdown with an optional jitter.
//!   [`SpawnChildren`] and [`SpawnChildrenPlugin`]: prefabs spawned once
//!   as an entity's children. [`KIT_DESPAWN`]: the kit's end-of-step
//!   despawn, which takes what the step's items ended after the step's
//!   spawns from them.
//! - **Overlap.** [`Zone`], [`ZoneEntered`] and [`ZonePlugin`]: a sensor
//!   entered by the entities whose tags pass its filter. [`TriggerZone`]
//!   and [`TriggerEntered`]: a sensor of one game type entered by an entity
//!   of another. [`HitShape`], [`Hitbox`], [`Hurtbox`], [`Struck`] and
//!   [`HitPlugin`]: hit shapes on the kit's grid, each hit tested over the
//!   step's motion, so a fast bolt skips nothing; a windowed hitbox hits
//!   while an ability or `arm` keeps it open. [`ContactDamage`],
//!   [`ContactTouch`] and [`ContactDamagePlugin`]: a hazard or an aura that
//!   hurts what it touches, again each interval. [`Projectile`],
//!   [`ProjectileExpired`], [`ProjectileBounced`], [`ProjectilePassed`],
//!   [`WallContact`] and [`ProjectilePlugin`]: a bolt that ends at its first
//!   hit, its first wall or its range, unless it pierces, turns at a wall in
//!   its bounce layers or passes one in its pass layers; a volley's rounds
//!   and their children strike a target once, fork in two and chain to the
//!   nearest target left, at most 64 alive.
//!   [`Pickup`], [`PickedUp`] and [`PickupPlugin`]: collected once, drawn in
//!   by a magnet. [`Interactor`], [`Interactable`], [`Interacted`] and
//!   [`InteractPlugin`]: the nearest interactable in reach whose filters
//!   pass takes an interactor's focus, a press of its slot sends
//!   `interacted`, and a prompt over the focus names the binding to press.
//! - **Damage.** [`Health`], [`damage`], [`heal`], [`Hit`], [`Damaged`],
//!   [`Healed`], [`HitFlash`] and [`HealthPlugin`]: health with an
//!   invulnerability window, a death policy and a hit flash on the
//!   engine's `damage_flash` material ([`HIT_FLASH_MATERIAL`]). [`DamageRequest`]
//!   and [`HealRequest`]: the damage pipeline that hitboxes, contact damage,
//!   projectiles and a game's Rust share, whose requests carry a source,
//!   damage types, a position, a knockback and a crit flag and resolve at
//!   once or once a step in sorted order, through [`Resist`] and a
//!   [`Shield`] to health. A hit is a list of [`DamagePart`]s, each an
//!   amount with its damage types, which the game declares in the
//!   `damage_types` data kind, none named by the kit: each part goes
//!   through [`Conversion`], [`Penetration`] and the target's [`Resist`],
//!   with its modifiers, on its own, then the parts fall once through the
//!   shield and health, a [`DamagedPart`] out for each part and one
//!   [`Damaged`] for the hit, each carrying its [`DamageKinds`], and an
//!   [`ImmunePart`] for each part an immunity dropped. [`Effect`],
//!   [`Effects`], [`EffectRequest`], [`EffectApplied`], [`EffectExpired`]
//!   and [`EffectsPlugin`]: timed, infinite or instant changes an entity
//!   carries, the `effects` data kind and scene component: a periodic
//!   payload that passes the window, stacks, modifiers on its stats and
//!   resistances, granted and blocking tags, a scale curve and a
//!   transition at the end, which the cue action `effect` applies; with an
//!   intensity, a status, built by its requests' amounts and status
//!   effect, worn by its decay, granting bands and burning a fuel stat.
//! - **Chemistry.** [`Interaction`], [`Output`], [`Reaction`], [`Chemistry`]
//!   and [`ChemistryPlugin`]: the `interactions` kind's rules from a
//!   stimulus (a landed hit's damage type, a status's or an output's
//!   emission in a radius, a body's impact, the light at a point, or a
//!   game's tag, sent by [`stimulate`]) on a receiver's tags to a fixed
//!   list of outputs (build, by a fixed amount or the hits and relative to
//!   a stat of the receiver's, apply, remove or consume a status, damage,
//!   spawn, emit, a game's handler), through a saved, bounded and capped
//!   queue; a status's `on_end` and a band's `enter` run their own, and a
//!   hit's damage-over-time base fixes a status's rate. [`explain_reaction`]
//!   and [`ReactionRecord`]: why a stimulus met its rule, or none, on an
//!   entity or a tile cell, while the World holds [`KitExplain`].
//! - **React.** [`Cues`], [`CueAction`], [`CueEvent`], [`CuesOnEvent`] and
//!   [`CuesPlugin`]: the one way to react to events in data, an entity's
//!   `cues` and the shared `cue_rules` kind, whose `effect` action applies
//!   an effect to the subject or the other entity; [`CueListener`], an
//!   opt-in resource that quiets the cues' sounds by their distance from
//!   it. [`WorldCue`]: a `world_cues` entry played by name at a point.
//!   [`WeightedTable`]: the `loot_tables` kind that a cue's `roll`
//!   draws drops from. [`Counters`],
//!   [`Flags`] and [`CountersPlugin`]: named counts and switches, an
//!   entity's or the game's, that cues write. [`Level`], [`Offers`],
//!   [`LevelUp`] and [`LevelPlugin`]: a counter climbed along a curve,
//!   each level up an event and a draw of offers, an effect or an ability
//!   the game's choice applies; the `offers` data kind and the `level`
//!   scene component.
//! - **Story.** [`Condition`]: a closed condition in data, read on the
//!   subject, the other entity or the game, which the story's `when`s and a
//!   cue rule's take.
//!   [`Speaker`], [`Conversation`] and [`DialoguePlugin`]: the `speakers`
//!   and `dialogue` kinds, checked to their field paths. [`talk`],
//!   [`Dialogue`], [`Talk`] and [`TalkLine`]: a conversation run by calls,
//!   its lists applied at the call, started in data by the `dialogue` cue
//!   action; [`add_speaker_name`] has a speaker's name asked of its entity.
//!   [`Barks`] and [`SayPlugin`]: a line the `say` action barks
//!   over an entity. [`Quest`], [`Quests`], [`QuestStatus`],
//!   [`QuestChanged`] and [`QuestsPlugin`]: quests on a holder or the
//!   game, their stages completed by objectives or the `quest` action, their
//!   rewards run in order. [`Cutscene`], [`Cutscenes`], [`CutsceneEnded`]
//!   and [`CutscenePlugin`]: the `cutscenes` kind, its steps run in order on
//!   the game clock, started by [`cutscene::play`] or the `cutscene` cue
//!   action and ended at once by [`cutscene::skip`]. The umbrella's
//!   `tungsten::story` draws the box and the journal and skips a cutscene
//!   on Cancel.
//! - **Items.** [`ItemBase`], [`Affix`], [`Item`], [`built`] and
//!   [`ItemsPlugin`]: the `item_bases` and `affixes` kinds and an item
//!   instance checked at load, built into its name and lines; [`Spoils`]
//!   and [`freshness`]: food that spoils by world time, a stage's use list
//!   running in place of its base's. [`Inventory`],
//!   [`give`], [`take`], [`move_item`], [`use_item`], [`use_item_on`] and
//!   [`use_item_at`]: a bag of cells and worn slots, each worn item one
//!   status apart from every other, a slot at a site of its wearer's body
//!   ([`Inventory::with_slot_at`]) keeping its item's grants for the rules
//!   matched there. [`Item::data`] and [`set_item_data`]: what a game keeps
//!   on an item, a donor's name or a seed, kept with it. [`Item::condition`]
//!   and [`set_item_condition`]: how much of its lines a worn-down item
//!   still gives. [`GroundItem`] and [`drop_item`]: an item lying on a
//!   pickup, labelled by its rarity. [`Shop`], [`open_shop`], [`buy`],
//!   [`sell`] and [`ShopsPlugin`]: the `shops` kind and one visit at a time,
//!   opened in data by the `shop` cue action. The umbrella's
//!   `tungsten::items` draws the inventory and the shop.
//! - **Build.** [`build::BuildPlugins`]: the opt-in build domain
//!   (`D-331`, `D-332`), added after the kit's set. [`build::Support`] and [`build::SupportsPlugin`]:
//!   the `supports` kind, linked to a skill by its holder's entry or
//!   [`Abilities::link`], applying its lines and added tags at each use
//!   while its filter passes the skill's own tags and its group is free,
//!   each link's outcome in the sheet's [`SupportRecord`]s.
//!   [`build::PassiveTree`], [`build::Passives`] and
//!   [`build::PassivesPlugin`]: the `passive_trees` kind and the
//!   `passives` component, whose nodes [`build::allocate`] and
//!   [`build::refund`] change by the points a counter holds, each node's
//!   lines on its holder under `passive:<node>`. [`build::explain_stat`]
//!   and [`build::explain_hit`]: why a stat reads what it does, by an
//!   entity's read or a skill's sheet, and a target's recent hits from
//!   [`KitExplain`]'s ring, each from `&World`. [`build::Rarity`] and
//!   [`build::ItemGenPlugin`]: the `rarities` kind, each item rarity's
//!   weight, affix counts and caps, word lists and unique fallback, and
//!   [`build::Unique`], the `uniques` kind. [`build::add_handler`]: named
//!   Rust handlers a unique or a support calls on one of five
//!   [`build::Hook`]s, equip, use, hit, kill and chain, run by
//!   [`build::HANDLERS`]. [`build::roll_item`] and [`build::ItemRoll`]:
//!   an item rolled from a seed of two draws and saved whole, its affixes
//!   weighed by its base's tags and the roll's carried ones, with
//!   [`build::affix_pool`], each affix's chance; and the `roll_item` cue
//!   action that lays a kill's drops.
//!   [`build::MonsterRarity`] and [`build::MonsterRarityPlugin`]: the
//!   `monster_rarities` kind and the `monster_rarity` component, a
//!   monster's rarity and affixes rolled at its first step and worn as an
//!   item's lines. [`build::explain_item`]: an item's base, rarity,
//!   affixes or unique, block and lines by its uid, from `&World`.
//! - **Sim.** [`sim::SimPlugins`]: the opt-in simulation domain, added
//!   after the kit's set. [`sim::SimClock`] and [`sim::Calendar`]: world
//!   time in integer milliseconds by the steps that run, with seasons, a
//!   [`sim::Weather`] timeline and the ambient, a run's from
//!   [`sim::begin_run`] to [`sim::end_run`]. [`sim::SimState`]: a
//!   holder's dynamic stats as spans in closed form between events,
//!   declared in the `stats` kind with bands and derived values, which
//!   [`sim::settle`], [`sim::changed`] and [`sim::add_delta`] keep exact
//!   through a game's own changes. Sim statuses with a signed rate, four
//!   holder-side factor stats, [`sim::BodyPlan`]s whose sites a hit, a
//!   status and [`use_item_at`] carry, and [`sim::Space`]s with
//!   membership, occupant statuses and contributions; [`sim::skip`] runs
//!   to a time, a watched holder's wake or a storyteller's firing no rule of
//!   the game's answers ([`sim::on_firing`]), and it and an area's
//!   [`sim::catch_up`] run minded holders in abstract mode, activities chosen
//!   on a five-minute grid.
//!   [`sim::set_priority`]: a job's priority as a weight line;
//!   [`sim::Stockpile`]s, whose cells a haul's `pick_up`, `go: "drop"` and
//!   `drop` fill with ground items carried as [`sim::Hauling`] cargo;
//!   [`sim::Blueprint`]s, hauled to and built by skill into tiles; and a
//!   [`sim::Storyteller`] ([`sim::start_storyteller`]) pacing world cues by
//!   wealth and time; a [`sim::Population`] of an area's members, made by
//!   the `populations` kind at its first load and kept as rows while it is
//!   unloaded; [`sim::Tier`]s, whose far characters drop their bodies,
//!   sensors and interactors and walk bodiless, 32 a step each way by
//!   [`AiDetail`]'s bands. [`StatId`] reads a stat by its
//!   name's hash. The umbrella's `tungsten::sim::skip` refuses while a
//!   screen change waits.
//! - **Present.** [`AnimationPlugin`]: an animated sprite, whose
//!   `AnimationState` writes its current frame into `Sprite.asset_id`.
//!   [`CharacterAnimator`], [`Clips`], [`ClipRule`] and
//!   [`CharacterAnimatorPlugin`]: the clip a character's motion and facing
//!   pick, rules over tags and motion, and one-shots over both. [`Facing`] and
//!   [`FacingPlugin`]: the way an entity faces, turning it when asked.
//!   [`AtPoint`] and [`AtPointPlugin`]: a child at a named point of its
//!   parent's drawn sprite each frame, a light on it with it, `at_point`.
//!   [`Pieces`], [`Piece`] and [`PiecesPlugin`]: a body drawn as one with
//!   the pieces it wears, each one's picture picked by the body's frame.
//!   [`Looks`], [`TagLook`] and [`LooksPlugin`]: looks an entity shows
//!   while its tags pass a filter, growing in over their time and mirrored
//!   by its facing. [`HealthBar`] and [`HealthBarPlugin`]: a bar over an
//!   entity showing its health's share.
//!   [`DepthSort`] and [`DepthSortPlugin`]: a sprite sorted by how low it
//!   stands. [`CameraTarget`] and [`CameraTargetPlugin`]: the marker the
//!   camera follows. [`CameraRigPlugin`] and [`CameraRigId`]: a camera rig
//!   in data, `camera_rig`; [`CameraZone`], a zone that raises its rig while
//!   something is inside, `camera_zone`. [`SoundOnEvent`]: a manifest sound played once per
//!   event. [`LabelStyle`], [`float_label`] and [`float_label_on`]: how a
//!   cue's `label`, or a game's own code, floats an amount, on a floor. [`burst`], [`ParticleBurst`],
//!   [`BurstBudget`] and [`BurstPlugin`]: a one-off particle burst under a
//!   budget, a cue's `burst` or a game's own.
//! - **Transform.** [`spawn_child`], [`Parent`], [`Children`],
//!   [`LocalOffset`], [`despawn_recursive`] and [`HierarchyPlugin`]: the
//!   hierarchy that moves children with their parents' positions after the
//!   physics sync. Physics bodies live on root entities (`D-132`).
//!   [`BodyPoints`], [`point`] and [`PointsPlugin`]: named points on a body,
//!   given or its sprite's, read mirrored while it faces left, `points`.
//!
//! # Seeing the kit
//!
//! Every kit component has inspector rows, which the umbrella's inspector
//! prints for a picked entity. [`KitDebugPlugin`] draws each item with a
//! shape through core's `DebugDraw` while the [`KitDebug`] resource is on.
//! Each scene component has a [`ComponentDescription`] in the
//! [`KitDescriptions`] resource, as does each shape its fields refer to:
//! its fields with their types and defaults, its events and the genres
//! that use it, rendered into
//! `api/tungsten-kit-components.txt` by `just api` and compared by
//! `just api-check`, so a changed default or a renamed field is a visible
//! diff (`D-107`). A test holds each description to its DTO: the sample
//! round-trips to the described defaults, every enum variant deserializes
//! and every numeric field refuses what lies outside its bounds.
//!
//! The engine's genre fixtures (`crates/tungsten/tests/fixtures/kit/`) are
//! the cookbook: one folder of prefabs and data per genre, each item in at
//! least two of them.

#![deny(missing_docs)]

mod ai;
pub mod build;
mod chemistry;
mod damage;
mod foundation;
mod intent;
mod items;
mod lifecycle;
mod motion;
mod nav;
mod overlap;
mod present;
mod react;
pub mod sim;

/// Cutscenes' calls (8.1's third plan): [`play`](cutscene::play) one,
/// [`skip`](cutscene::skip) the running one, read which one
/// [`running`](cutscene::running).
pub mod cutscene {
    pub use crate::story::cutscene::{play, running, skip};
}
mod story;
mod transform;

pub use ai::acts::{Acts, Witnessed, make_act, tell, tell_lie};
pub use ai::agent::{AgentAct, AgentMeeting, AgentRecord, describe_agent};
pub use ai::behaviour::{BEHAVE, behaviour_done};
pub use ai::choice::{
    CandidateRecord, ChoiceRecord, ConsiderationRecord, EXPLAIN_CHOICE, explain_choice,
};
pub use ai::cover::cover_points;
pub use ai::detail::{AI_QUEUE, AiBand, AiBudget, AiDetail, AiQueue, AiWork, ai_band};
pub use ai::influence::{INFLUENCE, Influence, InfluencePlugin, influence_at};
pub use ai::meetings::{Meet, Meeting, meeting_of};
pub use ai::mind::{Mind, MindBudget, MindCounts, MindPlugin, THINK, rethink};
pub use ai::neighbours::{NEIGHBOURS, Neighbours, neighbours_within};
pub use ai::noise::{Noises, make_noise, make_noise_on};
pub use ai::pattern::{
    CrowdCounts, Pattern, PatternPlugin, STEER, SteerDirection, SteerRecord, explain_steer,
};
pub use ai::perception::{PERCEIVE, Perception, PerceptionCounts, PerceptionPlugin, Recall, Sense};
pub use ai::relations::{
    FactionTable, OPINION_LIMIT, RELATIONS, Relations, RelationsPlugin, Stance, Who, add_opinion,
    hostile, opinion, set_opinion, stance,
};
pub use ai::slots::{Formation, HeldSlot, SlotKind, Slots, Surround, SurroundRing, slot_of};
pub use ai::smart::{
    Advert, PressUse, Reservation, Reservations, SMART_OBJECTS, SmartObject, SmartObjectsPlugin,
    Stock, UseRefused, Work, press_use, release_place, reservation_of, reserve, reserved,
    use_advert,
};
pub use ai::squad::{SQUADS, Squad, SquadBoard, SquadPlugin, SquadThreat, Squads, squad_of};
pub use ai::threat::{THREAT, ThreatPlugin, ThreatTable};
pub use ai::tokens::{AttackTokens, TokensPlugin};
pub use chemistry::blast::{Blast, blast};
pub use chemistry::explain::{
    OutputRecord, ReactedOn, ReactionRecord, RuleOutcome, RuleRecord, explain_reaction,
};
pub use chemistry::{
    CHEMISTRY, CHEMISTRY_TICK, Chemistry, ChemistryPlugin, ChemistryStats, Interaction, Output,
    Reaction, TileCell, TileStatusView, TileStatuses, apply_tile_status, end_tile_status,
    stimulate,
};
pub use damage::defense::{Resist, SHIELD_TICK, Shield};
pub use damage::effects::{
    Applied, EFFECT_RESOLVE, EFFECT_TICK, Effect, EffectApplied, EffectExpired, EffectInstance,
    EffectRequest, Effects, EffectsPlugin, Expire, Refresh, Scaled, end_effect, end_effect_serial,
};
pub use damage::health::{
    Damaged, DamagedPart, HEALTH_TICK, HIT_FLASH_MATERIAL, HIT_FLASH_TICK, Health, HealthPlugin,
    Hit, HitFlash, ImmunePart, damage, kill,
};
pub use damage::kinds::{Conversion, DamageKinds, Penetration};
pub use damage::pipeline::{
    DAMAGE_RESOLVE, DamagePart, DamageRequest, HealRequest, Healed, HitPrep, Side, add_hit_prep,
    heal,
};
pub use foundation::curve::Curve;
pub use foundation::debug::{KIT_DEBUG_DRAW, KitDebug, KitDebugPlugin};
pub use foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, KitDescriptions,
};
pub use foundation::explain::{
    CritRecord, EXPLAIN_RECORDS, ExplainRecord, HitPartRecord, HitRecord, InertReason, KitExplain,
    LineOutcome, LineRecord, OriginStep, PartOrigin, PartRecord, ReadAt, ResistRecord, SheetRecord,
    StatRecord, SupportRecord,
};
pub use foundation::lines::{Line, Per, Read, Scope, Sums, TagSet};
pub use foundation::phases::{
    KIT_INTENT, KIT_MOVE, KIT_OVERLAP, KIT_PRESENT, KIT_REACT, KIT_RESOLVE, KIT_TICK, Phase,
    ensure_phases,
};
pub use foundation::plugins::KitPlugins;
pub use foundation::rng::{KitRng, keyed_draw, keyed_unit};
pub use foundation::saved::UNSAVED_COMPONENTS;
pub use foundation::source::{Source, SourcePlugin};
pub use foundation::stats::{Modifier, STATS_APPLY, StatId, Stats, StatsPlugin};
pub use foundation::tags::{TagFilter, Tags, TagsPlugin};
pub use foundation::trace::{KIT_TRACE_STEP, KitTrace, TraceEntry, TraceKind};
pub use foundation::world_sources::{WorldSource, WorldSources};
pub use intent::ability::{
    ABILITY_TICK, Abilities, AbilitiesPlugin, Ability, AbilityReady, AbilityRefused, AbilityTarget,
    AbilityUsed, Conduct, Conducted, Conduction, Direction, Lob, Payload, Place, SpawnWith,
    Trigger, Used, conduct_from, conductions, lob_velocity, use_ability,
};
pub use intent::action_input::{ACTION_INPUT, ActionInput, ActionInputPlugin, Intent};
pub use intent::aim::{AIM, Aim, AimPlugin};
pub use intent::cursor::{cursor_floor, cursor_to_world};
pub use intent::sheet::{Delivery, Skill, SkillLine};
pub use intent::state_machine::{StateMachine, StateMachinePlugin};
pub use intent::volley::Volley;
pub use intent::weapon::Weapon;
pub use items::ItemsPlugin;
pub use items::affix::{Affix, AffixKind, AffixTier, AffixWeight};
pub use items::base::{BuiltLine, ItemBase, Spoils, WeaponBlock};
pub use items::ground::{GROUND_ITEM_LABELS, GROUND_ITEM_TICK, GroundItem, drop_item};
pub use items::inventory::{
    Inventory, ItemLedger, ItemPlace, ItemRefusal, WornSlot, count_of, give, give_item, inventory,
    move_item, set_item_condition, set_item_data, take, use_item, use_item_at, use_item_on,
};
pub use items::item::{BuiltItem, Item, RolledAffix, built, freshness};
pub use items::shop::{
    Pays, PriceScale, Shop, ShopClosed, ShopEntry, ShopOpened, ShopRefusal, ShopVisit, ShopsPlugin,
    buy, end_shop, open_shop, price_of, sell, shop_stock, visit,
};
pub use lifecycle::cap::{Admission, Cap, CapPlugin, Past, admit_spawn, cap_refuses};
pub use lifecycle::children::{SPAWN_CHILDREN, SpawnChildren, SpawnChildrenPlugin};
pub use lifecycle::cooldown::{COOLDOWN_TICK, Cooldown, CooldownElapsed, CooldownPlugin};
pub use lifecycle::despawn::{DESPAWN_OUTSIDE, DespawnOutside, DespawnOutsidePlugin, WorldBounds};
pub use lifecycle::ended::KIT_DESPAWN;
pub use lifecycle::hit_stop::{
    HIT_STOP_HOLD, HIT_STOP_PRESENT, HIT_STOP_RELEASE, HIT_STOP_TICK, HitStopPlugin, HitStops,
    hit_stop, stopped,
};
pub use lifecycle::lifetime::{LIFETIME_TICK, Lifetime, LifetimePlugin};
pub use lifecycle::spawner::{SPAWNER_TICK, Spawner, SpawnerPlugin};
pub use lifecycle::waves::{WAVES, Waves, WavesPlugin, start_waves};
pub use motion::carry::{Hold, carried_by, carrier_of, carry, release};
pub use motion::drive::centre_of;
pub use motion::follow::{FOLLOW, Follow, FollowPlugin};
pub use motion::knockback::{KNOCKBACK, Knockback, KnockbackPlugin, knock_back};
pub use motion::linear::{LINEAR_MOTION, LinearMotion, LinearMotionPlugin};
pub use motion::orbit::{ORBIT, Orbit, OrbitPlugin};
pub use motion::oscillator::{OSCILLATOR, OSCILLATOR_PRESENT, Oscillator, OscillatorPlugin};
pub use motion::path::{PATH_FOLLOW, PathEnd, PathFollower, PathFollowerPlugin};
pub use motion::platformer::{
    PLATFORMER_CONTROLLER, PlatformerController, PlatformerControllerPlugin,
};
pub use motion::reach::route_findings;
pub use motion::speed_limit::{SPEED_LIMIT, SPEED_LIMIT_SETTLE, SpeedLimit, SpeedLimitPlugin};
pub use motion::stay_in_view::{STAY_IN_VIEW, StayInView, StayInViewPlugin};
pub use motion::steering::{STEERING, Steering, SteeringPlugin};
pub use motion::target::Target;
pub use motion::top_down::{TOP_DOWN_MOVER, TopDownMover, TopDownMoverPlugin, steered_direction};
pub use motion::wrap::{WRAP, Wrap, WrapPlugin};
pub use nav::door::{Door, LinkError, take_link};
pub use nav::grid::{NavBudget, NavGrids};
pub use nav::navigator::{NAVIGATE, NavGoal, NavPlugin, Navigator, navigate};
pub use nav::search::{NavEnd, NavPath, find_path};
pub use nav::walker::{Ahead, WALKER, Walker, WalkerPlugin};
pub use overlap::cone::Cone;
pub use overlap::contact::{CONTACT_DAMAGE, ContactDamage, ContactDamagePlugin, ContactTouch};
pub use overlap::hit::{HIT_GRID, HITBOX_TICK, HitPlugin, HitShape, Hitbox, Hurtbox, Struck};
pub use overlap::impact::{
    IMPACT_DAMAGE, IMPACT_RECORD, ImpactDamage, ImpactDamagePlugin, Impacted, step_velocity,
};
pub use overlap::interact::{
    INTERACT, INTERACT_PROMPT, InteractPlugin, Interactable, Interacted, Interactor,
};
pub use overlap::pickup::{PICKUP_MAGNET, PICKUP_TICK, PickedUp, Pickup, PickupPlugin};
pub use overlap::projectile::{
    PROJECTILE_TICK, Projectile, ProjectileBounced, ProjectileExpired, ProjectilePassed,
    ProjectilePlugin, WallContact,
};
pub use overlap::trigger::{TriggerEntered, TriggerZone};
pub use overlap::zone::{ZONE_TICK, Zone, ZoneEntered, ZonePlugin};
pub use present::animation::{ANIMATION_TICK, AnimationPlugin};
pub use present::at_point::{AtPoint, AtPointPlugin, POINT_FOLLOW};
pub use present::burst::{
    BURST_CLEANUP, BurstBudget, BurstPlugin, ParticleBurst, burst, burst_with,
};
pub use present::camera::{
    CAMERA_RIG, CAMERA_TARGET, CAMERA_ZONE, CameraRigId, CameraRigPlugin, CameraTarget,
    CameraTargetPlugin, CameraZone,
};
pub use present::character::{
    CHARACTER_ANIMATOR, CharacterAnimator, CharacterAnimatorPlugin, ClipRule, Clips,
};
pub use present::depth::{DEPTH_SORT, DepthSort, DepthSortPlugin};
pub use present::facing::{FACING, Facing, FacingPlugin, face_toward};
pub use present::health_bar::{HealthBar, HealthBarPlugin};
pub use present::labels::{LABEL_TICK, LabelStyle, float_label, float_label_on};
pub use present::looks::{
    EFFECT_LOOK, EFFECT_LOOK_LATE, Look, Looks, LooksPlugin, Overlay, TagLook,
};
pub use present::pieces::{PIECES_DRESS, Piece, Pieces, PiecesPlugin};
pub use present::sound::SoundOnEvent;
pub use react::counters::{Counters, CountersPlugin, Flags};
pub use react::cues::{CUES, CueAction, CueEvent, CueListener, Cues, CuesOnEvent, CuesPlugin};
pub use react::level::{LEVEL_TICK, Level, LevelPlugin, LevelUp, Offer, Offers};
pub use react::loot::WeightedTable;
pub use react::world_cues::WorldCue;
pub use story::condition::Condition;
pub use story::cutscene::{
    CUTSCENE_MOVE, CUTSCENE_PRIORITY, CUTSCENE_TICK, Cutscene, CutsceneEnded, CutscenePlugin,
    Cutscenes,
};
pub use story::dialogue::{Conversation, DialoguePlugin, Speaker};
pub use story::quests::{
    QUEST_TICK, Quest, QuestChanged, QuestState, QuestStatus, Quests, QuestsPlugin,
};
pub use story::runner::{
    Dialogue, DialogueEnded, DialogueStarted, SpeakerName, Talk, TalkLine, add_speaker_name, talk,
};
pub use story::say::{Barks, SAY_TICK, SayPlugin};
pub use story::travel::{
    Travel, TravelError, TravelRequest, destination, may_travel, request_travel,
};
pub use transform::hierarchy::{
    Children, HierarchyPlugin, LocalOffset, Parent, TRANSFORM_PROPAGATE, TRANSFORM_PROPAGATE_LATE,
    despawn_recursive, spawn_child,
};
pub use transform::points::{BodyPoints, PointsPlugin, point};

/// The plugins, components, events and helpers in one import:
/// `use tungsten::kit::prelude::*;`. The system-name constants stay at the
/// root.
pub mod prelude {
    pub use crate::build::BuildPlugins;
    pub use crate::{
        Abilities, AbilitiesPlugin, Ability, AbilityTarget, AbilityUsed, ActionInput,
        ActionInputPlugin, Aim, AimPlugin, AnimationPlugin, Applied, AtPoint, AtPointPlugin,
        BodyPoints, BurstBudget, BurstPlugin, CameraRigId, CameraRigPlugin, CameraTarget,
        CameraTargetPlugin, CameraZone, Cap, CapPlugin, CharacterAnimator, CharacterAnimatorPlugin,
        Chemistry, ChemistryPlugin, Children, ClipRule, Clips, Conduct, Cone, ContactDamage,
        ContactDamagePlugin, Conversion, Cooldown, CooldownElapsed, CooldownPlugin, Counters,
        CountersPlugin, CueAction, CueEvent, CueListener, Cues, CuesOnEvent, CuesPlugin, Curve,
        DamageKinds, DamagePart, DamageRequest, Damaged, DamagedPart, DepthSort, DepthSortPlugin,
        DespawnOutside, DespawnOutsidePlugin, Direction, Door, Effect, EffectApplied,
        EffectExpired, EffectInstance, EffectRequest, Effects, EffectsPlugin, Expire, Facing,
        FacingPlugin, Flags, Follow, FollowPlugin, HealRequest, Healed, Health, HealthBar,
        HealthBarPlugin, HealthPlugin, HierarchyPlugin, Hit, HitFlash, HitPlugin, HitShape,
        HitStopPlugin, HitStops, Hitbox, Hold, Hurtbox, ImmunePart, Intent, Interaction, KitDebug,
        KitDebugPlugin, KitPlugins, KitRng, KitTrace, Knockback, KnockbackPlugin, LabelStyle,
        Level, LevelPlugin, LevelUp, Lifetime, LifetimePlugin, LinearMotion, LinearMotionPlugin,
        Lob, LocalOffset, Looks, LooksPlugin, Modifier, NavBudget, NavGoal, NavPlugin, Navigator,
        Offer, Offers, Orbit, OrbitPlugin, Oscillator, OscillatorPlugin, Output, Parent,
        ParticleBurst, Past, PathEnd, PathFollower, PathFollowerPlugin, Payload, Penetration,
        Phase, PickedUp, Pickup, PickupPlugin, Piece, Pieces, PiecesPlugin, Place,
        PlatformerController, PlatformerControllerPlugin, PointsPlugin, Projectile,
        ProjectileBounced, ProjectileExpired, ProjectilePassed, ProjectilePlugin, Reaction,
        Refresh, Resist, Scaled, Shield, SoundOnEvent, Source, SourcePlugin, SpawnChildren,
        SpawnChildrenPlugin, SpawnWith, Spawner, SpawnerPlugin, SpeedLimit, SpeedLimitPlugin,
        StateMachine, StateMachinePlugin, Stats, StatsPlugin, StayInView, StayInViewPlugin,
        Steering, SteeringPlugin, Struck, TagFilter, TagLook, Tags, TagsPlugin, Target,
        TopDownMover, TopDownMoverPlugin, TraceEntry, TraceKind, Trigger, TriggerEntered,
        TriggerZone, Used, Walker, WalkerPlugin, WallContact, Waves, WavesPlugin, WeightedTable,
        WorldBounds, WorldCue, Wrap, WrapPlugin, Zone, ZoneEntered, ZonePlugin, burst, carried_by,
        carrier_of, carry, cursor_to_world, damage, despawn_recursive, end_effect, ensure_phases,
        face_toward, find_path, float_label, heal, hit_stop, kill, knock_back, navigate, release,
        spawn_child, start_waves, steered_direction, stimulate, stopped, use_ability,
    };
}

/// Seconds a countdown treats as already over, so a window of whole steps
/// ends on its last step whatever the sum's rounding.
const TIME_EPSILON: f32 = 1e-5;

/// `left` counted down by `dt`, never below 0.
fn count_down(left: f32, dt: f32) -> f32 {
    let rest = left - dt;
    if rest > TIME_EPSILON { rest } else { 0.0 }
}
