"""A beard let grow and parted in two at the chin: each half hangs to the collar in a point, tied near its end with a ring."""
import exact
from lib_hair import *

LONG_ = {1: 4.75, -1: 5.15}                                                # one half is the longer
TIP = 1.45                                                                 # what hangs below the ring


def fork_c(q):
    return exact.angle(q[..., 0], q[..., 1] + .4) * 2.9 + 20


def cheeks(q):
    """On the cheeks and over the lip, thicker to the chin, and open where it parts below it."""
    a, x, z = far(q), np.abs(q[..., 0]), q[..., 2]
    g, k = locks(fork_c(q), 1.05)
    d = JAW(q) - .16 - .34 * ramp(z, 36.8, 35.4) * ramp(a, 1.1, .6) - .10 * (g - .6)
    low = 34.55 - .5 * ramp(x, .1, .6) + .3 * hash_(k, 2.0) + .7 * ramp(x, 1.4, 1.9)
    return np.maximum(np.maximum(d, (z - cheek(a) - .12) * .8), np.maximum(-mouth(q) * .45, np.maximum(a - 1.22, low - z))) * .85


def tail(self, s):
    """One half: from the chin down by its own weight, out from the other; on somebody lying the two fall unevenly along the breast."""
    b = self.b
    clear_ = 0 if laid(self) or b.pose.nod > .5 else .35                         # standing, off the breast by a texel, or from the chin to the ring there is only ink
    root = [('head', (.50 * s, 2.00 + .3 * clear_, 35.8)), ('head', (.80 * s, 2.45 + clear_, 34.9))]
    if laid(self):
        down = ((.95, 2.90, 33.6), (1.15, 2.90, 32.0), (1.55, 2.95, 30.2)) if s > 0 else ((.62, 2.95, 33.6), (.30, 3.00, 32.0), (.10, 3.10, 30.0))
    elif b.pose.nod > .5:
        down = (.95, 2.90, 32.1), (1.14, 2.88, 30.7), (1.36, 3.05, 29.1)
    else:
        down = (1.02, 3.05, 33.7), (1.24, 3.10, 32.3), (1.48, 3.30, 30.7)
    way = root + [('chest', (x * s, y, z)) for x, y, z in down]
    return Line([b.at(o, p) for o, p in way], [exact.by(np.array(b.seg[o].m), np.array((0, 1.0, 0))) for o, _ in way])


@draws(Person, 'beard_forked')
def forked(self):
    under_head(self, core=True)
    self.add('beard_forked', 'bf_cheek', 'head', cheeks, 'strand', ((0, 1.4, 35.9), 3.3), 'f', .25)
    for s in SIDES:
        self.add('beard_forked', 'bf_lip', 'head', sdf.cone((.14 * s, S.front(.14, 36.88) + .04, 36.88), (1.14 * s, S.front(1.1, 36.25) + .06, 36.15), .32, .24), 'strand', ((.6 * s, 2.7, 36.5), 1.1), 'f', .1)
    self.b.fork = {}
    for s in SIDES:
        L = tail(self, s)
        end = min(LONG_[s] + .5 * laid(self), L.long)
        ring = end - TIP
        self.b.fork[s] = ring

        def body(p, L=L, end=end, ring=ring):
            q = L.at(p)
            t = np.clip(q[0] / ring, 0, 1)
            u = np.clip((q[0] - ring) / TIP, 0, 1)
            r = np.where(q[0] < ring, .60 - .24 * exact.raised(t, 1.3), .36 + .16 * exact.sin(np.pi * np.clip(u * 1.5, 0, 1)) - .20 * exact.sq(u))
            return (np.sqrt(exact.sq(q[1]) + exact.sq(q[2] / .85) + exact.sq(q[3])) - r) * .75

        def hoop(p, L=L, ring=ring):
            q = L.at(p)
            return np.maximum(exact.hypot(q[1], q[2] / .9) - .50, np.abs(q[0] - ring) - .30) * .85
        hung(self, 'beard_forked', 'bf_tail', body, L, 1.0, group='f', blend=.25)
        hung(self, 'beard_forked', 'bf_ring', hoop, L, 1.0)
    return self


joined('bf_cheek', 'bf_lip', 'bf_tail')
joined('bf_ring', 'bf_tail')
adds('beard', 'beard_forked')
listing.NEEDS_CHEST.append('beard_forked')


@paints('bf_cheek', 'bf_lip')
def _(P):
    strands(P, ('bf_cheek', 'bf_lip'), fork_c, wide=1.05, base=1.15, span=2.7, gloss=.0, rough=.75)


@paints('bf_tail', 'bf_ring')
def _(P):
    """Each half turned once or twice on itself; the ring bright above and dark below."""
    t, h = P.on('bf_tail'), P.on('bf_ring')
    s, side = P.field('s'), P.field('side')
    L = day(P)
    p = 1.75 + 2.2 * L - 1.2 * (np.mod(s / 1.35 + side * .85, 1) < .26)
    P.place[t] = np.clip(p, 1.0, 4)[t]
    ring = np.where(P.x > 0, P.frame.bones.fork[1], P.frame.bones.fork[-1])
    P.dark(t & (np.abs(s - ring + .48) < .17), 2.5)                                          # where it is drawn in, above the ring
    P.dark(t & (np.abs(s - ring - .46) < .17), 1.2)
    P.place[h] = np.where(s < ring, 4, 2.4)[h]


@ends('beard_forked')
def _(E):
    bare(E, 2, 1)
    tidy(E, 5)


part_of('hang_forked', forked, 'beard_forked', 'bf_cheek', 'bf_lip', kind='beard')        # out over a hood's roll, both halves whole
metal_of('bound_forked', forked, 'beard_forked', 'brass', 'bf_ring')                   # its rings, brass on any hair
metal_of('bound_hung', forked, 'beard_forked', 'brass', 'bf_ring')                     # and once more over a hood, where the beard hangs out: each picture is drawn once on anybody
