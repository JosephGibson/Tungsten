"""The strap a long weapon hangs by when it is put away on the back: from the left shoulder across the breast to under the right arm and up again behind. It was part
of each weapon's own picture, so a pole that is drawn up for someone kneeling took a brown slab of strap up beside their head, and from before there was no strap at
all. Nobody has it over plate: there a weapon hangs on the pack."""
from lib_back import *
adds('chest', 'sling')
ROUND = ((-3.15, .5, 33.6), (-2.60, 1.9, 32.6), (-1.50, 2.6, 31.3), (-.10, 2.9, 30.0), (1.30, 2.8, 28.7), (2.60, 2.2, 27.5), (3.60, 1.2, 26.5), (4.05, .0, 26.1),
         (3.70, -1.3, 26.4), (2.60, -2.3, 27.4), (1.30, -2.8, 28.6), (-.10, -2.9, 29.9), (-1.50, -2.8, 31.3), (-2.50, -2.2, 32.6), (-3.05, -1.1, 33.6), (-3.20, -.2, 33.95))


@draws(Person, 'sling')
def sling(self):
    self.round_ = None
    if turn_of(self) == 'lying':                                            # what they carried is put down
        return self
    b = self.round_ = Band(self, ROUND + (ROUND[0],), off=OFF - .10, half=.52, thick=.16)
    b.add(self, 'sling', 'sl_band')
    return self


named('sling')


@paints('sl_band')
def _(P):
    paint_band(P, 'sl_band')


BUCKLE = {4: ('hhhm', 'htdb', 'htdb', 'mbbb'), 3: ('hhm', 'htb', 'mbb')}
METAL_ = dict(h=IRN[7], t=IRN[5], m=IRN[5], b=IRN[3], d=HIDE_[0])


@ends('sling')
def _(E):
    calm(E)
    if getattr(E.s, 'round_', None) is None or behind(E):
        return
    p, n = E.s.round_.place(2.6, out=.2)                                     # where it is let out and drawn in, on the breast below the shoulder
    k = facing_(n)
    if k > .2 and in_sight(E, p):
        seat(E, spot(E, p), BUCKLE[4 if k > .55 else 3], METAL_, ring='lrud')
    calm(E)
