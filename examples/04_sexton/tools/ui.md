# Screens

The look of this game's screens, as `direction.md` is the look of its world: what each screen is for and what it is made of, how each part looks in each state, how it moves, and what a screen never does. Everything on the screen is in this look, the template's menus, questions and notices as much as the game's own pages; only the engine's boot splash (`D-265`) and the developer's views keep theirs. Step 8c of the game's roadmap built the parts and Step 8d drew them, every later step builds its own screens from them, and Step 18 reviews each screen against this file. Change a line here only together with the screens that follow from it.

The owner accepted the look on 2026-12-23, over a mockup that stays on the machine it was made on, in `examples/04_sexton/target/tungsten/mockup/ui/`: the HUD, the body and the notebook on its third round, the title, the settings and the key bindings on its fourth, and with the fourth the rule that everything on the screen is in the look. `round5/index.html` holds all of it to click through; `round3/parts.png` and `round5/parts.png` show the parts in their states. They saw it in a 1280 × 720 window at a UI scale of 100 %, which the game opens at. The fifth round drew the rest by that rule: pause, game over, the saves, a question, a notice, a tooltip and the pointer. The game has them so, and the owner accepted them there with Step 8d's art, on 2026-12-24. What is still to come is [the last section](#not-seen-yet), each with a default.

Sizes in **px** are that window's pixels, where a texel of the art is a screen pixel; a screen file's numbers and the theme's are these, since `ui.page` lays every page out as 1280 × 720 units and gives a unit whole pixels in a larger window. Sizes in **u** are 1.75 px each, the unit the mockup was drawn in: 22u is written 38.5.

## What a thing lies on

The pages are a cabinet of black iron, lit by tallow and by green glass. What a thing lies on says what it is:

- **Paper** can be picked: a part of him, an entry, a page's name, a line of the title. An entry he has read lies on dark paper, so what is new is what is lit.
- **Green glass** is what his lenses read, and whatever is chosen: a slip that is picked turns from paper to glass. In the world his lenses stay cyan.
- **Brass** is where a hand goes: a key to press, the corners round what the keys stand on, the chosen group, what a slider or a switch is set to, the pointer.
- **Amber** is failing, or in dispute. **Red** is worse than that, or refused, or the law's, or his death's.
- **Iron** says nothing, and is dark so that everything else is read first.

## The list

Every screen and element the game's systems need, with the step that builds it: those of Steps 8c to 12 are in the game. The bold names are [the parts](#the-parts).

In the world, over the running game:

| Step | Element | What it tells | What he does with it | Made of |
| --- | --- | --- | --- | --- |
| 8c | Health | how hurt he is, and what harmed him last | | **health** under its **reason**, and its heart among the **signs** |
| 8c | The four fuels | by the skill each one feeds: how much is left, what the next use leaves, how many uses, why one was refused | presses its key | four **skills**, and a **reason** |
| 8c | Needs | food, rest or spirit, once it is low or about to turn, and when | | a **mark** each |
| 8c | Corruption, which Step 9's page tells too | its stage, from the first on | | a **mark**, its words the stage's name |
| 8c | The hour | the day, day or night, the time | | **the hour** |
| 8c | What a thing offers | the key, the deed and its price, or why not | uses it | a **prompt** |
| 8c | A new entry | what the notebook has just learned, and how | opens it there | **news** beside the notebook's **sign** |
| 8c | His pages | which are his, and which holds something unread | opens one | a **sign** each |
| 9 | Wounds, heat and power | which part, what is wrong with it, by when | | a **mark** each |
| 10 | Skill slots | what stands in each of the four, what is cooling, what is locked | presses its key | four **skills** |
| 10 | A foe's health | how much is left of the one he struck last, while he sees it | | **foe's health** |
| 10 | A blow | what it took of whoever it landed on | | a **number** |
| 10 | A foe's rank | which of a group is the hardest | | a **rank's mark** |
| 12 | The law's eye | whether he stands in the light, who sees him, what offence was seen, and what he is sought for | | a **mark**, and an **eye** over whoever sees him |
| 19 | A bark | what someone near him says | | a **bark** |

Pages, over a world that stands still, and talk, over the world's foot:

