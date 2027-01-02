"""What the hoods and the capes share: a place that is the head's above and the chest's below, so cloth bends with a bow; the shoulders of whoever
is under it; the folds that a drawn cord makes."""
from cloth import *
import exact
import skull as S


def between(self, p, lo=33.9, hi=36.3):
    """Where a point is on what hangs from the head to the shoulders: the chest's own place below `lo`, the head's above `hi`."""
    c, h = self.q('chest', p), self.q('head', p)
    return c + (h - c) * ramp(c[..., 2], lo, hi)[..., None]


def round_the_neck(q):
    """Round it, 0 ahead, plus to their left."""
    return exact.angle(-q[..., 0] / 1.25, q[..., 1] + .4)


def shoulders(me, q, down=.45, fat=1.55):
    """The upper body under cloth laid over both shoulders, `down` the upper arms."""
    d = smin(me.rib(q), me.yoke(q), 1.8)
    for s in SIDES:
        d = smin(d, sdf.capsule(plus(SHOULDER[s], (0, 0, -.35)), plus(mix(SHOULDER[s], ELBOW[s], down), (.05 * s, 0, 0)), fat)(q), 1.2)
    return d


def under_all(self, me, ears=False):
    """What cuts a hood: the head, the neck, and the chest in its clothes."""
    self.parts.clear()
    self.add('under', 'u skull', 'head', lambda q: S.skull(q, 'man', ears=ears) + .10 - .16 * ramp(q[..., 2], 38.6, 39.6), 'skin', ((0, .7, 38.0), 4.8))
    self.add('under', 'u neck', 'chest', lambda q: S.neck_of(q), 'skin', ((0, 0, 34.7), 3.4))
    self.add('under', 'u trunk', 'chest', lambda p: me.trunk(p) - T1, 'cloth', ((0, 0, 26.5), 9.8), free=True)


def drawn_in(q, at, n, seed=0.0):
    """(1 on a fold to 0 between two, how deep) of cloth drawn in at a throat: rays from `at` (ahead, up) over the cheek and round to the nape."""
    a = exact.angle(q[..., 2] - at[1], at[0] - q[..., 1])
    k = n * (a + .10 * exact.sin(3.1 * a + seed)) / np.pi + seed
    return exact.raised(np.abs(exact.cos(np.pi * k)), 1.3), .5 + .7 * hash1(np.floor(k + .5), seed)
