"""One huge breviary carried on the back, after the one on the belt (`book.py`): oxblood boards with brass corners and a clasp, a great skull in bone on the cover, which faces out behind,
thick pale leaves with one written one standing out of them, an iron chain round it, and three seals of old dark wax on ribbons under its foot. Two rings hold it to the straps."""
import exact
from lib_back import *
adds('back', 'tome')
OX = look.R['oxblood']
PAGE = ('#2e2617', '#4a3f2a', '#6d6045', '#94866a', '#b9ac8d', '#d8ccae')
SCUFF, SOAK = ('#8a6b4c', '#64452f'), ('#73322a', '#4a1a18')                  # boards worn to what is under their leather, and old blood that leaves have drunk
BONE_, WAX_ = ('#ddd0b4', '#b3a188', '#7a6a55', '#54483a'), ('#641c1a', '#4c1213', '#390d0f', '#1f0607')
made(tm_hide=M(OX, .4, 3.4, .06, 1.2), tm_leaf=M(PAGE, 1.4, 4.9, .06, 1.4), tm_gilt=M(BRS, 1.3, 5.3, .04, 1.6, gloss=1.0), tm_bone=M(look.BONE, 1.8, 4.9, .03, 2.0))

# up, out behind and to their right, in units: its foot and its head, its fore edge, the groove beside its spine, the spine's round; how far out the one board ends, the leaves, the other
FOOT_, HEAD_, EDGE_, JOINT, BACK_ = 21.9, 35.9, 4.05, -2.95, -4.05
INNER, LEAVES, OUTER = .46, 3.72, 4.24
RIBS = (22.4, 26.7, 31.0, 35.35)
FRAME, MID = 1.02, .55                                                       # how far in from its edges the line is tooled, and the middle of the cover
SKULL_AT, CHAIN_AT, CLASP_AT = 29.75, 25.5, 30.0
STANDS, RING_ = (2.0, 2.75), 1.5                                            # where its one loose leaf stands, out and to their right; how far under its head the rings of the straps are
LEG = lambda c: np.where(c > MID, 2.35, 2.05)                                # how long a corner's brass runs along either edge, on the side of the fore edge and of the spine


def cap(q, a, s, c, t, b0, b1, r, over=.07):
    """A corner's brass: from the edge at height `a` inward by `s`, and from the edge at `c` inward by `t`, cut off aslant."""
    u, v = (q[..., 0] - a) * s, (q[..., 2] - c) * t
    return np.maximum(np.maximum(np.maximum(-over - u, (-over if abs(c) > 3.5 else 0) - v), (u + v - r) * .7071), np.maximum(b0 - q[..., 1], q[..., 1] - b1))


def near(f, outer, fore):
    """Whether a corner's brass is seen as such: of the far board's only what stands beside the fore edge."""
    return fore and f != 'n' and f != 's' or f != 'e' and outer == (f in ('ne', 'n'))


def crown(f, c):
    """How high it is `c` to the right: the head of its back is knocked round, which shows from before at their left, where a corner would peep over their hair."""
    return HEAD_ - (.44 * np.maximum(-1.3 - c, 0) if f == 'se' else 0)


def hangs(f):
    return HANGS if f in ('ne', 'n') else ((3.5, 6, 'side'), (1.1, 2, 'side')) if f == 'e' else ()


leaf_at = lambda f: {'e': .9, 'se': 2.0}.get(f, STANDS[1])                     # from before and the side it stands nearer the middle, where it shows beside the head


def reach(self, w):
    """From where to where, posed: the ribbons fall plumb, the loose leaves stand up."""
    f = self.facing
    for c, n, _ in hangs(f):
        p = np.array(w.there((FOOT_ + .3, OUTER - .5, c) if f != 'e' else (FOOT_ + .3, c, EDGE_ - .2)))
        yield tuple(p), tuple(p - (0, 0, (n + 9) / 3))
    c = leaf_at(f)
    yield w.there((HEAD_ + .3, STANDS[0], c)), w.there((HEAD_ + 2.3, STANDS[0], c + (.9 if f != 'e' else 0)))


