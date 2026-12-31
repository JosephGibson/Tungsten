# People

How every person of this game is put together: one skeleton in two builds, clothes that follow it, arms of their own, and everything else hung on a point. So a new look is a line of piece names, and a new weapon is one model and the holds its kind already has. `direction.md` says how a person is drawn, and [`props.md`](props.md#the-clips) what a body must be able to do. In the game's roadmap Step 12d gives the engine what this asks for, Step 13 draws the library, Step 13c puts the Sexton on the same points, and Step 15 rolls the town's people from it and has them mind a drawn weapon. Change a line here only together with the people that follow from it.

The owner settled it in rounds on 2026-12-29 and 30, over a mockup that stays on the machine it was made on, in `examples/04_sexton/target/tungsten/mockup/people/`. They took the stronger of two looks on the second round, the crowd on the fourth, gave their last notes on the fifth, and accepted the sixth, which has them done. In `round6/`, `index.html` shows them moving; `crowd-noon.png`, `crowd-lamp.png` and `everyone.png` show its 31 people, and `changed.png`, `shields.png`, `guns.png` and `one-handed-and-two.png` each weapon in each state. `r6/` is the code that drew them. The pictures settle what a person wears, and how they hold a thing and use it. Step 13 draws them again, to `direction.md`.

## How one is put together

A person is 5 to 18 pictures laid over one another, 13 as a rule: a Warden has the fewest, the Prior the most.

| Piece | A picture for each | Where it goes | Builds |
| --- | --- | --- | --- |
| **The trunk**, and each set of clothes over it | frame of the body, and facing | on the body's own frame | one each |
| **The legs**: a boot, a piston, a stilt | the same | the same | shared |
| **The upper arms**, in a rolled sleeve or a coat's | pose of the arm, and facing | on its shoulder's point | one each |
| **Below the elbow**: a forearm, or a coat's cuff and the hand it lets out | the same | the same | shared |
| **What a hand holds** | hold, and facing | on the same shoulder's point | shared |
| **The head**, and what is on it | facing, upright and bowed | on the neck's point | shared |
| **What is on the chest or the back** | facing, straight and bent | on the neck's point | one each; a weapon put away there is shared |
| **What is on the belt** | facing | on the belt's point | shared |

- **Cut by what hides it.** Each piece is traced alone, and what hides it is cut away, so the pieces read as one drawing. An arm does not know which clothes are behind it: it is cut by a stand-in for the body, and so fits any. This read right in every clip the trial drew: `idle`, `walk`, `work`, `carry` and the fight's. The other clips are not drawn yet.
- **Arms apart from the body.** Whoever walks can take aim, and whoever works can do it with an iron arm, with no new picture of the body.
- **Two builds.** Lean is the one the trial drew. Heavy is to stand on the same joints, broader in the trunk and the upper arm. It is only counted here, so Step 13 shows it beside the lean one before it draws clothes for it. A Warden's plate hides the build, and serves both.

## The clips

The 19 of `props.md`. A clip costs a frame of the body only where no other clip has that body, and a pose of the arm only where no other has that arm. A dash is one that it borrows.

| Clip | Frames | Body, its own | Arms, their own | Notes |
| --- | --- | --- | --- | --- |
| `idle` | 4 | 4 | 1 | 240 ms a frame |
| `walk` | 6 | 6 | 6 | 100 ms a frame, faster or slower as the walker goes |
| `run` | 6 | 6 | 6 | |
| `carry` | 6 | – | 1 | `walk`'s body, both arms about the load |
| `throw` | 3 | – | 3 | the fight's `coil`, `mid` and `through` |
| `stoop` | 3 | 3 | 3 | |
| `reach` | 3 | 1 | 3 | `idle`'s body for the first |
| `work` | 4 | 4 | 4 | 150 ms a frame. Never a Warden |
| `strike` | 4 | – | – | the fight's `coil`, `mid` and `through`, a tool held as a mace is |
| `shovel` | 4 | 4 | 4 | never a Warden |
| `haul` | 4 | 4 | 4 | never a Warden |
| `kneel` | 2 | 2 | 2 | |
| `sit` | 2 | 2 | 2 | |
| `eat` | 3 | – | 3 | `sit`'s body |
| `lie` | 1 | 1 | 1 | |
| `talk` | 3 | – | 3 | `idle`'s body |
| `shoot` | 2 | – | – | the fight's `ready` or `garde`, by [the gun](#in-every-state) |
| `hurt` | 1 | 1 | 1 | |
| `fall` | 4 | 4 | 4 | |
| **The fight** | – | 10 | its holds | below |

That is 52 frames of the body, and 40 of a Warden's plate. The fight's ten stand for every weapon:

- `ready`, two frames that breathe at 520 ms: the left foot ahead, the knees bent, the chest a little turned. `garde`, two more: side-on, the right foot ahead, for a pistol and a thin blade.
- `coil`, wound up. `mid`, half way through the blow. `through`, where it ends, the chest turned the other way and the back foot on its toes.
- `high`, both arms over the head. `slam`, bent deep over the front knee. `lunge`, one long step.

## The points

Four, on every frame of the body. A sheet holds them today, as its `points`. These are the first frame of `idle`, in px from the ground point, right and down:

| Facing | Neck | Belt | Right shoulder | Left shoulder |
| --- | --- | --- | --- | --- |
| `s` | 0.0, -33.0 | 0.6, -22.8 | -4.8, -30.9 | 5.0, -31.3 |
| `se` | 0.5, -33.1 | 0.6, -22.9 | -3.9, -29.8 | 4.8, -32.5 |
| `e` | 1.2, -33.6 | 0.0, -23.1 | 0.7, -28.8 | 0.7, -34.2 |
| `ne` | 0.5, -34.1 | -0.6, -22.9 | 4.6, -30.5 | -4.2, -33.1 |
| `n` | 0.0, -34.2 | -0.6, -22.8 | 4.8, -31.6 | -5.0, -32.0 |

A frame of the body also says which picture a hung piece shows on it:

- the head bowed, where the body leans or nods far; the chest and the back bent, where it bends far;
- the chest and the back a facing further round, where the fight turns them: `garde`, `through` and `lunge` one way, `coil` the other.

A gun has a point of its own at its muzzle, for its flash, and a lantern one at its flame, for its light.

## What covers what

From the back to the front:

1. The dust a slam throws up, then the shade.
2. A flash, where the muzzle is beyond the body.
3. What a hand holds beyond the body.
4. What is on the back, in `s`, `se` and `e`.
5. An arm beyond the body.
6. The trunk, the farther leg, the nearer leg, then the clothes, an apron last. A Warden's plate is all of these at once.
7. What is on the belt.
8. The farther forearm and what its hand holds, where both lie wholly beyond the nearer arm's.
9. The upper arms.
10. What is on the chest; an upper arm raised across it goes over it.
11. The head, its cybernetics, the mask, the hat.
12. The farther forearm and what its hand holds, then the nearer forearm.
13. What is on the back, in `ne` and `n`.
14. The path of a blow, then the nearer thing, which left it.
15. Sparks, and a flash on this side of the body.

The place is the picture's and not the piece's: an arm is behind the body in one hold and before it in the next. So each picture of an arm, and of a thing in a hand, keeps three measures taken as it is traced: whether it is before the body, whether it is over the chest, and how near it is. Two things in two hands are weighed against each other once, for every pair of holds the actions put together, and kept as a table: 2,169 pairs.

## The facings

Five are drawn, `s`, `se`, `e`, `ne` and `n`. The other three, `sw`, `w` and `nw`, are `se`, `e` and `ne` turned over (Q17 of the roadmap). The owner passed it, iron arms and piston legs changing sides with the turn.

A shield may not change sides: it stays on the left arm. So whoever carries one is posed the other way about for those three facings, and then turned over. It takes seven of the fight's frames, the arms and what they hold, drawn once more in `se`, `e` and `ne`, and a line of its own in [the count](#what-it-holds). Standing and walking, their body is turned over as anyone's is.

The Sexton is drawn in all eight today, and his iron arm never changes sides. Whether he keeps all eight is Step 13c's to settle (Q20).

## What they wear

The names are the pieces' IDs.

| Where | Pieces |
| --- | --- |
| **Clothes** | `smock`; `overall`, a works' suit; `coat`, to the shin; `apron`, over a smock or a suit; `plate`, a Warden's, with its own arms, `mail` |
| **Heads** | `shaven`, `pinned`, `bearded`, `heavy`, `wired` |
| **Before the face** | `mask`, a smoke mask; `respirator`; `goggles`; `oculi`, three lenses in an iron plate |
| **Hats** | `cap`, `cloth_head` (a coif), `pilgrim`, `hood`, `cowl`, `pot` (a levy's helmet), `peaked` (an officer's); `visor`, a Warden's helm, in place of the head |
| **Chest** | `cape`, `rig` (a priest's mantle and the hymn-box), `flak` (a padded vest), `bandolier`, `satchel`, `rosary` |
| **Back** | `pack` (bottled air), `organ` (pipes and candles), `halfcape` |
| **Belt** | `kit` (pouches), `book`, `office` (the day's prayers on a strip, sealed), `censer`, `keys` |

Who wears what, for Step 13's first outfits. `r6/cast.py` has a line for each of the 31.

| Who | What tells them |
| --- | --- |
| **Wardens** | Plate and helm, all alike. Rank is what lies over it: keys, a half cape, a bare head under a peaked cap |
| **The clergy** | A long coat in bone, black or madder, the hymn-box, the day's office. The higher they stand, the less is left of them: a novice has one lit eye, a cantor three lenses and an iron arm, the Prior two iron arms and further hands |
| **Censers** | The clergy's soldiers: madder, a cowl, three lenses, both arms iron, an arc gun, claws or a plasma rifle |
| **The levy** | Townsfolk under arms: a works' suit or a field coat in drab, a pot helmet, a padded vest, a beam rifle |
| **Hired blades and raiders** | Coats and suits in drab, peat and rust, a vest, a bandolier, a respirator; revolvers, a rifle, a saw; a hook, an iron jaw, a piston |
| **The works** | A suit and an apron, goggles or a smoke mask, bottled air or a cooling frame; an iron arm or a piston where the work took a limb |
| **The town** | Smocks and coats, a coif, a hood, a pilgrim's hat; a satchel, a rosary, a lantern. They have the least iron of anyone |

## Cybernetics

They go by the body's sites, so a neighbour's and the Sexton's are the same picture on the same point (SX3). Nine of the game's 15 graft bases were drawn:

| Site | Drawn | For Step 13c |
| --- | --- | --- |
| **Head** | `lit_eye`, `two_lenses`, `choir_ear` | – |
| **Torso** | `bellows_lung`, `cooling_frame` | `plated_ribs` |
| **Arm** | `iron_arm`, either side; `hook_arm`, the left | `breech_arm`, `grave_hand`, `quick_hand`; the hook on the right |
| **Leg** | `piston_leg`, either side; `stilt`, the right | `braced_leg`, `iron_shin`; the stilt on the left |

Two more were drawn that are no graft of the game: an iron jaw, and the priests' further hands (`conduits`), three jointed hoses from the back with a taper, a lens and a claw. They are looks until a base is written for them. A graft's piece takes its base's ID.

## What they hold

Each is one model, set in either hand, on the hip or on the back by a line of numbers, so what is in use and what is put away are the same thing. Sizes are in px, long by high, from its own side and without its ink. An adult stands 42.

| Thing | px | Put away | What it is |
| --- | --- | --- | --- |
| **Slug pistol** `slugger` | 10 × 7 | right hip | a square slide, a great muzzle block with a gilt eagle on its cheek |
| **Revolver** `revolver` | 12 × 6 | right hip | six glass chambers with a green charge lit in each, a tube of it under the barrel, a gauge |
| **Beam pistol** `beampistol` | 10 × 6 | right hip | pressed steel, a cell before its guard, a flared lens |
| **Rifle** `longgun` | 28 × 6 | back | a slim laced stock, a bolt, a scope, a prayer slip, a blade under the muzzle |
| **Beam rifle** `beamgun` | 23 × 6 | back | a pressed box in drab, a cell with two lamps, a lens for a bore |
| **Plasma rifle** `plasma` | 21 × 6 | back | blue fire between the coils of a caged throat, a flask under the action |
| **Street gun** `gun` | 24 × 7 | back | the Wardens' pump-action: a wide bore under a holed shield, a ribbed pump, a skull, a tally |
| **Arc gun** `arc` | 24 × 7 | back | three glass valves, a wound bore, two prongs with the arc loose between them |
| **Relic sword** `sword` | 32 × 11 | left hip | a broad blade written down its middle, blue fire along both edges, gilt wings, a saint's skull |
| **Duelling sword** `duel` | 25 × 6 | left hip | a needle of a blade, a pierced brass cup |
| **Combat knife** `knife` | 13 × 3 | before the belly | a clipped point, a saw along its back |
| **Saw sword** `sawsword` | 31 × 10 | back | a chain saw's engine and bar, a guard over the hand; down its back the chain runs under a riveted cover |
| **Saw axe** `sawaxe` | 31 × 16 | back | a flared bit with a chain round its edge, the engine behind it for a weight. Bare iron, no paint |
| **Shock mace** `mace` | 24 × 8 | right hip | one-handed: a short haft, two studded bands with the heat between them |
| **Shock maul** `maul` | 36 × 10 | back | two-handed: a drum in three studded bands, a haft as long as a leg |
| **Storm hammer** `storm` | 33 × 17 | back | two halves of a block of iron, held apart by the light between them |
| **Parish halberd** `halberd` | 66 × 18 | back | a priest's, and a machine: a toothed wheel turns about a lit lens, the bit rides round it on two rams; a skull at the foot of the point |
| **The sign** `crozier` | 59 × 8 | back | an iron staff wound with cable, the parish's sign at its head |
| **Tuned claw** `claw` | 29 × 9 | never | a boxed gauntlet with three skulls, four talons as long as a shin, their edges lit |
| **Shield** `shield` | 14 × 24 | back | a tall bowed wall with cut corners, a barred glass, a gilt eagle. Bare iron within, two ribs and a grip |
| **Lantern** `lantern` | 4 × 8 | left hip | four posts, a hipped lid, a flame |
| **Shovel** `shovel` | 34 × 6 | never | stood on its blade |

A hammer, a crate, a sack and a lit cell are held too, and never put away. A second pistol goes on the left hip.

### In every state

All guns share three states: put away, held, aiming. Weapons for a blow have put away, held, ready, a light blow and a heavy one. Walking, a person keeps the state of their arms.

| Kind | Held | Aiming, or ready | Light, or the shot | Heavy |
| --- | --- | --- | --- | --- |
| **Pistols** | low by the thigh | `garde`, one arm out, the other fist on the belt. The slug pistol alone: `ready`, both hands | the arms thrown up by the kick | – |
| **Long guns** | low across the body | `ready`, at the shoulder | the shoulder driven back; the street gun is then pumped | – |
| **Arc gun** | across the waist | `ready`, from the hip | held on the mark while the arc runs | – |
| **Sword, saws, mace** | point down | `ready`, before the chest | a cut across; a mace strikes | a blow from overhead |
| **Duelling sword** | point down | `garde`, the free hand up behind | a jab | a lunge |
| **Knife** | point down | `ready`, close in | a slash | a stab |
| **Maul, hammer** | over the shoulder | `ready`, both hands, head up | a swing across | a slam that throws up a ring of dust |
| **Halberd, the sign** | upright by the foot, its head up, the edge ahead | `ready`, levelled, the point ahead | a thrust | a sweep right round |
| **Claws** | hanging open | `ready`, one low and back, one high and ahead | a swipe across with the right | both at once, the right down, the left up |
| **Lantern** | low | held up | – | – |

- **With a shield.** Whatever is held in one hand goes with one. A blade's guard is then over the shoulder, a duelling sword cuts as a broad one does, and a pistol is aimed square on. The shield moves with the body: carried low by the side, before them in the guard, forward as they wind up, up under a high blow, swung open to let the blow by.
- **Two pistols** are aimed square on, one in each hand, and fire together.

How long, in ms: before the blow lands, while it does, and after it.

| Kind | Light, or the shot | Heavy |
| --- | --- | --- |
| **Pistols** | 420, 70, 490 | – |
| **Slug pistol, in both hands** | 420, 70, 510 | – |
| **Long guns** | 520, 70, 610 | – |
| **Street gun**, with its pump | 420, 70, 880 | – |
| **Arc gun** | 420, 400, 520 | – |
| **Sword, saws, mace** | 430, 140, 590 | 600, 150, 740 |
| **Duelling sword** | 430, 130, 420 | 580, 90, 780 |
| **Knife** | 330, 120, 440 | 480, 80, 630 |
| **Maul, hammer** | 520, 160, 690 | 740, 590 with its dust, 520 |
| **Halberd, the sign** | 470, 90, 610 | 640, 240, 770 |
| **Claws** | 390, 140, 510 | 570, 150, 710 |

These are the times the owner saw. They are data, so play may change them. Step 10's rule still holds: a foe's first blow comes no sooner than half a second after its warning.

### How a hold is made

- **One line each.** Which stance the body is in, where the fist is, which way the thing lies and its edge, and how far along it the second hand is. `r6/fight.py` has all of them. A new weapon of a kind above needs its model and no new hold.
- **Within reach.** A check lists every hold that asks a limb to be longer than it is. None does. Step 13 keeps the check.
- **Elbows under the shoulders** in a guard. A raised elbow reads as a wing.
- **The free arm works.** It swings the other way as a counterweight, goes to the belt, or rises behind a fencer.
- **To scale.** A long gun is at most two thirds of its bearer's height and no thicker than a forearm.
- **Two alike are never posed alike.** Claws overlap unless one is high while the other is low.

### In the town

What a person has equipped is seen on them, in the hand or put away, and what they hold picks their pose. That is one rule for the Sexton and the townsfolk (SX11).

Nothing makes anyone put a weapon away, in any state or place. But people mind it. A weapon drawn where they are at peace gets a small reaction, and one fired a larger one. How large depends on where it is, and on what whoever sees it thinks of the person who did it. Step 15 builds this.

## How the hard pieces are shaped

- **Plate lies half way between cut and round.** Each plate is the even mix of two solids, one cut from flat planes and one turned. Flat planes alone read as a box, turned ones alone as an egg.
- **The Wardens' eagle** is their mark of authority: one bird with one head, its wings raised, in gilt. It is on the breast, the shoulder, the shield, the slug pistol and the storm hammer, all of them the Wardens', and on nothing else.
- **The parish's gear** is a toothed wheel that turns, on the halberd. It is a part of a machine and holds no skull.
- **Skulls** are mounted, as `direction.md` has them: on the claws, the halberd, the relic sword and the street gun.
- **Detail at this size** is a dark gap or a lit edge, a texel or two wide. A part thinner than two texels is lost.

## What glows

Each light has one meaning, so a glow says whose a thing is.

| Light | What has it |
| --- | --- |
| **Electric cyan** | the arc: arc gun, storm hammer, claws |
| **Blue** | a relic's fire, and plasma |
| **Red** | the law: a helm's slit; the heat in a maul and a mace; beam weapons |
| **Green glass** | the parish's machines: priests' lenses, cybernetics, the halberd, a revolver's charges |
| **Amber** | flame: a lantern, candles, a shot of powder |

- A glow lies on the air round it at a tenth of its strength by day and a quarter by a lamp. In the crowd by night, the weapons and the lenses are what is seen first.
- Loose lightning is three pictures, 85 ms each, only while the hand is still, and none once the thing is put away. A bolt or a spark lasts 45 ms a picture.
- A blow leaves its path in the air: a flat crescent in steps of alpha, in the colour of what made it. A lit weapon's is as strong at night as by day, and plain steel's dims with the hour. A shot leaves a flash, a beam, a ball or a bolt.

## The dyes

A dye multiplies a piece's own steps. Cloth is painted undyed and a graft in bare metal, so the piece is held once.

| Dye | Multiplier | Dye | Multiplier |
| --- | --- | --- | --- |
| `ochre` | .74, .50, .19 | `rust` | .60, .30, .14 |
| `woad` | .26, .40, .54 | `slate` | .22, .27, .33 |
| `black` | .10, .10, .115 | `white` | 1, 1, 1 |
| `moss` | .27, .35, .17 | `drab` | .30, .32, .20 |
| `madder` | .56, .20, .12 | `linen` | .62, .55, .44 |
| `bone` | .86, .76, .57 | `brass`, a metal | .70, .50, .20 |
| `grey` | .46, .45, .43 | `iron`, a metal | .27, .26, .275 |
| `peat` | .27, .19, .12 | `steel`, a metal | .62, .63, .65 |

- **A person takes three.** The first is for the smock, the suit or the coat, sleeves and all. The second is for the coif, the hood, the cowl, the cape and the half cape. The third is a metal, for every graft and iron limb.
- **Nothing else is dyed**: not plate, leather, weapons, skin or hair, and nothing that glows.

## What it holds

The whole library, from the trial's own pictures by what is drawn in each, scaled to the 19 clips. In MiB with its maps, at the 16 bytes a texel the game packs today and at the 12 it would without the plain copy of the albedo:

| Part | Pictures | At 16 | At 12 |
| --- | --- | --- | --- |
| The trunk and five sets of clothes | 1,500 | 99.8 | 74.9 |
| Legs | 1,300 | 18.6 | 13.9 |
| Arms | 9,080 | 79.6 | 59.7 |
| On the chest, the back and the belt | 145 | 3.8 | 2.8 |
| Weapons put away | 175 | 9.9 | 7.4 |
| Heads, hats, masks, cybernetics on the head | 210 | 2.5 | 1.9 |
| What is held | 875 | 33.6 | 25.2 |
| A shield-bearer from the west | 1,239 | 25.3 | 19.0 |
| **The lean build** | **14,524** | **273.2** | **204.9** |
| The heavy build's own | about 3,800 | 108.7 | 81.5 |
| **Both builds** | about 18,300 | **381.9** | **286.4** |
| The paths of blows, flashes and dust | – | 18.2 | 13.7 |
| **All of it** | – | **400.1** | **300.1** |

Q18's limit was 1,024 MiB when this was counted and is 2,048 since 2026-12-30, so what is left is 1,024 more than it says here. Against the 1,024, in which `places.md` leaves the people, the demons, the fight's effects, Step 18's machines and the icons 181 with the plain copy and 392 without it:

- **With the plain copy it does not fit**, not even one build: 273 of 181.
- **Without it, it fits**: 300 of 392. That leaves about 92 for the demons, the other effects, the machines and the icons.

So Step 12d drops the plain copy. It is the same picture uploaded a second time, for sprites drawn without light, and nothing on the screen changes when both share one.

What one more costs, at 12 bytes:

| One more | MiB |
| --- | --- |
| Set of clothes | 11.6 in each build |
| Kind of forearm with its hand | 5.5 to 6.3 a side |
| Kind of leg | 2.5 to 3.1 a side |
| Weapon in the hand | 0.8; a pistol 0.1, a long gun 0.3, a blade 1.3, a claw 2.0, the storm hammer 2.4, the halberd 4.0 |
| Weapon put away | 0.3; the halberd 1.5 |
| Worn thing | 0.2; the largest, the organ, 0.4 |
| Head, hat or mask | 0.1; the largest, a pilgrim's hat, 0.2 |

So variety belongs in heads, hats, what is worn and the dyes, which cost next to nothing. A new set of clothes is the dear one.

What a picture takes to draw: about half a second with the toolkit's tracer, nearly all of it rays, when `sdf.window` tells it where in the frame the layer can be. The whole library is then about 40 minutes on the four workers a builder has at the most. The 3 to 5 seconds and the five hours that stood here were taken without that window. With it the trial's own tracer, `r6/fast.py`, saves a seventh at the most, and a few texels at the edges come out otherwise.

## What it asks of Step 12d

Its six items stand. The trial makes these of them more exact:

1. **The order is a picture's.** A layer's place among its holder's changes from one frame to the next, with [the measures](#what-covers-what) kept beside each picture, and for two hands with a table of pairs.
2. **Three ways to follow a holder.** On its clip and frame, as clothes do. On a point with a clip of its own, as an arm does over any body. On a point with a picture that the holder's frame picks: upright or bowed, this facing or the next.
3. **A blow is one clip a layer, all with the same times.** The body, both arms, what each holds and what is seen beside it change on the same frame.
4. **Turned over, but for a shield-bearer**, whose three west facings have pictures of their own.
5. **A weapon names two pictures**, in the hand and put away, where an item base's worn piece is one.
6. **A piece may loop by itself**, as lightning does on a hand that is still.
7. **The plain copy goes**, as [above](#what-it-holds). The fight's effects can go further: on a page without maps they take 4.6 MiB and not 13.7.
8. **The cut layers** are the toolkit's `sdf.window` and `ink.cut`. No faster tracer goes in with them: in a layer's window the trial's saves a seventh at the most, so today's stays, and the locked families are drawn as they were.

There already, and enough: points a frame on a sheet, `Unlit`, a glow no tint reaches, a clip's `speed`. Nothing sets that speed by how fast someone walks yet, which is a line of the game's.

## What it changes in `direction.md`

`direction.md` still says what the game's first art needed, and it changes only together with art. So Step 13 changes these lines there, and `house.py` with it, as it draws from them.

- **Palette.** These ramps join, darkest first:

  | Ramp | Steps |
  | --- | --- |
  | Leather | `#120c08` `#23170f` `#382618` `#523824` `#6e4d33` `#8d6748` |
  | Linen | `#1f1b17` `#3a342d` `#5b5347` `#7d7363` `#a09480` `#c4b8a0` |
  | Undyed cloth | `#26262b` `#45454b` `#68676b` `#8e8b8b` `#b5b0aa` `#dbd5ca` |
  | Bare metal | `#1b1b1e` `#38373b` `#5e5c60` `#8b8888` `#bab5af` `#e8e2d8` |
  | Fired black, of plate | `#0a0a0b` `#141416` `#212123` `#323235` `#4a4a4d` `#6d6c6e` `#a09e9c` |
  | The law's red | `#240806` `#4a100c` `#7e1e14` `#aa3120` `#d05338` `#ee8a66` |
  | Drab | `#13140f` `#24261b` `#3a3d2b` `#55593f` `#747858` `#979a78` |
  | Pale skin | `#2d1b1a` `#573633` `#85594f` `#ae8274` `#cda999` `#e2c9b6` |
  | Wan skin | `#2b2422` `#4f4540` `#7b6c63` `#a3938a` `#c6b8ac` `#ded3c6` |
  | Hair | `#0f0c0b` `#1f1815` `#352a24` `#50423a` |
  | Grey hair, and tin | `#1c1b1c` `#3a3838` `#5d5955` `#87817a` `#b3aca1` |
  | Red wax | `#220506` `#4d0c0e` `#80181a` `#b03328` |
  | The arc | `#03222a` `#06485a` `#008db4` `#00d2f2` `#74efff` `#eafdff` |
  | A relic's fire | `#060b2a` `#10206e` `#1b3fd0` `#2f6bff` `#63a0ff` `#a9ccff` `#eef5ff` |
  | The law's light | `#3a0604` `#8c140a` `#e8301a` `#ff7a4a` `#ffd0a8` |

  Gilt is brass with tallow's top step over it. Wood, pages and green glass are [`places.md`](places.md#colours)'s `oak`, `page` and `green`. It has a leather, a linen and a red wax too, close to these: Step 13 keeps one of each.
- **Brass.** "Never a face": gilt is one, on an eagle and a relic's wings.
- **Cyan.** "The Sexton's two lenses, his alone": the arc is a cyan too, purer and brighter. His own ramp stays his.
- **Light.** "What glows is an emissive mask of amber's, gaze's or cyan's upper three steps and nothing else": the arc, a relic's fire, the law's light and the green glass glow as well.
- **Scale.** A held thing's frame is 184 × 156 px with the ground point at (92, 104), for a halberd at full reach.
- **Never.** Two things it bars are drawn now, at the owner's word: a gear, as a part of a machine, and plate over the whole body. The Wardens' eagle has one head. A skull in a cog, an eagle with two heads, a walking shrine and a throned corpse stay barred, and so does any other game's name, faction or mark.

The Original IP line changes in the same commit, in this game's `AGENTS.md` and in [the concept](../../../docs/plans/sexton/README.md). It bars that plate too, and a clergy that is part machine, and the owner has asked for both. The rest of the line stands.

## What nobody has seen yet

- **The heavy build**, and the clips past `idle`, `walk`, `work`, `carry` and the fight.
- **Six graft bases**, and the hook and the stilt on their other sides.
- **Tools in their own clips**: a shovel that digs, a hammer that breaks. They are not in the count above, and would add about half a MiB.
- **Wealth.** The trial's 31 are written by hand, by what they do. How a rich neighbour differs from a poor one is Step 13's to show, and Step 15 rolls it.
