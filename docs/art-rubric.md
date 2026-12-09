# Art rubric

The owner's recorded verdicts on generated art, written as rules and grouped. Each rule names the review it came from as `<review> r<round>`. A review is a folder `perf-runs/<date>-<review>-review/`; these folders are machine-local and are not in the repository.

`asset review` copies this file into each round's folder as `rubric.md`, and the game's `tools/direction.md` as `direction.md`. A look judges each item against these rules, its family's brief and the direction file.

These rules apply to every game. A game's own palette, light and scale belong in its direction file, not here.

## Reads as

- A piece reads as its name at 1x. A missile is a rocket (nose cone, fins, a plume), not a ball of flame (e01h r1).
- A carved figure on masonry takes its own material and a mount (a corbel, a cast shadow), so it stands out from the wall behind it (e01k r1).
- Falling water reads as one curtain with a lip, streaks and a plunge. Overlapping columns of sprites read as broken (e01d r3).
- A lasting change of state, such as armour stripped away, gets frames of its own, never a tint (e01flask r1).
- Check how a detail reads before the sheet:
  - glowing cracks read as worms (e01d);
  - a row of dotted arches reads as barbed wire (e01hollow-cave r2);
  - stacked chevrons read as a pine tree, and a bird over a clasp as a face (e01tomes).

## Anatomy

- Draw a creature on a joint skeleton before its details: a thick neck into the skull, shoulders, elbows, knees, hands, feet and tapered limbs. A hump, a stub neck or a round body reads as a placeholder (e01c r1–r2).
- Give a creature the anatomy that names it, such as horns, jointed legs, extra eyes or red eyes (e01c r1–r2).
- A stylized character keeps the proportions its game's direction file sets. Draw a realistic human figure, such as a statue, on a skeleton about 7.5 heads tall:
  - a neck as wide as most of the head, running into sloped shoulders;
  - the elbows at the waist;
  - the weight foot under the pit of the neck.
  Add drapery and props after the skeleton, and keep them clear of the head (e01hollow-aqueduct r2–r3).

## Structures and tiles

- Give a structure tiles of its own: arches, piers, broken ends and falls built as tiles that join, never as sprites scaled up (e01d r3).
- Draw several variants of each tile family, with edges that every variant shares so that any two join (e01d r1).
- Keep a piece that every variant shares plain, or its detail repeats down the wall (e01d r5).
- A support must look able to carry its load at play zoom. A broken end sits over its pier or the haunch beside it, never out over an arch's thin crown (e01k r2).
- Cut a break along a ragged profile, never square, and vary its repeats. Water leaves from the furthest broken edge, and nothing runs flat past it (e01k r1).
- Draw a large structure, such as a pillar from floor to roof, whole as a background piece. Stacked tiles read as bars (e01hollow-cave r1).
- Rock in flat, slab-like facets crossed by bedding ledges reads as cliff. Courses of blocks read as brickwork, and small rounded cells read as cobbles (e01d r4).
- Metal on the faces of natural rock reads as a mine. Walls of identical plates read as a flat sheet (e01d r5).
- Far strips stay darker than the play space, and a night sky is true black (e01d r3).

## Effects and overlays

- A chill overlay is white, frosty and subtle: no contrasting colour and no dark rim (e01j r1). The rule is chill's alone. Other statuses keep their own colour: poison's green drew no note (e01flask).
- Judge a veil over the screen, such as a hurt edge, in the game. It blends in linear light, so a faint edge reads heavier there than in its sRGB preview (e01sfx r1).
- Draw a spell's effect as animated sprites: a flare, puffs that grow and cool as they fly, a splash where they hit and a core beam. Particles are only accents; particle-only sprays were rejected twice (e01h r1–r3).
- Mark every hit with particles at the contact, so the player knows it landed (e01h r1).
- Particles draw under sprites, so sparks show only once they clear the body (e01sfx).
- Drive a change through a large body, such as freezing or melting, as one continuous front from the top down, never in layers tile by tile (e01k r1).
- Give a status's moment of change a material story, such as a melt that sags, drips and pools, charged with what caused it (e01flask r1–r2).
- Each element reads as itself:
  - shock as forked arcs (e01sfx r1);
  - ice as frosty, white and cube-like, with icy particles (e01c r1–r2);
  - fire with embers (e01c r2).
- Fit an overlay to its own body's hurtbox, never one square per size class (e01c r2).
- Mist and heat are thin animated wisps with a ragged top, never a static smudge (e01hollow-cave r2).

## UI

- UI and title backgrounds are near black, with one vivid accent (e01h r1).
- A bar shows its fill as a material, such as a liquid that moves, and HUD pieces stay small (e01h r1).
- An icon draws its object, such as a pistol, with ammunition as cartridges. An item that is not a spell sits apart from the spells, with its own gap and divider (e01h r1).
- Dark reds read dimly as text over a night sky (e01b).

## Materials

- Give each material the texture that names it: rust along seams and rivets, warts, moss (e01c r1).
- A creature's colours follow where it lives: a night flier is near black (e01c r2).
- Glow comes from the emissive palette entries alone, so caps and lava glow without being lights (e01d).
- Lava reads as molten with a glowing skin, dark crust rafts and meandering veins. Swirl blobs read as polka dots (e01d r5).

## Props

- A prop stands on a surface or hangs from something, placed by a surface check and never at a picked height. Supports reach the floor, and a chain hangs from a beam (e01d r3).
- Each place has its own scenery: rocks, foliage, vines (e01d r4–r5).
- Vary repeated props in shape and size (e01hollow-cave r1).
- A prop that reads as something else goes. A ring of stones round a small pool reads as a fire pit; draw the pool as lava in a cooled lip (e01hollow-cave r2).
- Keep a prop's silhouette whole, with only a small break, so it reads as its object. An amphora has a long neck, two handles, a shoulder and a toe (e01hollow-aqueduct r1–r3).
- Ragged edges placed against tile edges float props. Check that each prop stands (e01k).

## Motion

- A death ends on the ground: struck, reeling, falling, landing with dust and coming to rest (e01h r1–r2).
- Show motion as loops played in the game, not as stills alone (e01h r3).
- Animate what lives: lava's veins drift, its crust forms and its bubbles burst (e01hollow-cave r2).

## Sound

- A sound follows its effect. When an effect's look changes, its sound changes with it (e01flask r2).
- No review has yet noted a sound. 21 were accepted as drawn (e01foes, e01tomes, e01hollow-cave, e01sfx).
