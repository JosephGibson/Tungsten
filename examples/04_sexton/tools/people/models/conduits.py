"""A priest's further hands, a machine's: three jointed arms of gun-metal out of a louvred housing on the back, one with a skull, one with a lens, one with a claw.
Every arm is square links between turned joints, a piston beside the first, a cable and a loose wire strung along it. The skull is bone mended with a machine's parts: a lens in
one socket, a plate let into the crown, an iron hinge at the jaw, an aerial, wires hanging where the neck was. It looks where its bearer looks, clear of their face and hat;
the lens is held by the shoulder; when their bearer lies down the arms lie slack on the ground beside them and the skull with them, its own lens out."""
import exact
from hook import *
from lib_iron import *
from lib_gear import spline_, tube_
listing.OWN_COLOUR.append('conduits')                                  # no metal's dye reaches it

GUN = ('#0c0d0f', '#191b1e', '#292c30', '#3d4145', '#565b60', '#757b7f', '#9ca1a4', '#c8cbcc')
WIRE = ('#260e0c', '#431916', '#642620', '#83392d')
made(cd_gun=M(GUN, 1, 7, 0, 1.0), cd_dark=M(GUN, 0, 4, 0, 1.0), cd_red=M(WIRE, 0, 3, 0, 1.0), cd_brass=M(look.BRASS, 1.2, 4.8, .04, 1.5, gloss=.8), cd_rust=M(('#2a1710', '#46281a', '#643a24', '#80502f'), 0, 3, 0, 1.0))

#        its socket on the housing (across, height), its two joints, its end
ARMS = {'skull': ((1.55, 31.4), (4.9, -5.5, 33.0), (8.1, -1.7, 36.7), (6.7, 4.5, 35.7)),
        'lens': ((-1.55, 31.4), (-5.4, -5.3, 36.8), (-8.9, -1.6, 36.6), (-6.9, 1.2, 32.3)),
        'claw': ((-1.8, 28.5), (-5.7, -5.5, 22.4), (-9.3, -2.0, 21.5), (-9.6, .2, 27.5))}
# a loose cable to each, which bows well away from its links: from which place to which (0 the housing, 1 and 2 the joints, 3 the tool), and by what
LOOSE = {'skull': (2, 3, ((9.5, -.6, 35.6), (9.5, 2.2, 33.6))),
         'lens': (0, 1, ((-2.2, -7.4, 32.0), (-4.2, -8.3, 35.2))),
         'claw': (1, 2, ((-6.3, -5.2, 19.0), (-8.6, -3.4, 18.0)))}
SLACK = {'skull': ((1.55, 31.4), (4.8, -2.0, 34.6), (8.6, -1.6, 33.2), (10.6, -1.5, 36.2)),
         'lens': ((-1.55, 31.4), (-4.9, -2.0, 34.4), (-8.6, -1.6, 33.0), (-9.6, -1.4, 29.6)),
         'claw': ((-1.7, 28.7), (-5.6, -2.0, 26.2), (-8.6, -1.6, 24.0), (-7.8, -1.5, 21.0))}
# the skull's middle from its arm's end, to their right, ahead and up, for each side it is seen from: as far off as leaves face, hat and shoulder clear of it there; and where in it the neck comes in
OVER = {'s': (1.15, 1.6, 3.25), 'se': (4.4, 1.2, 3.6), 'e': (2.0, 2.6, 2.8), 'ne': (.6, .7, 2.8), 'n': (2.0, .9, 2.2)}
NECK = (-.3, -.7, -1.5)
OVER_L, NECK_L = (1.1, .7, 1.7), (-.6, -.2, -1.2)                            # lying, in the chest's own frame


