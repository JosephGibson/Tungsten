"""The clergy's cowl: a crown like a gothic arch, creased from the brow to a point that falls behind, a lancet mouth shod in a gilt band of small
arches, darkness inside, and two heavy rolls of its cloth laid round the neck."""
import exact
from lib_cloth import *
THROAT = (1.2, 33.4)


def mouth(q):
    """Inside its opening: a lancet."""
    x, y, z = np.abs(q[..., 0]), q[..., 1], q[..., 2]
    arch = np.where(z > 37.2, exact.hypot(x + 1.25, z - 37.2) - 3.80, np.maximum(x - 2.55, 34.3 - z))
    return np.maximum(arch, .5 - y)


def front(z):
    """How far ahead its edge is at height `z`."""
    x = np.where(z > 37.2, np.sqrt(np.maximum(exact.sq(3.80) - exact.sq(z - 37.2), 0)) - 1.25, 2.55)
    return 1.17 * np.sqrt(np.maximum(exact.sq(4.32) - exact.sq(np.maximum(x, 0) + 1.15) - exact.sq((z - 38.0) / 1.06), .3))


def round_mouth(q):
    """How far along its edge from the point of the arch, the same down both sides."""
    x, z = np.abs(q[..., 0]), q[..., 2]
    return np.where(z > 37.2, (exact.angle(x + 1.25, z - 37.2) - .32) * 3.8, (37.2 - z) + (np.pi / 2 - .32) * 3.8)


def head_(q):
    x, y, z = np.abs(q[..., 0]) + 1.15, (q[..., 1] + .05) / 1.17, (q[..., 2] - 38.0) / 1.06
    d = np.sqrt(x * x + y * y + z * z) - 4.32
    d = smin(d, sdf.cone((0, -2.3, 40.9), (0, -5.1, 39.3), 1.55, .62)(q), 1.2)
    d = smin(d, sdf.cone((0, -2.4, 40.0), (0, -3.6, 36.4), 1.9, 1.35)(q), 1.4)
    return smin(d, sdf.cone((0, -.8, 36.8), (0, -.6, 33.2), 2.85, 2.95)(q), 1.0)


def folds_(q):
    g, k = drawn_in(q, THROAT, 4.6, .12)
    r = exact.hypot(q[..., 1] - THROAT[0], q[..., 2] - THROAT[1])
    return g, k * ramp(r, 1.2, 2.6) * ramp(r, 9.4, 6.0) * ramp(np.abs(q[..., 0]), .3, 1.3)


def roll_(q, i):
    """One of the two rolls round the neck, lower before than behind."""
    u = exact.angle(-q[..., 0], q[..., 1] + .55)
    b = (1 - exact.cos(u)) / 2
    g, k = pleat(u - .5 * (q[..., 2] - 33.5), 5, .8 + 1.7 * i, .5)                # its folds run aslant round it
    r, z0 = 2.60 + .95 * i + .25 * b, 34.55 - 1.42 * i + .55 * b + .20 * exact.sin(2 * u + 1.4 * i)
    return exact.hypot(exact.hypot(q[..., 0], q[..., 1] + .55) - r, (q[..., 2] - z0) * .92) - (.70 + .16 * i) + .16 * k * (1 - g), u, g