@draws(Person, 'tome')
def tome(self):
    L = 'tome'
    if turn_of(self) == 'lying':                                            # it is taken off to lie down
        return self
    w = self.at_tome = upright(self, L, 3.3, 23.5, 33.0)
    carried(self, L, 'tm_band')
    if self.facing in ('se', 'e'):                                             # and from the top of each shoulder up to the ring at its head
        for s in SIDES:
            p = [loop(self, s).place(k)[0] for k in (CREST - .5, CREST + .2)]
            Sheet([*p, w.there((HEAD_ - RING_, -.25, s * 3.0))], np.array(w.there((9, 0, 0))) - np.array(w.there((0, 0, 0))), .6, .17, bone='chest').add(self, L, 'tm_band')
    mid, h = (FOOT_ + HEAD_) / 2, (HEAD_ - FOOT_) / 2
    c0 = (EDGE_ + JOINT - .6) / 2
    for b in ((0, INNER), (LEAVES, OUTER)):
        w.box('tm_board', (FOOT_, HEAD_), b, EDGE_ - c0, 'tm_hide', .06, at=c0)
    w.box('tm_leaves', (FOOT_ + .4, HEAD_ - .22), (INNER - .1, LEAVES + .1), (EDGE_ - .25 - BACK_) / 2, 'tm_leaf', at=(EDGE_ - .25 + BACK_) / 2)
    r, flat = OUTER / 2, {'n': .577, 'ne': .517}.get(self.facing, 0)
    level = lambda q: q[..., 0] - flat * (q[..., 1] - OUTER)                  # a height on the round of the spine as a band drawn straight has it: seen from above it would hang like a hook
    round_of = lambda q, b, c: exact.hypot((q[..., 1] - r) / b, np.minimum(q[..., 2] - JOINT + .55, 0) / c) - 1

    def shell(q, b, c):                                                     # hollow: at its head the leaves are seen in it, but from the side, where its far rim is thinner than a texel
        d = round_of(q, b, c) * .8
        return d if self.facing == 'e' else np.maximum(d, -round_of(q, r - .55, .42) * .4)
    w.add('tm_spine', lambda q: np.maximum(np.maximum(shell(q, r + .02, .85), q[..., 2] - JOINT + .2), np.abs(q[..., 0] - mid) - h + .05), 'tm_hide', (mid, r, -3.6), h + 1.9)
    FIELD[self.parts[-1].name] = dict(level=lambda p: level(w.local(p)))
    for a in RIBS:
        w.add('tm_rib', lambda q, a=a: np.maximum(np.maximum(np.maximum(shell(q, r + .14, 1.0), q[..., 2] - JOINT - .05), np.abs(level(q) - a) - .42), q[..., 0] - HEAD_ + .03), 'tm_gilt', (a, r, -3.4), 3.7)
        FIELD[self.parts[-1].name] = dict(level=lambda p, a=a: level(w.local(p)) - a)
    for b0, b1 in ((-.06, INNER + .06), (LEAVES - .06, OUTER + .12)):
        for a, s in ((HEAD_, -1), (FOOT_, 1)):
            for c, t in ((EDGE_, -1), (JOINT, 1)):
                if near(self.facing, b0 > 1, c > 0):
                    w.add('tm_cap', lambda q, a=a, s=s, c=c, t=t, b0=b0, b1=b1: cap(q, a, s, c, t, b0, b1, float(LEG(c))), 'tm_gilt', (a + .8 * s, (b0 + b1) / 2, c + .8 * t), 2.3)
    w.box('tm_clasp', (CLASP_AT - .55, CLASP_AT + .55), (-.02, OUTER + .14), .26, 'tm_gilt', at=EDGE_ + .02)
    w.add('tm_skull', sdf.ellipsoid((SKULL_AT + .3, OUTER, MID), (1.9, 1.0, 1.4)), 'tm_bone', (SKULL_AT, OUTER, MID), 3.2)
    if self.facing == 'se':
        for b in self.parts:
            if b.layer == L and not b.name.startswith('tm_band'):
                b.dist = lambda p, g=b.dist: np.maximum(g(p), (w.local(p)[..., 0] - crown('se', w.local(p)[..., 2])) * .9)
    for p, q in reach(self, w):                                              # a thread where a thing set by hand goes past the book's edges, as a picture is only as large as what is traced: let go again
        self.parts.append(Part(L, f'tm_thread#{len(self.parts)}', sdf.capsule(p, q, .22), 'tm_hide', None, 0.0, (mix(p, q, .5), size(minus(p, q)) / 2 + .3), None))
    return self


