"""An officer's cap: a red band no wider than the head, a low crown that stands up stiff before, piped in red there, and slumps soft over the back of
the head, a short glossed peak that dips over the brow under a brass cord, and the Assize's bell."""
import exact
from hook import *
from lib_hats import settled
from cut import *

C = (0, -.02)
LOW = lambda q: q[..., 2] + .17 * np.minimum(q[..., 1], 0)                   # heights are told along the cap: it is worn level over the brow, and pushed up behind


def round_of(q, r, k=.45, deep=.97):
    """How far out of a ring of radius `r` about the head: half way from a turned one to an eight-sided one."""
    x, y = np.abs(q[..., 0]), (q[..., 1] - C[1]) * deep
    ay = np.abs(y)
    eight = np.maximum(np.maximum(x, ay), (x + ay) * .7071 * .985)
    return (1 - k) * exact.hypot(x, y) + k * eight - r


lid = lambda y: exact.interp(y, [-3.1, -2.4, -1.4, 0, 1.5, 3.2], [41.62, 41.68, 41.78, 41.94, 42.28, 42.84])      # the top, from the nape to the front
top_ = lambda q: (q[..., 2] - lid(q[..., 1])) * .88
wide = lambda q: 2.80 + .42 * ramp(q[..., 1], -2.2, 2.2) * ramp(q[..., 2], 40.6, 42.2)      # the crown spreads over the band before, and not behind
peak_r = lambda q: exact.hypot(q[..., 0] * 1.13, q[..., 1] - .15)


@draws(Head, 'peaked')
def peaked(self):
    L, b = 'hat', 'head'
    self.add(L, 'hp_band', b, lambda q: np.maximum(np.maximum(round_of(q, 2.94), np.abs(LOW(q) - 40.44) - .70), top_(q) + .22) * .93, 'law', ((0, 0, 40.3), 3.3))
    crown = lambda q: smax_(np.maximum(round_of(q, wide(q), deep=1.05), 40.6 - LOW(q)), top_(q), .35) * .85
    self.add(L, 'pk_crown', b, crown, 'black', ((0, .1, 41.6), 4.0))
    self.add(L, 'pk_pipe', b, lambda q: np.maximum(np.maximum(np.abs(round_of(q, wide(q) - .02, deep=1.05)) - .20, np.abs(top_(q) + .17) - .19), .1 - q[..., 1]) * .85, 'law', ((0, 1.2, 42.2), 3.9))

    def peak(q):
        x, z, r = q[..., 0], q[..., 2], peak_r(q)
        fall = 39.90 - .50 * np.maximum(r - 2.75, 0) + .13 * x * x
        return np.maximum(np.maximum(np.abs(z - fall) - .23, r - 3.68), 1.5 - q[..., 1]) * .7
    self.add(L, 'pk_peak', b, peak, 'rubber', ((0, 2.6, 39.6), 3.4))
    self.add(L, 'pk_bell', b, hull((0, 3.02, 41.35), [((0, 1, -.10), .36), ((0, -1, 0), .8), ((.95, 0, .30), .72), ((0, 0, 1), .80), ((0, 0, -1), .74)]), 'brass', ((0, 3.02, 41.3), 1.4))
    self.add(L, 'pk_beam', b, cornered((0, 3.02, 40.28), (1.10, .34, .22), .03), 'brass', ((0, 3.02, 40.3), 1.3))
    for s in SIDES:
        self.add(L, 'pk_button', b, sdf.sphere((2.62 * s, 1.30, 40.05), .42), 'brass', ((2.62 * s, 1.3, 40.05), .6))
    return self


def smax_(a, b, k):
    return -smin(-a, -b, k)


@paints('hp_band', 'pk_crown', 'pk_pipe', 'pk_peak', 'pk_bell', 'pk_beam')
def _(P):
    b, c, p, k, z = P.on('hp_band'), P.on('pk_crown'), P.on('pk_pipe'), P.on('pk_peak'), LOW(P.r)
    P.shift += np.where(b, (P.fbm(.8, 61) - .5) * 1.1, 0)                                # worn wool
    P.as_(b & (np.abs(z - 40.16) < .19) & (P.y > 1.2) & (P.ax > 1.0), 'brass')            # the cord from button to button
    P.dark(b & (P.y < 1.2) & (np.abs(z - 39.94) < .2), 1.2)                              # sweat along its foot
    P.dark(b & (P.fbm(.8, 5) > .60), 1.0)
    P.dark(c & (P.n[..., 2] > .6) & (np.abs(exact.hypot(P.x, P.y + .35) - 2.75) < .32) & (P.y > .8 - .35 * P.x), 1.0)      # the top sinks behind the stiff front
    P.dark(c & (P.n[..., 2] > .3) & (np.abs(P.y + 1.15 + .22 * P.x + .10 * exact.sq(P.x)) < .19) & (P.x < 1.7), 1.2)       # and folds where it slumps
    P.dark(c & (P.y < -1.7), .8)
    wall = c & (P.n[..., 2] < .5) & (P.y > 0)
    P.light(wall & (np.abs(np.abs(exact.angle(P.x, P.y)) - .62) < .05), 1.1)                 # two seams up the front
    P.dark(p & (P.fbm(.6, 21) > .60), 1.1)                                               # the piping is rubbed
    r = peak_r(P.r)
    P.as_(k & (np.abs(r - 3.33) < .20) & (P.x > -1.0) & (P.x < 1.9) & (P.n[..., 2] > .2), 'iron')      # one gleam along the peak, from the light's side
    P.dark(k & ((r > 3.56) | (P.n[..., 2] < .1)), 1.6)                                    # its lip and its underside are dark
    P.dark(P.on('pk_bell') & (np.abs(P.z - 40.90) < .13), 1.6)                           # the bell's lip


@ends('peaked')
def _(E):
    settled(E)