@draws(Head, 'cowl')
def cowl(self):
    me = Person(self.b.pose, self.facing)
    under_all(self, me)
    L = 'hat'

    def whole(q):
        g, k = folds_(q)
        return head_(q) + np.minimum(.52 * k * (1 - g), .36)
    self.add(L, 'cw_shell', 'head', lambda p: (lambda q: np.maximum(np.maximum(whole(q), -mouth(q)), 33.6 - q[..., 2]) * .75)(between(self, p)), 'cloth', ((0, -.7, 38.2), 7.0), free=True)
    self.add(L, 'cw_band', 'head', lambda p: (lambda q: np.maximum(np.maximum(np.abs(mouth(q) - .32) - .37, head_(q) - .20), np.maximum(34.6 - q[..., 2], front(q[..., 2]) - 1.05 - q[..., 1])) * .6)(between(self, p)), 'cloth', ((0, 2.0, 37.6), 5.2), free=True)
    self.add(L, 'cw_dark', 'head', sdf.without(E((0, -.5, 38.1), (2.75, 3.0, 3.5)), lambda q: mouth(q) + .1), 'cloth', ((0, -.5, 38.1), 3.8))
    self.add(L, 'cw_shade', 'head', lambda q: np.maximum(np.maximum(np.abs(mouth(q) + .50) - .52, np.abs(q[..., 1] - front(q[..., 2]) + .42) - .26), 38.9 + .5 * np.abs(q[..., 0]) - q[..., 2]) * .6, 'cloth', ((0, 3.0, 39.9), 2.8))      # what it shades: the brow
    for i in (0, 1):
        self.add(L, f'cw_roll{i}', 'chest', lambda q, i=i: roll_(q, i)[0] * .8, 'cloth', ((0, -.5, 34.0 - i), 4.8))
    return self


@draws(Head, 'cowl_band')
def cowl_band(self):
    """The gilt band alone: its cowl's dye would colour it."""
    cowl(self)
    for q in self.parts:
        if q.layer != 'hat':
            continue
        if q.name.startswith('cw_band'):
            q.layer, q.mat = 'cowl_band', 'gilt'
            q.name = q.name.replace('cw_band', 'cw_gilt')
            FIELD[q.name] = {'a': lambda p: round_mouth(between(self, p))}
        else:
            q.layer = 'under'
    return self


adds('eyes', 'cowl_band', cut=('under',))


@ends('cowl_band')
def _(E):
    """No speck of it past the cloth, and nothing from behind."""
    lab, n = marks.pieces_of(E.img[..., 3] > 0)
    off = (lab > 0) & ((n[lab] < 9) | (E.facing == 'n'))
    E.img[off], E.nrm[off] = 0, 0
    # an arcade of small arches round it: a dark opening to every pier, a rim of gilt left before and behind
    fr = E.frame
    for i, full in enumerate(fr.names):
        if not full.startswith('cw_gilt'):
            continue
        own = (fr.part == i) & fr.hit & (E.img[..., 3] > 0)
        if own.any():
            a = np.full(own.shape, -1.0)
            a[own] = FIELD[full]['a'](fr.point[own])
            q = np.pad(own, 1)
            in_ = own & q[1:-1, :-2] & q[1:-1, 2:] & (q[:-2, 1:-1] | (a > 5)) & (q[2:, 1:-1] | (a > 5))
            for y, x in np.argwhere(in_ & (np.mod(a, 1.12) < .46)):
                E.put(x, y, look.GILT[1])


@paints('cw_shell', 'cw_dark', 'cw_shade', 'cw_band', 'cw_gilt', 'cw_roll0', 'cw_roll1')
def _(P):
    s, b = P.on('cw_shell'), P.on('cw_band')
    P.shift += np.where(s, (P.fbm(.35, 3) - .5) * .35, 0)
    P.dark(P.on('cw_dark', 'cw_shade'), 3.6)
    m = mouth(P.r)
    g, k = folds_(P.r)
    P.dark(s & (g < .20) & (k > .30), 1.2)
    P.light(s & (g > .90) & (k > .45), .5)
    P.light(s & (P.x > .02) & (P.x < .34) & (P.z > 38.0), .8)                   # the crease, from the brow over the point and down
    P.dark(s & (P.x <= .02) & (P.x > -.30) & (P.z > 38.0), 1.1)
    P.dark(s & (m > .69) & (m < 1.02) & (P.y > .5), 1.4)                        # the band stands off the cloth
    g_ = P.on('cw_gilt')
    P.dark(g_, 1.0 + .9 * (P.fbm(.8, 31) > .54))                                # old gilt, dull, and sooted where hands and candles have been
    P.dark(b, 1.0)
    for i in (0, 1):
        r = P.on(f'cw_roll{i}')
        _, u, g = roll_(P.r, i)
        P.dark(r & (g < .10), .9)
        P.light(r & (g > .92), .35)