named('tome')
joined('tm_board', 'tm_leaves', 'tm_spine', 'tm_rib', 'tm_cap', 'tm_clasp')


@paints('tm_band')
def _(P):
    paint_band(P, 'tm_band')


@paints('tm_board', 'tm_leaves', 'tm_spine', 'tm_rib', 'tm_cap', 'tm_clasp')
def _(P):
    a, b, c, n = P.x, P.y, P.z, P.n
    lit, worn = ink.lit(P.frame), P.fbm(.55, 5)
    front, back, side, top = n[..., 1] > .6, n[..., 1] < -.6, np.abs(n[..., 2]) > .6, n[..., 0] > .6
    u, v = np.minimum(a - FOOT_, HEAD_ - a), np.minimum(EDGE_ - c, c - JOINT)
    e, r = np.minimum(u, v), LEG(c) - u - v                                  # how far in from the nearest edge, and within a corner's brass

    def put(m, s):
        P.place[m] = (np.zeros(a.shape) + s)[m]
    # the boards: a tooled frame, the ground inside it deeper, the edges to the light worn pale, a shadow along the brass
    k = P.on('tm_board')
    put(k, 1.9)
    put(k & top, 3.0)
    f = k & front
    put(f, 2.0 + np.where(worn > .62, .7, 0))
    put(f & (e > FRAME), 1.0 + np.where(P.fbm(.8, 9) > .60, .9, 0))
    sooty = P.fbm(1.7, 77) + .22 * np.clip((a - 31.5) / 4, 0, 1) > .60          # the smoke of the candles it was read by
    P.dark(f & sooty, 1)
    put(f & (np.abs(e - FRAME) < .15), 0)
    put(f & (HEAD_ - a < .34), 3.1)
    put(f & (c - JOINT < .30), 2.8)
    put(f & ((a - FOOT_ < .34) | (EDGE_ - c < .30)), 1.1)
    put(f & (r > -.36), 0)
    f = k & back
    put(f, 1.9 + np.where(worn > .58, .7, 0))
    put(f & (r > -.36), .4)
    # the spine, round, brass bands across it
    k = P.on('tm_spine')
    put(k, .7 + 1.9 * lit)
    put(k & (c > JOINT - .48) & (n[..., 1] > .3), 0)
    up = P.field('level')
    for h in RIBS:
        put(k & (h - up > .38) & (h - up < .76), .1)
    k = P.on('tm_rib')
    put(k, 1.7 + 1.9 * lit)
    put(k & (up > .12), 2.6 + 2.2 * lit)
    put(k & top, 3.4)
    put(P.on('tm_leaves'), 4.0)
    # brass: a line cut along the slant of each corner, its outer edge bright
    k = P.on('tm_cap')
    put(k, 2.5)
    put(k & side & (c > 0) & (P.fbm(.5, 31) > .42), 3.2)
    put(k & top, 2.4)
    put(k & back, 3.0)
    f = k & front
    put(f, 3.2)
    put(f & (r < .40), 4.0)
    put(f & (np.abs(r - .62) < .20), 1.6)
    put(f & ((HEAD_ - a < .30) | (c - JOINT < .30)), 4.8)
    put(f & ((a - FOOT_ < .30) | (EDGE_ - c < .30)), 2.0)
    P.dark(k & (P.fbm(.7, 52) > .60), 1)
    k = P.on('tm_clasp')
    put(k, 3.4)
    put(k & (a > CLASP_AT + .22), 5.0)
    put(k & (a < CLASP_AT - .22), 1.8)