| Step | Screen | What it tells | What he does there | Laid out as, and made of |
| --- | --- | --- | --- | --- |
| 8c, 17 | Notebook | what he knows, how he knows it and what brought it about, by day, person or place; the other account where two disagree | follows a cause to its entry; from Step 12, tells the law of an act it has not judged, with a Warden or the Prior by | the notebook's **page**: **groups** and their **track** over a list of **entries**; on the **glass** the **causes** over a **title**, one **deed** under it where the entry has one, and the **other account** |
| 9 | Body | his six parts, what each wears, in what state, and what it gives or costs him; how much of him is machine, which of the town likes that most and least, when his supply runs out | picks a part | the body's **page**: six **slips**, a **cord** from each to the part it names, **him**, the **caption**, the **candles** |
| 9 | A graft's card | whose it was and where it came from; its use left and when it seizes; its heat; what it gives and takes, each with the trait behind it; the supply it burns | mends it, or opens the bench to swap it or take it off | on the body's **glass**: **print**, **title**, two **gauges**, **bands**, **lines**, two **deeds**. A part still flesh has no gauges and one deed |
| 9 | Rendering | the dead he has, by name, post and traits, and what each would give | renders one, for hours, or gives it to the engine | the body's **page**: the dead at the slab as **slips**, the **cord** of the part each would be; the card, each **line** with the trait behind it; two **deeds** |
| 9 | Surgery | the grafts on the bench against what he wears, and nothing in its place; the days it takes, what he cannot do until it heals, what each faction makes of it | begins, goes on, takes off what he wears, or scraps a graft for its supply | the body's **page**: the bench's grafts as **slips**, the **cord** of the part they are for; the card, each **line** with what it changes; **deed** |
| 10 | Skills | the 12 skills and 4 forbidden powers by the fuel each burns, what each costs and does, and which four stand | sets his four, with no foe in his sight | the notebook's **page**: **groups** by fuel, an **entry** a skill, with its key where it stands; the **print** of the part it is done with, **title**, a sentence, **lines**, and his four **skills** at the glass's foot |
| 12 | Law | the eight edicts, those in force first: what each forbids, what brought it about and when, what breaking it costs; how near he is to the stocks, in words, and his favour | buys a licence, with a Warden or the Prior by | the notebook's **page**, with how he stands and his favour where its **groups** are: an **entry** an edict; its **causes**, **title**, **lines**, **deed** |
| 12 | Confession | what he has done that the Prior could hear, the penance for each and what each way leads to; how much is unsaid, and what the Prior says to him | confesses it or holds it back | the notebook's **page** without its rail, with how much is unsaid where its **groups** are: an **entry** a sin; the Prior's words over the **title**, **lines**, two **deeds** |
| 14d | Chest | what is in it and whose it is | takes, or puts back | the notebook's **page** without its rail: **groups** for the chest and for him, an **entry** a thing; **print**, **title**, **lines**, **deed** |
| 15 | Talk | who speaks, what they think of him and what they say; what each answer needs or costs | answers | a **glass** along the world's foot: the speaker's **print**, **title**, their words, a **deed** an answer |
| 15 | Requests | who asks at dawn, for what, by when, and what follows either way | accepts or refuses | the notebook's **page** without its rail: an **entry** a request; **title**, **lines**, two **deeds** |
| 17 | Map | the sites and roads he knows of, who told him, how old the word is, what the way costs | travels | the notebook's **page**: an **entry** a site; on the **glass** the sites as **causes**, each with the day of the word, joined by the tracery as roads; **title**, **lines**, **deed** |
| 19 | Storylets | who speaks and what they say; what each choice needs or costs | chooses | as Talk: **glass**, **print**, **title**, **deeds** |
| 20 | Chronicle | the run by day, and how it ended | begins another | the notebook's **page** without its rail: **groups** by day, **entries**; **causes**, **title**, **deed** |
| 24 | Hire and trade, not drawn | who or what is to be had, its price, what it costs the town | hires, buys, sells | the notebook's **page**: an **entry** each; **title**, **lines**, **deed** |
| 25 | Faith tree, not drawn | the blessings, which are his, what each needs | takes one | the **causes**' tracery over the whole **glass**, a pane a blessing |
| 25 | Indulgences, not drawn | what may be forgiven, and its price | pays | as Talk: **glass**, **print**, **title**, **deeds** |

The menus, which the template's shell runs and the game lays out:

