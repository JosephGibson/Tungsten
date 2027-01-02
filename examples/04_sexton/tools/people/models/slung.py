"""A meal sack as people carry one: slung over the right shoulder, its twisted neck in the fist before the chest, the weight of it down the back. It slumps
to its foot, creased from the neck, the parish's sign burnt on it, a patch sewn on, a corner that has been wet."""
import exact
from lib_load import *
made(sl_cloth=M(HESSIAN, .7, 5.0, .05, 1.5), sl_neck=M(HESSIAN, 1.0, 5.2, .05, 1.5), sl_cord=M(look.LINEN, 3.2, 5.0, .0, 2.0), sl_wet=M(HESSIAN, .2, 3.4, .05, 1.5))
MID = (4.2, -6.5, 26.6)                                                             # the middle of it, a person's own right, ahead and up
RIM = (5.0, -2.5, 33.2)                                                            # where it is gathered, behind the top of the shoulder
OVER = (4.8, 1.2, 34.3)                                                            # the neck where it lies on the shoulder


@draws(Held, 'slung')
def slung(self):
    o = self.load = Load(self, MID)
    at = lambda p: tuple(np.array(p) - MID)
    f = self.grip(1)
    rim, over, fist = at(RIM), at(OVER), at(f)
    tail = (fist[0] - .5, fist[1] + 1.3, fist[2] - 2.5)

    def bag(u, v, w):
        q = np.stack([u, v, w], -1)
        body = E((0, 0, -.6), (4.5, 3.5, 4.9))(q)
        foot = np.maximum(E((-.3, -.3, -3.5), (4.45, 3.75, 3.0))(q), -5.7 - w)       # the meal has run down into it, and it hangs blunt
        lug = np.minimum(sdf.sphere((-3.5, -.1, -5.0), .95)(q), np.minimum(sdf.sphere((3.2, -.4, -5.1), .95)(q), sdf.sphere((-.2, -2.9, -4.9), .9)(q)))      # its two corners stand out
        neck = sdf.cone((.9, .8, 3.0), rim, 3.0, 1.15)(q)
        a = exact.angle(u - .3 * w, -(v + .4))
        up = np.clip((w + 1.5) / 6.5, 0, 1)
        return smin(smin(smin(body, foot, .9), lug, .8), neck, 1.6) + .26 * exact.raised(up, 1.3) * exact.cos(9 * a + 1.2 * exact.sin(2 * a)) + .08 * exact.sin(3 * a + w)
    self.bag = bag
    o.part('sl_cloth', lambda u, v, w: bag(u, v, w) * .8, 'sl_cloth', (.6, .3, 0), 8.0, 'sl', .5)

    def twist(u, v, w):
        q = np.stack([u, v, w], -1)
        a = sdf.cone(rim, over, 1.15, .62)(q)
        b = sdf.cone(over, fist, .62, .5)(q)
        t = exact.by(q - np.array(rim), np.array(unit(minus(fist, rim))))
        return smin(a, b, .5) + .10 * exact.sin(2.6 * t + 2 * exact.angle(u - over[0], w - over[2]))
    o.part('sl_neck', lambda u, v, w: twist(u, v, w) * .8, 'sl_neck', tuple((np.array(rim) + fist) / 2), 5.6, 'sl', .5)

    def mouth(u, v, w):                                                             # what is left over below the fist, its ragged mouth open
        q = np.stack([u, v, w], -1)
        ax = np.array(unit(minus(tail, fist)))
        t = exact.by(q - np.array(fist), ax)
        r = ln(q - np.array(fist) - t[..., None] * ax)
        a = exact.angle(q[..., 0] - fist[0], q[..., 1] - fist[1])
        k = np.clip(t / 2.7, 0, 1)
        return np.maximum(np.maximum(r - .5 - .8 * k - .2 * k * exact.cos(6 * a), t - 2.2 - .35 * exact.sin(5 * a)), .2 - t) * .7
    o.part('sl_mouth', mouth, 'sl_neck', tuple((np.array(fist) + tail) / 2), 2.6)
    o.part('sl_cord', lambda u, v, w: np.maximum(ln(np.stack([u - rim[0], v - rim[1], w - rim[2]], -1) - (0, .35, .15)) - 1.62, np.abs((v - rim[1]) * .75 + (w - rim[2]) * .5 - .2) - .40) * .9, 'sl_cord', rim, 2.0)
    tie = tuple(np.array(fist) + .30 * (np.array(over) - np.array(fist)))
    along_ = np.array(unit(minus(over, fist)))
    o.part('sl_tie', lambda u, v, w: (lambda q, t: np.maximum(ln(q - t[..., None] * along_) - .95, np.abs(t) - .42) * .9)(np.stack([u - tie[0], v - tie[1], w - tie[2]], -1), exact.by(np.stack([u - tie[0], v - tie[1], w - tie[2]], -1), along_)), 'sl_cord', tie, 1.4)
    return self