# by hand, one letter a texel: bone X W V U T, brass g a b c d e, iron h m j k, paper P r s t with its writing i, wax 1 to 3 with the ring struck in it 4, the marker p q
SKULL = {'n': ('....XWWWWVV....',
               '..XXWWWWWVVVV..',
               '.XXWWWWTWWVVVU.',
               '.XWWWWTWWWVVVU.',
               'XWWWWWWTWWVVVUU',
               'WWWWWWWTWVVVVUU',
               'V##WWWWVVVVV##U',
               'V####WWWVV####U',
               'V#####WVV#####U',
               'V#####WVV#####U',
               'VV####WVV####UU',
               'VVV##VV#VV##UUU',
               '.VVVVV###VVUUU.',
               '..UVVV###VVUU..',
               '...W#W#W#V#V...',
               '...W#W#W#V#V...',
               '...#########...',
               '...V#V#V#U#U...',
               '....VVVVUUU....'),
         'ne': ('...XWWWWVVV...',
                '.XXWWWWWWVVVV.',
                'XXWWTWWWWWVVVU',
                'XWWTWWWWWWVVVU',
                'XWWWTWWWWWVVUU',
                'WWWWTWWWWVVVUU',
                '#VWWWWWWVVV##U',
                '##VWWWWVV####U',
                '###VWVVV#####U',
                '####WVVV#####U',
                'V###WVVV####UU',
                'VV#VV#VVV##UUU',
                '.VVV###VVVUUU.',
                '.VVV###VVUUU..',
                '.W#W#W#V#VU...',
                '.W#W#W#V#VT...',
                '.#########T...',
                '.V#V#V#U#UT...',
                '..VVVVUUUT....'),
         'e': ('...XWW..',
               '..XWWWV.',
               '.XWWWWVV',
               '.XWWWVVV',
               'XWWWWVVV',
               'XWWWVVVU',
               'WWWV##VU',
               'WV####VU',
               'V####VVU',
               '.####VVU',
               '.V##VVUU',
               'VVVVVVUU',
               '##VVVUU.',
               '.VVVUU..',
               'W#W#VU..',
               'W#W#VT..',
               '####TT..',
               'V#V#T...',
               '.VVTT...')}
SEALS = {'great': ('..11222..', '.1144422.', '114222432', '124222423', '224222433', '.2244433.', '..22333..'),
         'round': ('..1122..', '.144442.', '12422423', '12422423', '.144443.', '..2233..'),
         'run': ('.11222..', '.1244422', '12422243', '12422243', '.2244423', '..22233.'),
         'side': ('.122.', '12442', '24224', '24224', '22443', '.233.')}
HANGS = ((-2.35, 4, 'round'), (.45, 9, 'great'), (3.05, 2, 'run'))           # where under its foot each ribbon comes out, how many texels of it, and its seal
# the one written leaf that stands out of the others: as it leans to the viewer's right, from behind, to the left, and from its edge. Somebody's bloody thumb turned it
LOOSE = {1: ('....rPPPP...',
             '....rPPPPPPs',
             '...rPPPPPoos',
             '...rPiiPPoo.',
             '...rPPPPPPs.',
             '..rPiiPiiPs.',
             '..rPPPPPPPs.',
             '..rPiiPiPs..',
             '..rRPPPPRs..',
             '...SSSSSS...'),
         -1: ('...PPPPs....',
              'rPPPPPPs....',
              'rooPPPPPs...',
              '.ooPPiiPs...',
              '.rPPPPPPs...',
              '.rPiiPiiPs..',
              '.rPPPPPPPs..',
              '..rPiPiiPs..',
              '..rRPPPPRs..',
              '...SSSSSS...'),
         0: ('..PPPs..',
             '.PPPPPs.',
             'rPPiiPs.',
             'rsPPPPs.',
             '.PPiiPs.',
             '.rPPPPPs',
             '.rPiiPPs',
             '.rPPPPPs',
             '..rPiiPs',
             '..rPPPPs',
             '..rRPPRs',
             '...SSSS.')}
