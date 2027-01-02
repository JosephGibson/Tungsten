"""The long coat: double-breasted to the belt, broad lapels under a standing collar, and below the belt cut to walk in: open down the
front, vented behind, its turned-up hem clear of the ground and muddy. A clerk's, a priest's or a hired blade's by its dye. Its sleeves are
`upr_coat` and `cuff_coat`."""
from cloth import *
from look import CLOTH
import exact
import skull as S_
BELT_Z, LONG_ = 23.5, 14.9
MIDDLE = -.10                                                               # where round it the front parts: under the lap's edge
gap_ = lambda t: .012 + .24 * exact.raised(np.maximum(t - .38, 0), 1.10)                   # how far either side it stands open: lapped to above the knee, then down to the hem
vent_ = lambda t: .15 * exact.raised(np.maximum(t - .54, 0), 1.1) / .46 - .02 * (t < .54)
slit_ = lambda t: .20 + 1.35 * exact.raised(clamp(t - .05), .8)                              # and across the lap of someone low, in units
BUTTONS = tuple((x, z) for z in (30.0, 28.3, 26.6, 24.95) for x in (-.62, 1.32))


def lapel(x, z):
    """How far inside a lapel's edge: from the collar down to the first button."""
    return np.minimum(exact.interp(z, [28.6, 29.9, 31.7, 32.2, 34.0], [.20, 1.45, 2.65, 2.05, 1.5]) - np.abs(x), z - 28.6)


@draws(Person, 'coat')
def coat(self):
    L, C = 'coat', 'cloth'

    def outside(p):
        """The coat above its belt, before it is cut."""
        q = self.q('chest', p)
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        g, k = pleat(about(q), 11, 1.3, .5)
        fold = .20 * k * (1 - g) * np.sqrt(FOLDK) * ramp(z, 28.5, 24.6) * (y < 1.2)
        nip = .10 * exact.exp(-exact.sq((z - BELT_Z) / .8))
        lap = np.where(y > .3, .30 * (lapel(x, z) > 0) + .14 * (x < 1.95) * (z < 28.7), 0)
        return self.trunk(p) - np.maximum(T1 + .16 - fold - nip, .37) - lap

    def body(p):
        q = self.q('chest', p)
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        return np.maximum(outside(p), np.where(y > .3, z - 33.9 + 3.2 * clamp(1 - np.abs(x) / .85), z - 34.0)) * .78
    self.add(L, 'ct_body', 'chest', body, C, ((0, 0, 26.5), 10.0), 'c', .4, free=True)

    def collar(q):
        x, y, z = q[..., 0], q[..., 1] + .35, q[..., 2]
        r = exact.hypot(x, y)
        lean = .34 * ramp(z, 33.2, 35.6)
        a = np.abs(exact.angle(x, y))
        return np.maximum(np.maximum(np.maximum(np.abs(r - 2.10 - lean) - .30, 32.8 - z), z - 35.5 + .35 * exact.cos(2 * a)), .58 - a) * .82
    self.add(L, 'ct_collar', 'chest', collar, C, ((0, -.4, 34.2), 3.4))
    by_the_neck(self, S_.neck_of)
    behind = lambda u: np.pi - np.abs(u)
    S = hang(self, L, 'ct_tails', C, LONG_, lambda t: 1.80 + 2.05 * exact.raised(t, .95), n=8, deep=(.12, .95), seed=.4, gather=.12, top=BELT_Z, group='c', over=.62, wind=1.5, follow=.62, ragged=.20, sheet=.42,
             open_=lambda t, u: np.maximum(gap_(t) - np.abs(u - MIDDLE), np.where(t > .54, vent_(t) - behind(u), -9)) * 3.4,
             low_=lambda t, x, y: np.minimum(slit_(t) - np.abs(x - .30), (y - .3) * 1.5))

    def belt(p):
        z = self.q('chest', p)[..., 2]
        d = smin(self.trunk(p) - T1 - .30, S.at(p)[0] - 1.86 * HEMK, 1.0)                          # round what is under it without its folds, so it lies whole
        return np.maximum(np.maximum(d - .30, -d - .6), np.abs(z - BELT_Z) - .80) * .75
    self.add(L, 'ct_belt', 'chest', belt, C, ((0, 0, BELT_Z), 6.2), free=True)
    return self


joined('ct_body', 'ct_tails', 'ct_belt', 'ct_collar')
named('coat')


