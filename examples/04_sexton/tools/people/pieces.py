"""Heads, hats and masks on the head's point, tools and loads on the hands'. One
picture a facing and a turn.
"""
import exact
from cut import *
from folk import *

HX, HY, HZ = HEAD


class Head(Solid):
    """The head alone on a pose's head bone, in the frame its body has."""

    def __init__(self, pose, facing):
        super().__init__(Bones(pose, facing))
        self.facing = facing

    def skull(self, L, mat='flesh', jaw=1.0, thin=1.0, nose=1.0, ears=True):
        b = 'head'
        g = 'face'
        self.add(L, 'cranium', b, E((0, .15, 38.6), (2.55 * thin, 2.75, 2.8)), mat, ((0, .4, 38.6), 3.3), g, .7)
        self.add(L, 'jaw', b, E((0, 1.2, 36.5), (1.95 * thin * jaw, 1.75, 1.9)), mat, ((0, 1.4, 36.5), 2.5), g, .7)
        self.add(L, 'brow', b, sdf.capsule((-1.25, 2.4, 39.35), (1.25, 2.4, 39.35), .5), mat, ((0, 2.8, 39), 2), g, .35)
        self.add(L, 'nose', b, sdf.cone((0, 2.7, 39.0), (0, 3.3 * exact.raised(nose, .2), 37.65), .32, .48 * nose), mat, ((0, 3.6, 38), 1.6), g, .25)
        for s in SIDES:
            self.add(L, 'cheek', b, sdf.sphere((1.4 * s * thin, 2.0, 37.7), .75), mat, ((1.35 * s, 2.3, 37.5), 1.2), g, .5)
            if ears:
                self.add(L, 'ear', b, E((2.55 * s * thin, .0, 38.0), (.42, .7, .95)), mat, ((2.6 * s, .1, 38), 1.2), g, .2)
        return self

    # ---- four heads
    # ---- what a head wears, traced over a standard head that cuts it
    def bare(self):
        self.skull('under')
        return self

    def cap(self):
        """The stoker's leather cap, brass goggles pushed up on it."""
        L = 'hat'
        dome = E((0, -.15, 39.3), (3.05, 3.15, 2.75))
        def crown(q):
            brim = 39.5 + .16 * q[..., 1] - 1.6 * ramp(-q[..., 1], .2, 1.8) - 1.5 * ramp(np.abs(q[..., 0]), 2.0, 2.8) * ramp(-q[..., 1], -1.4, -.3)
            return np.maximum(dome(q), brim - q[..., 2]) * .85
        self.add(L, 'crown', 'head', crown, 'leather', ((0, .1, 39.2), 3.9))
        self.add(L, 'strap', 'head', lambda q: np.maximum(dome(q) - .16, np.abs(q[..., 2] - 40.25 - .1 * q[..., 1]) - .34) * .9, 'strap', ((0, .1, 40), 3.7))
        for s in SIDES:
            c = (1.1 * s, 2.4, 40.75)
            self.add(L, 'ring', 'head', sdf.cylinder(c, plus(c, (.1 * s, .75, .22)), .98, .18), 'brass', (c, 1.6))
            self.add(L, 'pane', 'head', sdf.cylinder(plus(c, (.05 * s, .4, .1)), plus(c, (.12 * s, .92, .27)), .62, .1), 'glass', (c, 1.5))
        return self

    def mask(self):
        """The stoker's smoke mask: leather, two glass eyes, a brass can."""
        L = 'mask'
        def face(q):
            d = smin(E((0, .4, 38.1), (2.75, 3.0, 2.5))(q), E((0, 1.45, 36.5), (2.05, 1.95, 1.9))(q), .6)
            return np.maximum(d, np.maximum(.9 - q[..., 1], q[..., 2] - 40.15)) * .9
        self.add(L, 'hide', 'head', face, 'leather', ((0, 1.6, 37.6), 3.9))
        for s in SIDES:
            c = (1.15 * s, 2.7, 38.75)
            self.add(L, 'ring', 'head', sdf.cylinder(c, plus(c, (.18 * s, .62, .02)), .95, .18), 'brass', (c, 1.5))
            self.add(L, 'pane', 'head', sdf.cylinder(plus(c, (.05 * s, .3, 0)), plus(c, (.2 * s, .74, .02)), .64, .1), 'glass', (c, 1.4))
        self.add(L, 'can', 'head', sdf.cylinder((0, 2.8, 36.9), (0, 4.3, 36.25), .98, .2), 'dark', ((0, 4, 36.4), 1.8))
        self.add(L, 'grille', 'head', sdf.cylinder((0, 4.0, 36.38), (0, 4.5, 36.17), 1.05, .12), 'brass', ((0, 4.9, 36), 1.1))
        self.add(L, 'band', 'head', lambda q: np.maximum(E((0, .1, 38.4), (2.85, 3.05, 3.1))(q), np.maximum(np.abs(q[..., 2] - 38.5) - .38, q[..., 1] - 1.6)) * .9, 'strap', ((0, 0, 38.4), 3.5))
        return self

    # ---- the Wardens'
    # ---- faces that are no longer faces
    # ---- grafts of the head, in the metal's dye
    def goggles(self):
        """Worn on the eyes: two brass cups and a strap."""
        L = 'mask'
        for s in SIDES:
            c = (1.12 * s, 2.45, 38.75)
            self.add(L, 'ring', 'head', sdf.cylinder(c, plus(c, (.15 * s, .95, .02)), .98, .18), 'brass', (c, 1.6))
            self.add(L, 'pane', 'head', sdf.cylinder(plus(c, (.1 * s, .6, 0)), plus(c, (.17 * s, 1.08, .02)), .66, .1), 'glass', (c, 1.5))
        self.add(L, 'band', 'head', lambda q: np.maximum(E((0, .1, 38.4), (2.85, 3.05, 3.1))(q), np.maximum(np.abs(q[..., 2] - 38.8) - .4, q[..., 1] - 2.2)) * .9, 'strap', ((0, 0, 38.8), 3.5))
        return self


