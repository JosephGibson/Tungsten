"""One eye taken out and a lens let in: a short barrel in a riveted plate that runs from the brow to the cheekbone, and its cable, back over the ear to a plug in the skull."""
from hook import *
from lib_iron import *

PLATE = [(.52, 39.95), (1.35, 40.30), (2.55, 39.95), (3.20, 39.35), (3.10, 38.55), (2.55, 37.75), (1.95, 36.95), (1.40, 36.85), (.80, 37.75), (.46, 38.7)]
AT, WAY = (1.10, 2.25, 38.88), unit((.14, 1.0, .0))
LONG_ = 1.15


@draws(Head, 'eye')
def eye(self):
    under_skull(self)
    L, b = 'eye', 'head'
    self.add(L, 'ie_plate', b, panel(PLATE, .24), 'ir_plate', ((1.6, 1.7, 38.5), 3.0))
    c = lambda k: plus(AT, times(WAY, k))
    self.add(L, 'ie_barrel', b, sdf.cylinder(c(-.3), c(LONG_ - .2), .66), 'ir_dark', (c(.4), 1.2))
    self.add(L, 'ie_ring', b, sdf.cylinder(c(LONG_ - .45), c(LONG_), .80, .04), 'ir_ring', (c(LONG_ - .2), 1.1))
    way = [at_skull(2.95, 39.30, .20), at_skull(3.6, 39.45, .34), at_skull(4.6, 39.15, .40), at_skull(5.25, 38.2, .40), at_skull(5.45, 37.2, .30)]
    self.add(L, 'ie_wire', b, bar(way, .22), 'ir_dark', ((2.3, -.6, 38.4), 3.2))
    p, n = at_skull(5.45, 37.1, 0), way_skull(5.45, 37.1)
    self.add(L, 'ie_plug', b, sdf.cylinder(plus(p, times(n, -.2)), plus(p, times(n, .50)), .56, .06), 'ir_ring', (p, 1.0))
    return self


@paints('ie_plate', 'ie_barrel', 'ie_ring', 'ie_wire', 'ie_plug')
def _(P):
    p = P.on('ie_plate')
    iron(P, p, rust=1, soot=.5)
    d = poly(PLATE)(round_(P.r), P.z)
    P.dark(p & (d > -.30), 1.4)                                                 # let into the skin: a dark seam all round
    w = P.on('ie_wire')
    P.light(w, .9)
    P.light(w & MK.rims(P.frame.part, w)[1], .8)                                 # the cable has to be told from brown hair


# plate p (q lit, d dark, s its seam), rivets R; the barrel's side v w; the rim a c, glass k, light L l m. The texel (column, row) named with each is the eye's own
PLATED = {
    's': ((5, 6), (
        '...ssss..',
        '..sqqpps.',
        '.sqRRppps',
        'sqpp###ps',
        'sqp#aaa#s',
        'sp#akkkc#',
        'sp#akLlc#',
        'sd#aklmc#',
        'sdp#ccc#s',
        '.spp###s.',
        '.spRRps..',
        '..sppds..',
        '...sds...',
        '....s....')),
    'se': ((8, 6), (
        '....sssss...',
        '..ssqqppps..',
        '.sqqRRpppps.',
        'sqqppp###pps',
        'sqppp#vaaa#s',
        'sppp#vakkkc#',
        'sppp#wakLlc#',
        'sppp#waklmc#',
        '.sdpp#wccc#s',
        '.sddpp####s.',
        '..sddRRpps..',
        '....sdpps...',
        '......ss....')),
    'e': ((5, 6), (
        '..ssss......',
        '.sqqqps.....',
        'sqRRppps....',
        'sqpppp####..',
        'spppp#vvaa#.',
        'spppp#vvaaL#',
        'spppp#wwaal#',
        'spppp#wwccm#',
        'sdppp#wwcc#.',
        '.sdppp####..',
        '..sdRRds....',
        '...sdds.....',
        '....ss......')),
    'ne': ((1, 7), (
        '..###..',
        '.#aac#.',
        '#p#acc#',
        '#pp#cc#',
        '#ddd###',
        '.###...')),
}
INKS_ = {**GLASS, 'c': M4, 'p': M3, 'q': M4, 'd': M2, 's': M0, 'R': M5, 'v': M3, 'w': M2}


@ends('eye')
def _(E):
    got = PLATED.get(E.facing) if E.name == 'up' else None
    if got:
        laid(E, (*got[0], E.texel('head', S.on(*S.EYE))), got[1], INKS_)
        only_with(E, *(('ie_plate',) if E.facing == 'ne' else ()), 'ie_wire', 'ie_plug')
    else:
        lens(E, 'head', plus(AT, times(WAY, LONG_)), WAY, .74)
    tidy(E)
    no_lumps(E)
