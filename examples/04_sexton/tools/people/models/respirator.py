"""A half mask of black rubber over the nose and the mouth: a dented filter can on either cheek, a brass valve between them, and two dark straps, one over the back of the crown and one
round the nape with a small iron buckle. The eyes, the
brow and the forehead are the wearer's own."""
import exact
from hook import *
from lib_iron import *

RUB = ('#0f0f11', '#19191c', '#26262b', '#36363c', '#4a4a51', '#63636a', '#7e7d82')
TIN = ('#151412', '#25231f', '#38352f', '#4f4a41', '#696256', '#827a6b', '#9b917d')
WEB = ('#12100e', '#1d1a17', '#2a2621', '#38332c', '#474138', '#575045')                 # leather, black with handling
MARK = ('#2a1808', '#4f3110', '#7a5019', '#9c6c24')                                  # the paint of a filter's band
made(re_rubber=M(RUB, .7, 4.0, .03, 1.6, gloss=.6), re_can=M(TIN, 1.4, 5.0, .06, 1.6, gloss=.5), re_brass=M(look.BRASS, 1.6, 5.0, .04, 1.6, gloss=.8), re_strap=M(WEB, .9, 3.9, .08, 2.0),
     re_mark=M(MARK, .4, 2.3, .05, 1.4), re_rust=M(look.RUST, .2, 2.4, .08, 1.5))
# half the mask's outline: (round the head, height)
HALF = [(0, 37.78), (.42, 37.58), (.95, 37.0), (1.75, 36.75), (2.45, 36.7), (2.70, 36.2), (2.30, 35.45), (1.2, 34.45), (0, 34.35)]
EDGE = HALF + [(-u, z) for u, z in HALF[-2:0:-1]]
CAN, OUT_ = (1.42, 2.15, 36.05), unit((.80, .70, -.22))                             # where a can stands, and the way it looks
TIP, WIDE = 1.45, .93
VALVE, FWD = (0, 3.05, 36.05), unit((0, 1.0, -.30))


@draws(Head, 'respirator')
def respirator(self):
    under_skull(self)
    L, b = 'mask', 'head'
    snout = E((0, 1.55, 36.3), (1.62, 2.05, 1.75))
    skin = panel(EDGE, .34, nose=True)
    out = panel(EDGE, 1.4, nose=True)
    self.add(L, 're_mask', b, lambda q: smin(skin(q), np.maximum(snout(q), out(q)), .35) * .95, 're_rubber', ((0, 1.7, 36.3), 3.3))
    for s in SIDES:
        c, v = (CAN[0] * s, *CAN[1:]), (OUT_[0] * s, *OUT_[1:])
        self.add(L, 're_can' if s > 0 else 're_canl', b, sdf.cylinder(c, plus(c, times(v, TIP)), WIDE, .08), 're_can', (plus(c, times(v, TIP / 2)), 1.5))
    self.add(L, 're_valve', b, sdf.cylinder(VALVE, plus(VALVE, times(FWD, .95)), .62, .06), 're_brass', (plus(VALVE, times(FWD, .5)), 1.0))
    shell = lambda q: np.abs(S.skull(q, nose=False, ears=False) - .27) - .15
    high = lambda q: np.maximum(np.maximum(shell(q), np.abs(q[..., 2] - exact.interp(np.abs(round_(q)), [2.2, 3.3, 4.4, 6.0, 8.3], [36.8, 38.0, 39.6, 40.9, 41.3])) - .22), 2.2 - np.abs(round_(q))) * .8
    low = lambda q: np.maximum(np.maximum(shell(q), np.abs(q[..., 2] - exact.interp(np.abs(round_(q)), [2.2, 4.2, 8.3], [36.1, 36.35, 36.7])) - .27), 2.2 - np.abs(round_(q))) * .8
    self.add(L, 're_high', b, high, 're_strap', ((0, -.3, 39.2), 4.6))
    self.add(L, 're_low', b, low, 're_strap', ((0, -.3, 36.7), 3.8))
    return self