@draws(Person, 'conduits')
def conduits(self):
    L = 'conduits'
    lying = self.turn == 'lying'
    q_ = lambda p: self.q('chest', p)

    hold = poly([(-2.5, 28.0), (-1.7, 27.0), (1.7, 27.0), (2.5, 28.0), (2.5, 31.7), (1.9, 32.5), (-1.9, 32.5), (-2.5, 31.7)])

    def house(p):
        q = q_(p)
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        d = hold(x, z)
        return np.maximum(np.maximum(self.trunk(p) - 1.9 + np.maximum(d + .35, 0) * .9, d), y + .4) * .7
    self.add(L, 'cd_house', 'chest', house, 'cd_gun', ((0, -3.2, 30.0), 4.2), free=True)

    def wire(way, r, mat):
        way = spline_(way)
        f, _ = tube_(way, r)
        c = exact.middle(way, 0)
        self.add(L, 'cd_wire' if mat == 'cd_red' else 'cd_cable', 'chest', lambda q: f(q)[0] * .92, mat, (tuple(c), float(np.sqrt(exact.total(exact.sq(way - c), -1)).max()) + r + .1))

    def sag(a, b, k, out=(0, 0, 0)):
        return plus(mix(a, b, .5), plus((0, 0, -k), out))
    slim = lambda p: (p[0] / (1 + .7 * max(float(girth(p[2])[0]) - 1, 0)), p[1], p[2])       # an arm is no longer on a stout bearer: only as far out as clears their sleeve
    for name, (sock, *way_) in (SLACK if lying else ARMS).items():
        j1, j2, end = (slim(p) for p in way_)
        s = 1 if sock[0] > 0 else -1
        a = self.on_front(*sock, 2.1, back=True)
        d1, d2, d3 = unit(minus(j1, a)), unit(minus(j2, j1)), unit(minus(end, j2))
        self.add(L, 'cd_ball', 'chest', sdf.sphere(a, .95), 'cd_gun', (a, 1.1))
        for p, q, w0, w1 in ((a, j1, .66, .56), (j1, j2, .58, .48), (j2, end, .48, .38)):
            self.add(L, 'cd_link', 'chest', beam(p, q, w0, w1, up=(0.0, 0.0, 1.0)), 'cd_gun', (mix(p, q, .5), size(minus(q, p)) / 2 + .9))
        for j, u, v, r in ((j1, d1, d2, 1.16), (j2, d2, d3, 1.02)):               # turned about what both its links are square to
            n = unit(cross(u, v))
            self.add(L, 'cd_joint', 'chest', sdf.cylinder(plus(j, times(n, -.72)), plus(j, times(n, .72)), r, .12), 'cd_gun', (j, 1.4))
            self.add(L, 'cd_pin', 'chest', sdf.cylinder(plus(j, times(n, -.95)), plus(j, times(n, .95)), .38, .05), 'cd_brass', (j, 1.1))
        up = (0.0, 0.0, .95)                                                  # the piston that lifts the first link
        self.add(L, 'cd_rod', 'chest', sdf.capsule(plus(mix(a, j1, .12), up), plus(mix(a, j1, .62), up), .36), 'cd_dark', (plus(mix(a, j1, .4), up), 2.6))
        self.add(L, 'cd_rod', 'chest', sdf.capsule(plus(mix(a, j1, .5), up), plus(mix(a, j1, .95), times(up, .7)), .2), 'cd_gun', (plus(mix(a, j1, .7), up), 2.2))
        k = .3 if lying else 1.0
        if lying:
            wire([plus(a, (.3 * s, -.3, -.8)), sag(a, j1, 1.5 * k), plus(j1, (.2 * s, 0, -.9)), sag(j1, j2, 1.35 * k), plus(j2, (0, 0, -.75)), sag(j2, end, 1.1 * k), end], .27, 'cd_dark')
        else:
            i, j, way = LOOSE[name]
            at = (plus(a, (.5 * s, -.2, .9)), j1, j2, end)
            wire([at[i], *(slim(p) for p in way), at[j]], .29, 'cd_dark')
        wire([plus(a, (.2 * s, -.6, .5)), sag(a, j1, -.2, (.6 * s, -.9, 0)), plus(j1, (0, -.5, .9)), sag(j1, j2, -.6 * k, (.9 * s, -.3, 0)), plus(j2, (.3 * s, 0, .7))], .2, 'cd_red')
        if name == 'skull':
            self.of_bone(end, j2, lying)
        elif name == 'lens':
            d = d3 if lying else unit((.35, .85, -.25))
            self.add(L, 'cd_eye', 'chest', sdf.cylinder(plus(end, times(d, -.7)), plus(end, times(d, .75)), 1.12, .15), 'cd_gun', (end, 1.8))
            self.add(L, 'pane_', 'chest', sdf.cylinder(plus(end, times(d, .4)), plus(end, times(d, .97)), .72, .1), 'greenlit', (plus(end, times(d, .6)), 1.0))
        else:
            d, o = d3, unit(cross(d3, (0.0, 0.0, 1.0)))
            w = unit(cross(o, d))
            self.add(L, 'cd_palm', 'chest', sdf.cylinder(plus(end, times(d, -.5)), plus(end, times(d, .4)), .84, .1), 'cd_gun', (end, 1.3))
            for g in (plus(times(o, .9), times(w, .35)), plus(times(o, -.9), times(w, .35)), times(w, -.95)):
                m = plus(plus(end, times(d, 1.5)), times(g, 1.35))
                self.add(L, 'cd_claw', 'chest', sdf.cone(plus(end, times(g, .4)), m, .42, .40), 'cd_gun', (mix(end, m, .5), 1.7))
                self.add(L, 'cd_claw', 'chest', sdf.cone(m, plus(plus(end, times(d, 3.3)), times(g, .45)), .40, .2), 'cd_gun', (plus(m, times(d, .9)), 1.6))
    if not lying:                                                              # two loose runs under the housing
        a, b = self.on_front(-1.2, 27.9, 1.9, back=True), self.on_front(1.3, 27.9, 1.9, back=True)
        wire([a, self.on_front(-.9, 25.4, 1.2, back=True), self.on_front(.7, 25.0, 1.2, back=True), b], .27, 'cd_dark')
    return self


