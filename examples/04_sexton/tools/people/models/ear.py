"""A horn to hear with: from a boss over the ear a brass pipe goes back, round and forward again, ringed at each joint, and opens beside the temple in a bell."""
import exact
from hook import *
from lib_iron import *

BELL = unit((.55, .80, .15))                                    # where it listens: ahead, and a little out
THROAT, LONG_ = (3.15, .0, 38.75), 1.25
MOUTH = plus(THROAT, times(BELL, LONG_))
WAY_ = curve([(2.75, -.10, 37.60), (2.90, -.75, 36.95), (2.95, -1.60, 37.0), (2.90, -2.25, 37.70), (2.90, -2.10, 38.55), (3.0, -1.35, 38.95), (3.10, -.55, 38.85), THROAT])
R0, R1 = .27, .42


@draws(Head, 'ear')
def ear(self):
    under_skull(self)
    L, b = 'ear', 'head'
    self.add(L, 'ih_root', b, sdf.cylinder((2.2, -.10, 37.75), (3.0, -.10, 37.75), .66, .08), 'ir_ring', ((2.6, -.10, 37.75), 1.1))
    n = len(WAY_)
    self.add(L, 'ih_pipe', b, bar(WAY_, [R0 + (R1 - R0) * i / (n - 1) for i in range(n)]), 'ir_plate', ((2.95, -1.0, 37.9), 2.4))
    for k in (.30, .58, .86):
        f, c = collar_(WAY_, k, R0 + (R1 - R0) * k + .15, .15)
        self.add(L, 'ih_ring', b, f, 'ir_bright', (c, .9))
    self.add(L, 'ih_stay', b, bar([(2.2, -1.85, 37.95), (2.95, -2.15, 37.95)], .24), 'ir_plate', ((2.6, -2.0, 37.95), .9))
    u = np.array(BELL)

    def bell(q):
        w = q - np.array(THROAT)
        t = exact.by(w, u)
        r = ln(w - t[..., None] * u)
        return np.maximum(r - (.42 + .56 * exact.raised(clamp(t / LONG_), 1.9)), np.maximum(-t - .1, t - LONG_)) * .75
    self.add(L, 'ih_bell', b, bell, 'ir_plate', (plus(THROAT, times(BELL, .7)), 1.6))
    self.add(L, 'ih_rim', b, sdf.torus(MOUTH, BELL, .96, .13), 'ir_bright', (MOUTH, 1.3))
    return self


# pipe q p e from lit to dark, joints R, the bell's rim a c and the dark in it k; by the texel (column, row) of the person's right eye
SET = {
    's': ((14, 10), (
        '......###....',
        '.....#qqp#...',
        '.....#RRR#...',
        '...####qpe#..',
        '..#aaa##pe#..',
        '.#akkkc#pe#..',
        '#akkkkec#e#..',
        '#akkkeec#RR#.',
        '#akkeeec#Rp#.',
        '.#ceeec##pp#.',
        '..#ccc#.###..',
        '...###.......')),
    'se': ((16, 9), (
        '...######....',
        '..#qqRqqq##..',
        '.#qppRpppp##.',
        '.#qp######pe#',
        '#qp##aaa##pe#',
        '#pe#akkkc##e#',
        '#e#akkkkec###',
        '.##akkkeec#Rp#',
        '..#akkeeec#Rp#',
        '...#ceeec##pp#',
        '....#ccc#.###.',
        '.....###.....')),
    'e': ((19, 1), (
        '.............###..',
        '....#########aaa#.',
        '..##qqqRqqqqakkkc#',
        '.#qqpppRpppqakkec#',
        '#qpeeeeReeepakkec#',
        '#qpe#######eakeec#',
        '#RRR#..###.#akeec#',
        '#qpe#.#RRc#.#ccc#.',
        '#qpee##Rcc#..###..',
        '.#qppRqqpp#.......',
        '.#eepRpee#........',
        '..#eeRee#.........',
        '...#####..........')),
    'ne': ((4, 1), (
        '.........####..',
        '........#qaaa#.',
        '......##qqpaac#',
        '...###qRqpppac#',
        '..#qqqpRpppeac#',
        '.#qqpppRppeecc#',
        '#qqppeeReeeecc#',
        '#qppe####eeec#.',
        '#qpe#.#Rc####..',
        '#RRR#.#cc#.....',
        '#qpe##pee#.....',
        '#qppe#pe#......',
        '.#qppRpe#......',
        '.#eppRe#.......',
        '..#eeR#........',
        '...###.........')),
    'n': ((-3, 3), (
        '.....#####..',
        '....#aaaac#.',
        '...#aqqpppc#',
        '...#aqpppec#',
        '...#aqpppec#',
        '...#cRRReec#',
        '...#qpe#ec#.',
        '...#qpe###..',
        '.###qpe#....',
        '#qqqRRR#....',
        '#eeeqpe#....',
        '.###qpe#....',
        '...#qpe#....',
        '...#RRR#....',
        '....#ee#....',
        '.....##.....')),
}
INKS_ = {'a': M5, 'c': M3, 'q': M4, 'p': M3, 'e': M2, 'd': M2, 'R': M5, 'k': M0}


@ends('ear')
def _(E):
    got = SET.get(E.facing) if E.name == 'up' else None
    if got:
        only_with(E)
        laid(E, (*got[0], E.texel('head', S.on(*S.EYE))), got[1], INKS_)
    elif E.seen('head', BELL) > .15:
        w, h = (max(int(v + .5), 2) for v in across(E, 'head', BELL, .98))
        laid(E, middle(E.texel('head', MOUTH), hole(w, h)), hole(w, h), INKS_)
    tidy(E)
    no_lumps(E)
