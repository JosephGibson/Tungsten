# People

How every person of this game is put together: one skeleton, five bodies and a giant over it, clothes that follow them, a head in pieces, arms of their own, and everything else hung on a point. So a new look is a line of piece names and dyes, a new body is a row of numbers, and a new weapon is one model and the holds its kind already has. `direction.md` says how a person is drawn, and [`props.md`](props.md#the-clips) what a body must be able to do. In the game's roadmap Step 12d gave the engine what this asks for, Step 13 draws the library, Step 13c puts the Sexton on the same points, Step 13d lets the player make and name them, and Step 15 rolls the town's people from it and has them mind a drawn weapon. Change a line here only together with the people that follow from it.

The owner settled it in rounds over mockups that stay on the machine they were made on. Step 12c's, on 2026-12-29 and 30, in `examples/04_sexton/target/tungsten/mockup/people/`, settled what a person wears and how they hold a thing and use it. Step 12e's, from 2026-12-30 to 2027-01-01, in `people-pass/` beside it, drew the same people better and made them various enough for the player to build their own Sexton from what every neighbour is built from.

**Step 13 draws from `people-pass/accepted/`**, to `direction.md`, and redesigns nothing. `pictures/` holds every accepted picture, `code/` the painter that drew them, `kinds.json` who may look how, and `README.md` how to draw a piece again and how to check it. Where a picture and a line of this page disagree, the picture wins.

## How one is put together

A person is 8 to 25 pictures laid over one another: a Warden in a helm has the fewest, a priest with further hands and a great book the most.

| Piece | A picture for each | Where it goes | Bodies |
| --- | --- | --- | --- |
| **The trunk and the neck**, and each set of clothes over them | frame of the body, and facing | on the body's own frame | one each |
| **The legs**: a boot, or a leg of iron | the same | the same | shared by the men and the gaunt; one for each woman, whose legs are shorter |
| **The upper arms**, in a rolled sleeve or a coat's | pose of the arm, and facing | on its shoulder's point | one each |
| **Below the elbow**, with the hand free | the same | the same | one each |
| **Below the elbow**, with something in the hand | the same | the same | shared |
| **What a hand holds** | hold, and facing | on the same shoulder's point | shared |
| **The head's pieces**, and what is on it | facing, upright, bowed and lying | on the neck's point | shared |
| **What is on the chest or the back** | facing, straight, bent and lying | on the neck's point | one each; a weapon put away there is shared |
| **What is on the belt** | facing, and lying; what hangs low has one more for low poses | on the belt's point | one each; a weapon put away there is shared |

The champion shares nothing: they are drawn at their own size, with their own gear.

- **Cut by what hides it.** Each piece is traced alone, and what hides it is cut away, so the pieces read as one drawing. An arm does not know which clothes are behind it: it is cut by a stand-in for the body, and so fits any.
- **Arms apart from the body.** Whoever walks can take aim, and whoever works can do it with an iron arm, with no new picture of the body.
- **A place on the body, not a number.** Every garment reads its place from the body's row, so all of them fit a new one. A hard part keeps its size on a broad body and moves.
- **Clothes go along the legs.** A skirt follows a path from the waist over the hip and the knee to the hem, so it lies on the lap of whoever sits and never on the floor through them. Its folds are a function of the place on it, so they stay where they are from one frame to the next.

## The bodies

Each is a row of numbers over the lean man: how wide and deep the trunk is at eight heights, how thick an arm and a leg are at three joints, how far a skirt stands off, a bust, a paunch, a stoop. All stand on the same joints. `people/bodies.py` has them.

| Body | Who has it | What is its own |
| --- | --- | --- |
| `man_lean` | most men | the build of Step 12c |
| `man_heavy` | townsmen, blades | a paunch, thick arms, a full face |
| `woman_lean` | most women | narrower shoulders and waist, broader hips; her legs are .89 of a man's, so she stands 40 px |
| `woman_heavy` | townswomen | fat and not large: hips, belly and bust, hands that hang farther out; the same height |
| `gaunt` | either sex: the poor, the ill, many of the clergy and the cultists | a narrow chest that hangs a little forward, thin limbs, loose cloth; a hollow face of each sex |
| `giant` | the Wardens' champion, several at once; never the player | broad, a small head, legs wider apart, drawn at 1.375 the size in texels of everyone's: 58 px |

- **A woman is told by her outline** at game size, and nobody is sexualised.
- **Height is a number.** An ordinary person is 39, 42 or 45 px: the same pictures at 15/16, 1 or 17/16. So a short person keeps an adult's proportions. No gaunt woman is tall. The champion has one height.
- **Free hands are each body's own.** The shared ones left gaps at a thin waist. In a hold every body keeps the lean man's elbow, hand and thing, and its own upper arm reaches to it.

## The head

A head is laid from the back to the front, every part a small picture that all bodies share:

1. `face_man` or `face_woman`, each also `_gaunt` and `_full`, in the skin's dye. The neck is a piece of its own under the clothes, in the same dye.
2. `eyes_man` or `eyes_woman`: lids, whites, nostrils and mouth. No dye reaches them, so the darkest skin keeps them.
3. Scars and ink, one of six: `scar_cut`, `scar_burn`, `scar_stitched`, `ink_verse`, `ink_tally`, `ink_sign`. They follow the bone. They are never called marks, which are a stage of corruption, and never pink or violet.
4. A beard, on men: `short`, `full`, `moustache`, `forked`.
5. The hair with its brows, in the hair's dye: `bald` (brows alone), `cropped`, `swept`, `long`, `pinned`, `braid`, `bob`, `tonsure`, `mohawk`, `mullet`, `spikes`, `topknot`, `matted`.
6. A graft, a mask, a hat.

- **Under a hat the hair is another picture.** Every style names the piece that shows of it under a brim, in a hood and out of a coif; several styles share one. `mohawk` shows nothing under a hat. A beard hangs out over the roll of a hood in pictures of its own. Under a helm nothing shows.
- **Metal in hair** (the rings of a braid and of a forked beard) is a picture of its own, so no dye reaches it.
- **Seen from behind**, an iron jaw and what is strapped round the head lie under long hair.

## The clips

The 19 of `props.md`, and the two Step 12e posed for sneaking. `people/clips.py` has the body's poses, `people/fight.py` what the arms do in them. A clip costs a frame of the body only where no other clip has that body, and a pose of the arm only where no other has that arm. A dash is one that it borrows.

| Clip | Frames | Body, its own | Arms, their own | Notes |
| --- | --- | --- | --- | --- |
| `idle` | 4 | 4 | 1 | 240 ms a frame |
| `walk` | 6 | 6 | 6 | 100 ms a frame, faster or slower as the walker goes |
| `run` | 6 | 6 | 6 | 80 ms a frame, faster or slower as the runner goes: 63 px of ground in the six, a walk's stride and three quarters |
| `carry` | 6 | – | 1 | `walk`'s body, both arms about the load |
| `throw` | 3 | – | 3 | 210, 70, 280 ms: the fight's `coil`, `mid` and `through`, the right arm over |
| `stoop` | 3 | 3 | 3 | 120 and 130 ms down; the last, both hands at the ground, stays for as long as they are at it, 600 where nothing says. Coming up is the same backwards |
| `reach` | 3 | 1 | 3 | 130, 110, 300 ms. `idle`'s body for the first |
| `work` | 4 | 4 | 4 | 150 ms a frame. Never a Warden |
| `strike` | 4 | – | – | 190, 60, 190, 140 ms: the fight's `coil`, `mid`, `through` and `mid` again, a hammer held as a mace is |
| `shovel` | 4 | 4 | 4 | 240, 260, 160, 300 ms: the blade in, down on the haft, the load up, and over the left side. Never a Warden |
| `haul` | 4 | 4 | 4 | 170 and 210 ms a hand, hand over hand on a rope that what they haul at brings. Never a Warden |
| `kneel` | 2 | 2 | 2 | 520 ms a frame |
| `sit` | 2 | 2 | 2 | 520 ms a frame |
| `eat` | 3 | – | 3 | 520, 160, 480 ms. `sit`'s body |
| `lie` | 1 | 1 | 1 | on the back, asleep or dead |
| `crouch` | 2 | 2 | 2 | 520 ms a frame: still and low, a knee by the ground, a hand down to steady it |
| `sneak` | 6 | 6 | 6 | 150 ms a frame, in short steps: bent over their own feet, each foot let down on its toe |
| `talk` | 3 | – | 3 | 480, 360, 480 ms. `idle`'s body |
| `shoot` | 2 | – | – | the fight's `ready` or `garde`, by [the gun](#in-every-state) |
| `hurt` | 1 | 1 | 1 | 180 ms |
| `fall` | 4 | 4 | 4 | 110, 120 and 130 ms: knocked back, down on the seat, over; the last is the body, and stays |
| **The fight** | – | 10 | its holds | below |

That is 60 frames of the body, and 48 of a Warden's plate. In every low clip the weapon goes where the body needs it to: creeping or crouched, whatever is in the hand is held ready; to sit, kneel, lie, eat or fall it is put away. Down on the seat in the middle of a fall, what hung at the hip lies beside them.

**Hands that are busy put away what they held**: in `work`, `throw`, `stoop`, `reach`, `haul` and `shovel`. Five things stay. A hammer works, a shovel digs, a crate or a sack is set down and taken up by stooping with it, whoever reaches with something in one hand does it with the other, and a claw is worn: it comes off only for what both hands close on, which is `work`, `haul`, `shovel`, a load and a weapon for two hands. What has no place on a body, a hammer, a shovel or a load, is laid down out of sight for a clip it has no part in. A hand goes out, in `reach` and `talk`, from a weapon held low and never from one at the ready.

The fight's ten stand for every weapon:

- `ready`, two frames that breathe at 520 ms: the left foot ahead, the knees bent, the chest a little turned. `garde`, two more: side-on, the right foot ahead, for a pistol and a thin blade.
- `coil`, wound up. `mid`, half way through the blow. `through`, where it ends, the chest turned the other way and the back foot on its toes.
- `high`, both arms over the head. `slam`, bent deep over the front knee. `lunge`, one long step.

## The points

Four, on every frame of the body, and every body has its own: `pictures/<body>/points.json` has each frame's. These are the lean man's in the first frame of `idle`, in px from the ground point, right and down:

| Facing | Neck | Belt | Right shoulder | Left shoulder |
| --- | --- | --- | --- | --- |
| `s` | 0.0, -33.0 | 0.6, -22.8 | -4.8, -30.9 | 5.0, -31.3 |
| `se` | 0.5, -33.1 | 0.6, -22.9 | -3.9, -29.8 | 4.8, -32.5 |
| `e` | 1.2, -33.6 | 0.0, -23.1 | 0.7, -28.8 | 0.7, -34.2 |
| `ne` | 0.5, -34.1 | -0.6, -22.9 | 4.6, -30.5 | -4.2, -33.1 |
| `n` | 0.0, -34.2 | -0.6, -22.8 | 4.8, -31.6 | -5.0, -32.0 |

A frame of the body also says which picture a hung piece shows on it:

- the head bowed, where the body leans or nods far; the chest and the back bent, where it bends far; each of them lying, in `lie`;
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

The place is the picture's and not the piece's: an arm is behind the body in one hold and before it in the next. So each picture of an arm, and of a thing in a hand, keeps three measures taken as it is traced: whether it is before the body, whether it is over the chest, and how near it is. Two things in two hands are weighed against each other once, for every pair of holds the actions put together, and kept as a table.

Four rules came with Step 12e's people:

- **What hangs over both shoulders** (the habit's mantle and hood, a cape, the hymn-box's mantle, the levy's shoulder plates) goes over both upper arms, always.
- **What goes round someone under an arm** (a bandolier, a satchel's strap, a sling, the straps of a pack or an organ or the great book, a padded vest, plated ribs) goes under that side's sleeve.
- **What is aimed** lies on both arms and under the shoulder it is set to. Seen from behind, all three come before the head.
- **In plate, a table decides.** A Warden's shoulder plates are pictures of their own, and what an arm and a weapon lie before or behind is measured once on the solids, for every hold and facing, and kept: 1,995 rows for a Warden and 2,183 for the champion, in `people/over.json`. It is measured again when a weapon changes its shape, and a new pose of the arms adds its own.

## The facings

Five are drawn, `s`, `se`, `e`, `ne` and `n`. The other three, `sw`, `w` and `nw`, are `se`, `e` and `ne` turned over (Q17 of the roadmap). The owner passed it, iron arms and piston legs changing sides with the turn.

A shield may not change sides: it stays on the left arm. So whoever carries one is posed the other way about for those three facings, and then turned over. It takes seven of the fight's frames, the arms and what they hold, drawn once more in `se`, `e` and `ne`, and a line of its own in [the count](#what-it-holds). Standing and walking, their body is turned over as anyone's is.

Today's Sexton is drawn in all eight. The created one is made of these pieces and so has five, unless Step 13c settles it otherwise (Q20).

## What they wear

The names are the pieces' IDs. A name in brackets is drawn by itself with the piece before it.

| Where | Pieces |
| --- | --- |
| **Clothes** | `smock`; `overall`, a works' suit; `coat`, to the shin; `habit`, the Sexton's red one; `apron`, over a smock or a suit; `plate`, a Warden's, with its own arms, `mail`, and shoulder plates, `pad` |
| **Legs** | `boot`, in brown leather or black |
| **The habit's own** | `mantle`, `hood_down` or `habit_hood` up |
| **Before the face** | `mask`, a smoke mask; `respirator`, which leaves the eyes bare; `goggles`; `oculi`, a cluster of lenses in an iron plate, the small one on top red |
| **Hats** | `cap`, `cloth_head` (a coif), `pilgrim` with its candles lit, `hood`, `cowl` (`cowl_band`), `pot` (a levy's helmet), `peaked` (an officer's); `visor`, a Warden's helm, in place of the head, and `commander`, open before the face, with a crest of horsehair |
| **Chest** | `cape` (`cape_chain`), `rig` (a priest's mantle and the hymn-box), `flak` (`flak_pads`), the levy's armour: a stamped breastplate and a back plate on two straps, two plates over the belly and a round one on each shoulder; `bandolier`, `satchel`, `rosary` |
| **Back** | `pack` (`pack_hose`), bottled air; `organ` (pipes and candles); `tome`, a great book in chains; `halfcape` (`halfcape_front`). What two straps hold shows them on the chest (`straps`), and a gun on the back its `sling` |
| **Belt** | `kit` (pouches), `book` on a chain, with a skull and seals; `office` (the day's prayers on a strip, sealed), `censer` on a long chain, smoking, `keys` |
| **Rich and poor** | `collar`, `chain` (of office), `seals` on a cord, `page` pinned to the breast; `patches` and a rope for a belt |

- **Rich and poor** are told by these, by the dye and by boots, never by a garment of their own.
- **What moves by itself** is four pictures a turn: a censer's smoke at 210 ms, and an outside lung, which breathes in six steps over its four pictures (620, 240, 240, 480, 330 and 330 ms).

Who may wear what, how often, and with what body, skin, hair, beard, scars and ink, is `kinds.json`: a table of odds for each kind, which Step 15 rolls from. A kind names only what differs from `anyone`. One seed is always the same person, every value has a draw of its own, so a new row moves nobody, and a named person can be set by hand. `code/roll.js` is the roll and `code/roll_check.mjs` holds it to its odds.

| Kind | In 30 | What tells them |
| --- | --- | --- |
| **The town** | 9 | Smocks and coats in every dye, a coif, a hood, a pilgrim's hat; a satchel, a rosary, a lantern, a sack. The rich have a chain, a collar and black boots, the poor patches and a rope. The least iron of anyone |
| **The works** | 7 | A suit and an apron, a cap, a coif; bottled air, a cooling frame, an outside lung; an iron arm or a digger's hand where the work took one; a hammer, a shovel, a cell |
| **Wardens** | 4 | Plate and helm, all alike, a maul, a mace and shield, a gun. Rank is what lies over it: keys, a half cape, an officer's cap over a bare head, a commander's crest. Six men in seven |
| **Warden champions** | 1 | Plate at a head and a half over a crowd, and one weapon of their own size, a club more often than not |
| **The levy** | 3 | Townsfolk under arms: a works' suit or a field coat in drab, the breastplate, a pot helmet, a beam rifle |
| **The clergy** | 3 | A long coat in bone, black, peat or madder, the hymn-box, the day's office, the great book on one back in five. The higher they stand, the less is left of them: a novice has wires and one lit eye, the highest two iron arms and further hands |
| **Censers** | 1 | The clergy's soldiers: madder, a cowl, a cluster of lenses, both arms iron, an arc gun, a plasma rifle or a claw |
| **Hired blades and raiders** | 2 | Coats and suits in drab, peat and rust, the levy's breastplate second-hand, a bandolier, a respirator; revolvers, a rifle, a saw; a hook, an iron jaw |

Two kinds stand outside the crowd of a town: **corrupted raiders** and **corrupted cultists**. Most of them have a skin nobody is born with.

## Cybernetics

They go by the body's sites, so a neighbour's and the Sexton's are the same picture on the same point (SX3).

| Site | Pieces |
| --- | --- |
| **Head** | `eye`, one lit eye; `lenses`, two; `ear`, a choir's |
| **Torso** | `lung`, an outside lung of flesh in an iron tray, which breathes; `frame`, a cooling frame, on the back; `plated_ribs` |
| **Arm**, either side | `iron`; `hook`; `breech`, a boxed gun for a forearm; `grave`, a digger's worn hand; `quick`, a fine one of brass and glass |
| **Leg**, either side | `piston`; `stilt`; `braced`; `shin` |

All of the game's 15 graft bases are drawn now. Three more are looks and no graft of the game until a base is written for them: an iron jaw (`jaw`), the plugs and wires of a novice (`wires`), and the priests' further hands (`conduits`): three jointed arms of gun metal from the back, with a skull that looks about through a red lens, a lamp and a claw. A graft's piece takes its base's ID.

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
| **Shock mace** `mace` | 23 × 7 | right hip | one-handed, and flanged: six blades of steel round a dark core, each drawn out to a point where it is broadest, and a short spike on top; a thin broken line of heat between them |
| **Shock maul** `maul` | 36 × 10 | back | two-handed: a drum in three studded bands, its coils dull iron with one thin broken line that still burns; a haft as long as a leg |
| **Storm hammer** `storm` | 33 × 17 | back | two halves of a block of iron, held apart by the light between them |
| **Champion's club** `brickclub` | 33 × 13 | back | two-handed, the champion's own: one short block of forged steel on a long bare haft, both ends beaten out, a corner gone, rust and old blood |
| **Parish halberd** `halberd` | 70 × 18 | back | a priest's, and a machine: a toothed wheel that a pinion turns, a skull with a metal eye set in its hub, an axe's bit with its edge lit, a long beak, a long point |
| **The sign** `crozier` | 62 × 13 | back | an iron staff wound with cable; at its end, on a drum with the parish's sign, a gilt eagle with one head, always in line with the staff, its wings spread square to it |
| **Tuned claw** `claw` | 29 × 9 | never | a boxed gauntlet, four long talons and a short hooked one at the thumb. Dark steel: only a line along the outer half of each is lit |
| **Shield** `shield` | 14 × 24 | back | a tall bowed wall with cut corners, a barred glass, a gilt eagle. Bare iron within, two ribs and a grip |
| **Lantern** `lantern` | 4 × 10 | left hip | a tall iron ring, four posts, a peaked lid with light in the gap, a flame |
| **Shovel** `shovel` | 34 × 6 | never | stood on its blade |

A hammer, a crate, a sack and a lit cell are held too, and never put away. A sack goes over the shoulder, its neck in one fist. A second pistol goes on the left hip. A lantern is set on the ground beside whoever sits, kneels, lies down or is knocked down.

**The champion has every one of these at its ordinary size**, and every weapon once more at 1.375 of it, as `xl_<name>`, which is how theirs are seen. They fire long guns from the hip and carry a heavy one low at the side.

### In every state

All guns share three states: put away, held, aiming. Weapons for a blow have put away, held, ready, a light blow and a heavy one. Walking or running, a person keeps the state of their arms.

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
| **Lantern** | low | held out ahead at the chest, the light before the hip | – | – |

- **With a shield.** Whatever is held in one hand goes with one. A blade's guard is then over the shoulder, a duelling sword cuts as a broad one does, and a pistol is aimed square on. The shield moves with the body: carried low by the side, before them in the guard, forward as they wind up, up under a high blow, swung open to let the blow by.
- **Two pistols** are aimed square on, one in each hand, and fire together.
- **Low.** Creeping or crouched, a weapon is held ready, in the same hold as standing. Nothing is aimed or struck from there yet.
- **Clear of the armour.** Every hold keeps its weapon out of the shoulder plates, the helm and the breast, on all six bodies. `people/padfit.py` measures it.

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

- **One line each.** Which stance the body is in, where the fist is, which way the thing lies and its edge, and how far along it the second hand is. `people/fight.py` has all of them. A new weapon of a kind above needs its model and no new hold.
- **Within reach.** `people/reach.py` lists every hold and every clip that asks a limb to be longer than it is, on all six bodies. None does.
- **Elbows under the shoulders** in a guard. A raised elbow reads as a wing.
- **The free arm works.** It swings the other way as a counterweight, goes to the belt, or rises behind a fencer.
- **To scale.** A long gun is at most two thirds of its bearer's height and no thicker than a forearm.
- **Two alike are never posed alike.** Claws overlap unless one is high while the other is low.

### In the town

What a person has equipped is seen on them, in the hand or put away, and what they hold picks their pose. That is one rule for the Sexton and the townsfolk (SX11).

Nothing makes anyone put a weapon away, in any state or place. But people mind it. A weapon drawn where they are at peace gets a small reaction, and one fired a larger one. How large depends on where it is, and on what whoever sees it thinks of the person who did it. Step 15 builds this.

## How the hard pieces are shaped

- **Plate lies half way between cut and round.** Each plate is the even mix of two solids, one cut from flat planes and one turned. Flat planes alone read as a box, turned ones alone as an egg.
- **The eagle** is authority's mark: one bird with one head, in gilt. Its wings are raised on the Wardens' breast, shoulder, shield, slug pistol and storm hammer, spread level on the levy's breastplate, and square to the staff on the sign, where it goes as the staff goes. A cuff of braid has it small.
- **The parish's gear** is a toothed wheel, on the halberd, turned by a pinion beside it. A whole skull is set in its hub. That is the one place where a skull and a wheel meet, at the owner's word, and it is a machine at work there, never a badge: no other piece takes it.
- **Skulls** are mounted, as `direction.md` has them: on the halberd, the relic sword, the street gun, the belt's book and the great book. Two are machines, each with a red lens for one eye: the halberd's, and the one that looks about at the end of a priest's further hand.
- **Detail at this size** is a dark gap or a lit edge, a texel or two wide. A part thinner than two texels is lost.

## What glows

Each light has one meaning, so a glow says whose a thing is.

| Light | What has it |
| --- | --- |
| **Electric cyan** | the arc: arc gun, storm hammer, claws |
| **Blue** | a relic's fire, and plasma |
| **Red** | the law: a helm's slit, beam weapons. The heat in a maul and a mace, a thin broken line in dull iron. A machine's eye, one small lens: the two skulls', and the top one of a cluster |
| **Green glass** | the parish's machines: priests' lenses, cybernetics, the halberd's edge, a revolver's charges |
| **Amber** | flame: a lantern, candles, a shot of powder |

- A glow lies on the air round it at a tenth of its strength by day and a quarter by a lamp. In the crowd by night, the weapons and the lenses are what is seen first.
- Loose lightning is three pictures, 85 ms each, only while the hand is still, and none once the thing is put away. A bolt or a spark lasts 45 ms a picture.
- A blow leaves its path in the air: a flat crescent in steps of alpha, in the colour of what made it. A lit weapon's is as strong at night as by day, and plain steel's dims with the hour. A maul's and a mace's is plain iron's, with two thin lines of ember in it where the hot lines pass. A shot leaves a flash, a beam, a ball or a bolt.
- A charged head lets go where it lands: a white star, sparks, and pale bolts that run out along the ground or over whoever is struck, four pictures of 45 ms, with no red in them.

## The dyes

A dye multiplies a piece's own steps, so the piece is held once and a new colour costs no picture. Cloth, skin and hair are painted without colour, a graft in bare metal.

| Cloth | Multiplier | Cloth | Multiplier |
| --- | --- | --- | --- |
| `ochre` | .84, .52, .12 | `rust` | .70, .27, .09 |
| `woad` | .21, .40, .64 | `slate` | .22, .27, .33 |
| `black` | .10, .10, .115 | `white` | 1, 1, 1 |
| `moss` | .27, .35, .17 | `drab` | .26, .29, .16 |
| `madder` | .56, .20, .12 | `linen` | 1, .77, .37 |
| `bone` | 1, .94, .76 | `oxblood` | .50, .035, .033 |
| `grey` | .20, .20, .207 | `brass`, a metal | .70, .50, .20 |
| `peat` | .27, .19, .12 | `iron`, a metal | .27, .26, .275 |
| | | `steel`, a metal | .62, .63, .65 |

Seven moved on 2026-12-30 off the ground the owner approved, where they had been lost: `grey` now lies under it, `linen` and `bone` over it, and `ochre`, `rust`, `woad` and `drab` lean harder on their own hue.

| Skin | The skin | A scar on it | Ink on it |
| --- | --- | --- | --- |
| `fair` | .762, .584, .468 | .84, .64, .50 | .042, .058, .072 |
| `ruddy` | .72, .42, .30 | .80, .49, .37 | .042, .052, .062 |
| `olive` | .52, .37, .23 | .64, .43, .31 | .032, .042, .052 |
| `brown` | .27, .155, .095 | .43, .27, .19 | .018, .021, .027 |
| `dark` | .150, .088, .058 | .31, .20, .145 | .36, .36, .33 |
| `wan` | .80, .76, .66 | .90, .72, .63 | .05, .066, .08 |
| `green`, sickly | .30, .425, .165 | .40, .19, .13 | .028, .045, .038 |
| `purple` | .185, .085, .245 | .36, .29, .30 | .42, .41, .40 |
| `grey`, dark | .105, .105, .118 | .27, .27, .285 | .42, .43, .42 |

The last three are corruption's. Only corrupted raiders and cultists have them, about seven raiders in ten and eight cultists, and the creator shows them barred.

| Hair | Multiplier | Hair | Multiplier |
| --- | --- | --- | --- |
| `jet` | .045, .042, .045 | `ash` | .40, .40, .40 |
| `umber` | .16, .085, .045 | `snow` | .90, .90, .88 |
| `chestnut` | .31, .125, .055 | `green` | .095, .27, .075 |
| `copper` | .54, .17, .04 | `blue` | .055, .15, .40 |
| `straw` | .72, .47, .19 | `purple` | .17, .055, .25 |
| `flax` | .90, .74, .46 | `crimson` | .46, .022, .03 |

- **A person takes three for what they wear.** The first is for the smock, the suit or the coat, sleeves and all. The second is for the coif, the hood, the cowl, the cape and the half cape. The third is a metal, for the iron limbs and the grafts that take one.
- **And two for themselves**: a skin, for the face, the neck, the forearms and the hands, and a hair, for hair, brows and beard.
- **Black boots** are the brown ones under .215, .42, .74.
- **Nothing else is dyed**: not plate, the red habit, leather, weapons, gun metal, eyes or mouths, and nothing that glows. A dye takes the whole picture, so a page, a seal or a brass pin on dyed cloth is a small piece worn over it.

## What it holds

The whole library, by what is drawn in each picture, scaled from Step 12e's clips to all 21. In MiB with its maps, at the 12 bytes a texel the game packs since Step 12d took the plain copy out:

| Part | Pictures | MiB |
| --- | --- | --- |
| Shared by the five bodies: heads, hair, hats, men's legs, what is held, the forearms that hold it | 17,900 | 169 |
| The lean man's own | 11,100 | 178 |
| The heavy man's | 11,100 | 208 |
| The lean woman's, legs among them | 14,100 | 188 |
| The heavy woman's, legs among them | 14,100 | 226 |
| The gaunt body's | 11,100 | 158 |
| The champion's, with every weapon a second time at their size | 5,600 | 250 |
| The paths of blows, flashes and dust | – | 14 |
| **All of it** | **about 84,800** | **1,390** |

Of a body's own, the clothes are 97 to 126 MiB, the arms in every sleeve 53 to 72, and what is worn over them 7 to 9. So variety costs in clothes and bodies, and next to nothing in heads.

Q18's limit is 2,048 MiB. At the same 12 bytes the places take 531 of it, and today's art 92 once all of it that may is packed by its drawn box (the roadmap's follow-ups). So about 35 are left for the demons, the other effects, Step 18's machines and the icons, which is too little. The library is also past the 1 GiB at which Step 13f, lighter loading, runs ahead of Step 13 (the roadmap's §6), and that step looks at how many bytes such a texel needs. Nothing was cut for it: 65 MiB are the left-hand gun arm, digger's hand and quick hand, which no one in `kinds.json` wears yet.

What one more costs:

| One more | Pictures | MiB |
| --- | --- | --- |
| Body, with every garment, clip and worn thing | 12,300 | 191 |
| Garment, on one body; on all five | 321; 1,605 | 17; 85 |
| Frame of a new pose, on one body; on all six | 205; – | 3.2; 18 |
| Kind of forearm, with its hand | – | 11 |
| Kind of leg | – | 7.2 |
| Weapon, in the hand and put away | – | 3.8 |
| Hairstyle | 15 | 0.14 |
| Beard | 15 | 0.04 |
| Scar or tattoo | 15 | 0.01 |
| Colour of cloth, skin or hair; a height | 0 | 0 |

`crouch`'s two frames are 36 MiB on all six bodies, `sneak`'s six 109.

A picture takes about half a second to draw with the toolkit's tracer, so the library is some three hours on the four workers a builder has at the most.

## What it asks of Step 12d

Step 12d landed them on 2026-12-31 (`D-361`), and the people of Step 12e stand on the same eight.

1. **The order is a picture's.** A layer's place among its holder's changes from one frame to the next, with [the measures](#what-covers-what) kept beside each picture, and for two hands with a table of pairs.
2. **Three ways to follow a holder.** On its clip and frame, as clothes do. On a point with a clip of its own, as an arm does over any body. On a point with a picture that the holder's frame picks: upright or bowed, this facing or the next.
3. **A blow is one clip a layer, all with the same times.** The body, both arms, what each holds and what is seen beside it change on the same frame.
4. **Turned over, but for a shield-bearer**, whose three west facings have pictures of their own.
5. **A weapon names two pictures**, in the hand and put away, where an item base's worn piece is one.
6. **A piece may loop by itself**, as lightning does on a hand that is still.
7. **The plain copy goes**, as [above](#what-it-holds). The fight's effects can go further: on a page without maps they take 4.6 MiB and not 13.7.
8. **The cut layers** are the toolkit's `sdf.window` and `ink.cut`. No faster tracer goes in with them: in a layer's window the trial's saves a seventh at the most, so today's stays, and the locked families are drawn as they were.

There already, and enough: points a frame on a sheet, `Unlit`, a glow no tint reaches, a clip's `speed`. Nothing sets that speed by how fast someone walks yet, which is a line of the game's.

## In the game

Step 13 draws the library into the game for [the engine's eight](#what-it-asks-of-step-12d). `people/build.py` makes the sheets, the clips and the `pieces` entries of each family from the painter, and `people/dress.py` holds all of what follows, so a piece more changes nothing here. A person is an entity with the kit's `pieces`: its `frames` are `p_<body>`, its `build` the body, and beside them stand what they wear and their dyes. Steps 13c, 13d and 15 dress people by this.

**Names.** Every picture's starts with `p_`, which keeps it off the rest of the game's.

| What | Its name |
| --- | --- |
| A body's frame, and its clip | `p_<body>_<clip>_<facing>_<n>`, `p_<body>_<clip>_<facing>` |
| A piece that goes along with the body | `p_<piece>_<body>_<clip>_<facing>_<n>` |
| A piece on a point | `p_<piece>_<body>_<facing>_<turn>` |
| An arm, and what is in a hand | `p_<piece>_<body>_<pose>_<facing>` |

- The body is left out of a piece's name where all but the champion share it.
- What moves by itself, a censer, a lung, an arc gun, a claw or a storm hammer, has `_<n>` after all that.
- A `pieces` entry has the thing's name on this page, without the `p_`. A gaunt body's own face is `face_man_gaunt` there and `p_face_man_hollow` in its pictures, since the kit would take the other name for the plain face as that body has it.

**Clips.** Those of [the table](#the-clips) by their names, `ready` and `garde` for whoever waits on guard, which is `shoot` too, and what each weapon does: `<word>_light` and `<word>_heavy`, or `<word>_shot`. The words are `pistol`, `slug` for the slug pistol alone, `pistols` for any beside a shield, a lantern or a second pistol, `rifle`, `gun` for the street gun, `arc`, `blade`, `duel`, `knife`, `mace`, `maul`, `pole` and `claw`. A hammer's is `strike`. Behind a shield a duelling sword goes by `blade`. `garde` is for one pistol, but not the slug, and for the duelling sword with no shield; a hammer has no guard.

**Turned over.** In `sw`, `w` and `nw` a person shows `se`, `e` and `ne` flipped. A shield-bearer then plays the clip with `_west` after its name. Where a clip has no such twin, nobody has a shield on their arm in it.

**What they wear** is a list of entries, and it holds both what is in the hands and the same put away: poses and tags choose which is seen. What hangs in more than one way has an entry for each, all of them worn:

| Ends in | What for |
| --- | --- |
| `_shut` | an arm whose hand has something in it, from the shoulder that all bodies share |
| `_both` | an arm, or a thing, where both hands are on one |
| `_west` | a shield-bearer turned over: each arm drawn as the other, each thing in the other hand |
| `_open` | a claw on a hand that is open |
| `_l` | what the left hand has: a second pistol or claw, a lantern; a shield is `shield` |

What is put away is `st_<thing>`, with `_l` where the left hand had it, a shield aside, and `_plate` after that for what stands behind a Warden's pack.

- **An arm** is two pieces under a rolled sleeve, `upr_rolled_<side>` and `arm_<kind>_<side>`. In a coat or the habit it is four, `upr_coat_`, `hand_<kind>_`, `cuff_coat_` and `cuff_trim_`. A kind is `flesh`, `iron`, `hook`, `breech`, `grave` or `quick`. In plate an arm is `mail_<side>`, and there are no legs. Elsewhere a leg is `leg_<kind>_<side>`, its kind `boot`, `piston`, `stilt`, `braced` or `shin`.
- **The order** settles only whose word on an arm is the last, and which of two stands for one part. What covers what is [the pictures' own](#what-covers-what). The neck comes first: everyone wears it, and it has the poses of empty arms. Then the legs, the clothes, the belt, what is put away, a Warden's shoulder plates, the chest, the slings, the back, the right arm, the left arm, the head, its grafts and mask, the hat and what hangs over its roll. Last comes what the right hand has, and after it what the left one has.
- **Some things come with others**, as `chest_of`, `head_of` and `over_roll` in `people/compose.py` have it: a pack's straps and hose, a half cape's chain, a sling for what is put away on the back, the hair that is seen under a hat or in a hood, a beard over a hood's roll.
- **To dig** they wear the shovel in the right hand, and all they had is put away. A sack is worn as `slung`.

**Tags** say how their arms are. Whoever dresses someone sets them, and sets them again when that changes:

| Tag | While |
| --- | --- |
| `arms.ready` | what they hold is held ready: on guard, in a blow or a shot, creeping or crouched |
| `arms.away` | what the right hand had is put away, and nothing is in the left |
| `arms.right_away` | what the right hand had is put away, and the left keeps its own |
| `arms.pair` | the left hand has a thing of its own in it, and no shield |
| `arms.shield` | the left hand has a shield |
| `arms.plate` | they are in plate |
| `arms.champion` | they are the champion, beside `arms.plate` |

A weapon held low has neither `ready` nor `away`. What the left hand had is seen put away while there is neither `pair` nor `shield`. Which clip puts what away is [the clips'](#the-clips) to say.

**Dyes** are the [multipliers](#the-dyes) in 256 steps, by these names: `skin`, `scar` and `ink` for the skin, `hair`, `cloth` for the first of what they wear and `sleeve` for its sleeves, oxblood on the red habit, `second` and `metal`, and `boots` for black ones. What has no dye by its name is drawn as it is.

**After a picture has changed**, `people/places.py` runs first, then `tungsten asset build`, then `people/keys.py`. `people/scene.py` runs when a family has a piece or a body more. [The tools' page](README.md) says what each does.

## What nobody has seen yet

- **The paths of the champion's own-size weapons.** Their blows are drawn at that size, what the blow leaves in the air is not.
- **A blow or a shot from a crouch.**
- **A breath in the engine.** The lungs' pictures are not seen equally long, and a piece's `loop` has one time for all of them (`piece.loop`, Step 12d). Either it takes a time for each, as a limb's poses do, or Step 13 lists the four pictures under eight names, about a MiB more.
