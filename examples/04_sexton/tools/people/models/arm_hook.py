"""A forearm that ends in a hook: a harness strapped about the upper arm and down over the elbow to a leather cuff, an iron cup bolted over the cuff's end with a toothed
collar that sets the hook's turn, and on a pinned swivel below it a forged hook, larger than the hand it stands for: a flat along its back, its inner edge worn bright, a barb
behind its point. The hook turns in its cup, so its bend is seen from every side."""
import exact
from hook import *
from lib_arms import *
made(hk_belt=M(HIDE, 1.6, 4.6, .06, 1.3, gloss=.2))

CUP, LIP, END = .45, .55, .90                                                 # down the forearm: where the cup begins, its rim ends, and it ends
OUT = 1.04                                                                    # and where it ends under a coat's cuff, which would hide it all
R, BOW = 1.60, (2.12, 1.30)                                                   # the hook's bend, and its middle: down from the cup, and across
EYE, TEETH, STRAP = .50, 11, .60                                              # the swivel's middle, down from the cup; the collar's teeth; the harness, down the upper arm
IRON_ = {'l': look.METAL[5], 'm': look.METAL[3], 'k': look.METAL[0]}


def forged(own, points, radii, deep=.80):
    """A bar beaten flat on its faces and along its edges, laid through `points` of its own plane (down, across), `radii` half as wide at each: (its distance,
    how far a place on it is to its inner edge, -1 to 1). `own` gives (down, across, out of the plane)."""
    P, W = [np.array(p, float) for p in points], [float(r) for r in radii]
    legs = [(a, b - a, float(exact.by(b - a, b - a)), ra, rb - ra) for a, b, ra, rb in zip(P, P[1:], W, W[1:])]

    def at(q):
        a, x, h = own(q)
        best = dp = side = wide = None
        for p, ab, l2, ra, dr in legs:
            u, v = a - p[0], x - p[1]
            t = clamp((u * ab[0] + v * ab[1]) / l2)
            e, r = exact.hypot(u - t * ab[0], v - t * ab[1]), ra + dr * t
            s_ = np.sign(ab[0] * v - ab[1] * u)
            if best is None:
                best, dp, side, wide = e - r, e, s_, r
            else:
                k = e - r < best
                best, dp, side, wide = np.where(k, e - r, best), np.where(k, e, dp), np.where(k, s_, side), np.where(k, r, wide)
        return best, dp, side, wide, np.abs(h)

    def dist(q):
        best, dp, _, w, h = at(q)
        return np.maximum(np.maximum(best, h - w * deep), (dp + h) * .7071 - w * .98) * .85
    return dist, lambda q: (lambda o: o[2] * o[1] / np.maximum(o[3], .05))(at(q))


def carried(self, s, t0):
    """From the side the far forearm lies behind the belly, and what is at its end would come out of the cloth by itself. There it is carried ahead: turned about its elbow,
    which is out of sight, to lie across the eye, and pushed on until what is `t0` down it is clear of the belly. Swung back in a walk, it is let be."""
    b, name = self.b, f'fore{s}'
    if self.facing != 'e' or s > 0 or not b.pose.free or abs(b.pose.lean) > 1:
        return
    R_, ahead = np.array(sdf.RIGHT), exact.by(np.array(b.face.m), np.array((0.0, 1.0, 0.0)))
    e, w = np.array(b.at(name, ELBOW[s])), np.array(b.at(name, WRIST[s]))
    front = max(float(exact.by(np.array(b.at('chest', self.on_front(0.0, z, .55))), R_)) for z in (23.0, 24.5, 26.0))
    d = (w - e) / exact.length(w - e)
    k = float(ramp(exact.by(w, R_) - front, -2.6, -1.6) * ramp(front - exact.by(e + t0 * (w - e), R_), 0.0, 1.0) * (1 - ramp(exact.by(d, np.array(sdf.TOWARD)), .55, .75)))      # hands laid together in prayer stay so
    if k <= 0:
        return
    d1 = np.array(unit(tuple(d * (1 - k) + (ahead * .60 - np.array((0.0, 0.0, .80))) * k)))
    m = exact.by(np.array(between(tuple(d), tuple(d1))), np.array(b.seg[name].m))
    e = e + R_ * k * float(np.clip(front + .3 - exact.by(e + t0 * FORE * d1, R_), 0.0, 3.2))
    at_ = np.array(ELBOW[s] if LEAN else widen(name, ELBOW[s]), float)
    face, off = np.array(b.face.m), e - exact.by(m, at_)
    row = lambda a: tuple(tuple(float(v) for v in r) for r in a)
    b.seg[name] = Rigid(row(m), tuple(float(v) for v in off))
    b.own[name] = Rigid(row(exact.by(face.T, m)), tuple(float(v) for v in exact.by(face.T, off)))


