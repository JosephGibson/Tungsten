# Places

What each place of this game is built from: one form of 16 lines, filled in for four places, so a new place is a sheet here and its pictures, never a system of its own. `direction.md` says how a tile is drawn, and [`props.md`](props.md) what stands on it. In the game's roadmap Step 14c gives the tiles what the form needs of the engine, Step 14e draws the streets' sheet, Step 14g lays the town, and Steps 15b, 15c and 18b draw the tenement's, the chapel's and the wasteland's. Change a line here only together with the places that follow from it.

The owner accepted it on 2026-12-29, over a mockup that stays on the machine it was made on, in `examples/04_sexton/target/tungsten/mockup/props/`: the four places on its fourth round (`round4/index.html`), and [the colours](#colours) of the walls and the grounds on its fifth, at the quieter of its two strengths (`round5/index.html`, B). `round5/b/` holds the pictures of that strength: each place, `street`, `home`, `chapel` and `waste`, as `<place>_day.png`, `_night`, `_silent` (not the wasteland, which has no hymn to lose) and `_paint`, which is full light; each wall and each ground under its ID, as `wall_ashlar.png`. `r5/` is the code that drew them. The nights there are brighter than the game's own.

## The form

| Line | What it asks for |
| --- | --- |
| **Laid out** | its size in cells, and what opens onto what |
| **Ground** | each kind over 4 × 4 cells, with its variants |
| **Edges** | where two grounds meet |
| **Walls** | a cell thick, a storey high |
| **Corners** | what stands where two walls meet |
| **Doors** | the gap and its frame; the door itself is a prop |
| **Windows** | the frame and its glass; the light in it is laid over, as [a prop's](props.md#4-what-state-is-it-in) is |
| **Low version** | the wall cut down where it would hide the Sexton: a tile's `cut` |
| **Stairs** | each way, each kind |
| **Roofs** | gone while he is under them |
| **Works** | the mains, cords and gratings laid over all of it |
| **Landmark** | the one thing drawn whole |
| **Worn** | of each of the above, and the small marks of wear laid over it |
| **Corrupted** | of each of the above |
| **Lights** | which, how far, and what goes dark with the engine |
| **Props** | by tag, from [`props.md`](props.md#the-props) |

"Each way" is once for each of the two directions a wall runs in. A picture of ground is 192 × 96 texels, of wall 192 × 288, of a wall cut low 192 × 123, of roof 192 × 240, and a mark is 96 × 96. A line that a place has no use for says "not needed", and why.

## What keeps a ground from repeating

- **Painted in blocks.** A ground is one picture over 4 × 4 cells, cut into sixteen, so that its stones cross the cells. Any block of a kind fits beside any other.
- **Laid turn about.** A block may be mirrored. The commonest grounds have two blocks, so four looks; the rest have one, so two. No look lies beside itself. A wall has at least three blocks, and a worn one.
- **Tinted.** The cells drift a little warmer, cooler or darker across a place, on the same picture.
- **Marked.** Puddles, soot, moss, crumbs and loose pages fall at random over all of it. [Litter](props.md#litter) does not: it is laid at the foot of walls and in corners.

A tile layer can do neither the second nor the third yet: it draws every cell the same way round and in its layer's one tint. Step 14c adds both beside the block (SX61). Without the mirror each block of ground needs a twin, about 82 MiB more. `t_slabs_varied.png` in `round5/b/` is the square laid by all four habits, and `t_slabs_plain.png` the same block over and over.

## The streets and the square

The streets, the lanes, the yards, the square and the town's own wall. Step 14e draws it.

| Line | What it is | Pictures | MiB |
| --- | --- | --- | --- |
| **Laid out** | Streets four cells wide, lanes two, the square twelve by twelve. Two storeys stand on a street's far side. Its near side is cut low as he passes. | – | – |
| **Ground** | Basalt setts in the streets, with a brick gutter and wheel ruts. In the square, slabs from every quarry, set in rings of buff, black and liver round the founder. Brick on its edge in the yards, river stones in the back lanes, buff and black before the chapel door. Mud and duckboards where nobody paid. Lids over the dead, five kinds. | 178 | 50.1 |
| **Edges** | A kerb of buff stone round slabs, a ragged edge for setts, stones and brick, a soft one for mud. The higher ground laps the lower, so three do for all. | 36 | 10.1 |
| **Walls** | Eight kinds. For the parish, buff limestone in dark bands, and the dark stone. For homes, burnt brick with a net of black ends, common brick, oak and plaster, tarred board. For the works, plate over plate. For the town's own wall, field stone. Three blocks of each, and a worn one. Three cornices. | 35 | 29.5 |
| **Corners** | A buttress with a spire on stone, an iron post on brick and plate, an oak one on plaster and board, long and short blocks on field stone. | 4 | 3.4 |
| **Doors** | Pointed and three ribs deep on stone, iron-framed on brick, low under an oak beam on plaster. Each way. | 6 | 5.1 |
| **Windows** | A lancet with a saint in the glass on stone, four iron panes on brick, small leaded ones on plaster. Each way, and each boarded up once. | 9 | 7.6 |
| **Low version** | Nine px of the wall itself, cut clean, black along the top. Six kinds, each way. A door leaves its gap. The near side of a street is cut in a wide box round him, so that the street stays in sight. | 12 | 4.3 |
| **Stairs** | Iron, up a tenement's side, three cells to a storey. Each way. | 6 | 5.1 |
| **Roofs** | Copper gone green for the parish, burnt tile and slate for homes. Each with a spiked ridge, a gable, a dormer and a flue. | 18 | 12.7 |
| **Works** | A brass main along the walls, with its bends and valves. Cords from hook to hook overhead. Gratings with the fire under them, and channels of gaze set in the paving. | 24 | 6.8 |
| **Landmark** | The chapel's front: two dark towers, the rose, the door, and organ pipes four men high. One building, in strips a cell wide. | 48 | 40.5 |
| **Worn** | Each roof with its slates slipped. Over anything, marks laid at random: pages pasted up, red seals on what is shut, runs of soot, rust and lime, moss, puddles, crumbs, tin edicts, wall anchors, a niche with a skull. | 59 | 10.0 |
| **Corrupted** | Slabs, setts, brick and mud in black glass with the oil-slick sheen; other grounds take the nearest. Walls, stairs and roofs take the sheen and need no picture. | 64 | 18.0 |
| **Lights** | Prayer-lamps, gaze, 160 px, far enough apart that the dark stands between two. Fire baskets, amber, 120 px. A saint's candles, 40 px. Green glass, 30 to 70 px by its size. With the engine silent only the flames are left. | – | – |
| **Props** | Those tagged `street` or `square`. | – | – |
| **All of it** |  | **499** | **203.0** |

## A tenement's inside

The rooms, the stair and the halls, and a workshop on the same sheet. Step 15b draws it.

| Line | What it is | Pictures | MiB |
| --- | --- | --- | --- |
| **Laid out** | Rooms of four by four to eight by six cells, off a stair. One storey is seen at a time. | – | – |
| **Ground** | Scrubbed oak in rooms. Red and straw tile in kitchens, green and straw in wash-places. Iron plate in halls. Three rugs, each two cells square. Variants: a missing board, a stain, a patch, a hatch. | 68 | 19.1 |
| **Edges** | An oak sill where boards meet tile, an iron one where either meets plate. | 4 | 1.1 |
| **Walls** | Green paper over oak panels, ochre plaster over green tile, limewash over a blue dado: four blocks of each. Sleeping niches in oak, three high, their curtains drawn or open. A thin iron partition. | 22 | 18.6 |
| **Corners** | The streets' iron post. | – | – |
| **Doors** | A gap in the partition, each way. The front door's is the streets'. | 2 | 1.7 |
| **Windows** | The streets' iron panes, from inside. Each way. | 2 | 1.7 |
| **Low version** | Nine px, for wall, niche and partition. Each way. | 6 | 2.2 |
| **Stairs** | Iron, up and down. Each way. | 12 | 10.1 |
| **Roofs** | Not needed. The floors above are not drawn while he is inside. | – | – |
| **Works** | The main along the wall's head, its down-pipes, a grating over the warm flue, tubes of gaze on chains. | 10 | 2.8 |
| **Landmark** | Not needed. The hearth-engine is its heart, and a prop. | – | – |
| **Worn** | Each finish leaking, and each coming away from what is under it. Marks: pages and letters pinned up, drips, grease, soot over a flame, crumbs and straw, wax, a cobweb, what hangs on a nail. | 42 | 10.1 |
| **Corrupted** | The boards' and the tiles' twins. The rest takes the sheen. | 32 | 9.0 |
| **Lights** | The hearth-engine, amber, 130 px. A house-lung, 80 px. A candle, 60 px. A tube of gaze, 90 px, and green glass, 30 to 70 px, both dark when the engine is silent. | – | – |
| **Props** | Those tagged `home`. A workshop stands on this sheet too, with those tagged `workshop`. | – | – |
| **All of it** |  | **200** | **76.4** |

## The chapel, its bell tower and the ossuary

The nave, the tower and what lies under both. Step 15c draws it.

| Line | What it is | Pictures | MiB |
| --- | --- | --- | --- |
| **Laid out** | A nave of twelve by six cells, the engine at its head on a stepped floor. A tower of three by three. The ossuary under it all, down a stair. | – | – |
| **Ground** | Buff and black squares before the altar, an aisle of green and black inlay, the sign in bits of glass, the lit ring round the engine. The streets' slabs and lids for the rest. Below, wet brick, with bone set on end along its walls. | 72 | 20.2 |
| **Edges** | A step's lip, for the engine's floor and the altar's. | 12 | 3.4 |
| **Walls** | Above: banded stone over oak panels, the altar's wall painted blue with the sign for stars, organ pipes. Below: wet brick with niches of skulls, drawers of the paid-for, bone stacked to the vault. Four blocks of each, one of them worn. | 24 | 20.2 |
| **Corners** | A bundle of thin piers, two storeys high. Below, a squat one. | 3 | 2.5 |
| **Doors** | The front door from inside, and a plain arch to the tower. Each way. | 4 | 3.4 |
| **Windows** | Lancets two storeys high, two saints to choose from, each way. The rose, over the engine. | 17 | 14.3 |
| **Low version** | Nine px, for stone, pipes and brick. Each way. | 6 | 2.2 |
| **Stairs** | Stone, down to the ossuary. The tower's, square about a well. | 9 | 7.6 |
| **Roofs** | Not needed. The vault's ribs stop as stumps on the walls, and the nave's floor is not drawn while he is below. | – | – |
| **Works** | Cords from the engine to every wall and down through the floor, the main, gratings, a hanging chain. | 12 | 3.4 |
| **Landmark** | The engine of the dead, with its pipes. It stands in the game today. | – | – |
| **Worn** | The aisle's inlay, walked through. The walls' worn blocks are counted above. Marks: pages, red seals, pools of wax, tin thanks on nails, soot, damp, loose bones, a cobweb. | 44 | 6.8 |
| **Corrupted** | The squares' and the wet brick's twins. The rest takes the sheen. | 32 | 9.0 |
| **Lights** | The engine, amber, 130 px. Its ring and the choir racks, gaze, 90 and 110 px. Candle trees, 80 px. Altar and font, 40 px. Green glass, 30 to 70 px. With the engine silent, the candles are all there is. | – | – |
| **Props** | Those tagged `chapel`, `tower` or `ossuary`. The graves, `graves`, stand on the streets' mud and river stones. | – | – |
| **All of it** |  | **235** | **93.0** |

## The wasteland

A site, and the road to it. Step 18b draws it.

| Line | What it is | Pictures | MiB |
| --- | --- | --- | --- |
| **Laid out** | A site grown from a seed, up to forty cells across, with a road of four cells through it. Three kinds of site share the sheet. | – | – |
| **Ground** | Brown dust, with an old street's slabs showing through it. Pale ash, combed by the wind. Dried clay in plates, salt, slag round what burnt. The road's buff slabs, heaved and missing. Dead grass over any of it. | 76 | 21.4 |
| **Edges** | Ash over dust, and the road breaking up into both. Clay, salt and slag end in their own loose plates. | 24 | 6.8 |
| **Walls** | The streets' stone and brick at three broken heights. Two painted saints, half gone. The raiders' own: sheets of what stood here, and mud and straw. | 12 | 10.1 |
| **Corners** | A pier standing alone, whole and broken. | 2 | 1.7 |
| **Doors** | Not needed. A broken wall is its own way in. | – | – |
| **Windows** | A lancet with nothing in it. Each way, in stone and in brick. | 4 | 3.4 |
| **Low version** | A line of rubble, of stone, brick or tin. Each way. | 6 | 2.2 |
| **Stairs** | The streets' stone and iron, cut short. | 4 | 3.4 |
| **Roofs** | Not needed. They have all come down. | – | – |
| **Works** | The main, toppled and split. Cords lying slack. Drifts of ash against anything that stands. | 18 | 5.1 |
| **Landmark** | The saints of the road: rusted iron, three men high, holding the cords. They mark the way in from as far as he can see. Standing, headless, down. | 12 | 10.1 |
| **Worn** | All of it is, so no tile needs a second version. Marks: pages the wind has left, seals broken, ruts, footprints, bones, and what the ash has half swallowed: a crown, a cart's hoops, a finial, a split pipe. | 40 | 5.6 |
| **Corrupted** | The dust's, the clay's and the road's twins. The rest takes the sheen. | 48 | 13.5 |
| **Lights** | None of its own: no engine, no gaze. A campfire, amber, 170 px. One candle. A dead desk's green glass, 50 px, on the last of its cell. A mended lamp gives its 160 px back. | – | – |
| **Props** | Those tagged `road`, `waste`, `camp` or `pit`. | – | – |
| **All of it** |  | **246** | **83.2** |

## The walls and the grounds

The 18 walls and 26 grounds the owner saw one by one, with where each is laid and the ramps it takes, most first. Black joints take soot. Three more stand in the pictures of the places alone: limewash over a blue dado in a tenement (`salt`, `cloth`), the altar's blue wall with the sign for stars (`cloth`, `burnt`), and the ossuary's wet brick (`burnt`, `moss`). Five are on no sheet yet, and free for the next place.

| Wall | Where | Ramps |
| --- | --- | --- |
| **Buff limestone, dark bands** `wall_ashlar` | the streets; the chapel's nave; ruins outside | `buff`, `liver`, `soot` |
| **The dark stone** `wall_liver` | the streets; the towers of the chapel's front | `liver`, `buff`, `soot` |
| **Field stone and brick lacing** `wall_rubble` | the town's own wall | `buff`, `soot`, `salt`, `liver`, `burnt` |
| **Burnt brick, a net of black ends** `wall_brick` | the streets' homes; ruins outside | `burnt`, `salt`, `buff`, `setts` |
| **Common brick, mended** `wall_brickold` | the streets' homes | `burnt`, `salt` |
| **Oak and plaster** `wall_timbered` | the streets' homes | `ochre`, `oak`, `soot`, `burnt` |
| **Tarred board** `wall_boarded` | the streets' homes | `timber`, `soot`, `oak` |
| **Plate over plate** `wall_ironclad` | the streets' works | `russet`, `soot`, `timber` |
| **Old paper, with the sign on it** `wall_damask` | a tenement's rooms | `glaze` |
| **Oak, cut like hung linen** `wall_panelled` | under the paper in a tenement's rooms, its sleeping niches; the foot of the nave's walls | `oak`, `soot` |
| **Plaster over a green dado** `wall_plaster` | a tenement's kitchen | `ochre`, `glaze` |
| **Bottle-green tile** `wall_tiled` | under the plaster in a tenement's kitchen | `glaze`, `soot`, `ochre` |
| **The painted saints** `wall_saints` | two outside, half gone | `salt`, `ochre`, `burnt`, `glaze`, `cloth` |
| **The town's own, stacked** `wall_bones` | the ossuary | `bone`, `soot`, `oak` |
| **Drawers of the paid-for** `wall_drawers` | the ossuary | `buff`, `soot`, `oak` |
| **Sheets from what stood here** `wall_tin` | raiders' camps | `glaze`, `soot`, `timber`, `russet`, `burnt` |
| **Mud and straw** `wall_daub` | raiders' camps | `dust` |
| **Pages of the office** `wall_papered` | no sheet yet | `page`, `soot`, `ochre` |

| Ground | Where | Ramps |
| --- | --- | --- |
| **Basalt setts, a brick gutter** `floor_setts` | the streets | `setts`, `earth`, `buff`, `burnt` |
| **Slabs from every quarry** `floor_opus` | the square; the chapel's nave | `soot`, `liver`, `buff`, `earth` |
| **Rings, brass between** `floor_rounds` | round the founder | `liver`, `buff`, `soot`, `brass` |
| **Buff and black** `floor_checker` | before the chapel's door, and before its altar | `soot`, `buff` |
| **Lids** `floor_ledgers` | over the dead, in the square and the nave | `buff`, `soot`, `liver` |
| **Brick on its edge** `floor_herring` | the yards | `burnt`, `earth`, `moss` |
| **River stones** `floor_cobbles` | the back lanes; the graves | `earth`, `soot`, `setts`, `buff`, `liver` |
| **Mud, straw, duckboards** `floor_mire` | where nobody paid; the graves | `earth`, `soot`, `oak` |
| **Scrubbed oak** `floor_planks` | a tenement's rooms | `oak` |
| **Kitchen tile** `floor_quarry` | a tenement's kitchen | `ochre`, `burnt`, `earth` |
| **Green and straw tile** `floor_greentile` | a tenement's wash-place | `glaze`, `ochre`, `earth` |
| **Carpet on boards** `floor_rug` | a tenement's rooms | `wine`, `ochre`, `soot` |
| **Iron plate** `floor_plates` | a tenement's halls | `soot`, `timber` |
| **Inlaid clay** `floor_encaustic` | the nave's aisle | `burnt`, `ochre`, `soot` |
| **The sign in bits of glass** `floor_mosaic` | the head of the aisle | `liver`, `buff`, `soot`, `brass`, `setts` |
| **Bone, set on end** `floor_knuckles` | along the ossuary's walls | `bone`, `earth` |
| **Dust** `floor_dust` | the wasteland | `dust` |
| **Pale ash over dust** `floor_ash` | the wasteland | `dust`, `buff` |
| **A dried pan** `floor_crazed` | the wasteland | `dust`, `earth` |
| **Salt** `floor_salt` | the wasteland | `salt`, `dust` |
| **Slag** `floor_slag` | round what burnt | `dust`, `soot`, `russet`, `liver` |
| **The old road** `floor_road` | the road outside | `dust`, `buff`, `earth` |
| **Buff slabs, a dark lozenge** `floor_buffslabs` | no sheet yet | `buff`, `soot` |
| **Buff and dark, cornerwise** `floor_slant` | no sheet yet | `liver`, `buff` |
| **Setts swung in fans** `floor_fans` | no sheet yet | `setts`, `earth`, `buff` |
| **Oak in baskets** `floor_parquet` | no sheet yet | `oak`, `soot` |

## Colours

Each place has colours of its own, so that no two read as one grey, and they are quiet, so that the machines, the seals, the lamps and the people stand out from them. So a ramp has two forms: a prop takes it as it is, and a wall or a ground takes the quiet one, in which each step is as light as it was and its colour is brought down to a ceiling. A strong colour loses nearly half, and a weak one almost nothing.

A ramp that joins later is made quiet by the same rule. In OKLCH, a step's chroma `c` becomes `c / (1 + (c / t)^3)^(1/3)`, where `t` is 0.032 for stone, clay and earth, 0.038 for oak and `russet`, 0.024 for greens, 0.015 for slate and blue wash, and 0.050 for brass. A green's hue also turns seven tenths of the way toward olive, away from corruption's teal: to 136° for `glaze`, 146° for `copper`, 154° for `verdigris` and 110° for `moss`.

These are the ramps beside `direction.md`'s own, darkest first. Soot, bone, amber and gaze are as they stand there, for both.

| Ramp | What it is | On a prop | On a wall or the ground |
| --- | --- | --- | --- |
| `buff` | limestone; pale ash | `#15110d` `#241d16` `#392f24` `#524536` `#6e5e49` `#8b795f` `#a89579` `#c3b394` | `#15110d` `#241d16` `#382f25` `#504539` `#6a5f50` `#867a69` `#a29685` `#beb4a0` |
| `liver` | the dark stone | `#130e0e` `#221918` `#352726` `#4b3936` `#644e49` `#7e6660` `#99817a` | `#130e0e` `#221918` `#342726` `#493a37` `#614f4b` `#7a6763` `#96827d` |
| `burnt` | brick, clay pavers | `#130b0a` `#221210` `#361c18` `#4e2b23` `#684034` `#835747` `#9d7160` | `#130b0a` `#211311` `#311f1c` `#44302c` `#5b4640` `#735e56` `#8e776f` |
| `ochre` | plaster, straw-coloured tile, old paper | `#171208` `#2a2112` `#43361f` `#5f4e2e` `#7d6942` `#9b865a` `#b7a376` `#cfbf97` | `#171209` `#292115` `#403728` `#594f3e` `#756b58` `#918874` `#aea490` `#c8c0ab` |
| `glaze` | bottle-green tile, enamel and paper | `#090f0b` `#121c15` `#1c2e22` `#2a4331` `#3d5b43` `#5a775a` `#889f80` `#bccab0` | `#0a0f0a` `#151b14` `#232c22` `#363f34` `#4c564a` `#677265` `#919b8d` `#bfc8b9` |
| `salt` | limewash, pale stone, salt | `#201d1a` `#37332d` `#524c44` `#6f685d` `#8d8577` `#aaa292` `#c5beae` `#ddd7c8` | `#201d1a` `#37332d` `#524c44` `#6f685e` `#8c8578` `#a9a294` `#c4beb0` `#ddd7c9` |
| `setts` | basalt, slate, blue stone | `#0e1114` `#181d22` `#252c33` `#353f48` `#48545e` `#5f6c76` `#7b8891` | `#0e1114` `#191d21` `#262c31` `#383f44` `#4c5359` `#636b71` `#7f878d` |
| `dust` | dust, mud walls, heaped ash | `#17110b` `#291e14` `#41301f` `#5b452d` `#775d3f` `#947853` `#b0946c` `#c8af89` | `#17110b` `#281e16` `#3e3125` `#554739` `#6e6050` `#897b6a` `#a49784` `#beb19e` |
| `oak` | oak, scrubbed | `#140d08` `#26190f` `#3c2817` `#553a22` `#6f4f30` `#8c6a45` `#a88660` | `#140d08` `#251910` `#39291d` `#4e3d2e` `#655342` `#806e5b` `#9c8a76` |
| `copper` | a roof gone green | `#101a17` `#1b2d27` `#2a4339` `#3f5e50` `#5a7a69` `#7d998a` `#a7bcae` | `#121a15` `#212c24` `#344037` `#4d5a50` `#68756b` `#88958a` `#adbaaf` |
| `russet` | iron gone brown all over, slag | `#110d0b` `#1f1713` `#32251e` `#48362b` `#604a3b` `#7a6150` `#957b68` | `#110d0b` `#1f1713` `#31251f` `#46372d` `#5d4b3f` `#766356` `#907d6f` |
| `wine` | carpet, old hangings | `#1b0d0d` `#321819` `#4a2222` `#64312c` `#7f473a` `#9b634e` | `#1a0e0e` `#2d1b1c` `#3e2a29` `#523c39` `#69534d` `#846d65` |
| `moss` | moss | `#11140b` `#1c2212` `#2b351b` `#3f4d27` `#586837` `#7a8850` | `#12130b` `#1f2115` `#303225` `#46493a` `#606353` `#808272` |
| `clay` | pots, red tin | `#2a1713` `#4c2c24` `#7a4a3b` `#a26b55` `#c2937c` | `#271815` `#44302b` `#68534c` `#8b756c` `#b09a8f` |
| `cloth` | blue wash, standing water, panes | `#1d2328` `#2f383f` `#46525b` `#62707a` `#84929c` `#a3afb7` | `#1e2327` `#31383d` `#4a5157` `#676f75` `#889197` `#a6aeb4` |
| `verdigris` | brass gone green; `direction.md`'s | `#16302b` `#2a5247` `#4a7d6b` `#7fae98` | `#212e27` `#3f4d45` `#66756c` `#96a69c` |
| `rust` | rust; `direction.md`'s | `#2a0f0c` `#52201a` `#80372a` `#a8563a` | `#241311` `#402c29` `#614a46` `#826b63` |
| `brass` | brass let into a floor or a wall; `direction.md`'s | `#1f1a0e` `#3d3116` `#665021` `#8f7230` `#b89848` `#d9c070` | `#1f1a0e` `#3b311c` `#5f5236` `#837556` `#a99b7a` `#ccc19f` |
| `timber` | oak lacquered or tarred near black | `#0d0a09` `#1a1311` `#291d18` `#3b2a22` `#50392d` `#6b4e3c` | the same |
| `earth` | mud, graves, joints | `#14110e` `#211c17` `#302922` `#40372e` `#52473b` | the same |
| `leather` | leather and hide; the people's, in `direction.md` | `#120c08` `#23170f` `#382618` `#523824` `#6e4d33` `#8d6748` | the same |
| `linen` | undyed cloth, shrouds; the people's, in `direction.md` | `#1f1b17` `#3a342d` `#5b5347` `#7d7363` `#a09480` `#c4b8a0` | the same |
| `page` | a page, printed or not | `#2e2617` `#4a3f2a` `#6d6045` `#94866a` `#b9ac8d` `#d8ccae` `#ede4cb` | the same |
| `wax` | a red seal; the people's, in `direction.md` | `#220506` `#4d0c0e` `#80181a` `#b03328` | the same |
| `green` | green glass: the screens' Print without its third step | `#0a110b` `#122015` `#2a4a34` `#3f6e4a` `#5c9463` `#86bb82` `#b4dda6` `#dcf6cf` | the same |
| `tallow` | tallow: the screens' Tallow from its second step | `#2f2518` `#4d3f2b` `#77664a` `#a8946e` `#d3c094` `#f0e2bd` | the same |

Ash takes the ground's form wherever it lies, against a prop too, so that a drift is one colour with the ground it lies on.

## What it holds

In MiB with its maps, at the 16 bytes a texel the game packs today:

| Place | Tiles | MiB | Its props | MiB | Their lights | MiB |
| --- | --- | --- | --- | --- | --- | --- |
| The streets and the square | 499 | 203 | 66 | 57 | 30 | 5 |
| A tenement's inside | 200 | 76 | 65 | 41 | 19 | 3 |
| The chapel, its bell tower and the ossuary | 235 | 93 | 77 | 74 | 37 | 10 |
| The wasteland | 246 | 83 | 52 | 56 | 1 | 0 |
| **All of it** | **1,180** | **456** | **260** | **228** | **87** | **18** |

Two more serve every place, counted apart:

| For all of them | Pictures | MiB |
| --- | --- | --- |
| [Litter](props.md#litter) | 80 | 6.7 |
| [Variants](props.md#variants) of nine props | 13 | 4.6 |

That is 714 MiB in all, of the 1,024 the art could take when this was first counted. The limit is 2,048 since 2026-12-30 (Q18 of the roadmap), so each number left below is 1,024 more. The props, their lights, the litter and the variants are counted from the pictures accepted on 2026-12-30. What a broken thing leaves is litter, so it is in the sum. The light in the windows is not: Step 14e draws the first of it.

What this replaces is small, under 4 MiB. The rest of today's art stays: the Sexton 151 MiB, the screens 100, the chapel's engine 8. So for the people, the demons, the fight's effects, Step 18's machines and the icons there is left:

| Packed | Left, MiB |
| --- | --- |
| As the game packs today | 52 |
| Each frame by what is drawn in it, as Step 12d will, which takes the Sexton to 35 | 176 |
| And without the plain copy of the albedo, which Step 12d may drop | 388 |

Step 12c weighs the people against that. The largest single lines here are the streets' grounds, the chapel's front, and the streets' walls.

## What it changes in `direction.md`

`direction.md` still says what the game's first art needed, and it changes only together with art. So whichever step first draws from one of these changes the line there, and `house.py` with it: Step 14e for most.

- **Palette.** The ramps above join, each with its quiet form. Stone, slate, ash, leather and undyed wool leave soot for them. "Ground keeps to its first five steps and a wall to its second to sixth" holds for soot alone. What follows it stands for every ramp: a figure stands apart from what it stands on, lighter or redder.
- **Verdigris.** At most a tenth of a brass piece in town, and up to a quarter outside.
- **Rust.** Red on machines alone, and brown on stone, boards, figures and whatever holds a body.
- **The screens' palette.** Two of its ramps are in the world too: Print, as the glass the engine writes on, and Tallow.
- **Light.** Green glass glows as well, in its upper six steps. What can go out shows it by the light laid over it.
- **Materials.** Three texels a px also go to [the marks of the faith and the works](props.md#1-what-is-it-made-of), and each material wears as `props.md` says.
- **The Assize's sign.** A bell over a level beam, drawn by one function in `house.py`, as the parish's is.
- **Never.** A seal is lead or red wax, with the parish's sign pressed in it, on a page or over a join. It still trails no script. The Sexton's own six stay lead.