| Step | Screen | What it tells | What he does there | Laid out as, and made of |
| --- | --- | --- | --- | --- |
| 8c | Title | the game's name and version, and how old his newest save is | goes on, begins, loads, opens the settings, quits | the **column** at the left, its **name** over five **menu slips**; at the right **him** on a plinth before a rose window wider than the body's, with ten **candles** |
| 8c | New Game | the three difficulties, and the health each gives | picks one | the title, with three **difficulties** and a **deed** back in place of its slips |
| 13d | The creator, after New Game and its difficulty | who the Sexton will be: whoever is being made, as the world will draw them | makes them and names them, lets the page roll someone else, turns them about, begins | the title's ground with the plinth in the middle and **whoever is made** on it; a pane of black iron at either side, four **choices of a body** at the left under the **name's field**, four of a head at the right; two **deeds** |
| 8c | Settings | each setting and what it is set to, on five tabs | sets it, or puts a tab back as it came | the menus' **page**, its tabs' names on the **rail**; on the **glass** **bands** of **settings**, each with a **choice**, a **slider** or a **switch**; two **deeds** |
| 8c | Key bindings | what each action is bound to: two keys and a pad's button | binds one, or puts one or all back | the menus' **page**; on the **glass** a list of **choices**, an action a row, with its **track**; two **deeds** |
| 8c | Saves, until Step 20 leaves a run one | each save: where he was, how long ago, how long he had played, and what is wrong with it | loads it, saves over it, deletes it | the menus' **page**; on the **glass** a list of **saves** under two **bands**, with its **track**; a **deed** |
| 8c | Pause | that the world has stopped | goes on, saves, loads, opens the settings, leaves | the **column** beside the world as it stopped, its **name** over six **menu slips**, with five **candles** |
| 8c | Game over, until Step 20's chronicle | that he died | tries again, loads, leaves | the **column** beside what is left of the world, its **name** over three **menu slips**, with the same **candles** |
| 8c | A question | what is about to happen or be lost, and how long is left to answer | answers | a **question** over the screen that asks it, with two **deeds** |
| 8c | A notice | what was just done, or failed | | a **notice** |
| 8c | A tooltip | what the thing under the pointer or the keys is | | a **tooltip** |
| 8c | The pointer | where the mouse is | points, and aims in a fight | the **pointer** |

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
| **Skill** | A pointed window, 62 × 74 px, with a sign in it and its key under it. The light in it stands as high as the fuel, a hairline shows where the next use leaves it, and a tab counts the uses left. Corruption's light is paler and rises instead of falling, with a notch for each stage and no count | **Ready:** the light and the count say how low. **Under the pointer:** its frame brass. **Used:** the brass frame flashes while the light falls. **Not enough:** its sign dim, its count red, no hairline. **Refused:** its frame red, and it shakes. **Cooling:** its sign dim, lit again from the foot up. **Locked:** its frame amber while the part it is done with is too hot, open or gone, and a mark says which part and why. For corruption, *clean*, *whispers*, *marks*, *turned* and *lost*: its light under the first notch, over the first, the second, the third, and at the top |
| **Health** | A brass ring of 26 × 18 px for each point of health, five today, with a bead of light in it, in a row over the skills. The heart among the signs says it too, lit from below as far as he is whole | **Whole:** every bead green. **Hurt:** a ring stands empty for each point lost. **Near death**, at two or fewer: the beads left are red and blink, and the heart's light is red |
| **Reason** | One outlined line over the beads | **Refused**, in red, for two seconds: why a skill was. **Harmed**, for four: by what, and by whom if he saw them. **Gone** |
| **Foe's health** | A bar of 9 × 4 px for each point up to ten, over the foe he struck last. Of one with more health there are ten, and each stands for more than a point | **Struck:** shown while he sees it. **Hurt:** a bar goes dark for each point lost. **Dead**, **out of his sight**, or another struck: gone |
| **Number** | What a blow took, to a tenth, alone and outlined, over whoever it landed on, seen or not: a shot into the dark says that it landed. Hunger and blight show none | **Over a foe:** bright. **Over him:** red. **Switched off** in the settings: none |
| **Rank's mark** | A small mark over the head of a foe harder than its kind, one for each of the two ranks, for as long as it lives. It is drawn in the world, so the dark hides it with whoever wears it | One: **shown** |
| **Mark** | A tile of 46 × 46 px with one sign, for one thing to mind. They stand in a column: the law first, then his body, his needs, his corruption. A mark's words stand beside it when it comes or worsens, and under the pointer: one mark's at a time, the one under the pointer first and the others in turn, in one panel that keeps 12 px inside the window. The law's, an eye and a hand bell once he is sought, comes and goes all day, so it speaks only in red, again when its words change, and no longer than it stands | **Noted**, dim green: he stands in the light. **Mind it**, bright green: someone sees him, a need or his supply runs low, *whispers*. **Failing**, amber: a part is worn out or too hot, *marks*. **At once**, red: he bleeds, an offence was seen, he is sought, *turned*. **None:** nothing is wrong |
| **The hour** | A tile 42 px high at the top right: the day, "day" or "night", and the time | **Day** and **night**, by the word alone |
| **Sign** | One for each page, 42 × 42 px, down the left edge: a heart for Body, a hand for Skills, a book, a map, a pair of scales for Law | **At rest:** at 72 %, but for the heart, which is his health and never dims. **Something unread:** bright. **Under the pointer:** bright, with its name and its key beside it. **Not yet his:** at 42 %, and nothing opens |
| **News** | A line beside the notebook's sign: its key, what was learned, how | **Shown**, for five seconds. **Gone:** the sign stays bright until the entry is read |
| **Prompt** | A line on the thing it is about: the key, the deed underlined, the price | **Can.** **Cannot:** the key and the deed dim, no underline, the reason in red. **At it:** the deed alone, until he is done |
| **Eye** | A sign over whoever sees him and would tell the law, or is of it. A look he cannot see himself has none | **Sees him:** bright. **Saw an offence:** red, until it is judged or they forget it. **Gone:** once either loses the other, and once he is sought, when the mark alone says it |
| **Bark** | Words over whoever speaks, set as a prompt's without its key | **Said:** shown. **Gone** |

### The pages

| Part | What it is | Its states |
| --- | --- | --- |
| **Page** | The whole window: black iron, a fringe of small arches tipped in brass along its top edge, the **rail** under it with the hour at its right, the **foot** along the bottom, a brass line under the one and over the other, and an iron shaft banded in brass between its columns. It has one of three layouts. **The body's** has six slips at the left, him on a plinth before a rose window in the middle, the glass at the right. **The notebook's** has groups over a list at the left, the parish's sign in the iron where the list ends, and a wider glass at the right. **The menus'** has one glass in the middle, wider still, and at each side a blind arch with the sign and four candles; its name stands at the rail's left, and there is no hour | **Opening:** its paper slides in and its glass lights. **Open.** It closes at once |
| **Rail** | A strip of paper, 660 × 38 px, with each page's sign and name, and at its ends the keys that turn it, once there is another page to turn to. In the settings it holds their five tabs, each as wide as its name asks, without signs | A name **at rest**, in ink. **Under the pointer**, in red ink. **The page he is on**, glass. **Not yet his**, faded, and nothing opens. **Where the keys stand**, on a tab: a brass frame inside the strip, and no corners |
| **Group** | A name on the iron over the list. At the line's right stands how the list is sorted, with the key that changes it | **At rest.** **Under the pointer:** bone. **Chosen**, and where the keys stand: brass, underlined, no corners. **More that way:** a brass chevron at that end of the line |
| **Track** | A line 3 px wide beside a list, with a brass thumb | **Shown**, the thumb as long as the share of the list in view. **Gone**, when the list fits |
| **Foot** | A line at the lower right: what accept, the second deed and back do here, each after its key. The title has its version at the left | **Keys** and **pad:** it names the keys of the device he used last |

### On paper

| Part | What it is | Its states |
| --- | --- | --- |
| **Slip** | 346 × 74 px, torn at the left, clipped and eyeleted at the right: the part and its state, the name of what it wears, the first of what that gives | **Under the pointer:** 4 px to the right and 13 % lighter. **Pressed:** back, and 14 % darker. **Chosen:** glass. **Hurt**, **failing** or **gone:** its state in bold red ink, amber once it is glass |
| **Entry** | 572 × 58 px, eyeleted at the left, torn at the right: the hour, what happened, how he knows it | **New**, an edict in force, or a sin not held back: lit paper. **Read**, one not in force, or held back: dark paper with its words in bone. **Two accounts:** it says so at the right, in red ink, or in amber on dark paper and on glass. **Under the pointer:** 3 px to the right and 13 % lighter, a read one 35 %. **Pressed** and **chosen** as a slip |
| **Cord** | A slack cord from a slip to a brass pin on the part it names. No two cross | **At rest:** drab. **Hurt** or **failing:** dull red. **Chosen:** brass, its pin lit |

