"""A meal sack held upright in both arms, the yard's own made small: it slumps over the hands, gathered to a corded neck under a ragged mouth, the parish's sign stencilled on its belly, a patch sewn on, a lead seal on a string."""
import exact
from lib_load import *
made(sk_cloth=M(HESSIAN, .9, 5.1, .05, 1.5), sk_mouth=M(HESSIAN, .9, 5.0, .05, 1.5), sk_cord=M(look.LINEN, 3.2, 5.0, .0, 2.0), sk_wet=M(HESSIAN, .2, 3.4, .05, 1.5), sk_patch=M(look.SOOT, 2.6, 5.6, .04, 1.6))
LEAN = .30                                                                      # how far its neck leans to their right, a unit up


@draws(Held, 'sack')
def sack(self):
    x, y, z = self.middle()
    o = self.load = Load(self, (x, y + 1.3, z + 1.5))
    tight = lambda w: np.clip((w + .5) / 4.6, 0, 1)

    def pleats(u, v, w):
        a = exact.angle(v, u - LEAN * np.maximum(w, 0))
        return .30 * exact.raised(tight(w), 1.5) * exact.cos(9 * a + 1.3 * exact.sin(2 * a)) + .10 * exact.sin(3.1 * a + w * 1.1)

    def belly(u, v, w):
        q = np.stack([u, v, w], -1)
        body = E((0, 0, -.35), (4.75, 3.15, 3.55))(q)
        sag = E((-1.1, .45, -2.0), (4.3, 3.05, 2.05))(q)
        neck = sdf.cone((.35, 0, 1.6), (LEAN * 4.6, 0, 4.7), 2.7, .85)(q)
        return smin(smin(body, sag, 1.0), neck, 1.3) + pleats(u, v, w)
    o.part('sk_cloth', lambda u, v, w: np.maximum(belly(u, v, w), w - 4.7) * .8, 'sk_cloth', (.3, 0, .3), 6.4)
    self.belly = belly
    c = LEAN * 4.75

    def mouth(u, v, w):
        a, r = exact.angle(v, u - c - .3 * (w - 4.7)), exact.hypot(u - c - .3 * (w - 4.7), v)
        t = np.clip((w - 4.7) / 2.0, 0, 1)
        top = 6.45 + .55 * exact.sin(3 * a + .9) + .2 * exact.sin(8 * a) - .5 * np.clip(1 - r / 1.6, 0, 1)
        return np.maximum(np.maximum(r - .85 - 1.4 * exact.raised(t, .8) - .22 * t * exact.cos(8 * a), w - top), 4.6 - w) * .7
    o.part('sk_mouth', mouth, 'sk_mouth', (c + .3, 0, 5.8), 2.9)
    o.part('sk_cord', lambda u, v, w: np.maximum(exact.hypot(u - c, v) - 1.3, np.abs(w - 4.62) - .42) * .9, 'sk_cord', (c, 0, 4.6), 1.8)
    return self


def folds(u, v, w):
    a = exact.angle(v, u - LEAN * np.maximum(w, 0))
    return exact.cos(9 * a + 1.3 * exact.sin(2 * a))


@paints('sk_cloth')
def _(P):
    u, v, w, m = P.field('u'), P.field('v'), P.field('w'), P.on('sk_cloth')
    q, f = np.stack([u, v, w], -1), folds(u, v, w)
    deep = 1.0 + 1.6 * P.noise(np.stack([exact.angle(v, u) * 1.4, 0 * u, 0 * u], -1), 1.0, 8)      # how far down each fold runs
    P.dark(m & (f > .62) & (w > deep), 1.4)
    P.light(m & (f < -.5) & (w > deep + .3), .9)
    P.dark(m & (w < -3.0 + .9 * P.noise(q, .8, 3)), 1.0)                            # where it has stood
    P.as_(m & (P.noise(q, .55, 17) > .80), 'sk_wet')                                # and been wet, or worse
    P.light(m & (P.noise(q * (1, 1, .5), .9, 23) > .80), .8)


