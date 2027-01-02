"""Knuckle bones on a cord right round the neck, over any collar, every fifth an iron bead, and from the lowest the parish's sign in brass."""
import exact
from lib_small import *

# the cord from its lowest place on the breast over a shoulder, outside any collar, to the middle of the back
LINE = ((0, 3.6, 28.5), (.75, 3.6, 29.6), (1.75, 3.2, 31.0), (2.7, 2.2, 32.5), (3.2, .8, 33.7), (3.15, -.9, 33.9), (2.4, -2.7, 33.0), (1.0, -3.5, 32.4), (0, -3.6, 32.3))
OFF, DROP = .98, 2.35                                                      # off the skin, over what is worn; the sign let down under the lowest bead
BRASS_, IRON_, W_ = look.BRASS, look.SOOT, look.BONE
BEAD, LARGE = ('aab', 'abb', 'bcc'), ('.aa.', 'aabb', 'abbc', '.cc.')
# the parish's sign, three bars under a half ring, one size on everyone: seen square, turned, and laid on someone lying
SIGN = {'s': ('..ggggg..', '.gh...hd.', 'gg..h..dd', 'g...h...d', '..g.h.d..', '..g.h.d..', '..g.h.d..', '..g.h.d..', '..g.h.d..'),
        'se': ('.ggggg.', 'gh...hd', 'g..h..d', 'g..h..d', '.g.h.d.', '.g.h.d.', '.g.h.d.', '.g.h.d.', '.g.h.d.'),
        'e': ('gg', 'gg', 'hd', 'hd', 'hd', 'hd', 'hd', 'hd')}
# and on the breast of someone lying: its bars toward their feet, wherever those are
LAID = {'s': ('.ggggg.', 'g..h..d', '.g.h.d.', '.g.h.d.', '.g.h.d.'), 'n': ('.g.h.d.', '.g.h.d.', '.g.h.d.', 'g..h..d', '.ggggg.'), 'e': ('.gggggg.', 'g.......', 'ghhhhhhh', 'g.......', '.dddddd.')}
LAID.update(se=LAID['s'], ne=LAID['n'])
GOLD = dict(g=BRASS_[4], h=BRASS_[5], d=BRASS_[3])


@draws(Person, 'rosary')
def rosary(self):
    self.add('rosary', 'ro_skin', 'chest', lambda p: np.maximum(self.trunk(p) - .8, 21.5 - self.q('chest', p)[..., 2]) * .9, 'dark', ((0, 0, 28.6), 9.2), free=True)
    up = 1.2 if lying(self) else 0
    self.ways = {s: settle(self, where_(self, 'chest', spline([(x * s, y, z + up * max(0, y) / 3.4) for x, y, z in LINE])), OFF) for s in SIDES}
    self.outs = {s: out_of(self, self.ways[s]) for s in SIDES}
    self.hung = fall(self, self.ways[1][0], DROP * (.8 if up else 1), OFF)
    return self


named('rosary')


def told(at, first):
    """Where its beads sit down one side, the next as near as leaves one dark texel between: [(which point of the way, whether a large one)]."""
    out, last, n = [], at[0], 0
    big = first
    for i, p in enumerate(at):
        large = (n + 1) % 5 == 0
        room = (4 if big else 3) / 2 + (4 if large else 3) / 2 + 1
        if np.abs(p - last).max() >= room:
            n += 1
            out.append((i, large))
            last, big = p, large
    while out and np.abs(at[out[-1][0]] - at[-1]).max() < (4.5 if out[-1][1] else 4):      # and one in the middle of the back, that both sides meet at
        out.pop()
    return out + [(len(at) - 1, False)]


@ends('rosary')
def _(E):
    T, s_ = Lay(E), E.s
    lie, front = E.name == 'lying', E.seen('chest', (0, 1, 0)) > .3
    beside = E.facing == 'e' and not lie                                       # from the side only their right side of it is seen
    sides = SIDES[:1] if beside else SIDES
    out = {s: exact.by(s_.outs[s], TOWARD_) for s in sides}
    for s in sides:
        thread(T, s_.ways[s], lambda k, x, y: look.LINEN[1], keep=lambda i, s=s: out[s][i] > .14)

    def bead(p, large):
        a = T.at(p)
        k = T.light(*a)
        d = (0 if k > .55 else 1 if k > .22 else 2)
        r, hi = (IRON_, 7) if large else (W_, 5)
        T.stamp(a, LARGE if large else BEAD, dict(a=r[hi - d], b=r[hi - 1 - d], c=r[hi - 2 - d - large]), p, slack=1.4, heavy=True)
    for s in sides:
        for i, large in told(T.at(s_.ways[s]), True):
            if out[s][i] > .12:
                bead(s_.ways[s][i], large)
    P = s_.hung[-1]
    if front or beside or lie and float((exact.by(out_of(s_, P), TOWARD_))[0]) > .30:       # past the crest of a breast that lies turned away it is not seen
        a = T.at(P)
        if lie:
            T.stamp(a, LAID[E.facing], GOLD, P, slack=3, heavy=True)
        else:
            T.stamp(a + ((.6, 0) if beside else (0, 0)), SIGN[E.facing], GOLD, P, slack=3, heavy=True)
        bead(s_.ways[1][0], True)
    T.inked()
