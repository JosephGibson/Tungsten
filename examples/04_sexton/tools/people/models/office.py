"""The day's prayers on a strip of page-cloth, hung from the belt by two loops and weighted with a brass rod, a red initial at its head and the
parish's lead at its foot; and a narrower slip beside it. On someone low it falls over the lap, and is rolled up about its rod."""
import exact
from lib_back import *
listing.LOW_BELT.append('office')
WIDE, SLIP, CURL = 1.62, .68, 1.45                                            # half as wide as it is, the slip, the corner that has come off the rod
HIP_, LONG = 20.6, [15.0]
PG = look.MATERIALS['page'].ramp
made(of_page=M(PG, 2.0, 4.9, .05, 1.6), of_slip=M(PG, 1.6, 4.4, .05, 1.6), of_rod=M(BRS, 1.6, 5.4, .03, 2.0, gloss=1.1))


RIDGE = lambda along: -.55 + .105 * along


def ripple(across, along):
    """One slow fold, from the middle of its head to a side of its foot, deeper as it goes down."""
    k = ramp(along, .5, 9.0)
    return .42 * k * exact.exp(-exact.sq((across - RIDGE(along)) / .62))


@draws(Person, 'office')
def office(self):
    L, t = 'office', turn_of(self)
    self.strip = self.slip = None
    if behind(self) and t != 'lying':
        return self
    down = lambda z: HIP_ - (HIP_ - z) * LEGS
    m = np.array(self.b.seg['hips'].m)
    right, ahead, up = m[:, 0], m[:, 1], m[:, 2]
    if t == 'low':
        W, way = plumb(self, 0, [22.5, 21.9], WIDE)
        a = W[0]
        W = np.array([a + y * ahead + z * up for y, z in ((0, 0), (.75, -.8), (1.45, -2.1), (1.85, -3.9), (2.0, -5.9), (1.95, -7.4))])
        s = self.strip = Sheet(W, ahead + .5 * up, WIDE)
        s.add(self, L, 'of_strip', 'of_page')
        c = s.w[-1]
        self.roll = c
        self.parts.append(Part(L, 'of_roll#1', sdf.cylinder(tuple(c - (WIDE + .04) * right), tuple(c + (WIDE + .04) * right), .72, .1), 'of_slip', None, 0.0, (tuple(c), 2.2), self.b.seg['hips'].back))
        self.parts.append(Part(L, 'of_rod#1', sdf.capsule(tuple(c - 2.1 * right), tuple(c + 2.1 * right), .34), 'of_rod', None, 0.0, (tuple(c), 2.7), self.b.seg['hips'].back))
        return self
    sway = 1.3 if t == 'lying' else .10
    W, way = plumb(self, 0, np.linspace(22.5, down(7.7), 9), WIDE, sway=sway)
    s = self.strip = Sheet(W, way, WIDE, fold=ripple)
    LONG[0] = s.long
    off = lambda p: (lambda a, _, l, __: (CURL - (WIDE + a) - (s.long - l)) * .7)(*s.where(p))
    s.add(self, L, 'of_strip', 'of_page', extra=off)
    c = s.on(s.long - .05, out=.12)[0]
    ball = lambda p: np.minimum(sdf.capsule(tuple(c - (WIDE + .15) * right), tuple(c + (WIDE + .15) * right), .38)(p), np.minimum(ln(p - c - (WIDE + .3) * right), ln(p - c + (WIDE + .3) * right)) - .54)
    self.parts.append(Part(L, 'of_rod#1', ball, 'of_rod', None, 0.0, (tuple(c), WIDE + 1.2), self.b.seg['hips'].back))
    W, way = plumb(self, 3.15, np.linspace(22.2, down(12.9), 6), SLIP, sway=sway)
    q = self.slip = Sheet(W, way, SLIP)
    q.add(self, L, 'of_slip', 'of_slip', extra=lambda p: (lambda a, _, l, __: ((l - q.long + .95) * .62 - np.abs(a + .05)) * .8)(*q.where(p)))
    return self


named('office')


