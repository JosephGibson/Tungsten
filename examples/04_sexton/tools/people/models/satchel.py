"""The letter-carrier's: a leather satchel of one size against the right hip, a flap of darker hide buckled down over a wad of letters, and its broad strap, which goes over the left
shoulder and comes down before and behind to a ring at either end of the bag."""
from cut import *
from cloth import *
import exact
import marks as MK
from lib_small import settle
from lib_gear import own_, posed_, lean_, own_texel, texel_, tube_, spline_, tidy

HIDE = look.LEATHER
TAN = HIDE + ('#a88460',)                                                  # the same hide, less handled
made(sa_bag=M(TAN, 0, 6, 0, 1.0), sa_flap=M(HIDE, 0, 5, 0, 1.0), sa_strap=M(HIDE, 0, 5, 0, 1.0), sa_page=M(look.BONE, 0, 5, 0, 1.0))
HALF = (.95, 2.45, 1.80)                                                   # out, along, up: in this body's own units, so the same on all five
ROUND, AT = .40, (.62, 20.7)                                              # turned so far toward the front of the hip; how far ahead, how high its middle is
OFF, WIDE = .84, .60                                                       # the strap: how far off the skin its middle lies, and half its width
BEFORE = ((-3.65, -.3, 33.8), (-3.35, 1.4, 32.9), (-2.1, 3.0, 31.0), (-.2, 3.7, 28.5), (1.8, 3.6, 26.0))          # a little outside where a weapon's sling goes over that shoulder
BEHIND = ((-3.65, -.3, 33.8), (-3.45, -2.0, 33.0), (-2.4, -3.6, 31.1), (-.6, -4.1, 28.7), (1.7, -3.9, 26.2), (3.4, -3.0, 24.4))


def frame_of(self):
    """The bag's middle and its two ways, out and along, laid against this body's hip."""
    n, f = np.array((math.cos(ROUND), math.sin(ROUND), 0.0)), np.array((-math.sin(ROUND), math.cos(ROUND), 0.0))
    a, b = np.meshgrid(np.linspace(-2.1, 2.1, 7), np.linspace(-1.3, 1.6, 5))
    face = a.ravel()[:, None] * f + b.ravel()[:, None] * np.array((0, 0, 1.0))
    for d in np.arange(9.0, 2.0, -.04):
        c = np.array((0, AT[0], AT[1])) + n * d
        if float((self.trunk(posed_(self, c - n * HALF[0] + face)) - .62).min()) <= 0:
            break
    return c, n, f


def bag_(self, p):
    """(out, along, up) from the bag's middle, of posed points."""
    q = own_(self, p) - self.bag_at[0]
    return exact.by(q, self.bag_at[1]), exact.by(q, self.bag_at[2]), q[..., 2]


def block(a, b, c, half, r):
    d = np.stack([np.abs(a) - half[0] + r, np.abs(b) - half[1] + r, np.abs(c) - half[2] + r], -1)
    return ln(np.maximum(d, 0)) + np.minimum(d.max(-1), 0) - r


@draws(Person, 'satchel')
def satchel(self):
    L = 'satchel'
    c, n, f = self.bag_at = frame_of(self)
    up = np.array((0, 0, 1.0))
    seat = tuple(c / np.array((float(girth(c[2])[0]), 1, 1)))
    where = lambda p: bag_(self, p)
    self.add(L, 'sa_bag', 'chest', lambda p: block(*where(p), HALF, .30), 'sa_bag', (seat, 3.9), free=True)

    def flap(p):                                                           # over the top and down the face, its lower corners cut round
        o, a, z = where(p)
        d = block(o - .16, a, z - .82, (HALF[0] + .10, HALF[1] + .14, 1.16), .26)
        return np.maximum(d, (np.abs(a) - z) * .7071 - 1.92)
    self.add(L, 'sa_flap', 'chest', flap, 'sa_flap', (seat, 3.9), free=True)
    for i, (at, tall, tip) in enumerate(((-1.15, .95, .10), (.55, 1.25, -.16))):          # letters, none quite straight
        def page(p, at=at, tall=tall, tip=tip):
            o, a, z = where(p)
            a, z = a - at, z - HALF[2] - .1
            a, z = a * math.cos(tip) + z * math.sin(tip), z * math.cos(tip) - a * math.sin(tip)
            return np.maximum(np.maximum(np.abs(o + .25 - .3 * (at > 0)) - .24, np.abs(a) - .84), np.abs(z) - tall)
        self.add(L, 'sa_page', 'chest', page, 'sa_page', (seat, 3.9), free=True)
        FIELD[self.parts[-1].name] = {'b': lambda p: where(p)[2]}
    for part in self.parts:
        if part.name.split('#')[0] in ('sa_bag', 'sa_flap'):
            FIELD[part.name] = {'o': lambda p: where(p)[0], 'a': lambda p: where(p)[1], 'b': lambda p: where(p)[2]}
    # the strap, laid on whoever wears it and then free to its ring
    self.rings = []
    for way, s in ((BEFORE, 1), (BEHIND, -1)):
        end = posed_(self, c + f * s * (HALF[1] - .35) + up * (HALF[2] - .15) - n * .1)
        w = spline_(lean_(self, way), 12)
        w = settle(self, w, OFF)
        last = spline_(np.concatenate([w[-14:-1:6], end[None]]), 12)
        w = np.concatenate([w[:-14], last])
        line, long_ = tube_(w, 0.0)

        def strap(p, line=line, long_=long_):
            d, u = line(p)
            free_ = ramp(u, long_ - 3.2, long_ - 1.6)
            laid = np.maximum(np.abs(self.trunk(p) - OFF) - .20, d - WIDE)
            return np.where(free_ > 0, np.minimum(laid + 9 * free_, d - WIDE * .72), laid) * .75
        self.add(L, 'sa_strap', 'chest', strap, 'sa_strap', ((0, 0, 28.8), 9.0), free=True)
        FIELD[self.parts[-1].name] = {'u': lambda p, line=line: line(p)[1], 'v': lambda p, line=line: line(p)[0]}
        self.rings.append(end)
    return self


