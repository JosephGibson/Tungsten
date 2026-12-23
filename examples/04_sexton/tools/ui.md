# Screens

The look of this game's screens, as `direction.md` is the look of its world: what each screen is for and what it is made of, how each part looks in each state, how it moves, and what a screen never does. Step 8c of the game's roadmap builds the parts, Step 8d draws their art, every later step builds its own screens from them, and Step 18 reviews each screen against this file. Change a line here only together with the screens that follow from it.

The owner accepted the look on 2026-12-23, on the third round of a mockup that stays on the machine it was made on, in `examples/04_sexton/target/tungsten/mockup/ui/round3/`: `index.html` to click through, and `parts.png`, the parts in their states. They saw the HUD, the body and the notebook, in a 1280 × 720 window at a UI scale of 100 %. What they have not seen is [the last section](#not-seen-yet), each with a default.

Sizes in **px** are that window's pixels, where a texel of the art is a screen pixel. Sizes in **u** are UI units, 1.75 px each there; a screen file's numbers are units.

## What a thing lies on

The pages are a cabinet of black iron, lit by tallow and by green glass. What a thing lies on says what it is:

- **Paper** can be picked: a part of him, an entry, a page's name. An entry he has read lies on dark paper, so what is new is what is lit.
- **Green glass** is what his lenses read, and whatever is chosen: a slip that is picked turns from paper to glass. In the world his lenses stay cyan.
- **Brass** is where a hand goes: a key to press, the corners round what the keys stand on, the chosen group.
- **Amber** is failing, or in dispute. **Red** is worse than that, or refused, or the law's.
- **Iron** says nothing, and is dark so that everything else is read first.

## The list

Every screen and element the game's systems need, with the step that builds it. The bold names are [the parts](#the-parts).

In the world, over the running game:

| Step | Element | What it tells | What he does with it | Made of |
| --- | --- | --- | --- | --- |
| 8c | Health | how hurt he is | | **health**, and its heart among the **signs** |
| 8c | The four fuels | by the skill each one feeds: how much is left, what the next use leaves, how many uses, why one was refused | presses its key | four **skills** |
| 8c | Needs | food, rest or spirit, once it is low or about to turn, and when | | a **mark** each |
| 8c | The hour | the day, day or night, the time | | **the hour** |
| 8c | What a thing offers | the key, the deed and its price, or why not | uses it | a **prompt** |
| 8c | A new entry | what the notebook has just learned, and how | opens it there | **news** beside the notebook's **sign** |
| 8c | His pages | which are his, and which holds something unread | opens one | a **sign** each |
| 9 | Wounds, heat and power | which part, what is wrong with it, by when | | a **mark** each |
| 10 | Skill slots | what stands in each of the four, what is cooling, what is locked | presses its key | four **skills** |
| 10 | A foe's health | how much is left of the one he struck last | | **foe's health** |
| 12 | The law's eye | whether he stands in the dark or the light, who sees him, whether an offence was seen, whether he is sought | | a **mark**, and an **eye** over whoever sees him |
| 19 | A bark | what someone near him says | | a **bark** |

Pages, over a world that stands still, and talk, over the world's foot:

| Step | Screen | What it tells | What he does there | Laid out as, and made of |
| --- | --- | --- | --- | --- |
| 8c, 17 | Notebook | what he knows, how he knows it and what brought it about, by day, person or place; the other account where two disagree | follows a cause to its entry | the notebook's **page**: **groups** and their **track** over a list of **entries**; on the **glass** the **causes** over a **title**, and the **other account** |
| 9 | Body | his six parts, what each wears and in what state; how much of him is machine, what people make of it, when his supply runs out | picks a part | the body's **page**: six **slips**, a **cord** from each to the part it names, **him**, the **caption**, the **candles** |
| 9 | A graft's card | whose it was and where it came from; its use left and when it seizes; its heat; what it gives and takes, each with the trait behind it; the supply it burns | mends it, or opens the bench to swap it or take it off | on the body's **glass**: **print**, **title**, two **gauges**, **bands**, **lines**, two **deeds**. A part still flesh has no gauges and one deed |
| 9 | Rendering | the dead he has, by name, post and traits, and what each would give | renders one, for hours | the notebook's **page**: an **entry** a body; **print**, **title**, **band**, **lines**, **deed** |
| 9 | Surgery | the grafts on the bench against what he wears, the days one takes, what he cannot do until it heals | begins, or takes off what he wears | the body's **page**: the bench's grafts as **slips**, the **cord** of the part they are for; the card, each **line** with what it changes; **deed** |
| 10 | Skills | the 12 skills and 4 forbidden powers by the fuel each burns, what each costs and does | sets his four | the notebook's **page**: **groups** by fuel, an **entry** a skill; **print**, **title**, **lines**, and his four **skills** at the glass's foot |
| 12 | Law | the eight edicts, which are in force and why; his heresy, his favour | buys a licence | the notebook's **page**: an **entry** an edict; its **causes**, **title**, **lines**, **deed** |
| 12 | Confession | what he has done that the Prior could hear, and the penance for each | confesses it or holds it back | the notebook's **page** without its rail: an **entry** a sin; **title**, **lines**, two **deeds** |
| 14d | Chest | what is in it and whose it is | takes, or puts back | the notebook's **page** without its rail: **groups** for the chest and for him, an **entry** a thing; **print**, **title**, **lines**, **deed** |
| 15 | Talk | who speaks, what they think of him and what they say; what each answer needs or costs | answers | a **glass** along the world's foot: the speaker's **print**, **title**, their words, a **deed** an answer |
| 15 | Requests | who asks at dawn, for what, by when, and what follows either way | accepts or refuses | the notebook's **page** without its rail: an **entry** a request; **title**, **lines**, two **deeds** |
| 17 | Map | the sites and roads he knows of, who told him, how old the word is, what the way costs | travels | the notebook's **page**: an **entry** a site; on the **glass** the sites as **causes**, each with the day of the word, joined by the tracery as roads; **title**, **lines**, **deed** |
| 19 | Storylets | who speaks and what they say; what each choice needs or costs | chooses | as Talk: **glass**, **print**, **title**, **deeds** |
| 20 | Chronicle | the run by day, and how it ended | begins another | the notebook's **page** without its rail: **groups** by day, **entries**; **causes**, **title**, **deed** |
| 8c | Title, pause, settings, saves, game over | what the template's shell tells | what the shell lets him do | the template's own layout and controls, in these colours and faces: its panels as **glass**, its buttons as **deeds**, its sliders as **gauges**, its tabs as the **rail**'s names |
| 24 | Hire and trade, not drawn | who or what is to be had, its price, what it costs the town | hires, buys, sells | the notebook's **page**: an **entry** each; **title**, **lines**, **deed** |
| 25 | Faith tree, not drawn | the blessings, which are his, what each needs | takes one | the **causes**' tracery over the whole **glass**, a pane a blessing |
| 25 | Indulgences, not drawn | what may be forgiven, and its price | pays | as Talk: **glass**, **print**, **title**, **deeds** |

## The parts

Every control takes these states the same way, and a part's row says only what is its own:

- **At rest.**
- **Under the pointer:** a step lighter.
- **Pressed:** a step darker, and back in its place.
- **Where the keys stand:** brass corners, 6 px outside it, drawn only while the keys or a pad drive.
- **Cannot:** dim, with the reason in red where the price was.

### In the world

Every word and sign here has a dark outline one pixel wide and no ground of its own, but for the hour, the marks and the skills.

| Part | What it is | Its states |
| --- | --- | --- |
| **Skill** | A pointed window, 62 × 74 px, with a sign in it and its key under it. The light in it stands as high as the fuel, a hairline shows where the next use leaves it, and a tab counts the uses left. Corruption's light is paler and rises instead of falling, with a notch for each stage and no count | **Ready:** the light and the count say how low. **Under the pointer:** its frame brass. **Used:** the brass frame flashes while the light falls. **Not enough:** its sign dim, its count red, no hairline. **Refused:** its frame red, and it shakes. For corruption, *clean*, *whispers*, *marks*, *turned* and *lost*: its light under the first notch, over the first, the second, the third, and at the top |
| **Health** | A brass ring of 26 × 18 px for each point of health, five today, with a bead of light in it, in a row over the skills. The heart among the signs says it too, lit from below as far as he is whole | **Whole:** every bead green. **Hurt:** a ring stands empty for each point lost. **Near death**, at two or fewer: the beads left are red and blink, and the heart's light is red |
| **Foe's health** | A bar of 9 × 4 px for each point, over the foe he struck last | **Struck:** shown. **Hurt:** a bar goes dark for each point lost. **Dead**, or another struck: gone |
| **Mark** | A tile of 46 × 46 px with one sign, for one thing to mind. They stand in a column: the law first, then his body, his needs, his corruption. A mark's words stand beside it when it comes or worsens, and under the pointer | **Noted**, dim green: he stands in the light. **Mind it**, bright green: someone sees him, a need or his supply runs low, *whispers*. **Failing**, amber: a part is worn out or too hot, *marks*. **At once**, red: he bleeds, an offence was seen, he is sought, *turned*. **None:** nothing is wrong |
| **The hour** | A tile 42 px high at the top right: the day, "day" or "night", and the time | **Day** and **night**, by the word alone |
| **Sign** | One for each page, 42 × 42 px, down the left edge: a heart for Body, a hand for Skills, a book, a map, a pair of scales for Law | **At rest:** at 72 %, but for the heart, which is his health and never dims. **Something unread:** bright. **Under the pointer:** bright, with its name and its key beside it. **Not yet his:** at 42 %, and nothing opens |
| **News** | A line beside the notebook's sign: its key, what was learned, how | **Shown**, for five seconds. **Gone:** the sign stays bright until the entry is read |
| **Prompt** | A line on the thing it is about: the key, the deed underlined, the price | **Can.** **Cannot:** the key and the deed dim, no underline, the reason in red |
| **Eye** | A sign over whoever sees him | **Sees him:** bright. **Saw an offence:** red. **Gone:** once they lose him, and once he is sought, when the mark alone says it |
| **Bark** | Words over whoever speaks, set as a prompt's without its key | **Said:** shown. **Gone** |

### The pages

| Part | What it is | Its states |
| --- | --- | --- |
| **Page** | The whole window: black iron, a fringe of small arches tipped in brass along its top edge, the **rail** under it with the hour at its right, the **foot** along the bottom, a brass line under the one and over the other, and an iron shaft banded in brass between its columns. It has one of two layouts. **The body's** has six slips at the left, him on a plinth before a rose window in the middle, the glass at the right. **The notebook's** has groups over a list at the left, the parish's sign in the iron where the list ends, and a wider glass at the right | **Opening:** its paper slides in and its glass lights. **Open.** It closes at once |
| **Rail** | A strip of paper, 660 × 38 px, with each page's sign and name, and at its ends the keys that turn it | A name **at rest**, in ink. **Under the pointer**, in red ink. **The page he is on**, glass. **Not yet his**, faded, and nothing opens |
| **Group** | A name on the iron over the list. At the line's right stands how the list is sorted, with the key that changes it | **At rest.** **Under the pointer:** bone. **Chosen**, and where the keys stand: brass, underlined, no corners. **More that way:** a brass chevron at that end of the line |
| **Track** | A line 3 px wide beside a list, with a brass thumb | **Shown**, the thumb as long as the share of the list in view. **Gone**, when the list fits |
| **Foot** | A line at the lower right: what accept, the second deed and back do here, each after its key | **Keys** and **pad:** it names the keys of the device he used last |

### On paper

| Part | What it is | Its states |
| --- | --- | --- |
| **Slip** | 346 × 74 px, torn at the left, clipped and eyeleted at the right: the part and its state, the name of what it wears, whose it was | **Under the pointer:** 4 px to the right and 13 % lighter. **Pressed:** back, and 14 % darker. **Chosen:** glass. **Hurt** or **failing:** its state in bold red ink, amber once it is glass |
| **Entry** | 572 × 58 px, eyeleted at the left, torn at the right: the hour, what happened, how he knows it | **New:** lit paper. **Read:** dark paper with its words in bone. **Two accounts:** it says so at the right, in red ink, or in amber on dark paper and on glass. **Under the pointer:** 3 px to the right and 13 % lighter, a read one 35 %. **Pressed** and **chosen** as a slip |
| **Cord** | A slack cord from a slip to a brass pin on the part it names. No two cross | **At rest:** drab. **Hurt** or **failing:** dull red. **Chosen:** brass, its pin lit |

### On the glass

| Part | What it is | Its states |
| --- | --- | --- |
| **Glass** | The pane the chosen thing is read on, 460 × 578 px on the body's page, 612 × 578 px on the notebook's, in a brass frame with a fringe of the same arches at its head | **Lit.** What it holds changes, and it does not |
| **Print** | The thing itself in the glass's greens, 420 × 160 px between four corners, over a scale | **Sound:** green. **Worn** or **cut:** the place in amber. **Coming:** a line of light crosses it once |
| **Title** | The thing's name, and under it whose or when, where and how | **On one line**, or **on two** when it must |
| **Gauge** | A row: a name, a bar of ticks, a word on it, a number | **Well:** green. **Failing:** the bar, the word and the number amber |
| **Band** | A heading across the glass between two brass diamonds, such as "It gives" | One: **shown** |
| **Line** | A row: what, why, and how much | **Well.** **Wrong:** why and how much in amber |
| **Deed** | A button across the glass: the deed, and its price at the right | The five every control has: **at rest**, **under the pointer**, **pressed**, **where the keys stand**, **cannot** |
| **Causes** | A window's tracery that stands on what happened and rises to what brought it about, so time runs down the glass. A cause is a pane of two or three words, which every entry keeps beside its own, with its day on a brass tab; a line of light runs from it to what it caused, and a brass joint marks where they meet | A cause **he has an entry for:** a pane that opens it, with a control's states. **Told already** elsewhere in the window: a dim pane, which opens too. **Only heard:** words in italics, no pane. **More behind it:** a brass chevron over the pane |
| **Other account** | An amber frame at the glass's head: who says otherwise, and what they say | **At rest.** **Under the pointer:** its frame brighter. **Where the keys stand:** the corners, on green. **Pressed:** it opens that entry |

### Him

| Part | What it is | Its states |
| --- | --- | --- |
| **Him** | The Sexton in his own colours, 200 × 416 px, from the `sexton` family's own model, wearing what he wears, lit green from the plinth and amber from the candles | **Breathing**, in four frames |
| **Caption** | Three centred lines under his plinth, their numbers bright | One: **shown** |
| **Candles** | Tallow at the plinth's foot, and the light it throws on the iron | **Burning**, in six frames |

### The signs

One thing has one sign everywhere, cut in relief: three tones of its colour, lit from the top left. A sign is 42 px in a skill, 38 px for a page, 28 px on a mark, on the rail and over a person. The screens need one for each skill, each page and each mark: the eye, sought, bleeding, each of his six parts, supply, heat, food, rest, spirit, corruption. The mockup gives corruption the wrack's sign; in the game each has its own.

## Faces and sizes

| Face | Where | Size, and its line |
| --- | --- | --- |
| Jacquard 24 | a title | 43 px on 40 px |
| Jacquard 12 | the time | 42 px |
| Grenze Gotisch 500 | names | 20u a slip's; 17u a page's on the rail and a deed's; 16u a group's and a sign's; 14u a band's |
| Grenze 500 | words | 15u on 17u; 16.5u a prompt; 16u news; 14.5u on 14.2u a cause; 14u a slip's small line and the day beside a page's time; 13.5u the caption and the day in the world |
| Grenze 600 | what happened, a prompt's deed, numbers, keys | 16u what an entry says; 15u its hour and every number; 13.5u a skill's count; 11.5u a skill's key; 11u a cause's day |
| Grenze 400 italic | how he knows it, whose it was, why | 14u an entry's; 14.5u a slip's; 15u on the glass |

- Both Jacquards are pixel faces, even only at whole steps: 43 px and its multiples for Jacquard 24, 21 px and its multiples for Jacquard 12.
- Grenze's figures are old-style and not all one width, so a column of numbers stands on its right edge.
- All four are under the SIL Open Font License 1.1, whose text goes into the game beside each. The engine loads TTF and OTF and draws a face at the weight its file declares, while the mockup's Grenze is WOFF2 and its Grenze Gotisch one variable font. The static files are in the authors' repositories, `Omnibus-Type/Grenze` and `Omnibus-Type/Grenze-Gotisch` on GitHub, under `fonts/ttf/`: Medium, SemiBold and Italic of the first, Medium of the second.

## Colours

From the direction's ramps the screens take brass, amber's fourth step and bone's sixth. The glass's green, the paper and the black iron are their own, and none of them is a colour of the world.

Words:

| On | Colours |
| --- | --- |
| Paper | every word `#120c06`; an hour, and what is hurt or failing, in red ink, `#4d0d07`; a page not yet his `#4f432c` |
| Dark paper | what happened `#cdbd9d`, how he knows it `#9a8a6e`, its hour `#b29a5a`, two accounts `#d9963a` |
| Paper turned to glass | what it says `#dcf2d2`, its small words `#9ccb95`, what is wrong `#ffb84a` |
| The glass | a title, a number, a deed `#dcf2d2`; words `#9ccb95`; why, whose and a price `#639b69`; what he cannot do `#4d7a55`, and why not `#ff9a78`; what is wrong `#ffb84a` |
| The iron | a group's name and the sort `#8b7d64`, under the pointer `#efe6cf`; a key, and the chosen group, `#d9c070`; the foot's words and the caption's `#a39782`; the day `#938769` |
| The world | what matters `#dcf2d2`, other words `#9ccb95`, a key `#d9c070`, why not `#ff9a78`, all outlined in `#050705`; a skill he has not enough for `#4d7a55`, a prompt he cannot use `#5d8a65`; the eye that saw an offence `#ff7a50` |

A word keeps a contrast of 4.5 to 1 with what lies under it, read over the paper's own texels. Red ink and what he cannot do may fall to 3.7, since each is said a second way: in bold, or by its reason.

Grounds and lines:

| What | Colours |
| --- | --- |
| A deed | `#101f16` in a line of `#386043`; under the pointer `#1d3b29` in `#9ccb95`; pressed `#0a130d`; cannot `#0b130e` in `#22382a` |
| A cause | `#1b3726` down to `#13271b` in `#5c9463`; under the pointer `#28513a` in `#dcf2d2`; pressed `#0a130d`; told already `#0c1610` in `#386043`; its day in `#1a1206` on brass, `#b89848` |
| The other account | `#140b04` in `#a8641a`, under the pointer in `#ffb84a` |
| Where the keys stand | under a deed, a cause and the other account, `#1d3b29` |
| The tracery | a line of light `#5f9a67`, 3.4 px, with a glint of `#b9e0b0`, on an edge of `#030503`; to a cause he only heard `#35573f`, 2.2 px; its joints and its sill brass |
| A band, a gauge | `#14271b` between two lines of `#22382a`; `#050805` in `#386043`, its ticks `#639b69`, failing `#ffb84a` in `#6e4210` |
| A skill | its hairline and its notches `#9ccb95`; its frame `#3c5a44`, brass under the pointer, `#e0623c` refused; its tab `#070c08` |
| His heart | `#dcf2d2` as far as he is whole, `#ff8a66` near death, over `#2a4634` |
| A foe's bar | `#9ccb95`, lost `#16241a` |
| A cord | `#5d4f39`, hurt or failing `#7a2c1c`, chosen `#d9c070`, on an edge of `#040404` |
| A sign | its own colour, its lit edge a little over half way to `#fbfff4`, its shaded edge as far to `#04100a`, with a rim of `#050705` in the world; on the rail's paper `#1f160b`, `#5b4c33` and `#0a0603` |

The four grades of a mark, whose words' ground lets a twentieth of the world through. The hour's tile is the first:

| Grade | Its tile | Its frame, its corners | Its sign | Its words, on, in |
| --- | --- | --- | --- | --- |
| Noted | `#070b08` `#0a120d` `#0f1b14` `#14261b` | `#2c4a36`, `#5c9463` | `#639b69` | `#dcf2d2` on `#080d09` in `#386043` |
| Mind it | `#0a130d` `#102018` `#183024` `#214231` | `#4a7556`, `#cdeebf` | `#dcf2d2` | the same |
| Failing | `#180d04` `#2a1606` `#42230a` `#5e3210` | `#a8641a`, `#ffd27a` | `#ffb84a` | `#ffb84a` on `#140b04` in `#6e4210` |
| At once | `#1c0808` `#330e0c` `#501712` `#6c2218` | `#b0452a`, `#ffc9b0` | `#ffd0bc` | `#ffd0bc` on `#2a0c0a` in `#8a3420` |

The ramps the mockup's art is drawn in, darkest first. Step 8d adds those it keeps to the direction and to `house.py`, and may join two whose steps lie close:

| Ramp | Steps |
| --- | --- |
| Black iron | `#050607` `#07090a` `#0a0c0e` `#0d1012` `#12161a` `#191e23` `#232a31` |
| The same by tallow | `#070504` `#0c0805` `#130d07` `#1e1409` `#2e1e0d` `#432b12` `#5c3a16` |
| The same by the glass | `#050705` `#070b08` `#0a110c` `#0e1811` `#142219` `#1d3123` `#28432f` |
| The glass | `#060a07` `#080e0a` `#0b130d` `#0e1912` `#122118` `#182c1f` `#213b29` |
| The recess behind him | `#040604` `#060906` `#08100b` `#0b1610` `#101f16` `#172c1f` `#203c2a` `#2c5139` |
| Its rose window | `#0a130d` `#0e1a12` `#12231a` `#182e21` `#203d2c` `#2b5039` `#386648` |
| Paper | `#3c3324` `#574c38` `#6b5f48` `#7a6d54` `#887a5f` `#94866a` `#a09275` |
| Dark paper | `#090704` `#130f0a` `#1a150e` `#211b12` `#282117` `#30281c` `#393023` |
| Paper turned to glass | `#0c1710` `#12241a` `#193324` `#21442f` `#2b573c` `#376c4a` `#4a8560`, its edge `#5c9463`, its corners `#dcf6cf` |
| A print | `#0a110b` `#122015` `#1b2f20` `#2a4a34` `#3f6e4a` `#5c9463` `#86bb82` `#b4dda6` `#dcf6cf` |
| A print's worn place | `#1a0d04` `#2c1505` `#4a2208` `#7a3a0a` `#a8560e` `#d07a16` `#f0a030` `#ffc460` `#ffe2a0` |
| A skill's window | `#070c08` `#0a120c` `#0e1a12` `#13241a` `#1a3022` |
| A fuel's light | `#173022` `#1f4230` `#2a563c` `#38704c` `#4c8a5e` |
| Corruption's light | `#5c9463` `#7db47a` `#a4d49a` `#cdeebf` |
| A bead; near death | `#2b573c` `#6fae6c` `#d4f2c6`; `#6b1c10` `#d8522c` `#ffc4a4` |
| Tallow | `#1a130c` `#2f2518` `#4d3f2b` `#77664a` `#a8946e` `#d3c094` `#f0e2bd` |
| Its flame | `#7a2f08` `#b85a10` `#ee9222` `#ffc458` `#fff0c0`, and `#c86a1c` in the air round it |

## Spacing

- **The world.** Everything stands 12 px off the window's edges. The signs are 7 px apart. The marks start 10 px under the hour, 7 px apart. The skills stand 8 px apart in the middle of the foot, 30 px off the edge with their keys under them, and the beads 5 px over them.
- **A page.** The rail is 20 px from the top, in the middle, and the hour on its line 18 px from the right. The foot's line is 34 px high.
- **The body's page.** The first slip at (18, 82) and each 99 px under the last; the recess he stands in from 392 to 762, his frame at (459, 134), the caption's lines centred at 577; the glass at (792, 86).
- **The notebook's page.** The groups' line at (22, 72), 36 px high; the list at (10, 110), 586 × 572 px, its entries 8 px apart and 10 px down from its top; the track at 601; the glass at (640, 86).
- **The glass.** 20 px at each side, 26 px over what the body's holds and 34 px over the notebook's; the deeds 18 px off its foot and 7 px apart; a title that stands under its causes 16 px off it.
- **A card's rows** share one grid, so names, bars and numbers line up down the glass: 45u for the name, 84 px for the bar, what is left for why, 41u for the number, 8 px between them. A row is 16u high, a band 14.5u, a deed 20u.
- **The causes.** Panes at least 16 px apart, 30 px wider than their words and never under 104; rows 28 to 74 px apart, as the glass has room. The farthest causes wait behind a chevron when the rows would not fit.

## How it moves

| When | What moves | For |
| --- | --- | --- |
| A page opens | Its paper slides in from 14 px to the left, each slip 22 ms after the last; the cords and the caption fade in; the print fades in and a line of light crosses it; the causes light from the sill upward, 75 ms a row | 0.2 s; 0.3 s; 0.62 s; about 0.5 s |
| Something is picked | It turns from paper to glass; what the glass holds fades in, its print and its causes as above; no paper slides | 0.14 s; 0.22 s |
| The pointer comes to paper | It shifts to the right, as the states say | 0.1 s |
| A skill is used | Its light falls; its frame flashes | 0.16 s; 0.34 s |
| A use is refused | The window shakes by 3 px; its frame stays red | 0.22 s; 0.9 s |
| He is struck | The beads shake by 3 px | 0.2 s |
| He is near death | The beads that are left blink | 0.9 s each |
| A mark comes or worsens | Its words slide 6 px out of it, stay, and go | 0.2 s; 3.6 s |
| The notebook learns something | The news slides 8 px out of its sign, stays, and goes | 0.2 s; 5.2 s |
| A foe is struck; it dies | Its health fades in; it fades out | 0.3 s; 0.4 s |
| The skills' row comes or goes | It rises 10 px as it fades in, and sinks as it fades out | 0.25 s |
| Always | He breathes in four frames; a flame burns in six; its light flickers between 70 and 100 % | 1.12 s; 0.78 s; 1.9 s |

Each move repeats what a colour, a shape or a word already says, so a screen reads the same with every one of them off.

## How he works them

- **A page opens** with the keys on what is chosen, not on the rail.
- **The mouse:** a click picks, and the wheel or a drag of its thumb moves a list. The corners are never drawn while it drives.
- **The keys and the pad:** each press moves to what is nearest that way. To stand on a slip, an entry or a group is to pick it; a deed, a cause and the other account wait for accept.
- **Into the glass and out:** right goes from the list to the glass, to its first deed or its nearest cause. Up and down then stay in the glass, and left comes back to what is chosen. Accept on what is already chosen goes into the glass too.
- **Back** goes one step at a time: from a followed cause to the entry it was followed from, from the glass to the list, and then it closes the page.
- **Every deed is in reach of both**, and each prompt names the key of the device he used last.
- **The keys** are the mockup's until Step 8c settles the pages' and Step 10 the fight's: Enter and Esc, or A and B, accept and go back; Q and E, or LB and RB, turn the page; B or View opens Body, N or Y the notebook; T or Y sorts; X is the second deed; in a fight Q, the right button, R and F, or RB, RT, LB and LT.

## What a screen never does

1. It never shows what he has not seen, felt or been told: no name he does not know, no site he has not heard of, no thought of another's but what they show him.
2. It never says that something is wrong without saying what, and by when where he can know it.
3. It never refuses without the reason, in the place of the price.
4. In the world it never shows what is well. At rest there are the signs, the hour and the marks, and the foot is empty.
5. It never covers the fight: the HUD at its worst takes under 5 % of the window, all of it at the edges.
6. A number on a skill is never anything but the uses left. His corruption is never a number: it has its stages.
7. It never says a thing by colour alone, or by motion alone.
8. It never gives one thing two signs, or one sign two things.
9. It never cuts a word or lays one over another: a list scrolls, a title takes a second line.
10. It never sets a second ink on paper but its red, and never its lightest face, Grenze 400, under 14u.
11. It never uses cyan or the lamps' blue, which are his lenses' and the prayer-lamps', nor violet, magenta or saturated teal, which are discord's; nor oxblood or gunmetal, but on him.
12. It never rounds a corner, blurs what is behind it or casts a soft shadow.
13. Nothing on it moves without a cause but him and the flames.
14. It never needs the mouse for what the pad cannot do, or the pad for what the keys cannot.
15. The direction's own "Never" line holds here as it does in the world, its list of marks with it.

## Not seen yet

What the mockup did not show, each with the default its step starts from. A step shows the owner its screen as it lands, and a default they turn down is changed here.

| What | Default | Step |
| --- | --- | --- |
| The UI scale the game opens at, 75 % today | 100 %, as accepted | 8c |
| Other windows | A page keeps its look: its art and its words grow together by the largest whole multiple of 1280 × 720 that the window holds, so every texel stays whole, and in a smaller window they shrink to fit. It stands in the middle, in 1920 × 1080 the middle two thirds, and its iron, its rail's line and its foot's run on to the edges. The HUD grows with it and keeps to the window's edges | 8c |
| The player's UI and text scales, which the game's tests hold at up to 200 % | They move the words and leave the art. Under 100 % the words are smaller in the same frames, as the mockup's UI 75 % shows; over it a slip, an entry and a deed grow by their lines, lists and the glass scroll, and a name in a gothic face shrinks to its line | 8c |
| When the skills' row comes and goes | It comes with a foe in his sight, a blow, a skill's key or the pointer over its place, and goes four seconds after the last of them | 8c |
| The pointer over the HUD, which today lets every click through to the ground | Only a page's sign takes a click. The marks and the skills answer the pointer and let the click through | 8c |
| The signs. Most of the mockup's are stand-ins by Lorc and Delapouite from game-icons.net, under CC BY 3.0, and none ships | The game's own, traced from its own models where it has one, as the mockup's fist and shin are | 8d |
| A card longer than its glass, which is full at two gauges, two bands and three lines | The print gives way first, to 104 px, for two lines more; then the lines scroll between the title and the deeds | 9 |
| A skill's slot that is empty, cooling or locked | Empty: a dark window with no sign. Cooling: its sign dim, lit again from the foot up. Locked: its frame amber, and a mark says which part and why | 10 |
| Talk, the map and a bark | As the list lays them out | 15, 17, 19 |
| Every other screen of the list but the body and the notebook | As the list lays them out, from these parts | its own |

What a screen file cannot hold today, and Rust draws on the UI tree: a list that scrolls, until Step 8c gives a screen file its `scroll` node; the tracery and the cords, which are meshes; a window's light, cut off at its fuel's height; the corners where the keys stand, and where a press goes next when it is not to the nearest; every move; and what hangs over a thing or a person in the world.