@draws(Person, 'arm_hook')
def arm_hook(self, s, cuffed):
    L, b = 'limb', f'fore{s}'
    e, w = ELBOW[s], WRIST[s]
    skin = self.fore[s]
    carried(self, s, .76 if cuffed else .27)

    def cuff(q):
        t, o, h = on_arm(q, s)
        roll = .16 * exact.exp(-exact.sq((t - .03) / .035))
        return np.maximum(np.maximum(skin(q) - .24 - roll, (t - .60) * FORE), (-.03 - t) * FORE) * .9

    def belt(q):
        t, o, h = on_arm(q, s)
        return np.maximum(skin(q) - .44, (np.abs(t - .27) - .058) * FORE) * .9

    def strap(p):
        k = self.along(s, p)
        return np.maximum(self.arm(s, p) - .86, (np.abs(k - STRAP) - .075) * 5.9) * .8
    if not cuffed:
        self.add(L, 'hk_hide', b, cuff, 'am_hide', (mix(e, w, .28), 3.3))
        self.add(L, 'hk_belt', b, belt, 'hk_belt', (mix(e, w, .27), 1.9))
        self.add(L, 'hk_strap', f'up{s}', strap, 'hk_belt', (mix(SHOULDER[s], e, STRAP), 2.9), free=True)

    top, end = (.80, OUT) if cuffed else (CUP, END)

    def cup(q):
        t, o, h = on_arm(q, s)
        wide = exact.interp(t, [CUP, LIP, LIP + .015, end - .15, end], [1.42, 1.42, 1.20, 1.02, .86])
        return np.maximum(section(o, h, wide, wide * 1.2), np.maximum((top - t) * FORE, (t - end) * FORE)) * .82

    def collar(q):
        t, o, h = on_arm(q, s)
        return np.maximum(section(o, h, 1.22, 1.22 * 1.14), (np.abs(t - end + .085) - .050) * FORE) * .85
    self.add(L, 'hk_cup', b, cup, 'am_iron', (mix(e, w, (top + end) / 2), 2.4))
    self.add(L, 'hk_collar', b, collar, 'am_bright', (mix(e, w, end - .085), 1.7))
    # the hook, in its own plane: down from the cup, back a little, and round
    d = np.array(hung(self, s, .3, .3))
    c = np.array(shown_side(self, s, tuple(d), WANT(self, s)))
    n = np.cross(d, c)
    if exact.by(exact.by(np.array(self.b.seg[b].m), n), np.array(sdf.TOWARD)) < 0:
        n = -n
    root = np.array(plus(mix(e, w, end - .03), before(self, s)))
    at = lambda a, x=0.0, h=0.0: tuple(float(k) for k in root + d * a + c * x + n * h)

    def own(q):
        r = q - root
        return exact.by(r, d), exact.by(r, c), exact.by(r, n)
    arc = [math.radians(v) for v in (0, 22, 44, 66, 88, 110, 132, 152, 166)]
    tip = [(1.75, 2.98), (1.25 if cuffed else .85, 3.16)]                      # its point stays clear of a coat's cuff
    line = [(EYE, 0.0), (1.15, -.06), (1.62, BOW[1] - R - .02)] + [(BOW[0] + R * math.sin(v), BOW[1] - R * math.cos(v)) for v in arc] + tip
    thick = [.46, .46, .50, .54, .57, .60, .61, .61, .59, .56, .52, .48, .40, .13]
    bar, edge = forged(own, line, thick)
    barb = bent([at(1.40, 3.05), at(2.10, 3.80)], [.34, .12])
    self.add(L, 'hk_hook', b, lambda q: np.minimum(bar(q), barb(q)), 'am_bright', (at(2.1, 1.3), 3.6))
    FIELD[self.parts[-1].name] = {'in': lambda p: edge(self.q(b, p)), 'a': lambda p: own(self.q(b, p))[0], 'x': lambda p: own(self.q(b, p))[1]}
    self.add(L, 'hk_eye', b, sdf.cylinder(at(EYE, 0, -.55), at(EYE, 0, .58), .84, .06), 'am_iron', (at(EYE), 1.2))      # the swivel
    FIELD[self.parts[-1].name] = {'r': lambda p: exact.hypot(own(self.q(b, p))[0] - EYE, own(self.q(b, p))[1]), 'h': lambda p: own(self.q(b, p))[2]}
    return self


