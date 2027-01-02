"""An iron jaw in place of the wearer's own and no larger than it: a square chin, a row of barred teeth that shuts under the upper lip, and an arm up either side to a flat bolt before the
ear. The nose, the lip and the cheeks are the wearer's."""
import exact
from hook import *
from cut import hull
from lib_iron import *

made(ja_iron=M(METAL, .9, 3.9, .06, 1.5, gloss=.8), ja_bolt=M(METAL, 2.2, 5.0, .04, 2.0, gloss=.9))
# half its outline: (round the head, height). Up at the teeth, down along the cheek, up again to the ear
HALF = [(0, 36.52), (1.30, 36.50), (1.60, 36.12), (2.35, 36.15), (2.85, 36.65), (3.00, 37.55), (3.95, 37.55), (4.05, 36.35), (3.45, 35.40), (2.45, 34.75), (1.2, 34.2), (0, 34.2)]
EDGE = HALF + [(-u, z) for u, z in HALF[-2:0:-1]]
BOLT = (3.42, 37.20)
MOUTH, BITE = 1.22, (35.60, 36.60)                                                  # half as wide as the teeth, from where up to where


@draws(Head, 'jaw')
def jaw(self):
    under_skull(self)
    L, b = 'jaw', 'head'
    skin = panel(EDGE, .24)
    chin = hull((0, 1.2, 35.55), [((0, 1, .05), 1.92), ((.66, .75, .05), 2.10), ((1, 0, .04), 1.92), ((0, .55, -.83), 1.55), ((0, .1, -1), 1.08), ((0, -.2, 1), .45), ((0, -1, 0), .3)])
    self.add(L, 'ja_plate', b, lambda q: smin(skin(q), chin(q), .22) * .95, 'ja_iron', ((0, .9, 35.9), 3.6))
    for s in SIDES:
        c, v = at_skull(BOLT[0] * s, BOLT[1], .1), way_skull(BOLT[0] * s, BOLT[1])
        self.add(L, 'ja_bolt', b, sdf.cylinder(c, plus(c, times(v, .34)), .62, .06), 'ja_bolt', (c, .9))
    return self


@paints('ja_plate')
def _(P):
    on = P.on('ja_plate')
    any_, lit_ = MK.rims(P.frame.part, on)
    out_, in_ = MK.facets(P.frame, on)
    P.light(out_, 1.3)
    P.light(lit_ & ~out_, 1.5 if P.frame.view == 'e' else .9)
    P.light(on & (P.frame.view in ('e', 'ne')) & (P.frame.turn != 'lying'), .9)              # its side is toward us, and away from the light
    P.dark((any_ & ~lit_ & ~out_) | in_, .8)
    u = np.abs(round_(P.r))
    P.dark(on & (np.abs(u - 1.86) < .15), 1.6)                                          # the seam where the cheek's arm is let into the chin
    P.as_(on & ~any_ & ~out_ & (u > 1.9) & (P.fbm(.5, 21) > .63), 'ir_rust')


RIVETS = ((1.45, 35.15), (2.45, 35.55))


def teeth(E):
    """Upright bars, a texel each and a texel apart, whichever way the mouth is turned."""
    fr = E.frame
    r, m = fr.rest, where_is(E, 'ja_plate') & fr.hit
    m &= (np.abs(r[..., 0]) < (1.72 if E.facing == 'e' and E.name != 'lying' else MOUTH)) & (r[..., 2] > BITE[0]) & (r[..., 2] < BITE[1]) & (r[..., 1] > .9)
    ys, xs = np.nonzero(m)
    side = E.name == 'lying' and E.facing in ('e', 'w')
    if len(xs) < 6 or np.ptp(xs if side else ys) < 2:                                   # seen from above or from below: no bar is two texels long
        return
    at = ys if side else xs
    lo, hi = at.min(), at.max()
    for y, x, a in zip(ys, xs, at):
        z, slot = r[y, x, 2], ((hi - a) % 2 == 1 if E.facing == 'e' else (a - lo) % 2 == 0)
        E.put(x, y, OUT_ if slot else M4 if z < 36.05 and E.name == 'up' else M5)


def no_specks(E):
    """A texel unlike all round it that `tidy` could not settle is ink."""
    c = np.where(E.img[..., 3] > 0, exact.by(E.img[..., :3].astype(np.int32), (65536, 256, 1)), -1)
    q = np.pad(c, 1, constant_values=-1)
    alike = np.zeros(c.shape, bool)
    for dy, dx in ((a, b) for a in (0, 1, 2) for b in (0, 1, 2) if (a, b) != (1, 1)):
        alike |= q[dy:dy + c.shape[0], dx:dx + c.shape[1]] == c
    E.img[(c >= 0) & ~alike & ~E.glow, :3] = [int(OUT_[i:i + 2], 16) for i in (1, 3, 5)]


@ends('jaw')
def _(E):
    teeth(E)
    for s in SIDES:
        for u, z in RIVETS:
            stamp(E, 'head', at_skull(u * s, z, .45), (math.sin(u * s / 2.62), math.cos(u / 2.62), 0), ('b', 'k'), least=.35, slack=1.2)
        stamp(E, 'head', at_skull(BOLT[0] * s, BOLT[1], .45), way_skull(BOLT[0] * s, BOLT[1]), ('.a.', 'akc', '.c.'), least=.5, slack=1.0)
    tidy(E)
    no_specks(E)
    no_lumps(E)
