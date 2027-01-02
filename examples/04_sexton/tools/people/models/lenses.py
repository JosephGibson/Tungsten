"""Two barrels on a strap, for someone who works close: a long one in two draws over one eye and a short wide one over the other, cupped to the sockets; the strap goes round over
the hair, studded, and buckles behind."""
import exact
from hook import *
from lib_iron import *

NEAR, FAR = (1.10, 2.0, 38.70), (-1.12, 2.0, 38.60)          # the axes, both straight ahead
STRAP = ([1.2, 2.6, 4.2, 5.8, 8.3], [39.10, 39.30, 39.40, 38.90, 38.40])
BUCKLE, STUDS = 7.0, (2.9, 4.4, 5.7, -2.9, -4.4, -5.9)


def strap_z(u):
    return exact.interp(np.abs(u), *STRAP)


@draws(Head, 'lenses')
def lenses(self):
    under_skull(self)
    L, b = 'eye', 'head'                                                        # the layer a graft of the eyes is drawn on

    def strap(q):
        u, d = round_(q), S.skull(q, nose=False, ears=False)
        return np.maximum(np.maximum(np.abs(q[..., 2] - strap_z(u)) - .43, np.abs(d - .34) - .17), 2.25 - np.abs(u)) * .85
    self.add(L, 'il_strap', b, lambda q: np.maximum(strap(q), -q[..., 0]), 'ir_hide', ((0, 0, 38.8), 4.2))
    self.add(L, 'il_strapl', b, lambda q: np.maximum(strap(q), q[..., 0]), 'ir_hide', ((0, 0, 38.8), 4.2))
    at = lambda a, y: (a[0], y, a[2])
    self.add(L, 'il_cup', b, sdf.cylinder(at(NEAR, 1.4), at(NEAR, 2.75), .98, .10), 'ir_plate', (at(NEAR, 2.1), 1.4))
    self.add(L, 'il_one', b, sdf.cylinder(at(NEAR, 2.3), at(NEAR, 3.55), .80, .04), 'ir_plate', (at(NEAR, 3.0), 1.2))
    self.add(L, 'il_two', b, sdf.cylinder(at(NEAR, 3.2), at(NEAR, 4.05), .66, .04), 'ir_plate', (at(NEAR, 3.7), 1.1))
    self.add(L, 'il_rim', b, sdf.cylinder(at(NEAR, 3.85), at(NEAR, 4.25), .76, .04), 'ir_ring', (at(NEAR, 4.1), 1.0))
    self.add(L, 'il_far', b, sdf.cylinder(at(FAR, 1.4), at(FAR, 3.0), .92, .06), 'ir_plate', (at(FAR, 2.2), 1.4))
    self.add(L, 'il_farrim', b, sdf.cylinder(at(FAR, 2.8), at(FAR, 3.3), 1.02, .06), 'ir_ring', (at(FAR, 3.1), 1.2))
    return self


@paints('il_strap', 'il_strapl', 'il_cup', 'il_one', 'il_two', 'il_rim', 'il_far', 'il_farrim')
def _(P):
    s = P.on('il_strap', 'il_strapl')
    P.light(s & (P.z > strap_z(round_(P.r)) + .18), .9)
    P.dark(s & (P.z < strap_z(round_(P.r)) - .24), .9)


# barrels p (q lit, d dark), rims a c, glass k, light L l m; by the texel (column, row) of the person's right eye
SET = {
    's': ((8, 4), (
        '.###..#####..####..###..',
        '#hh###qqqqq##qqqq###hh#.',
        '#hhhh#ppppp##aaaa##hhii#',
        '#iihh##aaa##akkkkc#hhii#',
        '.##ii#akkkc#akkkkc#ii##.',
        '...##.akLlc#akLlkc###...',
        '.....#aklmc#aklmkc#.....',
        '......#ccc#.#cccc#......',
        '.......###...####.......')),
    'se': ((4, 5), (
        '...........###..',
        '..####....#aaa#.',
        '.#qqqq#..#akkkc#',
        '#qqpp###.#akkkc#',
        '#qpp#aaa##akLlc#',
        '#pp#akkkc#aklmc#',
        '.#p#akLlc##ccc#.',
        '..##aklmc#####..',
        '....#ccc#.......',
        '.....###........')),
    'e': ((4, 7), (
        '......##....',
        '.....#aa#...',
        '.....#aaL#..',
        '.##..#ccl#..',
        '#qq########.',
        '#qp#qq##aa#.',
        '#pp#pp#paaL#',
        '#pp#pp#pacl#',
        '#dd#dd#pccm#',
        '#dd#####cc#.',
        '.##.....##..')),
    'ne': ((1, 8), (
        '...###..',
        '..#aac#.',
        '.##acc#.',
        '#pp#cc#.',
        '#qpdd##.',
        '#qpd##..',
        '#pdd#...',
        '.###....')),
    'n': ((0, 0), ('.',)),
}
INKS_ = {**GLASS, 'c': M3, 'p': M3, 'q': M4, 'd': M2, 'H': HIDE[1], 'h': HIDE[3], 'i': HIDE[2]}


@ends('lenses')
def _(E):
    got = SET.get(E.facing) if E.name == 'up' else None
    if got:
        only_with(E, *dict(s=(), se=('il_strap',), e=('il_strap',)).get(E.facing, ('il_strap', 'il_strapl')))
    for u in STUDS if E.name != 'up' or E.facing != 's' else ():
        z = float(strap_z(u))
        stamp(E, 'head', at_skull(u, z, .5), way_skull(u, z), ('aa',), least=.35)
    z = float(strap_z(BUCKLE))
    stamp(E, 'head', at_skull(BUCKLE, z, .5), way_skull(BUCKLE, z), ('.####.', '#aaaa#', '#aHHc#', '#aHHc#', '#cccc#', '.####.'), INKS_)
    if got:
        laid(E, (*got[0], E.texel('head', S.on(*S.EYE))), got[1], INKS_)
    else:
        lens(E, 'head', (FAR[0], 3.3, FAR[2]), (0, 1, 0), .95)
        lens(E, 'head', (NEAR[0], 4.25, NEAR[2]), (0, 1, 0), .72)
    tidy(E)
    no_lumps(E)
