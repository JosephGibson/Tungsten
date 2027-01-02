"""A greave: one plate from the knee to the ankle over trouser and boot, folded to a ridge down its front and lipped over the instep, riveted
along both edges to the two straps that hold it behind, and a number painted either side of the ridge."""
import exact
from hook import *
from boot import plain_boot
from lib_legs import *
adds('leg', 'shin', metal=False)
#         down the shin: half as wide, how far ahead its ridge stands
FORM = ((-.02, 1.72, 1.85), (.18, 1.88, 2.25), (.42, 2.04, 2.62), (.62, 1.78, 2.20), (.85, 1.44, 1.78), (.90, 1.46, 1.88), (1.0, 1.66, 2.65))
FOLD = unit((.52, .854, 0.0))                                                 # which way each side of the ridge faces
BACK = -.55                                                                  # how far behind the bone its edges come
STRAPS = ((.53, .42, 1.56, .22), (.86, .34, 1.36, .22))


def plate(s, thick=.34):
    k, a = np.array(KNEE[s]), np.array(ANKLE[s])
    ab = a - k
    long = float(exact.by(ab, ab))
    f = np.array(unit(minus(Y, times(unit(minus(ANKLE[s], KNEE[s])), inner(Y, unit(minus(ANKLE[s], KNEE[s])))))))
    T, W, H = (np.array(v) for v in zip(*FORM))

    def dist(q):
        v = q - k
        t = (exact.by(v, ab)) / long
        c = v - t[..., None] * ab
        x, y = np.abs(c[..., 0]), exact.by(c, f)
        w, h = exact.interp(t, T, W), exact.interp(t, T, H)
        corner = h - w * FOLD[0] / FOLD[1]                                  # where the fold's face meets the side
        face = x * FOLD[0] + y * FOLD[1] - h * FOLD[1]
        bevel = x * .90 + y * .436 - (w * .90 + corner * .436) + .16
        out = np.maximum(np.maximum(face, bevel), x - w)
        low = 1.02 - .05 * clamp((y - .2) / 1.6)                            # its lower edge lifts toward the instep
        ends_ = np.maximum(t - low, -.02 - t) * math.sqrt(long)
        return np.maximum(np.maximum(out, -(out + thick)), np.maximum(BACK - y, ends_)) * .86
    return dist


def strap(s, t, h, r, off):
    z0 = KNEE[s][2] + (ANKLE[s][2] - KNEE[s][2]) * t

    def dist(q):
        z = q[..., 2]
        x, y = q[..., 0] - exact.interp(z, [2.2, 7.2], [2.34, 2.29]) * s, q[..., 1] - exact.interp(z, [2.2, 7.2], [-.35, .20])
        return np.maximum(exact.hypot(x, y) - r - off, np.maximum(np.abs(z - z0) - h, y + .35)) * .9
    return dist, z0


@draws(Person, 'leg_shin')
def leg_shin(self, s, cuffed=False):
    plain_boot(self, s)
    L, b = 'limb', f'shin{s}'
    at = shin_place(s)
    self.add(L, 'is_plate', b, plate(s), 'lg_shell', (at(.5, 0, .7), 5.9))
    for t, h, r, off in STRAPS:
        fn, z0 = strap(s, t, h, r, off)
        self.add(L, 'is_strap', b, fn, 'lg_hide', ((2.3 * s, 0, z0), r + 1.1))
    return self


def across_(P, s):
    """(how far down the shin, how far out from the ridge on the right hand and the left) of the plate's texels."""
    k, a = np.array(KNEE[s]), np.array(ANKLE[s])
    ab = a - k
    v = P.r - k
    t = (exact.by(v, ab)) / float(exact.by(ab, ab))
    return t, v[..., 0] - t * ab[0]


@paints('is_plate', 'is_strap')
def _(P):
    on = P.on('is_plate')
    worn(P, on, edge=.45, rub=.9, soot=.6, grain=.25, patch=.8)
    s = np.where(np.nanmedian(np.where(on, P.x, np.nan)) > 0, 1, -1) if on.any() else 1
    t, x = across_(P, int(s))
    P.light(on & (np.abs(x) < .16), 1.4)                                    # the ridge, rubbed bright
    P.dark(on & (t > .845) & (t < .895), 1.6)                                # the crease its lip turns at
    P.dark(on & (t > .895), .5)
    P.as_(on & (np.abs(x) > .3) & ((P.fbm(.8, 17) > .58) & (t > .74) & (t < .90) | (P.fbm(.8, 31) > .68)), 'lg_rust')


FIGURE = {'X': ('t.t', 't.t', '.t.', 't.t', 't.t'), 'I': ('ttt', '.t.', '.t.', '.t.', 'ttt')}       # the same in a mirror, as half of what is seen of anyone is


@ends('leg_shin_r', 'leg_shin_l')
def _(E):
    tidy(E)
    s = 1 if E.piece.endswith('_r') else -1
    at, b = shin_place(s), f'shin{s}'
    names = np.array([n.split('#')[0] for n in E.frame.names] + [''])[E.frame.part]
    on = names == 'is_plate'
    T, W, H = (np.array(v) for v in zip(*FORM))
    (x0, y0), (x1, y1) = E.texel(b, at(.36, 0, 2.3)), E.texel(b, at(.82, 0, 1.9))
    long = math.hypot(x1 - x0, y1 - y0)                                      # how much of the shin's length is seen
    for o in SIDES:
        n = (.52 * o * s, .854, 0)
        for t in (.36, .82):                                            # the rivets, down either edge, and what has run from them
            w, h = exact.interp(t, T, W) - .42, exact.interp(t, T, H)
            if E.seen(b, n) > .25:
                x_, y_ = E.texel(b, at(t, w * o, h - w * FOLD[0] / FOLD[1]))
                E.put(x_, y_, SOOT[7], on)
                E.put(x_, y_ + 1, SOOT[1], on)
                E.put(x_, y_ + 2, RUSTY[2], on)
        if E.seen(b, n) > .40 and long > 9:                                 # and the number, a figure either side of the ridge
            w, h = .80, exact.interp(.645, T, H)
            E.stamp(E.texel(b, at(.645, w * o, h - w * FOLD[0] / FOLD[1])), FIGURE['XI'[o * s < 0]], {'t': LINEN[4]}, on=on)
    if E.seen(b, (0, -1, 0)) > .4:                                           # behind, the buckle of the upper strap
        E.stamp(E.texel(b, (2.3 * s, -1.75, KNEE[s][2] + (ANKLE[s][2] - KNEE[s][2]) * .53)), ('aaa', 'aka', 'bbb'), {'a': BRASS[4], 'b': BRASS[3], 'k': SOOT[1]}, on=np.isin(names, ('is_strap', 'shaft')))
