"""A heavy moustache: over the lip, past the mouth's corners and down to the jaw, the chin between its ends bare."""
import exact
from lib_hair import *

# down one wing, from under the nose: how far out, how high, how far off the face
WING = ((.00, 36.86, .14), (.46, 36.88, .26), (.92, 36.56, .24), (1.16, 36.00, .16), (1.16, 35.45, .12), (1.04, 34.98, .12))
WIDE_ = lambda t: exact.interp(t, [0, .15, .38, .60, .82, 1], [.36, .44, .46, .40, .26, .08])


def wing(s):
    at = [np.array(S.on(x * s, max(z, 35.2))) - (0, 0, max(z, 35.2) - z) for x, z, _ in WING]
    out = [np.array(S.way(x * s, max(z, 35.2))) for x, z, _ in WING]
    return Line([a + o * w[2] for a, o, w in zip(at, out, WING)], out)


WINGS = {s: wing(s) for s in SIDES}


@draws(Person, 'beard_moustache')
def moustache(self):
    under_head(self, core=True)
    for s in SIDES:
        lying_on(self, 'beard_moustache', 'bm_wing', WINGS[s], WIDE_)
    return self


adds('beard', 'beard_moustache')
listing.NEEDS_CHEST.append('beard_moustache')


@paints('bm_wing')
def _(P):
    """Hairs from under the nose out and down along each wing: light where they turn over the top, dark below."""
    on = P.on('bm_wing')
    r = np.where(on[..., None], P.r, 1.0)
    L = P.light_on('head', S.form_normal(r))
    s, side = P.field('s'), P.field('side')
    up = -side * np.sign(r[..., 0])
    p = 1.9 + 1.5 * exact.raised(L, .9) + np.where(up > .10, .8, 0) - np.where(up < -.12, .8, 0)
    p -= 1.1 * (np.mod(s / .95 + up * .9, 1) < .30)                                          # between two of them
    p -= 1.0 * (np.abs(r[..., 0]) < .14)                                                      # parted under the nose
    P.place[on] = np.clip(p, .6, 4)[on]


@ends('beard_moustache')
def _(E):
    bare(E, 2, 1)
    tidy(E, 5)