def of_bone(self, end, wrist, lying):
    """The skull at an arm's end: as large on everyone, and level however they stoop. What is modelled is its neck; the skull itself is laid on by hand (`SKULL`), and here only keeps its place."""
    L, m, chest = 'conduits', np.array(self.b.face.m), np.array(self.b.seg['chest'].m)
    e = np.array(self.b.at('chest', end))
    c = self.skull_at = e + (exact.by(chest, np.array(OVER_L)) if lying else exact.by(m, np.array(OVER[self.facing])))
    k = self.neck_at = c + (exact.by(chest, np.array(NECK_L)) if lying else exact.by(m, np.array(NECK)))
    self.wrist_at = np.array(self.b.at('chest', wrist))

    def put(name, fn, mat, c, r):
        self.n += 1
        back = self.b.seg['chest'].back
        self.parts.append(Part(L, f'{name}#{self.n}', fn, mat, None, 0.0, (tuple(float(v) for v in c), r), lambda p: narrow('chest', back(p))))
    put('cd_skull', sdf.sphere(tuple(c), 1.45), 'bone', c, 1.5)
    if self.facing in BACK and not lying:                                    # from behind its neck and its cables are laid on by hand as well
        (x, y), _, rows = BACK[self.facing]
        reach = (2 - x, 0), (len(rows[0]) - x - 1, 0), (0, 2 - y), (0, len(rows) - y - 2)
    else:
        put('cd_cup', sdf.sphere(tuple(e), .82), 'cd_gun', e, .9)
        put('cd_cup', sdf.capsule(tuple(e), tuple(k), .56), 'cd_gun', (e + k) / 2, size(tuple(k - e)) / 2 + .7)
        rows, top, wires, _ = face_of(self)
        w, h = len(rows[0]), max(len(rows), wires[0] + len(wires[1])) - top
        mid = (len(rows) - top) / 2
        reach = (-w / 2 + 2, 0), (w / 2 - 1, 0), (0, -mid - top + 2), (0, h - mid - 2)
    for dx, dy in reach:                                                      # how wide and how high its picture goes, in texels
        a = c + (np.array(sdf.RIGHT) * dx + np.array(sdf.DOWN) * dy) / 3.4641
        put('cd_skull', sdf.sphere(tuple(a), .3), 'bone', a, .4)


Person.of_bone = of_bone
joined('cd_link', 'cd_rod')


@paints('cd_house', 'cd_link', 'cd_joint', 'cd_ball', 'cd_cup', 'cd_eye', 'cd_palm', 'cd_claw')
def _(P):
    on = P.on('cd_house', 'cd_link', 'cd_joint', 'cd_ball', 'cd_cup', 'cd_eye', 'cd_palm', 'cd_claw')
    any_, lit_ = MK.rims(P.frame.part, on)
    out_, in_ = MK.facets(P.frame, on)
    lit = ink.lit(P.frame)
    P.place[on] = (1.6 + 3.2 * lit + (P.fbm(.8, 5) - .5) * 1.2)[on]
    e = on & (out_ | lit_)
    P.place[e] = (3.2 + 2.8 * lit)[e]
    d = on & any_ & ~lit_
    P.place[d] = (1.2 + 1.8 * lit)[d]
    j = P.on('cd_joint', 'cd_claw')
    P.light(j, .7)
    P.light(P.on('cd_house'), 1.0)
    P.dark(P.on('cd_ball'), 1.0)
    P.as_(P.on('cd_house', 'cd_link') & ~out_ & ~lit_ & (P.fbm(.75, 33) > .68), 'cd_rust')


