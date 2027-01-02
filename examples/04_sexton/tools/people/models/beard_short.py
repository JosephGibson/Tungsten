"""A beard clipped close: down before the ear and along the jaw, over the lip, thickest on the chin, with a cut edge along the cheek."""
import exact
from lib_hair import *


def short_c(q):
    return exact.angle(q[..., 0], q[..., 1] + .4) * 2.9 + 20


def shape(q):
    a, z = far(q), q[..., 2]
    chin = exact.exp(-exact.sq(q[..., 0] / 1.05)) * exact.exp(-exact.sq((z - 35.1) / .75))
    d = JAW(q) - .13 - .30 * chin
    return np.maximum(np.maximum(d, (z - cheek(a)) * .8), np.maximum(-mouth(q) * .45, np.maximum(a - 1.22, 34.2 - z))) * .85


@draws(Person, 'beard_short')
def beard(self):
    under_head(self, core=True)
    self.add('beard_short', 'bs_jaw', 'head', shape, 'strand', ((0, 1.3, 36.2), 3.6))
    return self


adds('beard', 'beard_short')
listing.NEEDS_CHEST.append('beard_short')


@paints('bs_jaw')
def _(P):
    """Short strokes, no long locks: each two texels across and three down, a step from its neighbours."""
    on = P.on('bs_jaw')
    r = np.where(on[..., None], P.r, 1.0)
    L = P.light_on('head', S.form_normal(r))
    k = np.floor(short_c(r) / .60)
    n = np.floor(r[..., 2] / .90 + hash_(k, 3.0))
    p = np.floor(1.15 + 2.3 * exact.raised(L, .9)) + np.mod(k + n, 2)
    p -= (r[..., 2] < 35.15) & (np.abs(r[..., 0]) > .5)                                       # under the jaw
    P.place[on] = np.clip(p, 1, 4)[on]


@ends('beard_short')
def _(E):
    bare(E, 2, 1)
    tidy(E, 5)
