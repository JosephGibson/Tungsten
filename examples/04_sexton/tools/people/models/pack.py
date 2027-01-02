"""What breathes for a stoker: two brass bottles held in an iron cradle, a valve on them with a lit dial and a wheel, and a ribbed hose that comes over
the left shoulder to a brass coupling at the throat, where it meets a mask or hangs. One size on every body."""
import exact
from lib_back import *
adds('chest', 'pack_hose')
RED = look.R['oxblood']
made(pk_hose=M(IRN, 1.1, 4.3, .0, 1.0, gloss=.6), pk_red=M(RED, .9, 3.7, .06, 1.6, gloss=.3), pk_ring=M(BRS, 1.3, 5.2, .03, 2.0, gloss=1.1), pk_iron=M(IRN, .8, 4.2, .06, 1.3, gloss=.7))
AX, R_, APART_ = 1.44, 1.38, 1.46                                             # how far out the bottles' middles are, how thick, how far from the middle
FOOT_, TOP_, HOOPS = 23.9, 31.75, (25.95, 30.45)
OVER = -1                                                                    # the shoulder the hose comes over: their left
CUT = 3.0                                                                    # the hose's knot where, seen from behind, it goes in under the hair: from there on it is in the other picture


def breather(self, w):
    """The hose, in posed places: up out of the valve, over the strap on that shoulder, and before the throat up into its coupling."""
    s = OVER
    b = loop(self, s)
    on = lambda x, z, off: np.array(self.b.at('chest', self.on_front(x, z, off)))
    out = [np.array(w.there((33.5, 1.3, -1.5))), np.array(w.there((34.3, 1.25, -2.5)))]
    over = [b.place(k, out=.17 + .60)[0] for k in (8.0, 6.7, 5.6)]
    front = [on(2.3 * s, 32.35, OFF + .62), on(1.05 * s, 31.98, 1.45), on(.15 * s, 32.2, 1.32), on(0, 32.8, 1.18)]
    return Pipe(out + over + front, .52)


@draws(Person, 'pack')
def pack(self):
    L = 'pack'
    w = self.at_pack = upright(self, L, 1.6, 24.5, 32.5)
    carried(self, L, 'pk_band')
    w.box('pk_board', (24.8, 32.8), (0, .55), 2.35, 'dark')
    for s in SIDES:
        c = s * APART_
        tank = sdf.capsule((FOOT_ + 1.2, AX, c), (TOP_, AX, c), R_)
        w.add('pk_tank', lambda q, tank=tank: np.maximum(tank(q), FOOT_ + .45 - q[..., 0]), 'brass', (28.2, AX, c), 5.0)
        w.add('pk_foot', sdf.cylinder((FOOT_, AX, c), (FOOT_ + .7, AX, c), 1.14, .05), 'dark', (FOOT_ + .4, AX, c), 1.5)
    for a in HOOPS:
        w.add('pk_hoop', lambda q, a=a: np.maximum(exact.hypot(q[..., 1] - AX, np.maximum(np.abs(q[..., 2]) - APART_, 0)) - R_ - .15, np.abs(q[..., 0] - a) - .30), 'dark', (a, AX, 0), 3.3)
        w.box('pk_bolt', (a - .36, a + .36), (AX + R_ - .1, AX + R_ + .40), .32, 'iron')
    w.box('pk_case', (32.5, 34.55), (.35, 2.5), 1.62, 'iron')
    w.add('pk_stem', sdf.cylinder((33.5, 1.4, 1.5), (33.5, 1.4, 2.4), .30), 'brass', (33.5, 1.4, 2.0), .7)
    w.add('pk_wheel', sdf.cylinder((33.5, 1.4, 2.12), (33.5, 1.4, 2.5), .90, .06), 'pk_red', (33.5, 1.4, 2.3), 1.1)
    h = breather(self, w)
    h.add(self, L, 'pk_hose', 'pk_hose', stop=CUT if behind(self) else 3.9)
    if behind(self):
        h.add(self, L, 'pk_gone', 'pk_hose', start=CUT, stop=5.4)
    a, b = np.array(w.there((33.45, 1.3, -1.45))), np.array(w.there((33.75, 1.3, -1.98)))
    self.parts.append(Part(L, f'pk_nut#{len(self.parts)}', sdf.cylinder(tuple(a), tuple(b), .74, .05), 'pk_ring', None, 0.0, (tuple((a + b) / 2), 1.1), self.b.seg['chest'].back))
    return self


@draws(Person, 'pack_hose')
def pack_hose(self):
    L = 'pack_hose'
    if turn_of(self) == 'lying':
        return self
    h = breather(self, upright(self, L, 1.6, 24.5, 32.5))
    if behind(self):                                                        # the shoulder's part alone, under the hair that falls over it
        h.add(self, L, 'pk_hose', 'pk_hose', start=2.3, stop=5.4)
        return self
    h.add(self, L, 'pk_hose', 'pk_hose', start=1.7)
    a, b = h.w[-1], h.w[-1] - h.w[-3]
    b = b / exact.length(b)
    self.joint = a + .35 * b
    self.parts.append(Part(L, 'pk_joint#1', sdf.cylinder(tuple(a - .5 * b), tuple(a + 1.1 * b), .78, .05), 'pk_ring', None, 0.0, (tuple(a + .3 * b), 1.6), self.b.seg['chest'].back))
    return self


