"""What shows of a head of hair in a hood: on the brow, at the temples and beside the cheeks, never behind. Four of them, and a style
names which is its own (`people.UNDER_HOOD`), so that a hooded person is still dark, white or red, and shorn or not."""
import exact
from hairs import *
NONE_ = 60                                                                # a line over the crown: nothing hangs there
INSIDE = lambda q: S.E_((0, -.12, 38.3), (2.7, 3.0, 3.1))(q)                # no hood is narrower: above the jaw nothing stands out through one


def shut(E):
    """So little of it is seen that ink would be all of it: its edge is its own dark step instead, dyed with the rest."""
    a = E.img
    edge = (a[..., 3] > 0) & (a[..., :3] == [int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)]).all(-1)
    a[edge, :3] = [int(STRAND[1][i:i + 2], 16) for i in (1, 3, 5)]
    brows(E)


def in_hood(name, line, c, off=.26, upto=1.3, **k):
    def build(self):
        under_head(self)
        self.add(name, 'v_' + name, 'head', lambda q: np.maximum(scalp(q, off, lambda a, s: np.where(a < upto, line(a, s), NONE_), c, **k), np.where(q[..., 2] > 36.2, INSIDE(q), -9.0)), 'strand', ((0, 0, 38.6), 4.4), 'h', .4)
        return self
    draws(Head, name)(build)
    paints('v_' + name)(lambda P: strands(P, ('v_' + name,), c))
    adds('hair', name)
    ends(name)(shut)


fringe_c = lambda q: thrown(q, .95)
long_c = lambda q: flow(q, 0.0, back=.12)
crop_c = lambda q: exact.angle(q[..., 0], q[..., 2] - 37.2) * 2.9 + .12 * q[..., 1] + 20
tied_c = lambda q: exact.angle(q[..., 0], q[..., 1] + .4) * 2.9 + 20
# thrown over the brow in points, off the parting
in_hood('hooded_fringe', lambda a, s: exact.interp(a, [0, .40, .75, 1.0, 1.3], [39.75, 39.85, 39.35, 38.3, 37.9]) + .55 * exact.exp(-exact.sq((a * s - .40) / .24)) - points_(a, s, .29, .0, .75, 21.0, -1), fringe_c)
# shorn: a straight dark edge
in_hood('hooded_crop', lambda a, s: exact.interp(a, [0, .40, .75, 1.0, 1.3], [39.80, 39.85, 39.75, 38.5, 38.2]) - points_(a, 1, .21, .0, .25, 31.0), crop_c, off=.16, wide=.62, uneven=.15)
# parted in the middle, a lock down beside each eye and along the cheek to the jaw
LOCKS_ = lobes(((.52, -.12, 38.75), (1.98, 2.72, 2.74)), ((-.52, -.12, 38.75), (1.98, 2.72, 2.74)), k=.35)      # close to the skull: further out it stood round the cloth's edge
BESIDE = [((1.98 * s, 1.55, 39.4), (1.72 * s, 1.75, 34.3 + .5 * (s > 0)), .55) for s in (1, -1)]
in_hood('hooded_long', lambda a, s: exact.interp(a, [0, .14, .34, .50, .62, .74, 1.0, 1.3], [40.7, 40.3, 39.8, 39.2, 36.6, 33.0, 33.0, 33.0]), long_c, off=.14, uneven=.2, shape=lambda q: tufts(q, LOCKS_(q), *BESIDE))
# drawn back under it; at each temple a wisp has come loose
in_hood('hooded_tied', lambda a, s: exact.interp(a, [0, .50, .60, .68, .86, 1.0, 1.3], [40.25, 40.0, 38.9, 36.9, 36.3, 38.2, 38.6]) - .5 * (s > 0) * ((a > .66) & (a < .9)), tied_c, off=.30, uneven=.2)
