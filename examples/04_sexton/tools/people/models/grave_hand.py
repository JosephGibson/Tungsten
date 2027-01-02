"""A digger's hand, the cheapest there is and long in use: a rusted iron gauntlet, split and bound with wire, a rag wound where it chafes, a thin neck, then the square
shoulders of a spade with a corner gone, and three broad flat blades for fingers, hinged below and splayed, rust run from every hinge and earth packed in them. One finger
broke and was cast again in brass. It turns on its neck so that it lies flat to whoever looks."""
import exact
from hook import *
from lib_arms import *
adds('arm', 'grave')

# drawn pale, as all is that a metal's dye multiplies: another finger's brass, a rag; the rust is dark, so that no dyed cloth has its colour
OFFCUT = ('#4f3d12', '#8a6d25', '#c9a548', '#f2d57e', '#fff0b8')
RAG = ('#3a2f22', '#6d5d45', '#a89572', '#d9c8a2', '#fbeecb')
CRUST = ('#1f150f', '#3f2a1c', '#61432d', '#856043')
made(gv_iron=M(look.METAL, .7, 4.3, .10, 1.5, gloss=.6), gv_brass=M(OFFCUT, .6, 3.6, .08, 1.5, gloss=.6), gv_rag=M(RAG, .9, 4.2, .08, 1.3), gv_rust=M(CRUST, .5, 3.0, .12, 1.4))

TOP = .95                                                                     # down the forearm: where the spade's shoulders are
ROW = 1.22                                                                    # from there: where the fingers are hinged
FINGERS = ((-1.32, -17.0, 3.10), (0.0, 0.0, 3.50), (1.32, 17.0, 3.10))       # across, how far each turns out, its length; the last is of brass
BLADE = ([-3.4, -2.8, -.95, -.40, 0], [.44, .50, .52, .42, .16])             # half its width, by how far from its end: a spade's
SPLIT, WIRE = (.40, .84), (.47, .71)                                         # down the forearm: the crack in the gauntlet, and the wire about it


@draws(Person, 'arm_grave')
def arm_grave(self, s, cuffed):
    L, b = 'limb', f'fore{s}'
    e, w = ELBOW[s], WRIST[s]
    d = np.array(hung(self, s))
    c = -np.array(shown_side(self, s, tuple(d), (-.5 * s, 1.0, .4)))
    n = np.cross(d, c)
    look_ = exact.by(np.array(self.b.seg[b].m).T, np.array(sdf.TOWARD))
    if exact.by(n, look_) < 0:
        n = -n
    root = np.array(plus(mix(e, w, TOP), before(self, s)))
    at = lambda a, x=0.0, h=0.0: tuple(float(k) for k in root + d * a + c * x + n * h)

    def own(q):
        r = q - root
        return exact.by(r, d), exact.by(r, c), exact.by(r, n)
    tell = {k: (lambda p, i=i: own(self.q(b, p))[i]) for i, k in enumerate('axh')}

    def put(name, fn, mat, c_, r, **more):
        self.add(L, name, b, fn, mat, (c_, r))
        FIELD[self.parts[-1].name] = {**tell, **more}

    if not cuffed:
        socket = lambda t: exact.interp(t, [-.02, .20, .55, .84], [1.56, 1.28, .90, .66])      # narrow to the hand, as a spade's is to its blade

        def gauntlet(q):
            t, o, h = on_arm(q, s)
            r = socket(t)
            return np.maximum(section(o, h, r, r * 1.10), np.maximum((-.02 - t) * FORE, (t - .84) * FORE)) * .80

        def wire(q):
            t, o, h = on_arm(q, s)
            r = socket(t) + .17
            return np.maximum(section(o, h, r, r * 1.10), (np.abs(t - sum(WIRE) / 2) - (WIRE[1] - WIRE[0]) / 2) * FORE) * .85

        def rag(q):
            t, o, h = on_arm(q, s)
            a = exact.angle(h, o)
            r = socket(t) + .30 + .07 * exact.sin(t * 46 + 1.4 * a)               # wound twice, a slant to it
            return np.maximum(section(o, h, r, r * 1.06), (np.abs(t - .20 - .022 * exact.sin(2 * a + 1)) - .135) * FORE) * .75
        self.add(L, 'gv_cuff', b, gauntlet, 'gv_iron', (mix(e, w, .41), 3.2))
        self.add(L, 'gv_wire', b, wire, 'gv_iron', (mix(e, w, sum(WIRE) / 2), 1.7))
        self.add(L, 'gv_rag', b, rag, 'gv_rag', (mix(e, w, .20), 2.2))
        side = np.array(shown_side(self, s, DOWN_ARM, (1.0 * s, -.2, 0)))      # its loose end, on the outer side
        fwd = look_ - np.array(DOWN_ARM) * (exact.by(look_, np.array(DOWN_ARM)))
        fwd = fwd / max(exact.length(fwd), .2)
        k0 = np.array(mix(e, w, .26)) + side * 1.30 + fwd * .75
        way = [k0, k0 + np.array(DOWN_ARM) * .75 + side * .38, k0 + np.array(DOWN_ARM) * 1.75 + side * .30]
        self.add(L, 'gv_tail', b, bent(way, [.42, .30, .34]), 'gv_rag', (tuple(way[1]), 1.6))
    neck = mix(e, w, .84 if cuffed else .72)
    self.add(L, 'gv_neck', b, bent([neck, tuple(root), at(.75, 0, .10)], [.56, .56, .50]), 'gv_iron', (mix(neck, at(.7), .5), 2.0))

    def palm(q):
        a, x, h = own(q)
        roll = .20 * exact.exp(-exact.sq((a - .12) / .18))                           # the tread, rolled over
        wide = exact.interp(a, [-.05, .15, .55, ROW], [1.52, 1.72, 1.66, 1.70])
        gone = (2.10 + (a + .05) * .9 + x) * .74                               # a corner of it broken away
        return np.maximum(np.maximum(np.maximum(np.abs(x) - wide, -gone + .62), np.abs(h) + .08 * np.abs(x) - .36 - roll), np.maximum(-.05 - a, a - ROW)) * .80
    put('gv_palm', palm, 'gv_iron', at(.6), 2.1)
    for i, (x0, turn, long_) in enumerate(FINGERS):
        co, si = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        new = i == 2

        def along(q, x0=x0, co=co, si=si):
            a, x, h = own(q)
            a, x = a - ROW, x - x0
            return a * co + x * si, x * co - a * si, h

        def blade(q, along=along, long_=long_):
            u, v, h = along(q)
            h = h - np.maximum(u - 1.3, 0) * .30 + .10       # its end bent toward one
            wide = exact.interp(u - long_, *BLADE)
            return np.maximum(np.maximum(np.abs(v) - wide, np.abs(h) + .55 * np.abs(v) - .42), np.maximum(-.05 - u, u - long_)) * .75
        put('gv_new' if new else 'gv_finger', blade, 'gv_brass' if new else 'gv_iron', at(ROW + long_ / 2, x0 + si * long_ / 2, .2), long_ / 2 + .6,
            u=lambda p, f=along: f(self.q(b, p))[0], v=lambda p, f=along: f(self.q(b, p))[1], left=lambda p, f=along, l=long_: l - f(self.q(b, p))[0], i=lambda p, i=i: np.full(p.shape[:-1], float(i)))
    return self


