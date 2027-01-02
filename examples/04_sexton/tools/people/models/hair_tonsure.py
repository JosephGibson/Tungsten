"""The clergy's: the crown shaven to the skin, and a thick ragged wreath of hair left round it, over the ears."""
import exact
from lib_hair import *

SKULL = lobes(CAP, ((0, -1.05, 36.75), (1.58, 1.20, 1.40)), k=.6)
TUFTS = (((2.35, .55, 39.5), (3.30, .45, 38.75), .38), ((-2.35, -.30, 39.4), (-3.30, -.65, 38.70), .38), ((1.15, -2.15, 37.8), (1.60, -2.95, 36.75), .38), ((-1.10, -2.15, 37.9), (-1.40, -2.95, 37.05), .36),
         ((-.75, 2.10, 40.3), (-1.10, 2.95, 39.75), .34))                                    # what sticks out of it


def ring_c(q):
    """Round the head, each lock falling outward."""
    a = exact.angle(q[..., 0], q[..., 1] + .15)
    return a * 2.75 + .22 * exact.sin(q[..., 2] * 1.5 + a * 4) + 40


def upper(a):
    """Where the razor stopped: a little lower behind, so that the bare crown is seen from there too."""
    return exact.interp(a, [0, 1.57, 3.15], [40.78, 40.38, 40.16])


def lower(a, bowed=False):
    """A short fringe clear of the brows, down to the tops of the ears, and lower behind; on a bowed head to the nape, or the back of it
    is a face with nothing on it."""
    z = exact.interp(a, [0, .50, .90, 1.15, 1.50, 1.90, 2.30, 3.15], [39.95, 39.95, 39.65, 39.10, 38.95, 38.65, 37.60, 37.15])
    return z - .85 * ramp(a, 1.8, 2.5) if bowed else z


def wreath(q, bowed):
    a, s = round_(q)
    g, k = locks(ring_c(q))
    top = upper(a) + .36 * (hash_(k, 5.0) - .5) + .22 * (g - .5)
    low = lower(a, bowed) + .55 * (hash_(k, 17.0) - .6) - .60 * (g - .5)
    t = clamp((top - q[..., 2]) / (top - low))
    t = np.minimum(t * np.maximum(top - low, .1) / 1.55, 1) if np.ndim(t) else t                  # thickest where it was cut, close to the skull from there down
    off = .20 + (.46 + .14 * exact.sq(exact.cos(a))) * np.sqrt(np.maximum(1 - t, 0)) + .26 * (hash_(k, 9.0) - .5)
    d = tufts(q, SKULL(q) - off - .13 * (g - .6), *TUFTS)
    return S.smax(S.smax(d, (q[..., 2] - top) * .8, .30), (low - q[..., 2]) * .9, .10) * .75


@draws(Person, 'hair_tonsure')
def tonsure(self):
    under_head(self, core=laid(self))                                      # lying, the neck cuts what is behind it
    bowed = self.b.pose.nod > .5
    self.add('hair_tonsure', 'tn_ring', 'head', lambda q: wreath(q, bowed), 'strand', ((0, -.1, 38.9), 4.4))
    return self


adds('hair', 'hair_tonsure', cut=('under',))
listing.NEEDS_CHEST.append('hair_tonsure')


@paints('tn_ring')
def _(P):
    a, s = round_(P.r)
    on = combed(P, ('tn_ring',), ring_c, base=.55, span=3.1, rough=1.1)
    P.light(on & (np.abs(P.z - upper(a) + .25) < .22) & (np.mod(np.floor(ring_c(P.r) / WIDE), 2) == 0), .9)              # where it turns over the rim


@ends('hair_tonsure')
def _(E):
    tidy(E)
    shut_(E)