@paints('ct_body', 'ct_tails', 'ct_collar', 'ct_belt')
def _(P):
    b, k, c, e = P.on('ct_body'), P.on('ct_tails'), P.on('ct_collar'), P.on('ct_belt')
    x, y, z, ax = P.x, P.y, P.z, P.ax
    t, u = P.field('t'), P.field('u')
    P.shift += np.where(b | k, (P.fbm(.35, 3) - .5) * .5, 0)
    # the breast: one lapel over the other, the lap's edge, two rows of buttons
    f = b & (y > .3)
    in_ = lapel(x, z)
    lp = f & (in_ > 0)
    P.light(lp, .7)
    P.dark(f & (in_ < 0) & (in_ > -.36), 1.7)                                                    # the shade under them
    P.light(lp & (in_ < .34), 1.1)
    P.dark(lp & (np.abs(z - 32.0 - .30 * (ax - 1.6)) < .17) & (ax > 1.0), 1.7)                     # the notch
    P.dark(lp & (np.abs(x - .22 * (z - 28.6)) < .17) & (z < 32.6), 1.7)                            # and where the one crosses the other
    P.dark(f & (np.abs(x - 1.98) < .15) & (z < 28.6), 1.5)
    P.light(f & (np.abs(x - 1.70) < .15) & (z < 28.4), .8)
    # the back: a seam down it, and either side to the arm
    back = b & (y < 0)
    P.dark(back & (np.abs(x) < .16) & (z < 31), 1.0)
    P.dark(back & (np.abs(ax - 1.5 - .16 * exact.raised(np.maximum(z - 25, 0), 1.1)) < .15) & (z < 30.4), .8)
    # the skirts
    inside = k & (P.field('in') > .22)
    k = k & ~inside
    P.dark(inside, 2.4)
    folds(P, k)
    g, v = np.abs(u - MIDDLE) - gap_(t), np.pi - np.abs(u) - np.maximum(vent_(t), 0)
    shut_ = t < .42                                                                               # where one side still laps the other: a dark edge down it, the upper side pale along it
    P.light(k & (g < .10) & ~shut_, 1.0)                                                          # worn pale along the front's edges, and a line of thread
    P.dark(k & (g >= .13) & (g < .19), 1.0)
    P.dark(k & shut_ & (np.abs(u - MIDDLE + .03) < .045), 1.9)
    P.light(k & shut_ & (u - MIDDLE > .02) & (u - MIDDLE < .10), .9)
    P.dark(k & (t < .55) & (v < .035), 1.3)
    P.light(k & (t > .55) & (v < .08), .8)
    for u0, t0, h in ((.95, .50, 1.5), (-2.05, .62, 1.9), (2.35, .34, 1.2)):                      # what was wiped on it, and what it leaned against
        P.dark(k & (exact.hypot((u - u0) * 4.2, (t - t0) * 14 / h) < 1 + .5 * (P.fbm(.9, 21) - .5)), .8)
    grime(P, k & (t < .90), t, u, .60, 1.6)
    P.dark(k & (np.abs(t - .905) < .014), 1.4)                                                    # turned up, and sewn with one row
    stitches(P, k, (t - .93) * 14, u * 3.6, .75, .8)
    P.dark(k & (t > .905), .6)
    mud = P.noise(np.stack([u * 5.2, 0 * u, 0 * u + 7], -1), 1.0, 5)
    P.dark(k & (t > np.where(np.abs(u) > 1.4, .99, 1.08) - .34 * mud), 1.1)
    P.light(c & (z > 34.9 - .35 * exact.cos(2 * exact.angle(x, y))), .9)
    P.dark(c & (z < 33.7), 1.0)
    P.dark(b & (exact.hypot(x, y + .35) < 3.0) & (z > 32.3), 1.2)                                     # what it shades on the shoulders
    P.dark(e, 1.3)                                                                                # a belt two steps darker, lit along its top, and what it presses into the cloth
    P.light(e & (z > BELT_Z + .34) & (z < BELT_Z + .66), 1.2)
    P.dark(e & (z < BELT_Z - .44), 1.4)
    P.dark(b & (z < BELT_Z + 1.12) & (z > BELT_Z + .5), 1.3)
    P.dark(k & (z > BELT_Z - 1.45), 1.3)


@ends('coat')
def _(E):
    """The buttons and the buckle, a texel at a time."""
    soft_ink(E, 'ct_body', 'ct_tails', 'ct_belt', 'ct_collar')
    shut(E)
    to = {'a': CLOTH[5], 'b': CLOTH[4], 'c': CLOTH[3], 'd': CLOTH[0], 'e': CLOTH[1]}
    at = E.find('ct_tails', t=(.56, 14), u=(np.pi - .74, 3.6))                      # torn once beside the vent, and mended
    if at and at[1] > .35 and E.seen('hips', (0, -1, 0)) > .1:                      # not from in front, up inside it
        E.stamp(at[0], ('.d.', 'ldl', '.d.', 'ldl', '.d.', 'ldl', '..d'), {'d': CLOTH[1], 'l': CLOTH[4]})
    if E.seen('chest', (0, 1, 0)) > .1:
        for bx, bz in BUTTONS:
            at = on_face(E, ('ct_body',), bx, bz)
            if at:
                E.stamp(at, ('ab', 'bc', 'dd'), to, middle=(.5, .5))
        at = on_face(E, ('ct_belt',), .30, BELT_Z)
        if at:
            E.stamp(at, ('.aaab.', 'aebbec', 'aeedec', '.bccc.') if E.facing == 's' else ('.aab.', 'aebec', 'aedec', '.bcc.'), to)
    elif E.seen('chest', (0, -1, 0)) > .1:                                     # and two on the belt behind
        for bx in (-1.5, 1.5):
            at = on_face(E, ('ct_belt',), bx, BELT_Z, ahead=False)
            if at:
                E.stamp(at, ('ab', 'bc', 'dd'), to, middle=(.5, .5))