class Held(Solid):
    """A tool in a fist that stands in for every hand: rest terms are the
    forearm's, `up` the way it points."""

    def __init__(self, pose, facing, side=1, dress=True):
        super().__init__(Bones(pose, facing))
        self.side, self.facing = side, facing

    def world(self, name, fn, mat, centre, radius, group=None, blend=0.0):
        """A part set in the person's own frame, not a bone's."""
        face = self.b.face
        self.n += 1
        self.parts.append(Part('tool', f'{name}#{self.n}', lambda p: fn(face.back(p)), mat, group, blend, (face(centre), radius), face.back))

    def grip(self, side=None):
        """The fist's middle in the person's own frame."""
        s = side or self.side
        return self.b.own_at(f'fore{s}', self.b.fist(s))

    def hammer(self):
        """A mender's hammer: a long haft, an iron head with a brass peen."""
        s = self.side
        f = self.b.fist(s)
        haft = (0.0, .86, .5)                                        # across the forearm, forward and up
        a, b = plus(f, times(haft, -1.9)), plus(f, times(haft, 6.2))
        w = f'fore{s}'
        self.add('tool', 'haft', w, sdf.capsule(a, b, .48), 'wood', (mix(a, b, .5), 5.0))
        ax = unit(cross(haft, (1., 0., 0.)))
        h0, h1 = plus(b, times(ax, -1.9)), plus(b, times(ax, 1.6))
        self.add('tool', 'iron', w, sdf.cylinder(h0, h1, 1.25, .25), 'iron', (b, 3.0))
        self.add('tool', 'peen', w, sdf.cylinder(plus(b, times(ax, 1.5)), plus(b, times(ax, 2.5)), .9, .2), 'brass', (plus(b, times(ax, 2)), 1.4))
        return self

    # ---- what both arms hold before the chest, cut by those arms
    def arms(self, sides=SIDES):
        for s in sides:
            for bone, a, b, r0, r1 in ((f'up{s}', SHOULDER[s], ELBOW[s], 2.35, 1.85), (f'fore{s}', ELBOW[s], WRIST[s], 1.75, 1.0)):
                self.add('under', bone, bone, sdf.cone(a, b, r0, r1), 'cloth', (mix(a, b, .5), 6), 'arm%d' % s, .4)
            f = self.b.fist(s)
            self.add('under', 'hand', f'fore{s}', E(f, (1.6, 1.0, 1.3), lay(unit(minus(WRIST[s], ELBOW[s])), (1., 0., 0.))), 'flesh', (f, 2.6), 'arm%d' % s, .3)
        return self

    def middle(self):
        a, b = self.grip(1), self.grip(-1)
        return mix(a, b, .5)

    def cell(self):
        """A cell of the hymn, from the chapel to wherever it is wanted: an iron
        drum in brass hoops, a skull's worth of light behind its glass."""
        x, y, z = self.middle()
        c = (x, y + 1.0, z + 2.2)
        self.world('drum', sdf.cylinder(plus(c, (-4.3, 0, 0)), plus(c, (4.3, 0, 0)), 2.6, .4), 'iron', c, 5.2)
        for k in (-3.3, 3.3):
            self.world('hoop', sdf.cylinder(plus(c, (k - .45, 0, 0)), plus(c, (k + .45, 0, 0)), 2.95, .15), 'brass', plus(c, (k, 0, 0)), 3.1)
        for k in SIDES:
            self.world('boss', sdf.cylinder(plus(c, (4.2 * k, 0, 0)), plus(c, (5.3 * k, 0, 0)), 1.3, .2), 'brass', plus(c, (4.8 * k, 0, 0)), 1.6)
        self.world('casing', cornered(plus(c, (0, .6, 1.9)), (2.2, 1.7, 1.1), .25), 'dark', plus(c, (0, .6, 1.9)), 3.1)
        self.world('pane_', cornered(plus(c, (0, .75, 2.95)), (1.55, 1.05, .2), .08), 'greenlit', plus(c, (0, .75, 2.9)), 2.0)
        self.world('pane_', cornered(plus(c, (0, 2.3, 1.95)), (1.55, .2, .6), .08), 'greenlit', plus(c, (0, 2.3, 1.95)), 1.8)
        self.world('writ', cornered(plus(c, (-2.3, 1.4, 2.2)), (.6, .8, .16), .05), 'paper', plus(c, (-2.3, 1.4, 2.2)), 1.2)
        self.box = (c, (4.3, 2.6, 2.6))
        return self