@paints('cd_wire', 'cd_cable')
def _(P):
    lit = ink.lit(P.frame)
    w, c = P.on('cd_wire'), P.on('cd_cable')
    P.place[w] = (1.0 + 2.2 * lit)[w]
    P.place[c] = (.8 + 3.0 * lit)[c]


SET = dict(a=GUN[7], b=GUN[6], c=GUN[4], d=GUN[2], k=GUN[0], i=GUN[1], L=G7, l=G6, m=G5)
VENT = {'n': ('aaaaaaaa', 'akkkkkkd', 'abbbbbbd', 'akkkkkkd', 'abbbbbbd', 'akkkkkkd', 'dddddddd'), 'ne': ('aaaaaa', 'akkkkd', 'abbbbd', 'akkkkd', 'abbbbd', 'akkkkd', 'dddddd')}
# the skull by hand, from each side and on its side on the ground. Bone is X to S, light to dark; steel a to f; the lens r Y q, and p when it is out; rust R Q
SKULL = {
    's': ('..b...........',
          '..b...........',
          '..d...........',
          '..dd.WWWWW....',
          '..dWWWWbbbbb..',
          '.XXWWWbccccce.',
          '.XWWWWbacccae.',
          'XXWWWWWeeeeeUU',
          'XWWWWWWRVVVVUU',
          'WWWWWWWRVVTVUU',
          'WeeeVWWVVVVTTU',
          'eccceVVTT###TU',
          'cqrqeTV#####UU',
          'crYreTV#####TU',
          'eqrqeT##T##eeT',
          '.eeeT###VTeaeT',
          '.UVVT##VVVUeT.',
          '..UVVVVVUUUT..',
          '..#W#W#V#U#T..',
          '..#W#W#V#U#...',
          '..#########...',
          '...V#V#V#U#...',
          '...VVVVUUU....'),
    'se': ('..b............',
           '..b............',
           '..d............',
           '..dd.WWWWVV....',
           '..dbbbbbWWVVV..',
           '.XbccccceWVVVV.',
           'XXbacccaeWVVVU.',
           'XWWeeeeeWWVVTUU',
           'XWWRWWWWWVVTVUU',
           'WWWRWWWWWVVVTUU',
           'WWWeeeWWVVVTTTU',
           'VVeccceVVTT###T',
           'VVcqrqeVV#####T',
           'VVcrYreVT#####T',
           'eeeqrqeT##T##T.',
           'eaeeeeT###VTTT.',
           'eeTUVVT##VVVVU.',
           '.T.UVVVVVVVUU..',
           '...U#W#W#W#U#..',
           '....#W#W#W#U#..',
           '....#########..',
           '.....V#V#V#U...',
           '.....VVVVUUU...'),
    'e': ('...b............',
          '...b............',
          '...d............',
          '...dWWWWVV......',
          '..XbbbbbWVVVV...',
          '.XbccccceVVVVV..',
          'XXbacccaeWVVVVV.',
          'XWWeeeeeWWWVVVV.',
          'XWWRWWWWWWWVVVVV',
          'WWWRWWWWWWWVVVVU',
          'WWWWWWWWWVeeeTTU',
          'WWWWWWWWVeccceT.',
          'VWWWWWVVTcqrqe..',
          'VVWWWVVTVcrYre#.',
          'UVVVVeeTVeqrqe#.',
          '.UVVeaeVVVeeeV##',
          '..UUeeeTVVVVVV##',
          '...TTeTUUUVVVVV.',
          '....TUT..U#W#W#W',
          '....TUUT..#W#W#W',
          '.....UVVT#######',
          '......UVVVV#V#U.',
          '........UUVVVUU.'),
    'left': ('.......WWWWWWVVT.......',
             '.....bbXXWVVVVeeT......',
             '....bacXXT###eaeTT.....',
             '....bccXXT####eeU####..',
             '...WbcccWW####TUUUU#UU.',
             '...WbcccWWT##TVVU####U.',
             '...WbacRRWT####UUVV#VV.',
             '...WWccWWWVVVV###U####V',
             '...VVWWVVVVVVVV##UWW#VV',
             '....VVVVVVVeeeeTTT####V',
             'bbdVVVVVVVecpppeTTWW#VV',
             '....UUUUUUecpppeTT###..',
             '.....UUUUUeeeeeT.......',
             '.......TTTT............'),
    'right': ('........eeeeWWWV.......',
              '......WecppeWWWWVV.....',
              '..###WWecppeWWWWVVUdbb.',
              'VV#WWWWepppeWWWVVVU....',
              'V####WTTeeeeWWWVVVV....',
              'VV#WWW##TTWWWWWVVVVU...',
              'V####W###WWWWWVVbbUU...',
              'VV#VVWW####TVRRcabU....',
              'U####VVWT##TVVVcccbU...',
              'UU#UUVVT####VVVcccbU...',
              '.####VVee###VUUcccb....',
              '....TTeae###TTUcab.....',
              '......eeTUUTTUUee......',
              '........TTTTTTTT.......')}