named('pack')
named('pack_hose')


@paints('pk_band')
def _(P):
    paint_band(P, 'pk_band')


@paints('pk_hose')
def _(P):
    h, s = P.on('pk_hose'), P.field('along')
    P.dark(h & (np.mod(s, .9) < .32), 1.6)


@paints('pk_tank', 'pk_hoop', 'pk_case', 'pk_foot', 'pk_board')
def _(P):
    t, a, b, c = P.on('pk_tank'), P.x, P.y, P.z
    P.shift += np.where(t, (P.fbm(.6, 71) - .5) * .9, 0)
    P.dark(t & (P.fbm(.7, 5) + .22 * (26.4 - a) > .62), 1.0)                                      # soot, from below
    P.as_(t & (np.abs(a - 26.72) < .40) & (P.fbm(1.1, 19) > .34), 'pk_red')                       # a ring of paint, worn through: what they were filled with
    d = exact.hypot((c - 1.75) / .62, (a - 28.75) / .60)                                            # a dent, lit along its lower lip
    P.dark(t & (d < .85) & (a > 28.6), 1.5)
    P.light(t & (d < 1.15) & (a <= 28.6), 1.0)
    for k in HOOPS:                                                                             # what runs down from the iron
        P.dark(t & (a < k - .3) & (a > k - .75), .8)
    h = P.on('pk_hoop')
    P.light(h & (P.fbm(.9, 8) > .60), 1.0)


DIAL = {6: ('.HHHb.', 'HgGkgb', 'HGkGGb', 'HGkGGb', 'bgGGgb', '.bbbb.'), 5: ('.HHb.', 'HgGkb', 'HGkGb', 'HGkGb', 'bgGgb', '.bbb.')}
WHEEL = {6: ('.RRRr.', 'R#kk#r', 'RkHhkr', 'Rkhbkr', 'r#kk#r', '.rrrr.'), 5: ('.RRr.', 'R#k#r', 'RkHkr', 'Rkbkr', 'r#k#r', '.rrr.'), 4: ('.RR.', 'R##r', 'RHbr', 'Rhbr', 'r##r', '.rr.')}
SIGN_ = {7: ('.kkkkk.', 'k..k..k', 'k..k..k', '.k.k.k.', '.k.k.k.', '.k.k.k.'), 5: ('.kkk.', 'k.k.k', 'k.k.k', '.kkk.')}
JOINT = ('.HHHm.', 'Hk##kb', 'hHHmmb', '######', '.Hhmb.', '.hmmb.', '.mbbB.')            # an open pipe's end, its ring, and what holds the hose in it
INKS = dict(H=BRS[5], h=BRS[5], m=BRS[4], b=BRS[3], B=BRS[2], g=PHOS[5], G=PHOS[6], k=PHOS[2], R=RED[4], r=RED[3])


@ends('pack')
def _(E):
    calm(E)
    w = E.s.at_pack
    at = lambda *p: np.array(w.there(p))
    out, side = at(0, 1, 0) - at(0, 0, 0), at(0, 0, 1) - at(0, 0, 0)
    k = facing_(out)
    if k > .2:
        p = at(33.5, 2.5, 0)
        for a in (32.85, 34.2):                                                                 # four rivets
            for c in (-1.25, 1.25):
                q = at(a, 2.5, c)
                if in_sight(E, q):
                    E.stamp(spot(E, q), ('a', 'd'), dict(a=IRN[7], d=IRN[1]), middle=(0, 0))
        seat(E, spot(E, p), DIAL[6 if k > .7 else 5], INKS, lit='gGk', ring='lrud')
        p = at(28.75, AX + R_, -APART_)
        if in_sight(E, p):
            E.stamp(spot(E, p), SIGN_[7 if k > .7 else 5], dict(k=BRS[1]))
    elif k > -.3 and in_sight(E, at(33.5, 2.8, 0)):                                              # its light, from the side
        seat(E, spot(E, at(33.5, 2.75, .2)), ('Hg', 'Hg', 'hg', 'bg'), INKS, lit='g', ring='lud')
    k = facing_(side)
    if k > .4:
        p = at(33.5, 1.4, 2.5)
        if in_sight(E, p):
            seat(E, spot(E, p), WHEEL[6 if k > .8 else 5 if k > .6 else 4], dict(INKS, k=RED[0], H=IRN[7], h=IRN[6], b=IRN[4]), ring='lrud')
    if behind(E):
        let_go(E, 'pk_gone')
    calm(E)


@ends('pack_hose')
def _(E):
    calm(E)
    if hasattr(E.s, 'joint'):
        seat(E, spot(E, E.s.joint), JOINT, dict(INKS, k=BRS[1]), ring='lrud', normal=round_about(6))