# what joins it to the straps: a ring of iron at its head, and from its side there and at its foot a ring with the strap's end sewn through it
RING = ('.hhh.', 'hLLLj', 'hlllj', 'hkkkj', '.jjj.')
TIED = {'head': ('.hhh......', 'h..h#LLLLL', 'h.LLLLllll', 'h.Llllllll', 'h..j#kkkkk', '.jjj......'),
        'foot': ('......#LLLLL', '..###LLLLlll', '.#LLLLllllkk', '#LLaalllkkk#', '#Llcckkkk#..', '.######.....')}
CLASP_ = {'n': ('aaaaa', 'abbbc', 'abeec', 'bbbbc', '.cccc'), 'e': ('aaaa......aaaa', 'abccaaaaaaabbc', 'abeebbbbbbbeec', 'abbcccccccbbbc', 'cccc......cccc')}
FLAT, THIN = ('.hhh.', 'h...j', 'h...j', '.jjj.'), ('hhh', 'jjj')
BOSS = ('.gg.', 'gabd', 'abbd', '.dd.')
ROWS = dict(X='#efe6cf', P=PAGE[4], r=PAGE[5], s=PAGE[2], R=PAGE[4], S=PAGE[3], t=PAGE[2], i=PAGE[2], h=IRN[7], m=IRN[6], j=IRN[4], L=HIDE_[4], l=HIDE_[3], k=HIDE_[2], o=SOAK[0], q=SOAK[1], **dict(zip('WVUT', BONE_)), **dict(zip('gabcde', BRS[6:0:-1])),
            **dict(zip('1234', WAX_)))


def chained(E, way):
    """Links along a line of texels, seen flat and from the edge by turns, each lower or higher than the last as the line goes."""
    way = np.array(way, float)
    at = np.concatenate([[0], exact.running(exact.hypot(*np.diff(way, axis=0).T))])
    d, i = 2.5, 0
    links = []
    while d < at[-1] - 1:
        links.append((i % 2 == 0, tuple(float(exact.interp(d, at, way[:, k])) for k in (0, 1))))
        d, i = d + 3.5, i + 1
    for flat in (False, True):
        for f, p in links:
            if f == flat:
                seat(E, p, FLAT if f else THIN, ROWS, ring='lrud')


# the lines between its leaves, before and in the other facings: how far out of the block's thickness, how dark, and which of its forty
# lengths are seen, for a line is broken here and there
LINES = (((.11, 3, '##.############.#####.##.########.######'),
          (.25, 4, '.#.####.#..##...#.#.#.#.########.#######'),
          (.40, 3, '#############.##########.######.########'),
          (.55, 4, '######.#...#.#..####.#.##..###.##.#.###.'),
          (.68, 3, '.#######.##..######..####.####.#####.###'),
          (.88, 3, '#######################################.')),
         ((.20, 4, '###############.#####.###########.######'),
          (.48, 3, '.#.####.#..###..###.#.#.########.#######'),
          (.80, 3, '#############.##########.######.########')))


