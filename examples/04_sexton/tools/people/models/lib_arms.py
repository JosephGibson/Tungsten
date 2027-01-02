"""What the iron forearms share: how a place on one is named, how a thing at its end is turned so that it is seen, bent bars, and what iron, leather and
rust are drawn in so that they still read once a metal's dye has multiplied them."""
from hook import *
from cut import *
import exact
import marks as MK

# through a dye as dark as iron's (a quarter of the light) leather, rust and paper have to be drawn pale to come out as themselves
HIDE = ('#2b1f16', '#4b3626', '#745641', '#9c7a5d', '#c3a07f', '#dfc2a2')
RUSTY = ('#4a2013', '#7a3a22', '#a8583a', '#c97b55')
made(am_iron=M(look.METAL, 1.0, 4.6, .06, 1.5, gloss=1.0), am_dull=M(look.METAL, .3, 3.0, .06, 1.5, gloss=.5), am_bright=M(look.METAL, 2.0, 5.2, .03, 2.0, gloss=1.2, held=(1, 5)),
     am_hide=M(HIDE, .9, 4.2, .07, 1.3, gloss=.15), am_thong=M(HIDE, 2.4, 5.0, .04, 1.3), am_rust=M(RUSTY, .4, 2.8, .10, 1.4))

DOWN_ARM = unit(minus(WRIST[1], ELBOW[1]))                                    # both arms rest alike but for the side they are on
AHEAD = (0.0, -DOWN_ARM[2], DOWN_ARM[1])


def on_arm(q, s=None):
    """(how far down the forearm, 0 at the elbow and 1 at the wrist; out from the body; ahead) of rest points."""
    s = np.sign(q[..., 0]) if s is None else s
    y, z = q[..., 1] - ELBOW[1][1], q[..., 2] - ELBOW[1][2]
    return (y * DOWN_ARM[1] + z * DOWN_ARM[2]) / FORE, q[..., 0] * s - ELBOW[1][0], y * AHEAD[1] + z * AHEAD[2]


def spot_on(s, t, out=0.0, ahead=0.0):
    """The rest point there."""
    return plus(plus(mix(ELBOW[s], WRIST[s], t), (out * s, 0.0, 0.0)), times(AHEAD, ahead))


def hung(self, s, much=.45, most=.45):
    """Which way a thing jointed to the end of the forearm hangs, at rest: down it, and as a hand does a little to the ground the more it is lifted."""
    b, m = self.b, np.array(self.b.own[f'fore{s}'].m)
    dw = exact.by(m, np.array(DOWN_ARM))
    if abs(b.pose.lean) > 1:
        return DOWN_ARM
    lifted = float(exact.arccos(np.clip(-dw[2], -1, 1)))
    k = min(much * lifted, most)
    g = np.array((0.0, 0.0, -1.0)) + dw * dw[2]
    n = exact.length(g)
    if n < 1e-6:
        return DOWN_ARM
    dw = dw * math.cos(k) + g / n * math.sin(k)
    return tuple(float(v) for v in exact.by(m.T, dw))


def aimed(self, s, lo, out=0.0, most=2.0):
    """The forearm's line, at rest, turned only as far as has it look toward whoever sees it by `lo` (1: straight at them, -1: straight away): up to level
    before its bearer (`out`: and outward) where their front is seen, down to the ground where their back is. So one carries what is not a hand."""
    b, m = self.b, np.array(self.b.own[f'fore{s}'].m)
    d, t = exact.by(m, np.array(DOWN_ARM)), exact.by(np.array(b.face.m).T, np.array(sdf.TOWARD))
    if abs(b.pose.lean) > 1 or exact.by(d, t) >= lo:
        return DOWN_ARM
    to = np.array(unit((out * s, 1.0, 0.0)) if self.facing in ('s', 'se', 'e') else (0.0, 0.0, -1.0))
    a = float(exact.arccos(np.clip(exact.by(d, to), -1, 1)))
    if a < 1e-3:
        return DOWN_ARM
    ways = [(math.sin(a - k) * d + math.sin(k) * to) / math.sin(a) for k in np.linspace(0, min(a, most), 60)]
    v = next((v for v in ways if exact.by(v, t) >= lo), max(ways, key=lambda v: exact.by(v, t)))
    return tuple(float(k) for k in exact.by(m.T, v))