def octa(r, z, slope=0.0):
    """Eight upright or leaning sides: planes for `hull`."""
    k = math.sqrt(1 + slope * slope)
    return [((math.cos(a) / k, math.sin(a) / k, slope / k), r) for a in (0, math.pi / 4, math.pi / 2, -math.pi / 4, -math.pi / 2)]


def pot(self):
    """A hired blade's helmet: a pressed pot in flats, a stiff rim, a number."""
    L, b = 'hat', 'head'
    self.add(L, 'pot', b, hull((0, -.05, 39.7), octa(2.98, 0, .16) + octa(3.02, 0, .95) + [((0, 0, 1), 2.55), ((0, .28, -.96), .55)]), 'drab', ((0, 0, 40.2), 4.3))
    def rim(q):
        x, y, z = q[..., 0], q[..., 1] + .05, q[..., 2]
        r = np.maximum(np.maximum(np.abs(x), np.abs(y)), (np.abs(x) + np.abs(y)) * .7071)
        sag = 39.55 - .42 * (r - 2.8) - .34 * np.maximum(-y - .4, 0)
        return np.maximum(np.maximum(np.abs(z - sag) - .26, r - 4.15), 2.5 - r) * .8
    self.add(L, 'rim', b, rim, 'drab', ((0, 0, 38.9), 5.0))
    self.add(L, 'ridge_', b, cornered((0, -.1, 42.2), (.42, 2.0, .32), .03), 'drab', ((0, -.1, 42.2), 2.1))
    for s in SIDES:
        self.add(L, 'chin', b, sdf.capsule((2.75 * s, .5, 38.7), (1.5 * s, 1.9, 35.3), .22), 'strap', ((2.2 * s, 1.2, 37), 2.3))
    return self


Head.pot = pot
