"""What holds a half cape on: a chain from a clasp on its corner, before the left shoulder, across the breast and over the right shoulder to its band behind. It comes with the
cape (`people.chest_of`), as a strap comes with what hangs on the back."""
from lib_back import *
adds('chest', 'cape_chain')
WAY = ((-3.55, 1.7, 32.5), (-2.25, 2.5, 31.5), (-.75, 3.0, 30.8), (.85, 3.0, 30.8), (2.15, 2.4, 31.8), (3.0, 1.1, 33.2), (3.05, -.5, 33.6), (2.3, -1.9, 32.9), (1.0, -2.8, 32.0))
made(cc_brass=M(look.GILT, 1.2, 4.2, .05, 1.3, gloss=.3))


@draws(Person, 'cape_chain')
def cape_chain(self):
    b = self.round_ = Band(self, WAY, off=OFF + .12, half=.30, thick=.17)
    b.add(self, 'cape_chain', 'cc_band', 'cc_brass')
    return self


named('cape_chain')


@paints('cc_band')
def _(P):
    b, s, x = P.on('cc_band'), P.field('along'), P.field('across')
    link = np.mod(s, 1.34) / 1.34
    P.dark(b, .5)
    P.light(b & (link < .52), .6)
    P.dark(b & (link >= .30) & (link < .52) & (np.abs(x) < .12), 1.8)         # a link seen flat, its middle open
    P.dark(b & (link >= .74), 2.2)                                            # and where the next goes through it


CLASP = {5: ('.hhh.', 'hhtth', 'htdtm', 'httmb', '.mbb.'), 3: ('hhm', 'htb', 'mbb')}
BRASS_ = dict(h=look.GILT[4], t=look.GILT[3], m=look.GILT[2], b=look.GILT[1], d=look.GILT[0])


@ends('cape_chain')
def _(E):
    calm(E)
    if getattr(E.s, 'round_', None) is None or behind(E):
        return
    p, n = E.s.round_.place(.15, out=.2)
    k = facing_(n)
    if k > .1 and in_sight(E, p):
        seat(E, spot(E, p), CLASP[5 if k > .45 else 3], BRASS_, ring='lrud')
    calm(E)