def leafed(E):
    """The leaves, pale, with uneven lines that run as the boards do however these lie; head and fore edge lit much alike, so that by a lamp the one is not white and the other black."""
    fr = E.frame
    k = fr.hit & np.array([n.split('#')[0] == 'tm_leaves' for n in fr.names] + [False])[fr.part]
    if not k.any():
        return
    a, c = fr.rest[..., 0], fr.rest[..., 2]
    b = (fr.rest[..., 1] - INNER) / (LEAVES - INNER)
    top = a > crown(E.facing, c) - .30
    tone = np.full(a.shape, 5)
    for m, runs, ax in ((k & ~top, a, 1), (k & top, c, int(E.facing == 'e'))):
        for i, (at, dark, seen) in enumerate(LINES[E.facing != 'e']):
            d = np.where(m, np.abs(b - at), 9)
            best = d == d.min(ax, keepdims=True)
            some = np.array([c == '#' for c in seen])
            on = m & best & (d < .2) & some[np.clip((runs + 8 + i * .7) / 2.1, 0, 39).astype(int)]
            tone[on] = dark + (top[on] & (dark < 4))
    tone[k & ~top & ((a > HEAD_ - .62) | (a < FOOT_ + .9))] -= 1
    tone[k & top & (c < -2.7)] -= 1
    E.img[k, :3] = np.array([RGB_(v) for v in PAGE])[np.clip(tone, 2, 5)][k]
    # old blood has run down it from under the clasp, and dried
    ends_ = np.array([28.5, 26.9, 27.9, 26.3, 28.2])[np.clip((b - .52) / .096, 0, 4).astype(int)]
    wet = k & ~top & (b > .52) & (a < CLASP_AT) & (a > ends_)
    E.img[wet, :3] = RGB_(SOAK[0])
    E.img[wet & (a > ends_ + .9) & (b > .61) & (b < .91), :3] = RGB_(SOAK[1])
    n = E.nrm[..., :3].astype(float) - 127.5
    if (k & top).any() and (k & ~top).any():
        both = (exact.middle(n[k & top], 0) + exact.middle(n[k & ~top], 0)) / 2 + (0, 0, 90)                         # and both a little to whoever looks: the edge that faces away from a lamp is paper still
        n = n * .25 + both * .75
        n = n / np.maximum(exact.length(n, axis=-1, keepdims=True), 1e-6)
        E.nrm[k, :3] = np.clip(n * 127.5 + 128, 0, 255).astype(np.uint8)[k]


# where the boards' edges are worn through: along the fore edge and the spine's side by height, along head and foot by how far to the right
WORN = dict(fore=((31.9, 33.1), (26.7, 28.5)), joint=((27.7, 29.2), (24.0, 25.0)), foot=((-.8, .6), (1.0, 1.7)))


def scuffed(E):
    """The near board's edges rubbed through to what is under the leather."""
    fr = E.frame
    k = fr.hit & np.array([n.split('#')[0] == 'tm_board' for n in fr.names] + [False])[fr.part]
    a, b, c = (fr.rest[..., i] for i in range(3))
    k &= b > OUTER - .08 if E.facing in ('ne', 'n', 'e') else b < .08
    for side, u, v in (('fore', EDGE_ - c, a), ('joint', c - JOINT, a), ('foot', a - FOOT_, c)):
        for v0, v1 in WORN[side]:
            m = k & (v > v0) & (v < v1)
            E.img[m & (u < .34), :3] = RGB_(SCUFF[side in ('fore', 'foot')])
            E.img[m & (u >= .34) & (u < .62) & (np.abs(v - (v0 + v1) / 2) < (v1 - v0) / 4), :3] = RGB_(SCUFF[1])