# its wires: from which row of the skull's they hang, and how
WIRES = {
    's': (19,
          ('...w...c...o..', '...w...c...o..', '...w...c...o..', '...w...c...o..', '...w...c...o..', '..w....c....o.', '..w....c....o.', '..w.....c.....', '..w.....c.....', '..o.....c.....', '..o.....o.....', '........o.....')),
    'se': (19,
           ('....w...c...o..', '....w...c...o..', '....w...c...o..', '....w...c...o..', '....w...c...o..', '...w....c....o.', '...w....c....o.', '...w.....c.....', '...w.....c.....', '...o.....c.....', '...o.....o.....', '.........o.....')),
    'e': (18,
          ('...w...c...o...', '...w...c...o...', '..w....c...o...', '..w....c...o...', '..w....c...o...', '..w....c...o...', '..o....c....o..', '..o...c.....o..', '......c.....o..', '......c........', '......o........', '......o........'))}
# and from behind: where in it its middle is, from which column on its jaw, and its rows: from the `CORD`th on, beside the jaw, only its neck and its cables down to the wrist
BACK = {
    'ne': ((10, 11.5), 13, ('.......b............',
                            '.......b............',
                            '.......d............',
                            '.......dWWWWV.......',
                            '.....XXdWWWWVVV.....',
                            '....XXWWTTWWWVVV....',
                            '...XXWWWWTWWVVVVU...',
                            '...XWWWWWWWWVVVVU...',
                            '...XWaaaaaaaVVVVUU..',
                            '...XabcceccccVVVUU..',
                            '...WbacceccacdVVUee.',
                            '...WbccceggggdVeqqe.',
                            '...WbccceccccdVerYe.',
                            '...VbccceggggdVeqqe.',
                            '...VbbbbbcccddTTee..',
                            '...Vb###cgggdeeeUVV.',
                            '....#w#nk#ccdeaeUVVU',
                            '...#wx#nk#ddUeee#V#U',
                            '...#wx#nk#bd#UUU#V#U',
                            '..#wx#nk#bccd#TUUUUT',
                            '..#wx#nk#bcd#..TTTT.',
                            '.#wx#nk##cd#........',
                            '.#wx#nk#bcd#........',
                            '#wx#nk#bcd#.........',
                            '#wx#nk#bcd#.........')),
    'n': ((10.5, 11.5), 15, ('.............b.....',
                             '.............b.....',
                             '.............d.....',
                             '.......WWWWW.d.....',
                             '.....XXWWWWWVdVV...',
                             '....XXWWTTWWVVVVU..',
                             '...XXWWWWTWWVVVVUU.',
                             '...XWWWWWWWWVVVVUU.',
                             '...XWWaaaaaaaVVVUU.',
                             '...XWabcceccccVVUU.',
                             '...WWbaccecccacVUee',
                             '...WWbcccegggccVTqe',
                             '...WWbcccecccccVTre',
                             '...WVbcccegggcdVTqe',
                             '...VVbbbbbccccdVTee',
                             '...VUb###cggcdUUTU.',
                             '...VU#w#nk#ccdUTUU.',
                             '...##ww#nk#ddUUTUUU',
                             '..#wx##nk##bd##.TTU',
                             '..#wx##nk##bcd#..T.',
                             '..#wx##nk##bcd#....',
                             '..##wx##nk##cd#....',
                             '...##wx##nk#cd#....',
                             '....##wx##nk#d#....',
                             '......#wx##nk#.....'))}
CORD = 18
INKS_ = {**dict(zip('STUVWX', look.BONE)), **dict(zip('gfedcba', GUN[1:])), **dict(zip('pqrY', look.REDLIT)), 'w': WIRE[3], 'x': WIRE[2], 'o': look.BRASS[4], 'n': look.BRASS[3], 'k': look.BRASS[2], 'R': '#80502f', 'Q': '#643a24'}
TO_US = np.array(sdf.TOWARD)


