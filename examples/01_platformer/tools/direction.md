# Direction

The house style of 01, a twilight ruin. It comes from [the tools' README](README.md) and the owner's art reviews. Every family keeps to it, and `asset review`'s look judges each round against it.

- **Palette:** every pixel is a symbol in `palette.json`; `.` is transparent.
  - The night palette: cool night masonry, olive turf and foliage, weathered timber, teal water and cyan crystal, against layered blue ridges. Night skies are true black (`■`).
  - Far strips stay dark against the sky, and each material keeps its own ramp. The pine crates (`Л П У`), for example, stand apart from the mine's dark decor.
  - Glow lives in the emissive symbols, and only in seams, runes and gems, so it reads as a glint from afar. The staff's orb glows by its light and halo; its mask is empty.
  - UI and title backgrounds stay near black.
- **Light:** the moon lights from above and the right.
  - `shade` lights a part's top edges and rims its right edges; its left edges and undersides fall into shadow.
  - `grade` shades a rounded body as a dome lit from the top left, in dithered steps.
  - On exposed wall faces the left face is in shadow and the right is moonlit.
  - The chill overlay is white and subtle, frost as white rime with no dark rim. The other statuses keep their own colours, such as poison's green.
- **Outline:**
  - Each part is filled from palette symbols, shaded from its own silhouette, rimmed where it overlaps the parts behind it, and then the whole is outlined once in `o`.
  - Shared pieces stay plain, so that a detail does not repeat across a wall.
- **Proportions:**
  - Creatures are drawn on a joint skeleton, with tapered limbs and the anatomy that names them (horns, eye clusters, jointed legs).
  - The wizard is stylized: a large head, beard and hat on a short body.
  - A carved human figure, such as the statue, is realistic: about 7.5 heads tall, with a neck as wide as most of the head running into sloped shoulders, elbows at the waist, and the weight foot under the pit of the neck.
  - Heads, necks and arms take a shallow `grade` depth (2–3).
- **Scale:**
  - Tiles are 64 px, and actors are drawn on 64 px frames; the wizard is on a 96 px frame. The game draws a sprite from its top left.
  - Particle sprites stay 64 × 64 and render small through the config's scale.
  - Props stand on a surface through the surface check, never at a picked y.
  - Structures (arches, piers, falls) are tiles that join, never sprites scaled up.