POINTS = {1: {'s': (1.0, .2), 'se': (.6, -.8), 'e': (0.0, 1.0), 'ne': (.6, .8), 'n': (1.0, .2)},      # out and back in 'se', where ahead is behind the body
          -1: {'s': (1.0, .2), 'se': (.6, .8), 'e': (0.0, 1.0), 'ne': (1.0, .8), 'n': (1.0, .2)}}


def WANT(self, s):
    """Which way the hook's point looks, by the side it is seen from (out, ahead): and up if the arm is across them."""
    out, ahead = POINTS[s][self.facing]
    return out * s, ahead, 1.4


@paints('hk_hide', 'hk_belt', 'hk_strap', 'hk_cup', 'hk_collar', 'hk_hook', 'hk_eye')
def _(P):
    h, w, u, c, g, k, y_ = (P.on('hk_' + n) for n in ('hide', 'belt', 'strap', 'cup', 'collar', 'hook', 'eye'))
    t, o, a = on_arm(P.r)
    # the leather: creased round, pale along its edge; the straps over it darker, worn along theirs
    P.shift += np.where(h, .6 + (P.fbm(.8, 5) - .5) * 1.4, 0)
    P.light(h & (t < .055), .8)
    P.shift += np.where(w | u, (P.fbm(.8, 5) - .5) * 1.0, 0)
    P.dark(u, .6)
    # the cup: its rim bright, a line under it, rust in the line
    iron_on(P, c, 1.0, rough=.1)
    P.dark(c & (t > LIP), .7)
    P.light(c & (t < LIP), .9)
    P.dark(c & (np.abs(t - LIP - .025) < .025), 1.6)
    # the collar: teeth
    way = exact.angle(a, o * np.sign(P.x))
    P.light(g, 1.0)
    P.dark(g & (exact.sin(way * TEETH) < -.1), 3.2)
    # the hook: bright where it is worn inside, a flat along its back, and rust where the flat meets the swivel
    q, a_ = P.field('in'), P.field('a')
    iron_on(P, y_, 1.0, rough=.1)
    P.dark(k, .5)
    P.light(k & (q > .30), 1.9)
    P.dark(k & (q < -.34), 1.3)
    P.as_(k & (q < .25) & (P.fbm(.62, 41) > .60) & (a_ < 3.0), 'am_rust')


@ends('arm_hook_r', 'arm_hook_l')
def _(E):
    s = 1 if E.piece.endswith('_r') else -1
    pin(E)
    rivets(E, s, (CUP + LIP) / 2, 1.46, [math.radians(v) for v in (0, 60, 120, 180, 240, 300)], where_is(E, 'hk_cup'), 2)
    buckle = ('lll', 'lkl', 'lll')
    for a in (50, 140, -40, -130):                                            # the cuff's buckle, on a side that is seen
        p, n = round_arm(s, .27, 1.5, math.radians(a))
        if E.seen(f'fore{s}', n) > .72:
            E.stamp(E.texel(f'fore{s}', p), buckle, IRON_, on=where_is(E, 'hk_belt', 'hk_hide'))
            break
    at = mix(SHOULDER[s], ELBOW[s], STRAP)                                    # and the harness's
    for a in (65, -50):
        n = (math.cos(math.radians(a)) * s, math.sin(math.radians(a)), 0.0)
        if E.seen(f'up{s}', n) > .5:
            E.stamp(E.texel(f'up{s}', plus(at, times(n, 2.2))), buckle, IRON_, on=where_is(E, 'hk_strap'))
            break


@ends('hand_hook_r', 'hand_hook_l')
def pin(E):
    """The swivel's pin, bright, with its own shade."""
    f = E.find('hk_eye', r=(0.0, 1.0), h=(.58, .3))
    if f:
        E.stamp(f[0], ('.ll.', 'lmmk', '.kk.'), IRON_, on=where_is(E, 'hk_eye'))
