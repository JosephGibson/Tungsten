# Props

Every thing in this game that is not a living body, a tile or a screen: what it is made of, how it moves, what can be done with it, what state it is in, where it stands and whose it is. A prop answers those five questions and no more, so a new one is a row here, a data file and its pictures, never a system of its own. `direction.md` says how a thing is drawn, and [`places.md`](places.md) what it stands on, with [the colours](places.md#colours) of both. In the game's roadmap Step 12c takes [the clips](#the-clips), Step 14d builds the form and [its yard](#the-yard), and Steps 14f, 15b, 15c and 18b draw the props, a place at a time. Change a line here only together with the props that follow from it.

The owner accepted it on 2026-12-29, over a mockup that stays on the machine it was made on, in `examples/04_sexton/target/tungsten/mockup/`. There `props/round4/index.html` holds the rules, the 115 props and [the four ideas](#four-ideas-they-stand-on) as they saw them. The props were then drawn again, and the owner accepted those pictures on 2026-12-30, with [the litter](#litter) and [the variants](#variants).

**The accepted pictures are in `props-pass/accepted/`**: `props/<id>.png`, and `props/<id>_s.png` once the hymn no longer reaches it; `variants/` and `litter/` by name; `all-props.png` for every prop at once. Its `README.md` says where a picture's ground point and its lights are, and which code drew it. The pictures settle what a prop bears and how old it looks, the rows here everything else, and each asset step draws its props again from them, to `direction.md`.

## Four ideas they stand on

They came with the mockup and are the game's from here on. Whichever step builds a prop builds its part of them.

1. **Things fall silent.** What the parish makes runs on the hymn, which the chapel's engine sends down its cords. Cut a thing's cord, break its street's junction shrine or lose the engine, and it goes dark and still. Flames go on burning.
2. **The dead who sing are kept.** They hang in racks under the chapel, one rack to a street. Break a rack, and that street's lamps go dark.
3. **The Assize listens.** The confession engine lifts a person's guilt and cuts the words in tallow, and the Assize reads them. Its masks print the edicts and read them out.
4. **Outside is the same church, dead.** A road between iron saints, mains wide enough to sleep in, and a chapel's pipes that the wind plays.

## 1. What is it made of?

Its material gives its weight, its sound, how it burns and what it breaks into, so a prop never sets those for itself. Step 14d turns each weight into a number. A sound is heard as far as the table says.

| Material | Here it is | Weight | Sound | Fire | Breaks into |
| --- | --- | --- | --- | --- | --- |
| **Timber** `timber` | oak, scrubbed brown or lacquered near black | middling | knocks; its break is heard 160 px off | catches in 2 s, burns 20 s and lights what touches it; stands black after | planks, pale where they broke |
| **Iron** `iron` | black and riveted, the Assize's most of all | heavy | clangs, heard 240 px off | never | scrap: a little supply |
| **Brass** `brass` | tarnished green: the parish's, and what carries the hymn | heavy | rings on, heard 240 px off | never | bent brass: more supply |
| **Stone** `stone` | buff, dark or soot-black, by where it was cut | heaviest | grinds, heard 160 px off | never | rubble |
| **Bone** `bone` | the dead, kept | light | rattles, heard 100 px off | chars in a fire that lasts, lights nothing | bones |
| **Glass and clay** `clay` | jars, panes, mirrors, the glass that holds the gaze, and the green glass the engine writes on | light | shatters, heard 240 px off | never | sherds, at any throw or fall |
| **Cloth, straw and hide** `cloth` | bedding, sacks, banners, tents | lightest | none | catches at once, gone to ash in 6 s | rags |
| **Tallow** `tallow` | the dead's fat: candles, casks, drums | middling | a dull slap, heard 60 px off | catches at once, burns 40 s and runs over the ground, alight | a spill that waits for a flame |
| **The dead** `dead` | one body, shrouded or not | heavy | none | burn 30 s, to bones | nothing: no blow breaks them |
| **Earth** `earth` | mounds, graves, ash | never moves | none | never | nothing: it is dug |

Wood is oak, scrubbed brown in homes and lacquered or tarred near black elsewhere. Its size says what it stops:

| Size | How high | Such as | It stops |
| --- | --- | --- | --- |
| **Hand** | under 10 px | a jar, a candle, a stone | nothing: everyone walks over it |
| **Armful** | 10 to 18 px | a crate, a stool, a sack | a walker, who shoves it aside |
| **Waist-high** | 18 to 30 px | a cask, a chest, a table | a walker, a path and a shot |
| **Big** | over 30 px, or longer than a cell | a bed, a wardrobe, a statue | all of that, and sight |

The height is of its bulk: a flue, a mast or a figure on top of it does not count, nor does the wall or the chain it hangs from. A narrow thing may stand higher than its size says and still let sight past it, as a headstone does.

What it is made of also shows whose it is:

| Whose | Made of | Signed with |
| --- | --- | --- |
| **The parish** | brass, bone, buff stone and glass that holds the gaze | three upright bars, the middle one tallest, under a half ring |
| **The Assize** | black iron, and red | a bell over a level beam: it hears, it does not see |
| **A home** | oak, tin and tallow | the parish's sign, small and cut by hand |
| **Outside** | what stood there before | the parish's own marks, torn off or hung head down |

Whatever somebody made bears marks of the faith and of the works. What stays put bears one of each, and what can be moved at least one of the two. Earth and bare rock need none.

- **The faith:** the parish's sign, a skull in its collar, a hooded saint, lit tallow, a red seal, a page of the office, a bell, small arches, a cut verse.
- **The works:** pipes that sing, ribs of brass, glass that holds the gaze, green glass, cords, dials, a fire behind bars, lungs, keys.

Three of these say something wherever they are, so none is put on for show:

- **A page** is pasted on what must not fail: an engine, a bed, a grave, a door.
- **Red wax** closes what must not be opened, and signs what has been decided. The parish's sign is pressed in it. The engine writes on green glass, the scribe-engine prints the page, and a hand seals it.
- **A light:** amber burns, gaze looks, green writes. Amber is a flame, gaze the blue-white of the prayer-lamps, green the glass where the engine's words are read.

Nothing is new, so a whole thing looks old already. Each material wears in its own way, always from the same places: edges, seams, ledges, feet, and wherever a hand goes.

| Material | How it wears |
| --- | --- |
| **Iron** | rusts from its seams, its rivets and its feet, and weeps down whatever it is bolted to |
| **Black iron** | loses its lacquer at the edges first; under it comes grey, then rust |
| **Brass** | is dull, bright only where hands and feet go, and green under its joints: a tenth of it in town, up to a quarter outside |
| **Copper** | goes green all over, and stains the stone below it |
| **Stone** | loses its corners, cracks across, takes soot from every ledge, and is mended with brick and plate |
| **Paving** | cracks, sinks and holds water; it is palest where people walk |
| **Paper and plaster** | come away in sheets, and the brick shows |
| **Tile** | chips at its corners, and loses its glaze where feet go |
| **Timber** | wears through its lacquer where it is used, splits along the grain, and is patched with tin |
| **Cloth** | tears at the hem, takes the street's mud, and is patched and patched again |
| **Hide** | cracks at its folds, and goes grey where the dust lies |
| **Pages and wax** | a page yellows, curls from the bottom and tears at its nail; wax cracks and keeps its red |
| **Tallow** | runs, sets and pools under every flame, a new run over the old |
| **Bone** | yellows, and cracks along its length |
| **Glass** | keeps soot in its corners; one pane in twelve is dark, gone, or plated over |
| **Ash** | lies pale over the earth, drifts against what stands, and swallows what has fallen |

Rust is red on machines alone. On stone, on boards, on figures and on whatever holds a body it is brown, so that it never reads as blood.

## 2. How does it move?

Its material and its size give it. A prop says so where it differs, and why.

| Material | Hand | Armful | Waist-high | Big |
| --- | --- | --- | --- | --- |
| **Cloth, straw and hide** | thrown | thrown | carried | pushed |
| **Bone** | thrown | thrown | pushed | fixed |
| **Glass and clay** | thrown | thrown | pushed | fixed |
| **Timber** | thrown | thrown | pushed | fixed |
| **Tallow** | thrown | carried | pushed | fixed |
| **The dead** | – | – | – | carried |
| **Brass** | thrown | carried | pushed | fixed |
| **Iron** | thrown | carried | fixed | fixed |
| **Stone** | thrown | carried | fixed | fixed |
| **Earth** | – | – | fixed | fixed |

- **Thrown:** lifted, walked with, set down, thrown. It hurts what it hits, by its weight and speed.
- **Carried:** lifted, walked with slowly, set down. Too heavy to throw.
- **Pushed:** slides ahead of whoever walks into it and rests when they stop. A round one, tipped over, rolls on.
- **Fixed:** stays until it breaks.
- **Opened** is a fifth way, for a part of a thing: a door, a lid or a gate swings, and the rest moves or stays as its material and size say.

## 3. What can be done with it?

One list for the Sexton and the townsfolk, who use a thing by the same advert. Every use names its clip, so a person's clips are drawn once. A use that is not here needs a clip on every body in the game, so look for one that will do first.

| Use | Who | What it gives | Clip |
| --- | --- | --- | --- |
| **Sit** `sit` | anyone | spirit, slowly | `sit` |
| **Sleep** `sleep` | anyone | rest | `lie` |
| **Eat** `eat` | anyone | food; one meal off its stock | `eat` |
| **Stand by it** `linger` | townsfolk | spirit: warmth, light, talk | `talk` |
| **Pray** `pray` | anyone | faith | `kneel` |
| **Confess** `confess` | anyone | guilt off their mind, and onto a record | `kneel` |
| **Ask it** `ask` | anyone | one line back; who asked is written down | `work` |
| **Be counted** `count` | whoever passes | a name on the day's roll; a missing one brings a Warden | `reach` |
| **Read** `read` | anyone | what it says; for the Sexton, a line in his notebook | `reach` |
| **Take** `take` | anyone | its stock, into the pack | `reach` |
| **Open, shut** `open` | anyone | a way through, or what is inside | `reach` |
| **Search** `search` | anyone | one find, once | `stoop` |
| **Hide in it** `hide` | anyone afraid | out of all sight until they step out | `reach` |
| **Lift, set down** `lift` | anyone | the thing in their arms | `stoop` |
| **Throw** `throw` | anyone | a hit, a noise, a break | `throw` |
| **Push** `push` | anyone | it slides | `carry` |
| **Light, put out** `light` | anyone | a light, or the dark | `reach` |
| **Break** `break` | anyone | its pieces | `strike` |
| **Mend** `mend` | menders, the Sexton | worn or broken made whole, for supply | `strike` |
| **Stoke** `stoke` | stokers, the Sexton | fuel into a fire | `shovel` |
| **Work at it** `work` | whoever has the post | the post's own goods | `work` |
| **Haul** `haul` | anyone | a bell rung, water raised | `haul` |
| **Dig** `dig` | anyone | a grave opened or filled, a find | `shovel` |
| **Lay the dead** `lay` | anyone | a body out of their arms | `stoop` |
| **Throw water** `douse` | anyone | a fire out | `throw` |
| **Be held** `held` | whom the law takes | penance | `stoop` |

Lift, throw and push come with a thing's weight, and break and mend with whatever can break, so the rows of [the props](#the-props) leave those five out.

## 4. What state is it in?

It is fed by nothing, by a flame or by the hymn. A flame goes out; what the hymn feeds falls silent.

| State | What it means | How it shows |
| --- | --- | --- |
| **Whole** | It works. It is already old. | its picture |
| **Silent** | The hymn does not reach it. The uses that need the hymn end, until the cord or the engine is mended. | without the light laid over it |
| **Out** | Its flame is out. Anyone can light it again. | without the light laid over it |
| **Open** | Or shut, or locked. | a picture of its own |
| **Worn** | Under half its health. It works, slower or for less, until it is mended. | the same picture with more than every whole thing has: a crack right through, a part hanging, a lean |
| **Broken** | No health left. What stays put stands in the way as a wreck, and can be mended. What moves is gone, and leaves its material's pieces. | a wreck, drawn from one side; or the pieces, which are [the litter's](#litter) |
| **Burnt** | The fire has gone out. Its uses end, and one blow turns it to ash. | the same picture, black with soot |
| **Corrupted** | The ground under it is blighted. It still works, and taints whoever uses it. | the same picture under the oil-slick sheen |

- **A state is a picture only when the shape changes:** open, or broken. The others are looks by tag over the one picture. With a picture for every state the props would take about 650 MiB; they take 228.
- **A light is a picture of its own.** A thing is drawn dark, and what shines on it is laid over it, cut to its own box, by a look that lasts while it is fed. The engine always adds the glow a sprite has, so a glow in the thing's own picture could never go out. 57 props have one.
- **What moves is whole or in pieces.** It has no worn state, and leaves no wreck, only [litter](#litter).
- **Every prop can be corrupted,** so the rows leave that out.
- **A light goes out when it is lifted,** so a candle is no lantern.

## 5. Where does it stand, and whose is it?

A prop lists the places it may stand in by tag, and a layout or a generator picks from them.

| Tag | Where |
| --- | --- |
| `street` | the streets |
| `square` | the square |
| `home` | homes |
| `workshop` | the menders' and stokers' workshops |
| `chapel` | the chapel |
| `tower` | the bell tower |
| `ossuary` | the ossuary under the chapel |
| `graves` | the graves |
| `road` | the road outside |
| `waste` | the wasteland |
| `camp` | raiders' camps |
| `pit` | blighted ground |

Its owner is one of eight: `none`, `parish`, `law` (the Assize), `home`, the two trades `hearth` (whoever cooks for a building) and `stokehold` (the stokers and the menders), `raiders` and `cult`.

- Using what is owned is free. Taking it, breaking it or burning it is a crime if someone sees.
- Lifting it is no theft. Putting it in a pack is, or carrying it 160 px from where it belongs.

## The clips

What a body must be able to do for all of it: 19 clips, 65 frames a facing. Step 12c takes this list.

| Clip | What the body does | Frames | How it runs | Uses |
| --- | --- | --- | --- | --- |
| `idle` | stands and breathes | 4 | loops | none: the body itself |
| `walk` | walks | 6 | loops | none: the body itself |
| `run` | runs, in a fight or a flight | 6 | loops | none: the body itself |
| `carry` | walks, arms out before the chest | 6 | loops | push; and walking with what was lifted |
| `throw` | swings up over the head and lets go | 3 | once | throw, throw water |
| `stoop` | bends to the ground | 3 | once, or held down | search, lift, set down, lay the dead, be held |
| `reach` | one hand out at the chest | 3 | once, or held out | be counted, read, take, open, shut, hide in it, light, put out |
| `work` | both hands busy at the waist | 4 | loops | ask it, work at it |
| `strike` | brings a tool or a weapon down | 4 | once, or loops | break, mend |
| `shovel` | thrusts low and heaves | 4 | loops | stoke, dig |
| `haul` | hand over hand down a rope or a lever | 4 | loops | haul |
| `kneel` | on both knees, head bowed | 2 | held | pray, confess |
| `sit` | on a seat 14 px high | 2 | held | sit |
| `eat` | sits, hand to mouth | 3 | loops | eat |
| `lie` | on the back, asleep or dead | 1 | held | sleep |
| `talk` | stands, a hand speaking | 3 | loops | stand by it |
| `shoot` | both hands level | 2 | once | none: the body itself |
| `hurt` | knocked back | 1 | once | none: the body itself |
| `fall` | goes down, and stays: the last frame is the body | 4 | once | none: the body itself |

- Pushing borrows `carry`'s arms, mending is the same blow as breaking, and digging the same heave as stoking.
- There are no ladders. Every floor has stairs, so nobody needs a clip to climb.

## The props

115 props, each with its five answers. Beside each name is its ID. Nine are the game's of today: `lamp`, `casks`, `bench`, `scrap`, `slab`, `stocks`, `cot`, `board` and `remains`. The censer's is `hanging_censer`, since `censer` is the Assize's man. **Drawn** is the size of the whole one in texels, its ink with it, and how many pictures it needs: one a view, and two views for what has a front or hangs on a wall; as many again if it opens; and one of its wreck. The light laid over it is not counted there.

The accepted pictures have this in common:

- **Skulls** are heavy-browed and deep-socketed, their teeth clenched, each cracked or mended in its own way. Some are half machine: an eye of glass, a jaw of iron. A skull is among the largest marks on whatever bears it.
- **Hands** are slender and jointed, and the thumb is where a thumb belongs.
- **What is fixed on stays small.** A horn, a rope, a shell or a frame never outweighs the thing it serves, and one sees where it is fastened.
- **What is worked or read** is large enough to make out: keys, dials, a plate for a hand, the words on a glass.
- **Blood** is old, dark and dried in, so that it never reads as wax.
- **Candles** burn on much of what is tended, also where a row names no flame. Those are part of the picture, and burn on when the hymn stops.
- **A wreck** has gone further than anything in town: its paint flaked down to red rust, its plates eaten through to the ribs, its parts lying beside it.

### The streets and the square

30 props, 66 pictures, 57 MiB with their maps. Step 14f draws them.

| Prop | 1. Made of, and what it shows | 2. Moves | 3. Uses | 4. States | 5. Where, and whose | What it does | Drawn |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Prayer-lamp** `lamp` | Iron, big. A skull in its collar; a flask of gaze, fed by a cord | Fixed | Stand by it | Silent, worn, broken. Fed by the hymn | `street` `square` `chapel` `road`. The parish's | Its light is God's own look. Break it and its ring of light is gone until it is mended. | 83 × 215, 2 |
| **Crate** `crate` | Timber, armful. The sign burnt into each face | Thrown | None of its own | Broken into planks, burnt | `street` `home` `workshop` `camp`. Nobody's | A wall, a missile, a fire. | 112 × 102, 1 |
| **Cask** `cask` | Timber, waist-high. A verse round its head; a dial and a tap | Pushed. Tipped over, it rolls | None of its own | Broken into planks, burnt | `street` `home` `workshop` `camp`. The hearth's | Tipped over, it rolls down the street and into whoever is there. Broken, it spills what it held. | 83 × 113, 1 |
| **Tallow drum** `casks` | Tallow, waist-high. A plate naming who was rendered into it; brass hoops | Pushed | Take | Broken into a spill that waits for a flame, burnt | `street` `chapel` `workshop`. The parish's | The engine's food. Broken, it is a spill; near a flame, a street on fire. | 93 × 123, 1 |
| **Meal sack** `meal_sack` | Cloth, armful. A page saying whose, a red seal | Carried: it is full | Take | Broken into rags, burnt | `street` `home` `workshop`. The hearth's | Ground bone and grey flour. | 71 × 117, 1 |
| **Fire-font** `fire_font` | Iron, waist-high, clad in copper gone green. A skull that weeps; a gauge, a pump arm | Fixed | Throw water | Silent, worn, broken. Fed by the hymn | `street` `home` `workshop`. Nobody's | One to a street, for the fires. Broken, it puts out what burns beside it. Silent, it no longer fills. | 122 × 211, 2 |
| **Junction shrine** `junction_shrine` | Iron, big. A skull under a gable; a green glass, valves, tubes of gaze, a street's worth of cords | Fixed | Work at it, pray | Silent, worn, broken. Fed by the hymn | `street` `square`. The parish's | Where a street's cords meet. Break it, and that street's lamps and horns go dark. | 144 × 273, 2 |
| **Dead-cart** `dead_cart` | Timber, big. A skull on the tail-board, a candle at each corner; iron ribs over the load | Pushed: it has wheels | Lay the dead, hide in it | Out, broken into planks, burnt. Fed by a flame | `street` `chapel` `graves` `road`. The parish's | It takes four of the dead, or hides one of the living under a shroud. Its bell tolls as it rolls. | 322 × 231, 2 |
| **Casket** `casket` | Timber, big. Three bars of brass, a skull over the glass for the face, a red seal; a chain and a padlock, a coupling the engine drinks from | Pushed: it slides on its boards. It opens | Open, shut, lay the dead, hide in it | Open, shut, broken into planks, burnt | `street` `chapel` `graves` `ossuary`. The parish's | Stacked at the chapel's flank. The town never has enough. | 218 × 135, 4 |
| **Warm pew** `bench` | Stone, waist-high. Arches along its back; the engine's main under the seat, a glass let into it | Fixed | Sit | Silent, worn, broken. Fed by the hymn | `street` `square` `graves`. Nobody's | The engine's breath warms it. Silent, it is cold. | 242 × 211, 3 |
| **Edict mask** `edict_mask` | Iron, big. A blindfolded face: it hears, it does not see; two horns to speak with, a slot that prints | Fixed | Read, stand by it | Silent, worn, broken. Fed by the hymn | `street` `square` `chapel`. The Assize's | It prints the Assize's edicts and reads them out. Silent, there is no new one. | 168 × 335, 3 |
| **Penance frame** `stocks` | Iron, big. A bell in an arch, a verse along its foot; a horn that reads out the offence, a tube of gaze | Fixed | Be held | Silent, worn, broken. Fed by the hymn | `square`. The Assize's | Break it and whoever it holds goes free. | 250 × 248, 3 |
| **Weeping saint** `weeping_saint` | Iron, big. A crowned saint, a skull in her hood, water running from her hands of bone; a lever and a pipe | Fixed | Haul, stand by it | Silent, worn, broken. Fed by the hymn | `street` `square`. The parish's | The square's water. Silent, someone must haul the lever. | 190 × 281, 2 |
| **Prayer drum** `prayer_drum` | Brass, big. Five verses cut round it; it turns by itself, under a flask of gaze | Fixed | Pray | Silent, worn, broken. Fed by the hymn | `street` `square` `chapel`. The parish's | Each turn says the prayer for the whole street. Silent, it stops. | 117 × 204, 2 |
| **Fire basket** `fire_basket` | Iron, waist-high. A small bell under the bowl; three black legs, two eyes for the draught | Pushed: its legs are thin | Light, put out, stand by it | Out, broken into scrap. Fed by a flame | `street` `square` `camp`. The Assize's | A Warden's fire. Knocked over, it throws its coals. | 103 × 129, 1 |
| **Wayside saint** `wayside_saint` | Stone, big. Skulls behind glass on every side; a cord into the roof | Fixed | Pray, light, put out | Silent, out, worn, broken. Fed by the hymn and a flame | `street` `square` `road`. The parish's | Their eyes are lit while the engine sings. | 124 × 231, 2 |
| **Tithe hand** `tithe_hand` | Iron, waist-high. An open hand, an eye in its palm; a dial and a small glass that count | Fixed. It opens | Open, shut, take | Silent, open, shut, locked, worn, broken. Fed by the hymn | `street` `square` `chapel`. The parish's | It shuts on a coin. | 118 × 179, 3 |
| **Hymn-horn** `hymn_horn` | Brass, big. The sign over it; three horns, a flask of gaze, four cords | Fixed | Stand by it | Silent, worn, broken. Fed by the hymn | `street` `square` `chapel`. The parish's | It carries the hymn down a street. Break it, and faith falls there. | 147 × 260, 2 |
| **Scrap heap** `scrap` | Iron, waist-high. A skull still in its collar; valves, lenses, pipes | Fixed | Take, search | Worn, broken | `street` `workshop` `waste`. The stokehold's | Supply, for whoever does not mind being seen. | 177 × 156, 2 |
| **Ash heap** `ash_heap` | Earth, waist-high. A skull that would not burn, embers that have not gone out; a shovel | Fixed | Search, dig | Dug, never broken | `street` `graves` `waste`. Nobody's | What the engine could not use. | 183 × 176, 1 |
| **Fungus crib** `fungus_crib` | Iron, big. A skull over the first shelf; gaze over each shelf, a warm pipe | Fixed | Work at it, take | Silent, worn, broken. Fed by the hymn | `street` `home`. The hearth's | The town's greens. Silent, they stop growing. | 230 × 281, 3 |
| **Shroud line** `shroud_line` | Cloth, big. The office printed on one, the sign on another; strung on a dead cord | Fixed: its posts are sunk | Hide in it | Worn, broken, burnt | `street` `home`. The home's | Washing, for the dead. It hides whoever stands behind it. | 262 × 282, 3 |
| **Curfew bell** `curfew_bell` | Brass, big. The Assize's bell; a clock, and an iron arm that strikes | Fixed | Haul | Silent, worn, broken. Fed by the hymn | `square`. The Assize's | The Sexton can haul it himself, and the whole town looks. | 152 × 243, 2 |
| **Ward-beam** `ward_beam` | Timber, waist-high. The Assize's red and bone, its bell, its sentence pasted up; iron spikes, a lamp | Pushed | Read | Out, broken into planks, burnt. Fed by a flame | `street` `square` `road`. The Assize's | A street closed. Light enough to shove aside, and loud. | 226 × 202, 2 |
| **The founder** `founder` | Stone, big. The first of the rendered, crowned, in a red stole; gaze between its hands, organ pipes at its back, a lit half ring over it and a lit ring round it | Fixed | Pray, stand by it | Silent, worn, broken. Fed by the hymn | `square`. The parish's | The hymn's channel runs from the chapel door to its feet. | 400 × 625, 2 |
| **Loose stone** `loose_stone` | Stone, hand. A saint's fist, off a gable | Thrown | None of its own | Never breaks | `street` `square` `graves` `waste`. Nobody's | Thrown, it turns heads. | 70 × 56, 1 |
| **Town gate** `town_gate` | Iron, big. Two robed saints in the bars, the Assize's bell on the lock; an eye in the gable, the wall's own cords | Fixed. It opens | Open, shut | Silent, open, shut, locked, worn, broken. Fed by the hymn | `street`. The Assize's | Silent, it stands as it was, open or shut. | 370 × 480, 5 |
| **Census post** `census_post` | Iron, big. A skull in its gable, the Assize's bell on its side; a green glass, a horn, a plate for a hand, a slot that gives a ticket | Fixed | Be counted, read | Silent, worn, broken. Fed by the hymn | `street` `square` `chapel`. The Assize's | It counts whoever passes. Silent, nobody is counted, and the Assize knows for how long. | 143 × 193, 3 |
| **Hymn-board** `hymn_board` | Timber, big. The sign in its gable, candles at its foot; a green glass over two rows of numbers cut in bone | Fixed | Read | Silent, worn, broken, burnt. Fed by the hymn | `street` `square` `chapel`. The parish's | Tonight's hymn, and how many have not sung it. | 178 × 279, 3 |
| **Listening mast** `listening_mast` | Iron, big. A page sealed over its works; a lattice tower, three brass ears, a comb, a ring of green glass | Fixed | Work at it | Silent, worn, broken. Fed by the hymn | `street` `square` `road`. The Assize's | It hears the waste by night and the square by day. Break it, and what comes is not heard coming. | 160 × 387, 2 |

### A tenement

27 props, 65 pictures, 41 MiB with their maps. Step 15b draws them.

| Prop | 1. Made of, and what it shows | 2. Moves | 3. Uses | 4. States | 5. Where, and whose | What it does | Drawn |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Iron cot** `cot` | Iron, big. The sign at its head; a horn by the pillow | Fixed | Sleep | Silent, worn, broken. Fed by the hymn | `home`. The home's | The horn whispers the hymn all night. | 234 × 214, 3 |
| **Straw pallet** `straw_pallet` | Cloth, big. The sign, stitched | Pushed | Sleep | Broken into rags, burnt | `home` `camp`. The home's | It burns at once, with whoever is in it. | 222 × 128, 2 |
| **Long board** `board` | Timber, big. A verse along its edge; a brass gutter that saves the tallow | Fixed | Eat, sit | Out, worn, broken, burnt. Fed by a flame | `home`. The hearth's | Eight sit to it, under one row of candles. | 419 × 248, 3 |
| **Table** `table` | Timber, waist-high. A verse along its edge | Pushed | Eat | Broken into planks, burnt | `home` `workshop`. The home's | Turned over, it stops a shot. | 180 × 143, 1 |
| **Stool** `stool` | Timber, armful. The sign cut in its seat | Thrown | Sit | Broken into planks, burnt | `home` `workshop`. The home's | The first thing anyone picks up in a fight. | 67 × 73, 1 |
| **Kneeling chair** `kneeling_chair` | Timber, waist-high. The sign in its back | Pushed | Sit, pray | Broken into planks, burnt | `home` `chapel`. The home's | A seat from one side, a prayer from the other. | 134 × 194, 2 |
| **Chest** `chest` | Timber, waist-high. A saint's hand for a hasp, a red seal; a dial lock | Pushed. It opens | Open, shut, take | Open, shut, locked, broken into planks, burnt | `home` `chapel` `ossuary` `camp`. The home's | What a home owns. | 169 × 140, 4 |
| **Vestment press** `vestment_press` | Timber, big. Doors like a small chapel's; bars to breathe through | Fixed. It opens | Open, shut, hide in it | Open, shut, worn, broken, burnt | `home` `chapel`. The home's | Room for one, among the robes. | 181 × 277, 5 |
| **Relic shelf** `relic_shelf` | Timber, big. Skulls among the jars; jars with sealed lids | Fixed | Take, search | Worn, broken, burnt | `home` `workshop` `ossuary`. The home's | What a home keeps of its dead. | 175 × 245, 3 |
| **Jar** `jar` | Glass or clay, hand. A name on the label | Thrown | Take | Broken into sherds | `home` `workshop` `ossuary`. The home's | What was in it is on the floor now. | 37 × 42, 1 |
| **Hearth-engine** `hearth_engine` | Iron, big. A donor's skull, a saint over the pots; ribs, three flues, two grates | Fixed | Work at it, stoke, stand by it | Out, worn, broken. Fed by a flame | `home`. The hearth's | It cooks for the building and heats it. | 280 × 315, 3 |
| **Cauldron** `cauldron` | Iron, armful. A skull under its lip | Carried | Eat, take | Broken into scrap | `home` `camp`. The hearth's | Everyone eats from it. Whatever is put in, everyone eats. | 101 × 82, 1 |
| **Cold press** `cold_press` | Iron, big. A veiled saint in its door; tubes of gaze, a dial, a valve | Fixed. It opens | Open, shut, take | Silent, open, shut, worn, broken. Fed by the hymn | `home`. The hearth's | Silent, what is in it rots in a day. | 172 × 251, 5 |
| **House-lung** `house_lung` | Iron, waist-high. A skull for its face, half of it iron, the fire behind its jaw; two lungs that feed it air | Fixed | Stoke, light, put out, stand by it | Out, worn, broken. Fed by a flame | `home` `workshop`. The home's | One room's warmth, and its breathing. | 196 × 221, 2 |
| **Votive candle** `votive_candle` | Tallow, hand. A name down its side | Thrown | Light, put out, pray | Out, broken into a spill that waits for a flame, burnt. Fed by a flame | `home` `chapel` `ossuary` `graves`. The home's | It goes out when it is lifted. | 46 × 57, 1 |
| **Saint's basin** `saints_basin` | Iron, waist-high. A gaunt saint who pours, a skull in its cowl; a pipe up its back | Fixed | Work at it, throw water | Silent, worn, broken. Fed by the hymn | `home` `workshop`. The home's | For plates, or for the dead. | 127 × 226, 2 |
| **Veil** `veil` | Cloth, big. The sign on each half; an iron rail | Fixed: it hangs on a rail | Hide in it | Worn, broken, burnt | `home` `chapel`. The home's | All the walls most homes have. | 220 × 266, 3 |
| **House shrine** `house_shrine` | Bone, armful. One of the family's own, pages on both sides; a cord to the main | Fixed: it is let into the wall | Pray, light, put out | Silent, out, worn, broken. Fed by the hymn and a flame | `home`. The home's | Their own dead, singing for them. Silent, the eyes go dark. | 139 × 247, 3 |
| **Shroud loom** `shroud_loom` | Timber, big. The sign in the weave; its pattern on punched bone | Fixed | Work at it | Worn, broken, burnt | `home`. The home's | Every home owes the parish a shroud. | 251 × 280, 3 |
| **Hymn-box** `hymn_box` | Brass, armful. The sign on its gable; a horn, a flask of gaze | Fixed: it is bolted up | Stand by it | Silent, worn, broken. Fed by the hymn | `home` `workshop`. The home's | The hymn, indoors. Break it, and faith falls in that home. | 160 × 244, 3 |
| **Pail** `pail` | Iron, armful: oak staves in iron hoops. The sign on its side | Carried | Throw water | Broken into scrap | `home` `workshop` `camp`. The home's | One pail, one fire out. | 63 × 75, 1 |
| **Looking-glass** `looking_glass` | Glass or clay, big. A skull at its crown; a second, smaller lens | Fixed: it is hung | Read | Worn, broken | `home`. The home's | Whoever looks sees how far their own corruption has gone. | 149 × 262, 3 |
| **Door** `door` | Timber, big. The sign over it, a jaw for a letter-slot; an eye behind a small lens | Fixed. It opens | Open, shut | Silent, open, shut, locked, worn, broken, burnt. Fed by the hymn | `home` `chapel` `workshop`. The home's | Shut, it stops sight. The eye sees who knocks. | 141 × 246, 5 |
| **Strongbox** `strongbox` | Iron, armful. A band of paper, sealed in red; a dial lock | Carried. It opens | Open, shut, take | Open, shut, locked, broken into scrap | `home` `chapel` `camp`. The home's | Whoever cannot open it can carry it off. | 107 × 88, 2 |
| **Letters** `letters` | Cloth, hand. Red wax over the knot | Thrown | Read, take | Broken into rags, burnt | `home` `chapel` `road`. The home's | Someone's letters. Reading one is free. Keeping it is theft. | 86 × 69, 1 |
| **Hearth-glass** `hearth_glass` | Timber, waist-high. The sign on its gable, a cloth as over an altar; a green glass, a lens, a cord to the main | Pushed | Ask it, pray | Silent, broken into planks, burnt. Fed by the hymn | `home`. The home's | Every home is lent one. It says the evening office, and looks to see who kneels. | 165 × 165, 1 |
| **Breath-reader** `breath_reader` | Brass, waist-high. The sign on its lid; a lung of hide in a jar, a mask on a hose, a green trace | Pushed | Work at it | Silent, broken into bent brass. Fed by the hymn | `home` `chapel`. The parish's | It breathes for the sick, and writes down what each breath was worth. | 115 × 189, 1 |

### The chapel, its tower, the ossuary, the workshops and the graves

31 props, 77 pictures, 74 MiB with their maps. Step 15c draws them.

| Prop | 1. Made of, and what it shows | 2. Moves | 3. Uses | 4. States | 5. Where, and whose | What it does | Drawn |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Pew** `pew` | Timber, big. The sign at each end; a horn for every sitter, a tube of gaze in the rail | Fixed | Sit, pray | Silent, worn, broken, burnt. Fed by the hymn | `chapel`. The parish's | Four to a pew, each with the hymn in one ear. | 263 × 235, 3 |
| **Altar** `altar` | Stone, big. Four of the dead in its front; a bed cut for a body, cords that take the hymn from it | Fixed | Pray, lay the dead | Silent, worn, broken. Fed by the hymn | `chapel`. The parish's | The dead are given here before they go below. | 406 × 321, 3 |
| **Confession engine** `confession_engine` | Timber, big. A dark cell under a flat, spiked roof, the Assize's bell and a muzzled skull over its door; a horn that listens, a green glass, a needle that cuts it in tallow | Fixed | Confess | Silent, worn, broken, burnt. Fed by the hymn | `chapel`. The Assize's | It lifts the guilt and keeps the words. The Assize reads them. | 290 × 359, 3 |
| **Lectern** `lectern` | Brass, big. A robed saint, a skull in its cowl, holds the book; a reading-lens of gaze | Fixed | Read | Silent, worn, broken. Fed by the hymn | `chapel`. The parish's | Without the lens, the page is blank. | 127 × 210, 2 |
| **Candle tree** `candle_tree` | Iron, big. The sign on its stem | Pushed: its stem is thin | Light, put out, pray | Out, broken into scrap. Fed by a flame | `chapel` `ossuary` `graves`. The parish's | Nine flames. Pushed over, nine fires. | 95 × 201, 1 |
| **Font** `font` | Stone, waist-high. A skull in its foot, a verse, a page; two flasks that light the water | Fixed | Take, throw water | Silent, worn, broken. Fed by the hymn | `chapel`. The parish's | Blessed water, for a flask or a fire. | 151 × 151, 2 |
| **Reliquary** `reliquary` | Brass, armful. A chapel in small, a saint's bone in it; windows of gaze | Carried. It opens | Pray, open, shut, take | Silent, open, shut, locked, broken into bent brass. Fed by the hymn | `chapel` `ossuary`. The parish's | Lifted, it goes dark. Someone always notices. | 100 × 88, 2 |
| **Censer** `hanging_censer` | Brass, armful. A skull before its coals, smoke for the dead; a dial on its chain | Fixed: it hangs on its chain | Light, put out | Out, worn, broken. Fed by a flame | `chapel` `ossuary`. The parish's | Its smoke keeps corruption off whoever stands under it. | 81 × 156, 2 |
| **Banner** `banner` | Cloth, big. The sign, a skull under it; its verse punched in holes, for the organ to read | Fixed: it is hung | Hide in it | Worn, broken, burnt | `chapel` `street`. The parish's | Room behind it for one. | 167 × 316, 3 |
| **Great bell** `great_bell` | Brass, big. The sign cast in its side; a hammer on a clock | Fixed | Haul | Silent, worn, broken. Fed by the hymn | `tower`. The parish's | It calls the town to the chapel, whoever rings it. | 316 × 346, 2 |
| **Bier** `bier` | Timber, big. The sign on the shroud; four small wheels | Pushed: it has wheels | Lay the dead | Out, broken into planks, burnt. Fed by a flame | `chapel` `ossuary` `graves`. The parish's | It takes one, with a candle at each corner. | 279 × 167, 2 |
| **Rendering slab** `slab` | Stone, waist-high. A skull and a verse on its edge; a drain, a lamp of gaze on an arm, the Sexton's tools | Fixed | Lay the dead, work at it | Silent, worn, broken. Fed by the hymn | `ossuary`. The parish's | Where the dead are made ready for the engine. | 268 × 264, 3 |
| **Choir rack** `choir_rack` | Bone, big. Fifteen of the rendered, in their collars; keys, and the cords that carry them up | Fixed | Work at it, pray | Silent, worn, broken. Fed by the hymn | `ossuary`. The parish's | One rack sings for one street. Break it, and that street's lamps go dark. | 295 × 410, 3 |
| **Saint's tomb** `saints_tomb` | Stone, big. A saint asleep in stone on its lid, mourners round it; gaze behind the stone eyes, a pipe | Fixed | Pray | Silent, worn, broken. Fed by the hymn | `ossuary` `chapel`. The parish's | What is under the lid has not rotted. Nobody asks why. | 329 × 233, 3 |
| **Urn** `urn` | Glass or clay, armful. A name under red wax; a brass lid, screwed down | Thrown | Search | Broken into sherds | `ossuary` `graves`. The parish's | What is left when tallow and bone are taken. | 74 × 74, 1 |
| **Stack of bones** `stack_of_bones` | Bone, waist-high. Skulls on top, facing out; one pair of eyes, still lit | Fixed: it is stacked | Take, search | Worn, broken | `ossuary` `graves`. The parish's | Sorted by length. | 207 × 179, 2 |
| **Grille gate** `grille_gate` | Iron, big. A skull for a boss; a chain and a lock | Fixed. It opens | Open, shut | Open, shut, locked, worn, broken | `ossuary` `chapel` `graves`. The parish's | It stops a body and lets sight through. | 208 × 295, 5 |
| **Grave** `grave` | Earth, big. Candles; a pipe to breathe by, a bell on a wire | Fixed | Dig, lay the dead | Out, dug, never broken. Fed by a flame | `graves`. The parish's | The bell rings if what is buried stirs. | 292 × 229, 2 |
| **Headstone** `headstone` | Stone, waist-high. The sign, a name; a bead of gaze | Fixed | Read, pray | Silent, worn, broken. Fed by the hymn | `graves`. The parish's | The bead goes dark when the one below has turned. | 115 × 145, 2 |
| **Tool rack** `tool_rack` | Timber, big. The sign on its gable; saws, spades, hooks, a pair of dividers | Fixed | Take | Worn, broken, burnt | `workshop` `ossuary`. The stokehold's | A weapon for anyone, in reach of everyone. | 190 × 250, 3 |
| **Mender's bench** `menders_bench` | Timber, big. A skull on the bench, half machine, waiting for its collar; a lens on an arm, a hand of brass, a green glass | Fixed | Work at it | Silent, worn, broken, burnt. Fed by the hymn | `workshop`. The stokehold's | Where a collar is fitted. | 247 × 187, 3 |
| **Anvil** `anvil` | Iron, waist-high. The sign on its side; a hammer | Fixed | Work at it | Worn, broken | `workshop`. The stokehold's | Heard through a wall. | 129 × 146, 2 |
| **Forge** `forge` | Stone, big. A skull at each corner; three flues, two lungs | Fixed | Stoke, work at it, light, put out, stand by it | Out, worn, broken. Fed by a flame | `workshop`. The stokehold's | The hottest thing in town but one. | 302 × 406, 3 |
| **Chain hoist** `chain_hoist` | Iron, big. A verse along its beam; a drum, a block, a weight | Fixed | Haul | Worn, broken | `workshop` `ossuary` `tower`. The stokehold's | It lifts what no one can carry. | 283 × 348, 3 |
| **Parts bin** `parts_bin` | Iron, waist-high. The sign on its side; collars, dials, lenses | Fixed | Take, search | Worn, broken | `workshop` `road`. The stokehold's | Supply, sorted. | 163 × 143, 2 |
| **Reckoner** `reckoner` | Timber, big. A hand raised in blessing; bone beads on wires, keys, a green glass | Fixed | Work at it, read | Silent, worn, broken, burnt. Fed by the hymn | `workshop` `chapel`. The parish's | It counts the dead, the fed and the owed. | 243 × 297, 3 |
| **Votive bank** `votive_bank` | Tallow, big. Seven of the dead over four rows of candles; a brass gutter under each row, to take the tallow back | Fixed | Light, put out, pray | Out, worn, broken, burnt. Fed by a flame | `chapel`. The parish's | One for every name the town still says. | 287 × 282, 3 |
| **Scribe-engine** `scribe_engine` | Brass, big. A skull in its gable, a pot of red wax; keys, a green glass, a roll of paper, eight pipes | Fixed | Work at it, take | Silent, worn, broken. Fed by the hymn | `chapel` `workshop`. The parish's | What the engine says is printed here and sealed by hand. A forged page needs all of it, and nobody looking. | 238 × 315, 3 |
| **Parish table** `parish_table` | Brass, big. Five of the wise round its stem, the chapel in small; a green light for every hearth, a reading-glass on an arm | Fixed | Read, ask it | Silent, worn, broken. Fed by the hymn | `chapel`. The parish's | The town, with a light for every hearth. A dark one gets a pin, then a visit. | 228 × 211, 2 |
| **Remembrancer** `remembrancer` | Glass or clay, waist-high. The skull of somebody wise, on a cushion; a bell of glass, forty wires, a small green glass | Pushed | Ask it, pray | Silent, broken into sherds. Fed by the hymn | `chapel` `ossuary` `home`. The parish's | Ask, and the glass writes what they would have said. | 149 × 166, 1 |
| **Charge jars** `charge_jars` | Glass or clay, waist-high. A verse along the tray, red wax on the full ones, a skull in one; six jars of gaze, joined; a glass with six bars | Fixed: it is piped in | Work at it | Silent, worn, broken. Fed by the hymn | `chapel` `ossuary` `workshop`. The stokehold's | A day's gaze, kept for the night. Break one, and it takes the rest. | 212 × 215, 3 |

### The wasteland

27 props, 52 pictures, 56 MiB with their maps. Step 18b draws them.

| Prop | 1. Made of, and what it shows | 2. Moves | 3. Uses | 4. States | 5. Where, and whose | What it does | Drawn |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **The dead** `remains` | The dead, big. A red seal, if anyone gave them one | Carried | Search | Shrouded or not; burnt to bones. No blow breaks it | `street` `home` `chapel` `ossuary` `graves` `waste` `road`. Nobody's | Carried in both arms, to a cart, a slab or a grave. The body is the person as they fell, in their own clothes; only the shroud is a picture of its own. | 204 × 126, 1 |
| **Tag tree** `tag_tree` | Timber, big. Tags and small skulls for those who did not arrive; bells, dead cords | Fixed | Read | Worn, broken, burnt | `road` `waste` `graves`. Nobody's | Each tag is a name. | 300 × 365, 2 |
| **Cord spool** `cord_spool` | Timber, waist-high. The sign on its cheek; a hundred paces of dead cord | Pushed. Tipped over, it rolls | Take | Broken into planks, burnt | `road` `waste` `workshop`. Nobody's | Pushed down a slope, it does not stop. | 142 × 160, 1 |
| **Boulder** `boulder` | Stone, big. The sign, painted by whoever got this far | Fixed | None of its own | Never breaks | `waste` `road`. Nobody's | Cover. | 246 × 174, 1 |
| **Briar of cords** `briar_of_cords` | Iron, big. A skull caught in it; cords that kept growing | Fixed | None of its own | Worn, broken | `waste` `pit`. Nobody's | Whoever pushes through is snagged and cut. | 212 × 107, 2 |
| **Dead engine** `dead_engine` | Iron, big. A donor's skull, its eyes out; ribs, pipes, cut cords | Fixed | Search, take | A wreck already, it never breaks | `waste` `pit`. Nobody's | A parish stood round this one. | 325 × 384, 1 |
| **Dead hauler** `dead_hauler` | Iron, big. A skull a man high, a chapel for a cab; wheels, flues, a boiler | Fixed | Search, hide in it | A wreck already, it never breaks | `road` `waste`. Nobody's | It brought the dead in from the farms. | 485 × 439, 2 |
| **The old main** `old_main` | Iron, big. A verse on every length, the bones of whoever slept there last; brass hoops, torn cords | Fixed | Hide in it, search | A wreck already, it never breaks | `waste` `road`. Nobody's | A pipe wide enough to sleep in. | 435 × 331, 2 |
| **Fallen saint** `fallen_saint` | Stone, big. A stone saint, face up, its crown broken; one eye of glass, unlit | Fixed | Hide in it, pray | Never breaks | `waste` `road`. Nobody's | There is room to hide in the hood. | 416 × 360, 1 |
| **Raiders' tent** `raiders_tent` | Cloth, big. The parish's sign, hung head down; hide over a machine's ribs | Fixed: it is pegged | Sleep, hide in it, search | Worn, broken, burnt | `camp`. The raiders' | Three sleep in it. | 351 × 261, 3 |
| **Campfire** `campfire` | Timber, armful. A wooden saint, half burnt; a pot on three lengths of pipe | Fixed: it is alight | Light, put out, eat, stand by it | Out, broken. Fed by a flame | `camp` `road`. The raiders' | It can be seen from as far as the dark goes. | 175 × 138, 2 |
| **Barricade** `barricade` | Iron, big. A pew's end, skulls on spikes; a chapel grating | Fixed | None of its own | Worn, broken | `camp` `road`. The raiders' | Shots go over it. Nobody else does. | 260 × 219, 3 |
| **Shot locker** `shot_locker` | Iron, waist-high. The Assize's bell and two seals; shells stood in a row | Fixed. It opens | Open, shut, take | Open, shut, locked, worn, broken | `road` `street` `camp`. The Assize's | Counted every night. | 196 × 179, 5 |
| **Road saint** `road_saint` | Stone, big. A crowned saint, one arm out; a lens with nothing behind it | Fixed | Read, pray | Worn, broken | `road`. The parish's | It points to the nearest lamp, if that is still lit. | 265 × 306, 2 |
| **Gibbet** `gibbet` | Iron, big. The Assize's bell over it; a cage in the shape of a man, the man still in it | Fixed | Read, search | Worn, broken | `road`. The Assize's | The plate says what for. | 179 × 334, 2 |
| **Cairn** `cairn` | Stone, waist-high. A skull, dead candles; a bell on a pipe | Fixed | Search, dig | Worn, broken | `waste` `road` `graves`. Nobody's | Someone was buried here by someone in a hurry. | 205 × 197, 2 |
| **Dead lamp** `dead_lamp` | Iron, big. A skull fallen from its collar; a broken flask, a cut cord | Fixed | None of its own | The prayer-lamp's own broken one. Mended, it is a prayer-lamp | `road` `waste`. The parish's | A prayer-lamp, broken, so it needs no picture of its own. Mended, it is a ring of safety again. | the prayer-lamp's wreck |
| **Idol** `idol` | Bone, big. The parish's sign, head down, in bone; cords that run into the ground | Fixed | Pray | Worn, broken | `pit`. The cult's | What they pray to answers. | 345 × 286, 2 |
| **Nest** `nest` | Tallow, big. Candles, collars, skulls; ribs of pipe under the fat | Fixed | Search | Worn, broken, burnt | `pit` `waste`. Nobody's | Something lives in it, and it burns very well. | 303 × 230, 2 |
| **Bedroll** `bedroll` | Cloth, armful. A tin saint tied to it | Thrown | Sleep | Broken into rags, burnt | `camp` `road`. The raiders' | Rest, wherever it is put down. | 139 × 104, 1 |
| **Wind-organ** `wind_organ` | Brass, big. A verse along its foot, arches; a chapel's pipes, played by the wind | Fixed | None of its own | A wreck already, it never breaks | `waste`. Nobody's | Its moan hides every footstep within 120 px. | 304 × 415, 2 |
| **Fallen pillar** `fallen_pillar` | Stone, big. A skull in its capital; a pipe up its heart | Fixed | None of its own | Never breaks | `waste` `road`. Nobody's | Cover, two deep. | 373 × 284, 2 |
| **Cry-wire** `cry_wire` | Iron, hand. Small skulls and tin; a barbed wire at the shin, bells, and a horn at one end | Fixed: it is staked | None of its own | Broken | `camp` `road` `pit`. The raiders' | Trodden on, it cries, and the camp wakes. One blow cuts it. | 216 × 148, 3 |
| **Cage** `cage` | Iron, big. A skull on the lock; bars under a chapel roof | Fixed. It opens | Open, shut, be held | Open, shut, locked, worn, broken | `camp`. The raiders' | It holds two. | 220 × 277, 3 |
| **Loot sack** `loot_sack` | Cloth, armful. The sign, sawn off something; pipes, a hand of brass | Thrown | Take | Broken into rags, burnt | `camp`. The raiders' | Some of it is the town's. | 122 × 118, 1 |
| **Dead desk** `dead_desk` | Iron, big. The sign on its front, a skull left on top; a green glass still lit, keys, a bent aerial | Fixed | Read, search | A wreck already, it never breaks | `road` `waste`. Nobody's | It has asked the same thing since before the ash. Answered, it asks something else. | 209 × 242, 2 |
| **Raiders' set** `raiders_set` | Iron, waist-high. The parish's sign, flown upside down; a green glass, a crank, a wire up a pole | Fixed | Work at it, take | Worn, broken | `camp`. The raiders' | Three dead machines made into one. It hears the hymn, and knows when it stops. | 144 × 262, 2 |

## Litter

What lies about and nobody picks up. It is no prop: it has no use and no state, everyone walks over it, and a layout or a generator strews it. The pieces a broken thing leaves are the same pictures.

| Litter | What lies there | What breaks into it |
| --- | --- | --- |
| **Rubble** `rubble` | field stone, half a brick, a length of moulding | stone |
| **Planks** `planks` | a board with half the sign burnt in, split staves, a crate's corner | timber |
| **Plating** `plating` | a riveted plate, a curled one, the end of a brass verse | iron |
| **Pipes** `pipes` | a flanged length, an elbow, a thin brass feed | iron, brass |
| **Cords** `cords` | a torn loop, a length with its clamp, short ends cut clean | – |
| **Casings** `casings` | spent brass, a strip of its belt | – |
| **Sherds** `sherds` | a jar's neck, green glass, half a bowl | glass and clay |
| **Bones** `bones` | ribs, somebody's rags and a boot's sole, the top of a skull | bone; cloth, whose rags are `bones_b` |
| **Plants** `plants` | a dry tuft, a thorn's runner, a brown wreath | – |
| **Sweepings** `sweepings` | trodden pages, stubs drowned in tallow, ash and a broken seal | tallow, and whatever has burnt |

- **Where it lies:** against a wall or in a corner, and in the wasteland at the foot of something that stands, so that it says what happened there. Something small on open ground reads as something to pick up, so none is strewn there. The crumbs painted into a ground are the ground's own.
- **Eight pictures a kind,** 80 in all and 6.7 MiB: three single pieces, `_a`, `_b` and `_c`; two scatters, `_scatter_1` and `_scatter_2`; a pile along a wall either way, `_foot_x` and `_foot_y`; and one in a corner, `_corner`. All are hand-size, under 10 px, but for the tip of a board in `planks_foot_x` and `planks_corner`, which reaches 10.5 and comes down when the game's are drawn.
- **A piece is set by its middle, a pile by the wall's foot,** so a pile goes on the wall's own line.
- **One kind serves every place:** `stone=` puts another quarry's stone, brick or wood in place of its own.
- **To add a kind,** write its three pieces in the mockup's `props-pass/litter.py` and give them a row in its `KINDS`; for one more design, add a fourth piece to a row. `sheet_litter.py` draws them all, and prints how high they are and what they cost.

## Variants

A second or a third drawing of what stands more than once in a room. To the game it is the same prop, with the same ID, uses, states and size, and the layout picks the picture. There are 13 of nine props, 4.6 MiB in all, each named by its prop and a letter: `crate`, `cask`, `stool` and `pew` have a `_b` and a `_c`, and `cot`, `candle_tree`, `remains`, `bedroll` and `boulder` a `_b`.

- **A variant differs in shape first,** then in colour, and in its marks last. The two pews are seen from behind, as the nave shows them.
- **Three miss their prop's size as drawn,** and their asset step brings them to it: `crate_c` is 20 px high, over an armful's 18, and `cask_b` and `cask_c` are 17 and 13, under waist-high's 18.
- **To add one,** write a file in the mockup's `props-pass/variants/`. `tryvar.py` shows it beside its prop.

## The yard

Step 14d's ten, one for each thing a prop can do. They stand in a test yard on placeholders, in a room no menu and no road reaches.

| What it does | Prop |
| --- | --- |
| **Slides** | crate `crate` |
| **Rolls** | cask `cask` |
| **Is carried** | meal sack `meal_sack` |
| **Is thrown** | stool `stool` |
| **Opens** | chest `chest` |
| **Is sat on** | pew `pew` |
| **Is slept in** | iron cot `cot` |
| **Hides someone** | vestment press `vestment_press` |
| **Burns** | straw pallet `straw_pallet` |
| **Breaks** | jar `jar` |
