"""Three lead seals on a hempen cord round the neck, each struck with a ring and each hung to its own length, the cord's ends out beneath."""
import exact
from lib_small import *

# the cord from its lowest place on the breast over a shoulder, outside any collar, to the middle of the back
LINE = ((0, 3.4, 29.9), (1.4, 3.2, 31.1), (2.6, 2.3, 32.5), (3.2, .8, 33.7), (3.15, -.9, 33.9), (2.4, -2.7, 33.0), (1.0, -3.5, 32.4), (0, -3.6, 32.3))
OFF = .95
HUNG = ((1, 2.35, 2.1, 6), (-1, 2.35, 3.1, 8), (1, 0, 2.65, 10))                    # (side, how far out along the cord, cord let down, how wide a seal)


@draws(Person, 'seals')
def seals(self):
    self.add('seals', 'sl_skin', 'chest', lambda p: np.maximum(self.trunk(p) - .8, 22.5 - self.q('chest', p)[..., 2]) * .9, 'dark', ((0, 0, 29.0), 8.8), free=True)
    up = 1.2 if lying(self) else 0
    rest = {s: spline([(x * s, y, z + up * max(0, y) / 3.4) for x, y, z in LINE]) for s in SIDES}
    self.ways = {s: settle(self, where_(self, 'chest', rest[s]), OFF) for s in SIDES}
    self.outs = {s: out_of(self, self.ways[s]) for s in SIDES}
    self.hung = []
    for s, x, long, size in HUNG:
        i = int(np.argmin(np.abs(np.abs(rest[s][:len(rest[s]) // 2, 0]) - x)))
        self.hung.append((s, fall(self, self.ways[s][i], long * (.75 if up else 1) + size * .45 / TEX, OFF), long, size))
    return self


adds('chest', 'seals')
LEAD = dict(A=look.METAL[4], a=look.SOOT[7], b=look.METAL[3], m=look.SOOT[5], d=look.SOOT[4], c=look.SOOT[2])
SEAL = {6: ('.AAab.', 'Abccbm', 'acbbcm', 'acbmcd', 'bmccmd', '.mmdd.'),
        8: ('..AAaa..', '.Abccbm.', 'Abcbbcbm', 'Acbbbbcm', 'acbbmmcm', 'abcmmcmd', '.bmccmd.', '..mddd..'),
        10: ('...AAaa...', '.AAbbbbbm.', '.Abbccbbm.', 'Abbcbbcbbm', 'Abcbbbbcbm', 'abcbbmmcmd', 'abbcmmcmmd', '.bbbccmmd.', '.mbbmmmdd.', '...mddd...')}
LAID = {6: ('.AAab.', 'Abccbm', 'bbccmd', '.mmdd.'), 8: ('..AAab..', 'Abbccbbm', 'abcbmcmd', 'bbbccmmd', '..mddd..'), 10: ('..AAaaab..', 'Abbccccbbm', 'abcbbbbcbm', 'abcbmmmcmd', 'bbbccccmmd', '..mmdddd..')}
HEMP = look.LINEN


@ends('seals')
def _(E):
    T, s_ = Lay(E), E.s
    hemp = lambda k, x, y: HEMP[min(max(int(3.1 + 1.6 * T.light(x, y) + (.8 if k % 4 < 2 else -.6)), 1), 5)]
    lie, front = E.name == 'lying', E.seen('chest', (0, 1, 0)) > .3
    beside = E.facing == 'e' and not lie                                          # from the side only their right side of it is seen
    for s in SIDES[:1] if beside else SIDES:
        out = exact.by(s_.outs[s], TOWARD_)
        thread(T, s_.ways[s], hemp, keep=lambda i: out[i] > 0, heavy=True)
    if exact.by(s_.outs[1][-1], TOWARD_) > .3 and not lie:                                 # the knot it is tied with
        T.stamp(T.at(s_.ways[1][-1]) + (0, .5), ('.hh.', 'hmmd', '.dhd', 'h..h'), dict(h=HEMP[5], m=HEMP[4], d=HEMP[2]), s_.ways[1][-1], heavy=True)
    if lie or front or beside:
        for s, way, long, size in s_.hung if not beside else s_.hung[::2]:
            thread(T, way[:max(int(long / .12), 2)], hemp, slack=3 if front else .9, heavy=True)
        for s, way, long, size in s_.hung if not beside else s_.hung[::2]:
            a, P, tall = T.at(way[-1]), way[-1], len(SEAL[size])
            if lie:
                T.stamp(a, LAID[size], LEAD, P, slack=2, heavy=True)
            elif front:
                T.stamp(a + (0, tall / 2 + 1), ('h.h', 'h.h', '..h'), dict(h=HEMP[4]), P, slack=3)
                T.stamp(a, SEAL[size], LEAD, P, slack=3, heavy=True)
            else:                                                                 # edge on, the largest over the others
                T.stamp(a, ('.a.',) + ('Abd',) * (tall - 2) + ('.d.',), LEAD, P, heavy=True)
    T.inked()