@paints('re_mask', 're_can', 're_canl', 're_valve', 're_high', 're_low')
def _(P):
    m, c, w = P.on('re_mask'), P.on('re_can', 're_canl'), P.on('re_high', 're_low')
    any_, lit_ = MK.rims(P.frame.part, m)
    P.light(lit_, 1.3)                                                              # the lip of the rubber
    P.dark(m & ~any_ & (P.fbm(.7, 12) > .64), .8)
    h = (P.ax - CAN[0]) * OUT_[0] + (P.y - CAN[1]) * OUT_[1] + (P.z - CAN[2]) * OUT_[2]
    band = c & (np.abs(h - .86) < .27)
    P.as_(band & (P.fbm(.5, 5) < .62), 're_mark')                                      # its paint, half gone
    P.as_(c & ~band & (P.fbm(.55, 8) > .62), 're_rust')
    P.dark(w & (P.fbm(.6, 3) > .60), 1.0)


INKS_ = {'a': TIN[6], 'b': TIN[5], 'c': TIN[3], 'k': TIN[0], 'g': TIN[3], 'B': look.BRASS[4], 'A': look.BRASS[5] if len(look.BRASS) > 5 else look.BRASS[4], 'C': look.BRASS[2], 'S': look.SOOT[5], 'D': look.SOOT[3], 'W': look.OUT, 'r': '#7d4a20', 'R': '#573015'}
BUCKLE = ('#####', '#SSD#', '#DWD#', '#DDD#', '#####')


def mesh(w, h):
    """The face of a can: a rim, and slots across it."""
    rows = [list(r) for r in disc(w, h)]
    for j, r in enumerate(rows):
        for i, c in enumerate(r):
            if c in 'kLlm':
                r[i] = 'k' if j % 2 else 'g'
    return tuple(''.join(r) for r in rows)


def worn(rows, side):
    """A can's face as the years left it: rust along the foot of its rim, and a dent the light misses in its head."""
    w, h, rows = len(rows[0]), len(rows), [list(r) for r in rows]
    for j, r in enumerate(rows):
        for i, c in enumerate(r):
            if c in 'abc' and c != '.':
                a = math.degrees(math.atan2((j - (h - 1) / 2) / h, side * (i - (w - 1) / 2) / w)) % 360       # round from outward, down
                r[i] = 'r' if 40 < a < 90 else 'R' if 90 <= a < 150 else 'c' if 265 < a < 320 else c
    return tuple(''.join(r) for r in rows)


def calm(E):
    """Two texels of a strap that have only each other take one tone: `tidy` would have them change places."""
    same = lambda a, b: (E.img[a] == E.img[b]).all()
    H, W = E.img.shape[:2]
    for y, x in np.argwhere((E.img[..., 3] > 0) & (E.img[..., :3] != [int(look.OUT[i:i + 2], 16) for i in (1, 3, 5)]).any(-1)):
        by = [(y + j, x + i) for j in (-1, 0, 1) for i in (-1, 0, 1) if (i or j) and 0 <= y + j < H and 0 <= x + i < W and E.img[y + j, x + i, 3] > 0]
        lit_ = [q for q in by if exact.total(E.img[q][:3]) > 60]
        if lit_ and not any(same((y, x), q) for q in by):
            E.img[y, x] = E.img[lit_[0]]


@ends('respirator')
def _(E):
    for s in SIDES:
        v = (OUT_[0] * s, *OUT_[1:])
        c = plus((CAN[0] * s, *CAN[1:]), times(v, TIP + .02))
        if E.seen('head', v) > .2 and sees(E, 'head', c):
            w, h = (max(int(q + .4), 2) for q in across(E, 'head', v, WIDE))
            if w > 2 and h > 3:
                rows = worn(mesh(w, h), -s)
                laid(E, middle(E.texel('head', c), rows), rows, INKS_, lit='', on=E.frame.hit)
    f = plus(VALVE, times(FWD, .97))
    if E.seen('head', FWD) > .3 and sees(E, 'head', f):                              # breath goes out by a hole in its middle
        w, h = (max(int(q + .5), 3) for q in across(E, 'head', FWD, .62))
        rows = tuple(r.translate(str.maketrans('acLlm', 'BCkkk')) for r in disc(w, h))
        laid(E, middle(E.texel('head', f), rows), rows, INKS_, lit='', on=E.frame.hit)
    if E.name == 'bowed' and E.facing in ('ne', 'n'):                                 # the chin is beyond the neck
        hid = where_is(E, 're_mask', 're_can', 're_canl', 're_valve') & E.frame.hit & (E.frame.rest[..., 0] < (1.9 if E.facing == 'ne' else 9))
        E.img[hid], E.nrm[hid], E.glow[hid] = 0, 0, False
    stamp(E, 'head', at_skull(8.23, 36.75, .45), (0, -1, 0), BUCKLE, INKS_)
    tidy(E)
    calm(E)
    no_lumps(E)