### On the glass

| Part | What it is | Its states |
| --- | --- | --- |
| **Glass** | The pane the chosen thing is read on, 460 × 578 px on the body's page, 612 × 578 px on the notebook's, 760 × 578 px on the menus', in a brass frame with a fringe of the same arches at its head. The menus' has a rose window etched in it, too faint to read through a word | **Lit.** What it holds changes, and it does not |
| **Print** | The thing itself in the glass's greens, 420 × 160 px between four corners, over a scale | **Sound:** green. **Worn** or **cut:** the place in amber. **Coming:** a line of light crosses it once |
| **Title** | The thing's name, and under it whose or when, where and how | **On one line**, or **on two** when it must |
| **Gauge** | A row: a name, a bar of ticks, a word on it, a number | **Well:** green. **Failing:** the bar, the word and the number amber |
| **Band** | A heading across the glass between two brass diamonds, such as "It gives" | One: **shown** |
| **Line** | A row: what, why, and how much | **Well.** **Wrong:** why and how much in amber |
| **Deed** | A button across the glass: the deed, and its price at the right | The five every control has: **at rest**, **under the pointer**, **pressed**, **where the keys stand**, **cannot** |
| **Causes** | A window's tracery that stands on what happened and rises to what brought it about, so time runs down the glass. A cause is a pane of two or three words, which every entry keeps beside its own, with its day on a brass tab; a line of light runs from it to what it caused, and a brass joint marks where they meet | A cause **he has an entry for:** a pane that opens it, with a control's states. **Told already** elsewhere in the window: a dim pane, which opens too. **Only heard:** words in italics, no pane. **More behind it:** a brass chevron over the pane |
| **Other account** | An amber frame at the glass's head: who says otherwise, and what they say | **At rest.** **Under the pointer:** its frame brighter. **Where the keys stand:** the corners, on green. **Pressed:** it opens that entry |

### The menus

| Part | What it is | Its states |
| --- | --- | --- |
| **Column** | The left of the title, of pause and of game over: black iron under the fringe of arches, an iron shaft down its right edge, the foot's line along its bottom. It is 624 px wide on the title and 504 px over the world, where he, the hour and the marks stay in sight beside it and the skills' row begins at its edge | **Over the stopped world:** the world and the HUD a third darker. **Over his death:** no HUD, and the world as the template leaves it, in blocks of 48 px under a near-black crimson |
| **Name** | The screen's name in relief, over a brass line with a diamond in its middle. It is text, so a new name is one edit | **The game's:** 172 px, brass. **Paused:** 129 px, brass. **You died:** 129 px, red, and its line with it |
| **Menu slip** | 424 × 60 px, eyeleted at the left, torn at the right: what it does, and on Continue the save it opens and how old that is | **Under the pointer** and **pressed** as a slip. **Where the keys stand:** glass, inside the corners. **Cannot:** dark paper, its word dim, and why in red at its right: no save yet, or saving is off |
| **Difficulty** | A tile 144 px wide in a deed's colours: its name, three pips, his health in it | **At rest**, **under the pointer**, **pressed** and **where the keys stand**, as a deed |
| **Setting** | A row: its name, its control, and a slider's number at the right. The controls stand on one vertical line with the deeds under them, so down is always the next row | **Can.** **Cannot:** its name, its control and its number dim; the row that rules it out stands beside it |
| **Choice** | A button of 246 px that turns to the next value at each press. In the key bindings, the key or the button an action is bound to | The five every control has. **Waiting for a press:** dark brass, with the seconds it will still wait |
| **Slider** | A line of 246 px, brass as far as it is set, with a square thumb | **At rest.** **Under the pointer:** a brighter brass. **Where the keys stand:** the corners. **Cannot:** the brass gone to dark green |
| **Switch** | A square of 16u, black in a green line | **On:** a brass mark in it. **Off:** empty. **Under the pointer** and **where the keys stand** as a deed. **Cannot:** its line and its mark dark green |
| **Save** | A row: its slot, where he was, how long ago, how long he had played; and a small Delete beside it while there is a file | The five every control has. **An older version's:** says so in amber where the place was, and asks before it loads. **Empty:** dim, to be saved in and not loaded. **Damaged**, or **a newer version's:** says so in red, and only its Delete works |
| **Question** | A pane of the glass 455 px wide with the frame and the fringe, in the middle of the screen, over a dark that hides most of it: the words, centred, and two deeds one under the other, the safe one last | **Asking:** the keys stand on the safe answer, and back gives it. **With a time to answer in:** a line in brass counts it down, and at its end the safe answer is given |
| **Notice** | The hour's tile, 36 px high, in the middle of the foot's line: one line of words | **Shown**, for 2.5 seconds, a newer one under it. **Gone** |
| **Tooltip** | The same tile beside the thing it explains, at most 320u wide | **Shown**, once the pointer or the keys have stood there for half a second. **Gone** |
| **Pointer** | 30 × 36 px, the same over everything: a lancet's blade over a diamond, one leaf in bone and one in brass. The tip, at (2, 2), is the spot | **Shown** while the mouse drives, and in the running world while the keys do, since the gun shoots at it. **Gone** while the keys drive a screen, and while a pad drives anything |

### The creator

The owner accepted it on 2026-12-31, over a page that stays on the machine it was made on and still runs: `examples/04_sexton/target/tungsten/mockup/people-pass/accepted/code/creator/index.html`. Nothing in it is an icon of a person: each picture is cut from the person who is being made, drawn by the same code from the same pieces, so a new hairstyle or a new dye shows here with no drawing for the page.

