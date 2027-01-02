"""The cluster of lenses, as it was first drawn: a flat plate of black iron where a face was, one great lens and two small, a square mouthpiece of brass with two hoses. Its corners are
cut off and its cheeks draw in toward the mouthpiece, so that it is a mask and no box, and the topmost lens is red. Its parts keep their first names, so that the first marks fall on them."""
import exact
from hook import *
from lib_hats import settled
from cut import *

O = (0, .5, 38.0)
SIDE, TOP = 2.86, 2.95                                                    # how far out from O the plate goes: to the sides, and up
# (x, z, y, half width, its light). The two small ones sit a texel lower than they first did, and the red one a texel nearer the nose: where it was, a cowl's edge hid it
LENSES = ((-1.0, 38.75, 2.70, 1.2, 'greenlit'), (1.011, 39.09, 2.50, .72, 'redlit'), (1.45, 37.66, 2.45, .60, 'greenlit'))


def corner(n, off):
    """A plane that cuts a corner off the plate: `n` its way out, through the place `off` from O (to the side, ahead, up)."""
    n = unit(n)
    return n, sum(a * b for a, b in zip(n, off))


PLATE = hull(O, [((.34, .94, .06), 2.62), ((.80, .60, 0), 2.92), ((1, 0, 0), SIDE), ((.1, .55, .83), 3.15), ((0, 0, 1), TOP), ((.40, .50, -.77), 3.05), ((0, .45, -.89), 3.15), ((0, -1, 0), -.1),
                 corner((1, .25, 1), (SIDE - .46, .1, TOP)), corner((1, 0, -.30), (SIDE, 0, -.5)), corner((1, 0, -1.1), (1.45, 0, -3.35))])


@draws(Head, 'oculi')
def oculi(self):
    self.parts = [p for p in self.parts if 'nose' not in p.name]          # their own nose does not come through it
    if self.b.pose.nod > .5 and self.facing in ('ne', 'n'):               # seen from behind, what hangs from a bowed face is beyond the shoulders
        self.parts += [setattr(p, 'layer', 'under') or p for p in Person(self.b.pose, self.facing).core().parts]
    L, b = 'mask', 'head'
    self.add(L, 'faceplate', b, PLATE, 'dark', ((0, 1.5, 37.8), 4.2))
    for x, z, y, r, light in LENSES:
        c, v = (x, y, z), unit((.13 * x, 1.0, .10 * (z - 38.5)))
        self.add(L, 'ring', b, sdf.cylinder(plus(c, times(v, -.3)), plus(c, times(v, .75)), r, .05), 'dark', (c, r + .9))
        self.add(L, 'oc_red' if light == 'redlit' else 'pane_', b, sdf.cylinder(plus(c, times(v, .3)), plus(c, times(v, .98)), r * .72, .1), light, (plus(c, times(v, .7)), r + .3))
    self.add(L, 'muzzle', b, beam((0, 2.0, 36.5), (0, 3.7, 35.9), 1.3, 1.05), 'iron', ((0, 2.9, 36.1), 2.3))
    self.add(L, 'grille', b, beam((0, 3.6, 35.92), (0, 4.2, 35.7), .78), 'brass', ((0, 4.0, 35.8), 1.2))
    for s in SIDES:
        self.add(L, 'nozzle', b, sdf.capsule((1.0 * s, 3.4, 36.0), (1.65 * s, 4.1, 34.9), .5), 'rubber', ((1.3 * s, 3.8, 35.4), 1.4))
    return self


@paints('oc_red')
def _(P):
    on = P.on('oc_red')
    x, z = P.x - LENSES[1][0], P.z - LENSES[1][1]
    P.place[on] = np.where(exact.hypot(x + .02, z + .06) < .27, 2.9, 2.1)[on]                  # red glass, lit from within


@ends('oculi')
def _(E):
    settled(E)                                                             # the first marks left single texels of a colour all over the plate