joined('gv_rag', 'gv_tail')


@paints('gv_cuff', 'gv_wire', 'gv_rag', 'gv_tail', 'gv_neck', 'gv_palm', 'gv_finger', 'gv_new')
def _(P):
    c, w, g, z, k, p, f, y = (P.on('gv_' + n) for n in ('cuff', 'wire', 'rag', 'tail', 'neck', 'palm', 'finger', 'new'))
    t, o, a_ = on_arm(P.r)
    a, x, u, v, left, i = (P.field(k_) for k_ in ('a', 'x', 'u', 'v', 'left', 'i'))
    iron = c | k | p | f
    # iron nobody oils: pitted, and more rust than metal where it lies in the shade
    iron_on(P, iron, 1.0, rough=.7, edge=.8)
    P.as_((c | k) & (P.fbm(.62, 33) > .66), 'gv_rust')
    P.as_((p | f) & (P.fbm(.75, 35) > .74), 'gv_rust')
    P.dark(iron & (P.noise(P.r, 1.9, 71) > .78), 1.5)
    # the gauntlet's crack, and the wire that holds it shut
    P.dark(c & (np.abs(exact.sin(exact.angle(a_, o)) - .55 - .25 * exact.sin(t * 21)) < .16) & (t > SPLIT[0]), 3.0)
    turns = exact.sin((t * FORE + .22 * o) * 2 * np.pi / .70)
    P.light(w & (turns > 0), 2.2)
    P.dark(w & (turns <= 0), 2.0)
    # the rag: creased as it is wound, soaked brown along its lower edge
    P.shift += np.where(g | z, .3 + (P.fbm(.9, 5) - .5) * 1.4, 0)
    P.dark(g & (np.abs(exact.sin(t * 23 + .7 * exact.angle(a_, o))) < .22), 1.4)
    P.as_((g | z) & (t > .22) & (P.fbm(.8, 17) > .62), 'gv_rust')
    # the tread, worn by a boot; and the fingers: worn only at their ends
    P.light(p & (a < .28), 1.9)
    P.dark(p & (np.abs(a - .44) < .13), 1.0)
    any_, lit_ = MK.rims(P.frame.part, f | y)
    P.light(f, .8)
    P.light(f & (left < 1.25), 1.8)
    P.light(p, .4)
    P.dark((f | y) & (np.abs(u - 1.45) < .15), 1.2)
    P.dark(p & (np.abs(x + .62 - .30 * exact.sin(a * 6.5)) < .17) & (a > .05), 3.0)      # a crack across the palm, from the tread to the hinges
    # rust, run down from each hinge in streaks of their own length
    run = 2.8 * P.noise(np.stack([v * 1.9 + 7.3 * i, i * 3.1, 0 * v], -1), 1.0, 13) - .75
    P.as_(f & (u < run) & (left > 1.2) & ~lit_, 'gv_rust')
    P.as_(y & (u < .3 + .3 * run) & ~lit_, 'gv_rust')
    P.light(y, 1.1)
    # earth, packed in the knuckles where it never comes out
    soil = (f | y) & (u < .38 + .5 * (P.fbm(.7, 7) - .5)) | p & (a > .86 + .6 * (P.fbm(.7, 11) - .5))
    P.as_(soil, 'am_hide')
    P.dark(soil, .7)
    P.light(lit_ & ~soil, 1.4)                                                # each finger has its lit edge, and its dark one
    P.dark(any_ & ~lit_ & ~soil & (left > .6), .8)


@ends('arm_grave_r', 'arm_grave_l')
def _(E):
    s = 1 if E.piece.endswith('_r') else -1
    on = where_is(E, 'gv_cuff')
    rivets(E, s, .40, 1.10, [math.radians({'s': 80, 'se': 45, 'e': 25, 'ne': -40, 'n': -80}[E.facing])], on, 1)      # one rivet left of the seam's three