| Part | What it is | Its states |
| --- | --- | --- |
| **Whoever is made** | The person on the plinth, at three times their size in the world, in the red habit, its hood down. Behind them a drawing in the print's green: their own body twice over, arms and legs spread, in a circle and a square, with a rule beside it that says their height. It is drawn for each body and height | **Standing**, **walking**, **turning**; dragged with the pointer they turn an eighth each 44 px |
| **Name's field** | A paper slip with the name on it, and *Another* beside its title, which rolls one of the parish's | **Being written:** glass, with a mark where the next letter goes, at most 22 letters. Enter keeps it, Esc puts back what stood |
| **Words to choose from** | Sex and height: a row of words | **Chosen:** glass |
| **Bodies** | Lean, heavy, gaunt: the bare outline of each, of the sex that is chosen | The same |
| **Swatches** | Skin and hair: a square a colour, in what the dye makes of the picture's own lit step. Its word stands beside the row's title | **Chosen:** brass round it. **Under the pointer:** its word in place of the chosen one's. **Barred**, the three skins that are corruption's: a stroke across it, and *only by corruption* in red while the pointer is on it. They cannot be chosen |
| **Heads** | Hairstyles, beards, scars and ink: the head of whoever is made, wearing each. Scars and ink are shown on a shaven one | **Chosen:** glass. **Cannot:** the beards of a woman are dim, with *men only* in red |

- **Keys alone or the mouse alone reach everything.** Up and down go from row to row, down the left pane and then the right; left and right change what stands there; Tab crosses over; Enter writes the name or presses a deed; Q and E turn, W walks, R rolls someone else.
- **Every colour has a word**, so nobody has to tell two by eye.
- **Someone else** rolls one of the town from `kinds.json`, now and then with a raider's hair. It never rolls a barred skin.
- **Begin** asks nothing: the name and the look may both be left as they were rolled.
- **No count, no hint and no status line** stands on it, as on every pane.

### Him

| Part | What it is | Its states |
| --- | --- | --- |
| **Him** | The Sexton in his own colours, 200 × 416 px, from the `sexton` family's own model, wearing what he wears, lit green from the plinth and amber from the candles | **Breathing**, in four frames |
| **Caption** | Three centred lines under his plinth, their numbers bright | One: **shown** |
| **Candles** | Tallow at the plinth's foot, beside the menus' glass and under a column's slips, and the light it throws on the iron | **Burning**, in six frames |

### The signs

One thing has one sign everywhere, cut in relief: three tones of its colour, lit from the top left, in a rim one pixel wide. A sign is 42 px in a skill and for a page, 28 px on a mark, on the rail and over a person, and is drawn anew at each size. Its colour says how things stand, so each is told from every other by its shape alone. Where the game has the thing itself, his face, his hands, his arms and his boots, the sign is that thing, built on his own model.

| For | Its sign |
| --- | --- |
| **Saw** | His iron fist, as he strikes |
| **Gun** | A heavy sidearm, side on: a deep casing over a riveted plate, a fat muzzle that shows its bore, a box magazine |
| **Litany** | Two hands joined, the left one iron |
| **Wrack** | A round maw ringed with teeth, on the folds of its neck |
| **Body** | A heart with two cut pipes, as high as the span his health lights, y 2 to 40 |
| **Skills** | His iron hand open, its palm out |
| **Notebook** | An open book, a strap with its buckle across one leaf |
| **Map** | A sheet in three folds, a road across it to a place |
| **Law** | A pair of scales, one pan low |
| **The eye**, for whoever sees him | An eye under a heavy lid |
| **Sought** | A hand bell, swung |
| **Bleeding** | Three drops, one large |
| **Head** | His face, the plate over half of it |
| **Torso** | His trunk, and the arm on his back over it |
| **Arms** | The iron one bent, its fist up; the sleeved one bent the other way, its hand open |
| **Legs** | His boots, each with its toe to its own side |
| **Supply** | A squat can with a screw cap, a drop on it |
| **Heat** | Three waves over a riveted plate |
| **Food** | A bowl heaped, a spoon in it |
| **Rest** | A cot, side on |
| **Spirit** | A lit candle in its dish |
| **Corruption** | One coil winding into a hole |

The other twelve skills have stand-ins, flat shapes from `placeholders.py`, until Step 18 draws them.

## Faces and sizes

| Face | Where | Size, and its line |
| --- | --- | --- |
| Jacquard 24 | a title; a menu's name | 43 px on 40 px; 172 px the game's, 129 px Paused and You died |
| Jacquard 12 | the time | 42 px |
| Grenze Gotisch 500 | names | 22u a menu slip's; 20u a slip's and a difficulty's; 17u a page's and a tab's on the rail, and a deed's; 16u a group's, a sign's and a save's; 15u a row's Delete or Reset; 14u a band's |
| Grenze 500 | words | 15u on 17u; 16.5u a prompt; 16u news; 14.5u on 14.2u a cause; 14u a slip's small line and the day beside a page's time; 13.5u the caption and the day in the world; 16.5u on 18.5u a question; 15u a notice; 14.5u on 16.5u a tooltip, and a question's count; 14u how long ago a save was and how long he had played |
| Grenze 600 | what happened, a prompt's deed, numbers, keys | 16u what an entry says; 15u its hour, every number, a choice and a skill's key; 14.5u a bound key; 13.5u a skill's count; 11u a cause's day |
| Grenze 400 italic | how he knows it, whose it was, what a part gives, where he was, why | 14u an entry's and a menu slip's; 14.5u a slip's and a save's; 15u on the glass |