def face_of(self):
    """(the skull's rows, how many of them are the aerial over its crown, its wires, whether its lens is lit)."""
    if self.turn == 'lying':
        return SKULL['right' if self.facing in ('ne', 'n') else 'left'], 0, (0, ()), False
    return SKULL[self.facing], 3, WIRES[self.facing], True


def laid_over(E, at, rows, P, slack=.5, lit='', round_=False, ring=((1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (2, 0), (0, 2))):
    """Rows of letters, their first letter on texel `at`, where nothing of the arms stands nearer than the posed place `P`; with a line of ink round them, two texels wide to the right and below, as
    what is traced has. Which texels it set."""
    x0, y0 = int(math.floor(at[0])), int(math.floor(at[1]))
    H, W = E.img.shape[:2]
    fr, d = E.frame, float(exact.by(np.asarray(P), TO_US))
    near = np.where(fr.hit & ~where_is(E, 'cd_skull'), exact.by(fr.point, TO_US), -1e9) > d + slack
    cells = {(x0 + i, y0 + j): c for j, r in enumerate(rows) for i, c in enumerate(r) if c == '#' or c in INKS_}
    ok = lambda q: 0 <= q[1] < H and 0 <= q[0] < W and not near[q[1], q[0]]
    w, h = max(len(r) for r in rows), len(rows)
    rgb = lambda c: tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))
    for q in {(x + i, y + j) for x, y in cells for i, j in ring} - set(cells):
        if ok(q):
            E.img[q[1], q[0]], E.nrm[q[1], q[0]], E.glow[q[1], q[0]] = (*rgb(look.OUT), 255), FLAT, False
    set_ = np.zeros((H, W), bool)
    for q, c in cells.items():
        if ok(q):
            set_[q[1], q[0]] = True
            E.img[q[1], q[0]], E.glow[q[1], q[0]] = (*rgb(look.OUT if c == '#' else INKS_[c]), 255), c in lit
            u, v = (q[0] - x0 - (w - 1) / 2) / (w / 2), (q[1] - y0 - (h - 1) / 2) / (h / 2)
            k = min(u * u + v * v, .92)
            E.nrm[q[1], q[0]] = FLAT if c == '#' or not round_ else (*(int(min(max((t + 1) * 127.5 + .5, 0), 255)) for t in (u, v, math.sqrt(1 - k))), 255)
    return set_


@ends('conduits')
def _(E):
    s = E.s
    if E.seen('chest', (0, -1, 0)) > .3:
        f = E.facing if E.facing in VENT else 'ne'
        laid(E, middle(E.texel('chest', s.on_front(0, 28.9, 1.9, back=True)), VENT[f]), VENT[f], SET)
        laid(E, middle(E.texel('chest', s.on_front(0, 31.5, 1.9, back=True)), ('iLli',)), ('iLli',), SET)
    gone = where_is(E, 'cd_skull') & E.frame.hit
    E.img[gone], E.nrm[gone] = 0, 0
    tidy(E)
    no_lumps(E)
    at = lambda p: np.array([(v + o) * TEX - z for v, o, z in zip(screen(tuple(float(k) for k in p)), E.anchor, (E.x0, E.y0))])
    x, y = at(s.skull_at)
    if E.facing in BACK and s.turn != 'lying':
        (mx, my), jaw, rows = BACK[E.facing]
        down = max(int(at(s.wrist_at)[1] - (y - my)), CORD)                   # neck and cables end in the wrist's joint, however near that is when they stoop; the jaw beside them does not
        its = laid_over(E, (x - mx, y - my), [r if j < down else '.' * jaw + r[jaw:] for j, r in enumerate(rows)], s.wrist_at, slack=.3, lit='rYq', round_=True)
    else:
        rows, top, (down, wires), lit = face_of(s)
        x, y = x - len(rows[0]) / 2, y - top - (len(rows) - top) / 2
        if wires:
            laid_over(E, (x, y + down), wires, s.neck_at, slack=.9, ring=((1, 0), (-1, 0), (0, 1)))
        its = laid_over(E, (x, y), rows, s.skull_at, lit='rYq' if lit else '', round_=True)
    was, glow, (ys, xs) = E.img.copy(), E.glow.copy(), np.nonzero(its)
    E.glow |= its                                                             # of the arm beside it no single texel is left; of the skull every one is meant
    tidy(E)
    by = slice(max(ys.min() - 4, 0), ys.max() + 5), slice(max(xs.min() - 4, 0), xs.max() + 5)
    was[by] = E.img[by]
    E.img[...], E.glow = was, glow