def edged(E):
    """The outline round what was set by hand, as round all else: two texels of ink below and to the right, and one to the left, where the trace gives an upright edge two."""
    op = E.img[..., 3] > 0
    line = op & (E.img[..., :3] == RGB_(look.OUT)).all(-1)
    col = op & ~line
    m = np.zeros(op.shape, bool)
    m[:, 1:-2] = line[:, 1:-2] & ~op[:, :-3] & line[:, 2:-1] & col[:, 3:]
    m &= np.roll(m, 1, 0) | np.roll(m, -1, 0)
    wipe(E, m)
    op, line = op & ~m, line & ~m
    for dy, dx in ((0, 1), (1, 0)):
        one, two = (np.roll(m, (dy * k, dx * k), (0, 1)) for m, k in ((line, 1), (col, 2)))
        m = ~op & one & two
        m[:2 * dy, :], m[:, :2 * dx] = False, False
        E.img[m], E.nrm[m], E.glow[m] = (*RGB_(look.OUT), 255), (128, 128, 255, 255), False


@ends('tome')
def _(E):
    w = getattr(E.s, 'at_tome', None)
    let_go(E, 'tm_thread')
    calm(E)
    if w is None:
        return
    f = E.facing
    leafed(E)
    scuffed(E)
    on = lambda a, c, b=OUTER + .12: spot(E, np.array(w.there((a, b, c))))
    # the written leaf, from its foot among the others: it leans to their right
    way = {'ne': 1, 'n': 1, 'e': 0}.get(f, -1)
    seat(E, on(HEAD_ - .2, leaf_at(f), STANDS[0]), LOOSE[way], ROWS, ring='lrud', middle=((len(LOOSE[way][0]) - 1) / 2, len(LOOSE[way]) - 1))
    if f not in SKULL:
        for s in SIDES if f == 'se' else ():
            seat(E, on(HEAD_ - RING_, s * 3.0, -.3), RING, ROWS, ring='lrud')
        calm(E)
        edged(E)
        return
    # the chain: over the cover, and round the fore edge to the strap
    if f != 'e':
        chained(E, [on(CHAIN_AT + .3, BACK_ - .1, OUTER / 2)] + [on(CHAIN_AT - .55 * math.sin(math.pi * k), JOINT - .3 + k * (EDGE_ - JOINT + (.9 if f == 'n' else .3))) for k in np.linspace(0, 1, 9)])
    if f != 'n':
        chained(E, [on(CHAIN_AT + .1 * k, EDGE_ + .1, OUTER - k * OUTER) for k in np.linspace(0, 1, 5)])
    rows = SKULL[f]
    seat(E, on(SKULL_AT, MID) if f != 'e' else on(SKULL_AT, MID, OUTER + .75), rows, ROWS, ring='lrud', normal=round_about(len(rows[0]), len(rows)))
    if f == 'e':
        seat(E, on(CLASP_AT, EDGE_ + .2, OUTER / 2), CLASP_['e'], ROWS)
        seat(E, on(33.2, EDGE_, 2.0 if E.name == 'bent' else 1.35), TIED['head'], ROWS, ring='lrud', middle=(2, 2.5))
        seat(E, on(23.0, EDGE_, 2.7 if E.name == 'bent' else 1.9), TIED['foot'], ROWS, ring='lrud', middle=(3, 3))
    else:
        seat(E, on(CLASP_AT, EDGE_ - .5), CLASP_['n'], ROWS, ring='ld')
        for a in (HEAD_ - .86, FOOT_ + .86):
            for c in (EDGE_ - .86, JOINT + .80):
                seat(E, on(a, c), BOSS, ROWS, normal=round_about(4, 4))
    for c, n, seal in hangs(f):
        x, y = on(FOOT_, c, OUTER - .5) if f != 'e' else on(FOOT_, EDGE_ - .2, c)
        wax = SEALS[seal]
        m = len(wax[0]) // 2
        ribbon = '.' * (m - 1) + 'RSt'
        seat(E, (x, y), ('.' * (m - 1) + 'Stt',) + (ribbon,) * n + wax + ('.' * (m - 1) + 'RRt', '.' * (m - 1) + 'R.t'), ROWS, ring='lrd', middle=(m, 0), normal=(0, 0, 1))
    calm(E)
    edged(E)
