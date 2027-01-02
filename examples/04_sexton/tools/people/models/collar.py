"""A small stiff collar of bone linen, set in pleats and standing round the neck, tied at the throat with a black ribbon."""
import exact
from lib_small import *

PLEATS, OFF = 24, .9
# round the neck from the throat (0) to the nape (pi): how far out and how high its foot stands, and how far out and up from there its edge
TURN_ = (0, .7, 1.57, 2.4, 3.142)
FOOT_R, FOOT_Z = (2.85, 2.9, 2.5, 2.65, 2.7), (31.8, 32.5, 34.4, 33.8, 33.4)
OUT_R, UP_Z = (.25, .3, .45, .6, .65), (2.0, 1.9, 1.6, 2.1, 2.5)
NECK_ = sdf.capsule((0, -.5, 33.0), (0, .3, 36.4), 1.42)


def eased(x, xs, ys):
    """`np.interp` without its corners."""
    xs, ys = np.array(xs, float), np.array(ys, float)
    i = np.clip(np.searchsorted(xs, x) - 1, 0, len(xs) - 2)
    m = np.gradient(ys, xs)
    m[0] = m[-1] = 0
    h = xs[i + 1] - xs[i]
    t = np.clip((x - xs[i]) / h, 0, 1)
    return (2 * exact.cube(t) - 3 * exact.sq(t) + 1) * ys[i] + (exact.cube(t) - 2 * exact.sq(t) + t) * h * m[i] + (3 * exact.sq(t) - 2 * exact.cube(t)) * ys[i + 1] + (exact.cube(t) - exact.sq(t)) * h * m[i + 1]


@draws(Person, 'collar')
def collar(self):
    skin = lambda p: np.minimum(self.trunk(p) - .8, NECK_(self.q('chest', p)))
    self.add('collar', 'cl_skin', 'chest', lambda p: np.maximum(skin(p), 28.0 - self.q('chest', p)[..., 2]) * .9, 'dark', ((0, 0, 32.6), 6.8), free=True)
    self.th = th = np.linspace(-np.pi, np.pi, 1440, endpoint=False)
    at = lambda v: eased(np.abs(th), TURN_, v)
    turn = np.array(self.b.seg['chest'].m).T
    foot = where_(self, 'chest', np.stack([at(FOOT_R) * exact.sin(th), -.3 + at(FOOT_R) * exact.cos(th), at(FOOT_Z)], -1))
    deep = self.trunk(foot) < OFF
    foot[deep] = settle(self, foot[deep], OFF)
    self.foot, self.up = foot, exact.by(np.stack([at(OUT_R) * exact.sin(th), at(OUT_R) * exact.cos(th), at(UP_Z)], -1), turn)
    self.away = exact.by(np.stack([exact.sin(th), exact.cos(th), 0 * th], -1), turn)
    return self


adds('chest', 'collar')
LINEN_, BLACK = look.BONE, look.SOOT
TIE = ('.kmkk.', '..kk..', '.mkmk.', '.mk.mk', 'mk..mk', 'kk...k')


@ends('collar')
def _(E):
    T, c = Lay(E), E.s
    up = np.linspace(0, 1, 60)
    P = c.foot[None] + up[:, None, None] * c.up[None]                              # (up it, round it)
    at, near = np.floor(T.at(P)).astype(int), exact.by(P, TOWARD_)
    seen = {}                                                                     # of its two sides, what is nearest at each texel
    for j in range(len(up)):
        for i in range(len(c.th)):
            k = (at[j, i, 0], at[j, i, 1])
            if k not in seen or near[j, i] > near[seen[k]]:
                seen[k] = (j, i)
    linen = lambda step, lo=0, hi=5: LINEN_[min(max(int(step + .5), lo), hi)]
    across = c.th / (2 * np.pi) * PLEATS % 1                                       # where in its pleat each place round it is
    for (x, y), (j, i) in seen.items():
        out = exact.by(c.away[i], TOWARD_) > 0
        fold = min(int((1 - across[i] if out else across[i]) * 3), 2)              # from the light: the dip, the crest, its far side
        if up[j] < .12 and out:
            T.put(x, y, BLACK[2 if fold % 2 else 3], P[j, i], .5, None, True)       # the ribbon it is drawn in by
        elif up[j] <= .8 or fold:                                                  # its edge dips between two pleats
            T.put(x, y, linen((2.0, 4.8, 4.0)[fold] + (T.light(x, y) - .6) * 1.6 - (0 if out else 1.6)), P[j, i], .5, None, True)
    # what is seen down inside it, but for the neck: the pleats running in, and darker the deeper
    rim = T.at(P[-1])
    mid = (rim.min(0) + rim.max(0)) / 2
    far, round_ = ln(rim - mid), exact.angle(*(rim - mid).T[::-1])
    neck = np.where(E.frame.hit, NECK_(c.q('chest', E.frame.point.reshape(-1, 3))).reshape(T.h, T.w), 9.0)
    for y, x in np.argwhere(~T.on & E.frame.hit & (neck > .05)):
        dx, dy = x + .5 - mid[0], y + .5 - mid[1]
        i = int(np.argmin(np.abs(np.mod(round_ - exact.angle(dy, dx) + math.pi, 2 * math.pi) - math.pi)))      # the nearest way round
        deep = 1 - math.hypot(dx, dy) / max(far[i], 1e-6)
        if deep > 0:
            T.put(x, y, linen(3.0 - deep * 5 + (T.light(x, y) - .6) - (.9 if across[i] < .4 else 0), 1, 3), None, 0, None, True)
    if E.name != 'lying' and E.seen('chest', (0, 1, 0)) > .3:
        tie = c.foot[len(c.th) // 2]
        T.stamp(T.at(tie) + (0, 3), TIE, dict(k=BLACK[2], m=BLACK[5]), tie, slack=2)
    T.inked()