def shown_side(self, s, d, want):
    """Across `d`, square to whoever looks: the side of it that is nearer `want` (right, ahead, up of the person). A thing turned so in its socket shows
    its width from every side."""
    m = np.array(self.b.seg[f'fore{s}'].m)
    c = np.cross(exact.by(m, np.array(d)), np.array(sdf.TOWARD))
    c = c / max(exact.length(c), 1e-9)
    if exact.by(c, exact.by(np.array(self.b.face.m), np.array(want, float))) < 0:
        c = -c
    return tuple(float(v) for v in exact.by(m.T, c))


def before(self, s, most=2.4):
    """How far to bring a thing at an arm's end toward whoever looks, at rest: over the skirt it hangs beside, where it is not behind them. The picture is
    the same but for what it is before, and the line it has there."""
    b = self.b
    m = np.array(b.seg[f'fore{s}'].m)
    d = np.array(b.at(f'fore{s}', b.fist(s))) - np.array(b.at('hips', PELVIS))
    d[2] = 0
    k = float(ramp(exact.by(d, np.array(sdf.TOWARD)), -.8, 1.4)) * most
    return tuple(float(v) for v in exact.by(m.T, np.array(sdf.TOWARD) * k))


def bent(points, radii):
    """A bar bent through `points`, as thick at each as `radii` says."""
    P, R = [np.array(p, float) for p in points], [float(r) for r in radii]
    legs = [(a, b - a, float(exact.by(b - a, b - a)), ra, rb - ra) for a, b, ra, rb in zip(P, P[1:], R, R[1:])]

    def dist(q):
        best = None
        for a, ab, l2, ra, dr in legs:
            w = q - a
            t = clamp((exact.by(w, ab)) / l2)
            d = ln(w - t[..., None] * ab) - ra - dr * t
            best = d if best is None else np.minimum(best, d)
        return best * .92
    return dist


def iron_on(P, on, rust=.66, edge=1.0, rough=.6, seed=0):
    """Forged iron, used: its edges worn bright to the light, dark where it is let in, a few knocks, and old rust where water stands."""
    any_, lit_ = MK.rims(P.frame.part, on)
    out_, in_ = MK.facets(P.frame, on)
    P.light(out_, 1.0 * edge)
    P.dark(in_, 1.0)
    P.light(lit_ & ~out_, .8 * edge)
    P.dark(any_ & ~lit_, .4)
    P.shift += np.where(on, (P.fbm(.7, 9 + seed) - .5) * rough * 1.6, 0)
    P.dark(on & (P.fbm(.8, 23 + seed) > .68), rough)
    if rust < 1:
        P.as_(on & ~lit_ & ~out_ & (P.fbm(.75, 33 + seed) > rust), 'am_rust')


def where_is(E, *parts):
    """The texels of some of a piece's parts."""
    return np.array([n.split('#')[0] in parts for n in E.frame.names] + [False])[E.frame.part]


def round_arm(s, t, r, a):
    """(a rest point `r` off the forearm's middle at `t` down it, `a` round it: 0 out from the body, a quarter turn ahead; its way out)."""
    return spot_on(s, t, r * math.cos(a), r * math.sin(a)), (math.cos(a) * s, AHEAD[1] * math.sin(a), AHEAD[2] * math.sin(a))


def rivets(E, s, t, r, angles, on, drip=2, legend=(look.METAL[5], look.METAL[0], RUSTY[2])):
    """Rivets round a rim, each a bright texel over a dark one, and the rust that has run from it down the arm."""
    b = f'fore{s}'
    for a in angles:
        p, n = round_arm(s, t, r, a)
        if E.seen(b, n) < .30:
            continue
        x, y = E.texel(b, p)
        u, v = E.texel(b, round_arm(s, t + .1, r, a)[0])
        k = max(abs(u - x), abs(v - y), 1e-6)
        u, v = (u - x) / k, (v - y) / k
        for i in range(drip):
            E.put(np.floor(x + u * (i + 1) + .5 * (abs(u) < .99)), np.floor(y + v * (i + 1)), legend[2 if i else 1], on)
        E.put(x, y, legend[0], on)