named('satchel')
joined('sa_strap', 'sa_strap#')


@paints('sa_bag', 'sa_flap', 'sa_page', 'sa_strap')
def _(P):
    b, f, g, s = P.on('sa_bag'), P.on('sa_flap'), P.on('sa_page'), P.on('sa_strap')
    o, a, z = P.field('o'), P.field('a'), P.field('b')
    lit = ink.lit(P.frame)
    any_, lit_ = MK.rims(P.frame.part, b | f)
    worn = P.fbm(.8, 41)
    P.place[b] = (2.4 + 2.9 * lit + (P.fbm(.5, 7) - .5) * .8)[b]
    P.dark(b & (z < -HALF[2] + .42), 1.0)
    patch_ = np.abs(a) - z > 3.35                                          # its lower corners, bound again
    P.dark(b & patch_, 1.3)
    P.place[f] = (1.15 + 2.5 * lit + (P.fbm(.5, 9) - .5) * .8)[f]
    low_ = f & (o > .5) & ((z < .10) | ((np.abs(a) - z) * .7071 > 1.62))      # its edge, handled pale
    P.light(low_ | f & lit_ & (worn > .42), 1.3)
    P.dark(f & (z > 1.62), .7)
    P.place[g] = (2.3 + 2.6 * lit)[g]
    u, v = P.field('u'), P.field('v')
    P.place[s] = (.9 + 2.5 * lit)[s]
    sees = exact.by(P.frame.normal, np.array(sdf.TOWARD))
    P.light(s & (v > .34) & (sees > .45), .8)                              # its two edges, rubbed
    P.dark(s & (v < .16) & (np.abs(np.mod(u, 1.5) - .75) < .17) & (np.abs(u - 8.3) < 3) & (sees > .45), 2.0)      # and holes for the buckle


B_, S_ = look.BRASS, look.SOOT


@ends('satchel')
def _(E):
    s = E.s
    inks = dict(g=B_[5], b=B_[4], m=B_[3], d=B_[2], k=S_[0], i=S_[6], j=S_[7], o=S_[5])
    c, n, f = s.bag_at
    for p in s.rings:
        a, ok = texel_(E, p)
        if ok[0]:
            E.stamp(a[0], ('.bb.', 'bkkb', 'mkkm', '.mm.'), inks)
    if E.seen('chest', n) > .2:
        E.stamp(own_texel(E, c + n * (HALF[0] + .30) + np.array((0, 0, -.45))), ('xyyx', 'xyyx', 'xggx', 'xbbx', '.xx.') if E.seen('chest', n) > .55 else ('xy', 'xg', 'xb', '.x'), {**inks, 'x': HIDE[0], 'y': HIDE[3], 'b': B_[4], 'g': B_[4]})
    got = E.find('sa_strap', u=(5.4, 1), v=(0, 1)) if E.facing in ('s', 'se') else None
    if got:
        (x, y), _ = got
        E.stamp((x, y + .5), ('jjii', 'jyyo', 'iyyo', 'iooo'), {**inks, 'y': HIDE[1]})
    tidy(E)