@paints('sl_cloth')
def _(P):
    u, v, w, m = P.field('u'), P.field('v'), P.field('w'), P.on('sl_cloth')
    q, a = np.stack([u, v, w], -1), exact.angle(u - .3 * w, -(v + .4))
    f = exact.cos(9 * a + 1.2 * exact.sin(2 * a))
    deep = -.6 + 2.6 * P.noise(np.stack([a * 1.4, 0 * u, 0 * u], -1), 1.0, 8)         # how far down each fold runs
    P.dark(m & (f > .62) & (w > deep), 1.4)
    P.light(m & (f < -.5) & (w > deep + .4), .9)
    P.dark(m & (w < -4.3 + .9 * P.noise(q, .8, 3)), 1.0)                            # where it has stood
    P.as_(m & (P.noise(q, .5, 17) > .80), 'sl_wet')
    P.dark(m & (np.abs(u + 2.9 + .12 * w) < .2) & (w < 2.4), 1.3)                    # its seam, sewn with a coarse thread
    P.light(m & (np.abs(u + 2.55 + .12 * w) < .18) & (w < 2.4) & (np.mod(w, 1.0) < .5), 1.0)


@paints('sl_neck', 'sl_mouth')
def _(P):
    m, w = P.on('sl_neck'), P.on('sl_mouth')
    u, v, h = P.field('u'), P.field('v'), P.field('w')
    P.dark(m & (exact.sin(2.6 * (v * .9 - h * .3) + 1.4 * u) > .62), 1.0)                # it is twisted
    P.dark(w & (P.fbm(.9, 6) > .60), 1.3)


@ends('slung')
def _(E):
    T, s = Lay(E), E.s
    o = s.load
    rows = BURNT.get(11)

    def on(turn, w, rows_, legend, slack=.9):
        a = math.radians(turn)
        d, r = np.array((math.sin(a), -math.cos(a))), np.linspace(8, .3, 400)
        k = r[int(np.argmax(s.bag(d[0] * r, d[1] * r, np.full_like(r, w)) <= 0))]
        P = o.at(d[0] * k, d[1] * k, w)
        if float(exact.by(o.way(d[0], d[1], 0), TOWARD_)) < .3:
            return
        x, y = T.at(P)
        if 0 <= int(y) < T.h and 0 <= int(x) < T.w and T.near[int(y), int(x)] < exact.by(P, TOWARD_) + slack:
            slant(E, (x, y), rows_, legend)
    if E.facing in ('n', 'ne'):
        on(4 if E.facing == 'n' else 14, -1.6, rows, dict(k=S1))
        on(-46 if E.facing == 'n' else -30, -3.6, PATCH5, PATCHES)
    elif E.facing == 'e':
        on(74, -2.0, PATCH5, PATCHES)


PATCH5 = ('.t..t.', 'thhmm.', '.hmmmt', 'tmmmd.', '.mmddt', 'tmddd.', '.t..t.')
PATCHES = dict(h=S5, m=S4, d=S3, t=look.LINEN[4])