@paints('sk_mouth')
def _(P):
    u, v, w, m = P.field('u'), P.field('v'), P.field('w'), P.on('sk_mouth')
    c = LEAN * 4.75
    r = exact.hypot(u - c - .3 * (w - 4.7), v)
    a = exact.angle(v, u - c - .3 * (w - 4.7))
    top = P.n[..., 2] > .55
    P.dark(m & top & (r < 1.5), 2.4)
    P.dark(m & ~top & (exact.cos(8 * a) < -.45), 1.3)


def spot(s, turn, w):
    """On its belly, `turn` degrees from ahead to their right, at height `w`: the place in its own terms, and the way out."""
    a = math.radians(turn)
    d, r = np.array((math.sin(a), math.cos(a))), np.linspace(8, .3, 400)
    f = s.belly(d[0] * r, d[1] * r, np.full_like(r, w))
    k = r[int(np.argmax(f <= 0))]
    p = np.array((d[0] * k, d[1] * k, w))
    e = np.eye(3) * .15
    n = np.array([s.belly(*(p + e[i])) - s.belly(*(p - e[i])) for i in range(3)])
    return p, n / exact.length(n)


LEAD = {6: ('.aaab.', 'acccmb', 'acmmcm', 'acmmcm', 'bmcccd', '.bmmd.'), 4: ('.ab.', 'acmb', 'acmd', '.md.')}
LEADS = dict(a=S7, b=S6, m=S5, d=S4, c=S3, o=S0, t=look.LINEN[4], T=look.LINEN[5])
CORD = ('mTTTTttmm', 'kkkkkkkkk', 'mtTTTttmm')                                      # twice round
PATCH = {8: ('.t..t..t.', 'thhhmmmm.', '.hhmmmmmt', 'thmmmmmd.', '.mmmmmddt', 'tmmmmddd.', '.t..t..t.'), 5: ('.t..t.', 'thhmm.', '.hmmmt', 'tmmmd.', '.mmddt', 'tmddd.', '.t..t.')}
PATCHES = dict(h=S5, m=S4, d=S3, t=look.LINEN[4])


@ends('sack')
def _(E):
    T, s = Lay(E), E.s
    o = s.load

    def on(turn, w, sizes, legend, slack=.8):
        p, n = spot(s, turn, w)
        P, k = o.at(*p), float(exact.by(o.way(*n), TOWARD_))
        flat = float(exact.by(o.way(*(n * (1, 1, 0))), TOWARD_))
        x, y = T.at(P)
        if k > .3 and 0 <= int(y) < T.h and 0 <= int(x) < T.w and T.near[int(y), int(x)] < exact.by(P, TOWARD_) + slack:
            fit = [z for z in sorted(sizes) if z <= max(sizes) * min(flat / .8, 1) + .6] or [min(sizes)]
            slant(E, (x, y), sizes[fit[-1]], legend)
    p = o.at(LEAN * 4.75, 0, 4.62) + TOWARD_ * (1, 1, 0) * 1.3
    x, y = T.at(p)
    if 0 <= int(y) < T.h and 0 <= int(x) < T.w and T.near[int(y), int(x)] < exact.by(p, TOWARD_) + 1.5:
        E.stamp((x, y), CORD, dict(T=look.LINEN[5], t=look.LINEN[4], m=look.LINEN[3], k=S0))
    on(14, .35, BURNT, dict(k=S1))
    on(*((80, .1) if E.facing == 'e' else (-50, -.4)), PATCH, PATCHES)
    p, n = spot(s, -30 if E.facing == 's' else 40 if E.facing == 'se' else 100, 2.7)
    P, top = o.at(*p), o.at(LEAN * 4.75 + n[0] * .9, n[1] * .9, 4.2)
    if float(exact.by(o.way(*n), TOWARD_)) > .3 and E.facing in ('s', 'se', 'e'):            # a lead seal on a string from the neck
        a, b = T.at(top), T.at(P)
        E.line([(a[0], a[1]), (b[0], b[1] - 3)], look.LINEN[4])
        E.stamp(b, LEAD[6], LEADS)
