"""The two leather straps by which someone carries what is on their back, a brass buckle on each, and a narrower one from the one to the other across the
breast. From behind only what lies over the shoulders: the rest is in the picture of what they carry."""
from lib_back import *
adds('chest', 'straps')
ACROSS = 31.15                                                              # the height of the one across the breast


@draws(Person, 'straps')
def straps(self):
    L = 'straps'
    if turn_of(self) == 'lying':                                            # what they carried is taken off
        return self
    self.held_by = {}
    for s in SIDES:
        b = self.held_by[s] = loop(self, s)
        b.add(self, L, 'st_band', start=5.0 if behind(self) else 0, stop=8.4 if behind(self) else 10.0)
    if not behind(self):
        x = np.linspace(-2.75, 2.75, 7)
        c = self.held_by[0] = Band(self, [(float(v), 2.6, ACROSS - .28 * math.cos(v / 2.75 * math.pi / 2)) for v in x], off=OFF - .16, half=.42, thick=.14)
        c.add(self, L, 'st_across')
    return self


named('straps')


@paints('st_band', 'st_across')
def _(P):
    paint_band(P, 'st_band', 'st_across')
    b, a, s = P.on('st_band'), P.field('across'), P.field('along')
    P.dark(P.on('st_across'), .5)


BUCKLE = {5: ('hhhhm', 'hdtdb', 'hdtdb', 'hdmdb', 'mbbbb'), 4: ('hhhm', 'htdb', 'htdb', 'hmdb', 'mbbb'), 3: ('hhm', 'htb', 'htb', 'hdb', 'mbb')}
METAL_ = dict(h=BRS[5], t=BRS[5], m=BRS[4], b=BRS[3], d=HIDE_[0])


@ends('straps')
def _(E):
    calm(E)
    if not getattr(E.s, 'held_by', None) or behind(E):
        return
    for s in SIDES:
        b = E.s.held_by[s]
        p, n = b.place(HOLD, out=.2)
        k = facing_(n)
        if k > .12 and in_sight(E, p):
            at = spot(E, p)
            seat(E, at, BUCKLE[5 if k > .62 else 4 if k > .36 else 3], METAL_, ring='lrud')
    p, n = E.s.held_by[0].place(3, out=.2)
    if facing_(n) > .2 and in_sight(E, p):
        seat(E, spot(E, p), ('hm', 'mb') if facing_(n) < .6 else ('hhm', 'mbb'), dict(h=IRN[7], m=IRN[5], b=IRN[4]), ring='lrud')
    calm(E)