@paints('of_strip', 'of_slip')
def _(P):
    s, q = P.on('of_strip'), P.on('of_slip')
    a, l = P.field('across'), P.field('along')
    n = P.fbm(.45, 15)
    P.shift += np.where(s | q, (n - .5) * 1.0, 0)
    P.dark((s | q) & (P.fbm(.8, 44) > .66), .9)                                                    # stained
    P.dark(s & (l > 12.0) & (P.fbm(.6, 9) + .22 * (l - 12.6) > .5), .8)                            # and dirty at the foot
    P.dark(s & (l < .75), .9)                                                                     # under the belt's shade
    if P.frame.turn == 'level':
        d, k = a - RIDGE(l), ramp(l, .8, 5.0)
        P.light(s & (d > .12) & (d < .75), .9 * k)                                                 # the fold: its near side to the light, its far side from it
        P.dark(s & (d < -.12) & (d > -.85), 1.3 * k)
    x, v = WIDE + a, LONG[0] - l                                                                  # the corner off its rod: its back, and what it shades
    flap = s & (x < CURL) & (v < CURL) & (x + v > CURL)
    if P.frame.turn != 'low':
        P.dark(s & ~flap & (x < CURL + .34) & (v < CURL + .34) & (x + v > CURL), 1.6)
        P.place[flap] = 4.6
        P.place[flap & (x + v < CURL + .34)] = 5
    P.dark(q & (l < .75), .9)


SEAL = {8: ('..AAaa..', '.Abccbm.', 'Abcbbcbm', 'Acbbbbcm', 'acbbmmcm', 'abcmmcmd', '.bmccmd.', '..mddd..'), 6: ('.AAab.', 'Abccbm', 'acbbcm', 'acbmcd', 'bmccmd', '.mmdd.')}      # `seals.py`'s: lead, struck with a ring
LEAD = dict(A=look.METAL[4], a=look.SOOT[7], b=look.METAL[3], m=look.SOOT[5], d=look.SOOT[4], c=look.SOOT[2])
WORDS = ('......tt.tt', '......tttt.', '......ttt..', '......tt...', '.tttt.tttt.', '.tt.tttttt.', '.ttt.tt....', '.ttttt.ttt.', '.tttt.tt...', '.tt.ttttt..')
SAID = ('.ttt.', '.tt..', '.ttt.', '..tt.')
INITIAL = ('.rrr.', 'rr.rr', 'rr.rr', 'rrrrr', 'rr.rr', 'rR.Rr')                     # an A: the same letter when its picture is turned over for the west
HAND = dict(t=PG[1], o=PG[2], r='#a02a26', R='#801c1e')


@ends('office')
def _(E):
    calm(E)
    p, s = E.s, E.s.strip
    if s is None:
        return
    low, edge = E.name == 'low', E.facing == 'e' and E.name != 'lying'                              # from the side its edge alone is seen
    last = s.long - (1.0 if low else 4.6)
    lines, l, i = [], 1.35, 0
    while l < last:
        lines.append((l, WORDS[i] if i < 4 else WORDS[4 + (i * 7 + i // 3) % 6]))
        i += 1
        l += .667 if i % 3 or i < 4 else 1.333
    if not edge:
        written(E, 'of_strip', WIDE, lines, HAND)
    at, n = s.on(2.1, across=WIDE - 1.05, out=.2)
    if in_sight(E, at) and facing_(n) > .3:
        E.stamp(spot(E, at), INITIAL, HAND)
    if p.slip is not None:
        if not edge:
            written(E, 'of_slip', SLIP, [(1.2 + .667 * k + .667 * (k // 4), SAID[k % 4]) for k in range(9)], HAND)
        at, n = s.on(s.long - 2.9, across=.30, out=.7)
        if in_sight(E, at) and facing_(n) > .3:
            seat(E, spot(E, at), SEAL[6], LEAD, ring='lrud', normal=round_about(6, 6))
    if E.name != 'lying':
        for a in (-1.05, 1.05):
            at, n = s.on(0, across=a)
            seat(E, spot(E, at), ('Ll', 'Ll', 'Ll', 'lk', 'kk'), dict(L=HIDE_[5], l=HIDE_[3], k=HIDE_[1]), ring='lrd')
