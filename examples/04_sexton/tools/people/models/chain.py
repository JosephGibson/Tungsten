"""A chain of office: brass links over both shoulders to a disc on the breast, struck with the parish's sign."""
import exact
from lib_small import *

# where it lies, from over the disc to a shoulder and round to the middle of the back: (out, ahead, up) on the lean man
LINE = ((0, 3.4, 28.9), (1.3, 3.3, 29.3), (2.55, 2.8, 30.5), (3.35, 2.1, 32.2), (3.9, .7, 33.6), (3.95, -.9, 33.9), (3.3, -2.5, 32.8), (1.8, -3.5, 31.2), (0, -3.7, 30.6))
OFF = 1.0


@draws(Person, 'chain')
def chain(self):
    self.add('chain', 'cn_skin', 'chest', lambda p: np.maximum(self.trunk(p) - .82, 25.0 - self.q('chest', p)[..., 2]) * .9, 'dark', ((0, 0, 29.8), 8.0), free=True)
    up = 1.3 if lying(self) else 0                                                 # on someone lying it has slid up toward the neck, off the bust's far side
    self.ways = {s: settle(self, where_(self, 'chest', spline([(x * s, y, z + up * max(0, y) / 3.4) for x, y, z in LINE])), OFF) for s in SIDES}
    self.outs = {s: out_of(self, self.ways[s]) for s in SIDES}
    self.pins = {s: settle(self, where_(self, 'chest', (3.75 * s, 1.1, 33.2)), OFF)[0] for s in SIDES}
    self.disc = fall(self, self.ways[1][0], 1.75, OFF)[-1]
    return self


adds('chest', 'chain')
# a link as it is seen flat, by how the chain runs there: level, falling to the right, to the left, each again but steeper, upright. Between two, one seen on edge
FLAT = {'-': ('.hhh.', 'h...d', 'h...d', '.ddd.'), '\\': ('.hh..', 'h..h.', 'h...d', '.d..d', '..dd.'), '/': ('..hh.', '.h..d', 'h...d', 'h..d.', '.dd..'),
        'l': ('.hh..', 'h..d.', 'h..d.', '.h..d', '..dd.'), 'j': ('..hh.', '.h..d', '.h..d', 'h..d.', '.dd..'), '|': ('.hh.', 'h..d', 'h..d', 'h..d', '.dd.')}
EDGE = {'-': ('hhh', 'ddd'), '\\': ('hh', 'dd'), '/': ('hh', 'dd'), 'l': ('hd', 'hd'), 'j': ('hd', 'hd'), '|': ('hd', 'hd')}
OTHER_WAY = {'\\': '/', '/': '\\', 'l': 'j', 'j': 'l'}
STUD = ('.hh.', 'hhhm', 'hmmd', '.dd.')                                            # what holds it at a shoulder
CLASP = ('.hhhh.', 'hmkkmd', 'hmkkmd', '.dddd.')                                   # and what it is put on by, behind
# the disc: three bars, the middle the tallest, under half a ring and clear of it. Upright, on someone lying, and from the side
DISC = ('...hhhhh...', '..mmmmmmm..', '.hmkkkkkmm.', 'hmkmmmmmkmd', 'hmkmmkmmkmd', 'hmmkmkmkmmd', 'mmmkmkmkmmd', 'mmmkmkmkmmd', '.mmkmkmkmd.', '..mmmmmmd..', '...ddddd...')
LAID = ('...hhhhh...', '.hmkkkkkmm.', 'hmkmmmmmkmd', 'mmmkmkmkmmd', '.mmkmkmkmd.', '...ddddd...')
SIDE = ('.h', 'hh', 'hm', 'hm', 'hm', 'hm', 'hm', 'md', 'md', '.d')


def runs(h):
    """Which of the headings a stretch of it has."""
    a = math.degrees(math.atan2(abs(h[1]), abs(h[0])))
    down = h[0] * h[1] > 0
    return '-' if a < 20 else '|' if a > 80 else ('\\' if down else '/') if a < 58 else ('l' if down else 'j')


@ends('chain')
def _(E):
    T, c, brass = Lay(E), E.s, look.GILT
    even, flat = E.facing in 'sn' and E.name != 'lying', .3

    def tones(at, lift=0.0):                                                      # a link is one thing: the light falls on it as a whole
        t = lambda k: T.tone(brass, 1.9, 4.1, T.light(*at), k + lift)
        return {'h': t(1.1), 'm': t(0), 'd': t(-1.1), 'k': brass[0]}

    for s in SIDES[:1] if even else SIDES:                                        # seen straight on, one side is drawn and the other is the same turned about
        way, out = c.ways[s], exact.by(c.outs[s], TOWARD_)
        at = T.at(way)
        long = exact.total(ln(np.diff(at, axis=0))) - 6.4
        laid = []
        for i, (a, P, h) in enumerate(evenly(at, np.concatenate([way, out[:, None]], 1), long / (2 * max(round(long / 7.8), 1)), 3.4)):
            thin = P[3] < flat                                                    # over the crest, or down the front of someone seen from the side: its thickness is all there is
            if P[3] > (flat if even or E.facing == 'se' or s < 0 and E.facing == 'e' else .08) and T.sees(P[:3], .9):
                laid.append((i % 2, a, P[:3], runs(h), EDGE if i % 2 or thin else FLAT))
            elif laid:                                                            # past the shoulder: no odd bit of it beyond the gap
                break
        for on_edge in (0, 1):
            for e, a, P, k, links in laid:
                if e == on_edge:
                    T.stamp(a, links[k], tones(a, .2 - .8 * e), P, heavy=True)
                    if even:
                        w, mid = len(links[k][0]), round(T.at(c.ways[1][0])[0])
                        x0 = int(math.floor(a[0] - (w - 1) / 2 + .001))
                        b = (2 * mid - x0 - w + (w - 1) / 2, a[1])
                        T.stamp(b, links[OTHER_WAY.get(k, k)], tones(b, .2 - .8 * e), P, slack=9, heavy=True)
    for s in SIDES:
        if exact.by(c.outs[s][int(np.argmin(ln(c.ways[s] - c.pins[s])))], TOWARD_) > .12:
            a = T.at(c.pins[s]) - (.5 * (s > 0 and even), 0)
            T.stamp(a, STUD, tones(a, .4), c.pins[s], heavy=True)
    if exact.by(c.outs[1][-1], TOWARD_) > flat:
        a = T.at(c.ways[1][-1])
        T.stamp(a, CLASP, tones(a, .2), c.ways[1][-1], heavy=True)
    full = {k: (lambda x, y, r=r: T.tone(brass, 2.5, 4.5, T.light(x, y), r)) for k, r in (('h', 1.0), ('m', 0), ('d', -1.5))}
    full['k'] = brass[0]
    front = E.seen('chest', (0, 1, 0)) > .3
    if E.name == 'lying' or front or E.facing == 'e':
        rows, across = (LAID, -.5) if E.name == 'lying' else (DISC, -.5) if front else (SIDE, .6)
        T.stamp(T.at(c.disc) + (across, 0), rows, full, c.disc, slack=2, heavy=True)
    T.inked()
