"""The sign, carried: three brass pipes on a black case, under a half ring of candles bent about the head, over the skull of whoever sings in them."""
import exact
from lib_back import *
made(og_brass=M(look.BRASS, 1.3, 4.9, .05, 1.5, gloss=.9), og_bone=M(look.BONE, 1.8, 4.9, .03, 2.0))
IN_, FORE = 1.62, 2.7                                                        # how far out the pipes' middles are, and how far before them the ring's ends come
RING, MID = 5.15, 40.6
PIPES = ((-1.80, 42.4), (0.0, 46.2), (1.80, 42.4))
CANDLES = ((20, 1.5), (46, 2.3), (74, 1.5), (106, 2.0), (133, 1.3), (160, 2.1))


def on_ring(a):
    """A place on the ring, `a` degrees round it from their right: (up, out, right). Its ends come forward about the head."""
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    return MID + RING * s, IN_ - FORE * exact.raised(abs(c), 1.6), RING * c


@draws(Person, 'organ')
def organ(self):
    L = 'organ'
    if turn_of(self) == 'lying':                                            # it is taken off to lie down
        return self
    w = self.at_organ = upright(self, L, 2.4, 25.6, 31.6)
    carried(self, L, 'og_band')
    w.box('og_case', (25.3, 31.6), (0, 2.95), 2.70, 'dark')
    for a in (25.75, 30.65):
        w.box('og_hoop', (a, a + .78), (-.05, 3.15), 2.92, 'og_brass')
    for c, top in PIPES:
        deep = 1.02 + .045 * c                                              # the farther are the narrower, so that none looks past another from the side
        w.add('og_pipe', lambda q, c=c, top=top, deep=deep: np.maximum((exact.hypot((q[..., 2] - c) / .82, (q[..., 1] - IN_) / deep) - 1) * .82, np.maximum(q[..., 0] - top, 31.3 - q[..., 0])), 'og_brass', ((31.3 + top) / 2, IN_, c), (top - 31.3) / 2 + 1.1)
    w.box('og_rail', (38.1, 38.65), (.45, 2.80), 2.85, 'dark')
    r = Pipe([np.array(w.there(on_ring(a))) for a in np.linspace(-6, 186, 13)], .47, rib=0)
    r.add(self, L, 'og_ring', 'og_brass')
    for s in SIDES:
        e = on_ring(-7 if s > 0 else 187)
        w.add('og_knob', sdf.sphere(e, .80), 'og_brass', e, .9)
        w.add('og_strut', sdf.capsule(e, (31.7, 1.5, 2.35 * s), .32), 'iron', mix(e, (31.7, 1.5, 2.35 * s), .5), 5.6)
    for a, h in CANDLES if self.facing != 'e' else (*CANDLES[1:4], CANDLES[5]):      # from the side the nearest stands before the head, and this picture is behind it; and one hides another
        u, o, c = on_ring(a)
        k = math.sin(math.radians(a))
        u, c = u + .42 * k, c + .42 * math.cos(math.radians(a))
        w.add('og_candle', sdf.cylinder((u, o, c), (u + h, o, c), .52, .12), 'tallow', (u + h / 2, o, c), h / 2 + .7)
        w.add('og_pan', sdf.cylinder((u - .15, o, c), (u + .22, o, c), .86, .1), 'og_brass', (u, o, c), 1.0)
        w.add('og_flame', sdf.ellipsoid((u + h + .95, o, c), (.95, .42, .42)), 'flame', (u + h + .95, o, c), 1.0)
    w.add('og_skull', sdf.ellipsoid((28.9, 3.3, 0), (1.3, .7, 1.1)), 'og_bone', (28.9, 3.3, 0), 1.4)
    w.add('og_ruff', sdf.torus((27.05, 3.35, 0), X, 1.15, .36), 'og_brass', (27.05, 3.35, 0), 1.7)
    return self


named('organ')


@paints('og_band')
def _(P):
    paint_band(P, 'og_band')


@paints('og_pipe', 'og_case', 'og_ring', 'og_hoop', 'og_skull')
def _(P):
    p, a, b, c = P.on('og_pipe'), P.x, P.y, P.z
    mid = np.round(c / 1.8) * 1.8
    x, r = c - mid, exact.hypot((c - mid) / .82, (b - IN_) / 1.0)
    top = np.where(np.abs(mid) < .5, 46.2, 42.4)
    P.dark(p & (a > top - .1) & (r < .70), 5)                                                    # open at the top
    P.light(p & (a > top - .55), .7)
    out = b > IN_
    P.dark(p & out & (np.abs(a - 33.75) < .50) & (np.abs(x) < .60), 5)                             # the mouth, and its lip
    P.light(p & out & (np.abs(a - 33.05) < .20) & (np.abs(x) < .60), 1.5)
    P.dark(p & (np.abs(np.mod(a - 34.6, 3.55) - .15) < .16), 1.2)                                  # soldered where one length meets the next
    P.as_(p & (P.fbm(.62, 51) + .10 * exact.exp(-exact.sq((a - 38.0) / 2.2)) > .66), 'verdigris')
    P.as_(P.on('og_ring') & (P.fbm(.8, 57) > .66), 'verdigris')
    k = P.on('og_case')
    P.dark(k & (np.mod(c + .45, .9) < .2), 1.2)


SKULL = {'n': ('..hhhhb..', '.hhhhhbb.', 'hhhhhhbbs', 'hhhhbbbbs', 'hkkkbkkks', 'hkkkbkkks', 'hbkbbbkss', '.hbbkbbs.', '..hbkbs..', '..ktktk..', '..hbbbs..', '...sss...'),
         'ne': ('..hhhbb..', '.hhhhbbb.', 'hhhhbbbbs', 'hhhbbbbss', 'kkbkkkbss', 'kkbkkkbss', 'hbbbkbsss', '.kbbbbss.', '.hkbbss..', '.ktktbs..', '.hbbbs...', '..sss....'),
         'e': ('..hhhb.', '.hhhhbb', 'hhhhbbs', 'hhhbbbs', '.kkbbbs', '.kkbbss', 'hbbbss.', 'kbbkss.', '.ktks..', '.hbbs..')}
BN = look.BONE
BONES_ = dict(h=BN[5], b=BN[4], s=BN[3], t=BN[4], k=BN[0])


@ends('organ')
def _(E):
    calm(E)
    w = getattr(E.s, 'at_organ', None)
    if w is None:
        return
    p = np.array(w.there((28.85, 4.0 if E.facing != 'e' else 3.75, 0)))
    if E.facing in SKULL and in_sight(E, p, 1.6):
        rows = SKULL[E.facing]
        seat(E, spot(E, p), rows, BONES_, ring='lrud', normal=round_about(len(rows[0]), len(rows)))
    calm(E)