- Both Jacquards are pixel faces, even only at whole steps: 43 px and its multiples for Jacquard 24, 21 px and its multiples for Jacquard 12.
- Grenze's figures are old-style and not all one width, so a column of numbers stands on its right edge.
- All four are under the SIL Open Font License 1.1, whose text goes into the game beside each. The engine loads TTF and OTF and draws a face at the weight its file declares, while the mockup's Grenze is WOFF2 and its Grenze Gotisch one variable font. The static files are in the authors' repositories, `Omnibus-Type/Grenze` and `Omnibus-Type/Grenze-Gotisch` on GitHub, under `fonts/ttf/`: Medium, SemiBold and Italic of the first, Medium of the second.

## Colours

The art is drawn in thirteen ramps of its own, the [direction's](direction.md) under "The screens' palette", and in brass. Nothing in the world is drawn in one of the thirteen. What the theme writes and draws itself takes amber's fourth step and bone's sixth too.

Words:

| On | Colours |
| --- | --- |
| Paper | every word `#120c06`; an hour, and what is hurt or failing, in red ink, `#4d0d07`; a page not yet his `#2e2416` |
| Dark paper | what happened `#cdbd9d`, how he knows it `#9a8a6e`, its hour `#b29a5a`, two accounts `#d9963a`; a menu slip he cannot press `#927f63`, and why not `#ff9a78` |
| Paper turned to glass | what it says `#dcf2d2`, its small words `#9ccb95`, what is wrong `#ffb84a` |
| The glass | a title, a number, a deed `#dcf2d2`; words `#9ccb95`; why, whose and a price `#639b69`; what he cannot do `#4d7a55`, and why not `#ff9a78`; what is wrong `#ffb84a`; an empty slot he can save in `#639b69`; a key waited for and a question's count `#d9c070` |
| The iron | a group's name and the sort `#8b7d64`, under the pointer `#efe6cf`; a key, and the chosen group, `#d9c070`; the foot's words, the caption's and a menu page's name `#a39782`; the version `#8b7d64`; the day `#938769` |
| The world | what matters `#dcf2d2`, other words and a skill's key `#9ccb95`, any other key `#d9c070`, why not `#ff9a78`, all outlined in `#050705`; a skill he has not enough for `#4d7a55`, a prompt he cannot use `#5d8a65`; the eye that saw an offence `#ff7a50` |
| A name in relief | brass: its face `#b89848`, its lit edge `#e6cf86`, its depth `#8f7230` `#665021` `#3d3116`, its shade `#040403`. Red: `#c44a30`, `#f29a72`, `#832b18` `#591b10` `#36110a`, the same shade, over a line of `#8a3420` with a diamond of `#d9603c` |

A word keeps a contrast of 4.5 to 1 with what lies under it, read over the paper's own texels. Red ink and what he cannot do may fall to 3.7, since each is said a second way: in bold, or by its reason.

Grounds and lines:

| What | Colours |
| --- | --- |
| A deed, a choice, a save, a difficulty | `#101f16` in a line of `#386043`; under the pointer `#1d3b29` in `#9ccb95`; pressed `#0a130d`; cannot `#0b130e` in `#22382a` |
| A choice that waits | `#1f1a0e` in brass |
| A slider, a switch | the line `#22382a`, what is set `#b89848`, under the pointer `#d9c070`, cannot `#2c4a36`, the thumb's edge `#1f1a0e`; a switch `#050805` in `#386043`, its mark `#b89848`; a difficulty's pips the same brass in `#665021` |
| A track | `#14181c` on the iron, `#1a2a20` on the glass, its thumb brass |
| The dark over a screen | under a question `#040504` at 72 %, beside pause at 35 % |
| The pointer | bone `#f0e2bd`; brass `#b89848`, `#8f7230` and `#d9c070`; its edge `#040403` |
| A cause | `#1b3726` down to `#13271b` in `#5c9463`; under the pointer `#28513a` in `#dcf2d2`; pressed `#0a130d`; told already `#0c1610` in `#386043`; its day in `#1a1206` on brass, `#b89848` |
| The other account | `#140b04` in `#a8641a`, under the pointer in `#ffb84a` |
| Where the keys stand | under a deed, a cause and the other account, `#1d3b29` |
| The tracery | a line of light `#5f9a67`, 3.4 px, with a glint of `#b9e0b0`, on an edge of `#030503`; to a cause he only heard `#35573f`, 2.2 px; its joints and its sill brass |
| A band, a gauge | `#14271b` between two lines of `#22382a`; `#050805` in `#386043`, its ticks `#639b69`, failing `#ffb84a` in `#6e4210` |
| A skill | its hairline and its notches `#9ccb95`; its frame `#386648`, brass under the pointer, `#d8522c` refused, `#ffb84a` locked; its tab `#070c08` in `#3c5a44` |
| His heart | `#dcf2d2` as far as he is whole, `#ff8a66` near death, over `#2a4634` |
| A foe's bar | `#9ccb95`, lost `#16241a` |
| A blow's number | `#dcf2d2` over a foe, `#ff6a50` over him, outlined in `#050805` |
| A cord | `#5d4f39`, hurt or failing `#7a2c1c`, chosen `#d9c070`, on an edge of `#040404` |
| A sign | a shaded edge, a face and a lit edge of the direction's Relief, by how things stand, in a rim of `#050705`; on the rail's paper in the ink's own, in a rim of `#0a0603`, the lines inside it the paper's |

The four grades of a mark, whose words' ground lets a twentieth of the world through. The hour's tile is the first, a step down and without its dark rows:

| Grade | Its tile | Its frame, its corners | Its sign | Its words, on, in |
| --- | --- | --- | --- | --- |
| Noted | `#070b08` `#0a110c` `#0e1811` | `#2a4a34`, `#5c9463` | `#639b69` | `#dcf2d2` on `#080d09` in `#386043` |
| Mind it | `#0c1710` `#12241a` `#193324` | `#4a8560`, `#dcf6cf` | `#dcf2d2` | the same |
| Failing | `#1a0d04` `#2c1505` `#4a2208` | `#a8560e`, `#ffc460` | `#ffb84a` | `#ffb84a` on `#140b04` in `#6e4210` |
| At once | `#1c0808` `#330e0c` `#501712` | `#b0452a`, `#ffc9b0` | `#ffd0bc` | `#ffd0bc` on `#2a0c0a` in `#8a3420` |

## Spacing

- **The world.** Everything stands 12 px off the window's edges. The signs are 7 px apart. The marks start 10 px under the hour, 7 px apart. The skills stand 8 px apart in the middle of the foot, 30 px off the edge with their keys under them, and the beads 5 px over them.
- **A page.** The rail is 20 px from the top, in the middle, and the hour on its line 18 px from the right. The foot's line is 34 px high.
- **The body's page.** The first slip at (18, 82) and each 99 px under the last; the recess he stands in from 392 to 762, his frame at (459, 134), the caption's lines centred at 577; the glass at (792, 86). Six candles stand in its art, as x, foot and height: (404, 681, 40), (425, 676, 96), (448, 680, 60), (710, 681, 42), (731, 676, 74) and (752, 680, 108). As on every page, a flame goes at (x − 9, foot − height − 34) and its light at (x − 75, foot − height − 89).
- **The notebook's page.** The groups' line at (22, 72), 36 px high; the list at (10, 110), 586 × 572 px, its entries 8 px apart and 10 px down from its top; the track at 601; the glass at (640, 86). An entry's deed stands 12 px under how he knows of it and is as wide as its title may be, and the causes give up its height.
- **The glass.** 20 px at each side, 26 px over what the body's holds and 34 px over the notebook's; the deeds 18 px off its foot and 7 px apart; a title that stands under its causes 16 px off it.
- **A card's rows** share one grid, so names, bars and numbers line up down the glass: 45u for the name, 84 px for the bar, what is left for why, 41u for the number, 8 px between them. A row is 16u high, a band 14.5u, a deed 20u.
- **The causes.** Panes at least 16 px apart, 30 px wider than their words and never under 104; rows 28 to 74 px apart, as the glass has room. The farthest causes wait behind a chevron when the rows would not fit.
- **The title.** Its slips at 76, the first at 262 and each 74 px under the last; the name centred over them, its line at 226, from 60 to 516. The difficulties stand 12 px apart across that line's width, with the deed under them. His frame at (812, 154), his plinth centred at 930, the version 20 px from the left.
- **Pause and game over.** The slips at 31, the first at 188 and each 74 px under the last; the name centred over them, its line at 156, from 15 to 471; the candles stand on the foot's line, whose words end at 455.
- **The menus' page.** The glass at (260, 86), 28 px at each side and 32 px over what it holds. A setting's row is 20u high, 6 px over the next; the controls are centred on 771, the numbers end at 992. The deeds stand 18 px off the glass's foot, 7 px apart, centred on 771 too.
- **The key bindings.** Rows of 18u, 9 px apart, in columns of 126, 132, 132, 182 and 74 px, 12 px apart, over 438 px of the glass. The heads stand over the list and the two deeds, side by side, under it, so both are always in reach.
- **The saves.** Rows as the key bindings': a save 590 px wide, 12 px, and its Delete 84 px; in it 65u for the slot and 73u for how long he had played. The list takes 475 px of the glass, its bands scroll with it, and the deed under it is centred on 640, so that up from it is the last save in view.
- **A question.** 34 px at each side, 46 px over its words, 32 px under its deeds, whose lines are 5 px apart.
- **A notice.** Its foot 1 px off the window's, so it lies on the foot's line and over nothing that can be pressed.
- **Another window.** A page keeps its look: its art and its words grow together by the largest whole multiple of 1280 × 720 that the window holds, so every texel stays whole, and in a smaller window they shrink to fit. It stands in the middle, in 1920 × 1080 the middle two thirds, with its fringe of arches over it alone, and its iron, its rail's line and its foot's run on to the edges. The HUD grows with it and keeps to the window's edges.
- **The player's scales.** The UI scale and the text scale, 50 to 200 % between them, move the words and leave the art. Under 100 % the words are smaller in the same frames. Over it a slip, an entry and a deed grow by their lines, a list and the menus' glass scroll, the causes take what their title leaves them, the lines under him keep the width of his recess, and a name in a gothic face shrinks to its line.
- **Tails.** A label is as high as its lines, which may be lower than its words' own size, and the tails of its last line hang under it: a cause's pane, an entry's two lines and a notice leave them room.

## How it moves

| When | What moves | For |
| --- | --- | --- |
| A page or a menu opens | Its paper slides in from 14 px to the left, each slip 22 ms after the last; what a menu's glass holds fades in; the cords and the caption fade in; the print fades in and a line of light crosses it; the causes light from the sill upward, 75 ms a row | 0.2 s; 0.22 s; 0.3 s; 0.62 s; about 0.5 s |
| Something is picked | It turns from paper to glass; what the glass holds fades in, its print and its causes as above; no paper slides | 0.14 s; 0.22 s |
| A question opens, and goes | It rises 6u into its place as it fades in, and goes as it came, which is the template's own move | 0.1 s; 0.08 s |
| He dies | The world breaks into blocks and darkens while the name comes through; then the slips do | 1.6 s; 0.3 s |
| The pointer comes to paper | It shifts to the right, as the states say | 0.1 s |
| A skill is used | Its light falls; its frame flashes | 0.16 s; 0.34 s |
| A use is refused | The window shakes by 3 px; its frame stays red | 0.22 s; 0.9 s |
| He is struck | The beads shake by 3 px | 0.2 s |
| He is near death | The beads that are left blink | 0.9 s each |
| A mark comes or worsens | Its words slide 6 px out of it, stay, and go; the next one's wait until they have | 0.2 s; 3.6 s |
| The notebook learns something | The news slides 8 px out of its sign, stays, and goes | 0.2 s; 5.2 s |
| A foe is struck; he loses sight of it, or it dies | Its health fades in; it fades out | 0.2 s |
| Someone sees him, and they lose him | The eye fades in over them; it fades out | 0.2 s |
| Anybody is struck | The number rises 10 px as it fades | 0.7 s |
| A skill cools | Its sign is lit again from the foot up | as long as it cools |
| The skills' row comes, with a foe in his sight, a blow, a skill's key or the pointer over its place; it goes, four seconds after the last of them | It rises 10 px as it fades in, and sinks as it fades out | 0.25 s |
| Always | He breathes in four frames; a flame burns in six; its light flickers between 70 and 100 % | 1.12 s; 0.78 s; 1.9 s |

Each move repeats what a colour, a shape or a word already says, so a screen reads the same with every one of them off.

## How he works them

- **A page opens** with the keys on what is chosen, not on the rail.
- **A menu opens** with the keys on its first slip that can be pressed, New Game on Normal, the settings on the open tab, the key bindings and the saves on their first row. A question opens on the safe answer.
- **The mouse:** a click picks, and the wheel or a drag of its thumb moves a list. The corners are never drawn while it drives.
- **Over the HUD** only a page's sign takes a click. The marks and the skills answer the pointer and let its click through to the ground.
- **The keys and the pad:** each press moves to what is nearest that way. To stand on a slip, an entry or a group is to pick it; a deed, a cause, the other account and everything in the menus wait for accept. Left and right move the slider they stand on.
- **Into the glass and out:** right goes from the list to the glass, to its first deed or its nearest cause. Up and down then stay in the glass, and left comes back to what is chosen. Accept on what is already chosen goes into the glass too.
- **Binding a key:** accept, then the key or the button within five seconds, whatever it is; back is taken like any other. One that another action has is swapped, after a question.
- **Back** goes one step at a time: from a followed cause to the entry it was followed from, from the glass to the list, and then it closes the page. On a question it is the safe answer, on pause it goes on with the game, and on game over it does nothing.
- **Every deed is in reach of both**, and each prompt names the key of the device he used last.
- **Setting a skill:** right or accept goes from its entry to its window at the glass's foot, and accept there sets it; a click on the window does too. The lines are stops for the keys only while they scroll. With a foe in his sight nothing is set, and the foot of the glass says so: *Not with a foe in sight*.
- **The keys** are these: Enter and Esc, or A and B, accept and go back; Q and E, or LB and RB, turn the page; B or View opens Body, K Skills, N or Y the notebook, L Law, and on the keyboard the same key closes it; T or Y sorts; X is the second deed, or the only one of an entry or an edict, from the list; in a fight Q, the right button, R and F, or RB, RT, LB and LT. The key bindings list the fight's four by what each burns and the keys that open a page. The keys that turn a page and sort it are on no list: the list knows nothing of where a key counts, and would call Q and E, which mean two things, a clash.

## What a screen never does

1. It never shows what he has not seen, felt or been told: no name he does not know, no site he has not heard of, no thought of another's but what they show him.
2. It never says that something is wrong without saying what, and by when where he can know it.
3. It never refuses without the reason, in the place of the price; for a setting, the row beside it that rules it out.
4. In the world it never shows what is well. At rest there are the signs, the hour and the marks, and the foot is empty.
5. It never covers the fight: the HUD at its worst takes under 5 % of the window, all of it at the edges.
6. A number on a skill is never anything but the uses left. His corruption is never a number: it has its stages.
7. It never says a thing by colour alone, or by motion alone.
8. It never gives one thing two signs, or one sign two things.
9. It never cuts a word or lays one over another: a list scrolls, a title takes a second line.
10. It never sets a second ink on paper but its red, and never its lightest face, Grenze 400, under 14u.
11. It never uses cyan or the lamps' blue, which are his lenses' and the prayer-lamps', nor violet, magenta or saturated teal, which are discord's; nor oxblood or gunmetal, but on him.
12. It never rounds a corner, blurs what is behind it or casts a soft shadow, but for the column, whose shadow lies on the stopped world beside it and thins to nothing.
13. Nothing on it moves without a cause but him and the flames.
14. It never needs the mouse for what the pad cannot do, or the pad for what the keys cannot.
15. The direction's own "Never" line holds here as it does in the world, its list of marks with it.
16. It never leaves an element in the engine's look or the template's: one that has no part yet is a line of [the last section](#not-seen-yet).

## Not seen yet

What the mockup did not show, each with the default its step starts from. A step shows the owner its screen as it lands, and a default they turn down is changed here.

| What | Default | Step |
| --- | --- | --- |
| A card longer than its glass, which is full at two gauges, two bands and three lines | The print gives way first, to 104 px, for two lines more; then the lines scroll between the title and the deeds | 9 |
| Talk, the map and a bark | As the list lays them out | 15, 17, 19 |
| The creator on a pad, which types no name | *Another* gives one | 13d |
| Every other page of the list, but for those that are in the game | As the list lays them out, from these parts | its own |

What a screen file cannot hold, and Rust draws on the UI tree: the tracery, and Step 9's cords with it, which are meshes; a window's light, cut at its fuel's height; where a press goes next when it is not to the nearest; the moves that answer play, a shake, a flash, a slide of words; frames that turn by a clock; and what hangs over a thing or a person in the world. Lists, pictures, the menus' rows, the corners and the opening moves are the files' and the theme's.
