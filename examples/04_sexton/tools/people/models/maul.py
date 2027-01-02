"""The Wardens' shock maul, as it was but for its heat: the coils between the three studded bands are dull iron run dark red, and only down the middle of the two inner gaps
does a line of them still burn, broken where the coil has died."""
from hook import *
from shapes import studded

BANDS = (9.4, 11.5, 13.6)
HOT = tuple((p + q) / 2 for p, q in zip(BANDS, BANDS[1:]))                   # the middle of either gap between them
COIL = ('#140807', '#2b0d0a', '#48140e', '#651a12', '#80241a')
HEAT = ('#3a0604', '#7a130b', '#b3200f', '#d42a17', '#f0502c')
made(ml_coil=M(COIL, 1.6, 3.6, .02, 1.6, gloss=.2), ml_hot=M(HEAT, 1.2, 2.4, 0, 1.2, glow=True))


def maul(w):
    w.bar('w_haft', (-8.6, 0, 0), (8.4, 0, 0), .52, 'dark')
    w.bar('w_wrap', (-7.4, 0, 0), (-3.4, 0, 0), .70, 'strap')
    w.bar('w_wrap', (-1.6, 0, 0), (3.2, 0, 0), .70, 'strap')
    w.bar('w_foot', (-9.8, 0, 0), (-8.4, 0, 0), 1.0, 'iron')
    w.bar('w_spike', (-9.7, 0, 0), (-11.4, 0, 0), .66, 'iron', .08)
    for a in (-8.1, -3.3, 3.1):
        w.bar('w_ring', (a, 0, 0), (a + .6, 0, 0), .94, 'brass')
    for s in SIDES:
        w.box('w_strip', (3.8, 8.0), (.48 * s - .26, .48 * s + .26), .68, 'iron')
    w.bar('w_yoke', (7.3, 0, 0), (8.4, 0, 0), 1.8, 'iron')
    w.bar('ml_core', (8.2, 0, 0), (14.8, 0, 0), 1.95, 'ml_coil')
    for a in BANDS:
        w.bar('w_iron', (a - .68, 0, 0), (a + .68, 0, 0), 2.32, 'dark', cut_=1.12)
    w.add('w_studs', studded(BANDS, 2.22, 1.95, .78, sides=6), 'steel', (11.5, 0, 0), 5.2)
    w.bar('w_yoke', (14.6, 0, 0), (15.5, 0, 0), 1.85, 'iron')
    w.bar('w_spike', (15.4, 0, 0), (19.2, 0, 0), 1.2, 'steel', .1, cut_=1.42)


listing.THINGS['maul'] = maul
for n_ in ('maul', 'st_maul', 'xl_maul', 'st_xl_maul'):
    named(n_)


@paints('ml_core')
def _(P):
    m = P.on('ml_core')
    P.shift += np.where(m, (P.fbm(.4, 11) - .5) * .9, 0)
    for a in HOT:
        P.as_(m & (np.abs(P.x - a) < .19) & (P.fbm(.35, 23) > .38), 'ml_hot')
